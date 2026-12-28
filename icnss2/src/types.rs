// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum cnss_feature_v01
pub const CNSS_FEATURE_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const BOOTSTRAP_CLOCK_SELECT_V01: i32 = 0 as i32;
pub const CNSS_DRV_SUPPORT_V01: i32 = 1 as i32;
pub const CNSS_WLAN_EN_SUPPORT_V01: i32 = 2 as i32;
pub const CNSS_QDSS_CFG_MISS_V01: i32 = 3 as i32;
pub const CNSS_PCIE_PERST_NO_PULL_V01: i32 = 4 as i32;
pub const CNSS_RC_EP_ULTRASHORT_CHANNEL_V01: i32 = 5 as i32;
pub const CNSS_AUX_UC_SUPPORT_V01: i32 = 6 as i32;
pub const CNSS_EXT_2P2RFA_SUPPORT_V01: i32 = 7 as i32;
pub const CNSS_CALDB_RDDM_REUSE_SUPPORT_V01: i32 = 8 as i32;
pub const CNSS_MAX_FEATURE_V01: i32 = 64 as i32;
pub const CNSS_FEATURE_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum cnss_host_dump_type
pub const CNSS_HOST_WLAN_LOGS: u32 = 0 as u32;
pub const CNSS_HOST_HTC_CREDIT: u32 = 1 as u32;
pub const CNSS_HOST_WMI_TX_CMP: u32 = 2 as u32;
pub const CNSS_HOST_WMI_COMMAND_LOG: u32 = 3 as u32;
pub const CNSS_HOST_WMI_EVENT_LOG: u32 = 4 as u32;
pub const CNSS_HOST_WMI_RX_EVENT: u32 = 5 as u32;
pub const CNSS_HOST_HAL_SOC: u32 = 6 as u32;
pub const CNSS_HOST_GWLAN_LOGGING: u32 = 7 as u32;
pub const CNSS_HOST_WMI_DEBUG_LOG_INFO: u32 = 8 as u32;
pub const CNSS_HOST_HTC_CREDIT_IDX: u32 = 9 as u32;
pub const CNSS_HOST_HTC_CREDIT_LEN: u32 = 10 as u32;
pub const CNSS_HOST_WMI_TX_CMP_IDX: u32 = 11 as u32;
pub const CNSS_HOST_WMI_COMMAND_LOG_IDX: u32 = 12 as u32;
pub const CNSS_HOST_WMI_EVENT_LOG_IDX: u32 = 13 as u32;
pub const CNSS_HOST_WMI_RX_EVENT_IDX: u32 = 14 as u32;
pub const CNSS_HOST_HIF_CE_DESC_HISTORY_BUFF: u32 = 15 as u32;
pub const CNSS_HOST_HANG_EVENT_DATA: u32 = 16 as u32;
pub const CNSS_HOST_CE_DESC_HIST: u32 = 17 as u32;
pub const CNSS_HOST_CE_COUNT_MAX: u32 = 18 as u32;
pub const CNSS_HOST_CE_HISTORY_MAX: u32 = 19 as u32;
pub const CNSS_HOST_ONLY_FOR_CRIT_CE: u32 = 20 as u32;
pub const CNSS_HOST_HIF_EVENT_HISTORY: u32 = 21 as u32;
pub const CNSS_HOST_HIF_EVENT_HIST_MAX: u32 = 22 as u32;
pub const CNSS_HOST_DP_WBM_DESC_REL: u32 = 23 as u32;
pub const CNSS_HOST_DP_WBM_DESC_REL_HANDLE: u32 = 24 as u32;
pub const CNSS_HOST_DP_TCL_CMD: u32 = 25 as u32;
pub const CNSS_HOST_DP_TCL_CMD_HANDLE: u32 = 26 as u32;
pub const CNSS_HOST_DP_TCL_STATUS: u32 = 27 as u32;
pub const CNSS_HOST_DP_TCL_STATUS_HANDLE: u32 = 28 as u32;
pub const CNSS_HOST_DP_REO_REINJ: u32 = 29 as u32;
pub const CNSS_HOST_DP_REO_REINJ_HANDLE: u32 = 30 as u32;
pub const CNSS_HOST_DP_RX_REL: u32 = 31 as u32;
pub const CNSS_HOST_DP_RX_REL_HANDLE: u32 = 32 as u32;
pub const CNSS_HOST_DP_REO_EXP: u32 = 33 as u32;
pub const CNSS_HOST_DP_REO_EXP_HANDLE: u32 = 34 as u32;
pub const CNSS_HOST_DP_REO_CMD: u32 = 35 as u32;
pub const CNSS_HOST_DP_REO_CMD_HANDLE: u32 = 36 as u32;
pub const CNSS_HOST_DP_REO_STATUS: u32 = 37 as u32;
pub const CNSS_HOST_DP_REO_STATUS_HANDLE: u32 = 38 as u32;
pub const CNSS_HOST_DP_TCL_DATA_0: u32 = 39 as u32;
pub const CNSS_HOST_DP_TCL_DATA_0_HANDLE: u32 = 40 as u32;
pub const CNSS_HOST_DP_TX_COMP_0: u32 = 41 as u32;
pub const CNSS_HOST_DP_TX_COMP_0_HANDLE: u32 = 42 as u32;
pub const CNSS_HOST_DP_TCL_DATA_1: u32 = 43 as u32;
pub const CNSS_HOST_DP_TCL_DATA_1_HANDLE: u32 = 44 as u32;
pub const CNSS_HOST_DP_TX_COMP_1: u32 = 45 as u32;
pub const CNSS_HOST_DP_TX_COMP_1_HANDLE: u32 = 46 as u32;
pub const CNSS_HOST_DP_TCL_DATA_2: u32 = 47 as u32;
pub const CNSS_HOST_DP_TCL_DATA_2_HANDLE: u32 = 48 as u32;
pub const CNSS_HOST_DP_TX_COMP_2: u32 = 49 as u32;
pub const CNSS_HOST_DP_TX_COMP_2_HANDLE: u32 = 50 as u32;
pub const CNSS_HOST_DP_REO_DST_0: u32 = 51 as u32;
pub const CNSS_HOST_DP_REO_DST_0_HANDLE: u32 = 52 as u32;
pub const CNSS_HOST_DP_REO_DST_1: u32 = 53 as u32;
pub const CNSS_HOST_DP_REO_DST_1_HANDLE: u32 = 54 as u32;
pub const CNSS_HOST_DP_REO_DST_2: u32 = 55 as u32;
pub const CNSS_HOST_DP_REO_DST_2_HANDLE: u32 = 56 as u32;
pub const CNSS_HOST_DP_REO_DST_3: u32 = 57 as u32;
pub const CNSS_HOST_DP_REO_DST_3_HANDLE: u32 = 58 as u32;
pub const CNSS_HOST_DP_REO_DST_4: u32 = 59 as u32;
pub const CNSS_HOST_DP_REO_DST_4_HANDLE: u32 = 60 as u32;
pub const CNSS_HOST_DP_REO_DST_5: u32 = 61 as u32;
pub const CNSS_HOST_DP_REO_DST_5_HANDLE: u32 = 62 as u32;
pub const CNSS_HOST_DP_REO_DST_6: u32 = 63 as u32;
pub const CNSS_HOST_DP_REO_DST_6_HANDLE: u32 = 64 as u32;
pub const CNSS_HOST_DP_REO_DST_7: u32 = 65 as u32;
pub const CNSS_HOST_DP_REO_DST_7_HANDLE: u32 = 66 as u32;
pub const CNSS_HOST_DP_PDEV_0: u32 = 67 as u32;
pub const CNSS_HOST_DP_WLAN_CFG_CTX: u32 = 68 as u32;
pub const CNSS_HOST_DP_SOC: u32 = 69 as u32;
pub const CNSS_HOST_HAL_RX_FST: u32 = 70 as u32;
pub const CNSS_HOST_DP_FISA: u32 = 71 as u32;
pub const CNSS_HOST_DP_FISA_HW_FSE_TABLE: u32 = 72 as u32;
pub const CNSS_HOST_DP_FISA_SW_FSE_TABLE: u32 = 73 as u32;
pub const CNSS_HOST_HIF: u32 = 74 as u32;
pub const CNSS_HOST_QDF_NBUF_HIST: u32 = 75 as u32;
pub const CNSS_HOST_TCL_WBM_MAP: u32 = 76 as u32;
pub const CNSS_HOST_RX_MAC_BUF_RING_0: u32 = 77 as u32;
pub const CNSS_HOST_RX_MAC_BUF_RING_0_HANDLE: u32 = 78 as u32;
pub const CNSS_HOST_RX_MAC_BUF_RING_1: u32 = 79 as u32;
pub const CNSS_HOST_RX_MAC_BUF_RING_1_HANDLE: u32 = 80 as u32;
pub const CNSS_HOST_RX_REFILL_0: u32 = 81 as u32;
pub const CNSS_HOST_RX_REFILL_0_HANDLE: u32 = 82 as u32;
pub const CNSS_HOST_CE_0: u32 = 83 as u32;
pub const CNSS_HOST_CE_0_SRC_RING: u32 = 84 as u32;
pub const CNSS_HOST_CE_0_SRC_RING_CTX: u32 = 85 as u32;
pub const CNSS_HOST_CE_1: u32 = 86 as u32;
pub const CNSS_HOST_CE_1_STATUS_RING: u32 = 87 as u32;
pub const CNSS_HOST_CE_1_STATUS_RING_CTX: u32 = 88 as u32;
pub const CNSS_HOST_CE_1_DEST_RING: u32 = 89 as u32;
pub const CNSS_HOST_CE_1_DEST_RING_CTX: u32 = 90 as u32;
pub const CNSS_HOST_CE_2: u32 = 91 as u32;
pub const CNSS_HOST_CE_2_STATUS_RING: u32 = 92 as u32;
pub const CNSS_HOST_CE_2_STATUS_RING_CTX: u32 = 93 as u32;
pub const CNSS_HOST_CE_2_DEST_RING: u32 = 94 as u32;
pub const CNSS_HOST_CE_2_DEST_RING_CTX: u32 = 95 as u32;
pub const CNSS_HOST_CE_3: u32 = 96 as u32;
pub const CNSS_HOST_CE_3_SRC_RING: u32 = 97 as u32;
pub const CNSS_HOST_CE_3_SRC_RING_CTX: u32 = 98 as u32;
pub const CNSS_HOST_CE_4: u32 = 99 as u32;
pub const CNSS_HOST_CE_4_SRC_RING: u32 = 100 as u32;
pub const CNSS_HOST_CE_4_SRC_RING_CTX: u32 = 101 as u32;
pub const CNSS_HOST_CE_5: u32 = 102 as u32;
pub const CNSS_HOST_CE_6: u32 = 103 as u32;
pub const CNSS_HOST_CE_7: u32 = 104 as u32;
pub const CNSS_HOST_CE_7_STATUS_RING: u32 = 105 as u32;
pub const CNSS_HOST_CE_7_STATUS_RING_CTX: u32 = 106 as u32;
pub const CNSS_HOST_CE_7_DEST_RING: u32 = 107 as u32;
pub const CNSS_HOST_CE_7_DEST_RING_CTX: u32 = 108 as u32;
pub const CNSS_HOST_CE_8: u32 = 109 as u32;
pub const CNSS_HOST_DP_TCL_DATA_3: u32 = 110 as u32;
pub const CNSS_HOST_DP_TCL_DATA_3_HANDLE: u32 = 111 as u32;
pub const CNSS_HOST_DP_TX_COMP_3: u32 = 112 as u32;
pub const CNSS_HOST_DP_TX_COMP_3_HANDLE: u32 = 113 as u32;
pub const CNSS_HOST_DUMP_TYPE_MAX: u32 = 114 as u32;

// enum dma_data_direction
pub const DMA_BIDIRECTIONAL: u32 = 0 as u32;
pub const DMA_TO_DEVICE: u32 = 1 as u32;
pub const DMA_FROM_DEVICE: u32 = 2 as u32;
pub const DMA_NONE: u32 = 3 as u32;

// enum dms_device_mac_enum_v01
pub const DMS_DEVICE_MAC_ENUM_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const DMS_DEVICE_MAC_WLAN_V01: i32 = 0 as i32;
pub const DMS_DEVICE_MAC_BT_V01: i32 = 1 as i32;
pub const DMS_DEVICE_MAC_ENUM_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_wlan_platform_icnss2_genl_c_23_1_
pub const ICNSS_GENL_ATTR_MSG_UNSPEC: u32 = 0 as u32;
pub const ICNSS_GENL_ATTR_MSG_TYPE: u32 = 1 as u32;
pub const ICNSS_GENL_ATTR_MSG_FILE_NAME: u32 = 2 as u32;
pub const ICNSS_GENL_ATTR_MSG_TOTAL_SIZE: u32 = 3 as u32;
pub const ICNSS_GENL_ATTR_MSG_SEG_ID: u32 = 4 as u32;
pub const ICNSS_GENL_ATTR_MSG_END: u32 = 5 as u32;
pub const ICNSS_GENL_ATTR_MSG_DATA_LEN: u32 = 6 as u32;
pub const ICNSS_GENL_ATTR_MSG_DATA: u32 = 7 as u32;
pub const __ICNSS_GENL_ATTR_MAX: u32 = 8 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_wlan_platform_icnss2_genl_c_37_1_
pub const ICNSS_GENL_CMD_UNSPEC: u32 = 0 as u32;
pub const ICNSS_GENL_CMD_MSG: u32 = 1 as u32;
pub const __ICNSS_GENL_CMD_MAX: u32 = 2 as u32;

// enum icnss_bdf_type
pub const ICNSS_BDF_BIN: u32 = 0 as u32;
pub const ICNSS_BDF_ELF: u32 = 1 as u32;
pub const ICNSS_BDF_REGDB: u32 = 4 as u32;

// enum icnss_driver_event_type
pub const ICNSS_DRIVER_EVENT_SERVER_ARRIVE: u32 = 0 as u32;
pub const ICNSS_DRIVER_EVENT_SERVER_EXIT: u32 = 1 as u32;
pub const ICNSS_DRIVER_EVENT_FW_READY_IND: u32 = 2 as u32;
pub const ICNSS_DRIVER_EVENT_REGISTER_DRIVER: u32 = 3 as u32;
pub const ICNSS_DRIVER_EVENT_UNREGISTER_DRIVER: u32 = 4 as u32;
pub const ICNSS_DRIVER_EVENT_PD_SERVICE_DOWN: u32 = 5 as u32;
pub const ICNSS_DRIVER_EVENT_FW_EARLY_CRASH_IND: u32 = 6 as u32;
pub const ICNSS_DRIVER_EVENT_IDLE_SHUTDOWN: u32 = 7 as u32;
pub const ICNSS_DRIVER_EVENT_IDLE_RESTART: u32 = 8 as u32;
pub const ICNSS_DRIVER_EVENT_FW_INIT_DONE_IND: u32 = 9 as u32;
pub const ICNSS_DRIVER_EVENT_QDSS_TRACE_REQ_MEM: u32 = 10 as u32;
pub const ICNSS_DRIVER_EVENT_QDSS_TRACE_SAVE: u32 = 11 as u32;
pub const ICNSS_DRIVER_EVENT_QDSS_TRACE_FREE: u32 = 12 as u32;
pub const ICNSS_DRIVER_EVENT_M3_DUMP_UPLOAD_REQ: u32 = 13 as u32;
pub const ICNSS_DRIVER_EVENT_IMS_WFC_CALL_IND: u32 = 14 as u32;
pub const ICNSS_DRIVER_EVENT_WLFW_TWT_CFG_IND: u32 = 15 as u32;
pub const ICNSS_DRIVER_EVENT_QDSS_TRACE_REQ_DATA: u32 = 16 as u32;
pub const ICNSS_DRIVER_EVENT_SUBSYS_RESTART_LEVEL: u32 = 17 as u32;
pub const ICNSS_DRIVER_EVENT_XO_TRIM_IND: u32 = 18 as u32;
pub const ICNSS_DRIVER_EVENT_MAX: u32 = 19 as u32;

// enum icnss_driver_mode
pub const ICNSS_MISSION: u32 = 0 as u32;
pub const ICNSS_FTM: u32 = 1 as u32;
pub const ICNSS_EPPING: u32 = 2 as u32;
pub const ICNSS_WALTEST: u32 = 3 as u32;
pub const ICNSS_OFF: u32 = 4 as u32;
pub const ICNSS_CCPM: u32 = 5 as u32;
pub const ICNSS_QVIT: u32 = 6 as u32;
pub const ICNSS_CALIBRATION: u32 = 7 as u32;

// enum icnss_driver_state
pub const ICNSS_WLFW_CONNECTED: u32 = 0 as u32;
pub const ICNSS_POWER_ON: u32 = 1 as u32;
pub const ICNSS_FW_READY: u32 = 2 as u32;
pub const ICNSS_DRIVER_PROBED: u32 = 3 as u32;
pub const ICNSS_FW_TEST_MODE: u32 = 4 as u32;
pub const ICNSS_PM_SUSPEND: u32 = 5 as u32;
pub const ICNSS_PM_SUSPEND_NOIRQ: u32 = 6 as u32;
pub const ICNSS_SSR_REGISTERED: u32 = 7 as u32;
pub const ICNSS_PDR_REGISTERED: u32 = 8 as u32;
pub const ICNSS_PD_RESTART: u32 = 9 as u32;
pub const ICNSS_WLFW_EXISTS: u32 = 10 as u32;
pub const ICNSS_SHUTDOWN_DONE: u32 = 11 as u32;
pub const ICNSS_HOST_TRIGGERED_PDR: u32 = 12 as u32;
pub const ICNSS_FW_DOWN: u32 = 13 as u32;
pub const ICNSS_DRIVER_UNLOADING: u32 = 14 as u32;
pub const ICNSS_REJUVENATE: u32 = 15 as u32;
pub const ICNSS_MODE_ON: u32 = 16 as u32;
pub const ICNSS_BLOCK_SHUTDOWN: u32 = 17 as u32;
pub const ICNSS_PDR: u32 = 18 as u32;
pub const ICNSS_IMS_CONNECTED: u32 = 19 as u32;
pub const ICNSS_DEL_SERVER: u32 = 20 as u32;
pub const ICNSS_COLD_BOOT_CAL: u32 = 21 as u32;
pub const ICNSS_QMI_DMS_CONNECTED: u32 = 22 as u32;
pub const ICNSS_SLATE_SSR_REGISTERED: u32 = 23 as u32;
pub const ICNSS_SLATE_UP: u32 = 24 as u32;
pub const ICNSS_SLATE_READY: u32 = 25 as u32;
pub const ICNSS_LOW_POWER: u32 = 26 as u32;
pub const ICNSS_SOC_WAKE_DONE: u32 = 27 as u32;
pub const ICNSS_REBOOT_REGISTERED: u32 = 28 as u32;

// enum icnss_fw_caps
pub const ICNSS_FW_CAP_CE_CMN_CFG_SUPPORT: u32 = 0 as u32;
pub const ICNSS_FW_CAP_DIRECT_REFILL_SUPPORT: u32 = 1 as u32;

// enum icnss_pdr_cause_index
pub const ICNSS_FW_CRASH: u32 = 0 as u32;
pub const ICNSS_ROOT_PD_CRASH: u32 = 1 as u32;
pub const ICNSS_ROOT_PD_SHUTDOWN: u32 = 2 as u32;
pub const ICNSS_HOST_ERROR: u32 = 3 as u32;

// enum icnss_phy_he_channel_width_cap
pub const ICNSS_PHY_HE_CHANNEL_WIDTH_CAP_UNSPECIFIED: u32 = 0 as u32;
pub const ICNSS_PHY_HE_CHANNEL_WIDTH_CAP_80MHZ: u32 = 1 as u32;
pub const ICNSS_PHY_HE_CHANNEL_WIDTH_CAP_160MHZ: u32 = 2 as u32;
pub const ICNSS_PHY_HE_CHANNEL_WIDTH_CAP_MAX_VAL: u32 = 3 as u32;

// enum icnss_phy_qam_cap
pub const ICNSS_PHY_QAM_CAP_UNSPECIFIED: u32 = 0 as u32;
pub const ICNSS_PHY_QAM_CAP_1K: u32 = 1 as u32;
pub const ICNSS_PHY_QAM_CAP_4K: u32 = 2 as u32;
pub const ICNSS_PHY_QAM_CAP_MAX_VAL: u32 = 3 as u32;

// enum icnss_rd_card_chain_cap
pub const ICNSS_RD_CARD_CHAIN_CAP_UNSPECIFIED: u32 = 0 as u32;
pub const ICNSS_RD_CARD_CHAIN_CAP_1x1: u32 = 1 as u32;
pub const ICNSS_RD_CARD_CHAIN_CAP_2x2: u32 = 2 as u32;
pub const ICNSS_RD_CARD_CHAIN_CAP_MAX_VAL: u32 = 3 as u32;

// enum icnss_smp2p_msg_id
pub const ICNSS_RESET_MSG: u32 = 0 as u32;
pub const ICNSS_POWER_SAVE_ENTER: u32 = 1 as u32;
pub const ICNSS_POWER_SAVE_EXIT: u32 = 2 as u32;
pub const ICNSS_TRIGGER_SSR: u32 = 3 as u32;
pub const ICNSS_SOC_WAKE_REQ: u32 = 4 as u32;
pub const ICNSS_SOC_WAKE_REL: u32 = 5 as u32;
pub const ICNSS_PCI_EP_POWER_SAVE_ENTER: u32 = 6 as u32;
pub const ICNSS_PCI_EP_POWER_SAVE_EXIT: u32 = 7 as u32;

// enum icnss_soc_wake_event_type
pub const ICNSS_SOC_WAKE_REQUEST_EVENT: u32 = 0 as u32;
pub const ICNSS_SOC_WAKE_RELEASE_EVENT: u32 = 1 as u32;
pub const ICNSS_SOC_WAKE_EVENT_MAX: u32 = 2 as u32;

// enum icnss_tcs_seq
pub const ICNSS_TCS_UP_SEQ: u32 = 0 as u32;
pub const ICNSS_TCS_DOWN_SEQ: u32 = 1 as u32;
pub const ICNSS_TCS_ALL_SEQ: u32 = 2 as u32;

// enum icnss_uevent
pub const ICNSS_UEVENT_FW_CRASHED: u32 = 0 as u32;
pub const ICNSS_UEVENT_FW_DOWN: u32 = 1 as u32;
pub const ICNSS_UEVENT_HANG_DATA: u32 = 2 as u32;
pub const ICNSS_UEVENT_SMMU_FAULT: u32 = 3 as u32;

