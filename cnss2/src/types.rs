// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum ack_gen_mode
pub const ACK_GEN_DISABLED: u32 = 0 as u32;
pub const ACK_GEN_ENABLED: u32 = 1 as u32;

// enum cnss_aop_tcs_seq_param
pub const CNSS_TCS_UP_SEQ: u32 = 0 as u32;
pub const CNSS_TCS_DOWN_SEQ: u32 = 1 as u32;
pub const CNSS_TCS_ENABLE_SEQ: u32 = 2 as u32;
pub const CNSS_TCS_SEQ_MAX: u32 = 3 as u32;

// enum cnss_aop_vreg_param
pub const CNSS_VREG_VOLTAGE: u32 = 0 as u32;
pub const CNSS_VREG_MODE: u32 = 1 as u32;
pub const CNSS_VREG_ENABLE: u32 = 2 as u32;
pub const CNSS_VREG_PARAM_MAX: u32 = 3 as u32;

// enum cnss_aop_vreg_param_mode
pub const CNSS_VREG_RET_MODE: u32 = 3 as u32;
pub const CNSS_VREG_LPM_MODE: u32 = 4 as u32;
pub const CNSS_VREG_AUTO_MODE: u32 = 6 as u32;
pub const CNSS_VREG_NPM_MODE: u32 = 7 as u32;
pub const CNSS_VREG_MODE_MAX: u32 = 8 as u32;

// enum cnss_bdf_type
pub const CNSS_BDF_BIN: u32 = 0 as u32;
pub const CNSS_BDF_ELF: u32 = 1 as u32;
pub const CNSS_BDF_REGDB: u32 = 4 as u32;
pub const CNSS_BDF_HDS: u32 = 6 as u32;

// enum cnss_board_id_src
pub const CNSS_BOARD_ID_SRC_FW: u32 = 0 as u32;
pub const CNSS_BOARD_ID_SRC_PCIE_MAP: u32 = 1 as u32;
pub const CNSS_BOARD_ID_SRC_MAX: u32 = 2 as u32;

// enum cnss_bus_event_type
pub const BUS_EVENT_PCI_LINK_DOWN: u32 = 0 as u32;
pub const BUS_EVENT_PCI_LINK_RESUME_FAIL: u32 = 1 as u32;
pub const BUS_EVENT_INVALID: u32 = 65535 as u32;

// enum cnss_cal_db_op
pub const CNSS_CAL_DB_UPLOAD: u32 = 0 as u32;
pub const CNSS_CAL_DB_DOWNLOAD: u32 = 1 as u32;
pub const CNSS_CAL_DB_RDDM_REUSE_UPLOAD: u32 = 2 as u32;
pub const CNSS_CAL_DB_RDDM_REUSE_DOWNLOAD: u32 = 3 as u32;
pub const CNSS_CAL_DB_INVALID_OP: u32 = 4 as u32;

// enum cnss_cal_status
pub const CNSS_CAL_DONE: u32 = 0 as u32;
pub const CNSS_CAL_TIMEOUT: u32 = 1 as u32;
pub const CNSS_CAL_FAILURE: u32 = 2 as u32;

// enum cnss_ce_index
pub const CNSS_CE_00: u32 = 0 as u32;
pub const CNSS_CE_01: u32 = 1 as u32;
pub const CNSS_CE_02: u32 = 2 as u32;
pub const CNSS_CE_03: u32 = 3 as u32;
pub const CNSS_CE_04: u32 = 4 as u32;
pub const CNSS_CE_05: u32 = 5 as u32;
pub const CNSS_CE_06: u32 = 6 as u32;
pub const CNSS_CE_07: u32 = 7 as u32;
pub const CNSS_CE_08: u32 = 8 as u32;
pub const CNSS_CE_09: u32 = 9 as u32;
pub const CNSS_CE_10: u32 = 10 as u32;
pub const CNSS_CE_11: u32 = 11 as u32;
pub const CNSS_CE_COMMON: u32 = 12 as u32;

// enum cnss_debug_quirks
pub const LINK_DOWN_SELF_RECOVERY: u32 = 0 as u32;
pub const SKIP_DEVICE_BOOT: u32 = 1 as u32;
pub const USE_CORE_ONLY_FW: u32 = 2 as u32;
pub const SKIP_RECOVERY: u32 = 3 as u32;
pub const QMI_BYPASS: u32 = 4 as u32;
pub const ENABLE_WALTEST: u32 = 5 as u32;
pub const ENABLE_PCI_LINK_DOWN_PANIC: u32 = 6 as u32;
pub const FBC_BYPASS: u32 = 7 as u32;
pub const ENABLE_DAEMON_SUPPORT: u32 = 8 as u32;
pub const DISABLE_DRV: u32 = 9 as u32;
pub const DISABLE_IO_COHERENCY: u32 = 10 as u32;
pub const IGNORE_PCI_LINK_FAILURE: u32 = 11 as u32;
pub const DISABLE_TIME_SYNC: u32 = 12 as u32;
pub const FORCE_ONE_MSI: u32 = 13 as u32;
pub const PREVENT_PCI_LINK_RESUME: u32 = 14 as u32;
pub const CNSS_INTERNAL_RESUME: u32 = 15 as u32;
pub const DISABLE_CALDB_RDDM_REUSE: u32 = 16 as u32;
pub const QUIRK_MAX_VALUE: u32 = 17 as u32;

// enum cnss_dev_bus_type
pub const CNSS_BUS_NONE: i32 = -1 as i32;
pub const CNSS_BUS_PCI: i32 = 0 as i32;
pub const CNSS_BUS_MAX: i32 = 1 as i32;

// enum cnss_driver_event_type
pub const CNSS_DRIVER_EVENT_SERVER_ARRIVE: u32 = 0 as u32;
pub const CNSS_DRIVER_EVENT_SERVER_EXIT: u32 = 1 as u32;
pub const CNSS_DRIVER_EVENT_REQUEST_MEM: u32 = 2 as u32;
pub const CNSS_DRIVER_EVENT_FW_MEM_READY: u32 = 3 as u32;
pub const CNSS_DRIVER_EVENT_FW_READY: u32 = 4 as u32;
pub const CNSS_DRIVER_EVENT_COLD_BOOT_CAL_START: u32 = 5 as u32;
pub const CNSS_DRIVER_EVENT_COLD_BOOT_CAL_DONE: u32 = 6 as u32;
pub const CNSS_DRIVER_EVENT_REGISTER_DRIVER: u32 = 7 as u32;
pub const CNSS_DRIVER_EVENT_UNREGISTER_DRIVER: u32 = 8 as u32;
pub const CNSS_DRIVER_EVENT_RECOVERY: u32 = 9 as u32;
pub const CNSS_DRIVER_EVENT_FORCE_FW_ASSERT: u32 = 10 as u32;
pub const CNSS_DRIVER_EVENT_POWER_UP: u32 = 11 as u32;
pub const CNSS_DRIVER_EVENT_POWER_DOWN: u32 = 12 as u32;
pub const CNSS_DRIVER_EVENT_IDLE_RESTART: u32 = 13 as u32;
pub const CNSS_DRIVER_EVENT_IDLE_SHUTDOWN: u32 = 14 as u32;
pub const CNSS_DRIVER_EVENT_IMS_WFC_CALL_IND: u32 = 15 as u32;
pub const CNSS_DRIVER_EVENT_WLFW_TWT_CFG_IND: u32 = 16 as u32;
pub const CNSS_DRIVER_EVENT_QDSS_TRACE_REQ_MEM: u32 = 17 as u32;
pub const CNSS_DRIVER_EVENT_FW_MEM_FILE_SAVE: u32 = 18 as u32;
pub const CNSS_DRIVER_EVENT_QDSS_TRACE_FREE: u32 = 19 as u32;
pub const CNSS_DRIVER_EVENT_QDSS_TRACE_REQ_DATA: u32 = 20 as u32;
pub const CNSS_DRIVER_EVENT_RESUME_POST_SOL: u32 = 21 as u32;
pub const CNSS_DRIVER_EVENT_XO_TRIM_IND: u32 = 22 as u32;
pub const CNSS_DRIVER_EVENT_XDUMP_BT_ARRIVAL: u32 = 23 as u32;
pub const CNSS_DRIVER_EVENT_XDUMP_BT_OVER_WL_REQ: u32 = 24 as u32;
pub const CNSS_DRIVER_EVENT_CALDB_RDDM_SAVE: u32 = 25 as u32;
pub const CNSS_DRIVER_EVENT_CALDB_RDDM_RESTORE: u32 = 26 as u32;
pub const CNSS_DRIVER_EVENT_MAX: u32 = 27 as u32;

// enum cnss_driver_mode
pub const CNSS_MISSION: u32 = 0 as u32;
pub const CNSS_FTM: u32 = 1 as u32;
pub const CNSS_EPPING: u32 = 2 as u32;
pub const CNSS_WALTEST: u32 = 3 as u32;
pub const CNSS_OFF: u32 = 4 as u32;
pub const CNSS_CCPM: u32 = 5 as u32;
pub const CNSS_QVIT: u32 = 6 as u32;
pub const CNSS_CALIBRATION: u32 = 7 as u32;

// enum cnss_driver_state
pub const CNSS_QMI_WLFW_CONNECTED: u32 = 0 as u32;
pub const CNSS_FW_MEM_READY: u32 = 1 as u32;
pub const CNSS_FW_READY: u32 = 2 as u32;
pub const CNSS_IN_COLD_BOOT_CAL: u32 = 3 as u32;
pub const CNSS_DRIVER_LOADING: u32 = 4 as u32;
pub const CNSS_DRIVER_UNLOADING: u32 = 5 as u32;
pub const CNSS_DRIVER_IDLE_RESTART: u32 = 6 as u32;
pub const CNSS_DRIVER_IDLE_SHUTDOWN: u32 = 7 as u32;
pub const CNSS_DRIVER_PROBED: u32 = 8 as u32;
pub const CNSS_DRIVER_RECOVERY: u32 = 9 as u32;
pub const CNSS_FW_BOOT_RECOVERY: u32 = 10 as u32;
pub const CNSS_DEV_ERR_NOTIFY: u32 = 11 as u32;
pub const CNSS_DRIVER_DEBUG: u32 = 12 as u32;
pub const CNSS_COEX_CONNECTED: u32 = 13 as u32;
pub const CNSS_IMS_CONNECTED: u32 = 14 as u32;
pub const CNSS_IN_SUSPEND_RESUME: u32 = 15 as u32;
pub const CNSS_IN_REBOOT: u32 = 16 as u32;
pub const CNSS_COLD_BOOT_CAL_DONE: u32 = 17 as u32;
pub const CNSS_IN_PANIC: u32 = 18 as u32;
pub const CNSS_QMI_DEL_SERVER: u32 = 19 as u32;
pub const CNSS_QMI_DMS_CONNECTED: u32 = 20 as u32;
pub const CNSS_DAEMON_CONNECTED: u32 = 21 as u32;
pub const CNSS_PCI_PROBE_DONE: u32 = 22 as u32;
pub const CNSS_DRIVER_REGISTER: u32 = 23 as u32;
pub const CNSS_WLAN_HW_DISABLED: u32 = 24 as u32;
pub const CNSS_FS_READY: u32 = 25 as u32;
pub const CNSS_DRIVER_REGISTERED: u32 = 26 as u32;
pub const CNSS_DMS_DEL_SERVER: u32 = 27 as u32;
pub const CNSS_POWER_OFF: u32 = 28 as u32;
pub const CNSS_SHUTDOWN_DEVICE: u32 = 29 as u32;
pub const CNSS_POWERING_ON: u32 = 30 as u32;
pub const CNSS_SEC_DOWNLOAD: u32 = 31 as u32;
pub const CNSS_RADIO_OFF: u32 = 32 as u32;

// enum cnss_driver_status
pub const CNSS_UNINITIALIZED: u32 = 0 as u32;
pub const CNSS_INITIALIZED: u32 = 1 as u32;
pub const CNSS_LOAD_UNLOAD: u32 = 2 as u32;
pub const CNSS_RECOVERY: u32 = 3 as u32;
pub const CNSS_FW_DOWN: u32 = 4 as u32;
pub const CNSS_HANG_EVENT: u32 = 5 as u32;
pub const CNSS_BUS_EVENT: u32 = 6 as u32;
pub const CNSS_SYS_REBOOT: u32 = 7 as u32;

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

// enum cnss_fw_caps
pub const CNSS_FW_CAP_DIRECT_LINK_SUPPORT: u32 = 0 as u32;
pub const CNSS_FW_CAP_AUX_UC_SUPPORT: u32 = 1 as u32;
pub const CNSS_FW_CAP_CALDB_SEG_DDR_SUPPORT: u32 = 2 as u32;
pub const CNSS_FW_CAP_WLAN_DUMP_OVER_BT_SUPPORT: u32 = 3 as u32;
pub const CNSS_FW_CAP_BT_DUMP_OVER_WLAN_SUPPORT: u32 = 4 as u32;
pub const CNSS_FW_CAP_DIRECT_REFILL_SUPPORT: u32 = 5 as u32;

// enum cnss_fw_dump_type
pub const CNSS_FW_IMAGE: u32 = 0 as u32;
pub const CNSS_FW_RDDM: u32 = 1 as u32;
pub const CNSS_FW_REMOTE_HEAP: u32 = 2 as u32;
pub const CNSS_FW_CAL: u32 = 3 as u32;
pub const CNSS_FW_DUMP_TYPE_MAX: u32 = 4 as u32;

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

// enum cnss_mhi_state
pub const CNSS_MHI_INIT: u32 = 0 as u32;
pub const CNSS_MHI_DEINIT: u32 = 1 as u32;
pub const CNSS_MHI_POWER_ON: u32 = 2 as u32;
pub const CNSS_MHI_POWERING_OFF: u32 = 3 as u32;
pub const CNSS_MHI_POWER_OFF: u32 = 4 as u32;
pub const CNSS_MHI_FORCE_POWER_OFF: u32 = 5 as u32;
pub const CNSS_MHI_SUSPEND: u32 = 6 as u32;
pub const CNSS_MHI_RESUME: u32 = 7 as u32;
pub const CNSS_MHI_TRIGGER_RDDM: u32 = 8 as u32;
pub const CNSS_MHI_RDDM: u32 = 9 as u32;
pub const CNSS_MHI_RDDM_DONE: u32 = 10 as u32;

// enum cnss_plat_ipc_qmi_client_id_v01
pub const CNSS_PLAT_IPC_QMI_CLIENT_ID_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const CNSS_PLAT_IPC_BT_QMI_CLIENT_V01: i32 = 0 as i32;
pub const CNSS_PLAT_IPC_DAEMON_QMI_CLIENT_V01: i32 = 1 as i32;
pub const CNSS_PLAT_IPC_QMI_CLIENT_ID_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum cnss_power_ctrl_mode
pub const CNSS_POWER_CTRL_HOST: u32 = 0 as u32;
pub const CNSS_POWER_CTRL_SCMI: u32 = 1 as u32;
pub const CNSS_POWER_CTRL_ALWAYS_ON: u32 = 2 as u32;
pub const CNSS_POWER_CTRL_LAST: u32 = 3 as u32;

// enum cnss_recovery_reason
pub const CNSS_REASON_DEFAULT: u32 = 0 as u32;
pub const CNSS_REASON_LINK_DOWN: u32 = 1 as u32;
pub const CNSS_REASON_RDDM: u32 = 2 as u32;
pub const CNSS_REASON_TIMEOUT: u32 = 3 as u32;
pub const CNSS_REASON_FW_ASSERTION_FAIL: u32 = 4 as u32;
pub const CNSS_REASON_FATAL_ERROR: u32 = 5 as u32;

// enum cnss_recovery_type
pub const CNSS_WLAN_RECOVERY: u32 = 1 as u32;
pub const CNSS_PCSS_RECOVERY: u32 = 2 as u32;

// enum cnss_remote_mem_type
pub const CNSS_REMOTE_MEM_TYPE_FW: u32 = 0 as u32;
pub const CNSS_REMOTE_MEM_TYPE_QDSS: u32 = 1 as u32;
pub const CNSS_REMOTE_MEM_TYPE_MAX: u32 = 2 as u32;

// enum cnss_rtpm_id
pub const RTPM_ID_CNSS: u32 = 0 as u32;
pub const RTPM_ID_MHI: u32 = 1 as u32;
pub const RTPM_ID_MAX: u32 = 2 as u32;

// enum cnss_status_type
pub const CNSS_UTILS_FMD_STATUS: u32 = 0 as u32;
pub const CNSS_UTILS_MAX_STATUS_TYPE: u32 = 1 as u32;

// enum cnss_timeout_type
pub const CNSS_TIMEOUT_QMI: u32 = 0 as u32;
pub const CNSS_TIMEOUT_POWER_UP: u32 = 1 as u32;
pub const CNSS_TIMEOUT_IDLE_RESTART: u32 = 2 as u32;
pub const CNSS_TIMEOUT_CALIBRATION: u32 = 3 as u32;
pub const CNSS_TIMEOUT_WLAN_WATCHDOG: u32 = 4 as u32;
pub const CNSS_TIMEOUT_RDDM: u32 = 5 as u32;
pub const CNSS_TIMEOUT_RECOVERY: u32 = 6 as u32;
pub const CNSS_TIMEOUT_DAEMON_CONNECTION: u32 = 7 as u32;
pub const CNSS_TIMEOUT_FW_LOAD: u32 = 8 as u32;

// enum cnss_user_config_types
pub const CNSS_USER_CONFIG_XDUMP_WL_OVER_BT: u32 = 0 as u32;
pub const CNSS_USER_CONFIG_XDUMP_BT_OVER_WL: u32 = 1 as u32;

// enum cnss_utils_device_type
pub const CNSS_UNSUPPORETD_DEVICE_TYPE: i32 = -1 as i32;
pub const CNSS_HMT_DEVICE_TYPE: i32 = 0 as i32;
pub const CNSS_HSP_DEVICE_TYPE: i32 = 1 as i32;

// enum cnss_vreg_type
pub const CNSS_VREG_PRIM: u32 = 0 as u32;

// enum cnss_wfc_mode
pub const CNSS_WFC_MODE_OFF: u32 = 0 as u32;
pub const CNSS_WFC_MODE_ON: u32 = 1 as u32;

// enum cx_modes
pub const CX_LEGACY: u32 = 0 as u32;
pub const CX_DATA_PIN: u32 = 1 as u32;
pub const CX_DATA_PIN_PDC: u32 = 2 as u32;
pub const CX_DATA_PIN_PMIC: u32 = 3 as u32;

// enum cx_voltage_corners
pub const CX_RET_V: u32 = 0 as u32;
pub const CX_SVS: u32 = 1 as u32;
pub const CX_SVSL1: u32 = 2 as u32;
pub const CX_NOM: u32 = 3 as u32;

// enum cxpc_status
pub const CX_RET: u32 = 0 as u32;
pub const CX_OFF: u32 = 1 as u32;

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

// enum gpiod_flags
pub const GPIOD_ASIS: u32 = 0 as u32;
pub const GPIOD_IN: u32 = 1 as u32;
pub const GPIOD_OUT_LOW: u32 = 3 as u32;
pub const GPIOD_OUT_HIGH: u32 = 7 as u32;
pub const GPIOD_OUT_LOW_OPEN_DRAIN: u32 = 11 as u32;
pub const GPIOD_OUT_HIGH_OPEN_DRAIN: u32 = 15 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum log_level
pub const EMERG_LOG: u32 = 0 as u32;
pub const ALERT_LOG: u32 = 1 as u32;
pub const CRIT_LOG: u32 = 2 as u32;
pub const ERR_LOG: u32 = 3 as u32;
pub const WARNING_LOG: u32 = 4 as u32;
pub const NOTICE_LOG: u32 = 5 as u32;
pub const INFO_LOG: u32 = 6 as u32;
pub const DEBUG_LOG: u32 = 7 as u32;
pub const DEBUG_HI_LOG: u32 = 8 as u32;
pub const MAX_LOG: u32 = 9 as u32;

// enum mhi_callback
pub const MHI_CB_IDLE: u32 = 0 as u32;
pub const MHI_CB_PENDING_DATA: u32 = 1 as u32;
pub const MHI_CB_LPM_ENTER: u32 = 2 as u32;
pub const MHI_CB_LPM_EXIT: u32 = 3 as u32;
pub const MHI_CB_EE_RDDM: u32 = 4 as u32;
pub const MHI_CB_EE_SBL_MODE: u32 = 5 as u32;
pub const MHI_CB_EE_MISSION_MODE: u32 = 6 as u32;
pub const MHI_CB_SYS_ERROR: u32 = 7 as u32;
pub const MHI_CB_FATAL_ERROR: u32 = 8 as u32;
pub const MHI_CB_BW_REQ: u32 = 9 as u32;
pub const MHI_CB_FW_DL_ERR: u32 = 10 as u32;
pub const MHI_CB_DTR_SIGNAL: u32 = 11 as u32;
pub const MHI_CB_DTR_START_CHANNELS: u32 = 12 as u32;

// enum mhi_db_brst_mode
pub const MHI_DB_BRST_DISABLE: u32 = 2 as u32;
pub const MHI_DB_BRST_ENABLE: u32 = 3 as u32;

// enum mhi_ee_type
pub const MHI_EE_PBL: u32 = 0 as u32;
pub const MHI_EE_SBL: u32 = 1 as u32;
pub const MHI_EE_AMSS: u32 = 2 as u32;
pub const MHI_EE_RDDM: u32 = 3 as u32;
pub const MHI_EE_WFW: u32 = 4 as u32;
pub const MHI_EE_PTHRU: u32 = 5 as u32;
pub const MHI_EE_EDL: u32 = 6 as u32;
pub const MHI_EE_FP: u32 = 7 as u32;
pub const MHI_EE_MAX_SUPPORTED: u32 = 7 as u32;
pub const MHI_EE_DISABLE_TRANSITION: u32 = 8 as u32;
pub const MHI_EE_NOT_SUPPORTED: u32 = 9 as u32;
pub const MHI_EE_MAX: u32 = 10 as u32;

// enum mhi_er_data_type
pub const MHI_ER_DATA: u32 = 0 as u32;
pub const MHI_ER_CTRL: u32 = 1 as u32;
pub const MHI_ER_BW_SCALE: u32 = 2 as u32;
pub const MHI_ER_TIMESYNC: u32 = 3 as u32;

// enum mhi_state
pub const MHI_STATE_RESET: u32 = 0 as u32;
pub const MHI_STATE_READY: u32 = 1 as u32;
pub const MHI_STATE_M0: u32 = 2 as u32;
pub const MHI_STATE_M1: u32 = 3 as u32;
pub const MHI_STATE_M2: u32 = 4 as u32;
pub const MHI_STATE_M3: u32 = 5 as u32;
pub const MHI_STATE_M3_FAST: u32 = 6 as u32;
pub const MHI_STATE_BHI: u32 = 7 as u32;
pub const MHI_STATE_SYS_ERR: u32 = 255 as u32;
pub const MHI_STATE_MAX: u32 = 256 as u32;

// enum msm_dump_table_ids
pub const MSM_DUMP_TABLE_APPS: u32 = 0 as u32;
pub const MSM_DUMP_TABLE_MAX: u32 = 336 as u32;

// enum msm_pcie_event
pub const MSM_PCIE_EVENT_INVALID: u32 = 0 as u32;
pub const MSM_PCIE_EVENT_LINKDOWN: u32 = 1 as u32;
pub const MSM_PCIE_EVENT_LINKUP: u32 = 2 as u32;
pub const MSM_PCIE_EVENT_WAKEUP: u32 = 4 as u32;
pub const MSM_PCIE_EVENT_L1SS_TIMEOUT: u32 = 8 as u32;
pub const MSM_PCIE_EVENT_DRV_CONNECT: u32 = 16 as u32;
pub const MSM_PCIE_EVENT_DRV_DISCONNECT: u32 = 32 as u32;
pub const MSM_PCIE_EVENT_LINK_RECOVER: u32 = 64 as u32;

// enum msm_pcie_pm_opt
pub const MSM_PCIE_DRV_SUSPEND: u32 = 1 as u32;
pub const MSM_PCIE_SUSPEND: u32 = 2 as u32;
pub const MSM_PCIE_RESUME: u32 = 4 as u32;
pub const MSM_PCIE_DISABLE_PC: u32 = 8 as u32;
pub const MSM_PCIE_ENABLE_PC: u32 = 16 as u32;
pub const MSM_PCIE_HANDLE_LINKDOWN: u32 = 32 as u32;
pub const MSM_PCIE_DRV_PC_CTRL: u32 = 64 as u32;

// enum msm_pcie_trigger
pub const MSM_PCIE_TRIGGER_CALLBACK: u32 = 0 as u32;
pub const MSM_PCIE_TRIGGER_COMPLETION: u32 = 1 as u32;

// enum nm_modem_bit
pub const SLEEP_CLOCK_SELECT_INTERNAL_BIT: u32 = 2 as u32;
pub const HOST_CSTATE_BIT: u32 = 4 as u32;

// enum pci_link_status
pub const PCI_GEN1: u32 = 0 as u32;
pub const PCI_GEN2: u32 = 1 as u32;
pub const PCI_DEF: u32 = 2 as u32;

// enum qmi_array_type
pub const NO_ARRAY: u32 = 0 as u32;
pub const STATIC_ARRAY: u32 = 1 as u32;
pub const VAR_LEN_ARRAY: u32 = 2 as u32;

// enum qmi_elem_type
pub const QMI_EOTI: u32 = 0 as u32;
pub const QMI_OPT_FLAG: u32 = 1 as u32;
pub const QMI_DATA_LEN: u32 = 2 as u32;
pub const QMI_UNSIGNED_1_BYTE: u32 = 3 as u32;
pub const QMI_UNSIGNED_2_BYTE: u32 = 4 as u32;
pub const QMI_UNSIGNED_4_BYTE: u32 = 5 as u32;
pub const QMI_UNSIGNED_8_BYTE: u32 = 6 as u32;
pub const QMI_SIGNED_2_BYTE_ENUM: u32 = 7 as u32;
pub const QMI_SIGNED_4_BYTE_ENUM: u32 = 8 as u32;
pub const QMI_STRUCT: u32 = 9 as u32;
pub const QMI_STRING: u32 = 10 as u32;

// enum rpm_status
pub const RPM_INVALID: i32 = -1 as i32;
pub const RPM_ACTIVE: i32 = 0 as i32;
pub const RPM_RESUMING: i32 = 1 as i32;
pub const RPM_SUSPENDED: i32 = 2 as i32;
pub const RPM_SUSPENDING: i32 = 3 as i32;
pub const RPM_BLOCKED: i32 = 4 as i32;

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

// enum wlfw_host_build_type_v01
pub const WLFW_HOST_BUILD_TYPE_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_HOST_BUILD_TYPE_UNSPECIFIED_V01: i32 = 0 as i32;
pub const QMI_HOST_BUILD_TYPE_PRIMARY_V01: i32 = 1 as i32;
pub const QMI_HOST_BUILD_TYPE_SECONDARY_V01: i32 = 2 as i32;
pub const WLFW_HOST_BUILD_TYPE_MAX_VAL_V01: i32 = 2147483647 as i32;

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

// enum wlfw_pcie_gen_speed_v01
pub const WLFW_PCIE_GEN_SPEED_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_PCIE_GEN_SPEED_INVALID_V01: i32 = 0 as i32;
pub const QMI_PCIE_GEN_SPEED_1_V01: i32 = 1 as i32;
pub const QMI_PCIE_GEN_SPEED_2_V01: i32 = 2 as i32;
pub const QMI_PCIE_GEN_SPEED_3_V01: i32 = 3 as i32;
pub const WLFW_PCIE_GEN_SPEED_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_pipedir_enum_v01
pub const WLFW_PIPEDIR_ENUM_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_WLFW_PIPEDIR_NONE_V01: i32 = 0 as i32;
pub const QMI_WLFW_PIPEDIR_IN_V01: i32 = 1 as i32;
pub const QMI_WLFW_PIPEDIR_OUT_V01: i32 = 2 as i32;
pub const QMI_WLFW_PIPEDIR_INOUT_V01: i32 = 3 as i32;
pub const WLFW_PIPEDIR_ENUM_MAX_VAL_V01: i32 = 2147483647 as i32;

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

// enum wlfw_target_attachment_v01
pub const WLFW_TARGET_ATTACHMENT_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WLFW_THIRD_PARTY_V01: i32 = 0 as i32;
pub const WLFW_PDC_V01: i32 = 1 as i32;
pub const WLFW_PMIC_V01: i32 = 2 as i32;
pub const WLFW_TARGET_ATTACHMENT_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_tme_lite_file_type_v01
pub const WLFW_TME_LITE_FILE_TYPE_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WLFW_TME_LITE_PATCH_FILE_V01: i32 = 0 as i32;
pub const WLFW_TME_LITE_OEM_FUSE_FILE_V01: i32 = 1 as i32;
pub const WLFW_TME_LITE_RPR_FILE_V01: i32 = 2 as i32;
pub const WLFW_TME_LITE_DPR_FILE_V01: i32 = 3 as i32;
pub const WLFW_TME_LITE_FILE_TYPE_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlfw_wfc_media_quality_v01
pub const WLFW_WFC_MEDIA_QUALITY_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const QMI_WLFW_WFC_MEDIA_QUAL_NOT_AVAILABLE_V01: i32 = 0 as i32;
pub const QMI_WLFW_WFC_MEDIA_QUAL_BAD_V01: i32 = 1 as i32;
pub const QMI_WLFW_WFC_MEDIA_QUAL_GOOD_V01: i32 = 2 as i32;
pub const QMI_WLFW_WFC_MEDIA_QUAL_EXCELLENT_V01: i32 = 3 as i32;
pub const WLFW_WFC_MEDIA_QUALITY_MAX_VAL_V01: i32 = 2147483647 as i32;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_15a28da377fd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_15a28da377fd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_15a28da377fd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_15a28da377fd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3ce2957c0542 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3ce2957c0542 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3ce2957c0542>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3ce2957c0542>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3ce2958070f0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3ce2958070f0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3ce2958070f0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3ce2958070f0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_65dc3960d022 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_65dc3960d022 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_65dc3960d022>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_65dc3960d022>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_65dc396924a7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_65dc396924a7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_65dc396924a7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_65dc396924a7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_65e29ad2a681 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_65e29ad2a681 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_65e29ad2a681>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_65e29ad2a681>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_65e29ad7122f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_65e29ad7122f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_65e29ad7122f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_65e29ad7122f>()];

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
pub struct __anon_rec_b4c1568d2095 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b4c1568d2095 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b4c1568d2095>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b4c1568d2095>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b4c156918c43 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b4c156918c43 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b4c156918c43>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b4c156918c43>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c3a284a349cb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c3a284a349cb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c3a284a349cb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c3a284a349cb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c3a284a732a2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c3a284a732a2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c3a284a732a2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c3a284a732a2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d6e2c691be42 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d6e2c691be42 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d6e2c691be42>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d6e2c691be42>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d6e2c6aea4a8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d6e2c6aea4a8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d6e2c6aea4a8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d6e2c6aea4a8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_eca288693a4d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_eca288693a4d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_eca288693a4d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_eca288693a4d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_eca28869bd24 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_eca28869bd24 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_eca28869bd24>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_eca28869bd24>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_eca2886da5fb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_eca2886da5fb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_eca2886da5fb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_eca2886da5fb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_eca288718ed2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_eca288718ed2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_eca288718ed2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_eca288718ed2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_eca2887211a9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_eca2887211a9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_eca2887211a9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_eca2887211a9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_eca28875fa80 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_eca28875fa80 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_eca28875fa80>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_eca28875fa80>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_eca28879e357 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_eca28879e357 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_eca28879e357>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_eca28879e357>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_eca2887a662e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_eca2887a662e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_eca2887a662e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_eca2887a662e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_eca2888ef80f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_eca2888ef80f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_eca2888ef80f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_eca2888ef80f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_eca28892e0e6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_eca28892e0e6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_eca28892e0e6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_eca28892e0e6>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __va_list {
    _pad_0: [u8; 32],
}
unsafe impl Sync for __va_list {}
const _: [(); 32] = [(); core::mem::size_of::<__va_list>()];
const _: [(); 8] = [(); core::mem::align_of::<__va_list>()];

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

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bus_type {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 160],
}
unsafe impl Sync for bus_type {}
const _: [(); 168] = [(); core::mem::size_of::<bus_type>()];
const _: [(); 8] = [(); core::mem::align_of::<bus_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(bus_type, name)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cma { _opaque: [u8; 0] }
unsafe impl Sync for cma {}

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_bus_bw_cfg {
    pub avg_bw: u32, // offset=0
    pub peak_bw: u32, // offset=4
}
unsafe impl Sync for cnss_bus_bw_cfg {}
const _: [(); 8] = [(); core::mem::size_of::<cnss_bus_bw_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_bus_bw_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_bus_bw_cfg, avg_bw)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_bus_bw_cfg, peak_bw)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_bus_bw_info {
    pub list: list_head, // offset=0
    pub icc_name: *const u8, // offset=16
    pub icc_path: *mut icc_path, // offset=24
    pub cfg_table: *mut cnss_bus_bw_cfg, // offset=32
}
unsafe impl Sync for cnss_bus_bw_info {}
const _: [(); 40] = [(); core::mem::size_of::<cnss_bus_bw_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_bus_bw_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_bus_bw_info, list)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_bus_bw_info, icc_name)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_bus_bw_info, icc_path)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_bus_bw_info, cfg_table)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_bus_event {
    pub etype: u32, // offset=0
    _pad_0: [u8; 4],
    pub event_data: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for cnss_bus_event {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_bus_event>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_bus_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_bus_event, etype)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_bus_event, event_data)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_cal_info {
    pub cal_status: u32, // offset=0
}
unsafe impl Sync for cnss_cal_info {}
const _: [(); 4] = [(); core::mem::size_of::<cnss_cal_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_cal_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_cal_info, cal_status)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_ce_svc_pipe_cfg {
    pub service_id: u32, // offset=0
    pub pipe_dir: u32, // offset=4
    pub pipe_num: u32, // offset=8
}
unsafe impl Sync for cnss_ce_svc_pipe_cfg {}
const _: [(); 12] = [(); core::mem::size_of::<cnss_ce_svc_pipe_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_ce_svc_pipe_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_ce_svc_pipe_cfg, service_id)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_ce_svc_pipe_cfg, pipe_dir)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_ce_svc_pipe_cfg, pipe_num)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_ce_tgt_pipe_cfg {
    pub pipe_num: u32, // offset=0
    pub pipe_dir: u32, // offset=4
    pub nentries: u32, // offset=8
    pub nbytes_max: u32, // offset=12
    pub flags: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_ce_tgt_pipe_cfg {}
const _: [(); 24] = [(); core::mem::size_of::<cnss_ce_tgt_pipe_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_ce_tgt_pipe_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_ce_tgt_pipe_cfg, pipe_num)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_ce_tgt_pipe_cfg, pipe_dir)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_ce_tgt_pipe_cfg, nentries)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_ce_tgt_pipe_cfg, nbytes_max)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_ce_tgt_pipe_cfg, flags)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_clk_cfg {
    pub name: *const u8, // offset=0
    pub freq: u32, // offset=8
    pub required: u32, // offset=12
}
unsafe impl Sync for cnss_clk_cfg {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_clk_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_clk_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_clk_cfg, name)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_clk_cfg, freq)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_clk_cfg, required)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_clk_info {
    pub list: list_head, // offset=0
    pub clk: *mut clk, // offset=16
    pub cfg: cnss_clk_cfg, // offset=24
    pub enabled: u32, // offset=40
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_clk_info {}
const _: [(); 48] = [(); core::mem::size_of::<cnss_clk_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_clk_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_clk_info, list)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_clk_info, clk)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_clk_info, cfg)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_clk_info, enabled)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_control_params {
    pub quirks: u64, // offset=0
    pub mhi_timeout: u32, // offset=8
    pub mhi_m2_timeout: u32, // offset=12
    pub qmi_timeout: u32, // offset=16
    pub bdf_type: u32, // offset=20
    pub time_sync_period: u32, // offset=24
    pub time_sync_period_vote: [u32; 2], // offset=28
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_control_params {}
const _: [(); 40] = [(); core::mem::size_of::<cnss_control_params>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_control_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_control_params, quirks)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_control_params, mhi_timeout)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_control_params, mhi_m2_timeout)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_control_params, qmi_timeout)];
const _: [(); 20] = [(); core::mem::offset_of!(cnss_control_params, bdf_type)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_control_params, time_sync_period)];
const _: [(); 28] = [(); core::mem::offset_of!(cnss_control_params, time_sync_period_vote)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_cpr_info {
    pub tcs_cmd_data_addr: u64, // offset=0
    pub tcs_cmd_data_addr_io: *mut core::ffi::c_void, // offset=8
    pub cpr_pmic_addr: u32, // offset=16
    pub voltage: u32, // offset=20
}
unsafe impl Sync for cnss_cpr_info {}
const _: [(); 24] = [(); core::mem::size_of::<cnss_cpr_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_cpr_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_cpr_info, tcs_cmd_data_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_cpr_info, tcs_cmd_data_addr_io)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_cpr_info, cpr_pmic_addr)];
const _: [(); 20] = [(); core::mem::offset_of!(cnss_cpr_info, voltage)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_dev_mem_info {
    pub start: u64, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for cnss_dev_mem_info {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_dev_mem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_dev_mem_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_dev_mem_info, start)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_dev_mem_info, size)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_device_version {
    pub family_number: u32, // offset=0
    pub device_number: u32, // offset=4
    pub major_version: u32, // offset=8
    pub minor_version: u32, // offset=12
}
unsafe impl Sync for cnss_device_version {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_device_version>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_device_version>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_device_version, family_number)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_device_version, device_number)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_device_version, major_version)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_device_version, minor_version)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_dms_data {
    pub mac_valid: u32, // offset=0
    pub mac: [u8; 6], // offset=4
    _pad_0: [u8; 2],
}
unsafe impl Sync for cnss_dms_data {}
const _: [(); 12] = [(); core::mem::size_of::<cnss_dms_data>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_dms_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_dms_data, mac_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_dms_data, mac)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_driver_event {
    pub list: list_head, // offset=0
    pub r#type: u32, // offset=16
    pub sync: bool, // offset=20
    _pad_0: [u8; 3],
    pub complete: completion, // offset=24
    pub ret: i32, // offset=56
    _pad_1: [u8; 4],
    pub data: *mut core::ffi::c_void, // offset=64
}
unsafe impl Sync for cnss_driver_event {}
const _: [(); 72] = [(); core::mem::size_of::<cnss_driver_event>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_driver_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_driver_event, list)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_driver_event, r#type)];
const _: [(); 20] = [(); core::mem::offset_of!(cnss_driver_event, sync)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_driver_event, complete)];
const _: [(); 56] = [(); core::mem::offset_of!(cnss_driver_event, ret)];
const _: [(); 64] = [(); core::mem::offset_of!(cnss_driver_event, data)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_dump_data {
    pub version: u32, // offset=0
    pub magic: u32, // offset=4
    pub name: [u8; 32], // offset=8
    pub paddr: u64, // offset=40
    pub nentries: i32, // offset=48
    pub seg_version: u32, // offset=52
}
unsafe impl Sync for cnss_dump_data {}
const _: [(); 56] = [(); core::mem::size_of::<cnss_dump_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_dump_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_dump_data, version)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_dump_data, magic)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_dump_data, name)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_dump_data, paddr)];
const _: [(); 48] = [(); core::mem::offset_of!(cnss_dump_data, nentries)];
const _: [(); 52] = [(); core::mem::offset_of!(cnss_dump_data, seg_version)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_dump_entry {
    pub r#type: i32, // offset=0
    pub entry_start: u32, // offset=4
    pub entry_num: u32, // offset=8
}
unsafe impl Sync for cnss_dump_entry {}
const _: [(); 12] = [(); core::mem::size_of::<cnss_dump_entry>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_dump_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_dump_entry, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_dump_entry, entry_start)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_dump_entry, entry_num)];

// module-local | clang sizeof=64 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_dump_meta_info {
    pub magic: u32, // offset=0
    pub version: u32, // offset=4
    pub chipset: u32, // offset=8
    pub total_entries: u32, // offset=12
    pub entry: [cnss_dump_entry; 4], // offset=16
}
unsafe impl Sync for cnss_dump_meta_info {}
const _: [(); 64] = [(); core::mem::size_of::<cnss_dump_meta_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_dump_meta_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_dump_meta_info, magic)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_dump_meta_info, version)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_dump_meta_info, chipset)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_dump_meta_info, total_entries)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_dump_meta_info, entry)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_dump_seg {
    pub address: u64, // offset=0
    pub v_address: *mut core::ffi::c_void, // offset=8
    pub size: u64, // offset=16
    pub r#type: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_dump_seg {}
const _: [(); 32] = [(); core::mem::size_of::<cnss_dump_seg>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_dump_seg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_dump_seg, address)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_dump_seg, v_address)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_dump_seg, size)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_dump_seg, r#type)];

// kernel-abi | clang sizeof=140 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_fw_files {
    pub image_file: [u8; 20], // offset=0
    pub board_data: [u8; 20], // offset=20
    pub otp_data: [u8; 20], // offset=40
    pub utf_file: [u8; 20], // offset=60
    pub utf_board_data: [u8; 20], // offset=80
    pub epping_file: [u8; 20], // offset=100
    pub evicted_data: [u8; 20], // offset=120
}
unsafe impl Sync for cnss_fw_files {}
const _: [(); 140] = [(); core::mem::size_of::<cnss_fw_files>()];
const _: [(); 1] = [(); core::mem::align_of::<cnss_fw_files>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_fw_files, image_file)];
const _: [(); 20] = [(); core::mem::offset_of!(cnss_fw_files, board_data)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_fw_files, otp_data)];
const _: [(); 60] = [(); core::mem::offset_of!(cnss_fw_files, utf_file)];
const _: [(); 80] = [(); core::mem::offset_of!(cnss_fw_files, utf_board_data)];
const _: [(); 100] = [(); core::mem::offset_of!(cnss_fw_files, epping_file)];
const _: [(); 120] = [(); core::mem::offset_of!(cnss_fw_files, evicted_data)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_fw_mem {
    pub size: u64, // offset=0
    pub va: *mut core::ffi::c_void, // offset=8
    pub pa: u64, // offset=16
    pub valid: u8, // offset=24
    _pad_0: [u8; 3],
    pub r#type: u32, // offset=28
    pub attrs: u64, // offset=32
}
unsafe impl Sync for cnss_fw_mem {}
const _: [(); 40] = [(); core::mem::size_of::<cnss_fw_mem>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_fw_mem>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_fw_mem, size)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_fw_mem, va)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_fw_mem, pa)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_fw_mem, valid)];
const _: [(); 28] = [(); core::mem::offset_of!(cnss_fw_mem, r#type)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_fw_mem, attrs)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_hang_event {
    pub hang_event_data: *mut core::ffi::c_void, // offset=0
    pub hang_event_data_len: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for cnss_hang_event {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_hang_event>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_hang_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_hang_event, hang_event_data)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_hang_event, hang_event_data_len)];