// enum icnss_vreg_param
pub const ICNSS_VREG_VOLTAGE: u32 = 0 as u32;
pub const ICNSS_VREG_MODE: u32 = 1 as u32;
pub const ICNSS_VREG_ENABLE: u32 = 2 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum power_supply_property
pub const POWER_SUPPLY_PROP_STATUS: u32 = 0 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_TYPE: u32 = 1 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_TYPES: u32 = 2 as u32;
pub const POWER_SUPPLY_PROP_HEALTH: u32 = 3 as u32;
pub const POWER_SUPPLY_PROP_PRESENT: u32 = 4 as u32;
pub const POWER_SUPPLY_PROP_ONLINE: u32 = 5 as u32;
pub const POWER_SUPPLY_PROP_AUTHENTIC: u32 = 6 as u32;
pub const POWER_SUPPLY_PROP_TECHNOLOGY: u32 = 7 as u32;
pub const POWER_SUPPLY_PROP_CYCLE_COUNT: u32 = 8 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_MAX: u32 = 9 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_MIN: u32 = 10 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_MAX_DESIGN: u32 = 11 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_MIN_DESIGN: u32 = 12 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_NOW: u32 = 13 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_AVG: u32 = 14 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_OCV: u32 = 15 as u32;
pub const POWER_SUPPLY_PROP_VOLTAGE_BOOT: u32 = 16 as u32;
pub const POWER_SUPPLY_PROP_CURRENT_MAX: u32 = 17 as u32;
pub const POWER_SUPPLY_PROP_CURRENT_NOW: u32 = 18 as u32;
pub const POWER_SUPPLY_PROP_CURRENT_AVG: u32 = 19 as u32;
pub const POWER_SUPPLY_PROP_CURRENT_BOOT: u32 = 20 as u32;
pub const POWER_SUPPLY_PROP_POWER_NOW: u32 = 21 as u32;
pub const POWER_SUPPLY_PROP_POWER_AVG: u32 = 22 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_FULL_DESIGN: u32 = 23 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_EMPTY_DESIGN: u32 = 24 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_FULL: u32 = 25 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_EMPTY: u32 = 26 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_NOW: u32 = 27 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_AVG: u32 = 28 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_COUNTER: u32 = 29 as u32;
pub const POWER_SUPPLY_PROP_CONSTANT_CHARGE_CURRENT: u32 = 30 as u32;
pub const POWER_SUPPLY_PROP_CONSTANT_CHARGE_CURRENT_MAX: u32 = 31 as u32;
pub const POWER_SUPPLY_PROP_CONSTANT_CHARGE_VOLTAGE: u32 = 32 as u32;
pub const POWER_SUPPLY_PROP_CONSTANT_CHARGE_VOLTAGE_MAX: u32 = 33 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_CONTROL_LIMIT: u32 = 34 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_CONTROL_LIMIT_MAX: u32 = 35 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_CONTROL_START_THRESHOLD: u32 = 36 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_CONTROL_END_THRESHOLD: u32 = 37 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_BEHAVIOUR: u32 = 38 as u32;
pub const POWER_SUPPLY_PROP_INPUT_CURRENT_LIMIT: u32 = 39 as u32;
pub const POWER_SUPPLY_PROP_INPUT_VOLTAGE_LIMIT: u32 = 40 as u32;
pub const POWER_SUPPLY_PROP_INPUT_POWER_LIMIT: u32 = 41 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_FULL_DESIGN: u32 = 42 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_EMPTY_DESIGN: u32 = 43 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_FULL: u32 = 44 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_EMPTY: u32 = 45 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_NOW: u32 = 46 as u32;
pub const POWER_SUPPLY_PROP_ENERGY_AVG: u32 = 47 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY: u32 = 48 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY_ALERT_MIN: u32 = 49 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY_ALERT_MAX: u32 = 50 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY_ERROR_MARGIN: u32 = 51 as u32;
pub const POWER_SUPPLY_PROP_CAPACITY_LEVEL: u32 = 52 as u32;
pub const POWER_SUPPLY_PROP_TEMP: u32 = 53 as u32;
pub const POWER_SUPPLY_PROP_TEMP_MAX: u32 = 54 as u32;
pub const POWER_SUPPLY_PROP_TEMP_MIN: u32 = 55 as u32;
pub const POWER_SUPPLY_PROP_TEMP_ALERT_MIN: u32 = 56 as u32;
pub const POWER_SUPPLY_PROP_TEMP_ALERT_MAX: u32 = 57 as u32;
pub const POWER_SUPPLY_PROP_TEMP_AMBIENT: u32 = 58 as u32;
pub const POWER_SUPPLY_PROP_TEMP_AMBIENT_ALERT_MIN: u32 = 59 as u32;
pub const POWER_SUPPLY_PROP_TEMP_AMBIENT_ALERT_MAX: u32 = 60 as u32;
pub const POWER_SUPPLY_PROP_TIME_TO_EMPTY_NOW: u32 = 61 as u32;
pub const POWER_SUPPLY_PROP_TIME_TO_EMPTY_AVG: u32 = 62 as u32;
pub const POWER_SUPPLY_PROP_TIME_TO_FULL_NOW: u32 = 63 as u32;
pub const POWER_SUPPLY_PROP_TIME_TO_FULL_AVG: u32 = 64 as u32;
pub const POWER_SUPPLY_PROP_TYPE: u32 = 65 as u32;
pub const POWER_SUPPLY_PROP_USB_TYPE: u32 = 66 as u32;
pub const POWER_SUPPLY_PROP_SCOPE: u32 = 67 as u32;
pub const POWER_SUPPLY_PROP_PRECHARGE_CURRENT: u32 = 68 as u32;
pub const POWER_SUPPLY_PROP_CHARGE_TERM_CURRENT: u32 = 69 as u32;
pub const POWER_SUPPLY_PROP_CALIBRATE: u32 = 70 as u32;
pub const POWER_SUPPLY_PROP_MANUFACTURE_YEAR: u32 = 71 as u32;
pub const POWER_SUPPLY_PROP_MANUFACTURE_MONTH: u32 = 72 as u32;
pub const POWER_SUPPLY_PROP_MANUFACTURE_DAY: u32 = 73 as u32;
pub const POWER_SUPPLY_PROP_INTERNAL_RESISTANCE: u32 = 74 as u32;
pub const POWER_SUPPLY_PROP_STATE_OF_HEALTH: u32 = 75 as u32;
pub const POWER_SUPPLY_PROP_LOAD_SWITCH: u32 = 76 as u32;
pub const POWER_SUPPLY_PROP_MODEL_NAME: u32 = 77 as u32;
pub const POWER_SUPPLY_PROP_MANUFACTURER: u32 = 78 as u32;
pub const POWER_SUPPLY_PROP_SERIAL_NUMBER: u32 = 79 as u32;

// enum qcom_ssr_notify_type
pub const QCOM_SSR_BEFORE_POWERUP: u32 = 0 as u32;
pub const QCOM_SSR_AFTER_POWERUP: u32 = 1 as u32;
pub const QCOM_SSR_BEFORE_SHUTDOWN: u32 = 2 as u32;
pub const QCOM_SSR_AFTER_SHUTDOWN: u32 = 3 as u32;

// enum smp2p_out_entry
pub const ICNSS_SMP2P_OUT_POWER_SAVE: u32 = 0 as u32;
pub const ICNSS_SMP2P_OUT_SOC_WAKE: u32 = 1 as u32;
pub const ICNSS_SMP2P_OUT_EP_POWER_SAVE: u32 = 2 as u32;
pub const ICNSS_SMP2P_OUT_MAX: u32 = 3 as u32;

// enum wfc_media_quality_v01
pub const WFC_MEDIA_QUALITY_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WFC_MEDIA_QUAL_NOT_AVAILABLE_V01: i32 = 0 as i32;
pub const WFC_MEDIA_QUAL_BAD_V01: i32 = 1 as i32;
pub const WFC_MEDIA_QUAL_GOOD_V01: i32 = 2 as i32;
pub const WFC_MEDIA_QUAL_EXCELLENT_V01: i32 = 3 as i32;
pub const WFC_MEDIA_QUALITY_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_bmps_state_enum_v01
pub const WLFW_BMPS_STATE_ENUM_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_WLFW_BMPS_ENABLE_V01: i32 = 0 as i32;
pub const QMI_WLFW_BMPS_DISABLE_V01: i32 = 1 as i32;
pub const WLFW_BMPS_STATE_ENUM_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_cal_temp_id_enum_v01
pub const WLFW_CAL_TEMP_ID_ENUM_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_WLFW_CAL_TEMP_IDX_0_V01: i32 = 0 as i32;
pub const QMI_WLFW_CAL_TEMP_IDX_1_V01: i32 = 1 as i32;
pub const QMI_WLFW_CAL_TEMP_IDX_2_V01: i32 = 2 as i32;
pub const QMI_WLFW_CAL_TEMP_IDX_3_V01: i32 = 3 as i32;
pub const QMI_WLFW_CAL_TEMP_IDX_4_V01: i32 = 4 as i32;
pub const WLFW_CAL_TEMP_ID_ENUM_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_driver_mode_enum_v01
pub const WLFW_DRIVER_MODE_ENUM_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_WLFW_MISSION_V01: i32 = 0 as i32;
pub const QMI_WLFW_FTM_V01: i32 = 1 as i32;
pub const QMI_WLFW_EPPING_V01: i32 = 2 as i32;
pub const QMI_WLFW_WALTEST_V01: i32 = 3 as i32;
pub const QMI_WLFW_OFF_V01: i32 = 4 as i32;
pub const QMI_WLFW_CCPM_V01: i32 = 5 as i32;
pub const QMI_WLFW_QVIT_V01: i32 = 6 as i32;
pub const QMI_WLFW_CALIBRATION_V01: i32 = 7 as i32;
pub const QMI_WLFW_FTM_CALIBRATION_V01: i32 = 10 as i32;
pub const WLFW_DRIVER_MODE_ENUM_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_he_channel_width_cap_v01
pub const WLFW_HE_CHANNEL_WIDTH_CAP_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WLFW_PHY_HE_CHANNEL_WIDTH_CAP_UNSPECIFIED_V01: i32 = 0 as i32;
pub const WLFW_PHY_HE_CHANNEL_WIDTH_CAP_80MHZ_V01: i32 = 1 as i32;
pub const WLFW_PHY_HE_CHANNEL_WIDTH_CAP_160MHZ_V01: i32 = 2 as i32;
pub const WLFW_HE_CHANNEL_WIDTH_CAP_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_host_build_type_v01
pub const WLFW_HOST_BUILD_TYPE_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_HOST_BUILD_TYPE_UNSPECIFIED_V01: i32 = 0 as i32;
pub const QMI_HOST_BUILD_TYPE_PRIMARY_V01: i32 = 1 as i32;
pub const QMI_HOST_BUILD_TYPE_SECONDARY_V01: i32 = 2 as i32;
pub const WLFW_HOST_BUILD_TYPE_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_m3_segment_type_v01
pub const WLFW_M3_SEGMENT_TYPE_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_M3_SEGMENT_INVALID_V01: i32 = 0 as i32;
pub const QMI_M3_SEGMENT_PHYAREG_V01: i32 = 1 as i32;
pub const QMI_M3_SEGMENT_PHYDBG_V01: i32 = 2 as i32;
pub const QMI_M3_SEGMENT_WMAC0_REG_V01: i32 = 3 as i32;
pub const QMI_M3_SEGMENT_WCSSDBG_V01: i32 = 4 as i32;
pub const QMI_M3_SEGMENT_PHYAPDMEM_V01: i32 = 5 as i32;
pub const QMI_M3_SEGMENT_MAX_V01: i32 = 6 as i32;
pub const WLFW_M3_SEGMENT_TYPE_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_mem_type_enum_v01
pub const WLFW_MEM_TYPE_ENUM_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_WLFW_MEM_TYPE_MSA_V01: i32 = 0 as i32;
pub const QMI_WLFW_MEM_TYPE_DDR_V01: i32 = 1 as i32;
pub const QMI_WLFW_MEM_BDF_V01: i32 = 2 as i32;
pub const QMI_WLFW_MEM_M3_V01: i32 = 3 as i32;
pub const QMI_WLFW_MEM_CAL_V01: i32 = 4 as i32;
pub const QMI_WLFW_MEM_DPD_V01: i32 = 5 as i32;
pub const QMI_WLFW_MEM_QDSS_V01: i32 = 6 as i32;
pub const QMI_WLFW_MEM_HANG_DATA_V01: i32 = 7 as i32;
pub const QMI_WLFW_MLO_GLOBAL_MEM_V01: i32 = 8 as i32;
pub const QMI_WLFW_PAGEABLE_MEM_V01: i32 = 9 as i32;
pub const QMI_WLFW_AFC_MEM_V01: i32 = 10 as i32;
pub const QMI_WLFW_MEM_LPASS_SHARED_V01: i32 = 11 as i32;
pub const QMI_WLFW_MEM_CALDB_SEG_V01: i32 = 12 as i32;
pub const WLFW_MEM_TYPE_ENUM_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_misc_req_enum_v01
pub const WLFW_MISC_REQ_ENUM_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WLFW_REQ_BT_DUMP_V01: i32 = 0 as i32;
pub const WLFW_REQ_XO_TRIM_SUCCESS_V01: i32 = 1 as i32;
pub const WLFW_REQ_XO_TRIM_FAIL_V01: i32 = 2 as i32;
pub const WLFW_MISC_REQ_ENUM_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_phy_qam_cap_v01
pub const WLFW_PHY_QAM_CAP_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WLFW_PHY_QAM_CAP_UNSPECIFIED_V01: i32 = 0 as i32;
pub const WLFW_PHY_QAM_CAP_1K_V01: i32 = 1 as i32;
pub const WLFW_PHY_QAM_CAP_4K_V01: i32 = 2 as i32;
pub const WLFW_PHY_QAM_CAP_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_pipedir_enum_v01
pub const WLFW_PIPEDIR_ENUM_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_WLFW_PIPEDIR_NONE_V01: i32 = 0 as i32;
pub const QMI_WLFW_PIPEDIR_IN_V01: i32 = 1 as i32;
pub const QMI_WLFW_PIPEDIR_OUT_V01: i32 = 2 as i32;
pub const QMI_WLFW_PIPEDIR_INOUT_V01: i32 = 3 as i32;
pub const WLFW_PIPEDIR_ENUM_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_power_save_mode_v01
pub const WLFW_POWER_SAVE_MODE_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WLFW_POWER_SAVE_ENTER_V01: i32 = 0 as i32;
pub const WLFW_POWER_SAVE_EXIT_V01: i32 = 1 as i32;
pub const WLFW_POWER_SAVE_MODE_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_qdss_trace_mode_enum_v01
pub const WLFW_QDSS_TRACE_MODE_ENUM_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_WLFW_QDSS_TRACE_OFF_V01: i32 = 0 as i32;
pub const QMI_WLFW_QDSS_TRACE_ON_V01: i32 = 1 as i32;
pub const WLFW_QDSS_TRACE_MODE_ENUM_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_qmi_param_value_v01
pub const WLFW_QMI_PARAM_VALUE_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_PARAM_INVALID_V01: i32 = 0 as i32;
pub const QMI_PARAM_ENABLE_V01: i32 = 1 as i32;
pub const QMI_PARAM_DISABLE_V01: i32 = 2 as i32;
pub const WLFW_QMI_PARAM_VALUE_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_rd_card_chain_cap_v01
pub const WLFW_RD_CARD_CHAIN_CAP_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WLFW_RD_CARD_CHAIN_CAP_UNSPECIFIED_V01: i32 = 0 as i32;
pub const WLFW_RD_CARD_CHAIN_CAP_1x1_V01: i32 = 1 as i32;
pub const WLFW_RD_CARD_CHAIN_CAP_2x2_V01: i32 = 2 as i32;
pub const WLFW_RD_CARD_CHAIN_CAP_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_soc_wake_enum_v01
pub const WLFW_SOC_WAKE_ENUM_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_WLFW_WAKE_REQUEST_V01: i32 = 0 as i32;
pub const QMI_WLFW_WAKE_RELEASE_V01: i32 = 1 as i32;
pub const WLFW_SOC_WAKE_ENUM_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_wfc_media_quality_v01
pub const WLFW_WFC_MEDIA_QUALITY_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_WLFW_WFC_MEDIA_QUAL_NOT_AVAILABLE_V01: i32 = 0 as i32;
pub const QMI_WLFW_WFC_MEDIA_QUAL_BAD_V01: i32 = 1 as i32;
pub const QMI_WLFW_WFC_MEDIA_QUAL_GOOD_V01: i32 = 2 as i32;
pub const QMI_WLFW_WFC_MEDIA_QUAL_EXCELLENT_V01: i32 = 3 as i32;
pub const WLFW_WFC_MEDIA_QUALITY_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_wlan_rf_subtype_v01
pub const WLFW_WLAN_RF_SUBTYPE_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WLFW_WLAN_RF_SLATE_V01: i32 = 0 as i32;
pub const WLFW_WLAN_RF_APACHE_V01: i32 = 1 as i32;
pub const WLFW_WLAN_RF_SUBTYPE_MAX_VAL_V01: i32 = 2147483647 as i32;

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
pub struct __anon_rec_0ee7718c78cb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0ee7718c78cb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0ee7718c78cb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0ee7718c78cb>()];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_29b4da7dcf86 {
    pub posted: u32, // offset=0
    pub processed: u32, // offset=4
    pub recovery_count: u32, // offset=8
}
unsafe impl Sync for __anon_rec_29b4da7dcf86 {}
const _: [(); 12] = [(); core::mem::size_of::<__anon_rec_29b4da7dcf86>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_29b4da7dcf86>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_29b4da7dcf86, posted)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_29b4da7dcf86, processed)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_29b4da7dcf86, recovery_count)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_451d66722a8a {
    pub posted: u32, // offset=0
    pub processed: u32, // offset=4
}
unsafe impl Sync for __anon_rec_451d66722a8a {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_451d66722a8a>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_451d66722a8a>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_451d66722a8a, posted)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_451d66722a8a, processed)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_460b079d8875 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_460b079d8875 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_460b079d8875>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_460b079d8875>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_460b07a55a23 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_460b07a55a23 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_460b07a55a23>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_460b07a55a23>()];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_56366065199a {
    pub pdr_fw_crash: u32, // offset=0
    pub pdr_host_error: u32, // offset=4
    pub root_pd_crash: u32, // offset=8
    pub root_pd_shutdown: u32, // offset=12
}
unsafe impl Sync for __anon_rec_56366065199a {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_56366065199a>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_56366065199a>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_56366065199a, pdr_fw_crash)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_56366065199a, pdr_host_error)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_56366065199a, root_pd_crash)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_56366065199a, root_pd_shutdown)];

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

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_91b21beab416 {
    pub request: u32, // offset=0
    pub free: u32, // offset=4
    pub enable: u32, // offset=8
    pub disable: u32, // offset=12
}
unsafe impl Sync for __anon_rec_91b21beab416 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_91b21beab416>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_91b21beab416>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_91b21beab416, request)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_91b21beab416, free)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_91b21beab416, enable)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_91b21beab416, disable)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_93d6c60cfe0d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_93d6c60cfe0d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_93d6c60cfe0d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_93d6c60cfe0d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_93d6c610e6e4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_93d6c610e6e4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_93d6c610e6e4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_93d6c610e6e4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_93d6c6155292 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_93d6c6155292 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_93d6c6155292>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_93d6c6155292>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_93d6c6193b69 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_93d6c6193b69 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_93d6c6193b69>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_93d6c6193b69>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_93d6c61d2440 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_93d6c61d2440 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_93d6c61d2440>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_93d6c61d2440>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_93d6c61da717 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_93d6c61da717 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_93d6c61da717>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_93d6c61da717>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_93d6c6218fee {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_93d6c6218fee {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_93d6c6218fee>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_93d6c6218fee>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c7ffd199eb96 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c7ffd199eb96 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c7ffd199eb96>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c7ffd199eb96>()];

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

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ce_irq_list {
    pub irq: i32, // offset=0
    _pad_0: [u8; 4],
    pub handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, // offset=8
}
unsafe impl Sync for ce_irq_list {}
const _: [(); 16] = [(); core::mem::size_of::<ce_irq_list>()];
const _: [(); 8] = [(); core::mem::align_of::<ce_irq_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(ce_irq_list, irq)];
const _: [(); 8] = [(); core::mem::offset_of!(ce_irq_list, handler)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ce_svc_pipe_cfg {
    pub service_id: u32, // offset=0
    pub pipe_dir: u32, // offset=4
    pub pipe_num: u32, // offset=8
}
unsafe impl Sync for ce_svc_pipe_cfg {}
const _: [(); 12] = [(); core::mem::size_of::<ce_svc_pipe_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<ce_svc_pipe_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(ce_svc_pipe_cfg, service_id)];
const _: [(); 4] = [(); core::mem::offset_of!(ce_svc_pipe_cfg, pipe_dir)];
const _: [(); 8] = [(); core::mem::offset_of!(ce_svc_pipe_cfg, pipe_num)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ce_tgt_pipe_cfg {
    pub pipe_num: u32, // offset=0
    pub pipe_dir: u32, // offset=4
    pub nentries: u32, // offset=8
    pub nbytes_max: u32, // offset=12
    pub flags: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for ce_tgt_pipe_cfg {}
const _: [(); 24] = [(); core::mem::size_of::<ce_tgt_pipe_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<ce_tgt_pipe_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(ce_tgt_pipe_cfg, pipe_num)];
const _: [(); 4] = [(); core::mem::offset_of!(ce_tgt_pipe_cfg, pipe_dir)];
const _: [(); 8] = [(); core::mem::offset_of!(ce_tgt_pipe_cfg, nentries)];
const _: [(); 12] = [(); core::mem::offset_of!(ce_tgt_pipe_cfg, nbytes_max)];
const _: [(); 16] = [(); core::mem::offset_of!(ce_tgt_pipe_cfg, flags)];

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

// module-local | clang sizeof=1384 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_host_dump_meta_info {
    pub magic: u32, // offset=0
    pub version: u32, // offset=4
    pub chipset: u32, // offset=8
    pub total_entries: u32, // offset=12
    pub entry: [icnss_dump_entry; 114], // offset=16
}
unsafe impl Sync for cnss_host_dump_meta_info {}
const _: [(); 1384] = [(); core::mem::size_of::<cnss_host_dump_meta_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_host_dump_meta_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_host_dump_meta_info, magic)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_host_dump_meta_info, version)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_host_dump_meta_info, chipset)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_host_dump_meta_info, total_entries)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_host_dump_meta_info, entry)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_ssr_driver_dump_entry {
    pub region_name: [u8; 32], // offset=0
    pub buffer_pointer: *mut core::ffi::c_void, // offset=32
    pub buffer_size: u64, // offset=40
}
unsafe impl Sync for cnss_ssr_driver_dump_entry {}
const _: [(); 48] = [(); core::mem::size_of::<cnss_ssr_driver_dump_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_ssr_driver_dump_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_ssr_driver_dump_entry, region_name)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_ssr_driver_dump_entry, buffer_pointer)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_ssr_driver_dump_entry, buffer_size)];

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
pub struct component_ops {
    pub bind: Option<unsafe extern "C" fn(*mut device, *mut device, *mut core::ffi::c_void) -> i32>, // offset=0
    pub unbind: Option<unsafe extern "C" fn(*mut device, *mut device, *mut core::ffi::c_void)>, // offset=8
}
unsafe impl Sync for component_ops {}
const _: [(); 16] = [(); core::mem::size_of::<component_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<component_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(component_ops, bind)];
const _: [(); 8] = [(); core::mem::offset_of!(component_ops, unbind)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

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
    _pad_1: [u8; 48],
    pub suspend_noirq: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=112
    pub resume_noirq: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=120
    pub freeze_noirq: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=128
    pub thaw_noirq: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=136
    pub poweroff_noirq: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=144
    pub restore_noirq: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=152
    pub runtime_suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=160
    pub runtime_resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=168
    pub runtime_idle: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=176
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
const _: [(); 112] = [(); core::mem::offset_of!(dev_pm_ops, suspend_noirq)];
const _: [(); 120] = [(); core::mem::offset_of!(dev_pm_ops, resume_noirq)];
const _: [(); 128] = [(); core::mem::offset_of!(dev_pm_ops, freeze_noirq)];
const _: [(); 136] = [(); core::mem::offset_of!(dev_pm_ops, thaw_noirq)];
const _: [(); 144] = [(); core::mem::offset_of!(dev_pm_ops, poweroff_noirq)];
const _: [(); 152] = [(); core::mem::offset_of!(dev_pm_ops, restore_noirq)];
const _: [(); 160] = [(); core::mem::offset_of!(dev_pm_ops, runtime_suspend)];
const _: [(); 168] = [(); core::mem::offset_of!(dev_pm_ops, runtime_resume)];
const _: [(); 176] = [(); core::mem::offset_of!(dev_pm_ops, runtime_idle)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    pub kobj: kobject, // offset=0
    _pad_0: [u8; 648],
    pub of_node: *mut device_node, // offset=712
    _pad_1: [u8; 56],
    pub release: Option<unsafe extern "C" fn(*mut device)>, // offset=776
    _pad_2: [u8; 40],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];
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

// kernel-abi | clang sizeof=12 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_info {
    pub name: [u8; 10], // offset=0
    pub device_id: u16, // offset=10
}
unsafe impl Sync for device_info {}
const _: [(); 12] = [(); core::mem::size_of::<device_info>()];
const _: [(); 2] = [(); core::mem::align_of::<device_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_info, name)];
const _: [(); 10] = [(); core::mem::offset_of!(device_info, device_id)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 200],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_node, name)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dms_get_mac_address_req_msg_v01 {
    pub device: i32, // offset=0
}
unsafe impl Sync for dms_get_mac_address_req_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<dms_get_mac_address_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<dms_get_mac_address_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dms_get_mac_address_req_msg_v01, device)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dms_get_mac_address_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub mac_address_valid: u8, // offset=4
    _pad_0: [u8; 3],
    pub mac_address_len: u32, // offset=8
    pub mac_address: [u8; 8], // offset=12
}
unsafe impl Sync for dms_get_mac_address_resp_msg_v01 {}
const _: [(); 20] = [(); core::mem::size_of::<dms_get_mac_address_resp_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<dms_get_mac_address_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(dms_get_mac_address_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(dms_get_mac_address_resp_msg_v01, mac_address_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(dms_get_mac_address_resp_msg_v01, mac_address_len)];
const _: [(); 12] = [(); core::mem::offset_of!(dms_get_mac_address_resp_msg_v01, mac_address)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 24],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 144],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 8],
    pub llseek: Option<unsafe extern "C" fn(*mut file, i64, i32) -> i64>, // offset=16
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 64],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_3: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 16] = [(); core::mem::offset_of!(file_operations, llseek)];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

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

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_family {
    pub hdrsize: u32, // offset=0
    pub name: [u8; 16], // offset=4
    pub version: u32, // offset=20
    pub maxattr: u32, // offset=24
    _pad_0: [u8; 1],
    pub n_ops: u8, // offset=29
    _pad_1: [u8; 2],
    pub n_mcgrps: u8, // offset=32
    _pad_2: [u8; 7],
    pub policy: *const nla_policy, // offset=40
    _pad_3: [u8; 32],
    pub ops: *const genl_ops, // offset=80
    _pad_4: [u8; 16],
    pub mcgrps: *const genl_multicast_group, // offset=104
    pub module: *mut module, // offset=112
    _pad_5: [u8; 24],
    pub id: i32, // offset=144
    _pad_6: [u8; 12],
}
unsafe impl Sync for genl_family {}
const _: [(); 160] = [(); core::mem::size_of::<genl_family>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_family>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_family, hdrsize)];
const _: [(); 4] = [(); core::mem::offset_of!(genl_family, name)];
const _: [(); 20] = [(); core::mem::offset_of!(genl_family, version)];
const _: [(); 24] = [(); core::mem::offset_of!(genl_family, maxattr)];
const _: [(); 29] = [(); core::mem::offset_of!(genl_family, n_ops)];
const _: [(); 32] = [(); core::mem::offset_of!(genl_family, n_mcgrps)];
const _: [(); 40] = [(); core::mem::offset_of!(genl_family, policy)];
const _: [(); 80] = [(); core::mem::offset_of!(genl_family, ops)];
const _: [(); 104] = [(); core::mem::offset_of!(genl_family, mcgrps)];
const _: [(); 112] = [(); core::mem::offset_of!(genl_family, module)];
const _: [(); 144] = [(); core::mem::offset_of!(genl_family, id)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct genl_info {
    _pad_0: [u8; 104],
}
unsafe impl Sync for genl_info {}
const _: [(); 104] = [(); core::mem::size_of::<genl_info>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_info>()];

// kernel-abi | clang sizeof=17 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_multicast_group {
    pub name: [u8; 16], // offset=0
    _pad_0: [u8; 1],
}
unsafe impl Sync for genl_multicast_group {}
const _: [(); 17] = [(); core::mem::size_of::<genl_multicast_group>()];
const _: [(); 1] = [(); core::mem::align_of::<genl_multicast_group>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_multicast_group, name)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_ops {
    pub doit: Option<unsafe extern "C" fn(*mut sk_buff, *mut genl_info) -> i32>, // offset=0
    _pad_0: [u8; 36],
    pub cmd: u8, // offset=44
    _pad_1: [u8; 3],
}
unsafe impl Sync for genl_ops {}
const _: [(); 48] = [(); core::mem::size_of::<genl_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_ops, doit)];
const _: [(); 44] = [(); core::mem::offset_of!(genl_ops, cmd)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icc_path { _opaque: [u8; 0] }
unsafe impl Sync for icc_path {}

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_battery_level {
    pub lower_battery_threshold: i32, // offset=0
    pub ldo_voltage: i32, // offset=4
}
unsafe impl Sync for icnss_battery_level {}
const _: [(); 8] = [(); core::mem::size_of::<icnss_battery_level>()];
const _: [(); 4] = [(); core::mem::align_of::<icnss_battery_level>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_battery_level, lower_battery_threshold)];
const _: [(); 4] = [(); core::mem::offset_of!(icnss_battery_level, ldo_voltage)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_bus_bw_cfg {
    pub avg_bw: u32, // offset=0
    pub peak_bw: u32, // offset=4
}
unsafe impl Sync for icnss_bus_bw_cfg {}
const _: [(); 8] = [(); core::mem::size_of::<icnss_bus_bw_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<icnss_bus_bw_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_bus_bw_cfg, avg_bw)];
const _: [(); 4] = [(); core::mem::offset_of!(icnss_bus_bw_cfg, peak_bw)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_bus_bw_info {
    pub list: list_head, // offset=0
    pub icc_name: *const u8, // offset=16
    pub icc_path: *mut icc_path, // offset=24
    pub cfg_table: *mut icnss_bus_bw_cfg, // offset=32
}
unsafe impl Sync for icnss_bus_bw_info {}
const _: [(); 40] = [(); core::mem::size_of::<icnss_bus_bw_info>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_bus_bw_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_bus_bw_info, list)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_bus_bw_info, icc_name)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_bus_bw_info, icc_path)];
const _: [(); 32] = [(); core::mem::offset_of!(icnss_bus_bw_info, cfg_table)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct icnss_ce_cmn_register_config {
    _pad_0: [u8; 12],
}
unsafe impl Sync for icnss_ce_cmn_register_config {}
const _: [(); 12] = [(); core::mem::size_of::<icnss_ce_cmn_register_config>()];
const _: [(); 4] = [(); core::mem::align_of::<icnss_ce_cmn_register_config>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_clk_cfg {
    pub name: *const u8, // offset=0
    pub freq: u32, // offset=8
    pub required: u32, // offset=12
}
unsafe impl Sync for icnss_clk_cfg {}
const _: [(); 16] = [(); core::mem::size_of::<icnss_clk_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_clk_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_clk_cfg, name)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_clk_cfg, freq)];
const _: [(); 12] = [(); core::mem::offset_of!(icnss_clk_cfg, required)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_clk_info {
    pub list: list_head, // offset=0
    pub clk: *mut clk, // offset=16
    pub cfg: icnss_clk_cfg, // offset=24
    pub enabled: u32, // offset=40
    _pad_0: [u8; 4],
}
unsafe impl Sync for icnss_clk_info {}
const _: [(); 48] = [(); core::mem::size_of::<icnss_clk_info>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_clk_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_clk_info, list)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_clk_info, clk)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_clk_info, cfg)];
const _: [(); 40] = [(); core::mem::offset_of!(icnss_clk_info, enabled)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_control_params {
    pub quirks: u64, // offset=0
    pub qmi_timeout: u32, // offset=8
    pub bdf_type: u32, // offset=12
}
unsafe impl Sync for icnss_control_params {}
const _: [(); 16] = [(); core::mem::size_of::<icnss_control_params>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_control_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_control_params, quirks)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_control_params, qmi_timeout)];
const _: [(); 12] = [(); core::mem::offset_of!(icnss_control_params, bdf_type)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_cpr_info {
    pub vreg_ol_cpr: *const u8, // offset=0
    pub voltage: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for icnss_cpr_info {}
const _: [(); 16] = [(); core::mem::size_of::<icnss_cpr_info>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_cpr_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_cpr_info, vreg_ol_cpr)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_cpr_info, voltage)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_dev_mem_info {
    pub start: u64, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for icnss_dev_mem_info {}
const _: [(); 16] = [(); core::mem::size_of::<icnss_dev_mem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_dev_mem_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_dev_mem_info, start)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_dev_mem_info, size)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union icnss_device_group_devres {
    pub group: *const attribute_group,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for icnss_device_group_devres {}
const _: [(); 8] = [(); core::mem::size_of::<icnss_device_group_devres>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_device_group_devres>()];

// module-local | clang sizeof=8 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_dms_data {
    pub mac_valid: u8, // offset=0
    pub nv_mac_not_prov: u8, // offset=1
    pub mac: [u8; 6], // offset=2
}
unsafe impl Sync for icnss_dms_data {}
const _: [(); 8] = [(); core::mem::size_of::<icnss_dms_data>()];
const _: [(); 1] = [(); core::mem::align_of::<icnss_dms_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_dms_data, mac_valid)];
const _: [(); 1] = [(); core::mem::offset_of!(icnss_dms_data, nv_mac_not_prov)];
const _: [(); 2] = [(); core::mem::offset_of!(icnss_dms_data, mac)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_driver_event {
    pub list: list_head, // offset=0
    pub r#type: u32, // offset=16
    pub sync: bool, // offset=20
    _pad_0: [u8; 3],
    pub complete: completion, // offset=24
    pub ret: i32, // offset=56
    _pad_1: [u8; 4],
    pub data: *mut core::ffi::c_void, // offset=64
}
unsafe impl Sync for icnss_driver_event {}
const _: [(); 72] = [(); core::mem::size_of::<icnss_driver_event>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_driver_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_driver_event, list)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_driver_event, r#type)];
const _: [(); 20] = [(); core::mem::offset_of!(icnss_driver_event, sync)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_driver_event, complete)];
const _: [(); 56] = [(); core::mem::offset_of!(icnss_driver_event, ret)];
const _: [(); 64] = [(); core::mem::offset_of!(icnss_driver_event, data)];