// module-local | clang sizeof=1384 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_host_dump_meta_info {
    pub magic: u32, // offset=0
    pub version: u32, // offset=4
    pub chipset: u32, // offset=8
    pub total_entries: u32, // offset=12
    pub entry: [cnss_dump_entry; 114], // offset=16
}
unsafe impl Sync for cnss_host_dump_meta_info {}
const _: [(); 1384] = [(); core::mem::size_of::<cnss_host_dump_meta_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_host_dump_meta_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_host_dump_meta_info, magic)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_host_dump_meta_info, version)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_host_dump_meta_info, chipset)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_host_dump_meta_info, total_entries)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_host_dump_meta_info, entry)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_interconnect_cfg {
    pub list_head: list_head, // offset=0
    pub path_count: u32, // offset=16
    pub current_bw_vote: i32, // offset=20
    pub bus_bw_cfg_count: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_interconnect_cfg {}
const _: [(); 32] = [(); core::mem::size_of::<cnss_interconnect_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_interconnect_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_interconnect_cfg, list_head)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_interconnect_cfg, path_count)];
const _: [(); 20] = [(); core::mem::offset_of!(cnss_interconnect_cfg, current_bw_vote)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_interconnect_cfg, bus_bw_cfg_count)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_irq_ts_info {
    pub is_valid_addr: bool, // offset=0
    _pad_0: [u8; 7],
    pub cmd_ts_addr: u64, // offset=8
    pub cmd_ts_addr_io: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for cnss_irq_ts_info {}
const _: [(); 24] = [(); core::mem::size_of::<cnss_irq_ts_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_irq_ts_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_irq_ts_info, is_valid_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_irq_ts_info, cmd_ts_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_irq_ts_info, cmd_ts_addr_io)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_mem_seg {
    pub addr: u64, // offset=0
    pub size: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_mem_seg {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_mem_seg>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_mem_seg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_mem_seg, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_mem_seg, size)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_mem_segment {
    pub size: u64, // offset=0
    pub va: *mut core::ffi::c_void, // offset=8
    pub pa: u64, // offset=16
}
unsafe impl Sync for cnss_mem_segment {}
const _: [(); 24] = [(); core::mem::size_of::<cnss_mem_segment>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_mem_segment>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_mem_segment, size)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_mem_segment, va)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_mem_segment, pa)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_misc_reg {
    pub dev_mask: u64, // offset=0
    pub wr: u8, // offset=8
    _pad_0: [u8; 3],
    pub offset: u32, // offset=12
    pub val: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for cnss_misc_reg {}
const _: [(); 24] = [(); core::mem::size_of::<cnss_misc_reg>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_misc_reg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_misc_reg, dev_mask)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_misc_reg, wr)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_misc_reg, offset)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_misc_reg, val)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_msi_config {
    pub total_vectors: i32, // offset=0
    pub total_users: i32, // offset=4
    pub users: *mut cnss_msi_user, // offset=8
}
unsafe impl Sync for cnss_msi_config {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_msi_config>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_msi_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_msi_config, total_vectors)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_msi_config, total_users)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_msi_config, users)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_msi_user {
    pub name: *mut u8, // offset=0
    pub num_vectors: i32, // offset=8
    pub base_vector: u32, // offset=12
}
unsafe impl Sync for cnss_msi_user {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_msi_user>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_msi_user>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_msi_user, name)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_msi_user, num_vectors)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_msi_user, base_vector)];

// module-local | clang sizeof=720 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_pci_data {
    pub pci_dev: *mut pci_dev, // offset=0
    pub plat_priv: *mut cnss_plat_data, // offset=8
    pub pci_device_id: *const pci_device_id, // offset=16
    pub device_id: u32, // offset=24
    pub revision_id: u16, // offset=28
    pub pci_vendor_id: u16, // offset=30
    pub pci_subsystem_vendor: u16, // offset=32
    pub pci_subsystem_device: u16, // offset=34
    pub pcie_board_id: u32, // offset=36
    pub pcie_board_id_valid: bool, // offset=40
    _pad_0: [u8; 7],
    pub dma_bit_mask: u64, // offset=48
    pub driver_ops: *mut cnss_wlan_driver, // offset=56
    pub pci_link_state: u8, // offset=64
    pub pci_link_down_ind: u8, // offset=65
    _pad_1: [u8; 6],
    pub saved_state: *mut pci_saved_state, // offset=72
    pub default_state: *mut pci_saved_state, // offset=80
    pub msm_pci_event: msm_pcie_register_event, // offset=88
    pub pm_stats: cnss_pm_stats, // offset=184
    pub auto_suspended: atomic_t, // offset=240
    pub drv_connected: atomic_t, // offset=244
    pub drv_connected_last: u8, // offset=248
    _pad_2: [u8; 3],
    pub qmi_send_usage_count: u32, // offset=252
    pub def_link_speed: u16, // offset=256
    pub def_link_width: u16, // offset=258
    pub cur_link_speed: u16, // offset=260
    _pad_3: [u8; 2],
    pub wake_gpio: i32, // offset=264
    pub wake_irq: i32, // offset=268
    pub wake_counter: u32, // offset=272
    pub monitor_wake_intr: u8, // offset=276
    _pad_4: [u8; 3],
    pub iommu_domain: *mut iommu_domain, // offset=280
    pub smmu_s1_enable: u8, // offset=288
    _pad_5: [u8; 7],
    pub smmu_iova_start: u64, // offset=296
    pub smmu_iova_len: u64, // offset=304
    pub smmu_iova_ipa_start: u64, // offset=312
    pub smmu_iova_ipa_current: u64, // offset=320
    pub smmu_iova_ipa_len: u64, // offset=328
    pub bar: *mut core::ffi::c_void, // offset=336
    pub msi_config: *mut cnss_msi_config, // offset=344
    pub msi_ep_base_data: u32, // offset=352
    pub msix_addr: u32, // offset=356
    pub mhi_ctrl: *mut mhi_controller, // offset=360
    pub mhi_state: u64, // offset=368
    pub remap_window: u32, // offset=376
    _pad_6: [u8; 4],
    pub wake_event_complete: completion, // offset=384
    pub dev_rddm_timer: timer_list, // offset=416
    pub rddm_timeout_cnt: atomic_t, // offset=456
    _pad_7: [u8; 4],
    pub boot_debug_timer: timer_list, // offset=464
    pub time_sync_work: delayed_work, // offset=504
    pub disable_pc: u8, // offset=592
    _pad_8: [u8; 7],
    pub bus_lock: mutex, // offset=600
    pub debug_reg: *mut cnss_pci_debug_reg, // offset=624
    pub wcss_reg: *mut cnss_misc_reg, // offset=632
    pub pcie_reg: *mut cnss_misc_reg, // offset=640
    pub wlaon_reg: *mut cnss_misc_reg, // offset=648
    pub syspm_reg: *mut cnss_misc_reg, // offset=656
    pub reset_regs: *const cnss_sw_reset_reg_params, // offset=664
    pub misc_reg_dev_mask: u64, // offset=672
    pub iommu_geometry: u8, // offset=680
    pub drv_supported: bool, // offset=681
    pub is_smmu_fault: bool, // offset=682
    _pad_9: [u8; 5],
    pub smmu_fault_timestamp: [u64; 3], // offset=688
    pub id_mismatch_cnt: atomic_t, // offset=712
    _pad_10: [u8; 4],
}
unsafe impl Sync for cnss_pci_data {}
const _: [(); 720] = [(); core::mem::size_of::<cnss_pci_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_pci_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_pci_data, pci_dev)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_pci_data, plat_priv)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_pci_data, pci_device_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_pci_data, device_id)];
const _: [(); 28] = [(); core::mem::offset_of!(cnss_pci_data, revision_id)];
const _: [(); 30] = [(); core::mem::offset_of!(cnss_pci_data, pci_vendor_id)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_pci_data, pci_subsystem_vendor)];
const _: [(); 34] = [(); core::mem::offset_of!(cnss_pci_data, pci_subsystem_device)];
const _: [(); 36] = [(); core::mem::offset_of!(cnss_pci_data, pcie_board_id)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_pci_data, pcie_board_id_valid)];
const _: [(); 48] = [(); core::mem::offset_of!(cnss_pci_data, dma_bit_mask)];
const _: [(); 56] = [(); core::mem::offset_of!(cnss_pci_data, driver_ops)];
const _: [(); 64] = [(); core::mem::offset_of!(cnss_pci_data, pci_link_state)];
const _: [(); 65] = [(); core::mem::offset_of!(cnss_pci_data, pci_link_down_ind)];
const _: [(); 72] = [(); core::mem::offset_of!(cnss_pci_data, saved_state)];
const _: [(); 80] = [(); core::mem::offset_of!(cnss_pci_data, default_state)];
const _: [(); 88] = [(); core::mem::offset_of!(cnss_pci_data, msm_pci_event)];
const _: [(); 184] = [(); core::mem::offset_of!(cnss_pci_data, pm_stats)];
const _: [(); 240] = [(); core::mem::offset_of!(cnss_pci_data, auto_suspended)];
const _: [(); 244] = [(); core::mem::offset_of!(cnss_pci_data, drv_connected)];
const _: [(); 248] = [(); core::mem::offset_of!(cnss_pci_data, drv_connected_last)];
const _: [(); 252] = [(); core::mem::offset_of!(cnss_pci_data, qmi_send_usage_count)];
const _: [(); 256] = [(); core::mem::offset_of!(cnss_pci_data, def_link_speed)];
const _: [(); 258] = [(); core::mem::offset_of!(cnss_pci_data, def_link_width)];
const _: [(); 260] = [(); core::mem::offset_of!(cnss_pci_data, cur_link_speed)];
const _: [(); 264] = [(); core::mem::offset_of!(cnss_pci_data, wake_gpio)];
const _: [(); 268] = [(); core::mem::offset_of!(cnss_pci_data, wake_irq)];
const _: [(); 272] = [(); core::mem::offset_of!(cnss_pci_data, wake_counter)];
const _: [(); 276] = [(); core::mem::offset_of!(cnss_pci_data, monitor_wake_intr)];
const _: [(); 280] = [(); core::mem::offset_of!(cnss_pci_data, iommu_domain)];
const _: [(); 288] = [(); core::mem::offset_of!(cnss_pci_data, smmu_s1_enable)];
const _: [(); 296] = [(); core::mem::offset_of!(cnss_pci_data, smmu_iova_start)];
const _: [(); 304] = [(); core::mem::offset_of!(cnss_pci_data, smmu_iova_len)];
const _: [(); 312] = [(); core::mem::offset_of!(cnss_pci_data, smmu_iova_ipa_start)];
const _: [(); 320] = [(); core::mem::offset_of!(cnss_pci_data, smmu_iova_ipa_current)];
const _: [(); 328] = [(); core::mem::offset_of!(cnss_pci_data, smmu_iova_ipa_len)];
const _: [(); 336] = [(); core::mem::offset_of!(cnss_pci_data, bar)];
const _: [(); 344] = [(); core::mem::offset_of!(cnss_pci_data, msi_config)];
const _: [(); 352] = [(); core::mem::offset_of!(cnss_pci_data, msi_ep_base_data)];
const _: [(); 356] = [(); core::mem::offset_of!(cnss_pci_data, msix_addr)];
const _: [(); 360] = [(); core::mem::offset_of!(cnss_pci_data, mhi_ctrl)];
const _: [(); 368] = [(); core::mem::offset_of!(cnss_pci_data, mhi_state)];
const _: [(); 376] = [(); core::mem::offset_of!(cnss_pci_data, remap_window)];
const _: [(); 384] = [(); core::mem::offset_of!(cnss_pci_data, wake_event_complete)];
const _: [(); 416] = [(); core::mem::offset_of!(cnss_pci_data, dev_rddm_timer)];
const _: [(); 456] = [(); core::mem::offset_of!(cnss_pci_data, rddm_timeout_cnt)];
const _: [(); 464] = [(); core::mem::offset_of!(cnss_pci_data, boot_debug_timer)];
const _: [(); 504] = [(); core::mem::offset_of!(cnss_pci_data, time_sync_work)];
const _: [(); 592] = [(); core::mem::offset_of!(cnss_pci_data, disable_pc)];
const _: [(); 600] = [(); core::mem::offset_of!(cnss_pci_data, bus_lock)];
const _: [(); 624] = [(); core::mem::offset_of!(cnss_pci_data, debug_reg)];
const _: [(); 632] = [(); core::mem::offset_of!(cnss_pci_data, wcss_reg)];
const _: [(); 640] = [(); core::mem::offset_of!(cnss_pci_data, pcie_reg)];
const _: [(); 648] = [(); core::mem::offset_of!(cnss_pci_data, wlaon_reg)];
const _: [(); 656] = [(); core::mem::offset_of!(cnss_pci_data, syspm_reg)];
const _: [(); 664] = [(); core::mem::offset_of!(cnss_pci_data, reset_regs)];
const _: [(); 672] = [(); core::mem::offset_of!(cnss_pci_data, misc_reg_dev_mask)];
const _: [(); 680] = [(); core::mem::offset_of!(cnss_pci_data, iommu_geometry)];
const _: [(); 681] = [(); core::mem::offset_of!(cnss_pci_data, drv_supported)];
const _: [(); 682] = [(); core::mem::offset_of!(cnss_pci_data, is_smmu_fault)];
const _: [(); 688] = [(); core::mem::offset_of!(cnss_pci_data, smmu_fault_timestamp)];
const _: [(); 712] = [(); core::mem::offset_of!(cnss_pci_data, id_mismatch_cnt)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_pci_debug_reg {
    pub offset: u32, // offset=0
    pub val: u32, // offset=4
}
unsafe impl Sync for cnss_pci_debug_reg {}
const _: [(); 8] = [(); core::mem::size_of::<cnss_pci_debug_reg>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_pci_debug_reg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_pci_debug_reg, offset)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_pci_debug_reg, val)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_pci_reg {
    pub name: *mut u8, // offset=0
    pub offset: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_pci_reg {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_pci_reg>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_pci_reg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_pci_reg, name)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_pci_reg, offset)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_pin_connect_result {
    pub fw_pwr_pin_result: u32, // offset=0
    pub fw_phy_io_pin_result: u32, // offset=4
    pub fw_rf_pin_result: u32, // offset=8
    pub host_pin_result: u32, // offset=12
}
unsafe impl Sync for cnss_pin_connect_result {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_pin_connect_result>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_pin_connect_result>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_pin_connect_result, fw_pwr_pin_result)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_pin_connect_result, fw_phy_io_pin_result)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_pin_connect_result, fw_rf_pin_result)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_pin_connect_result, host_pin_result)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_pinctrl_info {
    pub pinctrl: *mut pinctrl, // offset=0
    pub bootstrap_active: *mut pinctrl_state, // offset=8
    pub sol_default: *mut pinctrl_state, // offset=16
    pub wlan_en_active: *mut pinctrl_state, // offset=24
    pub wlan_en_sleep: *mut pinctrl_state, // offset=32
    pub sw_ctrl: *mut pinctrl_state, // offset=40
    pub sw_ctrl_wl_cx: *mut pinctrl_state, // offset=48
    pub bt_en_gpio: i32, // offset=56
    pub wlan_en_gpio: i32, // offset=60
    pub xo_clk_gpio: i32, // offset=64
    pub sw_ctrl_gpio: i32, // offset=68
    pub wlan_sw_ctrl_gpio: i32, // offset=72
    pub sw_ctrl_data_0_gpio: i32, // offset=76
    pub sw_ctrl_data_1_gpio: i32, // offset=80
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_pinctrl_info {}
const _: [(); 88] = [(); core::mem::size_of::<cnss_pinctrl_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_pinctrl_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_pinctrl_info, pinctrl)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_pinctrl_info, bootstrap_active)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_pinctrl_info, sol_default)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_pinctrl_info, wlan_en_active)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_pinctrl_info, wlan_en_sleep)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_pinctrl_info, sw_ctrl)];
const _: [(); 48] = [(); core::mem::offset_of!(cnss_pinctrl_info, sw_ctrl_wl_cx)];
const _: [(); 56] = [(); core::mem::offset_of!(cnss_pinctrl_info, bt_en_gpio)];
const _: [(); 60] = [(); core::mem::offset_of!(cnss_pinctrl_info, wlan_en_gpio)];
const _: [(); 64] = [(); core::mem::offset_of!(cnss_pinctrl_info, xo_clk_gpio)];
const _: [(); 68] = [(); core::mem::offset_of!(cnss_pinctrl_info, sw_ctrl_gpio)];
const _: [(); 72] = [(); core::mem::offset_of!(cnss_pinctrl_info, wlan_sw_ctrl_gpio)];
const _: [(); 76] = [(); core::mem::offset_of!(cnss_pinctrl_info, sw_ctrl_data_0_gpio)];
const _: [(); 80] = [(); core::mem::offset_of!(cnss_pinctrl_info, sw_ctrl_data_1_gpio)];

// module-local | clang sizeof=7920 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_data {
    pub plat_dev: *mut platform_device, // offset=0
    pub driver_mode: u32, // offset=8
    _pad_0: [u8; 4],
    pub wlan_on_time_usec: u64, // offset=16
    pub wlan_off_time_usec: u64, // offset=24
    pub bus_priv: *mut core::ffi::c_void, // offset=32
    pub bus_type: i32, // offset=40
    _pad_1: [u8; 4],
    pub vreg_list: list_head, // offset=48
    pub clk_list: list_head, // offset=64
    pub pinctrl_info: cnss_pinctrl_info, // offset=80
    pub sol_gpio: cnss_sol_gpio, // offset=168
    pub ramdump_info: cnss_ramdump_info, // offset=184
    pub ramdump_info_v2: cnss_ramdump_info_v2, // offset=280
    pub icc: cnss_interconnect_cfg, // offset=368
    pub modem_nb: notifier_block, // offset=400
    pub reboot_nb: notifier_block, // offset=424
    pub panic_nb: notifier_block, // offset=448
    pub cap: cnss_platform_cap, // offset=472
    _pad_2: [u8; 4],
    pub qos_request: pm_qos_request, // offset=480
    pub device_version: cnss_device_version, // offset=528
    pub rc_num: u32, // offset=544
    _pad_3: [u8; 4],
    pub device_id: u64, // offset=552
    pub driver_status: u32, // offset=560
    pub recovery_count: u32, // offset=564
    pub recovery_enabled: u8, // offset=568
    pub recovery_pcss_enabled: u8, // offset=569
    pub hds_enabled: u8, // offset=570
    _pad_4: [u8; 5],
    pub driver_state: u64, // offset=576
    pub event_list: list_head, // offset=584
    pub cnss_tcdev_list: list_head, // offset=600
    pub tcdev_lock: mutex, // offset=616
    pub event_lock: spinlock, // offset=640
    _pad_5: [u8; 4],
    pub event_work: work_struct, // offset=648
    pub event_wq: *mut workqueue_struct, // offset=680
    pub recovery_work: work_struct, // offset=688
    pub wlan_reg_driver_work: delayed_work, // offset=720
    pub cnss_dms_del_work: work_struct, // offset=808
    pub qmi_wlfw: qmi_handle, // offset=840
    pub qmi_dms: qmi_handle, // offset=1104
    pub chip_info: wlfw_rf_chip_info, // offset=1368
    pub board_info: wlfw_rf_board_info, // offset=1376
    pub soc_info: wlfw_soc_info, // offset=1380
    pub fw_version_info: wlfw_fw_version_info, // offset=1384
    pub dev_mem_info: [cnss_dev_mem_info; 4], // offset=1424
    pub fw_build_id: [u8; 129], // offset=1488
    _pad_6: [u8; 3],
    pub otp_version: u32, // offset=1620
    pub fw_mem_seg_len: u32, // offset=1624
    _pad_7: [u8; 4],
    pub fw_mem: [cnss_fw_mem; 52], // offset=1632
    pub m3_mem: cnss_fw_mem, // offset=3712
    pub sku_license_mem: cnss_fw_mem, // offset=3752
    pub tme_lite_mem: cnss_fw_mem, // offset=3792
    pub tme_opt_file_mem: [cnss_fw_mem; 3], // offset=3832
    pub cal_mem: *mut cnss_fw_mem, // offset=3952
    pub aux_mem: cnss_fw_mem, // offset=3960
    pub cal_time: u64, // offset=4000
    pub cbc_file_download: bool, // offset=4008
    _pad_8: [u8; 3],
    pub cal_file_size: u32, // offset=4012
    pub daemon_connected: completion, // offset=4016
    pub qdss_mem_seg_len: u32, // offset=4048
    _pad_9: [u8; 4],
    pub qdss_mem: [cnss_fw_mem; 52], // offset=4056
    pub qdss_reg: *mut u32, // offset=6136
    pub pin_result: cnss_pin_connect_result, // offset=6144
    pub root_dentry: *mut dentry, // offset=6160
    pub pm_count: atomic_t, // offset=6168
    _pad_10: [u8; 4],
    pub fw_boot_timer: timer_list, // offset=6176
    pub power_up_complete: completion, // offset=6216
    pub cal_complete: completion, // offset=6248
    pub dev_lock: mutex, // offset=6280
    pub driver_ops_lock: mutex, // offset=6304
    pub driver_ops: *mut cnss_wlan_driver, // offset=6328
    pub supported_link_speed: u32, // offset=6336
    pub device_freq_hz: u32, // offset=6340
    pub diag_reg_read_addr: u32, // offset=6344
    pub diag_reg_read_mem_type: u32, // offset=6348
    pub diag_reg_read_len: u32, // offset=6352
    _pad_11: [u8; 4],
    pub diag_reg_read_buf: *mut u8, // offset=6360
    pub cal_done: u8, // offset=6368
    pub powered_on: u8, // offset=6369
    pub use_fw_path_with_prefix: u8, // offset=6370
    pub firmware_name: [u8; 40], // offset=6371
    pub fw_fallback_name: [u8; 40], // offset=6411
    _pad_12: [u8; 1],
    pub sram_dump_start_addr: u32, // offset=6452
    pub sram_dump_size: u32, // offset=6456
    _pad_13: [u8; 4],
    pub sram_dump: *mut u8, // offset=6464
    pub rddm_complete: completion, // offset=6472
    pub recovery_complete: completion, // offset=6504
    pub ctrl_params: cnss_control_params, // offset=6536
    pub cpr_info: cnss_cpr_info, // offset=6576
    pub antenna: u64, // offset=6600
    pub grant: u64, // offset=6608
    pub coex_qmi: qmi_handle, // offset=6616
    pub ims_qmi: qmi_handle, // offset=6880
    pub txn: qmi_txn, // offset=7144
    pub recovery_ws: *mut wakeup_source, // offset=7216
    pub dynamic_feature: u64, // offset=7224
    pub get_info_cb_ctx: *mut core::ffi::c_void, // offset=7232
    pub get_info_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>, // offset=7240
    pub get_driver_async_data_ctx: *mut core::ffi::c_void, // offset=7248
    pub get_driver_async_data_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>, // offset=7256
    pub cbc_enabled: bool, // offset=7264
    pub use_pm_domain: u8, // offset=7265
    pub use_nv_mac: u8, // offset=7266
    pub set_wlaon_pwr_ctrl: u8, // offset=7267
    pub wlaon_pwr_ctrl_otp_supported: u8, // offset=7268
    _pad_14: [u8; 3],
    pub tcs_info: cnss_tcs_info, // offset=7272
    pub fw_pcie_gen_switch: bool, // offset=7288
    pub fw_aux_uc_support: bool, // offset=7289
    _pad_15: [u8; 6],
    pub fw_caps: u64, // offset=7296
    pub sku_features: u64, // offset=7304
    pub pcie_gen_speed: u8, // offset=7312
    _pad_16: [u8; 7],
    pub audio_iommu_domain: *mut iommu_domain, // offset=7320
    pub is_audio_shared_iommu_group: bool, // offset=7328
    _pad_17: [u8; 3],
    pub dms: cnss_dms_data, // offset=7332
    pub power_up_error: i32, // offset=7344
    pub hw_trc_override: u32, // offset=7348
    pub charger_mode: u8, // offset=7352
    _pad_18: [u8; 7],
    pub mbox_client_data: mbox_client, // offset=7360
    pub mbox_chan: *mut mbox_chan, // offset=7416
    pub qmp: *mut qmp, // offset=7424
    pub vreg_ol_cpr: *const u8, // offset=7432
    pub vreg_ipa: *const u8, // offset=7440
    pub cx_reg_name: *const u8, // offset=7448
    pub pdc_init_table: *mut *const u8, // offset=7456
    pub vreg_pdc_map: *mut *const u8, // offset=7464
    pub pmu_vreg_map: *mut *const u8, // offset=7472
    pub pdc_init_table_len: i32, // offset=7480
    pub vreg_pdc_map_len: i32, // offset=7484
    pub pmu_vreg_map_len: i32, // offset=7488
    _pad_19: [u8; 4],
    pub pdc_mode_vote_table: *mut *const u8, // offset=7496
    pub pdc_mode_vote_table_len: i32, // offset=7504
    pub adsp_pc_enabled: bool, // offset=7508
    _pad_20: [u8; 3],
    pub feature_list: u64, // offset=7512
    pub dt_type: u32, // offset=7520
    _pad_21: [u8; 4],
    pub wifi_kobj: *mut kobject, // offset=7528
    pub hang_event_data_len: u16, // offset=7536
    _pad_22: [u8; 2],
    pub hang_data_addr_offset: u32, // offset=7540
    pub hwid_bitmap: u8, // offset=7544
    _pad_23: [u8; 3],
    pub num_shadow_regs_v3: u32, // offset=7548
    pub sec_peri_feature_disable: bool, // offset=7552
    _pad_24: [u8; 7],
    pub dev_node: *mut device_node, // offset=7560
    pub device_name: [u8; 16], // offset=7568
    pub plat_idx: u32, // offset=7584
    pub enumerate_done: bool, // offset=7588
    _pad_25: [u8; 3],
    pub qrtr_node_id: i32, // offset=7592
    pub wlfw_service_instance_id: u32, // offset=7596
    pub pld_bus_ops_name: *const u8, // offset=7600
    pub on_chip_pmic_devices_count: u32, // offset=7608
    _pad_26: [u8; 4],
    pub on_chip_pmic_board_ids: *mut u32, // offset=7616
    pub no_bwscale: bool, // offset=7624
    pub sleep_clk: bool, // offset=7625
    _pad_27: [u8; 2],
    pub serial_id: wlchip_serial_id_v01, // offset=7628
    pub cpumask_for_rx_intrs: u32, // offset=7636
    pub cpumask_for_tx_comp_intrs: u32, // offset=7640
    pub napi_ipi_redirect_enable: bool, // offset=7644
    pub ipa_shared_cb_enable: bool, // offset=7645
    _pad_28: [u8; 2],
    pub cnss_event_work_task: *mut task_struct, // offset=7648
    pub pcie_time_sync_offset: u64, // offset=7656
    pub pd_devs: *mut *mut device, // offset=7664
    pub pd_count: i32, // offset=7672
    pub pm_suspend_in_progress: bool, // offset=7676
    _pad_29: [u8; 3],
    pub pm_notifier: notifier_block, // offset=7680
    pub bdfname_dt: [u8; 40], // offset=7704
    pub board_id_src: u32, // offset=7744
    _pad_30: [u8; 4],
    pub xo_trim_conf: cnss_xo_trim_config, // offset=7752
    pub xdump_helper: cnss_xdump_helper, // offset=7776
    pub direct_cx_data_pin_mode: i32, // offset=7816
    pub direct_cx_host_sol_gpio: i32, // offset=7820
    pub host_param: *mut cnss_wlan_host_param, // offset=7824
    pub tsf_info: cnss_wlan_tsf_info, // offset=7832
    pub m2_supply_detected: bool, // offset=7888
    pub msix_supported: bool, // offset=7889
    pub rc_pm_control: bool, // offset=7890
    _pad_31: [u8; 1],
    pub cx_mode: u32, // offset=7892
    pub pmic_auto_headroom: u32, // offset=7896
    pub wake_voltage_drop_adjustment: u32, // offset=7900
    pub sleep_voltage_drop_adjustment: u32, // offset=7904
    pub pwr_ctrl_mode: u32, // offset=7908
    pub bdf_dnld_fail_count: u32, // offset=7912
    _pad_32: [u8; 4],
}
unsafe impl Sync for cnss_plat_data {}
const _: [(); 7920] = [(); core::mem::size_of::<cnss_plat_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_plat_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_data, plat_dev)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_plat_data, driver_mode)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_plat_data, wlan_on_time_usec)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_plat_data, wlan_off_time_usec)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_plat_data, bus_priv)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_plat_data, bus_type)];
const _: [(); 48] = [(); core::mem::offset_of!(cnss_plat_data, vreg_list)];
const _: [(); 64] = [(); core::mem::offset_of!(cnss_plat_data, clk_list)];
const _: [(); 80] = [(); core::mem::offset_of!(cnss_plat_data, pinctrl_info)];
const _: [(); 168] = [(); core::mem::offset_of!(cnss_plat_data, sol_gpio)];
const _: [(); 184] = [(); core::mem::offset_of!(cnss_plat_data, ramdump_info)];
const _: [(); 280] = [(); core::mem::offset_of!(cnss_plat_data, ramdump_info_v2)];
const _: [(); 368] = [(); core::mem::offset_of!(cnss_plat_data, icc)];
const _: [(); 400] = [(); core::mem::offset_of!(cnss_plat_data, modem_nb)];
const _: [(); 424] = [(); core::mem::offset_of!(cnss_plat_data, reboot_nb)];
const _: [(); 448] = [(); core::mem::offset_of!(cnss_plat_data, panic_nb)];
const _: [(); 472] = [(); core::mem::offset_of!(cnss_plat_data, cap)];
const _: [(); 480] = [(); core::mem::offset_of!(cnss_plat_data, qos_request)];
const _: [(); 528] = [(); core::mem::offset_of!(cnss_plat_data, device_version)];
const _: [(); 544] = [(); core::mem::offset_of!(cnss_plat_data, rc_num)];
const _: [(); 552] = [(); core::mem::offset_of!(cnss_plat_data, device_id)];
const _: [(); 560] = [(); core::mem::offset_of!(cnss_plat_data, driver_status)];
const _: [(); 564] = [(); core::mem::offset_of!(cnss_plat_data, recovery_count)];
const _: [(); 568] = [(); core::mem::offset_of!(cnss_plat_data, recovery_enabled)];
const _: [(); 569] = [(); core::mem::offset_of!(cnss_plat_data, recovery_pcss_enabled)];
const _: [(); 570] = [(); core::mem::offset_of!(cnss_plat_data, hds_enabled)];
const _: [(); 576] = [(); core::mem::offset_of!(cnss_plat_data, driver_state)];
const _: [(); 584] = [(); core::mem::offset_of!(cnss_plat_data, event_list)];
const _: [(); 600] = [(); core::mem::offset_of!(cnss_plat_data, cnss_tcdev_list)];
const _: [(); 616] = [(); core::mem::offset_of!(cnss_plat_data, tcdev_lock)];
const _: [(); 640] = [(); core::mem::offset_of!(cnss_plat_data, event_lock)];
const _: [(); 648] = [(); core::mem::offset_of!(cnss_plat_data, event_work)];
const _: [(); 680] = [(); core::mem::offset_of!(cnss_plat_data, event_wq)];
const _: [(); 688] = [(); core::mem::offset_of!(cnss_plat_data, recovery_work)];
const _: [(); 720] = [(); core::mem::offset_of!(cnss_plat_data, wlan_reg_driver_work)];
const _: [(); 808] = [(); core::mem::offset_of!(cnss_plat_data, cnss_dms_del_work)];
const _: [(); 840] = [(); core::mem::offset_of!(cnss_plat_data, qmi_wlfw)];
const _: [(); 1104] = [(); core::mem::offset_of!(cnss_plat_data, qmi_dms)];
const _: [(); 1368] = [(); core::mem::offset_of!(cnss_plat_data, chip_info)];
const _: [(); 1376] = [(); core::mem::offset_of!(cnss_plat_data, board_info)];
const _: [(); 1380] = [(); core::mem::offset_of!(cnss_plat_data, soc_info)];
const _: [(); 1384] = [(); core::mem::offset_of!(cnss_plat_data, fw_version_info)];
const _: [(); 1424] = [(); core::mem::offset_of!(cnss_plat_data, dev_mem_info)];
const _: [(); 1488] = [(); core::mem::offset_of!(cnss_plat_data, fw_build_id)];
const _: [(); 1620] = [(); core::mem::offset_of!(cnss_plat_data, otp_version)];
const _: [(); 1624] = [(); core::mem::offset_of!(cnss_plat_data, fw_mem_seg_len)];
const _: [(); 1632] = [(); core::mem::offset_of!(cnss_plat_data, fw_mem)];
const _: [(); 3712] = [(); core::mem::offset_of!(cnss_plat_data, m3_mem)];
const _: [(); 3752] = [(); core::mem::offset_of!(cnss_plat_data, sku_license_mem)];
const _: [(); 3792] = [(); core::mem::offset_of!(cnss_plat_data, tme_lite_mem)];
const _: [(); 3832] = [(); core::mem::offset_of!(cnss_plat_data, tme_opt_file_mem)];
const _: [(); 3952] = [(); core::mem::offset_of!(cnss_plat_data, cal_mem)];
const _: [(); 3960] = [(); core::mem::offset_of!(cnss_plat_data, aux_mem)];
const _: [(); 4000] = [(); core::mem::offset_of!(cnss_plat_data, cal_time)];
const _: [(); 4008] = [(); core::mem::offset_of!(cnss_plat_data, cbc_file_download)];
const _: [(); 4012] = [(); core::mem::offset_of!(cnss_plat_data, cal_file_size)];
const _: [(); 4016] = [(); core::mem::offset_of!(cnss_plat_data, daemon_connected)];
const _: [(); 4048] = [(); core::mem::offset_of!(cnss_plat_data, qdss_mem_seg_len)];
const _: [(); 4056] = [(); core::mem::offset_of!(cnss_plat_data, qdss_mem)];
const _: [(); 6136] = [(); core::mem::offset_of!(cnss_plat_data, qdss_reg)];
const _: [(); 6144] = [(); core::mem::offset_of!(cnss_plat_data, pin_result)];
const _: [(); 6160] = [(); core::mem::offset_of!(cnss_plat_data, root_dentry)];
const _: [(); 6168] = [(); core::mem::offset_of!(cnss_plat_data, pm_count)];
const _: [(); 6176] = [(); core::mem::offset_of!(cnss_plat_data, fw_boot_timer)];
const _: [(); 6216] = [(); core::mem::offset_of!(cnss_plat_data, power_up_complete)];
const _: [(); 6248] = [(); core::mem::offset_of!(cnss_plat_data, cal_complete)];
const _: [(); 6280] = [(); core::mem::offset_of!(cnss_plat_data, dev_lock)];
const _: [(); 6304] = [(); core::mem::offset_of!(cnss_plat_data, driver_ops_lock)];
const _: [(); 6328] = [(); core::mem::offset_of!(cnss_plat_data, driver_ops)];
const _: [(); 6336] = [(); core::mem::offset_of!(cnss_plat_data, supported_link_speed)];
const _: [(); 6340] = [(); core::mem::offset_of!(cnss_plat_data, device_freq_hz)];
const _: [(); 6344] = [(); core::mem::offset_of!(cnss_plat_data, diag_reg_read_addr)];
const _: [(); 6348] = [(); core::mem::offset_of!(cnss_plat_data, diag_reg_read_mem_type)];
const _: [(); 6352] = [(); core::mem::offset_of!(cnss_plat_data, diag_reg_read_len)];
const _: [(); 6360] = [(); core::mem::offset_of!(cnss_plat_data, diag_reg_read_buf)];
const _: [(); 6368] = [(); core::mem::offset_of!(cnss_plat_data, cal_done)];
const _: [(); 6369] = [(); core::mem::offset_of!(cnss_plat_data, powered_on)];
const _: [(); 6370] = [(); core::mem::offset_of!(cnss_plat_data, use_fw_path_with_prefix)];
const _: [(); 6371] = [(); core::mem::offset_of!(cnss_plat_data, firmware_name)];
const _: [(); 6411] = [(); core::mem::offset_of!(cnss_plat_data, fw_fallback_name)];
const _: [(); 6452] = [(); core::mem::offset_of!(cnss_plat_data, sram_dump_start_addr)];
const _: [(); 6456] = [(); core::mem::offset_of!(cnss_plat_data, sram_dump_size)];
const _: [(); 6464] = [(); core::mem::offset_of!(cnss_plat_data, sram_dump)];
const _: [(); 6472] = [(); core::mem::offset_of!(cnss_plat_data, rddm_complete)];
const _: [(); 6504] = [(); core::mem::offset_of!(cnss_plat_data, recovery_complete)];
const _: [(); 6536] = [(); core::mem::offset_of!(cnss_plat_data, ctrl_params)];
const _: [(); 6576] = [(); core::mem::offset_of!(cnss_plat_data, cpr_info)];
const _: [(); 6600] = [(); core::mem::offset_of!(cnss_plat_data, antenna)];
const _: [(); 6608] = [(); core::mem::offset_of!(cnss_plat_data, grant)];
const _: [(); 6616] = [(); core::mem::offset_of!(cnss_plat_data, coex_qmi)];
const _: [(); 6880] = [(); core::mem::offset_of!(cnss_plat_data, ims_qmi)];
const _: [(); 7144] = [(); core::mem::offset_of!(cnss_plat_data, txn)];
const _: [(); 7216] = [(); core::mem::offset_of!(cnss_plat_data, recovery_ws)];
const _: [(); 7224] = [(); core::mem::offset_of!(cnss_plat_data, dynamic_feature)];
const _: [(); 7232] = [(); core::mem::offset_of!(cnss_plat_data, get_info_cb_ctx)];
const _: [(); 7240] = [(); core::mem::offset_of!(cnss_plat_data, get_info_cb)];
const _: [(); 7248] = [(); core::mem::offset_of!(cnss_plat_data, get_driver_async_data_ctx)];
const _: [(); 7256] = [(); core::mem::offset_of!(cnss_plat_data, get_driver_async_data_cb)];
const _: [(); 7264] = [(); core::mem::offset_of!(cnss_plat_data, cbc_enabled)];
const _: [(); 7265] = [(); core::mem::offset_of!(cnss_plat_data, use_pm_domain)];
const _: [(); 7266] = [(); core::mem::offset_of!(cnss_plat_data, use_nv_mac)];
const _: [(); 7267] = [(); core::mem::offset_of!(cnss_plat_data, set_wlaon_pwr_ctrl)];
const _: [(); 7268] = [(); core::mem::offset_of!(cnss_plat_data, wlaon_pwr_ctrl_otp_supported)];
const _: [(); 7272] = [(); core::mem::offset_of!(cnss_plat_data, tcs_info)];
const _: [(); 7288] = [(); core::mem::offset_of!(cnss_plat_data, fw_pcie_gen_switch)];
const _: [(); 7289] = [(); core::mem::offset_of!(cnss_plat_data, fw_aux_uc_support)];
const _: [(); 7296] = [(); core::mem::offset_of!(cnss_plat_data, fw_caps)];
const _: [(); 7304] = [(); core::mem::offset_of!(cnss_plat_data, sku_features)];
const _: [(); 7312] = [(); core::mem::offset_of!(cnss_plat_data, pcie_gen_speed)];
const _: [(); 7320] = [(); core::mem::offset_of!(cnss_plat_data, audio_iommu_domain)];
const _: [(); 7328] = [(); core::mem::offset_of!(cnss_plat_data, is_audio_shared_iommu_group)];
const _: [(); 7332] = [(); core::mem::offset_of!(cnss_plat_data, dms)];
const _: [(); 7344] = [(); core::mem::offset_of!(cnss_plat_data, power_up_error)];
const _: [(); 7348] = [(); core::mem::offset_of!(cnss_plat_data, hw_trc_override)];
const _: [(); 7352] = [(); core::mem::offset_of!(cnss_plat_data, charger_mode)];
const _: [(); 7360] = [(); core::mem::offset_of!(cnss_plat_data, mbox_client_data)];
const _: [(); 7416] = [(); core::mem::offset_of!(cnss_plat_data, mbox_chan)];
const _: [(); 7424] = [(); core::mem::offset_of!(cnss_plat_data, qmp)];
const _: [(); 7432] = [(); core::mem::offset_of!(cnss_plat_data, vreg_ol_cpr)];
const _: [(); 7440] = [(); core::mem::offset_of!(cnss_plat_data, vreg_ipa)];
const _: [(); 7448] = [(); core::mem::offset_of!(cnss_plat_data, cx_reg_name)];
const _: [(); 7456] = [(); core::mem::offset_of!(cnss_plat_data, pdc_init_table)];
const _: [(); 7464] = [(); core::mem::offset_of!(cnss_plat_data, vreg_pdc_map)];
const _: [(); 7472] = [(); core::mem::offset_of!(cnss_plat_data, pmu_vreg_map)];
const _: [(); 7480] = [(); core::mem::offset_of!(cnss_plat_data, pdc_init_table_len)];
const _: [(); 7484] = [(); core::mem::offset_of!(cnss_plat_data, vreg_pdc_map_len)];
const _: [(); 7488] = [(); core::mem::offset_of!(cnss_plat_data, pmu_vreg_map_len)];
const _: [(); 7496] = [(); core::mem::offset_of!(cnss_plat_data, pdc_mode_vote_table)];
const _: [(); 7504] = [(); core::mem::offset_of!(cnss_plat_data, pdc_mode_vote_table_len)];
const _: [(); 7508] = [(); core::mem::offset_of!(cnss_plat_data, adsp_pc_enabled)];
const _: [(); 7512] = [(); core::mem::offset_of!(cnss_plat_data, feature_list)];
const _: [(); 7520] = [(); core::mem::offset_of!(cnss_plat_data, dt_type)];
const _: [(); 7528] = [(); core::mem::offset_of!(cnss_plat_data, wifi_kobj)];
const _: [(); 7536] = [(); core::mem::offset_of!(cnss_plat_data, hang_event_data_len)];
const _: [(); 7540] = [(); core::mem::offset_of!(cnss_plat_data, hang_data_addr_offset)];
const _: [(); 7544] = [(); core::mem::offset_of!(cnss_plat_data, hwid_bitmap)];
const _: [(); 7548] = [(); core::mem::offset_of!(cnss_plat_data, num_shadow_regs_v3)];
const _: [(); 7552] = [(); core::mem::offset_of!(cnss_plat_data, sec_peri_feature_disable)];
const _: [(); 7560] = [(); core::mem::offset_of!(cnss_plat_data, dev_node)];
const _: [(); 7568] = [(); core::mem::offset_of!(cnss_plat_data, device_name)];
const _: [(); 7584] = [(); core::mem::offset_of!(cnss_plat_data, plat_idx)];
const _: [(); 7588] = [(); core::mem::offset_of!(cnss_plat_data, enumerate_done)];
const _: [(); 7592] = [(); core::mem::offset_of!(cnss_plat_data, qrtr_node_id)];
const _: [(); 7596] = [(); core::mem::offset_of!(cnss_plat_data, wlfw_service_instance_id)];
const _: [(); 7600] = [(); core::mem::offset_of!(cnss_plat_data, pld_bus_ops_name)];
const _: [(); 7608] = [(); core::mem::offset_of!(cnss_plat_data, on_chip_pmic_devices_count)];
const _: [(); 7616] = [(); core::mem::offset_of!(cnss_plat_data, on_chip_pmic_board_ids)];
const _: [(); 7624] = [(); core::mem::offset_of!(cnss_plat_data, no_bwscale)];
const _: [(); 7625] = [(); core::mem::offset_of!(cnss_plat_data, sleep_clk)];
const _: [(); 7628] = [(); core::mem::offset_of!(cnss_plat_data, serial_id)];
const _: [(); 7636] = [(); core::mem::offset_of!(cnss_plat_data, cpumask_for_rx_intrs)];
const _: [(); 7640] = [(); core::mem::offset_of!(cnss_plat_data, cpumask_for_tx_comp_intrs)];
const _: [(); 7644] = [(); core::mem::offset_of!(cnss_plat_data, napi_ipi_redirect_enable)];
const _: [(); 7645] = [(); core::mem::offset_of!(cnss_plat_data, ipa_shared_cb_enable)];
const _: [(); 7648] = [(); core::mem::offset_of!(cnss_plat_data, cnss_event_work_task)];
const _: [(); 7656] = [(); core::mem::offset_of!(cnss_plat_data, pcie_time_sync_offset)];
const _: [(); 7664] = [(); core::mem::offset_of!(cnss_plat_data, pd_devs)];
const _: [(); 7672] = [(); core::mem::offset_of!(cnss_plat_data, pd_count)];
const _: [(); 7676] = [(); core::mem::offset_of!(cnss_plat_data, pm_suspend_in_progress)];
const _: [(); 7680] = [(); core::mem::offset_of!(cnss_plat_data, pm_notifier)];
const _: [(); 7704] = [(); core::mem::offset_of!(cnss_plat_data, bdfname_dt)];
const _: [(); 7744] = [(); core::mem::offset_of!(cnss_plat_data, board_id_src)];
const _: [(); 7752] = [(); core::mem::offset_of!(cnss_plat_data, xo_trim_conf)];
const _: [(); 7776] = [(); core::mem::offset_of!(cnss_plat_data, xdump_helper)];
const _: [(); 7816] = [(); core::mem::offset_of!(cnss_plat_data, direct_cx_data_pin_mode)];
const _: [(); 7820] = [(); core::mem::offset_of!(cnss_plat_data, direct_cx_host_sol_gpio)];
const _: [(); 7824] = [(); core::mem::offset_of!(cnss_plat_data, host_param)];
const _: [(); 7832] = [(); core::mem::offset_of!(cnss_plat_data, tsf_info)];
const _: [(); 7888] = [(); core::mem::offset_of!(cnss_plat_data, m2_supply_detected)];
const _: [(); 7889] = [(); core::mem::offset_of!(cnss_plat_data, msix_supported)];
const _: [(); 7890] = [(); core::mem::offset_of!(cnss_plat_data, rc_pm_control)];
const _: [(); 7892] = [(); core::mem::offset_of!(cnss_plat_data, cx_mode)];
const _: [(); 7896] = [(); core::mem::offset_of!(cnss_plat_data, pmic_auto_headroom)];
const _: [(); 7900] = [(); core::mem::offset_of!(cnss_plat_data, wake_voltage_drop_adjustment)];
const _: [(); 7904] = [(); core::mem::offset_of!(cnss_plat_data, sleep_voltage_drop_adjustment)];
const _: [(); 7908] = [(); core::mem::offset_of!(cnss_plat_data, pwr_ctrl_mode)];
const _: [(); 7912] = [(); core::mem::offset_of!(cnss_plat_data, bdf_dnld_fail_count)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_daemon_config {
    _pad_0: [u8; 1],
    pub dms_mac_addr_supported: u8, // offset=1
    _pad_1: [u8; 6],
}
unsafe impl Sync for cnss_plat_ipc_daemon_config {}
const _: [(); 8] = [(); core::mem::size_of::<cnss_plat_ipc_daemon_config>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_plat_ipc_daemon_config>()];
const _: [(); 1] = [(); core::mem::offset_of!(cnss_plat_ipc_daemon_config, dms_mac_addr_supported)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_platform_cap {
    pub cap_flag: u32, // offset=0
}
unsafe impl Sync for cnss_platform_cap {}
const _: [(); 4] = [(); core::mem::size_of::<cnss_platform_cap>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_platform_cap>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_platform_cap, cap_flag)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_pm_stats {
    pub runtime_get: atomic_t, // offset=0
    pub runtime_put: atomic_t, // offset=4
    pub runtime_get_id: [atomic_t; 2], // offset=8
    pub runtime_put_id: [atomic_t; 2], // offset=16
    pub runtime_get_timestamp_id: [u64; 2], // offset=24
    pub runtime_put_timestamp_id: [u64; 2], // offset=40
}
unsafe impl Sync for cnss_pm_stats {}
const _: [(); 56] = [(); core::mem::size_of::<cnss_pm_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_pm_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_pm_stats, runtime_get)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_pm_stats, runtime_put)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_pm_stats, runtime_get_id)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_pm_stats, runtime_put_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_pm_stats, runtime_get_timestamp_id)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_pm_stats, runtime_put_timestamp_id)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_print_optimize {
    pub msi_log_chk: [i32; 4], // offset=0
    pub msi_addr_chk: i32, // offset=16
}
unsafe impl Sync for cnss_print_optimize {}
const _: [(); 20] = [(); core::mem::size_of::<cnss_print_optimize>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_print_optimize>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_print_optimize, msi_log_chk)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_print_optimize, msi_addr_chk)];