// kernel-abi | clang sizeof=304 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_driver_ops {
    _pad_0: [u8; 8],
    pub dev_info: *mut device_info, // offset=8
    _pad_1: [u8; 160],
    pub probe: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=176
    pub remove: Option<unsafe extern "C" fn(*mut device)>, // offset=184
    pub shutdown: Option<unsafe extern "C" fn(*mut device)>, // offset=192
    pub reinit: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=200
    _pad_2: [u8; 8],
    pub pm_suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=216
    pub pm_resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=224
    pub suspend_noirq: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=232
    pub resume_noirq: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=240
    pub runtime_suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=248
    pub runtime_resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=256
    pub uevent: Option<unsafe extern "C" fn(*mut device, *mut icnss_uevent_data) -> i32>, // offset=264
    pub idle_shutdown: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=272
    pub idle_restart: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=280
    pub collect_driver_dump: Option<unsafe extern "C" fn(*mut device, *mut cnss_ssr_driver_dump_entry, *mut u64) -> i32>, // offset=288
    pub set_therm_cdev_state: Option<unsafe extern "C" fn(*mut device, u64, i32) -> i32>, // offset=296
}
unsafe impl Sync for icnss_driver_ops {}
const _: [(); 304] = [(); core::mem::size_of::<icnss_driver_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_driver_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_driver_ops, dev_info)];
const _: [(); 176] = [(); core::mem::offset_of!(icnss_driver_ops, probe)];
const _: [(); 184] = [(); core::mem::offset_of!(icnss_driver_ops, remove)];
const _: [(); 192] = [(); core::mem::offset_of!(icnss_driver_ops, shutdown)];
const _: [(); 200] = [(); core::mem::offset_of!(icnss_driver_ops, reinit)];
const _: [(); 216] = [(); core::mem::offset_of!(icnss_driver_ops, pm_suspend)];
const _: [(); 224] = [(); core::mem::offset_of!(icnss_driver_ops, pm_resume)];
const _: [(); 232] = [(); core::mem::offset_of!(icnss_driver_ops, suspend_noirq)];
const _: [(); 240] = [(); core::mem::offset_of!(icnss_driver_ops, resume_noirq)];
const _: [(); 248] = [(); core::mem::offset_of!(icnss_driver_ops, runtime_suspend)];
const _: [(); 256] = [(); core::mem::offset_of!(icnss_driver_ops, runtime_resume)];
const _: [(); 264] = [(); core::mem::offset_of!(icnss_driver_ops, uevent)];
const _: [(); 272] = [(); core::mem::offset_of!(icnss_driver_ops, idle_shutdown)];
const _: [(); 280] = [(); core::mem::offset_of!(icnss_driver_ops, idle_restart)];
const _: [(); 288] = [(); core::mem::offset_of!(icnss_driver_ops, collect_driver_dump)];
const _: [(); 296] = [(); core::mem::offset_of!(icnss_driver_ops, set_therm_cdev_state)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_dump_entry {
    pub r#type: i32, // offset=0
    pub entry_start: u32, // offset=4
    pub entry_num: u32, // offset=8
}
unsafe impl Sync for icnss_dump_entry {}
const _: [(); 12] = [(); core::mem::size_of::<icnss_dump_entry>()];
const _: [(); 4] = [(); core::mem::align_of::<icnss_dump_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_dump_entry, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(icnss_dump_entry, entry_start)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_dump_entry, entry_num)];

// module-local | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_event_pd_service_down_data {
    pub crashed: bool, // offset=0
    pub fw_rejuvenate: bool, // offset=1
}
unsafe impl Sync for icnss_event_pd_service_down_data {}
const _: [(); 2] = [(); core::mem::size_of::<icnss_event_pd_service_down_data>()];
const _: [(); 1] = [(); core::mem::align_of::<icnss_event_pd_service_down_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_event_pd_service_down_data, crashed)];
const _: [(); 1] = [(); core::mem::offset_of!(icnss_event_pd_service_down_data, fw_rejuvenate)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_event_server_arrive_data {
    pub node: u32, // offset=0
    pub port: u32, // offset=4
}
unsafe impl Sync for icnss_event_server_arrive_data {}
const _: [(); 8] = [(); core::mem::size_of::<icnss_event_server_arrive_data>()];
const _: [(); 4] = [(); core::mem::align_of::<icnss_event_server_arrive_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_event_server_arrive_data, node)];
const _: [(); 4] = [(); core::mem::offset_of!(icnss_event_server_arrive_data, port)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_fw_mem {
    pub size: u64, // offset=0
    pub va: *mut core::ffi::c_void, // offset=8
    pub pa: u64, // offset=16
    pub valid: u8, // offset=24
    _pad_0: [u8; 3],
    pub r#type: u32, // offset=28
    pub attrs: u64, // offset=32
}
unsafe impl Sync for icnss_fw_mem {}
const _: [(); 40] = [(); core::mem::size_of::<icnss_fw_mem>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_fw_mem>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_fw_mem, size)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_fw_mem, va)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_fw_mem, pa)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_fw_mem, valid)];
const _: [(); 28] = [(); core::mem::offset_of!(icnss_fw_mem, r#type)];
const _: [(); 32] = [(); core::mem::offset_of!(icnss_fw_mem, attrs)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_interconnect_cfg {
    pub list_head: list_head, // offset=0
    pub path_count: u32, // offset=16
    pub current_bw_vote: i32, // offset=20
    pub bus_bw_cfg_count: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for icnss_interconnect_cfg {}
const _: [(); 32] = [(); core::mem::size_of::<icnss_interconnect_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_interconnect_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_interconnect_cfg, list_head)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_interconnect_cfg, path_count)];
const _: [(); 20] = [(); core::mem::offset_of!(icnss_interconnect_cfg, current_bw_vote)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_interconnect_cfg, bus_bw_cfg_count)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_m3_segment {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub addr: u64, // offset=8
    pub size: u64, // offset=16
    pub name: [u8; 17], // offset=24
    _pad_1: [u8; 7],
}
unsafe impl Sync for icnss_m3_segment {}
const _: [(); 48] = [(); core::mem::size_of::<icnss_m3_segment>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_m3_segment>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_m3_segment, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_m3_segment, addr)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_m3_segment, size)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_m3_segment, name)];

// module-local | clang sizeof=488 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_m3_upload_segments_req_data {
    pub pdev_id: u32, // offset=0
    pub no_of_valid_segments: u32, // offset=4
    pub m3_segment: [icnss_m3_segment; 10], // offset=8
}
unsafe impl Sync for icnss_m3_upload_segments_req_data {}
const _: [(); 488] = [(); core::mem::size_of::<icnss_m3_upload_segments_req_data>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_m3_upload_segments_req_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_m3_upload_segments_req_data, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(icnss_m3_upload_segments_req_data, no_of_valid_segments)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_m3_upload_segments_req_data, m3_segment)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_mem_region_info {
    pub reg_addr: u64, // offset=0
    pub size: u32, // offset=8
    pub secure_flag: u8, // offset=12
    _pad_0: [u8; 3],
}
unsafe impl Sync for icnss_mem_region_info {}
const _: [(); 16] = [(); core::mem::size_of::<icnss_mem_region_info>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_mem_region_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_mem_region_info, reg_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_mem_region_info, size)];
const _: [(); 12] = [(); core::mem::offset_of!(icnss_mem_region_info, secure_flag)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_mem_seg {
    pub addr: u64, // offset=0
    pub size: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for icnss_mem_seg {}
const _: [(); 16] = [(); core::mem::size_of::<icnss_mem_seg>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_mem_seg>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_mem_seg, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_mem_seg, size)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_msi_config {
    pub total_vectors: i32, // offset=0
    pub total_users: i32, // offset=4
    pub users: *mut icnss_msi_user, // offset=8
}
unsafe impl Sync for icnss_msi_config {}
const _: [(); 16] = [(); core::mem::size_of::<icnss_msi_config>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_msi_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_msi_config, total_vectors)];
const _: [(); 4] = [(); core::mem::offset_of!(icnss_msi_config, total_users)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_msi_config, users)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_msi_user {
    pub name: *mut u8, // offset=0
    pub num_vectors: i32, // offset=8
    pub base_vector: u32, // offset=12
}
unsafe impl Sync for icnss_msi_user {}
const _: [(); 16] = [(); core::mem::size_of::<icnss_msi_user>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_msi_user>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_msi_user, name)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_msi_user, num_vectors)];
const _: [(); 12] = [(); core::mem::offset_of!(icnss_msi_user, base_vector)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_pinctrl_info {
    pub pinctrl: *mut pinctrl, // offset=0
    pub sw_ctrl: *mut pinctrl_state, // offset=8
    pub wlan_en_active: *mut pinctrl_state, // offset=16
    pub wlan_en_sleep: *mut pinctrl_state, // offset=24
    pub wlan_en_gpio: i32, // offset=32
    pub sw_ctrl_gpio: i32, // offset=36
    pub bt_en_gpio: i32, // offset=40
    _pad_0: [u8; 4],
}
unsafe impl Sync for icnss_pinctrl_info {}
const _: [(); 48] = [(); core::mem::size_of::<icnss_pinctrl_info>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_pinctrl_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_pinctrl_info, pinctrl)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_pinctrl_info, sw_ctrl)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_pinctrl_info, wlan_en_active)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_pinctrl_info, wlan_en_sleep)];
const _: [(); 32] = [(); core::mem::offset_of!(icnss_pinctrl_info, wlan_en_gpio)];
const _: [(); 36] = [(); core::mem::offset_of!(icnss_pinctrl_info, sw_ctrl_gpio)];
const _: [(); 40] = [(); core::mem::offset_of!(icnss_pinctrl_info, bt_en_gpio)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_print_optimize {
    pub msi_log_chk: [i32; 2], // offset=0
}
unsafe impl Sync for icnss_print_optimize {}
const _: [(); 8] = [(); core::mem::size_of::<icnss_print_optimize>()];
const _: [(); 4] = [(); core::mem::align_of::<icnss_print_optimize>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_print_optimize, msi_log_chk)];