// module-local | clang sizeof=872 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_qmi_event_fw_mem_file_save_data {
    pub total_size: u32, // offset=0
    pub mem_seg_len: u32, // offset=4
    pub mem_type: i32, // offset=8
    _pad_0: [u8; 4],
    pub mem_seg: [cnss_mem_seg; 52], // offset=16
    pub file_name: [u8; 17], // offset=848
    _pad_1: [u8; 7],
}
unsafe impl Sync for cnss_qmi_event_fw_mem_file_save_data {}
const _: [(); 872] = [(); core::mem::size_of::<cnss_qmi_event_fw_mem_file_save_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_qmi_event_fw_mem_file_save_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_qmi_event_fw_mem_file_save_data, total_size)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_qmi_event_fw_mem_file_save_data, mem_seg_len)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_qmi_event_fw_mem_file_save_data, mem_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_qmi_event_fw_mem_file_save_data, mem_seg)];
const _: [(); 848] = [(); core::mem::offset_of!(cnss_qmi_event_fw_mem_file_save_data, file_name)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_qmi_event_server_arrive_data {
    pub node: u32, // offset=0
    pub port: u32, // offset=4
}
unsafe impl Sync for cnss_qmi_event_server_arrive_data {}
const _: [(); 8] = [(); core::mem::size_of::<cnss_qmi_event_server_arrive_data>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_qmi_event_server_arrive_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_qmi_event_server_arrive_data, node)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_qmi_event_server_arrive_data, port)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_ramdump_info {
    pub ramdump_dev: *mut core::ffi::c_void, // offset=0
    pub ramdump_size: u64, // offset=8
    pub ramdump_va: *mut core::ffi::c_void, // offset=16
    pub ramdump_pa: u64, // offset=24
    pub dump_data: msm_dump_data, // offset=32
}
unsafe impl Sync for cnss_ramdump_info {}
const _: [(); 96] = [(); core::mem::size_of::<cnss_ramdump_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_ramdump_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_ramdump_info, ramdump_dev)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_ramdump_info, ramdump_size)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_ramdump_info, ramdump_va)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_ramdump_info, ramdump_pa)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_ramdump_info, dump_data)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_ramdump_info_v2 {
    pub ramdump_dev: *mut core::ffi::c_void, // offset=0
    pub ramdump_size: u64, // offset=8
    pub dump_data_vaddr: *mut core::ffi::c_void, // offset=16
    pub dump_data_valid: u8, // offset=24
    _pad_0: [u8; 7],
    pub dump_data: cnss_dump_data, // offset=32
}
unsafe impl Sync for cnss_ramdump_info_v2 {}
const _: [(); 88] = [(); core::mem::size_of::<cnss_ramdump_info_v2>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_ramdump_info_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_ramdump_info_v2, ramdump_dev)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_ramdump_info_v2, ramdump_size)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_ramdump_info_v2, dump_data_vaddr)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_ramdump_info_v2, dump_data_valid)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_ramdump_info_v2, dump_data)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_recovery_data {
    pub reason: u32, // offset=0
}
unsafe impl Sync for cnss_recovery_data {}
const _: [(); 4] = [(); core::mem::size_of::<cnss_recovery_data>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_recovery_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_recovery_data, reason)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_rri_over_ddr_cfg {
    pub base_addr_low: u32, // offset=0
    pub base_addr_high: u32, // offset=4
}
unsafe impl Sync for cnss_rri_over_ddr_cfg {}
const _: [(); 8] = [(); core::mem::size_of::<cnss_rri_over_ddr_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_rri_over_ddr_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_rri_over_ddr_cfg, base_addr_low)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_rri_over_ddr_cfg, base_addr_high)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct cnss_shadow_reg_cfg {
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_shadow_reg_cfg {}
const _: [(); 4] = [(); core::mem::size_of::<cnss_shadow_reg_cfg>()];
const _: [(); 2] = [(); core::mem::align_of::<cnss_shadow_reg_cfg>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct cnss_shadow_reg_v2_cfg {
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_shadow_reg_v2_cfg {}
const _: [(); 4] = [(); core::mem::size_of::<cnss_shadow_reg_v2_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_shadow_reg_v2_cfg>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct cnss_shadow_reg_v3_cfg {
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_shadow_reg_v3_cfg {}
const _: [(); 4] = [(); core::mem::size_of::<cnss_shadow_reg_v3_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_shadow_reg_v3_cfg>()];

// kernel-abi | clang sizeof=288 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_soc_info {
    pub va: *mut core::ffi::c_void, // offset=0
    pub pa: u64, // offset=8
    pub chip_id: u32, // offset=16
    pub chip_family: u32, // offset=20
    pub board_id: u32, // offset=24
    pub soc_id: u32, // offset=28
    pub fw_version: u32, // offset=32
    pub fw_build_timestamp: [u8; 33], // offset=36
    _pad_0: [u8; 3],
    pub device_version: cnss_device_version, // offset=72
    pub dev_mem_info: [cnss_dev_mem_info; 4], // offset=88
    pub fw_build_id: [u8; 129], // offset=152
    _pad_1: [u8; 7],
}
unsafe impl Sync for cnss_soc_info {}
const _: [(); 288] = [(); core::mem::size_of::<cnss_soc_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_soc_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_soc_info, va)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_soc_info, pa)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_soc_info, chip_id)];
const _: [(); 20] = [(); core::mem::offset_of!(cnss_soc_info, chip_family)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_soc_info, board_id)];
const _: [(); 28] = [(); core::mem::offset_of!(cnss_soc_info, soc_id)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_soc_info, fw_version)];
const _: [(); 36] = [(); core::mem::offset_of!(cnss_soc_info, fw_build_timestamp)];
const _: [(); 72] = [(); core::mem::offset_of!(cnss_soc_info, device_version)];
const _: [(); 88] = [(); core::mem::offset_of!(cnss_soc_info, dev_mem_info)];
const _: [(); 152] = [(); core::mem::offset_of!(cnss_soc_info, fw_build_id)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_sol_gpio {
    pub dev_sol_gpio: i32, // offset=0
    pub dev_sol_irq: i32, // offset=4
    pub dev_sol_counter: u32, // offset=8
    pub host_sol_gpio: i32, // offset=12
}
unsafe impl Sync for cnss_sol_gpio {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_sol_gpio>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_sol_gpio>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_sol_gpio, dev_sol_gpio)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_sol_gpio, dev_sol_irq)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_sol_gpio, dev_sol_counter)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_sol_gpio, host_sol_gpio)];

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

// module-local | clang sizeof=80 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_sw_reset_reg_params {
    pub pcie_txvecdb: u32, // offset=0
    pub pcie_txvecstatus: u32, // offset=4
    pub pcie_rxvecdb: u32, // offset=8
    pub pcie_rxvecstatus: u32, // offset=12
    pub pcie_parf_ltssm: u32, // offset=16
    pub ltssm_value: u32, // offset=20
    pub gcc_pcie_hot_rst: u32, // offset=24
    pub gcc_pcie_hot_rst_val: u32, // offset=28
    pub pcie_int_all_clear: u32, // offset=32
    pub pcie_int_clear_all: u32, // offset=36
    pub wlaon_qfprom_pwr_ctrl_reg: u32, // offset=40
    pub qfprom_pwr_ctrl_vdd4blow_mask: u32, // offset=44
    pub wlaon_warm_sw_entry: u32, // offset=48
    pub wlaon_soc_reset_cause_reg: u32, // offset=52
    pub pcie_q6_cookie_addr: u32, // offset=56
    pub pcie_soc_global_reset: u32, // offset=60
    pub pcie_soc_global_reset_v: u32, // offset=64
    pub mhistatus: u32, // offset=68
    pub mhictrl: u32, // offset=72
    pub mhictrl_reset_mask: u32, // offset=76
}
unsafe impl Sync for cnss_sw_reset_reg_params {}
const _: [(); 80] = [(); core::mem::size_of::<cnss_sw_reset_reg_params>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_sw_reset_reg_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, pcie_txvecdb)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, pcie_txvecstatus)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, pcie_rxvecdb)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, pcie_rxvecstatus)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, pcie_parf_ltssm)];
const _: [(); 20] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, ltssm_value)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, gcc_pcie_hot_rst)];
const _: [(); 28] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, gcc_pcie_hot_rst_val)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, pcie_int_all_clear)];
const _: [(); 36] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, pcie_int_clear_all)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, wlaon_qfprom_pwr_ctrl_reg)];
const _: [(); 44] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, qfprom_pwr_ctrl_vdd4blow_mask)];
const _: [(); 48] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, wlaon_warm_sw_entry)];
const _: [(); 52] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, wlaon_soc_reset_cause_reg)];
const _: [(); 56] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, pcie_q6_cookie_addr)];
const _: [(); 60] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, pcie_soc_global_reset)];
const _: [(); 64] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, pcie_soc_global_reset_v)];
const _: [(); 68] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, mhistatus)];
const _: [(); 72] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, mhictrl)];
const _: [(); 76] = [(); core::mem::offset_of!(cnss_sw_reset_reg_params, mhictrl_reset_mask)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_tcs_info {
    pub cmd_base_addr: u64, // offset=0
    pub cmd_base_addr_io: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for cnss_tcs_info {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_tcs_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_tcs_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_tcs_info, cmd_base_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_tcs_info, cmd_base_addr_io)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_thermal_cdev {
    pub tcdev_list: list_head, // offset=0
    pub tcdev_id: i32, // offset=16
    _pad_0: [u8; 4],
    pub curr_thermal_state: u64, // offset=24
    pub max_thermal_state: u64, // offset=32
    pub dev_node: *mut device_node, // offset=40
    pub tcdev: *mut thermal_cooling_device, // offset=48
}
unsafe impl Sync for cnss_thermal_cdev {}
const _: [(); 56] = [(); core::mem::size_of::<cnss_thermal_cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_thermal_cdev>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_thermal_cdev, tcdev_list)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_thermal_cdev, tcdev_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_thermal_cdev, curr_thermal_state)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_thermal_cdev, max_thermal_state)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_thermal_cdev, dev_node)];
const _: [(); 48] = [(); core::mem::offset_of!(cnss_thermal_cdev, tcdev)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_uevent_data {
    pub status: u32, // offset=0
    _pad_0: [u8; 4],
    pub data: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for cnss_uevent_data {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_uevent_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_uevent_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_uevent_data, status)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_uevent_data, data)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_vreg_cfg {
    pub name: *const u8, // offset=0
    pub min_uv: u32, // offset=8
    pub max_uv: u32, // offset=12
    pub load_ua: u32, // offset=16
    pub delay_us: u32, // offset=20
    pub need_unvote: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_vreg_cfg {}
const _: [(); 32] = [(); core::mem::size_of::<cnss_vreg_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_vreg_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_vreg_cfg, name)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_vreg_cfg, min_uv)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_vreg_cfg, max_uv)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_vreg_cfg, load_ua)];
const _: [(); 20] = [(); core::mem::offset_of!(cnss_vreg_cfg, delay_us)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_vreg_cfg, need_unvote)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_vreg_info {
    pub list: list_head, // offset=0
    pub reg: *mut regulator, // offset=16
    pub cfg: cnss_vreg_cfg, // offset=24
    pub enabled: u32, // offset=56
    _pad_0: [u8; 4],
}
unsafe impl Sync for cnss_vreg_info {}
const _: [(); 64] = [(); core::mem::size_of::<cnss_vreg_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_vreg_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_vreg_info, list)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_vreg_info, reg)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_vreg_info, cfg)];
const _: [(); 56] = [(); core::mem::offset_of!(cnss_vreg_info, enabled)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_wfc_cfg {
    pub mode: u32, // offset=0
}
unsafe impl Sync for cnss_wfc_cfg {}
const _: [(); 4] = [(); core::mem::size_of::<cnss_wfc_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_wfc_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_wfc_cfg, mode)];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_wlan_driver {
    _pad_0: [u8; 8],
    pub probe: Option<unsafe extern "C" fn(*mut pci_dev, *const pci_device_id) -> i32>, // offset=8
    pub remove: Option<unsafe extern "C" fn(*mut pci_dev)>, // offset=16
    pub idle_restart: Option<unsafe extern "C" fn(*mut pci_dev, *const pci_device_id) -> i32>, // offset=24
    pub idle_shutdown: Option<unsafe extern "C" fn(*mut pci_dev) -> i32>, // offset=32
    pub reinit: Option<unsafe extern "C" fn(*mut pci_dev, *const pci_device_id) -> i32>, // offset=40
    pub shutdown: Option<unsafe extern "C" fn(*mut pci_dev)>, // offset=48
    pub crash_shutdown: Option<unsafe extern "C" fn(*mut pci_dev)>, // offset=56
    pub suspend: Option<unsafe extern "C" fn(*mut pci_dev, pm_message) -> i32>, // offset=64
    pub resume: Option<unsafe extern "C" fn(*mut pci_dev) -> i32>, // offset=72
    pub suspend_noirq: Option<unsafe extern "C" fn(*mut pci_dev) -> i32>, // offset=80
    pub resume_noirq: Option<unsafe extern "C" fn(*mut pci_dev) -> i32>, // offset=88
    pub modem_status: Option<unsafe extern "C" fn(*mut pci_dev, i32)>, // offset=96
    pub update_status: Option<unsafe extern "C" fn(*mut pci_dev, u32)>, // offset=104
    pub update_event: Option<unsafe extern "C" fn(*mut pci_dev, *mut cnss_uevent_data) -> i32>, // offset=112
    pub runtime_ops: *mut cnss_wlan_runtime_ops, // offset=120
    pub id_table: *const pci_device_id, // offset=128
    pub chip_version: u32, // offset=136
    _pad_1: [u8; 4],
    pub get_driver_mode: Option<unsafe extern "C" fn() -> u32>, // offset=144
    pub collect_driver_dump: Option<unsafe extern "C" fn(*mut pci_dev, *mut cnss_ssr_driver_dump_entry, *mut u64) -> i32>, // offset=152
    pub set_therm_cdev_state: Option<unsafe extern "C" fn(*mut pci_dev, u64, i32) -> i32>, // offset=160
}
unsafe impl Sync for cnss_wlan_driver {}
const _: [(); 168] = [(); core::mem::size_of::<cnss_wlan_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_wlan_driver>()];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_wlan_driver, probe)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_wlan_driver, remove)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_wlan_driver, idle_restart)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_wlan_driver, idle_shutdown)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_wlan_driver, reinit)];
const _: [(); 48] = [(); core::mem::offset_of!(cnss_wlan_driver, shutdown)];
const _: [(); 56] = [(); core::mem::offset_of!(cnss_wlan_driver, crash_shutdown)];
const _: [(); 64] = [(); core::mem::offset_of!(cnss_wlan_driver, suspend)];
const _: [(); 72] = [(); core::mem::offset_of!(cnss_wlan_driver, resume)];
const _: [(); 80] = [(); core::mem::offset_of!(cnss_wlan_driver, suspend_noirq)];
const _: [(); 88] = [(); core::mem::offset_of!(cnss_wlan_driver, resume_noirq)];
const _: [(); 96] = [(); core::mem::offset_of!(cnss_wlan_driver, modem_status)];
const _: [(); 104] = [(); core::mem::offset_of!(cnss_wlan_driver, update_status)];
const _: [(); 112] = [(); core::mem::offset_of!(cnss_wlan_driver, update_event)];
const _: [(); 120] = [(); core::mem::offset_of!(cnss_wlan_driver, runtime_ops)];
const _: [(); 128] = [(); core::mem::offset_of!(cnss_wlan_driver, id_table)];
const _: [(); 136] = [(); core::mem::offset_of!(cnss_wlan_driver, chip_version)];
const _: [(); 144] = [(); core::mem::offset_of!(cnss_wlan_driver, get_driver_mode)];
const _: [(); 152] = [(); core::mem::offset_of!(cnss_wlan_driver, collect_driver_dump)];
const _: [(); 160] = [(); core::mem::offset_of!(cnss_wlan_driver, set_therm_cdev_state)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_wlan_enable_cfg {
    pub num_ce_tgt_cfg: u32, // offset=0
    _pad_0: [u8; 4],
    pub ce_tgt_cfg: *mut cnss_ce_tgt_pipe_cfg, // offset=8
    pub num_ce_svc_pipe_cfg: u32, // offset=16
    _pad_1: [u8; 4],
    pub ce_svc_cfg: *mut cnss_ce_svc_pipe_cfg, // offset=24
    pub num_shadow_reg_cfg: u32, // offset=32
    _pad_2: [u8; 4],
    pub shadow_reg_cfg: *mut cnss_shadow_reg_cfg, // offset=40
    pub num_shadow_reg_v2_cfg: u32, // offset=48
    _pad_3: [u8; 4],
    pub shadow_reg_v2_cfg: *mut cnss_shadow_reg_v2_cfg, // offset=56
    pub rri_over_ddr_cfg_valid: bool, // offset=64
    _pad_4: [u8; 3],
    pub rri_over_ddr_cfg: cnss_rri_over_ddr_cfg, // offset=68
    pub num_shadow_reg_v3_cfg: u32, // offset=76
    pub shadow_reg_v3_cfg: *mut cnss_shadow_reg_v3_cfg, // offset=80
    pub send_msi_ce: bool, // offset=88
    _pad_5: [u8; 7],
}
unsafe impl Sync for cnss_wlan_enable_cfg {}
const _: [(); 96] = [(); core::mem::size_of::<cnss_wlan_enable_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_wlan_enable_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, num_ce_tgt_cfg)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, ce_tgt_cfg)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, num_ce_svc_pipe_cfg)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, ce_svc_cfg)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, num_shadow_reg_cfg)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, shadow_reg_cfg)];
const _: [(); 48] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, num_shadow_reg_v2_cfg)];
const _: [(); 56] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, shadow_reg_v2_cfg)];
const _: [(); 64] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, rri_over_ddr_cfg_valid)];
const _: [(); 68] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, rri_over_ddr_cfg)];
const _: [(); 76] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, num_shadow_reg_v3_cfg)];
const _: [(); 80] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, shadow_reg_v3_cfg)];
const _: [(); 88] = [(); core::mem::offset_of!(cnss_wlan_enable_cfg, send_msi_ce)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_wlan_host_param {
    pub chip_name: *const u8, // offset=0
}
unsafe impl Sync for cnss_wlan_host_param {}
const _: [(); 8] = [(); core::mem::size_of::<cnss_wlan_host_param>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_wlan_host_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_wlan_host_param, chip_name)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_wlan_runtime_ops {
    pub runtime_suspend: Option<unsafe extern "C" fn(*mut pci_dev) -> i32>, // offset=0
    pub runtime_resume: Option<unsafe extern "C" fn(*mut pci_dev) -> i32>, // offset=8
}
unsafe impl Sync for cnss_wlan_runtime_ops {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_wlan_runtime_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_wlan_runtime_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_wlan_runtime_ops, runtime_suspend)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_wlan_runtime_ops, runtime_resume)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_wlan_tsf_info {
    pub wlan_tsf_gpio: i32, // offset=0
    pub irq_num: i32, // offset=4
    pub context: *mut core::ffi::c_void, // offset=8
    pub host_time_us: u64, // offset=16
    pub wlan_tsf_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64)>, // offset=24
    pub irq_ts_info: cnss_irq_ts_info, // offset=32
}
unsafe impl Sync for cnss_wlan_tsf_info {}
const _: [(); 56] = [(); core::mem::size_of::<cnss_wlan_tsf_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_wlan_tsf_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_wlan_tsf_info, wlan_tsf_gpio)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_wlan_tsf_info, irq_num)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_wlan_tsf_info, context)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_wlan_tsf_info, host_time_us)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_wlan_tsf_info, wlan_tsf_handler)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_wlan_tsf_info, irq_ts_info)];