// module-local | clang sizeof=6560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_priv {
    pub magic: u32, // offset=0
    _pad_0: [u8; 4],
    pub pdev: *mut platform_device, // offset=8
    pub ops: *mut icnss_driver_ops, // offset=16
    pub ce_irq_list: [ce_irq_list; 12], // offset=24
    pub vreg_list: list_head, // offset=216
    pub clk_list: list_head, // offset=232
    pub pinctrl_info: icnss_pinctrl_info, // offset=248
    pub cpr_info: icnss_cpr_info, // offset=296
    pub device_id: u64, // offset=312
    pub msi_config: *mut icnss_msi_config, // offset=320
    pub msi_base_data: u32, // offset=328
    _pad_1: [u8; 4],
    pub ctrl_params: icnss_control_params, // offset=336
    pub cal_done: u8, // offset=352
    pub use_prefix_path: u8, // offset=353
    _pad_2: [u8; 2],
    pub ce_irqs: [u32; 12], // offset=356
    pub srng_irqs: [u32; 32], // offset=404
    _pad_3: [u8; 4],
    pub mem_base_pa: u64, // offset=536
    pub mem_base_va: *mut core::ffi::c_void, // offset=544
    pub mem_base_size: u32, // offset=552
    _pad_4: [u8; 4],
    pub mhi_state_info_pa: u64, // offset=560
    pub mhi_state_info_va: *mut core::ffi::c_void, // offset=568
    pub mhi_state_info_size: u32, // offset=576
    _pad_5: [u8; 4],
    pub iommu_domain: *mut iommu_domain, // offset=584
    pub smmu_iova_start: u64, // offset=592
    pub smmu_iova_len: u64, // offset=600
    pub smmu_iova_ipa_start: u64, // offset=608
    pub smmu_iova_ipa_current: u64, // offset=616
    pub smmu_iova_ipa_len: u64, // offset=624
    pub qmi: qmi_handle, // offset=632
    pub qmi_dms: qmi_handle, // offset=896
    pub ims_qmi: qmi_handle, // offset=1160
    pub ims_async_txn: qmi_txn, // offset=1424
    pub event_list: list_head, // offset=1496
    pub soc_wake_msg_list: list_head, // offset=1512
    pub event_lock: spinlock, // offset=1528
    pub soc_wake_msg_lock: spinlock, // offset=1532
    pub icc: icnss_interconnect_cfg, // offset=1536
    pub event_work: work_struct, // offset=1568
    pub fw_recv_msg_work: work_struct, // offset=1600
    pub soc_wake_msg_work: work_struct, // offset=1632
    pub event_wq: *mut workqueue_struct, // offset=1664
    pub soc_wake_wq: *mut workqueue_struct, // offset=1672
    pub msa_pa: u64, // offset=1680
    pub msi_addr_pa: u64, // offset=1688
    pub msi_addr_iova: u64, // offset=1696
    pub msa_mem_size: u32, // offset=1704
    _pad_6: [u8; 4],
    pub msa_va: *mut core::ffi::c_void, // offset=1712
    pub state: u64, // offset=1720
    pub chip_info: wlfw_rf_chip_info, // offset=1728
    pub board_id: u32, // offset=1736
    pub soc_id: u32, // offset=1740
    pub fw_version_info: wlfw_fw_version_info, // offset=1744
    pub fw_build_id: [u8; 129], // offset=1784
    _pad_7: [u8; 3],
    pub pwr_pin_result: u32, // offset=1916
    pub phy_io_pin_result: u32, // offset=1920
    pub rf_pin_result: u32, // offset=1924
    pub nr_mem_region: u32, // offset=1928
    _pad_8: [u8; 4],
    pub mem_region: [icnss_mem_region_info; 2], // offset=1936
    pub dev_mem_info: [icnss_dev_mem_info; 4], // offset=1968
    pub root_dentry: *mut dentry, // offset=2032
    pub on_off_lock: spinlock, // offset=2040
    pub stats: icnss_stats, // offset=2044
    pub modem_notify_handler: *mut core::ffi::c_void, // offset=2648
    pub wpss_notify_handler: *mut core::ffi::c_void, // offset=2656
    pub wpss_early_notify_handler: *mut core::ffi::c_void, // offset=2664
    pub notif_crashed: bool, // offset=2672
    _pad_9: [u8; 7],
    pub modem_ssr_nb: notifier_block, // offset=2680
    pub wpss_ssr_nb: notifier_block, // offset=2704
    pub wpss_early_ssr_nb: notifier_block, // offset=2728
    pub slate_notify_handler: *mut core::ffi::c_void, // offset=2752
    pub slate_ssr_nb: notifier_block, // offset=2760
    pub reboot_nb: notifier_block, // offset=2784
    pub diag_reg_read_addr: u32, // offset=2808
    pub diag_reg_read_mem_type: u32, // offset=2812
    pub diag_reg_read_len: u32, // offset=2816
    _pad_10: [u8; 4],
    pub diag_reg_read_buf: *mut u8, // offset=2824
    pub pm_count: atomic_t, // offset=2832
    _pad_11: [u8; 4],
    pub msa0_dump_dev: *mut icnss_ramdump_info, // offset=2840
    pub m3_dump_phyareg: *mut icnss_ramdump_info, // offset=2848
    pub m3_dump_phydbg: *mut icnss_ramdump_info, // offset=2856
    pub m3_dump_wmac0reg: *mut icnss_ramdump_info, // offset=2864
    pub m3_dump_wcssdbg: *mut icnss_ramdump_info, // offset=2872
    pub m3_dump_phyapdmem: *mut icnss_ramdump_info, // offset=2880
    pub force_err_fatal: bool, // offset=2888
    pub allow_recursive_recovery: bool, // offset=2889
    pub early_crash_ind: bool, // offset=2890
    pub cause_for_rejuvenation: u8, // offset=2891
    pub requesting_sub_system: u8, // offset=2892
    _pad_12: [u8; 1],
    pub line_number: u16, // offset=2894
    pub dev_lock: mutex, // offset=2896
    pub fw_error_fatal_irq: u32, // offset=2920
    pub fw_early_crash_irq: u32, // offset=2924
    pub smp2p_info: [smp2p_out_info; 3], // offset=2928
    pub unblock_shutdown: completion, // offset=2976
    pub function_name: [u8; 130], // offset=3008
    pub is_ssr: bool, // offset=3138
    pub smmu_s1_enable: bool, // offset=3139
    _pad_13: [u8; 4],
    pub icnss_kobject: *mut kobject, // offset=3144
    pub rproc: *mut rproc, // offset=3152
    pub is_shutdown: atomic_t, // offset=3160
    pub is_idle_shutdown: atomic_t, // offset=3164
    pub qdss_mem_seg_len: u32, // offset=3168
    _pad_14: [u8; 4],
    pub qdss_mem: [icnss_fw_mem; 52], // offset=3176
    pub phy_ucode_mem: icnss_fw_mem, // offset=5256
    pub aux_mem: icnss_fw_mem, // offset=5296
    pub fw_aux_uc_support: bool, // offset=5336
    _pad_15: [u8; 7],
    pub get_info_cb_ctx: *mut core::ffi::c_void, // offset=5344
    pub get_info_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>, // offset=5352
    pub get_driver_async_data_ctx: *mut core::ffi::c_void, // offset=5360
    pub get_driver_async_data_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>, // offset=5368
    pub soc_wake_ref_count: atomic_t, // offset=5376
    _pad_16: [u8; 4],
    pub hang_event_data_pa: u64, // offset=5384
    pub hang_event_data_va: *mut core::ffi::c_void, // offset=5392
    pub hang_event_data_len: u16, // offset=5400
    _pad_17: [u8; 6],
    pub hang_event_data: *mut core::ffi::c_void, // offset=5408
    pub icnss_tcdev_list: list_head, // offset=5416
    pub tcdev_lock: mutex, // offset=5432
    pub wpss_lock: mutex, // offset=5456
    pub is_chain1_supported: bool, // offset=5480
    _pad_18: [u8; 3],
    pub hw_trc_override: u32, // offset=5484
    pub dms: icnss_dms_data, // offset=5488
    pub use_nv_mac: u8, // offset=5496
    _pad_19: [u8; 7],
    pub pdr_handle: *mut pdr_handle, // offset=5504
    pub pdr_service: *mut pdr_service, // offset=5512
    pub root_pd_shutdown: bool, // offset=5520
    _pad_20: [u8; 7],
    pub mbox_client_data: mbox_client, // offset=5528
    pub mbox_chan: *mut mbox_chan, // offset=5584
    pub qmp: *mut qmp, // offset=5592
    pub use_direct_qmp: bool, // offset=5600
    _pad_21: [u8; 7],
    pub pdc_init_table: *mut *const u8, // offset=5608
    pub pdc_init_table_len: i32, // offset=5616
    pub wlan_en_delay_ms: u32, // offset=5620
    pub wlan_en_delay_ms_user: u32, // offset=5624
    _pad_22: [u8; 4],
    pub icnss_ramdump_class: *mut class, // offset=5632
    pub icnss_ramdump_dev: u32, // offset=5640
    _pad_23: [u8; 4],
    pub smp2p_soc_wake_wait: completion, // offset=5648
    pub fw_soc_wake_ack_irq: u32, // offset=5680
    pub foundry_name: u8, // offset=5684
    pub bdf_download_support: bool, // offset=5685
    pub psf_supported: bool, // offset=5686
    _pad_24: [u8; 1],
    pub psf_nb: notifier_block, // offset=5688
    pub batt_psy: *mut power_supply, // offset=5712
    pub last_updated_voltage: i32, // offset=5720
    _pad_25: [u8; 4],
    pub soc_update_work: work_struct, // offset=5728
    pub soc_update_wq: *mut workqueue_struct, // offset=5760
    pub suspended: atomic_t, // offset=5768
    _pad_26: [u8; 4],
    pub smmu_fault_timestamp: [u64; 3], // offset=5776
    pub device_config: u64, // offset=5800
    pub wpss_supported: bool, // offset=5808
    pub low_power_support: u8, // offset=5809
    pub is_rf_subtype_valid: bool, // offset=5810
    _pad_27: [u8; 1],
    pub rf_subtype: u32, // offset=5812
    pub is_slate_rfa: u8, // offset=5816
    _pad_28: [u8; 7],
    pub slate_boot_complete: completion, // offset=5824
    pub recovery_timer: timer_list, // offset=5856
    pub wpss_ssr_timer: timer_list, // offset=5896
    pub wpss_self_recovery_enabled: bool, // offset=5936
    _pad_29: [u8; 3],
    pub rd_card_chain_cap: u32, // offset=5940
    pub phy_he_channel_width_cap: u32, // offset=5944
    pub phy_qam_cap: u32, // offset=5948
    pub rproc_fw_download: bool, // offset=5952
    _pad_30: [u8; 7],
    pub feature_list: u64, // offset=5960
    pub serial_id: wlchip_serial_id_v01, // offset=5968
    pub wcn_hw_version: *const u8, // offset=5976
    pub cpumask_for_rx_intrs: u32, // offset=5984
    pub cpumask_for_tx_comp_intrs: u32, // offset=5988
    pub fw_direct_link_support: bool, // offset=5992
    pub is_audio_shared_iommu_group: bool, // offset=5993
    _pad_31: [u8; 6],
    pub fw_lpass_shared_mem: u64, // offset=6000
    pub fw_lpass_shared_mem_size: u64, // offset=6008
    pub audio_iommu_domain: *mut iommu_domain, // offset=6016
    pub wifi_kobj: *mut kobject, // offset=6024
    pub shared_mem: [wlfw_shared_mem_client_info_v01; 5], // offset=6032
    pub fw_caps: u64, // offset=6112
    pub ddr_type: u32, // offset=6120
    pub gpio_config_arr: [[u32; 16]; 6], // offset=6124
    pub soc_wake_req_fail: u32, // offset=6508
    pub xo_trim_conf: icnss_xo_trim_config, // offset=6512
    pub wcn_ktb_info_reg: *mut nvmem_cell, // offset=6536
    pub wcn_ktb_info_buf: *mut u8, // offset=6544
    pub legacy_ipc_transport: bool, // offset=6552
    _pad_32: [u8; 7],
}
unsafe impl Sync for icnss_priv {}
const _: [(); 6560] = [(); core::mem::size_of::<icnss_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_priv, magic)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_priv, pdev)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_priv, ops)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_priv, ce_irq_list)];
const _: [(); 216] = [(); core::mem::offset_of!(icnss_priv, vreg_list)];
const _: [(); 232] = [(); core::mem::offset_of!(icnss_priv, clk_list)];
const _: [(); 248] = [(); core::mem::offset_of!(icnss_priv, pinctrl_info)];
const _: [(); 296] = [(); core::mem::offset_of!(icnss_priv, cpr_info)];
const _: [(); 312] = [(); core::mem::offset_of!(icnss_priv, device_id)];
const _: [(); 320] = [(); core::mem::offset_of!(icnss_priv, msi_config)];
const _: [(); 328] = [(); core::mem::offset_of!(icnss_priv, msi_base_data)];
const _: [(); 336] = [(); core::mem::offset_of!(icnss_priv, ctrl_params)];
const _: [(); 352] = [(); core::mem::offset_of!(icnss_priv, cal_done)];
const _: [(); 353] = [(); core::mem::offset_of!(icnss_priv, use_prefix_path)];
const _: [(); 356] = [(); core::mem::offset_of!(icnss_priv, ce_irqs)];
const _: [(); 404] = [(); core::mem::offset_of!(icnss_priv, srng_irqs)];
const _: [(); 536] = [(); core::mem::offset_of!(icnss_priv, mem_base_pa)];
const _: [(); 544] = [(); core::mem::offset_of!(icnss_priv, mem_base_va)];
const _: [(); 552] = [(); core::mem::offset_of!(icnss_priv, mem_base_size)];
const _: [(); 560] = [(); core::mem::offset_of!(icnss_priv, mhi_state_info_pa)];
const _: [(); 568] = [(); core::mem::offset_of!(icnss_priv, mhi_state_info_va)];
const _: [(); 576] = [(); core::mem::offset_of!(icnss_priv, mhi_state_info_size)];
const _: [(); 584] = [(); core::mem::offset_of!(icnss_priv, iommu_domain)];
const _: [(); 592] = [(); core::mem::offset_of!(icnss_priv, smmu_iova_start)];
const _: [(); 600] = [(); core::mem::offset_of!(icnss_priv, smmu_iova_len)];
const _: [(); 608] = [(); core::mem::offset_of!(icnss_priv, smmu_iova_ipa_start)];
const _: [(); 616] = [(); core::mem::offset_of!(icnss_priv, smmu_iova_ipa_current)];
const _: [(); 624] = [(); core::mem::offset_of!(icnss_priv, smmu_iova_ipa_len)];
const _: [(); 632] = [(); core::mem::offset_of!(icnss_priv, qmi)];
const _: [(); 896] = [(); core::mem::offset_of!(icnss_priv, qmi_dms)];
const _: [(); 1160] = [(); core::mem::offset_of!(icnss_priv, ims_qmi)];
const _: [(); 1424] = [(); core::mem::offset_of!(icnss_priv, ims_async_txn)];
const _: [(); 1496] = [(); core::mem::offset_of!(icnss_priv, event_list)];
const _: [(); 1512] = [(); core::mem::offset_of!(icnss_priv, soc_wake_msg_list)];
const _: [(); 1528] = [(); core::mem::offset_of!(icnss_priv, event_lock)];
const _: [(); 1532] = [(); core::mem::offset_of!(icnss_priv, soc_wake_msg_lock)];
const _: [(); 1536] = [(); core::mem::offset_of!(icnss_priv, icc)];
const _: [(); 1568] = [(); core::mem::offset_of!(icnss_priv, event_work)];
const _: [(); 1600] = [(); core::mem::offset_of!(icnss_priv, fw_recv_msg_work)];
const _: [(); 1632] = [(); core::mem::offset_of!(icnss_priv, soc_wake_msg_work)];
const _: [(); 1664] = [(); core::mem::offset_of!(icnss_priv, event_wq)];
const _: [(); 1672] = [(); core::mem::offset_of!(icnss_priv, soc_wake_wq)];
const _: [(); 1680] = [(); core::mem::offset_of!(icnss_priv, msa_pa)];
const _: [(); 1688] = [(); core::mem::offset_of!(icnss_priv, msi_addr_pa)];
const _: [(); 1696] = [(); core::mem::offset_of!(icnss_priv, msi_addr_iova)];
const _: [(); 1704] = [(); core::mem::offset_of!(icnss_priv, msa_mem_size)];
const _: [(); 1712] = [(); core::mem::offset_of!(icnss_priv, msa_va)];
const _: [(); 1720] = [(); core::mem::offset_of!(icnss_priv, state)];
const _: [(); 1728] = [(); core::mem::offset_of!(icnss_priv, chip_info)];
const _: [(); 1736] = [(); core::mem::offset_of!(icnss_priv, board_id)];
const _: [(); 1740] = [(); core::mem::offset_of!(icnss_priv, soc_id)];
const _: [(); 1744] = [(); core::mem::offset_of!(icnss_priv, fw_version_info)];
const _: [(); 1784] = [(); core::mem::offset_of!(icnss_priv, fw_build_id)];
const _: [(); 1916] = [(); core::mem::offset_of!(icnss_priv, pwr_pin_result)];
const _: [(); 1920] = [(); core::mem::offset_of!(icnss_priv, phy_io_pin_result)];
const _: [(); 1924] = [(); core::mem::offset_of!(icnss_priv, rf_pin_result)];
const _: [(); 1928] = [(); core::mem::offset_of!(icnss_priv, nr_mem_region)];
const _: [(); 1936] = [(); core::mem::offset_of!(icnss_priv, mem_region)];
const _: [(); 1968] = [(); core::mem::offset_of!(icnss_priv, dev_mem_info)];
const _: [(); 2032] = [(); core::mem::offset_of!(icnss_priv, root_dentry)];
const _: [(); 2040] = [(); core::mem::offset_of!(icnss_priv, on_off_lock)];
const _: [(); 2044] = [(); core::mem::offset_of!(icnss_priv, stats)];
const _: [(); 2648] = [(); core::mem::offset_of!(icnss_priv, modem_notify_handler)];
const _: [(); 2656] = [(); core::mem::offset_of!(icnss_priv, wpss_notify_handler)];
const _: [(); 2664] = [(); core::mem::offset_of!(icnss_priv, wpss_early_notify_handler)];
const _: [(); 2672] = [(); core::mem::offset_of!(icnss_priv, notif_crashed)];
const _: [(); 2680] = [(); core::mem::offset_of!(icnss_priv, modem_ssr_nb)];
const _: [(); 2704] = [(); core::mem::offset_of!(icnss_priv, wpss_ssr_nb)];
const _: [(); 2728] = [(); core::mem::offset_of!(icnss_priv, wpss_early_ssr_nb)];
const _: [(); 2752] = [(); core::mem::offset_of!(icnss_priv, slate_notify_handler)];
const _: [(); 2760] = [(); core::mem::offset_of!(icnss_priv, slate_ssr_nb)];
const _: [(); 2784] = [(); core::mem::offset_of!(icnss_priv, reboot_nb)];
const _: [(); 2808] = [(); core::mem::offset_of!(icnss_priv, diag_reg_read_addr)];
const _: [(); 2812] = [(); core::mem::offset_of!(icnss_priv, diag_reg_read_mem_type)];
const _: [(); 2816] = [(); core::mem::offset_of!(icnss_priv, diag_reg_read_len)];
const _: [(); 2824] = [(); core::mem::offset_of!(icnss_priv, diag_reg_read_buf)];
const _: [(); 2832] = [(); core::mem::offset_of!(icnss_priv, pm_count)];
const _: [(); 2840] = [(); core::mem::offset_of!(icnss_priv, msa0_dump_dev)];
const _: [(); 2848] = [(); core::mem::offset_of!(icnss_priv, m3_dump_phyareg)];
const _: [(); 2856] = [(); core::mem::offset_of!(icnss_priv, m3_dump_phydbg)];
const _: [(); 2864] = [(); core::mem::offset_of!(icnss_priv, m3_dump_wmac0reg)];
const _: [(); 2872] = [(); core::mem::offset_of!(icnss_priv, m3_dump_wcssdbg)];
const _: [(); 2880] = [(); core::mem::offset_of!(icnss_priv, m3_dump_phyapdmem)];
const _: [(); 2888] = [(); core::mem::offset_of!(icnss_priv, force_err_fatal)];
const _: [(); 2889] = [(); core::mem::offset_of!(icnss_priv, allow_recursive_recovery)];
const _: [(); 2890] = [(); core::mem::offset_of!(icnss_priv, early_crash_ind)];
const _: [(); 2891] = [(); core::mem::offset_of!(icnss_priv, cause_for_rejuvenation)];
const _: [(); 2892] = [(); core::mem::offset_of!(icnss_priv, requesting_sub_system)];
const _: [(); 2894] = [(); core::mem::offset_of!(icnss_priv, line_number)];
const _: [(); 2896] = [(); core::mem::offset_of!(icnss_priv, dev_lock)];
const _: [(); 2920] = [(); core::mem::offset_of!(icnss_priv, fw_error_fatal_irq)];
const _: [(); 2924] = [(); core::mem::offset_of!(icnss_priv, fw_early_crash_irq)];
const _: [(); 2928] = [(); core::mem::offset_of!(icnss_priv, smp2p_info)];
const _: [(); 2976] = [(); core::mem::offset_of!(icnss_priv, unblock_shutdown)];
const _: [(); 3008] = [(); core::mem::offset_of!(icnss_priv, function_name)];
const _: [(); 3138] = [(); core::mem::offset_of!(icnss_priv, is_ssr)];
const _: [(); 3139] = [(); core::mem::offset_of!(icnss_priv, smmu_s1_enable)];
const _: [(); 3144] = [(); core::mem::offset_of!(icnss_priv, icnss_kobject)];
const _: [(); 3152] = [(); core::mem::offset_of!(icnss_priv, rproc)];
const _: [(); 3160] = [(); core::mem::offset_of!(icnss_priv, is_shutdown)];
const _: [(); 3164] = [(); core::mem::offset_of!(icnss_priv, is_idle_shutdown)];
const _: [(); 3168] = [(); core::mem::offset_of!(icnss_priv, qdss_mem_seg_len)];
const _: [(); 3176] = [(); core::mem::offset_of!(icnss_priv, qdss_mem)];
const _: [(); 5256] = [(); core::mem::offset_of!(icnss_priv, phy_ucode_mem)];
const _: [(); 5296] = [(); core::mem::offset_of!(icnss_priv, aux_mem)];
const _: [(); 5336] = [(); core::mem::offset_of!(icnss_priv, fw_aux_uc_support)];
const _: [(); 5344] = [(); core::mem::offset_of!(icnss_priv, get_info_cb_ctx)];
const _: [(); 5352] = [(); core::mem::offset_of!(icnss_priv, get_info_cb)];
const _: [(); 5360] = [(); core::mem::offset_of!(icnss_priv, get_driver_async_data_ctx)];
const _: [(); 5368] = [(); core::mem::offset_of!(icnss_priv, get_driver_async_data_cb)];
const _: [(); 5376] = [(); core::mem::offset_of!(icnss_priv, soc_wake_ref_count)];
const _: [(); 5384] = [(); core::mem::offset_of!(icnss_priv, hang_event_data_pa)];
const _: [(); 5392] = [(); core::mem::offset_of!(icnss_priv, hang_event_data_va)];
const _: [(); 5400] = [(); core::mem::offset_of!(icnss_priv, hang_event_data_len)];
const _: [(); 5408] = [(); core::mem::offset_of!(icnss_priv, hang_event_data)];
const _: [(); 5416] = [(); core::mem::offset_of!(icnss_priv, icnss_tcdev_list)];
const _: [(); 5432] = [(); core::mem::offset_of!(icnss_priv, tcdev_lock)];
const _: [(); 5456] = [(); core::mem::offset_of!(icnss_priv, wpss_lock)];
const _: [(); 5480] = [(); core::mem::offset_of!(icnss_priv, is_chain1_supported)];
const _: [(); 5484] = [(); core::mem::offset_of!(icnss_priv, hw_trc_override)];
const _: [(); 5488] = [(); core::mem::offset_of!(icnss_priv, dms)];
const _: [(); 5496] = [(); core::mem::offset_of!(icnss_priv, use_nv_mac)];
const _: [(); 5504] = [(); core::mem::offset_of!(icnss_priv, pdr_handle)];
const _: [(); 5512] = [(); core::mem::offset_of!(icnss_priv, pdr_service)];
const _: [(); 5520] = [(); core::mem::offset_of!(icnss_priv, root_pd_shutdown)];
const _: [(); 5528] = [(); core::mem::offset_of!(icnss_priv, mbox_client_data)];
const _: [(); 5584] = [(); core::mem::offset_of!(icnss_priv, mbox_chan)];
const _: [(); 5592] = [(); core::mem::offset_of!(icnss_priv, qmp)];
const _: [(); 5600] = [(); core::mem::offset_of!(icnss_priv, use_direct_qmp)];
const _: [(); 5608] = [(); core::mem::offset_of!(icnss_priv, pdc_init_table)];
const _: [(); 5616] = [(); core::mem::offset_of!(icnss_priv, pdc_init_table_len)];
const _: [(); 5620] = [(); core::mem::offset_of!(icnss_priv, wlan_en_delay_ms)];
const _: [(); 5624] = [(); core::mem::offset_of!(icnss_priv, wlan_en_delay_ms_user)];
const _: [(); 5632] = [(); core::mem::offset_of!(icnss_priv, icnss_ramdump_class)];
const _: [(); 5640] = [(); core::mem::offset_of!(icnss_priv, icnss_ramdump_dev)];
const _: [(); 5648] = [(); core::mem::offset_of!(icnss_priv, smp2p_soc_wake_wait)];
const _: [(); 5680] = [(); core::mem::offset_of!(icnss_priv, fw_soc_wake_ack_irq)];
const _: [(); 5684] = [(); core::mem::offset_of!(icnss_priv, foundry_name)];
const _: [(); 5685] = [(); core::mem::offset_of!(icnss_priv, bdf_download_support)];
const _: [(); 5686] = [(); core::mem::offset_of!(icnss_priv, psf_supported)];
const _: [(); 5688] = [(); core::mem::offset_of!(icnss_priv, psf_nb)];
const _: [(); 5712] = [(); core::mem::offset_of!(icnss_priv, batt_psy)];
const _: [(); 5720] = [(); core::mem::offset_of!(icnss_priv, last_updated_voltage)];
const _: [(); 5728] = [(); core::mem::offset_of!(icnss_priv, soc_update_work)];
const _: [(); 5760] = [(); core::mem::offset_of!(icnss_priv, soc_update_wq)];
const _: [(); 5768] = [(); core::mem::offset_of!(icnss_priv, suspended)];
const _: [(); 5776] = [(); core::mem::offset_of!(icnss_priv, smmu_fault_timestamp)];
const _: [(); 5800] = [(); core::mem::offset_of!(icnss_priv, device_config)];
const _: [(); 5808] = [(); core::mem::offset_of!(icnss_priv, wpss_supported)];
const _: [(); 5809] = [(); core::mem::offset_of!(icnss_priv, low_power_support)];
const _: [(); 5810] = [(); core::mem::offset_of!(icnss_priv, is_rf_subtype_valid)];
const _: [(); 5812] = [(); core::mem::offset_of!(icnss_priv, rf_subtype)];
const _: [(); 5816] = [(); core::mem::offset_of!(icnss_priv, is_slate_rfa)];
const _: [(); 5824] = [(); core::mem::offset_of!(icnss_priv, slate_boot_complete)];
const _: [(); 5856] = [(); core::mem::offset_of!(icnss_priv, recovery_timer)];
const _: [(); 5896] = [(); core::mem::offset_of!(icnss_priv, wpss_ssr_timer)];
const _: [(); 5936] = [(); core::mem::offset_of!(icnss_priv, wpss_self_recovery_enabled)];
const _: [(); 5940] = [(); core::mem::offset_of!(icnss_priv, rd_card_chain_cap)];
const _: [(); 5944] = [(); core::mem::offset_of!(icnss_priv, phy_he_channel_width_cap)];
const _: [(); 5948] = [(); core::mem::offset_of!(icnss_priv, phy_qam_cap)];
const _: [(); 5952] = [(); core::mem::offset_of!(icnss_priv, rproc_fw_download)];
const _: [(); 5960] = [(); core::mem::offset_of!(icnss_priv, feature_list)];
const _: [(); 5968] = [(); core::mem::offset_of!(icnss_priv, serial_id)];
const _: [(); 5976] = [(); core::mem::offset_of!(icnss_priv, wcn_hw_version)];
const _: [(); 5984] = [(); core::mem::offset_of!(icnss_priv, cpumask_for_rx_intrs)];
const _: [(); 5988] = [(); core::mem::offset_of!(icnss_priv, cpumask_for_tx_comp_intrs)];
const _: [(); 5992] = [(); core::mem::offset_of!(icnss_priv, fw_direct_link_support)];
const _: [(); 5993] = [(); core::mem::offset_of!(icnss_priv, is_audio_shared_iommu_group)];
const _: [(); 6000] = [(); core::mem::offset_of!(icnss_priv, fw_lpass_shared_mem)];
const _: [(); 6008] = [(); core::mem::offset_of!(icnss_priv, fw_lpass_shared_mem_size)];
const _: [(); 6016] = [(); core::mem::offset_of!(icnss_priv, audio_iommu_domain)];
const _: [(); 6024] = [(); core::mem::offset_of!(icnss_priv, wifi_kobj)];
const _: [(); 6032] = [(); core::mem::offset_of!(icnss_priv, shared_mem)];
const _: [(); 6112] = [(); core::mem::offset_of!(icnss_priv, fw_caps)];
const _: [(); 6120] = [(); core::mem::offset_of!(icnss_priv, ddr_type)];
const _: [(); 6124] = [(); core::mem::offset_of!(icnss_priv, gpio_config_arr)];
const _: [(); 6508] = [(); core::mem::offset_of!(icnss_priv, soc_wake_req_fail)];
const _: [(); 6512] = [(); core::mem::offset_of!(icnss_priv, xo_trim_conf)];
const _: [(); 6536] = [(); core::mem::offset_of!(icnss_priv, wcn_ktb_info_reg)];
const _: [(); 6544] = [(); core::mem::offset_of!(icnss_priv, wcn_ktb_info_buf)];
const _: [(); 6552] = [(); core::mem::offset_of!(icnss_priv, legacy_ipc_transport)];

// module-local | clang sizeof=552 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_qmi_event_qdss_trace_save_data {
    pub total_size: u32, // offset=0
    pub mem_seg_len: u32, // offset=4
    pub mem_type: i32, // offset=8
    _pad_0: [u8; 4],
    pub mem_seg: [icnss_mem_seg; 32], // offset=16
    pub file_name: [u8; 17], // offset=528
    _pad_1: [u8; 7],
}
unsafe impl Sync for icnss_qmi_event_qdss_trace_save_data {}
const _: [(); 552] = [(); core::mem::size_of::<icnss_qmi_event_qdss_trace_save_data>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_qmi_event_qdss_trace_save_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_qmi_event_qdss_trace_save_data, total_size)];
const _: [(); 4] = [(); core::mem::offset_of!(icnss_qmi_event_qdss_trace_save_data, mem_seg_len)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_qmi_event_qdss_trace_save_data, mem_type)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_qmi_event_qdss_trace_save_data, mem_seg)];
const _: [(); 528] = [(); core::mem::offset_of!(icnss_qmi_event_qdss_trace_save_data, file_name)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_ramdump_info {
    pub minor: i32, // offset=0
    pub name: [u8; 32], // offset=4
    _pad_0: [u8; 4],
    pub dev: *mut device, // offset=40
}
unsafe impl Sync for icnss_ramdump_info {}
const _: [(); 48] = [(); core::mem::size_of::<icnss_ramdump_info>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_ramdump_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_ramdump_info, minor)];
const _: [(); 4] = [(); core::mem::offset_of!(icnss_ramdump_info, name)];
const _: [(); 40] = [(); core::mem::offset_of!(icnss_ramdump_info, dev)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_reg_info {
    pub mem_type: u32, // offset=0
    pub reg_offset: u32, // offset=4
    pub data_len: u32, // offset=8
}
unsafe impl Sync for icnss_reg_info {}
const _: [(); 12] = [(); core::mem::size_of::<icnss_reg_info>()];
const _: [(); 4] = [(); core::mem::align_of::<icnss_reg_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_reg_info, mem_type)];
const _: [(); 4] = [(); core::mem::offset_of!(icnss_reg_info, reg_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_reg_info, data_len)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct icnss_shadow_reg_cfg {
    _pad_0: [u8; 4],
}
unsafe impl Sync for icnss_shadow_reg_cfg {}
const _: [(); 4] = [(); core::mem::size_of::<icnss_shadow_reg_cfg>()];
const _: [(); 2] = [(); core::mem::align_of::<icnss_shadow_reg_cfg>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct icnss_shadow_reg_v2_cfg {
    _pad_0: [u8; 4],
}
unsafe impl Sync for icnss_shadow_reg_v2_cfg {}
const _: [(); 4] = [(); core::mem::size_of::<icnss_shadow_reg_v2_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<icnss_shadow_reg_v2_cfg>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct icnss_shadow_reg_v3_cfg {
    _pad_0: [u8; 4],
}
unsafe impl Sync for icnss_shadow_reg_v3_cfg {}
const _: [(); 4] = [(); core::mem::size_of::<icnss_shadow_reg_v3_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<icnss_shadow_reg_v3_cfg>()];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_soc_info {
    pub v_addr: *mut core::ffi::c_void, // offset=0
    pub p_addr: u64, // offset=8
    pub chip_id: u32, // offset=16
    pub chip_family: u32, // offset=20
    pub board_id: u32, // offset=24
    pub soc_id: u32, // offset=28
    pub fw_version: u32, // offset=32
    pub fw_build_timestamp: [u8; 33], // offset=36
    pub fw_build_id: [u8; 129], // offset=69
    _pad_0: [u8; 2],
    pub rd_card_chain_cap: u32, // offset=200
    pub phy_he_channel_width_cap: u32, // offset=204
    pub phy_qam_cap: u32, // offset=208
    _pad_1: [u8; 4],
    pub dev_mem_info: [icnss_dev_mem_info; 4], // offset=216
}
unsafe impl Sync for icnss_soc_info {}
const _: [(); 280] = [(); core::mem::size_of::<icnss_soc_info>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_soc_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_soc_info, v_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_soc_info, p_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_soc_info, chip_id)];
const _: [(); 20] = [(); core::mem::offset_of!(icnss_soc_info, chip_family)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_soc_info, board_id)];
const _: [(); 28] = [(); core::mem::offset_of!(icnss_soc_info, soc_id)];
const _: [(); 32] = [(); core::mem::offset_of!(icnss_soc_info, fw_version)];
const _: [(); 36] = [(); core::mem::offset_of!(icnss_soc_info, fw_build_timestamp)];
const _: [(); 69] = [(); core::mem::offset_of!(icnss_soc_info, fw_build_id)];
const _: [(); 200] = [(); core::mem::offset_of!(icnss_soc_info, rd_card_chain_cap)];
const _: [(); 204] = [(); core::mem::offset_of!(icnss_soc_info, phy_he_channel_width_cap)];
const _: [(); 208] = [(); core::mem::offset_of!(icnss_soc_info, phy_qam_cap)];
const _: [(); 216] = [(); core::mem::offset_of!(icnss_soc_info, dev_mem_info)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_soc_wake_event {
    pub list: list_head, // offset=0
    pub r#type: u32, // offset=16
    pub sync: bool, // offset=20
    _pad_0: [u8; 3],
    pub complete: completion, // offset=24
    pub ret: i32, // offset=56
    _pad_1: [u8; 4],
    pub data: *mut core::ffi::c_void, // offset=64
}
unsafe impl Sync for icnss_soc_wake_event {}
const _: [(); 72] = [(); core::mem::size_of::<icnss_soc_wake_event>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_soc_wake_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_soc_wake_event, list)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_soc_wake_event, r#type)];
const _: [(); 20] = [(); core::mem::offset_of!(icnss_soc_wake_event, sync)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_soc_wake_event, complete)];
const _: [(); 56] = [(); core::mem::offset_of!(icnss_soc_wake_event, ret)];
const _: [(); 64] = [(); core::mem::offset_of!(icnss_soc_wake_event, data)];

// module-local | clang sizeof=604 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_stats {
    pub events: [__anon_rec_451d66722a8a; 19], // offset=0
    pub soc_wake_events: [__anon_rec_29b4da7dcf86; 2], // offset=152
    pub ce_irqs: [__anon_rec_91b21beab416; 12], // offset=176
    pub recovery: __anon_rec_56366065199a, // offset=368
    pub pm_suspend: u32, // offset=384
    pub pm_suspend_err: u32, // offset=388
    pub pm_resume: u32, // offset=392
    pub pm_resume_err: u32, // offset=396
    pub pm_suspend_noirq: u32, // offset=400
    pub pm_suspend_noirq_err: u32, // offset=404
    pub pm_resume_noirq: u32, // offset=408
    pub pm_resume_noirq_err: u32, // offset=412
    pub pm_stay_awake: u32, // offset=416
    pub pm_relax: u32, // offset=420
    pub ind_register_req: u32, // offset=424
    pub ind_register_resp: u32, // offset=428
    pub ind_register_err: u32, // offset=432
    pub msa_info_req: u32, // offset=436
    pub msa_info_resp: u32, // offset=440
    pub msa_info_err: u32, // offset=444
    pub msa_ready_req: u32, // offset=448
    pub msa_ready_resp: u32, // offset=452
    pub msa_ready_err: u32, // offset=456
    pub msa_ready_ind: u32, // offset=460
    pub cap_req: u32, // offset=464
    pub cap_resp: u32, // offset=468
    pub cap_err: u32, // offset=472
    pub pin_connect_result: u32, // offset=476
    pub cfg_req: u32, // offset=480
    pub cfg_resp: u32, // offset=484
    pub cfg_req_err: u32, // offset=488
    pub mode_req: u32, // offset=492
    pub mode_resp: u32, // offset=496
    pub mode_req_err: u32, // offset=500
    pub ini_req: u32, // offset=504
    pub ini_resp: u32, // offset=508
    pub ini_req_err: u32, // offset=512
    pub rejuvenate_ind: u32, // offset=516
    pub rejuvenate_ack_req: u32, // offset=520
    pub rejuvenate_ack_resp: u32, // offset=524
    pub rejuvenate_ack_err: u32, // offset=528
    pub device_info_req: u32, // offset=532
    pub device_info_resp: u32, // offset=536
    pub device_info_err: u32, // offset=540
    pub exit_power_save_req: u32, // offset=544
    pub exit_power_save_resp: u32, // offset=548
    pub exit_power_save_err: u32, // offset=552
    pub set_bmps_req: u32, // offset=556
    pub set_bmps_resp: u32, // offset=560
    pub set_bmps_err: u32, // offset=564
    pub enter_power_save_req: u32, // offset=568
    pub enter_power_save_resp: u32, // offset=572
    pub enter_power_save_err: u32, // offset=576
    pub soc_wake_req: u32, // offset=580
    pub soc_wake_resp: u32, // offset=584
    pub soc_wake_err: u32, // offset=588
    pub restart_level_req: u32, // offset=592
    pub restart_level_resp: u32, // offset=596
    pub restart_level_err: u32, // offset=600
}
unsafe impl Sync for icnss_stats {}
const _: [(); 604] = [(); core::mem::size_of::<icnss_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<icnss_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_stats, events)];
const _: [(); 152] = [(); core::mem::offset_of!(icnss_stats, soc_wake_events)];
const _: [(); 176] = [(); core::mem::offset_of!(icnss_stats, ce_irqs)];
const _: [(); 368] = [(); core::mem::offset_of!(icnss_stats, recovery)];
const _: [(); 384] = [(); core::mem::offset_of!(icnss_stats, pm_suspend)];
const _: [(); 388] = [(); core::mem::offset_of!(icnss_stats, pm_suspend_err)];
const _: [(); 392] = [(); core::mem::offset_of!(icnss_stats, pm_resume)];
const _: [(); 396] = [(); core::mem::offset_of!(icnss_stats, pm_resume_err)];
const _: [(); 400] = [(); core::mem::offset_of!(icnss_stats, pm_suspend_noirq)];
const _: [(); 404] = [(); core::mem::offset_of!(icnss_stats, pm_suspend_noirq_err)];
const _: [(); 408] = [(); core::mem::offset_of!(icnss_stats, pm_resume_noirq)];
const _: [(); 412] = [(); core::mem::offset_of!(icnss_stats, pm_resume_noirq_err)];
const _: [(); 416] = [(); core::mem::offset_of!(icnss_stats, pm_stay_awake)];
const _: [(); 420] = [(); core::mem::offset_of!(icnss_stats, pm_relax)];
const _: [(); 424] = [(); core::mem::offset_of!(icnss_stats, ind_register_req)];
const _: [(); 428] = [(); core::mem::offset_of!(icnss_stats, ind_register_resp)];
const _: [(); 432] = [(); core::mem::offset_of!(icnss_stats, ind_register_err)];
const _: [(); 436] = [(); core::mem::offset_of!(icnss_stats, msa_info_req)];
const _: [(); 440] = [(); core::mem::offset_of!(icnss_stats, msa_info_resp)];
const _: [(); 444] = [(); core::mem::offset_of!(icnss_stats, msa_info_err)];
const _: [(); 448] = [(); core::mem::offset_of!(icnss_stats, msa_ready_req)];
const _: [(); 452] = [(); core::mem::offset_of!(icnss_stats, msa_ready_resp)];
const _: [(); 456] = [(); core::mem::offset_of!(icnss_stats, msa_ready_err)];
const _: [(); 460] = [(); core::mem::offset_of!(icnss_stats, msa_ready_ind)];
const _: [(); 464] = [(); core::mem::offset_of!(icnss_stats, cap_req)];
const _: [(); 468] = [(); core::mem::offset_of!(icnss_stats, cap_resp)];
const _: [(); 472] = [(); core::mem::offset_of!(icnss_stats, cap_err)];
const _: [(); 476] = [(); core::mem::offset_of!(icnss_stats, pin_connect_result)];
const _: [(); 480] = [(); core::mem::offset_of!(icnss_stats, cfg_req)];
const _: [(); 484] = [(); core::mem::offset_of!(icnss_stats, cfg_resp)];
const _: [(); 488] = [(); core::mem::offset_of!(icnss_stats, cfg_req_err)];
const _: [(); 492] = [(); core::mem::offset_of!(icnss_stats, mode_req)];
const _: [(); 496] = [(); core::mem::offset_of!(icnss_stats, mode_resp)];
const _: [(); 500] = [(); core::mem::offset_of!(icnss_stats, mode_req_err)];
const _: [(); 504] = [(); core::mem::offset_of!(icnss_stats, ini_req)];
const _: [(); 508] = [(); core::mem::offset_of!(icnss_stats, ini_resp)];
const _: [(); 512] = [(); core::mem::offset_of!(icnss_stats, ini_req_err)];
const _: [(); 516] = [(); core::mem::offset_of!(icnss_stats, rejuvenate_ind)];
const _: [(); 520] = [(); core::mem::offset_of!(icnss_stats, rejuvenate_ack_req)];
const _: [(); 524] = [(); core::mem::offset_of!(icnss_stats, rejuvenate_ack_resp)];
const _: [(); 528] = [(); core::mem::offset_of!(icnss_stats, rejuvenate_ack_err)];
const _: [(); 532] = [(); core::mem::offset_of!(icnss_stats, device_info_req)];
const _: [(); 536] = [(); core::mem::offset_of!(icnss_stats, device_info_resp)];
const _: [(); 540] = [(); core::mem::offset_of!(icnss_stats, device_info_err)];
const _: [(); 544] = [(); core::mem::offset_of!(icnss_stats, exit_power_save_req)];
const _: [(); 548] = [(); core::mem::offset_of!(icnss_stats, exit_power_save_resp)];
const _: [(); 552] = [(); core::mem::offset_of!(icnss_stats, exit_power_save_err)];
const _: [(); 556] = [(); core::mem::offset_of!(icnss_stats, set_bmps_req)];
const _: [(); 560] = [(); core::mem::offset_of!(icnss_stats, set_bmps_resp)];
const _: [(); 564] = [(); core::mem::offset_of!(icnss_stats, set_bmps_err)];
const _: [(); 568] = [(); core::mem::offset_of!(icnss_stats, enter_power_save_req)];
const _: [(); 572] = [(); core::mem::offset_of!(icnss_stats, enter_power_save_resp)];
const _: [(); 576] = [(); core::mem::offset_of!(icnss_stats, enter_power_save_err)];
const _: [(); 580] = [(); core::mem::offset_of!(icnss_stats, soc_wake_req)];
const _: [(); 584] = [(); core::mem::offset_of!(icnss_stats, soc_wake_resp)];
const _: [(); 588] = [(); core::mem::offset_of!(icnss_stats, soc_wake_err)];
const _: [(); 592] = [(); core::mem::offset_of!(icnss_stats, restart_level_req)];
const _: [(); 596] = [(); core::mem::offset_of!(icnss_stats, restart_level_resp)];
const _: [(); 600] = [(); core::mem::offset_of!(icnss_stats, restart_level_err)];