// module-local | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_xdump_cap {
    _pad_0: [u8; 1],
}
unsafe impl Sync for cnss_xdump_cap {}
impl cnss_xdump_cap {
    #[inline(always)]
    pub const unsafe fn __bf_get_bt_over_wl(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_bt_over_wl(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_indicated(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_indicated(this: *mut Self, __val: u8) {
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
    pub const unsafe fn __bf_get_wl_over_bt(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_wl_over_bt(this: *mut Self, __val: u8) {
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
}
const _: [(); 1] = [(); core::mem::size_of::<cnss_xdump_cap>()];
const _: [(); 1] = [(); core::mem::align_of::<cnss_xdump_cap>()];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_xdump_helper {
    pub user_cap: cnss_xdump_cap, // offset=0
    pub wl_cap: cnss_xdump_cap, // offset=1
    pub bt_cap: cnss_xdump_cap, // offset=2
    pub wl_over_bt_enabled: u8, // offset=3
    pub bt_over_wlan_enabled: u8, // offset=4
    pub dumping_wl_over_bt: u8, // offset=5
    pub dumping_bt_over_wl: u8, // offset=6
    _pad_0: [u8; 1],
    pub wl_over_bt_complete: completion, // offset=8
}
unsafe impl Sync for cnss_xdump_helper {}
const _: [(); 40] = [(); core::mem::size_of::<cnss_xdump_helper>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_xdump_helper>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_xdump_helper, user_cap)];
const _: [(); 1] = [(); core::mem::offset_of!(cnss_xdump_helper, wl_cap)];
const _: [(); 2] = [(); core::mem::offset_of!(cnss_xdump_helper, bt_cap)];
const _: [(); 3] = [(); core::mem::offset_of!(cnss_xdump_helper, wl_over_bt_enabled)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_xdump_helper, bt_over_wlan_enabled)];
const _: [(); 5] = [(); core::mem::offset_of!(cnss_xdump_helper, dumping_wl_over_bt)];
const _: [(); 6] = [(); core::mem::offset_of!(cnss_xdump_helper, dumping_bt_over_wl)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_xdump_helper, wl_over_bt_complete)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_xo_trim_config {
    pub xo_calib_reg: *mut nvmem_cell, // offset=0
    pub wcal_pbs: *mut regulator, // offset=8
    pub trim_val: u8, // offset=16
    _pad_0: [u8; 7],
}
unsafe impl Sync for cnss_xo_trim_config {}
const _: [(); 24] = [(); core::mem::size_of::<cnss_xo_trim_config>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_xo_trim_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_xo_trim_config, xo_calib_reg)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_xo_trim_config, wcal_pbs)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_xo_trim_config, trim_val)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coex_antenna_switch_to_mdm_req_msg_v01 {
    pub antenna: u64, // offset=0
}
unsafe impl Sync for coex_antenna_switch_to_mdm_req_msg_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<coex_antenna_switch_to_mdm_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<coex_antenna_switch_to_mdm_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(coex_antenna_switch_to_mdm_req_msg_v01, antenna)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coex_antenna_switch_to_mdm_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for coex_antenna_switch_to_mdm_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<coex_antenna_switch_to_mdm_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<coex_antenna_switch_to_mdm_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(coex_antenna_switch_to_mdm_resp_msg_v01, resp)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coex_antenna_switch_to_wlan_req_msg_v01 {
    pub antenna: u64, // offset=0
}
unsafe impl Sync for coex_antenna_switch_to_wlan_req_msg_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<coex_antenna_switch_to_wlan_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<coex_antenna_switch_to_wlan_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(coex_antenna_switch_to_wlan_req_msg_v01, antenna)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coex_antenna_switch_to_wlan_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub grant_valid: u8, // offset=4
    _pad_0: [u8; 3],
    pub grant: u64, // offset=8
}
unsafe impl Sync for coex_antenna_switch_to_wlan_resp_msg_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<coex_antenna_switch_to_wlan_resp_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<coex_antenna_switch_to_wlan_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(coex_antenna_switch_to_wlan_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(coex_antenna_switch_to_wlan_resp_msg_v01, grant_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(coex_antenna_switch_to_wlan_resp_msg_v01, grant)];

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

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cpumask {
    _pad_0: [u8; 8],
}
unsafe impl Sync for cpumask {}
const _: [(); 8] = [(); core::mem::size_of::<cpumask>()];
const _: [(); 8] = [(); core::mem::align_of::<cpumask>()];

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

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_domain {
    pub ops: dev_pm_ops, // offset=0
    _pad_0: [u8; 48],
}
unsafe impl Sync for dev_pm_domain {}
const _: [(); 232] = [(); core::mem::size_of::<dev_pm_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_domain>()];
const _: [(); 0] = [(); core::mem::offset_of!(dev_pm_domain, ops)];

// kernel-abi | clang sizeof=336 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dev_pm_info {
    _pad_0: [u8; 232],
    pub usage_count: atomic_t, // offset=232
    _pad_1: [u8; 16],
    pub runtime_status: i32, // offset=252
    _pad_2: [u8; 80],
}
unsafe impl Sync for dev_pm_info {}
const _: [(); 336] = [(); core::mem::size_of::<dev_pm_info>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_info>()];
const _: [(); 232] = [(); core::mem::offset_of!(dev_pm_info, usage_count)];
const _: [(); 252] = [(); core::mem::offset_of!(dev_pm_info, runtime_status)];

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
    pub suspend_late: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=64
    pub resume_early: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=72
    pub freeze_late: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=80
    pub thaw_early: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=88
    pub poweroff_late: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=96
    pub restore_early: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=104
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
const _: [(); 64] = [(); core::mem::offset_of!(dev_pm_ops, suspend_late)];
const _: [(); 72] = [(); core::mem::offset_of!(dev_pm_ops, resume_early)];
const _: [(); 80] = [(); core::mem::offset_of!(dev_pm_ops, freeze_late)];
const _: [(); 88] = [(); core::mem::offset_of!(dev_pm_ops, thaw_early)];
const _: [(); 96] = [(); core::mem::offset_of!(dev_pm_ops, poweroff_late)];
const _: [(); 104] = [(); core::mem::offset_of!(dev_pm_ops, restore_early)];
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
    _pad_0: [u8; 32],
    pub bus: *const bus_type, // offset=96
    _pad_1: [u8; 120],
    pub power: dev_pm_info, // offset=224
    pub pm_domain: *mut dev_pm_domain, // offset=560
    _pad_2: [u8; 104],
    pub cma_area: *mut cma, // offset=672
    _pad_3: [u8; 32],
    pub of_node: *mut device_node, // offset=712
    _pad_4: [u8; 56],
    pub release: Option<unsafe extern "C" fn(*mut device)>, // offset=776
    _pad_5: [u8; 40],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
const _: [(); 96] = [(); core::mem::offset_of!(device, bus)];
const _: [(); 224] = [(); core::mem::offset_of!(device, power)];
const _: [(); 560] = [(); core::mem::offset_of!(device, pm_domain)];
const _: [(); 672] = [(); core::mem::offset_of!(device, cma_area)];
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

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 96],
    pub parent: *mut device_node, // offset=104
    _pad_1: [u8; 96],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_node, name)];
const _: [(); 104] = [(); core::mem::offset_of!(device_node, parent)];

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

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_info {
    pub file_offset: *mut u8, // offset=0
    pub file_size: u32, // offset=8
    pub seg_idx: u32, // offset=12
    pub rem_seg_len: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for file_info {}
const _: [(); 24] = [(); core::mem::size_of::<file_info>()];
const _: [(); 8] = [(); core::mem::align_of::<file_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_info, file_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(file_info, file_size)];
const _: [(); 12] = [(); core::mem::offset_of!(file_info, seg_idx)];
const _: [(); 16] = [(); core::mem::offset_of!(file_info, rem_seg_len)];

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
    _pad_0: [u8; 5],
    pub n_ops: u8, // offset=29
    _pad_1: [u8; 2],
    pub n_mcgrps: u8, // offset=32
    _pad_2: [u8; 47],
    pub ops: *const genl_ops, // offset=80
    _pad_3: [u8; 16],
    pub mcgrps: *const genl_multicast_group, // offset=104
    pub module: *mut module, // offset=112
    _pad_4: [u8; 24],
    pub id: i32, // offset=144
    _pad_5: [u8; 12],
}
unsafe impl Sync for genl_family {}
const _: [(); 160] = [(); core::mem::size_of::<genl_family>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_family>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_family, hdrsize)];
const _: [(); 4] = [(); core::mem::offset_of!(genl_family, name)];
const _: [(); 20] = [(); core::mem::offset_of!(genl_family, version)];
const _: [(); 29] = [(); core::mem::offset_of!(genl_family, n_ops)];
const _: [(); 32] = [(); core::mem::offset_of!(genl_family, n_mcgrps)];
const _: [(); 80] = [(); core::mem::offset_of!(genl_family, ops)];
const _: [(); 104] = [(); core::mem::offset_of!(genl_family, mcgrps)];
const _: [(); 112] = [(); core::mem::offset_of!(genl_family, module)];
const _: [(); 144] = [(); core::mem::offset_of!(genl_family, id)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct genl_info {
    _pad_0: [u8; 32],
    pub attrs: *mut *mut nlattr, // offset=32
    _pad_1: [u8; 64],
}
unsafe impl Sync for genl_info {}
const _: [(); 104] = [(); core::mem::size_of::<genl_info>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_info>()];
const _: [(); 32] = [(); core::mem::offset_of!(genl_info, attrs)];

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
    _pad_0: [u8; 24],
    pub policy: *const nla_policy, // offset=32
    pub maxattr: u32, // offset=40
    pub cmd: u8, // offset=44
    _pad_1: [u8; 3],
}
unsafe impl Sync for genl_ops {}
const _: [(); 48] = [(); core::mem::size_of::<genl_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<genl_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(genl_ops, doit)];
const _: [(); 32] = [(); core::mem::offset_of!(genl_ops, policy)];
const _: [(); 40] = [(); core::mem::offset_of!(genl_ops, maxattr)];
const _: [(); 44] = [(); core::mem::offset_of!(genl_ops, cmd)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpio_desc { _opaque: [u8; 0] }
unsafe impl Sync for gpio_desc {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icc_path { _opaque: [u8; 0] }
unsafe impl Sync for icc_path {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct image_info {
    pub mhi_buf: *mut mhi_buf, // offset=0
    _pad_0: [u8; 8],
    pub entries: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for image_info {}
const _: [(); 24] = [(); core::mem::size_of::<image_info>()];
const _: [(); 8] = [(); core::mem::align_of::<image_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(image_info, mhi_buf)];
const _: [(); 16] = [(); core::mem::offset_of!(image_info, entries)];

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

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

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

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct md_region {
    pub name: [u8; 13], // offset=0
    _pad_0: [u8; 3],
    pub id: u32, // offset=16
    _pad_1: [u8; 4],
    pub virt_addr: u64, // offset=24
    pub phys_addr: u64, // offset=32
    pub size: u64, // offset=40
}
unsafe impl Sync for md_region {}
const _: [(); 48] = [(); core::mem::size_of::<md_region>()];
const _: [(); 8] = [(); core::mem::align_of::<md_region>()];
const _: [(); 0] = [(); core::mem::offset_of!(md_region, name)];
const _: [(); 16] = [(); core::mem::offset_of!(md_region, id)];
const _: [(); 24] = [(); core::mem::offset_of!(md_region, virt_addr)];
const _: [(); 32] = [(); core::mem::offset_of!(md_region, phys_addr)];
const _: [(); 40] = [(); core::mem::offset_of!(md_region, size)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mhi_buf {
    pub buf: *mut core::ffi::c_void, // offset=0
    _pad_0: [u8; 8],
    pub dma_addr: u64, // offset=16
    pub len: u64, // offset=24
}
unsafe impl Sync for mhi_buf {}
const _: [(); 32] = [(); core::mem::size_of::<mhi_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<mhi_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(mhi_buf, buf)];
const _: [(); 16] = [(); core::mem::offset_of!(mhi_buf, dma_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(mhi_buf, len)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mhi_channel_config {
    pub name: *mut u8, // offset=0
    pub num: u32, // offset=8
    pub num_elements: u32, // offset=12
    _pad_0: [u8; 4],
    pub event_ring: u32, // offset=20
    pub dir: u32, // offset=24
    _pad_1: [u8; 4],
    pub ee_mask: u32, // offset=32
    pub pollcfg: u32, // offset=36
    pub doorbell: u32, // offset=40
    pub lpm_notify: bool, // offset=44
    pub offload_channel: bool, // offset=45
    pub doorbell_mode_switch: bool, // offset=46
    _pad_2: [u8; 9],
}
unsafe impl Sync for mhi_channel_config {}
const _: [(); 56] = [(); core::mem::size_of::<mhi_channel_config>()];
const _: [(); 8] = [(); core::mem::align_of::<mhi_channel_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(mhi_channel_config, name)];
const _: [(); 8] = [(); core::mem::offset_of!(mhi_channel_config, num)];
const _: [(); 12] = [(); core::mem::offset_of!(mhi_channel_config, num_elements)];
const _: [(); 20] = [(); core::mem::offset_of!(mhi_channel_config, event_ring)];
const _: [(); 24] = [(); core::mem::offset_of!(mhi_channel_config, dir)];
const _: [(); 32] = [(); core::mem::offset_of!(mhi_channel_config, ee_mask)];
const _: [(); 36] = [(); core::mem::offset_of!(mhi_channel_config, pollcfg)];
const _: [(); 40] = [(); core::mem::offset_of!(mhi_channel_config, doorbell)];
const _: [(); 44] = [(); core::mem::offset_of!(mhi_channel_config, lpm_notify)];
const _: [(); 45] = [(); core::mem::offset_of!(mhi_channel_config, offload_channel)];
const _: [(); 46] = [(); core::mem::offset_of!(mhi_channel_config, doorbell_mode_switch)];

// kernel-abi | clang sizeof=624 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mhi_controller {
    _pad_0: [u8; 8],
    pub cntrl_dev: *mut device, // offset=8
    pub mhi_dev: *mut mhi_device, // offset=16
    _pad_1: [u8; 8],
    pub regs: *mut core::ffi::c_void, // offset=32
    _pad_2: [u8; 32],
    pub iova_start: u64, // offset=72
    pub iova_stop: u64, // offset=80
    pub fw_image: *const u8, // offset=88
    _pad_3: [u8; 24],
    pub rddm_size: u64, // offset=120
    pub sbl_size: u64, // offset=128
    pub seg_len: u64, // offset=136
    pub reg_len: u64, // offset=144
    pub fbc_image: *mut image_info, // offset=152
    pub rddm_image: *mut image_info, // offset=160
    pub tme_supported_image: bool, // offset=168
    _pad_4: [u8; 31],
    pub irq: *mut i32, // offset=200
    _pad_5: [u8; 16],
    pub nr_irqs: u32, // offset=224
    _pad_6: [u8; 44],
    pub pm_mutex: mutex, // offset=272
    _pad_7: [u8; 8],
    pub timeout_ms: u32, // offset=304
    _pad_8: [u8; 20],
    pub dev_state: u32, // offset=328
    _pad_9: [u8; 132],
    pub status_cb: Option<unsafe extern "C" fn(*mut mhi_controller, u32)>, // offset=464
    _pad_10: [u8; 24],
    pub runtime_get: Option<unsafe extern "C" fn(*mut mhi_controller) -> i32>, // offset=496
    pub runtime_get_sync: Option<unsafe extern "C" fn(*mut mhi_controller) -> i32>, // offset=504
    pub runtime_put: Option<unsafe extern "C" fn(*mut mhi_controller)>, // offset=512
    pub runtime_put_autosuspend: Option<unsafe extern "C" fn(*mut mhi_controller) -> i32>, // offset=520
    _pad_11: [u8; 24],
    pub read_reg: Option<unsafe extern "C" fn(*mut mhi_controller, *mut core::ffi::c_void, *mut u32) -> i32>, // offset=552
    pub write_reg: Option<unsafe extern "C" fn(*mut mhi_controller, *mut core::ffi::c_void, u32)>, // offset=560
    _pad_12: [u8; 28],
    pub img_pre_alloc: bool, // offset=596
    _pad_13: [u8; 1],
    pub fbc_download: bool, // offset=598
    _pad_14: [u8; 9],
    pub irq_flags: u64, // offset=608
    _pad_15: [u8; 8],
}
unsafe impl Sync for mhi_controller {}
const _: [(); 624] = [(); core::mem::size_of::<mhi_controller>()];
const _: [(); 8] = [(); core::mem::align_of::<mhi_controller>()];
const _: [(); 8] = [(); core::mem::offset_of!(mhi_controller, cntrl_dev)];
const _: [(); 16] = [(); core::mem::offset_of!(mhi_controller, mhi_dev)];
const _: [(); 32] = [(); core::mem::offset_of!(mhi_controller, regs)];
const _: [(); 72] = [(); core::mem::offset_of!(mhi_controller, iova_start)];
const _: [(); 80] = [(); core::mem::offset_of!(mhi_controller, iova_stop)];
const _: [(); 88] = [(); core::mem::offset_of!(mhi_controller, fw_image)];
const _: [(); 120] = [(); core::mem::offset_of!(mhi_controller, rddm_size)];
const _: [(); 128] = [(); core::mem::offset_of!(mhi_controller, sbl_size)];
const _: [(); 136] = [(); core::mem::offset_of!(mhi_controller, seg_len)];
const _: [(); 144] = [(); core::mem::offset_of!(mhi_controller, reg_len)];
const _: [(); 152] = [(); core::mem::offset_of!(mhi_controller, fbc_image)];
const _: [(); 160] = [(); core::mem::offset_of!(mhi_controller, rddm_image)];
const _: [(); 168] = [(); core::mem::offset_of!(mhi_controller, tme_supported_image)];
const _: [(); 200] = [(); core::mem::offset_of!(mhi_controller, irq)];
const _: [(); 224] = [(); core::mem::offset_of!(mhi_controller, nr_irqs)];
const _: [(); 272] = [(); core::mem::offset_of!(mhi_controller, pm_mutex)];
const _: [(); 304] = [(); core::mem::offset_of!(mhi_controller, timeout_ms)];
const _: [(); 328] = [(); core::mem::offset_of!(mhi_controller, dev_state)];
const _: [(); 464] = [(); core::mem::offset_of!(mhi_controller, status_cb)];
const _: [(); 496] = [(); core::mem::offset_of!(mhi_controller, runtime_get)];
const _: [(); 504] = [(); core::mem::offset_of!(mhi_controller, runtime_get_sync)];
const _: [(); 512] = [(); core::mem::offset_of!(mhi_controller, runtime_put)];
const _: [(); 520] = [(); core::mem::offset_of!(mhi_controller, runtime_put_autosuspend)];
const _: [(); 552] = [(); core::mem::offset_of!(mhi_controller, read_reg)];
const _: [(); 560] = [(); core::mem::offset_of!(mhi_controller, write_reg)];
const _: [(); 596] = [(); core::mem::offset_of!(mhi_controller, img_pre_alloc)];
const _: [(); 598] = [(); core::mem::offset_of!(mhi_controller, fbc_download)];
const _: [(); 608] = [(); core::mem::offset_of!(mhi_controller, irq_flags)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mhi_controller_config {
    pub max_channels: u32, // offset=0
    pub timeout_ms: u32, // offset=4
    _pad_0: [u8; 8],
    pub buf_len: u32, // offset=16
    pub num_channels: u32, // offset=20
    pub ch_cfg: *const mhi_channel_config, // offset=24
    pub num_events: u32, // offset=32
    _pad_1: [u8; 4],
    pub event_cfg: *mut mhi_event_config, // offset=40
    pub use_bounce_buf: bool, // offset=48
    pub m2_no_db: bool, // offset=49
    _pad_2: [u8; 2],
    pub bhie_offset: u32, // offset=52
}
unsafe impl Sync for mhi_controller_config {}
const _: [(); 56] = [(); core::mem::size_of::<mhi_controller_config>()];
const _: [(); 8] = [(); core::mem::align_of::<mhi_controller_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(mhi_controller_config, max_channels)];
const _: [(); 4] = [(); core::mem::offset_of!(mhi_controller_config, timeout_ms)];
const _: [(); 16] = [(); core::mem::offset_of!(mhi_controller_config, buf_len)];
const _: [(); 20] = [(); core::mem::offset_of!(mhi_controller_config, num_channels)];
const _: [(); 24] = [(); core::mem::offset_of!(mhi_controller_config, ch_cfg)];
const _: [(); 32] = [(); core::mem::offset_of!(mhi_controller_config, num_events)];
const _: [(); 40] = [(); core::mem::offset_of!(mhi_controller_config, event_cfg)];
const _: [(); 48] = [(); core::mem::offset_of!(mhi_controller_config, use_bounce_buf)];
const _: [(); 49] = [(); core::mem::offset_of!(mhi_controller_config, m2_no_db)];
const _: [(); 52] = [(); core::mem::offset_of!(mhi_controller_config, bhie_offset)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mhi_device {
    _pad_0: [u8; 896],
}
unsafe impl Sync for mhi_device {}
const _: [(); 896] = [(); core::mem::size_of::<mhi_device>()];
const _: [(); 8] = [(); core::mem::align_of::<mhi_device>()];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mhi_event_config {
    pub num_elements: u32, // offset=0
    pub irq_moderation_ms: u32, // offset=4
    pub irq: u32, // offset=8
    _pad_0: [u8; 4],
    pub priority: u32, // offset=16
    pub mode: u32, // offset=20
    pub data_type: u32, // offset=24
    pub hardware_event: bool, // offset=28
    pub client_managed: bool, // offset=29
    pub offload_channel: bool, // offset=30
    _pad_1: [u8; 1],
}
unsafe impl Sync for mhi_event_config {}
const _: [(); 32] = [(); core::mem::size_of::<mhi_event_config>()];
const _: [(); 4] = [(); core::mem::align_of::<mhi_event_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(mhi_event_config, num_elements)];
const _: [(); 4] = [(); core::mem::offset_of!(mhi_event_config, irq_moderation_ms)];
const _: [(); 8] = [(); core::mem::offset_of!(mhi_event_config, irq)];
const _: [(); 16] = [(); core::mem::offset_of!(mhi_event_config, priority)];
const _: [(); 20] = [(); core::mem::offset_of!(mhi_event_config, mode)];
const _: [(); 24] = [(); core::mem::offset_of!(mhi_event_config, data_type)];
const _: [(); 28] = [(); core::mem::offset_of!(mhi_event_config, hardware_event)];
const _: [(); 29] = [(); core::mem::offset_of!(mhi_event_config, client_managed)];
const _: [(); 30] = [(); core::mem::offset_of!(mhi_event_config, offload_channel)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mhi_link_info {
    pub target_link_speed: u32, // offset=0
    pub target_link_width: u32, // offset=4
    _pad_0: [u8; 4],
}
unsafe impl Sync for mhi_link_info {}
const _: [(); 12] = [(); core::mem::size_of::<mhi_link_info>()];
const _: [(); 4] = [(); core::mem::align_of::<mhi_link_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mhi_link_info, target_link_speed)];
const _: [(); 4] = [(); core::mem::offset_of!(mhi_link_info, target_link_width)];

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

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct msi_desc {
    _pad_0: [u8; 16],
    pub msg: msi_msg, // offset=16
    _pad_1: [u8; 76],
}
unsafe impl Sync for msi_desc {}
const _: [(); 104] = [(); core::mem::size_of::<msi_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<msi_desc>()];
const _: [(); 16] = [(); core::mem::offset_of!(msi_desc, msg)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msi_msg {
    _pad_0: [u8; 8],
    pub data: u32, // offset=8
}
unsafe impl Sync for msi_msg {}
const _: [(); 12] = [(); core::mem::size_of::<msi_msg>()];
const _: [(); 4] = [(); core::mem::align_of::<msi_msg>()];
const _: [(); 8] = [(); core::mem::offset_of!(msi_msg, data)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_dump_data {
    pub version: u32, // offset=0
    pub magic: u32, // offset=4
    pub name: [u8; 32], // offset=8
    pub addr: u64, // offset=40
    pub len: u64, // offset=48
    _pad_0: [u8; 8],
}
unsafe impl Sync for msm_dump_data {}
const _: [(); 64] = [(); core::mem::size_of::<msm_dump_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_dump_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_dump_data, version)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_dump_data, magic)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_dump_data, name)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_dump_data, addr)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_dump_data, len)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_dump_entry {
    pub id: u32, // offset=0
    _pad_0: [u8; 36],
    pub addr: u64, // offset=40
}
unsafe impl Sync for msm_dump_entry {}
const _: [(); 48] = [(); core::mem::size_of::<msm_dump_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_dump_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_dump_entry, id)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_dump_entry, addr)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_pcie_notify {
    pub event: u32, // offset=0
    _pad_0: [u8; 4],
    pub user: *mut core::ffi::c_void, // offset=8
    _pad_1: [u8; 16],
}
unsafe impl Sync for msm_pcie_notify {}
const _: [(); 32] = [(); core::mem::size_of::<msm_pcie_notify>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_pcie_notify>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_pcie_notify, event)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_pcie_notify, user)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_pcie_register_event {
    _pad_0: [u8; 16],
    pub events: u32, // offset=16
    _pad_1: [u8; 4],
    pub user: *mut core::ffi::c_void, // offset=24
    pub mode: u32, // offset=32
    _pad_2: [u8; 4],
    pub callback: Option<unsafe extern "C" fn(*mut msm_pcie_notify)>, // offset=40
    _pad_3: [u8; 40],
    pub options: u32, // offset=88
    _pad_4: [u8; 4],
}
unsafe impl Sync for msm_pcie_register_event {}
const _: [(); 96] = [(); core::mem::size_of::<msm_pcie_register_event>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_pcie_register_event>()];
const _: [(); 16] = [(); core::mem::offset_of!(msm_pcie_register_event, events)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_pcie_register_event, user)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_pcie_register_event, mode)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_pcie_register_event, callback)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_pcie_register_event, options)];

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

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct nlattr {
    _pad_0: [u8; 4],
}
unsafe impl Sync for nlattr {}
const _: [(); 4] = [(); core::mem::size_of::<nlattr>()];
const _: [(); 2] = [(); core::mem::align_of::<nlattr>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct notifier_block {
    pub notifier_call: Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];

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

// kernel-abi | clang sizeof=64 align=16 packed=false
#[repr(C, align(16))]
#[derive(Copy, Clone)]
pub struct page {
    _pad_0: [u8; 64],
}
unsafe impl Sync for page {}
const _: [(); 64] = [(); core::mem::size_of::<page>()];
const _: [(); 16] = [(); core::mem::align_of::<page>()];

// kernel-abi | clang sizeof=1120 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct pci_bus {
    _pad_0: [u8; 216],
    pub number: u8, // offset=216
    _pad_1: [u8; 3],
    pub domain_nr: i32, // offset=220
    _pad_2: [u8; 896],
}
unsafe impl Sync for pci_bus {}
const _: [(); 1120] = [(); core::mem::size_of::<pci_bus>()];
const _: [(); 8] = [(); core::mem::align_of::<pci_bus>()];
const _: [(); 216] = [(); core::mem::offset_of!(pci_bus, number)];
const _: [(); 220] = [(); core::mem::offset_of!(pci_bus, domain_nr)];