// module-local | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_subsys_restart_level_data {
    pub restart_level: u8, // offset=0
}
unsafe impl Sync for icnss_subsys_restart_level_data {}
const _: [(); 1] = [(); core::mem::size_of::<icnss_subsys_restart_level_data>()];
const _: [(); 1] = [(); core::mem::align_of::<icnss_subsys_restart_level_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_subsys_restart_level_data, restart_level)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_thermal_cdev {
    pub tcdev_list: list_head, // offset=0
    pub tcdev_id: i32, // offset=16
    _pad_0: [u8; 4],
    pub curr_thermal_state: u64, // offset=24
    pub max_thermal_state: u64, // offset=32
    pub dev_node: *mut device_node, // offset=40
    pub tcdev: *mut thermal_cooling_device, // offset=48
}
unsafe impl Sync for icnss_thermal_cdev {}
const _: [(); 56] = [(); core::mem::size_of::<icnss_thermal_cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_thermal_cdev>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_thermal_cdev, tcdev_list)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_thermal_cdev, tcdev_id)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_thermal_cdev, curr_thermal_state)];
const _: [(); 32] = [(); core::mem::offset_of!(icnss_thermal_cdev, max_thermal_state)];
const _: [(); 40] = [(); core::mem::offset_of!(icnss_thermal_cdev, dev_node)];
const _: [(); 48] = [(); core::mem::offset_of!(icnss_thermal_cdev, tcdev)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_uevent_data {
    pub uevent: u32, // offset=0
    _pad_0: [u8; 4],
    pub data: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for icnss_uevent_data {}
const _: [(); 16] = [(); core::mem::size_of::<icnss_uevent_data>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_uevent_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_uevent_data, uevent)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_uevent_data, data)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_uevent_fw_down_data {
    pub crashed: bool, // offset=0
}
unsafe impl Sync for icnss_uevent_fw_down_data {}
const _: [(); 1] = [(); core::mem::size_of::<icnss_uevent_fw_down_data>()];
const _: [(); 1] = [(); core::mem::align_of::<icnss_uevent_fw_down_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_uevent_fw_down_data, crashed)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_uevent_hang_data {
    pub hang_event_data: *mut core::ffi::c_void, // offset=0
    pub hang_event_data_len: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for icnss_uevent_hang_data {}
const _: [(); 16] = [(); core::mem::size_of::<icnss_uevent_hang_data>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_uevent_hang_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_uevent_hang_data, hang_event_data)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_uevent_hang_data, hang_event_data_len)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_vreg_cfg {
    pub name: *const u8, // offset=0
    pub min_uv: u32, // offset=8
    pub max_uv: u32, // offset=12
    pub load_ua: u32, // offset=16
    pub delay_us: u32, // offset=20
    pub need_unvote: u32, // offset=24
    pub required: bool, // offset=28
    pub is_supported: bool, // offset=29
    _pad_0: [u8; 2],
}
unsafe impl Sync for icnss_vreg_cfg {}
const _: [(); 32] = [(); core::mem::size_of::<icnss_vreg_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_vreg_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_vreg_cfg, name)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_vreg_cfg, min_uv)];
const _: [(); 12] = [(); core::mem::offset_of!(icnss_vreg_cfg, max_uv)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_vreg_cfg, load_ua)];
const _: [(); 20] = [(); core::mem::offset_of!(icnss_vreg_cfg, delay_us)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_vreg_cfg, need_unvote)];
const _: [(); 28] = [(); core::mem::offset_of!(icnss_vreg_cfg, required)];
const _: [(); 29] = [(); core::mem::offset_of!(icnss_vreg_cfg, is_supported)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_vreg_info {
    pub list: list_head, // offset=0
    pub reg: *mut regulator, // offset=16
    pub cfg: icnss_vreg_cfg, // offset=24
    pub enabled: u32, // offset=56
    _pad_0: [u8; 4],
}
unsafe impl Sync for icnss_vreg_info {}
const _: [(); 64] = [(); core::mem::size_of::<icnss_vreg_info>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_vreg_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_vreg_info, list)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_vreg_info, reg)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_vreg_info, cfg)];
const _: [(); 56] = [(); core::mem::offset_of!(icnss_vreg_info, enabled)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_wlan_enable_cfg {
    pub num_ce_tgt_cfg: u32, // offset=0
    _pad_0: [u8; 4],
    pub ce_tgt_cfg: *mut ce_tgt_pipe_cfg, // offset=8
    pub num_ce_svc_pipe_cfg: u32, // offset=16
    _pad_1: [u8; 4],
    pub ce_svc_cfg: *mut ce_svc_pipe_cfg, // offset=24
    pub num_shadow_reg_cfg: u32, // offset=32
    _pad_2: [u8; 4],
    pub shadow_reg_cfg: *mut icnss_shadow_reg_cfg, // offset=40
    pub num_shadow_reg_v2_cfg: u32, // offset=48
    _pad_3: [u8; 4],
    pub shadow_reg_v2_cfg: *mut icnss_shadow_reg_v2_cfg, // offset=56
    pub num_shadow_reg_v3_cfg: u32, // offset=64
    _pad_4: [u8; 4],
    pub shadow_reg_v3_cfg: *mut icnss_shadow_reg_v3_cfg, // offset=72
    _pad_5: [u8; 12],
    pub num_ce_cmn_reg_config: u32, // offset=92
    pub ce_cmn_reg_cfg: *mut icnss_ce_cmn_register_config, // offset=96
}
unsafe impl Sync for icnss_wlan_enable_cfg {}
const _: [(); 104] = [(); core::mem::size_of::<icnss_wlan_enable_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_wlan_enable_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_wlan_enable_cfg, num_ce_tgt_cfg)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_wlan_enable_cfg, ce_tgt_cfg)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_wlan_enable_cfg, num_ce_svc_pipe_cfg)];
const _: [(); 24] = [(); core::mem::offset_of!(icnss_wlan_enable_cfg, ce_svc_cfg)];
const _: [(); 32] = [(); core::mem::offset_of!(icnss_wlan_enable_cfg, num_shadow_reg_cfg)];
const _: [(); 40] = [(); core::mem::offset_of!(icnss_wlan_enable_cfg, shadow_reg_cfg)];
const _: [(); 48] = [(); core::mem::offset_of!(icnss_wlan_enable_cfg, num_shadow_reg_v2_cfg)];
const _: [(); 56] = [(); core::mem::offset_of!(icnss_wlan_enable_cfg, shadow_reg_v2_cfg)];
const _: [(); 64] = [(); core::mem::offset_of!(icnss_wlan_enable_cfg, num_shadow_reg_v3_cfg)];
const _: [(); 72] = [(); core::mem::offset_of!(icnss_wlan_enable_cfg, shadow_reg_v3_cfg)];
const _: [(); 92] = [(); core::mem::offset_of!(icnss_wlan_enable_cfg, num_ce_cmn_reg_config)];
const _: [(); 96] = [(); core::mem::offset_of!(icnss_wlan_enable_cfg, ce_cmn_reg_cfg)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icnss_xo_trim_config {
    pub xo_calib_reg: *mut nvmem_cell, // offset=0
    pub wcal_pbs: *mut regulator, // offset=8
    pub trim_val: u8, // offset=16
    _pad_0: [u8; 7],
}
unsafe impl Sync for icnss_xo_trim_config {}
const _: [(); 24] = [(); core::mem::size_of::<icnss_xo_trim_config>()];
const _: [(); 8] = [(); core::mem::align_of::<icnss_xo_trim_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(icnss_xo_trim_config, xo_calib_reg)];
const _: [(); 8] = [(); core::mem::offset_of!(icnss_xo_trim_config, wcal_pbs)];
const _: [(); 16] = [(); core::mem::offset_of!(icnss_xo_trim_config, trim_val)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ida {
    pub xa: xarray, // offset=0
}
unsafe impl Sync for ida {}
const _: [(); 16] = [(); core::mem::size_of::<ida>()];
const _: [(); 8] = [(); core::mem::align_of::<ida>()];
const _: [(); 0] = [(); core::mem::offset_of!(ida, xa)];

// kernel-abi | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ims_private_service_subscribe_for_indications_req_msg_v01 {
    _pad_0: [u8; 2],
    pub wfc_call_status_valid: u8, // offset=2
    pub wfc_call_status: u8, // offset=3
}
unsafe impl Sync for ims_private_service_subscribe_for_indications_req_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<ims_private_service_subscribe_for_indications_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<ims_private_service_subscribe_for_indications_req_msg_v01>()];
const _: [(); 2] = [(); core::mem::offset_of!(ims_private_service_subscribe_for_indications_req_msg_v01, wfc_call_status_valid)];
const _: [(); 3] = [(); core::mem::offset_of!(ims_private_service_subscribe_for_indications_req_msg_v01, wfc_call_status)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ims_private_service_subscribe_for_indications_rsp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for ims_private_service_subscribe_for_indications_rsp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<ims_private_service_subscribe_for_indications_rsp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<ims_private_service_subscribe_for_indications_rsp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(ims_private_service_subscribe_for_indications_rsp_msg_v01, resp)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ims_private_service_wfc_call_status_ind_msg_v01 {
    pub wfc_call_active: u8, // offset=0
    pub all_wfc_calls_held_valid: u8, // offset=1
    pub all_wfc_calls_held: u8, // offset=2
    pub is_wfc_emergency_valid: u8, // offset=3
    pub is_wfc_emergency: u8, // offset=4
    pub twt_ims_start_valid: u8, // offset=5
    _pad_0: [u8; 2],
    pub twt_ims_start: u64, // offset=8
    pub twt_ims_int_valid: u8, // offset=16
    _pad_1: [u8; 1],
    pub twt_ims_int: u16, // offset=18
    pub media_quality_valid: u8, // offset=20
    _pad_2: [u8; 3],
    pub media_quality: i32, // offset=24
    _pad_3: [u8; 4],
}
unsafe impl Sync for ims_private_service_wfc_call_status_ind_msg_v01 {}
const _: [(); 32] = [(); core::mem::size_of::<ims_private_service_wfc_call_status_ind_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<ims_private_service_wfc_call_status_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(ims_private_service_wfc_call_status_ind_msg_v01, wfc_call_active)];
const _: [(); 1] = [(); core::mem::offset_of!(ims_private_service_wfc_call_status_ind_msg_v01, all_wfc_calls_held_valid)];
const _: [(); 2] = [(); core::mem::offset_of!(ims_private_service_wfc_call_status_ind_msg_v01, all_wfc_calls_held)];
const _: [(); 3] = [(); core::mem::offset_of!(ims_private_service_wfc_call_status_ind_msg_v01, is_wfc_emergency_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(ims_private_service_wfc_call_status_ind_msg_v01, is_wfc_emergency)];
const _: [(); 5] = [(); core::mem::offset_of!(ims_private_service_wfc_call_status_ind_msg_v01, twt_ims_start_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(ims_private_service_wfc_call_status_ind_msg_v01, twt_ims_start)];
const _: [(); 16] = [(); core::mem::offset_of!(ims_private_service_wfc_call_status_ind_msg_v01, twt_ims_int_valid)];
const _: [(); 18] = [(); core::mem::offset_of!(ims_private_service_wfc_call_status_ind_msg_v01, twt_ims_int)];
const _: [(); 20] = [(); core::mem::offset_of!(ims_private_service_wfc_call_status_ind_msg_v01, media_quality_valid)];
const _: [(); 24] = [(); core::mem::offset_of!(ims_private_service_wfc_call_status_ind_msg_v01, media_quality)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ims_private_service_wfc_call_twt_config_req_msg_v01 {
    pub twt_sta_start_valid: u8, // offset=0
    _pad_0: [u8; 7],
    pub twt_sta_start: u64, // offset=8
    pub twt_sta_int_valid: u8, // offset=16
    _pad_1: [u8; 1],
    pub twt_sta_int: u16, // offset=18
    pub twt_sta_upo_valid: u8, // offset=20
    _pad_2: [u8; 1],
    pub twt_sta_upo: u16, // offset=22
    pub twt_sta_sp_valid: u8, // offset=24
    _pad_3: [u8; 1],
    pub twt_sta_sp: u16, // offset=26
    pub twt_sta_dl_valid: u8, // offset=28
    _pad_4: [u8; 1],
    pub twt_sta_dl: u16, // offset=30
    pub twt_sta_config_changed_valid: u8, // offset=32
    pub twt_sta_config_changed: u8, // offset=33
    _pad_5: [u8; 6],
}
unsafe impl Sync for ims_private_service_wfc_call_twt_config_req_msg_v01 {}
const _: [(); 40] = [(); core::mem::size_of::<ims_private_service_wfc_call_twt_config_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<ims_private_service_wfc_call_twt_config_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_req_msg_v01, twt_sta_start_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_req_msg_v01, twt_sta_start)];
const _: [(); 16] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_req_msg_v01, twt_sta_int_valid)];
const _: [(); 18] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_req_msg_v01, twt_sta_int)];
const _: [(); 20] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_req_msg_v01, twt_sta_upo_valid)];
const _: [(); 22] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_req_msg_v01, twt_sta_upo)];
const _: [(); 24] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_req_msg_v01, twt_sta_sp_valid)];
const _: [(); 26] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_req_msg_v01, twt_sta_sp)];
const _: [(); 28] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_req_msg_v01, twt_sta_dl_valid)];
const _: [(); 30] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_req_msg_v01, twt_sta_dl)];
const _: [(); 32] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_req_msg_v01, twt_sta_config_changed_valid)];
const _: [(); 33] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_req_msg_v01, twt_sta_config_changed)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ims_private_service_wfc_call_twt_config_rsp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for ims_private_service_wfc_call_twt_config_rsp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<ims_private_service_wfc_call_twt_config_rsp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<ims_private_service_wfc_call_twt_config_rsp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(ims_private_service_wfc_call_twt_config_rsp_msg_v01, resp)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 552],
    pub i_private: *mut core::ffi::c_void, // offset=552
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 552] = [(); core::mem::offset_of!(inode, i_private)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct iommu_domain {
    _pad_0: [u8; 112],
}
unsafe impl Sync for iommu_domain {}
const _: [(); 112] = [(); core::mem::size_of::<iommu_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<iommu_domain>()];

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

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobject {
    _pad_0: [u8; 64],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];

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

// kernel-abi | clang sizeof=6 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_chip_info_s_v01 {
    pub chip_id: u8, // offset=0
    pub num_local_links: u8, // offset=1
    pub hw_link_id: [u8; 2], // offset=2
    pub valid_mlo_link_id: [u8; 2], // offset=4
}
unsafe impl Sync for mlo_chip_info_s_v01 {}
const _: [(); 6] = [(); core::mem::size_of::<mlo_chip_info_s_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<mlo_chip_info_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_chip_info_s_v01, chip_id)];
const _: [(); 1] = [(); core::mem::offset_of!(mlo_chip_info_s_v01, num_local_links)];
const _: [(); 2] = [(); core::mem::offset_of!(mlo_chip_info_s_v01, hw_link_id)];
const _: [(); 4] = [(); core::mem::offset_of!(mlo_chip_info_s_v01, valid_mlo_link_id)];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct nla_policy {
    pub r#type: u8, // offset=0
    _pad_0: [u8; 1],
    pub len: u16, // offset=2
    _pad_1: [u8; 12],
}
unsafe impl Sync for nla_policy {}
const _: [(); 16] = [(); core::mem::size_of::<nla_policy>()];
const _: [(); 8] = [(); core::mem::align_of::<nla_policy>()];
const _: [(); 0] = [(); core::mem::offset_of!(nla_policy, r#type)];
const _: [(); 2] = [(); core::mem::offset_of!(nla_policy, len)];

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

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct of_phandle_args {
    pub np: *mut device_node, // offset=0
    pub args_count: i32, // offset=8
    pub args: [u32; 16], // offset=12
    _pad_0: [u8; 4],
}
unsafe impl Sync for of_phandle_args {}
const _: [(); 80] = [(); core::mem::size_of::<of_phandle_args>()];
const _: [(); 8] = [(); core::mem::align_of::<of_phandle_args>()];
const _: [(); 0] = [(); core::mem::offset_of!(of_phandle_args, np)];
const _: [(); 8] = [(); core::mem::offset_of!(of_phandle_args, args_count)];
const _: [(); 12] = [(); core::mem::offset_of!(of_phandle_args, args)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdr_handle { _opaque: [u8; 0] }
unsafe impl Sync for pdr_handle {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdr_service { _opaque: [u8; 0] }
unsafe impl Sync for pdr_service {}

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl {}

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl_state { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl_state {}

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_device_id {
    pub name: [u8; 24], // offset=0
    pub driver_data: u64, // offset=24
}
unsafe impl Sync for platform_device_id {}
const _: [(); 32] = [(); core::mem::size_of::<platform_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_device_id, name)];
const _: [(); 24] = [(); core::mem::offset_of!(platform_device_id, driver_data)];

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

// kernel-abi | clang sizeof=1160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct power_supply {
    pub desc: *const power_supply_desc, // offset=0
    _pad_0: [u8; 1152],
}
unsafe impl Sync for power_supply {}
const _: [(); 1160] = [(); core::mem::size_of::<power_supply>()];
const _: [(); 8] = [(); core::mem::align_of::<power_supply>()];
const _: [(); 0] = [(); core::mem::offset_of!(power_supply, desc)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct power_supply_desc {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 80],
}
unsafe impl Sync for power_supply_desc {}
const _: [(); 88] = [(); core::mem::size_of::<power_supply_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<power_supply_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(power_supply_desc, name)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union power_supply_propval {
    pub intval: i32,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for power_supply_propval {}
const _: [(); 8] = [(); core::mem::size_of::<power_supply_propval>()];
const _: [(); 8] = [(); core::mem::align_of::<power_supply_propval>()];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct property {
    _pad_0: [u8; 104],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcom_dump_segment {
    pub node: list_head, // offset=0
    pub da: u64, // offset=16
    pub va: *mut core::ffi::c_void, // offset=24
    pub size: u64, // offset=32
    _pad_0: [u8; 8],
}
unsafe impl Sync for qcom_dump_segment {}
const _: [(); 48] = [(); core::mem::size_of::<qcom_dump_segment>()];
const _: [(); 8] = [(); core::mem::align_of::<qcom_dump_segment>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcom_dump_segment, node)];
const _: [(); 16] = [(); core::mem::offset_of!(qcom_dump_segment, da)];
const _: [(); 24] = [(); core::mem::offset_of!(qcom_dump_segment, va)];
const _: [(); 32] = [(); core::mem::offset_of!(qcom_dump_segment, size)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcom_smem_state { _opaque: [u8; 0] }
unsafe impl Sync for qcom_smem_state {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qcom_ssr_notify_data {
    _pad_0: [u8; 8],
    pub crashed: bool, // offset=8
    _pad_1: [u8; 7],
}
unsafe impl Sync for qcom_ssr_notify_data {}
const _: [(); 16] = [(); core::mem::size_of::<qcom_ssr_notify_data>()];
const _: [(); 8] = [(); core::mem::align_of::<qcom_ssr_notify_data>()];
const _: [(); 8] = [(); core::mem::offset_of!(qcom_ssr_notify_data, crashed)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qmi_elem_info {
    _pad_0: [u8; 32],
}
unsafe impl Sync for qmi_elem_info {}
const _: [(); 32] = [(); core::mem::size_of::<qmi_elem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_elem_info>()];

// kernel-abi | clang sizeof=264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_handle {
    pub sock: *mut socket, // offset=0
    _pad_0: [u8; 256],
}
unsafe impl Sync for qmi_handle {}
const _: [(); 264] = [(); core::mem::size_of::<qmi_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_handle, sock)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_msg_handler {
    pub r#type: u32, // offset=0
    pub msg_id: u32, // offset=4
    pub ei: *const qmi_elem_info, // offset=8
    pub decoded_size: u64, // offset=16
    pub r#fn: Option<unsafe extern "C" fn(*mut qmi_handle, *mut sockaddr_qrtr, *mut qmi_txn, *const core::ffi::c_void)>, // offset=24
}
unsafe impl Sync for qmi_msg_handler {}
const _: [(); 32] = [(); core::mem::size_of::<qmi_msg_handler>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_msg_handler>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_msg_handler, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(qmi_msg_handler, msg_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qmi_msg_handler, ei)];
const _: [(); 16] = [(); core::mem::offset_of!(qmi_msg_handler, decoded_size)];
const _: [(); 24] = [(); core::mem::offset_of!(qmi_msg_handler, r#fn)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_ops {
    pub new_server: Option<unsafe extern "C" fn(*mut qmi_handle, *mut qmi_service) -> i32>, // offset=0
    pub del_server: Option<unsafe extern "C" fn(*mut qmi_handle, *mut qmi_service)>, // offset=8
    _pad_0: [u8; 32],
}
unsafe impl Sync for qmi_ops {}
const _: [(); 48] = [(); core::mem::size_of::<qmi_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_ops, new_server)];
const _: [(); 8] = [(); core::mem::offset_of!(qmi_ops, del_server)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_response_type_v01 {
    pub result: u16, // offset=0
    pub error: u16, // offset=2
}
unsafe impl Sync for qmi_response_type_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<qmi_response_type_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<qmi_response_type_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_response_type_v01, result)];
const _: [(); 2] = [(); core::mem::offset_of!(qmi_response_type_v01, error)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qmi_service {
    _pad_0: [u8; 12],
    pub node: u32, // offset=12
    pub port: u32, // offset=16
    _pad_1: [u8; 28],
}
unsafe impl Sync for qmi_service {}
const _: [(); 48] = [(); core::mem::size_of::<qmi_service>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_service>()];
const _: [(); 12] = [(); core::mem::offset_of!(qmi_service, node)];
const _: [(); 16] = [(); core::mem::offset_of!(qmi_service, port)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qmi_txn {
    _pad_0: [u8; 48],
    pub result: i32, // offset=48
    _pad_1: [u8; 20],
}
unsafe impl Sync for qmi_txn {}
const _: [(); 72] = [(); core::mem::size_of::<qmi_txn>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_txn>()];
const _: [(); 48] = [(); core::mem::offset_of!(qmi_txn, result)];

// module-local | clang sizeof=-1 align=-1 packed=false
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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator { _opaque: [u8; 0] }
unsafe impl Sync for regulator {}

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

// kernel-abi | clang sizeof=1360 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rproc {
    _pad_0: [u8; 24],
    pub name: *const u8, // offset=24
    _pad_1: [u8; 1132],
    pub recovery_disabled: bool, // offset=1164
    _pad_2: [u8; 195],
}
unsafe impl Sync for rproc {}
const _: [(); 1360] = [(); core::mem::size_of::<rproc>()];
const _: [(); 8] = [(); core::mem::align_of::<rproc>()];
const _: [(); 24] = [(); core::mem::offset_of!(rproc, name)];
const _: [(); 1164] = [(); core::mem::offset_of!(rproc, recovery_disabled)];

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

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 232],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct smp2p_out_info {
    pub seq: u16, // offset=0
    _pad_0: [u8; 2],
    pub smem_bit: u32, // offset=4
    pub smem_state: *mut qcom_smem_state, // offset=8
}
unsafe impl Sync for smp2p_out_info {}
const _: [(); 16] = [(); core::mem::size_of::<smp2p_out_info>()];
const _: [(); 8] = [(); core::mem::align_of::<smp2p_out_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(smp2p_out_info, seq)];
const _: [(); 4] = [(); core::mem::offset_of!(smp2p_out_info, smem_bit)];
const _: [(); 8] = [(); core::mem::offset_of!(smp2p_out_info, smem_state)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sockaddr_qrtr {
    pub sq_family: u16, // offset=0
    _pad_0: [u8; 2],
    pub sq_node: u32, // offset=4
    pub sq_port: u32, // offset=8
}
unsafe impl Sync for sockaddr_qrtr {}
const _: [(); 12] = [(); core::mem::size_of::<sockaddr_qrtr>()];
const _: [(); 4] = [(); core::mem::align_of::<sockaddr_qrtr>()];
const _: [(); 0] = [(); core::mem::offset_of!(sockaddr_qrtr, sq_family)];
const _: [(); 4] = [(); core::mem::offset_of!(sockaddr_qrtr, sq_node)];
const _: [(); 8] = [(); core::mem::offset_of!(sockaddr_qrtr, sq_port)];

// kernel-abi | clang sizeof=2 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct sockaddr_unsized {
    _pad_0: [u8; 2],
}
unsafe impl Sync for sockaddr_unsized {}
const _: [(); 2] = [(); core::mem::size_of::<sockaddr_unsized>()];
const _: [(); 2] = [(); core::mem::align_of::<sockaddr_unsized>()];

// kernel-abi | clang sizeof=128 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct socket {
    _pad_0: [u8; 128],
}
unsafe impl Sync for socket {}
const _: [(); 128] = [(); core::mem::size_of::<socket>()];
const _: [(); 64] = [(); core::mem::align_of::<socket>()];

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

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 964],
    pub rcu_read_lock_nesting: i32, // offset=964
    _pad_1: [u8; 848],
    pub comm: [u8; 16], // offset=1816
    _pad_2: [u8; 2136],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 964] = [(); core::mem::offset_of!(task_struct, rcu_read_lock_nesting)];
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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlchip_serial_id_v01 {
    pub serial_id_msb: u32, // offset=0
    pub serial_id_lsb: u32, // offset=4
}
unsafe impl Sync for wlchip_serial_id_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<wlchip_serial_id_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlchip_serial_id_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlchip_serial_id_v01, serial_id_msb)];
const _: [(); 4] = [(); core::mem::offset_of!(wlchip_serial_id_v01, serial_id_lsb)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_athdiag_read_req_msg_v01 {
    pub offset: u32, // offset=0
    pub mem_type: u32, // offset=4
    pub data_len: u32, // offset=8
}
unsafe impl Sync for wlfw_athdiag_read_req_msg_v01 {}
const _: [(); 12] = [(); core::mem::size_of::<wlfw_athdiag_read_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_athdiag_read_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_athdiag_read_req_msg_v01, offset)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_athdiag_read_req_msg_v01, mem_type)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_athdiag_read_req_msg_v01, data_len)];

// kernel-abi | clang sizeof=6156 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_athdiag_read_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub data_valid: u8, // offset=4
    _pad_0: [u8; 3],
    pub data_len: u32, // offset=8
    pub data: [u8; 6144], // offset=12
}
unsafe impl Sync for wlfw_athdiag_read_resp_msg_v01 {}
const _: [(); 6156] = [(); core::mem::size_of::<wlfw_athdiag_read_resp_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_athdiag_read_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_athdiag_read_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_athdiag_read_resp_msg_v01, data_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_athdiag_read_resp_msg_v01, data_len)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_athdiag_read_resp_msg_v01, data)];

// kernel-abi | clang sizeof=6156 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_athdiag_write_req_msg_v01 {
    pub offset: u32, // offset=0
    pub mem_type: u32, // offset=4
    pub data_len: u32, // offset=8
    pub data: [u8; 6144], // offset=12
}
unsafe impl Sync for wlfw_athdiag_write_req_msg_v01 {}
const _: [(); 6156] = [(); core::mem::size_of::<wlfw_athdiag_write_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_athdiag_write_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_athdiag_write_req_msg_v01, offset)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_athdiag_write_req_msg_v01, mem_type)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_athdiag_write_req_msg_v01, data_len)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_athdiag_write_req_msg_v01, data)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_athdiag_write_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_athdiag_write_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_athdiag_write_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_athdiag_write_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_athdiag_write_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_aux_uc_info_req_msg_v01 {
    pub addr: u64, // offset=0
    pub size: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlfw_aux_uc_info_req_msg_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_aux_uc_info_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_aux_uc_info_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_aux_uc_info_req_msg_v01, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_aux_uc_info_req_msg_v01, size)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_aux_uc_info_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_aux_uc_info_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_aux_uc_info_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_aux_uc_info_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_aux_uc_info_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=6180 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_bdf_download_req_msg_v01 {
    pub valid: u8, // offset=0
    pub file_id_valid: u8, // offset=1
    _pad_0: [u8; 2],
    pub file_id: i32, // offset=4
    pub total_size_valid: u8, // offset=8
    _pad_1: [u8; 3],
    pub total_size: u32, // offset=12
    pub seg_id_valid: u8, // offset=16
    _pad_2: [u8; 3],
    pub seg_id: u32, // offset=20
    pub data_valid: u8, // offset=24
    _pad_3: [u8; 3],
    pub data_len: u32, // offset=28
    pub data: [u8; 6144], // offset=32
    pub end_valid: u8, // offset=6176
    pub end: u8, // offset=6177
    pub bdf_type_valid: u8, // offset=6178
    pub bdf_type: u8, // offset=6179
}
unsafe impl Sync for wlfw_bdf_download_req_msg_v01 {}
const _: [(); 6180] = [(); core::mem::size_of::<wlfw_bdf_download_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_bdf_download_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, valid)];
const _: [(); 1] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, file_id_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, file_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, total_size_valid)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, total_size)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, seg_id_valid)];
const _: [(); 20] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, seg_id)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, data_valid)];
const _: [(); 28] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, data_len)];
const _: [(); 32] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, data)];
const _: [(); 6176] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, end_valid)];
const _: [(); 6177] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, end)];
const _: [(); 6178] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, bdf_type_valid)];
const _: [(); 6179] = [(); core::mem::offset_of!(wlfw_bdf_download_req_msg_v01, bdf_type)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlfw_bdf_download_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    _pad_0: [u8; 20],
}
unsafe impl Sync for wlfw_bdf_download_resp_msg_v01 {}
const _: [(); 24] = [(); core::mem::size_of::<wlfw_bdf_download_resp_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_bdf_download_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_bdf_download_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_bmps_ctrl_req_msg_v01 {
    pub bmps_state: i32, // offset=0
}
unsafe impl Sync for wlfw_bmps_ctrl_req_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_bmps_ctrl_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_bmps_ctrl_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_bmps_ctrl_req_msg_v01, bmps_state)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_bmps_ctrl_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_bmps_ctrl_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_bmps_ctrl_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_bmps_ctrl_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_bmps_ctrl_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlfw_cal_report_req_msg_v01 {
    pub meta_data_len: u32, // offset=0
    _pad_0: [u8; 36],
}
unsafe impl Sync for wlfw_cal_report_req_msg_v01 {}
const _: [(); 40] = [(); core::mem::size_of::<wlfw_cal_report_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_cal_report_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_cal_report_req_msg_v01, meta_data_len)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_cal_report_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_cal_report_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_cal_report_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_cal_report_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_cal_report_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_cap_req_msg_v01 {
    _pad_0: [u8; 1],
}
unsafe impl Sync for wlfw_cap_req_msg_v01 {}
const _: [(); 1] = [(); core::mem::size_of::<wlfw_cap_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<wlfw_cap_req_msg_v01>()];

// kernel-abi | clang sizeof=2352 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_cap_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub chip_info_valid: u8, // offset=4
    _pad_0: [u8; 3],
    pub chip_info: wlfw_rf_chip_info_s_v01, // offset=8
    pub board_info_valid: u8, // offset=16
    _pad_1: [u8; 3],
    pub board_info: wlfw_rf_board_info_s_v01, // offset=20
    pub soc_info_valid: u8, // offset=24
    _pad_2: [u8; 3],
    pub soc_info: wlfw_soc_info_s_v01, // offset=28
    pub fw_version_info_valid: u8, // offset=32
    _pad_3: [u8; 3],
    pub fw_version_info: wlfw_fw_version_info_s_v01, // offset=36
    pub fw_build_id_valid: u8, // offset=76
    pub fw_build_id: [u8; 129], // offset=77
    _pad_4: [u8; 2],
    pub voltage_mv_valid: u8, // offset=208
    _pad_5: [u8; 3],
    pub voltage_mv: u32, // offset=212
    _pad_6: [u8; 24],
    pub fw_caps_valid: u8, // offset=240
    _pad_7: [u8; 7],
    pub fw_caps: u64, // offset=248
    pub rd_card_chain_cap_valid: u8, // offset=256
    _pad_8: [u8; 3],
    pub rd_card_chain_cap: i32, // offset=260
    pub dev_mem_info_valid: u8, // offset=264
    _pad_9: [u8; 7],
    pub dev_mem_info: [wlfw_dev_mem_info_s_v01; 4], // offset=272
    pub foundry_name_valid: u8, // offset=336
    pub foundry_name: [u8; 17], // offset=337
    _pad_10: [u8; 800],
    pub he_channel_width_cap_valid: u8, // offset=1154
    _pad_11: [u8; 1],
    pub he_channel_width_cap: i32, // offset=1156
    pub phy_qam_cap_valid: u8, // offset=1160
    _pad_12: [u8; 3],
    pub phy_qam_cap: i32, // offset=1164
    pub serial_id_valid: u8, // offset=1168
    _pad_13: [u8; 3],
    pub serial_id: wlchip_serial_id_v01, // offset=1172
    _pad_14: [u8; 1172],
}
unsafe impl Sync for wlfw_cap_resp_msg_v01 {}
const _: [(); 2352] = [(); core::mem::size_of::<wlfw_cap_resp_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_cap_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, chip_info_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, chip_info)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, board_info_valid)];
const _: [(); 20] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, board_info)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, soc_info_valid)];
const _: [(); 28] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, soc_info)];
const _: [(); 32] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, fw_version_info_valid)];
const _: [(); 36] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, fw_version_info)];
const _: [(); 76] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, fw_build_id_valid)];
const _: [(); 77] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, fw_build_id)];
const _: [(); 208] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, voltage_mv_valid)];
const _: [(); 212] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, voltage_mv)];
const _: [(); 240] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, fw_caps_valid)];
const _: [(); 248] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, fw_caps)];
const _: [(); 256] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, rd_card_chain_cap_valid)];
const _: [(); 260] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, rd_card_chain_cap)];
const _: [(); 264] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, dev_mem_info_valid)];
const _: [(); 272] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, dev_mem_info)];
const _: [(); 336] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, foundry_name_valid)];
const _: [(); 337] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, foundry_name)];
const _: [(); 1154] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, he_channel_width_cap_valid)];
const _: [(); 1156] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, he_channel_width_cap)];
const _: [(); 1160] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, phy_qam_cap_valid)];
const _: [(); 1164] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, phy_qam_cap)];
const _: [(); 1168] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, serial_id_valid)];
const _: [(); 1172] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, serial_id)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct wlfw_ce_cmn_register_config_v01 {
    _pad_0: [u8; 12],
}
unsafe impl Sync for wlfw_ce_cmn_register_config_v01 {}
const _: [(); 12] = [(); core::mem::size_of::<wlfw_ce_cmn_register_config_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_ce_cmn_register_config_v01>()];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_ce_svc_pipe_cfg_s_v01 {
    pub service_id: u32, // offset=0
    pub pipe_dir: i32, // offset=4
    pub pipe_num: u32, // offset=8
}
unsafe impl Sync for wlfw_ce_svc_pipe_cfg_s_v01 {}
const _: [(); 12] = [(); core::mem::size_of::<wlfw_ce_svc_pipe_cfg_s_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_ce_svc_pipe_cfg_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_ce_svc_pipe_cfg_s_v01, service_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_ce_svc_pipe_cfg_s_v01, pipe_dir)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_ce_svc_pipe_cfg_s_v01, pipe_num)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_ce_tgt_pipe_cfg_s_v01 {
    pub pipe_num: u32, // offset=0
    pub pipe_dir: i32, // offset=4
    pub nentries: u32, // offset=8
    pub nbytes_max: u32, // offset=12
    pub flags: u32, // offset=16
}
unsafe impl Sync for wlfw_ce_tgt_pipe_cfg_s_v01 {}
const _: [(); 20] = [(); core::mem::size_of::<wlfw_ce_tgt_pipe_cfg_s_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_ce_tgt_pipe_cfg_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_ce_tgt_pipe_cfg_s_v01, pipe_num)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_ce_tgt_pipe_cfg_s_v01, pipe_dir)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_ce_tgt_pipe_cfg_s_v01, nentries)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_ce_tgt_pipe_cfg_s_v01, nbytes_max)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_ce_tgt_pipe_cfg_s_v01, flags)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_dev_mem_info_s_v01 {
    pub start: u64, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for wlfw_dev_mem_info_s_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_dev_mem_info_s_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_dev_mem_info_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_dev_mem_info_s_v01, start)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_dev_mem_info_s_v01, size)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_device_info_req_msg_v01 {
    _pad_0: [u8; 1],
}
unsafe impl Sync for wlfw_device_info_req_msg_v01 {}
const _: [(); 1] = [(); core::mem::size_of::<wlfw_device_info_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<wlfw_device_info_req_msg_v01>()];

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_device_info_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub bar_addr_valid: u8, // offset=4
    _pad_0: [u8; 3],
    pub bar_addr: u64, // offset=8
    pub bar_size_valid: u8, // offset=16
    _pad_1: [u8; 3],
    pub bar_size: u32, // offset=20
    pub mhi_state_info_addr_valid: u8, // offset=24
    _pad_2: [u8; 7],
    pub mhi_state_info_addr: u64, // offset=32
    pub mhi_state_info_size_valid: u8, // offset=40
    _pad_3: [u8; 3],
    pub mhi_state_info_size: u32, // offset=44
    pub shared_mem_valid: u8, // offset=48
    _pad_4: [u8; 3],
    pub shared_mem_len: u32, // offset=52
    pub shared_mem: [wlfw_shared_mem_client_info_v01; 5], // offset=56
}
unsafe impl Sync for wlfw_device_info_resp_msg_v01 {}
const _: [(); 136] = [(); core::mem::size_of::<wlfw_device_info_resp_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_device_info_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_device_info_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_device_info_resp_msg_v01, bar_addr_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_device_info_resp_msg_v01, bar_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_device_info_resp_msg_v01, bar_size_valid)];
const _: [(); 20] = [(); core::mem::offset_of!(wlfw_device_info_resp_msg_v01, bar_size)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_device_info_resp_msg_v01, mhi_state_info_addr_valid)];
const _: [(); 32] = [(); core::mem::offset_of!(wlfw_device_info_resp_msg_v01, mhi_state_info_addr)];
const _: [(); 40] = [(); core::mem::offset_of!(wlfw_device_info_resp_msg_v01, mhi_state_info_size_valid)];
const _: [(); 44] = [(); core::mem::offset_of!(wlfw_device_info_resp_msg_v01, mhi_state_info_size)];
const _: [(); 48] = [(); core::mem::offset_of!(wlfw_device_info_resp_msg_v01, shared_mem_valid)];
const _: [(); 52] = [(); core::mem::offset_of!(wlfw_device_info_resp_msg_v01, shared_mem_len)];
const _: [(); 56] = [(); core::mem::offset_of!(wlfw_device_info_resp_msg_v01, shared_mem)];