// kernel-abi | clang sizeof=2408 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pci_dev {
    _pad_0: [u8; 16],
    pub bus: *mut pci_bus, // offset=16
    _pad_1: [u8; 38],
    pub vendor: u16, // offset=62
    pub device: u16, // offset=64
    pub subsystem_vendor: u16, // offset=66
    pub subsystem_device: u16, // offset=68
    _pad_2: [u8; 41],
    pub msi_cap: u8, // offset=111
    _pad_3: [u8; 96],
    pub dev: device, // offset=208
    _pad_4: [u8; 4],
    pub irq: u32, // offset=1036
    pub resource: [resource; 17], // offset=1040
    _pad_5: [u8; 280],
}
unsafe impl Sync for pci_dev {}
impl pci_dev {
    #[inline(always)]
    pub const unsafe fn __bf_get_msix_enabled(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2193);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_msix_enabled(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2193);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_state_saved(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2194);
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
    pub const unsafe fn __bf_set_state_saved(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2194);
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
}
const _: [(); 2408] = [(); core::mem::size_of::<pci_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<pci_dev>()];
const _: [(); 16] = [(); core::mem::offset_of!(pci_dev, bus)];
const _: [(); 62] = [(); core::mem::offset_of!(pci_dev, vendor)];
const _: [(); 64] = [(); core::mem::offset_of!(pci_dev, device)];
const _: [(); 66] = [(); core::mem::offset_of!(pci_dev, subsystem_vendor)];
const _: [(); 68] = [(); core::mem::offset_of!(pci_dev, subsystem_device)];
const _: [(); 111] = [(); core::mem::offset_of!(pci_dev, msi_cap)];
const _: [(); 208] = [(); core::mem::offset_of!(pci_dev, dev)];
const _: [(); 1036] = [(); core::mem::offset_of!(pci_dev, irq)];
const _: [(); 1040] = [(); core::mem::offset_of!(pci_dev, resource)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct pci_device_id {
    pub vendor: u32, // offset=0
    pub device: u32, // offset=4
    pub subvendor: u32, // offset=8
    pub subdevice: u32, // offset=12
    _pad_0: [u8; 24],
}
unsafe impl Sync for pci_device_id {}
const _: [(); 40] = [(); core::mem::size_of::<pci_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<pci_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(pci_device_id, vendor)];
const _: [(); 4] = [(); core::mem::offset_of!(pci_device_id, device)];
const _: [(); 8] = [(); core::mem::offset_of!(pci_device_id, subvendor)];
const _: [(); 12] = [(); core::mem::offset_of!(pci_device_id, subdevice)];

// kernel-abi | clang sizeof=288 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pci_driver {
    pub name: *const u8, // offset=0
    pub id_table: *const pci_device_id, // offset=8
    pub probe: Option<unsafe extern "C" fn(*mut pci_dev, *const pci_device_id) -> i32>, // offset=16
    pub remove: Option<unsafe extern "C" fn(*mut pci_dev)>, // offset=24
    _pad_0: [u8; 48],
    pub err_handler: *const pci_error_handlers, // offset=80
    _pad_1: [u8; 16],
    pub driver: device_driver, // offset=104
    _pad_2: [u8; 32],
}
unsafe impl Sync for pci_driver {}
const _: [(); 288] = [(); core::mem::size_of::<pci_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<pci_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(pci_driver, name)];
const _: [(); 8] = [(); core::mem::offset_of!(pci_driver, id_table)];
const _: [(); 16] = [(); core::mem::offset_of!(pci_driver, probe)];
const _: [(); 24] = [(); core::mem::offset_of!(pci_driver, remove)];
const _: [(); 80] = [(); core::mem::offset_of!(pci_driver, err_handler)];
const _: [(); 104] = [(); core::mem::offset_of!(pci_driver, driver)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pci_error_handlers {
    pub error_detected: Option<unsafe extern "C" fn(*mut pci_dev, u32) -> u32>, // offset=0
    _pad_0: [u8; 48],
}
unsafe impl Sync for pci_error_handlers {}
const _: [(); 56] = [(); core::mem::size_of::<pci_error_handlers>()];
const _: [(); 8] = [(); core::mem::align_of::<pci_error_handlers>()];
const _: [(); 0] = [(); core::mem::offset_of!(pci_error_handlers, error_detected)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pci_saved_state { _opaque: [u8; 0] }
unsafe impl Sync for pci_saved_state {}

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
    pub shutdown: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=16
    _pad_0: [u8; 16],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 16] = [(); core::mem::offset_of!(platform_driver, shutdown)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_vreg_param {
    pub vreg: [u8; 32], // offset=0
    pub wake_volt: u32, // offset=32
    pub sleep_volt: u32, // offset=36
}
unsafe impl Sync for platform_vreg_param {}
const _: [(); 40] = [(); core::mem::size_of::<platform_vreg_param>()];
const _: [(); 4] = [(); core::mem::align_of::<platform_vreg_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_vreg_param, vreg)];
const _: [(); 32] = [(); core::mem::offset_of!(platform_vreg_param, wake_volt)];
const _: [(); 36] = [(); core::mem::offset_of!(platform_vreg_param, sleep_volt)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pm_message {
    pub event: i32, // offset=0
}
unsafe impl Sync for pm_message {}
const _: [(); 4] = [(); core::mem::size_of::<pm_message>()];
const _: [(); 4] = [(); core::mem::align_of::<pm_message>()];
const _: [(); 0] = [(); core::mem::offset_of!(pm_message, event)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct pm_qos_request {
    _pad_0: [u8; 48],
}
unsafe impl Sync for pm_qos_request {}
const _: [(); 48] = [(); core::mem::size_of::<pm_qos_request>()];
const _: [(); 8] = [(); core::mem::align_of::<pm_qos_request>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_elem_info {
    pub data_type: u32, // offset=0
    pub elem_len: u32, // offset=4
    pub elem_size: u32, // offset=8
    pub array_type: u32, // offset=12
    pub tlv_type: u8, // offset=16
    _pad_0: [u8; 3],
    pub offset: u32, // offset=20
    pub ei_array: *const qmi_elem_info, // offset=24
}
unsafe impl Sync for qmi_elem_info {}
const _: [(); 32] = [(); core::mem::size_of::<qmi_elem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_elem_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_elem_info, data_type)];
const _: [(); 4] = [(); core::mem::offset_of!(qmi_elem_info, elem_len)];
const _: [(); 8] = [(); core::mem::offset_of!(qmi_elem_info, elem_size)];
const _: [(); 12] = [(); core::mem::offset_of!(qmi_elem_info, array_type)];
const _: [(); 16] = [(); core::mem::offset_of!(qmi_elem_info, tlv_type)];
const _: [(); 20] = [(); core::mem::offset_of!(qmi_elem_info, offset)];
const _: [(); 24] = [(); core::mem::offset_of!(qmi_elem_info, ei_array)];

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

// module-local | clang sizeof=776 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rddm_header {
    pub version: u32, // offset=0
    pub header_size: u32, // offset=4
    pub table_info: [rddm_table_info; 12], // offset=8
}
unsafe impl Sync for rddm_header {}
const _: [(); 776] = [(); core::mem::size_of::<rddm_header>()];
const _: [(); 8] = [(); core::mem::align_of::<rddm_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(rddm_header, version)];
const _: [(); 4] = [(); core::mem::offset_of!(rddm_header, header_size)];
const _: [(); 8] = [(); core::mem::offset_of!(rddm_header, table_info)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rddm_table_info {
    pub base_address: u64, // offset=0
    pub actual_phys_address: u64, // offset=8
    pub size: u64, // offset=16
    pub description: [u8; 20], // offset=24
    pub file_name: [u8; 20], // offset=44
}
unsafe impl Sync for rddm_table_info {}
const _: [(); 64] = [(); core::mem::size_of::<rddm_table_info>()];
const _: [(); 8] = [(); core::mem::align_of::<rddm_table_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(rddm_table_info, base_address)];
const _: [(); 8] = [(); core::mem::offset_of!(rddm_table_info, actual_phys_address)];
const _: [(); 16] = [(); core::mem::offset_of!(rddm_table_info, size)];
const _: [(); 24] = [(); core::mem::offset_of!(rddm_table_info, description)];
const _: [(); 44] = [(); core::mem::offset_of!(rddm_table_info, file_name)];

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
    pub end: u64, // offset=8
    _pad_0: [u8; 48],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];
const _: [(); 0] = [(); core::mem::offset_of!(resource, start)];
const _: [(); 8] = [(); core::mem::offset_of!(resource, end)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct scatterlist {
    _pad_0: [u8; 32],
}
unsafe impl Sync for scatterlist {}
const _: [(); 32] = [(); core::mem::size_of::<scatterlist>()];
const _: [(); 8] = [(); core::mem::align_of::<scatterlist>()];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sg_table {
    pub sgl: *mut scatterlist, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for sg_table {}
const _: [(); 16] = [(); core::mem::size_of::<sg_table>()];
const _: [(); 8] = [(); core::mem::align_of::<sg_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(sg_table, sgl)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 232],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];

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
pub struct va_format {
    pub fmt: *const u8, // offset=0
    pub va: *mut __va_list, // offset=8
}
unsafe impl Sync for va_format {}
const _: [(); 16] = [(); core::mem::size_of::<va_format>()];
const _: [(); 8] = [(); core::mem::align_of::<va_format>()];
const _: [(); 0] = [(); core::mem::offset_of!(va_format, fmt)];
const _: [(); 8] = [(); core::mem::offset_of!(va_format, va)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wakeup_source {
    _pad_0: [u8; 192],
}
unsafe impl Sync for wakeup_source {}
const _: [(); 192] = [(); core::mem::size_of::<wakeup_source>()];
const _: [(); 8] = [(); core::mem::align_of::<wakeup_source>()];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_antenna_grant_req_msg_v01 {
    pub grant_valid: u8, // offset=0
    _pad_0: [u8; 7],
    pub grant: u64, // offset=8
}
unsafe impl Sync for wlfw_antenna_grant_req_msg_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_antenna_grant_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_antenna_grant_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_antenna_grant_req_msg_v01, grant_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_antenna_grant_req_msg_v01, grant)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_antenna_grant_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_antenna_grant_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_antenna_grant_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_antenna_grant_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_antenna_grant_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_antenna_switch_req_msg_v01 {
    _pad_0: [u8; 1],
}
unsafe impl Sync for wlfw_antenna_switch_req_msg_v01 {}
const _: [(); 1] = [(); core::mem::size_of::<wlfw_antenna_switch_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<wlfw_antenna_switch_req_msg_v01>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_antenna_switch_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub antenna_valid: u8, // offset=4
    _pad_0: [u8; 3],
    pub antenna: u64, // offset=8
}
unsafe impl Sync for wlfw_antenna_switch_resp_msg_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_antenna_switch_resp_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_antenna_switch_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_antenna_switch_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_antenna_switch_resp_msg_v01, antenna_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_antenna_switch_resp_msg_v01, antenna)];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_bdf_download_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub host_bdf_data_valid: u8, // offset=4
    _pad_0: [u8; 3],
    pub host_bdf_data: u64, // offset=8
    pub xo_trim_val_valid: u8, // offset=16
    pub xo_trim_val: u8, // offset=17
    _pad_1: [u8; 6],
}
unsafe impl Sync for wlfw_bdf_download_resp_msg_v01 {}
const _: [(); 24] = [(); core::mem::size_of::<wlfw_bdf_download_resp_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_bdf_download_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_bdf_download_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_bdf_download_resp_msg_v01, host_bdf_data_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_bdf_download_resp_msg_v01, host_bdf_data)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_bdf_download_resp_msg_v01, xo_trim_val_valid)];
const _: [(); 17] = [(); core::mem::offset_of!(wlfw_bdf_download_resp_msg_v01, xo_trim_val)];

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
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct wlfw_bmps_ctrl_resp_msg_v01 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlfw_bmps_ctrl_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_bmps_ctrl_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_bmps_ctrl_resp_msg_v01>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_cal_done_ind_msg_v01 {
    pub cal_file_upload_size_valid: u8, // offset=0
    _pad_0: [u8; 7],
    pub cal_file_upload_size: u64, // offset=8
}
unsafe impl Sync for wlfw_cal_done_ind_msg_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_cal_done_ind_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_cal_done_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_cal_done_ind_msg_v01, cal_file_upload_size_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_cal_done_ind_msg_v01, cal_file_upload_size)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_cal_report_req_msg_v01 {
    pub meta_data_len: u32, // offset=0
    _pad_0: [u8; 24],
    pub cal_file_download_size_valid: u8, // offset=28
    _pad_1: [u8; 3],
    pub cal_file_download_size: u64, // offset=32
}
unsafe impl Sync for wlfw_cal_report_req_msg_v01 {}
const _: [(); 40] = [(); core::mem::size_of::<wlfw_cal_report_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_cal_report_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_cal_report_req_msg_v01, meta_data_len)];
const _: [(); 28] = [(); core::mem::offset_of!(wlfw_cal_report_req_msg_v01, cal_file_download_size_valid)];
const _: [(); 32] = [(); core::mem::offset_of!(wlfw_cal_report_req_msg_v01, cal_file_download_size)];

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
    pub time_freq_hz_valid: u8, // offset=216
    _pad_6: [u8; 3],
    pub time_freq_hz: u32, // offset=220
    pub otp_version_valid: u8, // offset=224
    _pad_7: [u8; 3],
    pub otp_version: u32, // offset=228
    _pad_8: [u8; 8],
    pub fw_caps_valid: u8, // offset=240
    _pad_9: [u8; 7],
    pub fw_caps: u64, // offset=248
    _pad_10: [u8; 8],
    pub dev_mem_info_valid: u8, // offset=264
    _pad_11: [u8; 7],
    pub dev_mem_info: [wlfw_dev_mem_info_s_v01; 4], // offset=272
    _pad_12: [u8; 18],
    pub hang_data_addr_offset_valid: u8, // offset=354
    _pad_13: [u8; 1],
    pub hang_data_addr_offset: u32, // offset=356
    pub hang_data_length_valid: u8, // offset=360
    _pad_14: [u8; 1],
    pub hang_data_length: u16, // offset=362
    _pad_15: [u8; 8],
    pub hwid_bitmap_valid: u8, // offset=372
    pub hwid_bitmap: u8, // offset=373
    pub ol_cpr_cfg_valid: u8, // offset=374
    _pad_16: [u8; 1],
    pub ol_cpr_cfg: wlfw_pmu_cfg_v01, // offset=376
    _pad_17: [u8; 20],
    pub serial_id_valid: u8, // offset=1168
    _pad_18: [u8; 3],
    pub serial_id: wlchip_serial_id_v01, // offset=1172
    _pad_19: [u8; 1],
    pub direct_cx_data_pin_mode: u8, // offset=1181
    pub ol_cpr_cfg_ext_valid: u8, // offset=1182
    _pad_20: [u8; 1],
    pub ol_cpr_cfg_ext: wlfw_pmu_cfg_ext_v01, // offset=1184
    _pad_21: [u8; 12],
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
const _: [(); 216] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, time_freq_hz_valid)];
const _: [(); 220] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, time_freq_hz)];
const _: [(); 224] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, otp_version_valid)];
const _: [(); 228] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, otp_version)];
const _: [(); 240] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, fw_caps_valid)];
const _: [(); 248] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, fw_caps)];
const _: [(); 264] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, dev_mem_info_valid)];
const _: [(); 272] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, dev_mem_info)];
const _: [(); 354] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, hang_data_addr_offset_valid)];
const _: [(); 356] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, hang_data_addr_offset)];
const _: [(); 360] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, hang_data_length_valid)];
const _: [(); 362] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, hang_data_length)];
const _: [(); 372] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, hwid_bitmap_valid)];
const _: [(); 373] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, hwid_bitmap)];
const _: [(); 374] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, ol_cpr_cfg_valid)];
const _: [(); 376] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, ol_cpr_cfg)];
const _: [(); 1168] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, serial_id_valid)];
const _: [(); 1172] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, serial_id)];
const _: [(); 1181] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, direct_cx_data_pin_mode)];
const _: [(); 1182] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, ol_cpr_cfg_ext_valid)];
const _: [(); 1184] = [(); core::mem::offset_of!(wlfw_cap_resp_msg_v01, ol_cpr_cfg_ext)];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlfw_dynamic_feature_mask_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    _pad_0: [u8; 28],
}
unsafe impl Sync for wlfw_dynamic_feature_mask_resp_msg_v01 {}
const _: [(); 32] = [(); core::mem::size_of::<wlfw_dynamic_feature_mask_resp_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_dynamic_feature_mask_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_dynamic_feature_mask_resp_msg_v01, resp)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_fw_init_done_ind_msg_v01 {
    _pad_0: [u8; 12],
    pub soft_sku_features_valid: u8, // offset=12
    _pad_1: [u8; 3],
    pub soft_sku_features: u64, // offset=16
}
unsafe impl Sync for wlfw_fw_init_done_ind_msg_v01 {}
const _: [(); 24] = [(); core::mem::size_of::<wlfw_fw_init_done_ind_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_fw_init_done_ind_msg_v01>()];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_fw_init_done_ind_msg_v01, soft_sku_features_valid)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_fw_init_done_ind_msg_v01, soft_sku_features)];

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