// kernel-abi | clang sizeof=6152 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_driver_async_data_ind_msg_v01 {
    pub data_len: u32, // offset=0
    pub data: [u8; 6144], // offset=4
    pub r#type: u16, // offset=6148
    _pad_0: [u8; 2],
}
unsafe impl Sync for wlfw_driver_async_data_ind_msg_v01 {}
const _: [(); 6152] = [(); core::mem::size_of::<wlfw_driver_async_data_ind_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_driver_async_data_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_driver_async_data_ind_msg_v01, data_len)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_driver_async_data_ind_msg_v01, data)];
const _: [(); 6148] = [(); core::mem::offset_of!(wlfw_driver_async_data_ind_msg_v01, r#type)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_dynamic_feature_mask_req_msg_v01 {
    pub mask_valid: u8, // offset=0
    _pad_0: [u8; 7],
    pub mask: u64, // offset=8
}
unsafe impl Sync for wlfw_dynamic_feature_mask_req_msg_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_dynamic_feature_mask_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_dynamic_feature_mask_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_dynamic_feature_mask_req_msg_v01, mask_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_dynamic_feature_mask_req_msg_v01, mask)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_dynamic_feature_mask_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub prev_mask_valid: u8, // offset=4
    _pad_0: [u8; 3],
    pub prev_mask: u64, // offset=8
    pub curr_mask_valid: u8, // offset=16
    _pad_1: [u8; 7],
    pub curr_mask: u64, // offset=24
}
unsafe impl Sync for wlfw_dynamic_feature_mask_resp_msg_v01 {}
const _: [(); 32] = [(); core::mem::size_of::<wlfw_dynamic_feature_mask_resp_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_dynamic_feature_mask_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_dynamic_feature_mask_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_dynamic_feature_mask_resp_msg_v01, prev_mask_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_dynamic_feature_mask_resp_msg_v01, prev_mask)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_dynamic_feature_mask_resp_msg_v01, curr_mask_valid)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_dynamic_feature_mask_resp_msg_v01, curr_mask)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlfw_fw_init_done_ind_msg_v01 {
    pub hang_data_addr_offset_valid: u8, // offset=0
    _pad_0: [u8; 3],
    pub hang_data_addr_offset: u32, // offset=4
    pub hang_data_length_valid: u8, // offset=8
    _pad_1: [u8; 1],
    pub hang_data_length: u16, // offset=10
    _pad_2: [u8; 12],
}
unsafe impl Sync for wlfw_fw_init_done_ind_msg_v01 {}
const _: [(); 24] = [(); core::mem::size_of::<wlfw_fw_init_done_ind_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_fw_init_done_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_fw_init_done_ind_msg_v01, hang_data_addr_offset_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_fw_init_done_ind_msg_v01, hang_data_addr_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_fw_init_done_ind_msg_v01, hang_data_length_valid)];
const _: [(); 10] = [(); core::mem::offset_of!(wlfw_fw_init_done_ind_msg_v01, hang_data_length)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_fw_version_info {
    pub fw_version: u32, // offset=0
    pub fw_build_timestamp: [u8; 33], // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for wlfw_fw_version_info {}
const _: [(); 40] = [(); core::mem::size_of::<wlfw_fw_version_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_fw_version_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_fw_version_info, fw_version)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_fw_version_info, fw_build_timestamp)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_fw_version_info_s_v01 {
    pub fw_version: u32, // offset=0
    pub fw_build_timestamp: [u8; 33], // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for wlfw_fw_version_info_s_v01 {}
const _: [(); 40] = [(); core::mem::size_of::<wlfw_fw_version_info_s_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_fw_version_info_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_fw_version_info_s_v01, fw_version)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_fw_version_info_s_v01, fw_build_timestamp)];

// kernel-abi | clang sizeof=6152 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_get_info_req_msg_v01 {
    pub r#type: u8, // offset=0
    _pad_0: [u8; 3],
    pub data_len: u32, // offset=4
    pub data: [u8; 6144], // offset=8
}
unsafe impl Sync for wlfw_get_info_req_msg_v01 {}
const _: [(); 6152] = [(); core::mem::size_of::<wlfw_get_info_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_get_info_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_get_info_req_msg_v01, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_get_info_req_msg_v01, data_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_get_info_req_msg_v01, data)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct wlfw_get_info_resp_msg_v01 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlfw_get_info_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_get_info_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_get_info_resp_msg_v01>()];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_gpio_config_v01 {
    pub gpio_num: u32, // offset=0
    pub gpio_name: u32, // offset=4
    pub pmic_index: u32, // offset=8
    pub gpio_type: u8, // offset=12
    pub output_value: u8, // offset=13
    pub func: u8, // offset=14
    pub direction: u8, // offset=15
    pub drive_strength: u8, // offset=16
    pub bias: u8, // offset=17
    pub is_clk: u8, // offset=18
    pub is_wake: u8, // offset=19
    pub intrpt_trigger_type: u8, // offset=20
    pub priority: u8, // offset=21
    _pad_0: [u8; 2],
    pub gpio_bitreserved: u32, // offset=24
}
unsafe impl Sync for wlfw_gpio_config_v01 {}
const _: [(); 28] = [(); core::mem::size_of::<wlfw_gpio_config_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_gpio_config_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, gpio_num)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, gpio_name)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, pmic_index)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, gpio_type)];
const _: [(); 13] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, output_value)];
const _: [(); 14] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, func)];
const _: [(); 15] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, direction)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, drive_strength)];
const _: [(); 17] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, bias)];
const _: [(); 18] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, is_clk)];
const _: [(); 19] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, is_wake)];
const _: [(); 20] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, intrpt_trigger_type)];
const _: [(); 21] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, priority)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_gpio_config_v01, gpio_bitreserved)];

// kernel-abi | clang sizeof=1040 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_host_cap_req_msg_v01 {
    pub num_clients_valid: u8, // offset=0
    _pad_0: [u8; 3],
    pub num_clients: u32, // offset=4
    _pad_1: [u8; 146],
    pub bdf_support_valid: u8, // offset=154
    pub bdf_support: u8, // offset=155
    _pad_2: [u8; 10],
    pub cal_done_valid: u8, // offset=166
    pub cal_done: u8, // offset=167
    _pad_3: [u8; 80],
    pub ddr_range_valid: u8, // offset=248
    _pad_4: [u8; 7],
    pub ddr_range: [wlfw_host_ddr_range_s_v01; 3], // offset=256
    pub host_build_type_valid: u8, // offset=304
    _pad_5: [u8; 3],
    pub host_build_type: i32, // offset=308
    pub mlo_capable_valid: u8, // offset=312
    pub mlo_capable: u8, // offset=313
    pub mlo_chip_id_valid: u8, // offset=314
    _pad_6: [u8; 1],
    pub mlo_chip_id: u16, // offset=316
    pub mlo_group_id_valid: u8, // offset=318
    pub mlo_group_id: u8, // offset=319
    pub max_mlo_peer_valid: u8, // offset=320
    _pad_7: [u8; 1],
    pub max_mlo_peer: u16, // offset=322
    pub mlo_num_chips_valid: u8, // offset=324
    pub mlo_num_chips: u8, // offset=325
    pub mlo_chip_info_valid: u8, // offset=326
    pub mlo_chip_info: [mlo_chip_info_s_v01; 3], // offset=327
    pub feature_list_valid: u8, // offset=345
    _pad_8: [u8; 6],
    pub feature_list: u64, // offset=352
    _pad_9: [u8; 12],
    pub wlan_enable_delay_valid: u8, // offset=372
    _pad_10: [u8; 3],
    pub wlan_enable_delay: u32, // offset=376
    pub ddr_type_valid: u8, // offset=380
    _pad_11: [u8; 3],
    pub ddr_type: u32, // offset=384
    pub gpio_info_valid: u8, // offset=388
    _pad_12: [u8; 3],
    pub gpio_info_len: u32, // offset=392
    pub gpio_info: [u32; 20], // offset=396
    _pad_13: [u8; 88],
    pub gpio_config_valid: u8, // offset=564
    _pad_14: [u8; 3],
    pub gpio_config_len: u32, // offset=568
    pub gpio_config: [wlfw_gpio_config_v01; 15], // offset=572
    _pad_15: [u8; 48],
}
unsafe impl Sync for wlfw_host_cap_req_msg_v01 {}
const _: [(); 1040] = [(); core::mem::size_of::<wlfw_host_cap_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_host_cap_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, num_clients_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, num_clients)];
const _: [(); 154] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, bdf_support_valid)];
const _: [(); 155] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, bdf_support)];
const _: [(); 166] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, cal_done_valid)];
const _: [(); 167] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, cal_done)];
const _: [(); 248] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, ddr_range_valid)];
const _: [(); 256] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, ddr_range)];
const _: [(); 304] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, host_build_type_valid)];
const _: [(); 308] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, host_build_type)];
const _: [(); 312] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, mlo_capable_valid)];
const _: [(); 313] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, mlo_capable)];
const _: [(); 314] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, mlo_chip_id_valid)];
const _: [(); 316] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, mlo_chip_id)];
const _: [(); 318] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, mlo_group_id_valid)];
const _: [(); 319] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, mlo_group_id)];
const _: [(); 320] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, max_mlo_peer_valid)];
const _: [(); 322] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, max_mlo_peer)];
const _: [(); 324] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, mlo_num_chips_valid)];
const _: [(); 325] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, mlo_num_chips)];
const _: [(); 326] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, mlo_chip_info_valid)];
const _: [(); 327] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, mlo_chip_info)];
const _: [(); 345] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, feature_list_valid)];
const _: [(); 352] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, feature_list)];
const _: [(); 372] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, wlan_enable_delay_valid)];
const _: [(); 376] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, wlan_enable_delay)];
const _: [(); 380] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, ddr_type_valid)];
const _: [(); 384] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, ddr_type)];
const _: [(); 388] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, gpio_info_valid)];
const _: [(); 392] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, gpio_info_len)];
const _: [(); 396] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, gpio_info)];
const _: [(); 564] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, gpio_config_valid)];
const _: [(); 568] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, gpio_config_len)];
const _: [(); 572] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, gpio_config)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_host_cap_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_host_cap_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_host_cap_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_host_cap_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_host_cap_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_host_ddr_range_s_v01 {
    pub start: u64, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for wlfw_host_ddr_range_s_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_host_ddr_range_s_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_host_ddr_range_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_host_ddr_range_s_v01, start)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_host_ddr_range_s_v01, size)];

// kernel-abi | clang sizeof=60 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_ind_register_req_msg_v01 {
    pub fw_ready_enable_valid: u8, // offset=0
    pub fw_ready_enable: u8, // offset=1
    _pad_0: [u8; 4],
    pub msa_ready_enable_valid: u8, // offset=6
    pub msa_ready_enable: u8, // offset=7
    pub pin_connect_result_enable_valid: u8, // offset=8
    pub pin_connect_result_enable: u8, // offset=9
    pub client_id_valid: u8, // offset=10
    _pad_1: [u8; 1],
    pub client_id: u32, // offset=12
    _pad_2: [u8; 4],
    pub fw_init_done_enable_valid: u8, // offset=20
    pub fw_init_done_enable: u8, // offset=21
    pub rejuvenate_enable_valid: u8, // offset=22
    _pad_3: [u8; 1],
    pub rejuvenate_enable: u32, // offset=24
    _pad_4: [u8; 2],
    pub cal_done_enable_valid: u8, // offset=30
    pub cal_done_enable: u8, // offset=31
    pub qdss_trace_req_mem_enable_valid: u8, // offset=32
    pub qdss_trace_req_mem_enable: u8, // offset=33
    pub qdss_trace_save_enable_valid: u8, // offset=34
    pub qdss_trace_save_enable: u8, // offset=35
    pub qdss_trace_free_enable_valid: u8, // offset=36
    pub qdss_trace_free_enable: u8, // offset=37
    pub respond_get_info_enable_valid: u8, // offset=38
    pub respond_get_info_enable: u8, // offset=39
    _pad_5: [u8; 2],
    pub wfc_call_twt_config_enable_valid: u8, // offset=42
    pub wfc_call_twt_config_enable: u8, // offset=43
    _pad_6: [u8; 2],
    pub m3_dump_upload_segments_req_enable_valid: u8, // offset=46
    pub m3_dump_upload_segments_req_enable: u8, // offset=47
    _pad_7: [u8; 2],
    pub async_data_enable_valid: u8, // offset=50
    pub async_data_enable: u8, // offset=51
    _pad_8: [u8; 2],
    pub xo_trim_enable_valid: u8, // offset=54
    pub xo_trim_enable: u8, // offset=55
    _pad_9: [u8; 4],
}
unsafe impl Sync for wlfw_ind_register_req_msg_v01 {}
const _: [(); 60] = [(); core::mem::size_of::<wlfw_ind_register_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_ind_register_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, fw_ready_enable_valid)];
const _: [(); 1] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, fw_ready_enable)];
const _: [(); 6] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, msa_ready_enable_valid)];
const _: [(); 7] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, msa_ready_enable)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, pin_connect_result_enable_valid)];
const _: [(); 9] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, pin_connect_result_enable)];
const _: [(); 10] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, client_id_valid)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, client_id)];
const _: [(); 20] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, fw_init_done_enable_valid)];
const _: [(); 21] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, fw_init_done_enable)];
const _: [(); 22] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, rejuvenate_enable_valid)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, rejuvenate_enable)];
const _: [(); 30] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, cal_done_enable_valid)];
const _: [(); 31] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, cal_done_enable)];
const _: [(); 32] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, qdss_trace_req_mem_enable_valid)];
const _: [(); 33] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, qdss_trace_req_mem_enable)];
const _: [(); 34] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, qdss_trace_save_enable_valid)];
const _: [(); 35] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, qdss_trace_save_enable)];
const _: [(); 36] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, qdss_trace_free_enable_valid)];
const _: [(); 37] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, qdss_trace_free_enable)];
const _: [(); 38] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, respond_get_info_enable_valid)];
const _: [(); 39] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, respond_get_info_enable)];
const _: [(); 42] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, wfc_call_twt_config_enable_valid)];
const _: [(); 43] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, wfc_call_twt_config_enable)];
const _: [(); 46] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, m3_dump_upload_segments_req_enable_valid)];
const _: [(); 47] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, m3_dump_upload_segments_req_enable)];
const _: [(); 50] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, async_data_enable_valid)];
const _: [(); 51] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, async_data_enable)];
const _: [(); 54] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, xo_trim_enable_valid)];
const _: [(); 55] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, xo_trim_enable)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_ind_register_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub fw_status_valid: u8, // offset=4
    _pad_0: [u8; 3],
    pub fw_status: u64, // offset=8
}
unsafe impl Sync for wlfw_ind_register_resp_msg_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_ind_register_resp_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_ind_register_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_ind_register_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_ind_register_resp_msg_v01, fw_status_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_ind_register_resp_msg_v01, fw_status)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_ini_req_msg_v01 {
    pub enablefwlog_valid: u8, // offset=0
    pub enablefwlog: u8, // offset=1
}
unsafe impl Sync for wlfw_ini_req_msg_v01 {}
const _: [(); 2] = [(); core::mem::size_of::<wlfw_ini_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<wlfw_ini_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_ini_req_msg_v01, enablefwlog_valid)];
const _: [(); 1] = [(); core::mem::offset_of!(wlfw_ini_req_msg_v01, enablefwlog)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_ini_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_ini_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_ini_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_ini_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_ini_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_m3_dump_upload_done_req_msg_v01 {
    pub pdev_id: u32, // offset=0
    pub status: u32, // offset=4
}
unsafe impl Sync for wlfw_m3_dump_upload_done_req_msg_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<wlfw_m3_dump_upload_done_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_m3_dump_upload_done_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_m3_dump_upload_done_req_msg_v01, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_m3_dump_upload_done_req_msg_v01, status)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_m3_dump_upload_done_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_m3_dump_upload_done_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_m3_dump_upload_done_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_m3_dump_upload_done_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_m3_dump_upload_done_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=488 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_m3_dump_upload_segments_req_ind_msg_v01 {
    pub pdev_id: u32, // offset=0
    pub no_of_valid_segments: u32, // offset=4
    pub m3_segment: [wlfw_m3_segment_info_s_v01; 10], // offset=8
}
unsafe impl Sync for wlfw_m3_dump_upload_segments_req_ind_msg_v01 {}
const _: [(); 488] = [(); core::mem::size_of::<wlfw_m3_dump_upload_segments_req_ind_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_m3_dump_upload_segments_req_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_m3_dump_upload_segments_req_ind_msg_v01, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_m3_dump_upload_segments_req_ind_msg_v01, no_of_valid_segments)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_m3_dump_upload_segments_req_ind_msg_v01, m3_segment)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_m3_info_req_msg_v01 {
    pub addr: u64, // offset=0
    pub size: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlfw_m3_info_req_msg_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_m3_info_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_m3_info_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_m3_info_req_msg_v01, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_m3_info_req_msg_v01, size)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_m3_info_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_m3_info_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_m3_info_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_m3_info_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_m3_info_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_m3_segment_info_s_v01 {
    pub r#type: i32, // offset=0
    _pad_0: [u8; 4],
    pub addr: u64, // offset=8
    pub size: u64, // offset=16
    pub name: [u8; 17], // offset=24
    _pad_1: [u8; 7],
}
unsafe impl Sync for wlfw_m3_segment_info_s_v01 {}
const _: [(); 48] = [(); core::mem::size_of::<wlfw_m3_segment_info_s_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_m3_segment_info_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_m3_segment_info_s_v01, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_m3_segment_info_s_v01, addr)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_m3_segment_info_s_v01, size)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_m3_segment_info_s_v01, name)];

// kernel-abi | clang sizeof=7 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_mac_addr_req_msg_v01 {
    pub mac_addr_valid: u8, // offset=0
    pub mac_addr: [u8; 6], // offset=1
}
unsafe impl Sync for wlfw_mac_addr_req_msg_v01 {}
const _: [(); 7] = [(); core::mem::size_of::<wlfw_mac_addr_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<wlfw_mac_addr_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_mac_addr_req_msg_v01, mac_addr_valid)];
const _: [(); 1] = [(); core::mem::offset_of!(wlfw_mac_addr_req_msg_v01, mac_addr)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_mac_addr_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_mac_addr_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_mac_addr_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_mac_addr_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_mac_addr_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_mem_seg_resp_s_v01 {
    pub addr: u64, // offset=0
    pub size: u32, // offset=8
    pub r#type: i32, // offset=12
    _pad_0: [u8; 8],
}
unsafe impl Sync for wlfw_mem_seg_resp_s_v01 {}
const _: [(); 24] = [(); core::mem::size_of::<wlfw_mem_seg_resp_s_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_mem_seg_resp_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_mem_seg_resp_s_v01, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_mem_seg_resp_s_v01, size)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_mem_seg_resp_s_v01, r#type)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlfw_mem_seg_s_v01 {
    pub size: u32, // offset=0
    pub r#type: i32, // offset=4
    _pad_0: [u8; 40],
}
unsafe impl Sync for wlfw_mem_seg_s_v01 {}
const _: [(); 48] = [(); core::mem::size_of::<wlfw_mem_seg_s_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_mem_seg_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_mem_seg_s_v01, size)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_mem_seg_s_v01, r#type)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_memory_region_info_s_v01 {
    pub region_addr: u64, // offset=0
    pub size: u32, // offset=8
    pub secure_flag: u8, // offset=12
    _pad_0: [u8; 3],
}
unsafe impl Sync for wlfw_memory_region_info_s_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_memory_region_info_s_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_memory_region_info_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_memory_region_info_s_v01, region_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_memory_region_info_s_v01, size)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_memory_region_info_s_v01, secure_flag)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_misc_req_msg_v01 {
    pub r#type: i32, // offset=0
}
unsafe impl Sync for wlfw_misc_req_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_misc_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_misc_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_misc_req_msg_v01, r#type)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_misc_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_misc_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_misc_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_misc_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_misc_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_msa_info_req_msg_v01 {
    pub msa_addr: u64, // offset=0
    pub size: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlfw_msa_info_req_msg_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_msa_info_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_msa_info_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_msa_info_req_msg_v01, msa_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_msa_info_req_msg_v01, size)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_msa_info_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub mem_region_info_len: u32, // offset=4
    pub mem_region_info: [wlfw_memory_region_info_s_v01; 2], // offset=8
}
unsafe impl Sync for wlfw_msa_info_resp_msg_v01 {}
const _: [(); 40] = [(); core::mem::size_of::<wlfw_msa_info_resp_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_msa_info_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_msa_info_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_msa_info_resp_msg_v01, mem_region_info_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_msa_info_resp_msg_v01, mem_region_info)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_msa_ready_ind_msg_v01 {
    pub hang_data_addr_offset_valid: u8, // offset=0
    _pad_0: [u8; 3],
    pub hang_data_addr_offset: u32, // offset=4
    pub hang_data_length_valid: u8, // offset=8
    _pad_1: [u8; 1],
    pub hang_data_length: u16, // offset=10
}
unsafe impl Sync for wlfw_msa_ready_ind_msg_v01 {}
const _: [(); 12] = [(); core::mem::size_of::<wlfw_msa_ready_ind_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_msa_ready_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_msa_ready_ind_msg_v01, hang_data_addr_offset_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_msa_ready_ind_msg_v01, hang_data_addr_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_msa_ready_ind_msg_v01, hang_data_length_valid)];
const _: [(); 10] = [(); core::mem::offset_of!(wlfw_msa_ready_ind_msg_v01, hang_data_length)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_msa_ready_req_msg_v01 {
    _pad_0: [u8; 1],
}
unsafe impl Sync for wlfw_msa_ready_req_msg_v01 {}
const _: [(); 1] = [(); core::mem::size_of::<wlfw_msa_ready_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<wlfw_msa_ready_req_msg_v01>()];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_msa_ready_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_msa_ready_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_msa_ready_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_msa_ready_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_msa_ready_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_pin_connect_result_ind_msg_v01 {
    pub pwr_pin_result_valid: u8, // offset=0
    _pad_0: [u8; 3],
    pub pwr_pin_result: u32, // offset=4
    pub phy_io_pin_result_valid: u8, // offset=8
    _pad_1: [u8; 3],
    pub phy_io_pin_result: u32, // offset=12
    pub rf_pin_result_valid: u8, // offset=16
    _pad_2: [u8; 3],
    pub rf_pin_result: u32, // offset=20
}
unsafe impl Sync for wlfw_pin_connect_result_ind_msg_v01 {}
const _: [(); 24] = [(); core::mem::size_of::<wlfw_pin_connect_result_ind_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_pin_connect_result_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_pin_connect_result_ind_msg_v01, pwr_pin_result_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_pin_connect_result_ind_msg_v01, pwr_pin_result)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_pin_connect_result_ind_msg_v01, phy_io_pin_result_valid)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_pin_connect_result_ind_msg_v01, phy_io_pin_result)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_pin_connect_result_ind_msg_v01, rf_pin_result_valid)];
const _: [(); 20] = [(); core::mem::offset_of!(wlfw_pin_connect_result_ind_msg_v01, rf_pin_result)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_power_save_req_msg_v01 {
    pub power_save_mode_valid: u8, // offset=0
    _pad_0: [u8; 3],
    pub power_save_mode: i32, // offset=4
}
unsafe impl Sync for wlfw_power_save_req_msg_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<wlfw_power_save_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_power_save_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_power_save_req_msg_v01, power_save_mode_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_power_save_req_msg_v01, power_save_mode)];