// kernel-abi | clang sizeof=1040 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_host_cap_req_msg_v01 {
    pub num_clients_valid: u8, // offset=0
    _pad_0: [u8; 3],
    pub num_clients: u32, // offset=4
    pub wake_msi_valid: u8, // offset=8
    _pad_1: [u8; 3],
    pub wake_msi: u32, // offset=12
    _pad_2: [u8; 136],
    pub nm_modem_valid: u8, // offset=152
    pub nm_modem: u8, // offset=153
    pub bdf_support_valid: u8, // offset=154
    pub bdf_support: u8, // offset=155
    _pad_3: [u8; 2],
    pub m3_support_valid: u8, // offset=158
    pub m3_support: u8, // offset=159
    pub m3_cache_support_valid: u8, // offset=160
    pub m3_cache_support: u8, // offset=161
    _pad_4: [u8; 4],
    pub cal_done_valid: u8, // offset=166
    pub cal_done: u8, // offset=167
    _pad_5: [u8; 14],
    pub platform_name_valid: u8, // offset=182
    pub platform_name: [u8; 65], // offset=183
    pub ddr_range_valid: u8, // offset=248
    _pad_6: [u8; 7],
    pub ddr_range: [wlfw_host_ddr_range_s_v01; 3], // offset=256
    pub host_build_type_valid: u8, // offset=304
    _pad_7: [u8; 3],
    pub host_build_type: i32, // offset=308
    pub mlo_capable_valid: u8, // offset=312
    pub mlo_capable: u8, // offset=313
    pub mlo_chip_id_valid: u8, // offset=314
    _pad_8: [u8; 1],
    pub mlo_chip_id: u16, // offset=316
    pub mlo_group_id_valid: u8, // offset=318
    pub mlo_group_id: u8, // offset=319
    pub max_mlo_peer_valid: u8, // offset=320
    _pad_9: [u8; 1],
    pub max_mlo_peer: u16, // offset=322
    pub mlo_num_chips_valid: u8, // offset=324
    pub mlo_num_chips: u8, // offset=325
    pub mlo_chip_info_valid: u8, // offset=326
    pub mlo_chip_info: [mlo_chip_info_s_v01; 3], // offset=327
    pub feature_list_valid: u8, // offset=345
    _pad_10: [u8; 6],
    pub feature_list: u64, // offset=352
    _pad_11: [u8; 195],
    pub pcie_link_info_valid: u8, // offset=555
    pub pcie_link_info: wlfw_host_pcie_link_info_s_v01, // offset=556
    _pad_12: [u8; 428],
    pub target_attachment_valid: u8, // offset=992
    _pad_13: [u8; 3],
    pub target_attachment: i32, // offset=996
    _pad_14: [u8; 40],
}
unsafe impl Sync for wlfw_host_cap_req_msg_v01 {}
const _: [(); 1040] = [(); core::mem::size_of::<wlfw_host_cap_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_host_cap_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, num_clients_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, num_clients)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, wake_msi_valid)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, wake_msi)];
const _: [(); 152] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, nm_modem_valid)];
const _: [(); 153] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, nm_modem)];
const _: [(); 154] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, bdf_support_valid)];
const _: [(); 155] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, bdf_support)];
const _: [(); 158] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, m3_support_valid)];
const _: [(); 159] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, m3_support)];
const _: [(); 160] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, m3_cache_support_valid)];
const _: [(); 161] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, m3_cache_support)];
const _: [(); 166] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, cal_done_valid)];
const _: [(); 167] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, cal_done)];
const _: [(); 182] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, platform_name_valid)];
const _: [(); 183] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, platform_name)];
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
const _: [(); 555] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, pcie_link_info_valid)];
const _: [(); 556] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, pcie_link_info)];
const _: [(); 992] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, target_attachment_valid)];
const _: [(); 996] = [(); core::mem::offset_of!(wlfw_host_cap_req_msg_v01, target_attachment)];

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_host_pcie_link_info_s_v01 {
    pub pci_link_speed: u32, // offset=0
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlfw_host_pcie_link_info_s_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<wlfw_host_pcie_link_info_s_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_host_pcie_link_info_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_host_pcie_link_info_s_v01, pci_link_speed)];

// kernel-abi | clang sizeof=60 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_ind_register_req_msg_v01 {
    _pad_0: [u8; 8],
    pub pin_connect_result_enable_valid: u8, // offset=8
    pub pin_connect_result_enable: u8, // offset=9
    pub client_id_valid: u8, // offset=10
    _pad_1: [u8; 1],
    pub client_id: u32, // offset=12
    pub request_mem_enable_valid: u8, // offset=16
    pub request_mem_enable: u8, // offset=17
    pub fw_mem_ready_enable_valid: u8, // offset=18
    pub fw_mem_ready_enable: u8, // offset=19
    pub fw_init_done_enable_valid: u8, // offset=20
    pub fw_init_done_enable: u8, // offset=21
    _pad_2: [u8; 8],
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
    _pad_3: [u8; 2],
    pub wfc_call_twt_config_enable_valid: u8, // offset=42
    pub wfc_call_twt_config_enable: u8, // offset=43
    _pad_4: [u8; 6],
    pub async_data_enable_valid: u8, // offset=50
    pub async_data_enable: u8, // offset=51
    _pad_5: [u8; 2],
    pub xo_trim_enable_valid: u8, // offset=54
    pub xo_trim_enable: u8, // offset=55
    _pad_6: [u8; 4],
}
unsafe impl Sync for wlfw_ind_register_req_msg_v01 {}
const _: [(); 60] = [(); core::mem::size_of::<wlfw_ind_register_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_ind_register_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, pin_connect_result_enable_valid)];
const _: [(); 9] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, pin_connect_result_enable)];
const _: [(); 10] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, client_id_valid)];
const _: [(); 12] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, client_id)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, request_mem_enable_valid)];
const _: [(); 17] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, request_mem_enable)];
const _: [(); 18] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, fw_mem_ready_enable_valid)];
const _: [(); 19] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, fw_mem_ready_enable)];
const _: [(); 20] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, fw_init_done_enable_valid)];
const _: [(); 21] = [(); core::mem::offset_of!(wlfw_ind_register_req_msg_v01, fw_init_done_enable)];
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

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_msi_cfg_s_v01 {
    pub ce_id: u16, // offset=0
    pub msi_vector: u16, // offset=2
}
unsafe impl Sync for wlfw_msi_cfg_s_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_msi_cfg_s_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_msi_cfg_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_msi_cfg_s_v01, ce_id)];
const _: [(); 2] = [(); core::mem::offset_of!(wlfw_msi_cfg_s_v01, msi_vector)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_pcie_gen_switch_req_msg_v01 {
    pub pcie_speed: i32, // offset=0
}
unsafe impl Sync for wlfw_pcie_gen_switch_req_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_pcie_gen_switch_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_pcie_gen_switch_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_pcie_gen_switch_req_msg_v01, pcie_speed)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_pcie_gen_switch_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_pcie_gen_switch_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_pcie_gen_switch_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_pcie_gen_switch_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_pcie_gen_switch_resp_msg_v01, resp)];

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

// kernel-abi | clang sizeof=1156 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct wlfw_pmu_cfg_ext_v01 {
    _pad_0: [u8; 1156],
}
unsafe impl Sync for wlfw_pmu_cfg_ext_v01 {}
const _: [(); 1156] = [(); core::mem::size_of::<wlfw_pmu_cfg_ext_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_pmu_cfg_ext_v01>()];

// kernel-abi | clang sizeof=772 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_pmu_cfg_v01 {
    pub pmu_param_len: u32, // offset=0
    pub pmu_param: [wlfw_pmu_param_v01; 16], // offset=4
}
unsafe impl Sync for wlfw_pmu_cfg_v01 {}
const _: [(); 772] = [(); core::mem::size_of::<wlfw_pmu_cfg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_pmu_cfg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_pmu_cfg_v01, pmu_param_len)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_pmu_cfg_v01, pmu_param)];

// kernel-abi | clang sizeof=48 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_pmu_param_v01 {
    pub pin_name: [u8; 32], // offset=0
    pub wake_volt_valid: u32, // offset=32
    pub wake_volt: u32, // offset=36
    pub sleep_volt_valid: u32, // offset=40
    pub sleep_volt: u32, // offset=44
}
unsafe impl Sync for wlfw_pmu_param_v01 {}
const _: [(); 48] = [(); core::mem::size_of::<wlfw_pmu_param_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_pmu_param_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_pmu_param_v01, pin_name)];
const _: [(); 32] = [(); core::mem::offset_of!(wlfw_pmu_param_v01, wake_volt_valid)];
const _: [(); 36] = [(); core::mem::offset_of!(wlfw_pmu_param_v01, wake_volt)];
const _: [(); 40] = [(); core::mem::offset_of!(wlfw_pmu_param_v01, sleep_volt_valid)];
const _: [(); 44] = [(); core::mem::offset_of!(wlfw_pmu_param_v01, sleep_volt)];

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

// kernel-abi | clang sizeof=2504 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_request_mem_ind_msg_v01 {
    pub mem_seg_len: u32, // offset=0
    _pad_0: [u8; 4],
    pub mem_seg: [wlfw_mem_seg_s_v01; 52], // offset=8
}
unsafe impl Sync for wlfw_request_mem_ind_msg_v01 {}
const _: [(); 2504] = [(); core::mem::size_of::<wlfw_request_mem_ind_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_request_mem_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_request_mem_ind_msg_v01, mem_seg_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_request_mem_ind_msg_v01, mem_seg)];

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

// kernel-abi | clang sizeof=1256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_respond_mem_req_msg_v01 {
    pub mem_seg_len: u32, // offset=0
    _pad_0: [u8; 4],
    pub mem_seg: [wlfw_mem_seg_resp_s_v01; 52], // offset=8
}
unsafe impl Sync for wlfw_respond_mem_req_msg_v01 {}
const _: [(); 1256] = [(); core::mem::size_of::<wlfw_respond_mem_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_respond_mem_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_respond_mem_req_msg_v01, mem_seg_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_respond_mem_req_msg_v01, mem_seg)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlfw_respond_mem_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    _pad_0: [u8; 204],
}
unsafe impl Sync for wlfw_respond_mem_resp_msg_v01 {}
const _: [(); 208] = [(); core::mem::size_of::<wlfw_respond_mem_resp_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_respond_mem_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_respond_mem_resp_msg_v01, resp)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_rf_board_info {
    pub board_id: u32, // offset=0
}
unsafe impl Sync for wlfw_rf_board_info {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_rf_board_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_rf_board_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_rf_board_info, board_id)];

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_rri_over_ddr_cfg_s_v01 {
    pub base_addr_low: u32, // offset=0
    pub base_addr_high: u32, // offset=4
}
unsafe impl Sync for wlfw_rri_over_ddr_cfg_s_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<wlfw_rri_over_ddr_cfg_s_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_rri_over_ddr_cfg_s_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_rri_over_ddr_cfg_s_v01, base_addr_low)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_rri_over_ddr_cfg_s_v01, base_addr_high)];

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

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_soc_info {
    pub soc_id: u32, // offset=0
}
unsafe impl Sync for wlfw_soc_info {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_soc_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlfw_soc_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_soc_info, soc_id)];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_soft_sku_info_req_msg_v01 {
    pub addr: u64, // offset=0
    pub size: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlfw_soft_sku_info_req_msg_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<wlfw_soft_sku_info_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_soft_sku_info_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_soft_sku_info_req_msg_v01, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_soft_sku_info_req_msg_v01, size)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_soft_sku_info_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_soft_sku_info_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_soft_sku_info_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_soft_sku_info_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_soft_sku_info_resp_msg_v01, resp)];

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
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct wlfw_subsys_restart_level_resp_msg_v01 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlfw_subsys_restart_level_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_subsys_restart_level_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_subsys_restart_level_resp_msg_v01>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_tme_lite_info_req_msg_v01 {
    pub tme_file: i32, // offset=0
    _pad_0: [u8; 4],
    pub addr: u64, // offset=8
    pub size: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for wlfw_tme_lite_info_req_msg_v01 {}
const _: [(); 24] = [(); core::mem::size_of::<wlfw_tme_lite_info_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_tme_lite_info_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_tme_lite_info_req_msg_v01, tme_file)];
const _: [(); 8] = [(); core::mem::offset_of!(wlfw_tme_lite_info_req_msg_v01, addr)];
const _: [(); 16] = [(); core::mem::offset_of!(wlfw_tme_lite_info_req_msg_v01, size)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_tme_lite_info_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for wlfw_tme_lite_info_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wlfw_tme_lite_info_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wlfw_tme_lite_info_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_tme_lite_info_resp_msg_v01, resp)];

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
    pub rri_over_ddr_cfg_valid: u8, // offset=816
    _pad_4: [u8; 3],
    pub rri_over_ddr_cfg: wlfw_rri_over_ddr_cfg_s_v01, // offset=820
    pub msi_cfg_valid: u8, // offset=828
    _pad_5: [u8; 3],
    pub msi_cfg_len: u32, // offset=832
    pub msi_cfg: [wlfw_msi_cfg_s_v01; 12], // offset=836
    pub shadow_reg_v3_valid: u8, // offset=884
    _pad_6: [u8; 3],
    pub shadow_reg_v3_len: u32, // offset=888
    pub shadow_reg_v3: [wlfw_shadow_reg_v3_cfg_s_v01; 60], // offset=892
    _pad_7: [u8; 1208],
    pub chip_name_valid: u8, // offset=2340
    pub chip_name: [u8; 17], // offset=2341
    _pad_8: [u8; 1038],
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
const _: [(); 816] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, rri_over_ddr_cfg_valid)];
const _: [(); 820] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, rri_over_ddr_cfg)];
const _: [(); 828] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, msi_cfg_valid)];
const _: [(); 832] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, msi_cfg_len)];
const _: [(); 836] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, msi_cfg)];
const _: [(); 884] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, shadow_reg_v3_valid)];
const _: [(); 888] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, shadow_reg_v3_len)];
const _: [(); 892] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, shadow_reg_v3)];
const _: [(); 2340] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, chip_name_valid)];
const _: [(); 2341] = [(); core::mem::offset_of!(wlfw_wlan_cfg_req_msg_v01, chip_name)];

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

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlfw_wlan_mode_req_msg_v01 {
    pub mode: i32, // offset=0
    pub hw_debug_valid: u8, // offset=4
    pub hw_debug: u8, // offset=5
    _pad_0: [u8; 12],
    pub wlan_on_time_usec_valid: u8, // offset=18
    _pad_1: [u8; 5],
    pub wlan_on_time_usec: u64, // offset=24
    pub wlan_off_time_usec_valid: u8, // offset=32
    _pad_2: [u8; 7],
    pub wlan_off_time_usec: u64, // offset=40
}
unsafe impl Sync for wlfw_wlan_mode_req_msg_v01 {}
const _: [(); 48] = [(); core::mem::size_of::<wlfw_wlan_mode_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wlfw_wlan_mode_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlfw_wlan_mode_req_msg_v01, mode)];
const _: [(); 4] = [(); core::mem::offset_of!(wlfw_wlan_mode_req_msg_v01, hw_debug_valid)];
const _: [(); 5] = [(); core::mem::offset_of!(wlfw_wlan_mode_req_msg_v01, hw_debug)];
const _: [(); 18] = [(); core::mem::offset_of!(wlfw_wlan_mode_req_msg_v01, wlan_on_time_usec_valid)];
const _: [(); 24] = [(); core::mem::offset_of!(wlfw_wlan_mode_req_msg_v01, wlan_on_time_usec)];
const _: [(); 32] = [(); core::mem::offset_of!(wlfw_wlan_mode_req_msg_v01, wlan_off_time_usec_valid)];
const _: [(); 40] = [(); core::mem::offset_of!(wlfw_wlan_mode_req_msg_v01, wlan_off_time_usec)];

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