// kernel-abi | clang sizeof=6172 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_qdss_trace_config_download_req_msg_v01 {
    pub total_size_valid: u8, // offset=0
    _pad_0: [u8; 3],
    pub total_size: u32, // offset=4
    pub seg_id_valid: u8, // offset=8
    _pad_1: [u8; 3],
    pub seg_id: u32, // offset=12
    pub data_valid: u8, // offset=16
    _pad_2: [u8; 3],
    pub data_len: u32, // offset=20
    pub data: [u8; 6144], // offset=24
    pub end_valid: u8, // offset=6168
    pub end: u8, // offset=6169
    _pad_3: [u8; 2],
}
unsafe impl Sync for wlfw_qdss_trace_config_download_req_msg_v01 {}
const _: [(); 6172] = [(); core::mem::size_of::<wlfw_qdss_trace_config_download_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_qdss_trace_config_download_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_qdss_trace_config_download_req_msg_v01, total_size_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_qdss_trace_config_download_req_msg_v01, total_size)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_qdss_trace_config_download_req_msg_v01, seg_id_valid)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_qdss_trace_config_download_req_msg_v01, seg_id)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_qdss_trace_config_download_req_msg_v01, data_valid)];
const _: [(); 20] = [(); core::mem::offset_of!(wlfw_qdss_trace_config_download_req_msg_v01, data_len)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_qdss_trace_config_download_req_msg_v01, data)];
const _: [(); 6168] = [(); core::mem::offset_of!(wlfw_qdss_trace_config_download_req_msg_v01, end_valid)];
const _: [(); 6169] = [(); core::mem::offset_of!(wlfw_qdss_trace_config_download_req_msg_v01, end)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_qdss_trace_config_download_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_qdss_trace_config_download_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_qdss_trace_config_download_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_qdss_trace_config_download_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_qdss_trace_config_download_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_qdss_trace_data_req_msg_v01 {
    pub seg_id: u32, // offset=0
}
unsafe impl Sync for wlfw_qdss_trace_data_req_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_qdss_trace_data_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_qdss_trace_data_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_qdss_trace_data_req_msg_v01, seg_id)];

// kernel-abi | clang sizeof=6176 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_qdss_trace_data_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub total_size_valid: u8, // offset=4
    _pad_0: [u8; 3],
    pub total_size: u32, // offset=8
    pub seg_id_valid: u8, // offset=12
    _pad_1: [u8; 3],
    pub seg_id: u32, // offset=16
    pub data_valid: u8, // offset=20
    _pad_2: [u8; 3],
    pub data_len: u32, // offset=24
    pub data: [u8; 6144], // offset=28
    pub end_valid: u8, // offset=6172
    pub end: u8, // offset=6173
    _pad_3: [u8; 2],
}
unsafe impl Sync for wlfw_qdss_trace_data_resp_msg_v01 {}
const _: [(); 6176] = [(); core::mem::size_of::<wlfw_qdss_trace_data_resp_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_qdss_trace_data_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_qdss_trace_data_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_qdss_trace_data_resp_msg_v01, total_size_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_qdss_trace_data_resp_msg_v01, total_size)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_qdss_trace_data_resp_msg_v01, seg_id_valid)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_qdss_trace_data_resp_msg_v01, seg_id)];
const _: [(); 20] = [(); core::mem::offset_of!(wlfw_qdss_trace_data_resp_msg_v01, data_valid)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_qdss_trace_data_resp_msg_v01, data_len)];
const _: [(); 28] = [(); core::mem::offset_of!(wlfw_qdss_trace_data_resp_msg_v01, data)];
const _: [(); 6172] = [(); core::mem::offset_of!(wlfw_qdss_trace_data_resp_msg_v01, end_valid)];
const _: [(); 6173] = [(); core::mem::offset_of!(wlfw_qdss_trace_data_resp_msg_v01, end)];

// kernel-abi | clang sizeof=1264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_qdss_trace_mem_info_req_msg_v01 {
    pub mem_seg_len: u32, // offset=0
    _pad_0: [u8; 4],
    pub mem_seg: [wlfw_mem_seg_resp_s_v01; 52], // offset=8
    _pad_1: [u8; 8],
}
unsafe impl Sync for wlfw_qdss_trace_mem_info_req_msg_v01 {}
const _: [(); 1264] = [(); core::mem::size_of::<wlfw_qdss_trace_mem_info_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_qdss_trace_mem_info_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_qdss_trace_mem_info_req_msg_v01, mem_seg_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_qdss_trace_mem_info_req_msg_v01, mem_seg)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_qdss_trace_mem_info_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_qdss_trace_mem_info_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_qdss_trace_mem_info_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_qdss_trace_mem_info_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_qdss_trace_mem_info_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_qdss_trace_mode_req_msg_v01 {
    pub mode_valid: u8, // offset=0
    _pad_0: [u8; 3],
    pub mode: i32, // offset=4
    pub option_valid: u8, // offset=8
    _pad_1: [u8; 7],
    pub option: u64, // offset=16
    pub hw_trc_disable_override_valid: u8, // offset=24
    _pad_2: [u8; 3],
    pub hw_trc_disable_override: i32, // offset=28
}
unsafe impl Sync for wlfw_qdss_trace_mode_req_msg_v01 {}
const _: [(); 32] = [(); core::mem::size_of::<wlfw_qdss_trace_mode_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_qdss_trace_mode_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_qdss_trace_mode_req_msg_v01, mode_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_qdss_trace_mode_req_msg_v01, mode)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_qdss_trace_mode_req_msg_v01, option_valid)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_qdss_trace_mode_req_msg_v01, option)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_qdss_trace_mode_req_msg_v01, hw_trc_disable_override_valid)];
const _: [(); 28] = [(); core::mem::offset_of!(wlfw_qdss_trace_mode_req_msg_v01, hw_trc_disable_override)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_qdss_trace_mode_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_qdss_trace_mode_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_qdss_trace_mode_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_qdss_trace_mode_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_qdss_trace_mode_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=2504 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_qdss_trace_req_mem_ind_msg_v01 {
    pub mem_seg_len: u32, // offset=0
    _pad_0: [u8; 4],
    pub mem_seg: [wlfw_mem_seg_s_v01; 52], // offset=8
}
unsafe impl Sync for wlfw_qdss_trace_req_mem_ind_msg_v01 {}
const _: [(); 2504] = [(); core::mem::size_of::<wlfw_qdss_trace_req_mem_ind_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_qdss_trace_req_mem_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_qdss_trace_req_mem_ind_msg_v01, mem_seg_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_qdss_trace_req_mem_ind_msg_v01, mem_seg)];

// kernel-abi | clang sizeof=1288 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_qdss_trace_save_ind_msg_v01 {
    pub source: u32, // offset=0
    pub total_size: u32, // offset=4
    pub mem_seg_valid: u8, // offset=8
    _pad_0: [u8; 3],
    pub mem_seg_len: u32, // offset=12
    pub mem_seg: [wlfw_mem_seg_resp_s_v01; 52], // offset=16
    pub file_name_valid: u8, // offset=1264
    pub file_name: [u8; 17], // offset=1265
    _pad_1: [u8; 6],
}
unsafe impl Sync for wlfw_qdss_trace_save_ind_msg_v01 {}
const _: [(); 1288] = [(); core::mem::size_of::<wlfw_qdss_trace_save_ind_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_qdss_trace_save_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_qdss_trace_save_ind_msg_v01, source)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_qdss_trace_save_ind_msg_v01, total_size)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_qdss_trace_save_ind_msg_v01, mem_seg_valid)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_qdss_trace_save_ind_msg_v01, mem_seg_len)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_qdss_trace_save_ind_msg_v01, mem_seg)];
const _: [(); 1264] = [(); core::mem::offset_of!(wlfw_qdss_trace_save_ind_msg_v01, file_name_valid)];
const _: [(); 1265] = [(); core::mem::offset_of!(wlfw_qdss_trace_save_ind_msg_v01, file_name)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_rejuvenate_ack_req_msg_v01 {
    _pad_0: [u8; 1],
}
unsafe impl Sync for wlfw_rejuvenate_ack_req_msg_v01 {}
const _: [(); 1] = [(); core::mem::size_of::<wlfw_rejuvenate_ack_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<wlfw_rejuvenate_ack_req_msg_v01>()];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_rejuvenate_ack_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_rejuvenate_ack_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_rejuvenate_ack_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_rejuvenate_ack_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_rejuvenate_ack_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=138 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_rejuvenate_ind_msg_v01 {
    pub cause_for_rejuvenation_valid: u8, // offset=0
    pub cause_for_rejuvenation: u8, // offset=1
    pub requesting_sub_system_valid: u8, // offset=2
    pub requesting_sub_system: u8, // offset=3
    pub line_number_valid: u8, // offset=4
    _pad_0: [u8; 1],
    pub line_number: u16, // offset=6
    pub function_name_valid: u8, // offset=8
    pub function_name: [u8; 129], // offset=9
}
unsafe impl Sync for wlfw_rejuvenate_ind_msg_v01 {}
const _: [(); 138] = [(); core::mem::size_of::<wlfw_rejuvenate_ind_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_rejuvenate_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_rejuvenate_ind_msg_v01, cause_for_rejuvenation_valid)];
const _: [(); 1] = [(); core::mem::offset_of!(wlfw_rejuvenate_ind_msg_v01, cause_for_rejuvenation)];
const _: [(); 2] = [(); core::mem::offset_of!(wlfw_rejuvenate_ind_msg_v01, requesting_sub_system_valid)];
const _: [(); 3] = [(); core::mem::offset_of!(wlfw_rejuvenate_ind_msg_v01, requesting_sub_system)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_rejuvenate_ind_msg_v01, line_number_valid)];
const _: [(); 6] = [(); core::mem::offset_of!(wlfw_rejuvenate_ind_msg_v01, line_number)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_rejuvenate_ind_msg_v01, function_name_valid)];
const _: [(); 9] = [(); core::mem::offset_of!(wlfw_rejuvenate_ind_msg_v01, function_name)];

// kernel-abi | clang sizeof=6160 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_respond_get_info_ind_msg_v01 {
    pub data_len: u32, // offset=0
    pub data: [u8; 6144], // offset=4
    _pad_0: [u8; 1],
    pub r#type: u8, // offset=6149
    _pad_1: [u8; 1],
    pub is_last: u8, // offset=6151
    _pad_2: [u8; 4],
    pub seq_no: u32, // offset=6156
}
unsafe impl Sync for wlfw_respond_get_info_ind_msg_v01 {}
const _: [(); 6160] = [(); core::mem::size_of::<wlfw_respond_get_info_ind_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_respond_get_info_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_respond_get_info_ind_msg_v01, data_len)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_respond_get_info_ind_msg_v01, data)];
const _: [(); 6149] = [(); core::mem::offset_of!(wlfw_respond_get_info_ind_msg_v01, r#type)];
const _: [(); 6151] = [(); core::mem::offset_of!(wlfw_respond_get_info_ind_msg_v01, is_last)];
const _: [(); 6156] = [(); core::mem::offset_of!(wlfw_respond_get_info_ind_msg_v01, seq_no)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_rf_board_info_s_v01 {
    pub board_id: u32, // offset=0
}
unsafe impl Sync for wlfw_rf_board_info_s_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_rf_board_info_s_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_rf_board_info_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_rf_board_info_s_v01, board_id)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_rf_chip_info {
    pub chip_id: u32, // offset=0
    pub chip_family: u32, // offset=4
}
unsafe impl Sync for wlfw_rf_chip_info {}
const _: [(); 8] = [(); core::mem::size_of::<wlfw_rf_chip_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_rf_chip_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_rf_chip_info, chip_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_rf_chip_info, chip_family)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_rf_chip_info_s_v01 {
    pub chip_id: u32, // offset=0
    pub chip_family: u32, // offset=4
}
unsafe impl Sync for wlfw_rf_chip_info_s_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<wlfw_rf_chip_info_s_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_rf_chip_info_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_rf_chip_info_s_v01, chip_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_rf_chip_info_s_v01, chip_family)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct wlfw_shadow_reg_cfg_s_v01 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlfw_shadow_reg_cfg_s_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_shadow_reg_cfg_s_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_shadow_reg_cfg_s_v01>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct wlfw_shadow_reg_v2_cfg_s_v01 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlfw_shadow_reg_v2_cfg_s_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_shadow_reg_v2_cfg_s_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_shadow_reg_v2_cfg_s_v01>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct wlfw_shadow_reg_v3_cfg_s_v01 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlfw_shadow_reg_v3_cfg_s_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_shadow_reg_v3_cfg_s_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_shadow_reg_v3_cfg_s_v01>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_shared_mem_client_info_v01 {
    pub pa_addr: u64, // offset=0
    pub mem_client_id: u32, // offset=8
    pub size: u32, // offset=12
}
unsafe impl Sync for wlfw_shared_mem_client_info_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_shared_mem_client_info_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_shared_mem_client_info_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_shared_mem_client_info_v01, pa_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_shared_mem_client_info_v01, mem_client_id)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_shared_mem_client_info_v01, size)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_shutdown_req_msg_v01 {
    pub shutdown_valid: u8, // offset=0
    pub shutdown: u8, // offset=1
}
unsafe impl Sync for wlfw_shutdown_req_msg_v01 {}
const _: [(); 2] = [(); core::mem::size_of::<wlfw_shutdown_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<wlfw_shutdown_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_shutdown_req_msg_v01, shutdown_valid)];
const _: [(); 1] = [(); core::mem::offset_of!(wlfw_shutdown_req_msg_v01, shutdown)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_shutdown_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_shutdown_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_shutdown_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_shutdown_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_shutdown_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_soc_info_s_v01 {
    pub soc_id: u32, // offset=0
}
unsafe impl Sync for wlfw_soc_info_s_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_soc_info_s_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_soc_info_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_soc_info_s_v01, soc_id)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_soc_wake_req_msg_v01 {
    pub wake_valid: u8, // offset=0
    _pad_0: [u8; 3],
    pub wake: i32, // offset=4
}
unsafe impl Sync for wlfw_soc_wake_req_msg_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<wlfw_soc_wake_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_soc_wake_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_soc_wake_req_msg_v01, wake_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_soc_wake_req_msg_v01, wake)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_soc_wake_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_soc_wake_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_soc_wake_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_soc_wake_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_soc_wake_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_subsys_restart_level_req_msg_v01 {
    pub restart_level_type_valid: u8, // offset=0
    pub restart_level_type: u8, // offset=1
}
unsafe impl Sync for wlfw_subsys_restart_level_req_msg_v01 {}
const _: [(); 2] = [(); core::mem::size_of::<wlfw_subsys_restart_level_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<wlfw_subsys_restart_level_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_subsys_restart_level_req_msg_v01, restart_level_type_valid)];
const _: [(); 1] = [(); core::mem::offset_of!(wlfw_subsys_restart_level_req_msg_v01, restart_level_type)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_subsys_restart_level_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_subsys_restart_level_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_subsys_restart_level_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_subsys_restart_level_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_subsys_restart_level_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_vbatt_req_msg_v01 {
    pub voltage_uv: u64, // offset=0
}
unsafe impl Sync for wlfw_vbatt_req_msg_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<wlfw_vbatt_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_vbatt_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_vbatt_req_msg_v01, voltage_uv)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_vbatt_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_vbatt_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_vbatt_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_vbatt_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_vbatt_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=296 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_wfc_call_status_req_msg_v01 {
    pub wfc_call_status_len: u32, // offset=0
    pub wfc_call_status: [u8; 256], // offset=4
    pub wfc_call_active_valid: u8, // offset=260
    pub wfc_call_active: u8, // offset=261
    pub all_wfc_calls_held_valid: u8, // offset=262
    pub all_wfc_calls_held: u8, // offset=263
    pub is_wfc_emergency_valid: u8, // offset=264
    pub is_wfc_emergency: u8, // offset=265
    pub twt_ims_start_valid: u8, // offset=266
    _pad_0: [u8; 5],
    pub twt_ims_start: u64, // offset=272
    pub twt_ims_int_valid: u8, // offset=280
    _pad_1: [u8; 1],
    pub twt_ims_int: u16, // offset=282
    pub media_quality_valid: u8, // offset=284
    _pad_2: [u8; 3],
    pub media_quality: i32, // offset=288
    _pad_3: [u8; 4],
}
unsafe impl Sync for wlfw_wfc_call_status_req_msg_v01 {}
const _: [(); 296] = [(); core::mem::size_of::<wlfw_wfc_call_status_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_wfc_call_status_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, wfc_call_status_len)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, wfc_call_status)];
const _: [(); 260] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, wfc_call_active_valid)];
const _: [(); 261] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, wfc_call_active)];
const _: [(); 262] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, all_wfc_calls_held_valid)];
const _: [(); 263] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, all_wfc_calls_held)];
const _: [(); 264] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, is_wfc_emergency_valid)];
const _: [(); 265] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, is_wfc_emergency)];
const _: [(); 266] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, twt_ims_start_valid)];
const _: [(); 272] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, twt_ims_start)];
const _: [(); 280] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, twt_ims_int_valid)];
const _: [(); 282] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, twt_ims_int)];
const _: [(); 284] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, media_quality_valid)];
const _: [(); 288] = [(); core::mem::offset_of!(wlfw_wfc_call_status_req_msg_v01, media_quality)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_wfc_call_status_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_wfc_call_status_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_wfc_call_status_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_wfc_call_status_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_wfc_call_status_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_wfc_call_twt_config_ind_msg_v01 {
    pub twt_sta_start_valid: u8, // offset=0
    _pad_0: [u8; 7],
    pub twt_sta_start: u64, // offset=8
    pub twt_sta_int_valid: u8, // offset=16
    _pad_1: [u8; 1],
    pub twt_sta_int: u16, // offset=18
    pub twt_sta_upo_valid: u8, // offset=20
    _pad_2: [u8; 1],
    pub twt_sta_upo: u16, // offset=22
    pub twt_sta_sp_valid: u8, // offset=24
    _pad_3: [u8; 1],
    pub twt_sta_sp: u16, // offset=26
    pub twt_sta_dl_valid: u8, // offset=28
    _pad_4: [u8; 1],
    pub twt_sta_dl: u16, // offset=30
    pub twt_sta_config_changed_valid: u8, // offset=32
    pub twt_sta_config_changed: u8, // offset=33
    _pad_5: [u8; 6],
}
unsafe impl Sync for wlfw_wfc_call_twt_config_ind_msg_v01 {}
const _: [(); 40] = [(); core::mem::size_of::<wlfw_wfc_call_twt_config_ind_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_wfc_call_twt_config_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_wfc_call_twt_config_ind_msg_v01, twt_sta_start_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_wfc_call_twt_config_ind_msg_v01, twt_sta_start)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_wfc_call_twt_config_ind_msg_v01, twt_sta_int_valid)];
const _: [(); 18] = [(); core::mem::offset_of!(wlfw_wfc_call_twt_config_ind_msg_v01, twt_sta_int)];
const _: [(); 20] = [(); core::mem::offset_of!(wlfw_wfc_call_twt_config_ind_msg_v01, twt_sta_upo_valid)];
const _: [(); 22] = [(); core::mem::offset_of!(wlfw_wfc_call_twt_config_ind_msg_v01, twt_sta_upo)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_wfc_call_twt_config_ind_msg_v01, twt_sta_sp_valid)];
const _: [(); 26] = [(); core::mem::offset_of!(wlfw_wfc_call_twt_config_ind_msg_v01, twt_sta_sp)];
const _: [(); 28] = [(); core::mem::offset_of!(wlfw_wfc_call_twt_config_ind_msg_v01, twt_sta_dl_valid)];
const _: [(); 30] = [(); core::mem::offset_of!(wlfw_wfc_call_twt_config_ind_msg_v01, twt_sta_dl)];
const _: [(); 32] = [(); core::mem::offset_of!(wlfw_wfc_call_twt_config_ind_msg_v01, twt_sta_config_changed_valid)];
const _: [(); 33] = [(); core::mem::offset_of!(wlfw_wfc_call_twt_config_ind_msg_v01, twt_sta_config_changed)];

// kernel-abi | clang sizeof=3396 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_wlan_cfg_req_msg_v01 {
    pub host_version_valid: u8, // offset=0
    pub host_version: [u8; 17], // offset=1
    pub tgt_cfg_valid: u8, // offset=18
    _pad_0: [u8; 1],
    pub tgt_cfg_len: u32, // offset=20
    pub tgt_cfg: [wlfw_ce_tgt_pipe_cfg_s_v01; 12], // offset=24
    pub svc_cfg_valid: u8, // offset=264
    _pad_1: [u8; 3],
    pub svc_cfg_len: u32, // offset=268
    pub svc_cfg: [wlfw_ce_svc_pipe_cfg_s_v01; 24], // offset=272
    pub shadow_reg_valid: u8, // offset=560
    _pad_2: [u8; 3],
    pub shadow_reg_len: u32, // offset=564
    pub shadow_reg: [wlfw_shadow_reg_cfg_s_v01; 24], // offset=568
    pub shadow_reg_v2_valid: u8, // offset=664
    _pad_3: [u8; 3],
    pub shadow_reg_v2_len: u32, // offset=668
    pub shadow_reg_v2: [wlfw_shadow_reg_v2_cfg_s_v01; 36], // offset=672
    _pad_4: [u8; 68],
    pub shadow_reg_v3_valid: u8, // offset=884
    _pad_5: [u8; 3],
    pub shadow_reg_v3_len: u32, // offset=888
    pub shadow_reg_v3: [wlfw_shadow_reg_v3_cfg_s_v01; 60], // offset=892
    pub ce_cmn_reg_valid: u8, // offset=1132
    _pad_6: [u8; 3],
    pub ce_cmn_reg_len: u32, // offset=1136
    pub ce_cmn_reg: [wlfw_ce_cmn_register_config_v01; 100], // offset=1140
    _pad_7: [u8; 1056],
}
unsafe impl Sync for wlfw_wlan_cfg_req_msg_v01 {}
const _: [(); 3396] = [(); core::mem::size_of::<wlfw_wlan_cfg_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_wlan_cfg_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, host_version_valid)];
const _: [(); 1] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, host_version)];
const _: [(); 18] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, tgt_cfg_valid)];
const _: [(); 20] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, tgt_cfg_len)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, tgt_cfg)];
const _: [(); 264] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, svc_cfg_valid)];
const _: [(); 268] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, svc_cfg_len)];
const _: [(); 272] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, svc_cfg)];
const _: [(); 560] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, shadow_reg_valid)];
const _: [(); 564] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, shadow_reg_len)];
const _: [(); 568] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, shadow_reg)];
const _: [(); 664] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, shadow_reg_v2_valid)];
const _: [(); 668] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, shadow_reg_v2_len)];
const _: [(); 672] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, shadow_reg_v2)];
const _: [(); 884] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, shadow_reg_v3_valid)];
const _: [(); 888] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, shadow_reg_v3_len)];
const _: [(); 892] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, shadow_reg_v3)];
const _: [(); 1132] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, ce_cmn_reg_valid)];
const _: [(); 1136] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, ce_cmn_reg_len)];
const _: [(); 1140] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, ce_cmn_reg)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_wlan_cfg_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_wlan_cfg_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_wlan_cfg_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_wlan_cfg_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_wlan_cfg_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_wlan_hw_init_cfg_req_msg_v01 {
    pub rf_subtype_valid: u8, // offset=0
    _pad_0: [u8; 3],
    pub rf_subtype: i32, // offset=4
}
unsafe impl Sync for wlfw_wlan_hw_init_cfg_req_msg_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<wlfw_wlan_hw_init_cfg_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_wlan_hw_init_cfg_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_wlan_hw_init_cfg_req_msg_v01, rf_subtype_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_wlan_hw_init_cfg_req_msg_v01, rf_subtype)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_wlan_hw_init_cfg_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_wlan_hw_init_cfg_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_wlan_hw_init_cfg_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_wlan_hw_init_cfg_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_wlan_hw_init_cfg_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlfw_wlan_mode_req_msg_v01 {
    pub mode: i32, // offset=0
    pub hw_debug_valid: u8, // offset=4
    pub hw_debug: u8, // offset=5
    _pad_0: [u8; 2],
    pub wlan_en_delay_valid: u8, // offset=8
    _pad_1: [u8; 3],
    pub wlan_en_delay: u32, // offset=12
    _pad_2: [u8; 32],
}
unsafe impl Sync for wlfw_wlan_mode_req_msg_v01 {}
const _: [(); 48] = [(); core::mem::size_of::<wlfw_wlan_mode_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_wlan_mode_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_wlan_mode_req_msg_v01, mode)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_wlan_mode_req_msg_v01, hw_debug_valid)];
const _: [(); 5] = [(); core::mem::offset_of!(wlfw_wlan_mode_req_msg_v01, hw_debug)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_wlan_mode_req_msg_v01, wlan_en_delay_valid)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_wlan_mode_req_msg_v01, wlan_en_delay)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_wlan_mode_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_wlan_mode_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_wlan_mode_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_wlan_mode_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_wlan_mode_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_xo_trim_ind_msg_v01 {
    pub trim_val: u8, // offset=0
}
unsafe impl Sync for wlfw_xo_trim_ind_msg_v01 {}
const _: [(); 1] = [(); core::mem::size_of::<wlfw_xo_trim_ind_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<wlfw_xo_trim_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_xo_trim_ind_msg_v01, trim_val)];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xarray {
    pub xa_lock: spinlock, // offset=0
    pub xa_flags: u32, // offset=4
    pub xa_head: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for xarray {}
const _: [(); 16] = [(); core::mem::size_of::<xarray>()];
const _: [(); 8] = [(); core::mem::align_of::<xarray>()];
const _: [(); 0] = [(); core::mem::offset_of!(xarray, xa_lock)];
const _: [(); 4] = [(); core::mem::offset_of!(xarray, xa_flags)];
const _: [(); 8] = [(); core::mem::offset_of!(xarray, xa_head)];

