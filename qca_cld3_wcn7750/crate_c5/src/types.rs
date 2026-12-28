// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum A_STATUS
pub const A_ERROR: i32 = -1 as i32;
pub const A_OK: i32 = 0 as i32;
pub const A_DEVICE_NOT_FOUND: i32 = 1 as i32;
pub const A_NO_MEMORY: i32 = 2 as i32;
pub const A_MEMORY_NOT_AVAIL: i32 = 3 as i32;
pub const A_NO_FREE_DESC: i32 = 4 as i32;
pub const A_BAD_ADDRESS: i32 = 5 as i32;
pub const A_WIN_DRIVER_ERROR: i32 = 6 as i32;
pub const A_REGS_NOT_MAPPED: i32 = 7 as i32;
pub const A_EPERM: i32 = 8 as i32;
pub const A_EACCES: i32 = 9 as i32;
pub const A_ENOENT: i32 = 10 as i32;
pub const A_EEXIST: i32 = 11 as i32;
pub const A_EFAULT: i32 = 12 as i32;
pub const A_EBUSY: i32 = 13 as i32;
pub const A_EINVAL: i32 = 14 as i32;
pub const A_EMSGSIZE: i32 = 15 as i32;
pub const A_ECANCELED: i32 = 16 as i32;
pub const A_ENOTSUP: i32 = 17 as i32;
pub const A_ECOMM: i32 = 18 as i32;
pub const A_EPROTO: i32 = 19 as i32;
pub const A_ENODEV: i32 = 20 as i32;
pub const A_EDEVNOTUP: i32 = 21 as i32;
pub const A_NO_RESOURCE: i32 = 22 as i32;
pub const A_HARDWARE: i32 = 23 as i32;
pub const A_PENDING: i32 = 24 as i32;
pub const A_EBADCHANNEL: i32 = 25 as i32;
pub const A_DECRYPT_ERROR: i32 = 26 as i32;
pub const A_PHY_ERROR: i32 = 27 as i32;
pub const A_CONSUMED: i32 = 28 as i32;
pub const A_CLONE: i32 = 29 as i32;

// enum HOST_ADD_TWT_STATUS
pub const HOST_ADD_TWT_STATUS_OK: u32 = 0 as u32;
pub const HOST_ADD_TWT_STATUS_TWT_NOT_ENABLED: u32 = 1 as u32;
pub const HOST_ADD_TWT_STATUS_USED_DIALOG_ID: u32 = 2 as u32;
pub const HOST_ADD_TWT_STATUS_INVALID_PARAM: u32 = 3 as u32;
pub const HOST_ADD_TWT_STATUS_NOT_READY: u32 = 4 as u32;
pub const HOST_ADD_TWT_STATUS_NO_RESOURCE: u32 = 5 as u32;
pub const HOST_ADD_TWT_STATUS_NO_ACK: u32 = 6 as u32;
pub const HOST_ADD_TWT_STATUS_NO_RESPONSE: u32 = 7 as u32;
pub const HOST_ADD_TWT_STATUS_DENIED: u32 = 8 as u32;
pub const HOST_ADD_TWT_STATUS_UNKNOWN_ERROR: u32 = 9 as u32;
pub const HOST_ADD_TWT_STATUS_AP_PARAMS_NOT_IN_RANGE: u32 = 10 as u32;
pub const HOST_ADD_TWT_STATUS_AP_IE_VALIDATION_FAILED: u32 = 11 as u32;
pub const HOST_ADD_TWT_STATUS_ROAM_IN_PROGRESS: u32 = 12 as u32;
pub const HOST_ADD_TWT_STATUS_CHAN_SW_IN_PROGRESS: u32 = 13 as u32;
pub const HOST_ADD_TWT_STATUS_SCAN_IN_PROGRESS: u32 = 14 as u32;
pub const HOST_ADD_TWT_STATUS_LINK_SWITCH_IN_PROGRESS: u32 = 15 as u32;
pub const HOST_ADD_TWT_STATUS_UNSUPPORTED_MODE_MLMR: u32 = 16 as u32;

// enum HOST_TWT_ADD_STATUS
pub const HOST_TWT_ADD_STATUS_OK: u32 = 0 as u32;
pub const HOST_TWT_ADD_STATUS_TWT_NOT_ENABLED: u32 = 1 as u32;
pub const HOST_TWT_ADD_STATUS_USED_DIALOG_ID: u32 = 2 as u32;
pub const HOST_TWT_ADD_STATUS_INVALID_PARAM: u32 = 3 as u32;
pub const HOST_TWT_ADD_STATUS_NOT_READY: u32 = 4 as u32;
pub const HOST_TWT_ADD_STATUS_NO_RESOURCE: u32 = 5 as u32;
pub const HOST_TWT_ADD_STATUS_NO_ACK: u32 = 6 as u32;
pub const HOST_TWT_ADD_STATUS_NO_RESPONSE: u32 = 7 as u32;
pub const HOST_TWT_ADD_STATUS_DENIED: u32 = 8 as u32;
pub const HOST_TWT_ADD_STATUS_UNKNOWN_ERROR: u32 = 9 as u32;
pub const HOST_TWT_ADD_STATUS_AP_PARAMS_NOT_IN_RANGE: u32 = 10 as u32;
pub const HOST_TWT_ADD_STATUS_AP_IE_VALIDATION_FAILED: u32 = 11 as u32;
pub const HOST_TWT_ADD_STATUS_ROAM_IN_PROGRESS: u32 = 12 as u32;
pub const HOST_TWT_ADD_STATUS_CHAN_SW_IN_PROGRESS: u32 = 13 as u32;
pub const HOST_TWT_ADD_STATUS_SCAN_IN_PROGRESS: u32 = 14 as u32;
pub const HOST_TWT_ADD_STATUS_LINK_SWITCH_IN_PROGRESS: u32 = 15 as u32;
pub const HOST_TWT_ADD_STATUS_UNSUPPORTED_MODE_MLMR: u32 = 16 as u32;

// enum HOST_TWT_COMMAND
pub const HOST_TWT_COMMAND_REQUEST_TWT: u32 = 0 as u32;
pub const HOST_TWT_COMMAND_SUGGEST_TWT: u32 = 1 as u32;
pub const HOST_TWT_COMMAND_DEMAND_TWT: u32 = 2 as u32;
pub const HOST_TWT_COMMAND_TWT_GROUPING: u32 = 3 as u32;
pub const HOST_TWT_COMMAND_ACCEPT_TWT: u32 = 4 as u32;
pub const HOST_TWT_COMMAND_ALTERNATE_TWT: u32 = 5 as u32;
pub const HOST_TWT_COMMAND_DICTATE_TWT: u32 = 6 as u32;
pub const HOST_TWT_COMMAND_REJECT_TWT: u32 = 7 as u32;

// enum HOST_TWT_DEL_STATUS
pub const HOST_TWT_DEL_STATUS_OK: u32 = 0 as u32;
pub const HOST_TWT_DEL_STATUS_DIALOG_ID_NOT_EXIST: u32 = 1 as u32;
pub const HOST_TWT_DEL_STATUS_INVALID_PARAM: u32 = 2 as u32;
pub const HOST_TWT_DEL_STATUS_DIALOG_ID_BUSY: u32 = 3 as u32;
pub const HOST_TWT_DEL_STATUS_NO_RESOURCE: u32 = 4 as u32;
pub const HOST_TWT_DEL_STATUS_NO_ACK: u32 = 5 as u32;
pub const HOST_TWT_DEL_STATUS_UNKNOWN_ERROR: u32 = 6 as u32;
pub const HOST_TWT_DEL_STATUS_PEER_INIT_TEARDOWN: u32 = 7 as u32;
pub const HOST_TWT_DEL_STATUS_ROAMING: u32 = 8 as u32;
pub const HOST_TWT_DEL_STATUS_CONCURRENCY: u32 = 9 as u32;
pub const HOST_TWT_DEL_STATUS_CHAN_SW_IN_PROGRESS: u32 = 10 as u32;
pub const HOST_TWT_DEL_STATUS_SCAN_IN_PROGRESS: u32 = 11 as u32;
pub const HOST_TWT_DEL_STATUS_PS_DISABLE_TEARDOWN: u32 = 12 as u32;
pub const HOST_TWT_DEL_STATUS_MULTIPLE_LINKS_ACTIVE_TERMINATE: u32 = 13 as u32;

// enum HOST_TWT_DISABLE_REASON
pub const HOST_TWT_DISABLE_REASON_NONE: u32 = 0 as u32;
pub const HOST_TWT_DISABLE_REASON_CONCURRENCY_SCC: u32 = 1 as u32;
pub const HOST_TWT_DISABLE_REASON_CONCURRENCY_MCC: u32 = 2 as u32;
pub const HOST_TWT_DISABLE_REASON_CHANGE_CONGESTION_TIMEOUT: u32 = 3 as u32;
pub const HOST_TWT_DISABLE_REASON_P2P_GO_NOA: u32 = 4 as u32;

// enum HOST_TWT_GET_STATS_STATUS
pub const HOST_TWT_GET_STATS_STATUS_OK: u32 = 0 as u32;
pub const HOST_TWT_GET_STATS_STATUS_DIALOG_ID_NOT_EXIST: u32 = 1 as u32;
pub const HOST_TWT_GET_STATS_STATUS_INVALID_PARAM: u32 = 2 as u32;
pub const HOST_TWT_GET_STATS_STATUS_UNKNOWN_ERROR: u32 = 3 as u32;

// enum HOST_TWT_NEXT_WORK_ACTION
pub const HOST_TWT_SEND_DELETE_CMD: u32 = 1 as u32;

// enum HOST_TWT_NOTIFY_STATUS
pub const HOST_TWT_NOTIFY_EVENT_READY: u32 = 0 as u32;
pub const HOST_TWT_NOTIFY_EVENT_AP_TWT_REQ_BIT_SET: u32 = 1 as u32;
pub const HOST_TWT_NOTIFY_EVENT_AP_TWT_REQ_BIT_CLEAR: u32 = 2 as u32;

// enum HOST_TWT_NUDGE_STATUS
pub const HOST_TWT_NUDGE_STATUS_OK: u32 = 0 as u32;
pub const HOST_TWT_NUDGE_STATUS_DIALOG_ID_NOT_EXIST: u32 = 1 as u32;
pub const HOST_TWT_NUDGE_STATUS_INVALID_PARAM: u32 = 2 as u32;
pub const HOST_TWT_NUDGE_STATUS_DIALOG_ID_BUSY: u32 = 3 as u32;
pub const HOST_TWT_NUDGE_STATUS_NO_RESOURCE: u32 = 4 as u32;
pub const HOST_TWT_NUDGE_STATUS_NO_ACK: u32 = 5 as u32;
pub const HOST_TWT_NUDGE_STATUS_UNKNOWN_ERROR: u32 = 6 as u32;
pub const HOST_TWT_NUDGE_STATUS_ALREADY_PAUSED: u32 = 7 as u32;
pub const HOST_TWT_NUDGE_STATUS_CHAN_SW_IN_PROGRESS: u32 = 8 as u32;
pub const HOST_TWT_NUDGE_STATUS_ROAM_IN_PROGRESS: u32 = 9 as u32;
pub const HOST_TWT_NUDGE_STATUS_SCAN_IN_PROGRESS: u32 = 10 as u32;

// enum HOST_TWT_PAUSE_STATUS
pub const HOST_TWT_PAUSE_STATUS_OK: u32 = 0 as u32;
pub const HOST_TWT_PAUSE_STATUS_DIALOG_ID_NOT_EXIST: u32 = 1 as u32;
pub const HOST_TWT_PAUSE_STATUS_INVALID_PARAM: u32 = 2 as u32;
pub const HOST_TWT_PAUSE_STATUS_DIALOG_ID_BUSY: u32 = 3 as u32;
pub const HOST_TWT_PAUSE_STATUS_NO_RESOURCE: u32 = 4 as u32;
pub const HOST_TWT_PAUSE_STATUS_NO_ACK: u32 = 5 as u32;
pub const HOST_TWT_PAUSE_STATUS_UNKNOWN_ERROR: u32 = 6 as u32;
pub const HOST_TWT_PAUSE_STATUS_ALREADY_PAUSED: u32 = 7 as u32;
pub const HOST_TWT_PAUSE_STATUS_CHAN_SW_IN_PROGRESS: u32 = 8 as u32;
pub const HOST_TWT_PAUSE_STATUS_ROAM_IN_PROGRESS: u32 = 9 as u32;
pub const HOST_TWT_PAUSE_STATUS_SCAN_IN_PROGRESS: u32 = 10 as u32;

// enum HOST_TWT_RESUME_STATUS
pub const HOST_TWT_RESUME_STATUS_OK: u32 = 0 as u32;
pub const HOST_TWT_RESUME_STATUS_DIALOG_ID_NOT_EXIST: u32 = 1 as u32;
pub const HOST_TWT_RESUME_STATUS_INVALID_PARAM: u32 = 2 as u32;
pub const HOST_TWT_RESUME_STATUS_DIALOG_ID_BUSY: u32 = 3 as u32;
pub const HOST_TWT_RESUME_STATUS_NOT_PAUSED: u32 = 4 as u32;
pub const HOST_TWT_RESUME_STATUS_NO_RESOURCE: u32 = 5 as u32;
pub const HOST_TWT_RESUME_STATUS_NO_ACK: u32 = 6 as u32;
pub const HOST_TWT_RESUME_STATUS_UNKNOWN_ERROR: u32 = 7 as u32;
pub const HOST_TWT_RESUME_STATUS_CHAN_SW_IN_PROGRESS: u32 = 8 as u32;
pub const HOST_TWT_RESUME_STATUS_ROAM_IN_PROGRESS: u32 = 9 as u32;
pub const HOST_TWT_RESUME_STATUS_SCAN_IN_PROGRESS: u32 = 10 as u32;

// enum HTC_ENDPOINT_ID
pub const ENDPOINT_UNUSED: i32 = -1 as i32;
pub const ENDPOINT_0: i32 = 0 as i32;
pub const ENDPOINT_1: i32 = 1 as i32;
pub const ENDPOINT_2: i32 = 2 as i32;
pub const ENDPOINT_3: i32 = 3 as i32;
pub const ENDPOINT_4: i32 = 4 as i32;
pub const ENDPOINT_5: i32 = 5 as i32;
pub const ENDPOINT_6: i32 = 6 as i32;
pub const ENDPOINT_7: i32 = 7 as i32;
pub const ENDPOINT_8: i32 = 8 as i32;
pub const ENDPOINT_MAX: i32 = 9 as i32;

// enum HTC_SEND_QUEUE_RESULT
pub const HTC_SEND_QUEUE_OK: u32 = 0 as u32;
pub const HTC_SEND_QUEUE_DROP: u32 = 1 as u32;

// enum QDF_DP_TRACE_ID
pub const QDF_DP_TRACE_INVALID: u32 = 0 as u32;
pub const QDF_DP_TRACE_DROP_PACKET_RECORD: u32 = 1 as u32;
pub const QDF_DP_TRACE_EAPOL_PACKET_RECORD: u32 = 2 as u32;
pub const QDF_DP_TRACE_DHCP_PACKET_RECORD: u32 = 3 as u32;
pub const QDF_DP_TRACE_ARP_PACKET_RECORD: u32 = 4 as u32;
pub const QDF_DP_TRACE_MGMT_PACKET_RECORD: u32 = 5 as u32;
pub const QDF_DP_TRACE_EVENT_RECORD: u32 = 6 as u32;
pub const QDF_DP_TRACE_BASE_VERBOSITY: u32 = 7 as u32;
pub const QDF_DP_TRACE_ICMP_PACKET_RECORD: u32 = 8 as u32;
pub const QDF_DP_TRACE_ICMPv6_PACKET_RECORD: u32 = 9 as u32;
pub const QDF_DP_TRACE_HDD_TX_TIMEOUT: u32 = 10 as u32;
pub const QDF_DP_TRACE_HDD_SOFTAP_TX_TIMEOUT: u32 = 11 as u32;
pub const QDF_DP_TRACE_TX_CREDIT_RECORD: u32 = 12 as u32;
pub const QDF_DP_TRACE_ULTRA_LOW_VERBOSITY: u32 = 13 as u32;
pub const QDF_DP_TRACE_TX_PACKET_RECORD: u32 = 14 as u32;
pub const QDF_DP_TRACE_RX_PACKET_RECORD: u32 = 15 as u32;
pub const QDF_DP_TRACE_HDD_TX_PACKET_RECORD: u32 = 16 as u32;
pub const QDF_DP_TRACE_HDD_RX_PACKET_RECORD: u32 = 17 as u32;
pub const QDF_DP_TRACE_LI_DP_TX_PACKET_RECORD: u32 = 18 as u32;
pub const QDF_DP_TRACE_LI_DP_RX_PACKET_RECORD: u32 = 19 as u32;
pub const QDF_DP_TRACE_LI_DP_FREE_PACKET_PTR_RECORD: u32 = 20 as u32;
pub const QDF_DP_TRACE_FREE_PACKET_PTR_RECORD: u32 = 21 as u32;
pub const QDF_DP_TRACE_LOW_VERBOSITY: u32 = 22 as u32;
pub const QDF_DP_TRACE_HDD_TX_PACKET_PTR_RECORD: u32 = 23 as u32;
pub const QDF_DP_TRACE_TX_PACKET_PTR_RECORD: u32 = 24 as u32;
pub const QDF_DP_TRACE_LI_DP_TX_PACKET_PTR_RECORD: u32 = 25 as u32;
pub const QDF_DP_TRACE_RX_PACKET_PTR_RECORD: u32 = 26 as u32;
pub const QDF_DP_TRACE_RX_HDD_PACKET_PTR_RECORD: u32 = 27 as u32;
pub const QDF_DP_TRACE_CE_PACKET_PTR_RECORD: u32 = 28 as u32;
pub const QDF_DP_TRACE_CE_FAST_PACKET_PTR_RECORD: u32 = 29 as u32;
pub const QDF_DP_TRACE_CE_FAST_PACKET_ERR_RECORD: u32 = 30 as u32;
pub const QDF_DP_TRACE_RX_HTT_PACKET_PTR_RECORD: u32 = 31 as u32;
pub const QDF_DP_TRACE_RX_OFFLOAD_HTT_PACKET_PTR_RECORD: u32 = 32 as u32;
pub const QDF_DP_TRACE_RX_LI_DP_PACKET_PTR_RECORD: u32 = 33 as u32;
pub const QDF_DP_TRACE_MED_VERBOSITY: u32 = 34 as u32;
pub const QDF_DP_TRACE_TXRX_QUEUE_PACKET_PTR_RECORD: u32 = 35 as u32;
pub const QDF_DP_TRACE_TXRX_PACKET_PTR_RECORD: u32 = 36 as u32;
pub const QDF_DP_TRACE_TXRX_FAST_PACKET_PTR_RECORD: u32 = 37 as u32;
pub const QDF_DP_TRACE_HTT_PACKET_PTR_RECORD: u32 = 38 as u32;
pub const QDF_DP_TRACE_HTC_PACKET_PTR_RECORD: u32 = 39 as u32;
pub const QDF_DP_TRACE_HIF_PACKET_PTR_RECORD: u32 = 40 as u32;
pub const QDF_DP_TRACE_RX_TXRX_PACKET_PTR_RECORD: u32 = 41 as u32;
pub const QDF_DP_TRACE_LI_DP_NULL_RX_PACKET_RECORD: u32 = 42 as u32;
pub const QDF_DP_TRACE_HIGH_VERBOSITY: u32 = 43 as u32;
pub const QDF_DP_TRACE_MAX: u32 = 44 as u32;

// enum QDF_GLOBAL_MODE
pub const QDF_GLOBAL_MISSION_MODE: u32 = 0 as u32;
pub const QDF_GLOBAL_WALTEST_MODE: u32 = 3 as u32;
pub const QDF_GLOBAL_MONITOR_MODE: u32 = 4 as u32;
pub const QDF_GLOBAL_FTM_MODE: u32 = 5 as u32;
pub const QDF_GLOBAL_IBSS_MODE: u32 = 6 as u32;
pub const QDF_GLOBAL_COLDBOOT_CALIB_MODE: u32 = 7 as u32;
pub const QDF_GLOBAL_EPPING_MODE: u32 = 8 as u32;
pub const QDF_GLOBAL_QVIT_MODE: u32 = 9 as u32;
pub const QDF_GLOBAL_FTM_COLDBOOT_CALIB_MODE: u32 = 10 as u32;
pub const QDF_GLOBAL_MAX_MODE: u32 = 11 as u32;

// enum QDF_MODULE_ID
pub const QDF_MODULE_ID_MIN: u32 = 0 as u32;
pub const QDF_MODULE_ID_TDLS: u32 = 0 as u32;
pub const QDF_MODULE_ID_ACS: u32 = 1 as u32;
pub const QDF_MODULE_ID_SCAN_SM: u32 = 2 as u32;
pub const QDF_MODULE_ID_SCANENTRY: u32 = 3 as u32;
pub const QDF_MODULE_ID_WDS: u32 = 4 as u32;
pub const QDF_MODULE_ID_ACTION: u32 = 5 as u32;
pub const QDF_MODULE_ID_ROAM: u32 = 6 as u32;
pub const QDF_MODULE_ID_INACT: u32 = 7 as u32;
pub const QDF_MODULE_ID_DOTH: u32 = 8 as u32;
pub const QDF_MODULE_ID_IQUE: u32 = 9 as u32;
pub const QDF_MODULE_ID_WME: u32 = 10 as u32;
pub const QDF_MODULE_ID_ACL: u32 = 11 as u32;
pub const QDF_MODULE_ID_WPA: u32 = 12 as u32;
pub const QDF_MODULE_ID_RADKEYS: u32 = 13 as u32;
pub const QDF_MODULE_ID_RADDUMP: u32 = 14 as u32;
pub const QDF_MODULE_ID_RADIUS: u32 = 15 as u32;
pub const QDF_MODULE_ID_DOT1XSM: u32 = 16 as u32;
pub const QDF_MODULE_ID_DOT1X: u32 = 17 as u32;
pub const QDF_MODULE_ID_POWER: u32 = 18 as u32;
pub const QDF_MODULE_ID_STATE: u32 = 19 as u32;
pub const QDF_MODULE_ID_OUTPUT: u32 = 20 as u32;
pub const QDF_MODULE_ID_SCAN: u32 = 21 as u32;
pub const QDF_MODULE_ID_AUTH: u32 = 22 as u32;
pub const QDF_MODULE_ID_ASSOC: u32 = 23 as u32;
pub const QDF_MODULE_ID_NODE: u32 = 24 as u32;
pub const QDF_MODULE_ID_ELEMID: u32 = 25 as u32;
pub const QDF_MODULE_ID_XRATE: u32 = 26 as u32;
pub const QDF_MODULE_ID_INPUT: u32 = 27 as u32;
pub const QDF_MODULE_ID_CRYPTO: u32 = 28 as u32;
pub const QDF_MODULE_ID_DUMPPKTS: u32 = 29 as u32;
pub const QDF_MODULE_ID_DEBUG: u32 = 30 as u32;
pub const QDF_MODULE_ID_MLME: u32 = 31 as u32;
pub const QDF_MODULE_ID_RRM: u32 = 32 as u32;
pub const QDF_MODULE_ID_WNM: u32 = 33 as u32;
pub const QDF_MODULE_ID_P2P_PROT: u32 = 34 as u32;
pub const QDF_MODULE_ID_PROXYARP: u32 = 35 as u32;
pub const QDF_MODULE_ID_L2TIF: u32 = 36 as u32;
pub const QDF_MODULE_ID_WIFIPOS: u32 = 37 as u32;
pub const QDF_MODULE_ID_WRAP: u32 = 38 as u32;
pub const QDF_MODULE_ID_DFS: u32 = 39 as u32;
pub const QDF_MODULE_ID_ATF: u32 = 40 as u32;
pub const QDF_MODULE_ID_SPLITMAC: u32 = 41 as u32;
pub const QDF_MODULE_ID_IOCTL: u32 = 42 as u32;
pub const QDF_MODULE_ID_NAC: u32 = 43 as u32;
pub const QDF_MODULE_ID_MESH: u32 = 44 as u32;
pub const QDF_MODULE_ID_MBO: u32 = 45 as u32;
pub const QDF_MODULE_ID_EXTIOCTL_CHANSWITCH: u32 = 46 as u32;
pub const QDF_MODULE_ID_EXTIOCTL_CHANSSCAN: u32 = 47 as u32;
pub const QDF_MODULE_ID_TLSHIM: u32 = 48 as u32;
pub const QDF_MODULE_ID_WMI: u32 = 49 as u32;
pub const QDF_MODULE_ID_HTT: u32 = 50 as u32;
pub const QDF_MODULE_ID_HDD: u32 = 51 as u32;
pub const QDF_MODULE_ID_SME: u32 = 52 as u32;
pub const QDF_MODULE_ID_PE: u32 = 53 as u32;
pub const QDF_MODULE_ID_WMA: u32 = 54 as u32;
pub const QDF_MODULE_ID_SYS: u32 = 55 as u32;
pub const QDF_MODULE_ID_QDF: u32 = 56 as u32;
pub const QDF_MODULE_ID_SAP: u32 = 57 as u32;
pub const QDF_MODULE_ID_HDD_SOFTAP: u32 = 58 as u32;
pub const QDF_MODULE_ID_HDD_DATA: u32 = 59 as u32;
pub const QDF_MODULE_ID_HDD_SAP_DATA: u32 = 60 as u32;
pub const QDF_MODULE_ID_HIF: u32 = 61 as u32;
pub const QDF_MODULE_ID_HTC: u32 = 62 as u32;
pub const QDF_MODULE_ID_TXRX: u32 = 63 as u32;
pub const QDF_MODULE_ID_QDF_DEVICE: u32 = 64 as u32;
pub const QDF_MODULE_ID_CFG: u32 = 65 as u32;
pub const QDF_MODULE_ID_BMI: u32 = 66 as u32;
pub const QDF_MODULE_ID_EPPING: u32 = 67 as u32;
pub const QDF_MODULE_ID_QVIT: u32 = 68 as u32;
pub const QDF_MODULE_ID_DP: u32 = 69 as u32;
pub const QDF_MODULE_ID_HAL: u32 = 70 as u32;
pub const QDF_MODULE_ID_SOC: u32 = 71 as u32;
pub const QDF_MODULE_ID_OS_IF: u32 = 72 as u32;
pub const QDF_MODULE_ID_TARGET_IF: u32 = 73 as u32;
pub const QDF_MODULE_ID_SCHEDULER: u32 = 74 as u32;
pub const QDF_MODULE_ID_MGMT_TXRX: u32 = 75 as u32;
pub const QDF_MODULE_ID_SERIALIZATION: u32 = 76 as u32;
pub const QDF_MODULE_ID_PMO: u32 = 77 as u32;
pub const QDF_MODULE_ID_P2P: u32 = 78 as u32;
pub const QDF_MODULE_ID_POLICY_MGR: u32 = 79 as u32;
pub const QDF_MODULE_ID_CONFIG: u32 = 80 as u32;
pub const QDF_MODULE_ID_REGULATORY: u32 = 81 as u32;
pub const QDF_MODULE_ID_SA_API: u32 = 82 as u32;
pub const QDF_MODULE_ID_NAN: u32 = 83 as u32;
pub const QDF_MODULE_ID_OFFCHAN_TXRX: u32 = 84 as u32;
pub const QDF_MODULE_ID_SON: u32 = 85 as u32;
pub const QDF_MODULE_ID_SPECTRAL: u32 = 86 as u32;
pub const QDF_MODULE_ID_OBJ_MGR: u32 = 87 as u32;
pub const QDF_MODULE_ID_NSS: u32 = 88 as u32;
pub const QDF_MODULE_ID_ROAM_DEBUG: u32 = 89 as u32;
pub const QDF_MODULE_ID_CDP: u32 = 90 as u32;
pub const QDF_MODULE_ID_DIRECT_BUF_RX: u32 = 91 as u32;
pub const QDF_MODULE_ID_DISA: u32 = 92 as u32;
pub const QDF_MODULE_ID_GREEN_AP: u32 = 93 as u32;
pub const QDF_MODULE_ID_FTM: u32 = 94 as u32;
pub const QDF_MODULE_ID_FD: u32 = 95 as u32;
pub const QDF_MODULE_ID_OCB: u32 = 96 as u32;
pub const QDF_MODULE_ID_IPA: u32 = 97 as u32;
pub const QDF_MODULE_ID_CP_STATS: u32 = 98 as u32;
pub const QDF_MODULE_ID_ACTION_OUI: u32 = 99 as u32;
pub const QDF_MODULE_ID_TARGET: u32 = 100 as u32;
pub const QDF_MODULE_ID_MBSSIE: u32 = 101 as u32;
pub const QDF_MODULE_ID_FWOL: u32 = 102 as u32;
pub const QDF_MODULE_ID_SM_ENGINE: u32 = 103 as u32;
pub const QDF_MODULE_ID_CMN_MLME: u32 = 104 as u32;
pub const QDF_MODULE_ID_BSSCOLOR: u32 = 105 as u32;
pub const QDF_MODULE_ID_CFR: u32 = 106 as u32;
pub const QDF_MODULE_ID_DP_TX_CAPTURE: u32 = 107 as u32;
pub const QDF_MODULE_ID_INTEROP_ISSUES_AP: u32 = 108 as u32;
pub const QDF_MODULE_ID_DENYLIST_MGR: u32 = 109 as u32;
pub const QDF_MODULE_ID_QLD: u32 = 110 as u32;
pub const QDF_MODULE_ID_DYNAMIC_MODE_CHG: u32 = 111 as u32;
pub const QDF_MODULE_ID_COEX: u32 = 112 as u32;
pub const QDF_MODULE_ID_FTM_TIME_SYNC: u32 = 113 as u32;
pub const QDF_MODULE_ID_PKT_CAPTURE: u32 = 114 as u32;
pub const QDF_MODULE_ID_MON_FILTER: u32 = 115 as u32;
pub const QDF_MODULE_ID_DCS: u32 = 116 as u32;
pub const QDF_MODULE_ID_RPTR: u32 = 117 as u32;
pub const QDF_MODULE_ID_6GHZ: u32 = 118 as u32;
pub const QDF_MODULE_ID_IOT_SIM: u32 = 119 as u32;
pub const QDF_MODULE_ID_IFMGR: u32 = 120 as u32;
pub const QDF_MODULE_ID_MSCS: u32 = 121 as u32;
pub const QDF_MODULE_ID_GPIO: u32 = 122 as u32;
pub const QDF_MODULE_ID_DIAG: u32 = 123 as u32;
pub const QDF_MODULE_ID_DP_INIT: u32 = 124 as u32;
pub const QDF_MODULE_ID_DP_TX: u32 = 125 as u32;
pub const QDF_MODULE_ID_DP_RX: u32 = 126 as u32;
pub const QDF_MODULE_ID_DP_STATS: u32 = 127 as u32;
pub const QDF_MODULE_ID_DP_HTT: u32 = 128 as u32;
pub const QDF_MODULE_ID_DP_PEER: u32 = 129 as u32;
pub const QDF_MODULE_ID_DP_RX_ERROR: u32 = 130 as u32;
pub const QDF_MODULE_ID_DP_HTT_TX_STATS: u32 = 131 as u32;
pub const QDF_MODULE_ID_DP_RX_MON_STATUS: u32 = 132 as u32;
pub const QDF_MODULE_ID_DP_RX_MON_DEST: u32 = 133 as u32;
pub const QDF_MODULE_ID_DP_REO: u32 = 134 as u32;
pub const QDF_MODULE_ID_DP_TX_COMP: u32 = 135 as u32;
pub const QDF_MODULE_ID_DP_VDEV: u32 = 136 as u32;
pub const QDF_MODULE_ID_DP_CDP: u32 = 137 as u32;
pub const QDF_MODULE_ID_TSO: u32 = 138 as u32;
pub const QDF_MODULE_ID_ME: u32 = 139 as u32;
pub const QDF_MODULE_ID_QWRAP: u32 = 140 as u32;
pub const QDF_MODULE_ID_DBDC_REP: u32 = 141 as u32;
pub const QDF_MODULE_ID_EXT_AP: u32 = 142 as u32;
pub const QDF_MODULE_ID_MLO: u32 = 143 as u32;
pub const QDF_MODULE_ID_MLOIE: u32 = 144 as u32;
pub const QDF_MODULE_ID_MBSS: u32 = 145 as u32;
pub const QDF_MODULE_ID_MON: u32 = 146 as u32;
pub const QDF_MODULE_ID_MGMT_RX_REO: u32 = 147 as u32;
pub const QDF_MODULE_ID_AFC: u32 = 148 as u32;
pub const QDF_MODULE_ID_WIFI_RADAR: u32 = 149 as u32;
pub const QDF_MODULE_ID_TWT: u32 = 150 as u32;
pub const QDF_MODULE_ID_DP_UMAC_RESET: u32 = 151 as u32;
pub const QDF_MODULE_ID_WLAN_PRE_CAC: u32 = 152 as u32;
pub const QDF_MODULE_ID_T2LM: u32 = 153 as u32;
pub const QDF_MODULE_ID_DP_SAWF: u32 = 154 as u32;
pub const QDF_MODULE_ID_SCS: u32 = 155 as u32;
pub const QDF_MODULE_ID_COAP: u32 = 156 as u32;
pub const QDF_MODULE_ID_QMI: u32 = 157 as u32;
pub const QDF_MODULE_ID_SOUNDING: u32 = 158 as u32;
pub const QDF_MODULE_ID_SAWF: u32 = 159 as u32;
pub const QDF_MODULE_ID_EPCS: u32 = 160 as u32;
pub const QDF_MODULE_ID_LL_SAP: u32 = 161 as u32;
pub const QDF_MODULE_ID_COHOSTED_BSS: u32 = 162 as u32;
pub const QDF_MODULE_ID_TELEMETRY_AGENT: u32 = 163 as u32;
pub const QDF_MODULE_ID_RF_PATH_SWITCH: u32 = 164 as u32;
pub const QDF_MODULE_ID_MGMT_RX_SRNG: u32 = 165 as u32;
pub const QDF_MODULE_ID_ANY: u32 = 166 as u32;
pub const QDF_MODULE_ID_MAX: u32 = 167 as u32;

// enum QDF_OPMODE
pub const QDF_STA_MODE: u32 = 0 as u32;
pub const QDF_SAP_MODE: u32 = 1 as u32;
pub const QDF_P2P_CLIENT_MODE: u32 = 2 as u32;
pub const QDF_P2P_GO_MODE: u32 = 3 as u32;
pub const QDF_FTM_MODE: u32 = 4 as u32;
pub const QDF_IBSS_MODE: u32 = 5 as u32;
pub const QDF_MONITOR_MODE: u32 = 6 as u32;
pub const QDF_P2P_DEVICE_MODE: u32 = 7 as u32;
pub const QDF_OCB_MODE: u32 = 8 as u32;
pub const QDF_EPPING_MODE: u32 = 9 as u32;
pub const QDF_QVIT_MODE: u32 = 10 as u32;
pub const QDF_NDI_MODE: u32 = 11 as u32;
pub const QDF_WDS_MODE: u32 = 12 as u32;
pub const QDF_BTAMP_MODE: u32 = 13 as u32;
pub const QDF_AHDEMO_MODE: u32 = 14 as u32;
pub const QDF_TDLS_MODE: u32 = 15 as u32;
pub const QDF_NAN_DISC_MODE: u32 = 16 as u32;
pub const QDF_PASSTHRU_MODE: u32 = 17 as u32;
pub const QDF_MAX_NO_OF_MODE: u32 = 18 as u32;

// enum QDF_STATUS
pub const QDF_STATUS_SUCCESS: u32 = 0 as u32;
pub const QDF_STATUS_E_RESOURCES: u32 = 1 as u32;
pub const QDF_STATUS_E_NOMEM: u32 = 2 as u32;
pub const QDF_STATUS_E_AGAIN: u32 = 3 as u32;
pub const QDF_STATUS_E_INVAL: u32 = 4 as u32;
pub const QDF_STATUS_E_FAULT: u32 = 5 as u32;
pub const QDF_STATUS_E_ALREADY: u32 = 6 as u32;
pub const QDF_STATUS_E_BADMSG: u32 = 7 as u32;
pub const QDF_STATUS_E_BUSY: u32 = 8 as u32;
pub const QDF_STATUS_E_CANCELED: u32 = 9 as u32;
pub const QDF_STATUS_E_ABORTED: u32 = 10 as u32;
pub const QDF_STATUS_E_NOSUPPORT: u32 = 11 as u32;
pub const QDF_STATUS_E_PERM: u32 = 12 as u32;
pub const QDF_STATUS_E_EMPTY: u32 = 13 as u32;
pub const QDF_STATUS_E_EXISTS: u32 = 14 as u32;
pub const QDF_STATUS_E_TIMEOUT: u32 = 15 as u32;
pub const QDF_STATUS_E_FAILURE: u32 = 16 as u32;
pub const QDF_STATUS_E_NOENT: u32 = 17 as u32;
pub const QDF_STATUS_E_E2BIG: u32 = 18 as u32;
pub const QDF_STATUS_E_NOSPC: u32 = 19 as u32;
pub const QDF_STATUS_E_ADDRNOTAVAIL: u32 = 20 as u32;
pub const QDF_STATUS_E_ENXIO: u32 = 21 as u32;
pub const QDF_STATUS_E_NETDOWN: u32 = 22 as u32;
pub const QDF_STATUS_E_IO: u32 = 23 as u32;
pub const QDF_STATUS_E_PENDING: u32 = 24 as u32;
pub const QDF_STATUS_E_NETRESET: u32 = 25 as u32;
pub const QDF_STATUS_E_SIG: u32 = 26 as u32;
pub const QDF_STATUS_E_PROTO: u32 = 27 as u32;
pub const QDF_STATUS_NOT_INITIALIZED: u32 = 28 as u32;
pub const QDF_STATUS_E_NULL_VALUE: u32 = 29 as u32;
pub const QDF_STATUS_HEARTBEAT_TMOUT: u32 = 30 as u32;
pub const QDF_STATUS_NTH_BEACON_DELIVERY: u32 = 31 as u32;
pub const QDF_STATUS_CSR_WRONG_STATE: u32 = 32 as u32;
pub const QDF_STATUS_FT_PREAUTH_KEY_SUCCESS: u32 = 33 as u32;
pub const QDF_STATUS_FT_PREAUTH_KEY_FAILED: u32 = 34 as u32;
pub const QDF_STATUS_CMD_NOT_QUEUED: u32 = 35 as u32;
pub const QDF_STATUS_FW_MSG_TIMEDOUT: u32 = 36 as u32;
pub const QDF_STATUS_E_USB_ERROR: u32 = 37 as u32;
pub const QDF_STATUS_MAXCOMP_FAIL: u32 = 38 as u32;
pub const QDF_STATUS_COMP_DISABLED: u32 = 39 as u32;
pub const QDF_STATUS_COMP_ASYNC: u32 = 40 as u32;
pub const QDF_STATUS_CRYPTO_PN_ERROR: u32 = 41 as u32;
pub const QDF_STATUS_CRYPTO_MIC_FAILURE: u32 = 42 as u32;
pub const QDF_STATUS_CRYPTO_ENCRYPT_FAILED: u32 = 43 as u32;
pub const QDF_STATUS_CRYPTO_DECRYPT_FAILED: u32 = 44 as u32;
pub const QDF_STATUS_E_DEFRAG_ERROR: u32 = 45 as u32;
pub const QDF_STATUS_E_RANGE: u32 = 46 as u32;
pub const QDF_STATUS_E_GRO_DROP: u32 = 47 as u32;
pub const QDF_STATUS_E_RESTART: u32 = 48 as u32;
pub const QDF_STATUS_FILT_REQ_ERROR: u32 = 49 as u32;
pub const QDF_STATUS_TDLS_MLO_SYNC: u32 = 50 as u32;
pub const QDF_STATUS_CRYPTO_INVALID_KEYLEN: u32 = 51 as u32;
pub const QDF_STATUS_CRYPTO_INVALID_KEYID: u32 = 52 as u32;
pub const QDF_STATUS_CRYPTO_INVALID_CIPHERTYPE: u32 = 53 as u32;
pub const QDF_STATUS_INVALID_ASSOCID: u32 = 54 as u32;
pub const QDF_STATUS_MAX_VHT_STREAMS: u32 = 55 as u32;
pub const QDF_STATUS_NO_OVERLAP_LEGACY_RATES: u32 = 56 as u32;
pub const QDF_STATUS_MAX: u32 = 57 as u32;

// enum QDF_TIMER_TYPE
pub const QDF_TIMER_TYPE_SW: u32 = 0 as u32;
pub const QDF_TIMER_TYPE_WAKE_APPS: u32 = 1 as u32;
pub const QDF_TIMER_TYPE_SW_SPIN: u32 = 2 as u32;

// enum QDF_TRACE_LEVEL
pub const QDF_TRACE_LEVEL_NONE: u32 = 0 as u32;
pub const QDF_TRACE_LEVEL_FATAL: u32 = 1 as u32;
pub const QDF_TRACE_LEVEL_ERROR: u32 = 2 as u32;
pub const QDF_TRACE_LEVEL_WARN: u32 = 3 as u32;
pub const QDF_TRACE_LEVEL_INFO: u32 = 4 as u32;
pub const QDF_TRACE_LEVEL_INFO_HIGH: u32 = 5 as u32;
pub const QDF_TRACE_LEVEL_INFO_MED: u32 = 6 as u32;
pub const QDF_TRACE_LEVEL_INFO_LOW: u32 = 7 as u32;
pub const QDF_TRACE_LEVEL_DEBUG: u32 = 8 as u32;
pub const QDF_TRACE_LEVEL_TRACE: u32 = 9 as u32;
pub const QDF_TRACE_LEVEL_ALL: u32 = 10 as u32;
pub const QDF_TRACE_LEVEL_MAX: u32 = 11 as u32;

// enum RX_OFFLOAD
pub const CFG_LRO_ENABLED: u32 = 1 as u32;
pub const CFG_GRO_ENABLED: u32 = 2 as u32;

// enum TWT_OPERATION
pub const TWT_OPERATION_INDIVIDUAL: u32 = 0 as u32;
pub const TWT_OPERATION_BROADCAST: u32 = 1 as u32;

// enum TWT_ROLE
pub const TWT_ROLE_REQUESTOR: u32 = 0 as u32;
pub const TWT_ROLE_RESPONDER: u32 = 1 as u32;

// enum WLAN_DEV_TYPE
pub const WLAN_DEV_DA: u32 = 0 as u32;
pub const WLAN_DEV_OL: u32 = 1 as u32;
pub const WLAN_DEV_INVALID: u32 = 3 as u32;

// enum WMI_HOST_WLAN_PHY_MODE
pub const WMI_HOST_MODE_11A: u32 = 0 as u32;
pub const WMI_HOST_MODE_11G: u32 = 1 as u32;
pub const WMI_HOST_MODE_11B: u32 = 2 as u32;
pub const WMI_HOST_MODE_11GONLY: u32 = 3 as u32;
pub const WMI_HOST_MODE_11NA_HT20: u32 = 4 as u32;
pub const WMI_HOST_MODE_11NG_HT20: u32 = 5 as u32;
pub const WMI_HOST_MODE_11NA_HT40: u32 = 6 as u32;
pub const WMI_HOST_MODE_11NG_HT40: u32 = 7 as u32;
pub const WMI_HOST_MODE_11AC_VHT20: u32 = 8 as u32;
pub const WMI_HOST_MODE_11AC_VHT40: u32 = 9 as u32;
pub const WMI_HOST_MODE_11AC_VHT80: u32 = 10 as u32;
pub const WMI_HOST_MODE_11AC_VHT20_2G: u32 = 11 as u32;
pub const WMI_HOST_MODE_11AC_VHT40_2G: u32 = 12 as u32;
pub const WMI_HOST_MODE_11AC_VHT80_2G: u32 = 13 as u32;
pub const WMI_HOST_MODE_11AC_VHT80_80: u32 = 14 as u32;
pub const WMI_HOST_MODE_11AC_VHT160: u32 = 15 as u32;
pub const WMI_HOST_MODE_11AX_HE20: u32 = 16 as u32;
pub const WMI_HOST_MODE_11AX_HE40: u32 = 17 as u32;
pub const WMI_HOST_MODE_11AX_HE80: u32 = 18 as u32;
pub const WMI_HOST_MODE_11AX_HE80_80: u32 = 19 as u32;
pub const WMI_HOST_MODE_11AX_HE160: u32 = 20 as u32;
pub const WMI_HOST_MODE_11AX_HE20_2G: u32 = 21 as u32;
pub const WMI_HOST_MODE_11AX_HE40_2G: u32 = 22 as u32;
pub const WMI_HOST_MODE_11AX_HE80_2G: u32 = 23 as u32;
pub const WMI_HOST_MODE_11BE_EHT20: u32 = 24 as u32;
pub const WMI_HOST_MODE_11BE_EHT40: u32 = 25 as u32;
pub const WMI_HOST_MODE_11BE_EHT80: u32 = 26 as u32;
pub const WMI_HOST_MODE_11BE_EHT160: u32 = 28 as u32;
pub const WMI_HOST_MODE_11BE_EHT320: u32 = 30 as u32;
pub const WMI_HOST_MODE_11BE_EHT20_2G: u32 = 31 as u32;
pub const WMI_HOST_MODE_11BE_EHT40_2G: u32 = 32 as u32;
pub const WMI_HOST_MODE_UNKNOWN: u32 = 33 as u32;
pub const WMI_HOST_MODE_MAX: u32 = 33 as u32;

// enum band_info
pub const BAND_ALL: u32 = 0 as u32;
pub const BAND_2G: u32 = 1 as u32;
pub const BAND_5G: u32 = 2 as u32;
pub const BAND_UNKNOWN: u32 = 3 as u32;

// enum bbm_non_per_flag
pub const BBM_APPS_RESUME: u32 = 0 as u32;
pub const BBM_APPS_SUSPEND: u32 = 1 as u32;
pub const BBM_FLAG_MAX: u32 = 2 as u32;

// enum bbm_policy
pub const BBM_DRIVER_MODE_POLICY: u32 = 0 as u32;
pub const BBM_TPUT_POLICY: u32 = 1 as u32;
pub const BBM_USER_POLICY: u32 = 2 as u32;
pub const BBM_NON_PERSISTENT_POLICY: u32 = 3 as u32;
pub const BBM_SELECT_TABLE_POLICY: u32 = 4 as u32;
pub const BBM_INTF_MODE_POLICY: u32 = 5 as u32;
pub const BBM_MAX_POLICY: u32 = 6 as u32;

// enum bss_intf_state
pub const BSS_INTF_STOP: u32 = 0 as u32;
pub const BSS_INTF_START: u32 = 1 as u32;

// enum bus_bw_level
pub const BUS_BW_LEVEL_NONE: u32 = 0 as u32;
pub const BUS_BW_LEVEL_1: u32 = 1 as u32;
pub const BUS_BW_LEVEL_2: u32 = 2 as u32;
pub const BUS_BW_LEVEL_3: u32 = 3 as u32;
pub const BUS_BW_LEVEL_4: u32 = 4 as u32;
pub const BUS_BW_LEVEL_5: u32 = 5 as u32;
pub const BUS_BW_LEVEL_6: u32 = 6 as u32;
pub const BUS_BW_LEVEL_7: u32 = 7 as u32;
pub const BUS_BW_LEVEL_8: u32 = 8 as u32;
pub const BUS_BW_LEVEL_9: u32 = 9 as u32;
pub const BUS_BW_LEVEL_MAX: u32 = 10 as u32;

// enum cdp_dp_cfg
pub const cfg_dp_enable_data_stall: u32 = 0 as u32;
pub const cfg_dp_enable_p2p_ip_tcp_udp_checksum_offload: u32 = 1 as u32;
pub const cfg_dp_enable_nan_ip_tcp_udp_checksum_offload: u32 = 2 as u32;
pub const cfg_dp_enable_ip_tcp_udp_checksum_offload: u32 = 3 as u32;
pub const cfg_dp_disable_legacy_mode_csum_offload: u32 = 4 as u32;
pub const cfg_dp_tso_enable: u32 = 5 as u32;
pub const cfg_dp_lro_enable: u32 = 6 as u32;
pub const cfg_dp_gro_enable: u32 = 7 as u32;
pub const cfg_dp_tc_based_dyn_gro_enable: u32 = 8 as u32;
pub const cfg_dp_tc_ingress_prio: u32 = 9 as u32;
pub const cfg_dp_sg_enable: u32 = 10 as u32;
pub const cfg_dp_tx_flow_start_queue_offset: u32 = 11 as u32;
pub const cfg_dp_tx_flow_stop_queue_threshold: u32 = 12 as u32;
pub const cfg_dp_ipa_uc_tx_buf_size: u32 = 13 as u32;
pub const cfg_dp_ipa_uc_tx_partition_base: u32 = 14 as u32;
pub const cfg_dp_ipa_uc_rx_ind_ring_count: u32 = 15 as u32;
pub const cfg_dp_enable_flow_steering: u32 = 16 as u32;
pub const cfg_dp_reorder_offload_supported: u32 = 17 as u32;
pub const cfg_dp_ce_classify_enable: u32 = 18 as u32;
pub const cfg_dp_disable_intra_bss_fwd: u32 = 19 as u32;
pub const cfg_dp_pktlog_buffer_size: u32 = 20 as u32;
pub const cfg_dp_wow_check_rx_pending: u32 = 21 as u32;
pub const cfg_dp_local_pkt_capture: u32 = 22 as u32;

// enum cdp_fisa_config_id
pub const CDP_FISA_HTT_RX_FISA_CFG: u32 = 0 as u32;
pub const CDP_FISA_HTT_RX_FSE_OP_CFG: u32 = 1 as u32;
pub const CDP_FISA_HTT_RX_FSE_SETUP_CFG: u32 = 2 as u32;

// enum cdp_fisa_stats_id
pub const CDP_FISA_STATS_ID_ERR_STATS: u32 = 0 as u32;
pub const CDP_FISA_STATS_ID_DUMP_HW_FST: u32 = 1 as u32;
pub const CDP_FISA_STATS_ID_DUMP_SW_FST: u32 = 2 as u32;

// enum cdp_flow_fst_operation
pub const CDP_FLOW_FST_ENTRY_ADD: u32 = 0 as u32;
pub const CDP_FLOW_FST_ENTRY_DEL: u32 = 1 as u32;
pub const CDP_FLOW_FST_RX_BYPASS_ENABLE: u32 = 2 as u32;
pub const CDP_FLOW_FST_RX_BYPASS_DISABLE: u32 = 3 as u32;

// enum cdp_pdev_param_type
pub const CDP_CONFIG_DEBUG_SNIFFER: u32 = 0 as u32;
pub const CDP_CONFIG_BPR_ENABLE: u32 = 1 as u32;
pub const CDP_CONFIG_PRIMARY_RADIO: u32 = 2 as u32;
pub const CDP_CONFIG_ENABLE_PERPKT_TXSTATS: u32 = 3 as u32;
pub const CDP_CONFIG_IGMPMLD_OVERRIDE: u32 = 4 as u32;
pub const CDP_CONFIG_IGMPMLD_TID: u32 = 5 as u32;
pub const CDP_CONFIG_ARP_DBG_CONF: u32 = 6 as u32;
pub const CDP_CONFIG_CAPTURE_LATENCY: u32 = 7 as u32;
pub const CDP_INGRESS_STATS: u32 = 8 as u32;
pub const CDP_OSIF_DROP: u32 = 9 as u32;
pub const CDP_CONFIG_ENH_RX_CAPTURE: u32 = 10 as u32;
pub const CDP_CONFIG_ENH_TX_CAPTURE: u32 = 11 as u32;
pub const CDP_CONFIG_HMMC_TID_OVERRIDE: u32 = 12 as u32;
pub const CDP_CONFIG_HMMC_TID_VALUE: u32 = 13 as u32;
pub const CDP_CONFIG_TX_CAPTURE: u32 = 14 as u32;
pub const CDP_CHAN_NOISE_FLOOR: u32 = 15 as u32;
pub const CDP_CONFIG_VOW: u32 = 16 as u32;
pub const CDP_TIDQ_OVERRIDE: u32 = 17 as u32;
pub const CDP_TIDMAP_PRTY: u32 = 18 as u32;
pub const CDP_TX_PENDING: u32 = 19 as u32;
pub const CDP_FILTER_NEIGH_PEERS: u32 = 20 as u32;
pub const CDP_FILTER_UCAST_DATA: u32 = 21 as u32;
pub const CDP_FILTER_MCAST_DATA: u32 = 22 as u32;
pub const CDP_FILTER_NO_DATA: u32 = 23 as u32;
pub const CDP_CONFIG_BSS_COLOR: u32 = 24 as u32;
pub const CDP_SET_ATF_STATS_ENABLE: u32 = 25 as u32;
pub const CDP_CONFIG_SPECIAL_VAP: u32 = 26 as u32;
pub const CDP_RESET_SCAN_SPCL_VAP_STATS_ENABLE: u32 = 27 as u32;
pub const CDP_CONFIG_ENHANCED_STATS_ENABLE: u32 = 28 as u32;
pub const CDP_ISOLATION: u32 = 29 as u32;
pub const CDP_CONFIG_UNDECODED_METADATA_CAPTURE_ENABLE: u32 = 30 as u32;
pub const CDP_CONFIG_RXDMA_BUF_RING_SIZE: u32 = 31 as u32;
pub const CDP_CONFIG_DELAY_STATS: u32 = 32 as u32;
pub const CDP_CONFIG_MON_FCS_CAP: u32 = 33 as u32;

// enum cdp_peer_event
pub const CDP_PEER_EVENT_MAP: u32 = 0 as u32;
pub const CDP_PEER_EVENT_UNMAP: u32 = 1 as u32;

// enum cdp_peer_param_type
pub const CDP_CONFIG_NAWDS: u32 = 0 as u32;
pub const CDP_CONFIG_NAC: u32 = 1 as u32;
pub const CDP_CONFIG_ISOLATION: u32 = 2 as u32;
pub const CDP_CONFIG_IN_TWT: u32 = 3 as u32;
pub const CDP_CONFIG_MLD_PEER_VDEV: u32 = 4 as u32;
pub const CDP_CONFIG_PEER_FREQ: u32 = 5 as u32;
pub const CDP_CONFIG_PEER_DMS: u32 = 6 as u32;
pub const CDP_CONFIG_TX_PKT_INFO: u32 = 7 as u32;
pub const CDP_CONFIG_RX_PKT_INFO: u32 = 8 as u32;
pub const CDP_CONFIG_PEER_ASSOC_STATE: u32 = 9 as u32;

// enum cdp_peer_type
pub const CDP_INVALID_PEER_TYPE: u32 = 0 as u32;
pub const CDP_LINK_PEER_TYPE: u32 = 1 as u32;
pub const CDP_MLD_PEER_TYPE: u32 = 2 as u32;
pub const CDP_WILD_PEER_TYPE: u32 = 3 as u32;

// enum cdp_psoc_param_type
pub const CDP_ENABLE_RATE_STATS: u32 = 0 as u32;
pub const CDP_SET_NSS_CFG: u32 = 1 as u32;
pub const CDP_SET_PREFERRED_HW_MODE: u32 = 2 as u32;
pub const CDP_CFG_PEER_EXT_STATS: u32 = 3 as u32;
pub const CDP_IPA_ENABLE: u32 = 4 as u32;
pub const CDP_CFG_VDEV_STATS_HW_OFFLOAD: u32 = 5 as u32;
pub const CDP_SAWF_ENABLE: u32 = 6 as u32;
pub const CDP_UMAC_RST_SKEL_ENABLE: u32 = 7 as u32;
pub const CDP_SAWF_STATS: u32 = 8 as u32;
pub const CDP_UMAC_RESET_STATS: u32 = 9 as u32;
pub const CDP_CFG_RX_PEER_METADATA_VER: u32 = 10 as u32;
pub const CDP_TXRX_HAL_SOC_HDL: u32 = 11 as u32;
pub const CDP_CFG_TX_DESC_NUM: u32 = 12 as u32;
pub const CDP_CFG_TX_EXT_DESC_NUM: u32 = 13 as u32;
pub const CDP_CFG_TX_RING_SIZE: u32 = 14 as u32;
pub const CDP_CFG_TX_COMPL_RING_SIZE: u32 = 15 as u32;
pub const CDP_CFG_RX_SW_DESC_NUM: u32 = 16 as u32;
pub const CDP_CFG_REO_DST_RING_SIZE: u32 = 17 as u32;
pub const CDP_CFG_RXDMA_REFILL_RING_SIZE: u32 = 18 as u32;
pub const CDP_CFG_RX_REFILL_POOL_NUM: u32 = 19 as u32;
pub const CDP_CFG_FISA_PARAMS: u32 = 20 as u32;
pub const CDP_RX_PKT_TLV_SIZE: u32 = 21 as u32;
pub const CDP_CFG_AST_INDICATION_DISABLE: u32 = 22 as u32;
pub const CDP_CFG_GET_MLO_OPER_MODE: u32 = 23 as u32;
pub const CDP_CFG_PEER_JITTER_STATS: u32 = 24 as u32;
pub const CDP_CONFIG_DP_DEBUG_LOG: u32 = 25 as u32;
pub const CDP_FW_SUPPORT_ML_MON: u32 = 26 as u32;
pub const CDP_MONITOR_FLAG: u32 = 27 as u32;
pub const CDP_CFG_REO_RINGS_MAPPING: u32 = 28 as u32;
pub const CDP_SCAN_RADIO_SUPPORT: u32 = 29 as u32;
pub const CDP_VDEV_TX_NSS_SUPPORT: u32 = 30 as u32;
pub const CDP_DYN_RESOURCE_MGR_SUPPORT: u32 = 31 as u32;
pub const CDP_CFG_PASSTHRU_AMPDU_SUPPORT: u32 = 32 as u32;

// enum cdp_vdev_param_type
pub const CDP_ENABLE_NAWDS: u32 = 0 as u32;
pub const CDP_ENABLE_MCAST_EN: u32 = 1 as u32;
pub const CDP_ENABLE_WDS: u32 = 2 as u32;
pub const CDP_ENABLE_MEC: u32 = 3 as u32;
pub const CDP_ENABLE_DA_WAR: u32 = 4 as u32;
pub const CDP_ENABLE_PROXYSTA: u32 = 5 as u32;
pub const CDP_UPDATE_TDLS_FLAGS: u32 = 6 as u32;
pub const CDP_CFG_WDS_AGING_TIMER: u32 = 7 as u32;
pub const CDP_ENABLE_AP_BRIDGE: u32 = 8 as u32;
pub const CDP_ENABLE_CIPHER: u32 = 9 as u32;
pub const CDP_ENABLE_QWRAP_ISOLATION: u32 = 10 as u32;
pub const CDP_UPDATE_MULTIPASS: u32 = 11 as u32;
pub const CDP_TX_ENCAP_TYPE: u32 = 12 as u32;
pub const CDP_RX_DECAP_TYPE: u32 = 13 as u32;
pub const CDP_MESH_RX_FILTER: u32 = 14 as u32;
pub const CDP_TID_VDEV_PRTY: u32 = 15 as u32;
pub const CDP_TIDMAP_TBL_ID: u32 = 16 as u32;
pub const CDP_SAFEMODE: u32 = 17 as u32;
pub const CDP_DROP_UNENC: u32 = 18 as u32;
pub const CDP_ENABLE_IGMP_MCAST_EN: u32 = 19 as u32;
pub const CDP_ENABLE_HLOS_TID_OVERRIDE: u32 = 20 as u32;
pub const CDP_ENABLE_PEER_AUTHORIZE: u32 = 21 as u32;
pub const CDP_UPDATE_DSCP_TO_TID_MAP: u32 = 22 as u32;
pub const CDP_SET_MCAST_VDEV: u32 = 23 as u32;
pub const CDP_RESET_MLO_MCAST_VDEV: u32 = 24 as u32;
pub const CDP_SET_MCAST_VDEV_HW_UPDATE: u32 = 25 as u32;
pub const CDP_DROP_3ADDR_MCAST: u32 = 26 as u32;
pub const CDP_ENABLE_WRAP: u32 = 27 as u32;
pub const CDP_ENABLE_TRAFFIC_END_INDICATION: u32 = 28 as u32;
pub const CDP_VDEV_TX_TO_FW: u32 = 29 as u32;
pub const CDP_VDEV_SET_MAC_ADDR: u32 = 30 as u32;
pub const CDP_MONITOR_CHANNEL: u32 = 31 as u32;
pub const CDP_MONITOR_FREQUENCY: u32 = 32 as u32;
pub const CDP_EAPOL_OVER_CONTROL_PORT_DISABLE: u32 = 33 as u32;
pub const CDP_VDEV_SET_PASSTHRU_FREQ: u32 = 34 as u32;

// enum cds_driver_state
pub const CDS_DRIVER_STATE_UNINITIALIZED: u32 = 0 as u32;
pub const CDS_DRIVER_STATE_LOADED: u32 = 1 as u32;
pub const CDS_DRIVER_STATE_LOADING: u32 = 2 as u32;
pub const CDS_DRIVER_STATE_UNLOADING: u32 = 4 as u32;
pub const CDS_DRIVER_STATE_RECOVERING: u32 = 8 as u32;
pub const CDS_DRIVER_STATE_BAD: u32 = 16 as u32;
pub const CDS_DRIVER_STATE_FW_READY: u32 = 32 as u32;
pub const CDS_DRIVER_STATE_MODULE_STOP: u32 = 64 as u32;
pub const CDS_DRIVER_STATE_ASSERTING_TARGET: u32 = 128 as u32;
pub const CDS_DRIVER_STATE_PCIE_LINK_RESUME_FAIL: u32 = 512 as u32;

// enum channel_state
pub const CHANNEL_STATE_DISABLE: u32 = 0 as u32;
pub const CHANNEL_STATE_PASSIVE: u32 = 1 as u32;
pub const CHANNEL_STATE_DFS: u32 = 2 as u32;
pub const CHANNEL_STATE_ENABLE: u32 = 3 as u32;
pub const CHANNEL_STATE_INVALID: u32 = 4 as u32;

// enum coex_btc_chain_mode
pub const WLAN_COEX_BTC_CHAIN_MODE_SHARED: u32 = 0 as u32;
pub const WLAN_COEX_BTC_CHAIN_MODE_FDD: u32 = 1 as u32;
pub const WLAN_COEX_BTC_CHAIN_MODE_HYBRID: u32 = 2 as u32;
pub const WLAN_COEX_BTC_CHAIN_MODE_UNSETTLED: u32 = 255 as u32;

// enum coex_config_type
pub const COEX_CONFIG_BTC_CHAIN_MODE: u32 = 0 as u32;
pub const COEX_CONFIG_TYPE_MAX: u32 = 1 as u32;

// enum coex_dbam_comp_status
pub const COEX_DBAM_COMP_SUCCESS: u32 = 0 as u32;
pub const COEX_DBAM_COMP_NOT_SUPPORT: u32 = 1 as u32;
pub const COEX_DBAM_COMP_FAIL: u32 = 2 as u32;

// enum coex_dbam_config_mode
pub const COEX_DBAM_DISABLE: u32 = 0 as u32;
pub const COEX_DBAM_ENABLE: u32 = 1 as u32;
pub const COEX_DBAM_FORCE_ENABLE: u32 = 2 as u32;

// enum connectivity_stats_pkt_status
pub const PKT_TYPE_REQ: u32 = 0 as u32;
pub const PKT_TYPE_RSP: u32 = 1 as u32;
pub const PKT_TYPE_TX_DROPPED: u32 = 2 as u32;
pub const PKT_TYPE_RX_DROPPED: u32 = 3 as u32;
pub const PKT_TYPE_RX_DELIVERED: u32 = 4 as u32;
pub const PKT_TYPE_RX_REFUSED: u32 = 5 as u32;
pub const PKT_TYPE_TX_HOST_FW_SENT: u32 = 6 as u32;
pub const PKT_TYPE_TX_ACK_CNT: u32 = 7 as u32;
pub const PKT_TYPE_NONE: u32 = 8 as u32;

// enum cstats_dir
pub const CSTATS_DIR_TX: u32 = 0 as u32;
pub const CSTATS_DIR_RX: u32 = 1 as u32;
pub const CSTATS_DIR_INVAL: u32 = 2 as u32;

// enum cstats_pkt_status
pub const CSTATS_STATUS_INVALID: u32 = 0 as u32;
pub const CSTATS_TX_STATUS_OK: u32 = 1 as u32;
pub const CSTATS_TX_STATUS_FW_DISCARD: u32 = 2 as u32;
pub const CSTATS_TX_STATUS_NO_ACK: u32 = 3 as u32;
pub const CSTATS_TX_STATUS_DROP: u32 = 4 as u32;
pub const CSTATS_TX_STATUS_DOWNLOAD_SUCC: u32 = 5 as u32;
pub const CSTATS_TX_STATUS_DEFAULT: u32 = 6 as u32;

// enum cstats_pkt_type
pub const CSTATS_PKT_TYPE_INVALID: u32 = 0 as u32;
pub const CSTATS_EAPOL_M1: u32 = 1 as u32;
pub const CSTATS_EAPOL_M2: u32 = 2 as u32;
pub const CSTATS_EAPOL_M3: u32 = 3 as u32;
pub const CSTATS_EAPOL_M4: u32 = 4 as u32;
pub const CSTATS_DHCP_DISCOVER: u32 = 5 as u32;
pub const CSTATS_DHCP_OFFER: u32 = 6 as u32;
pub const CSTATS_DHCP_REQ: u32 = 7 as u32;
pub const CSTATS_DHCP_ACK: u32 = 8 as u32;
pub const CSTATS_DHCP_NACK: u32 = 9 as u32;
pub const CSTATS_DHCP_RELEASE: u32 = 10 as u32;
pub const CSTATS_DHCP_INFORM: u32 = 11 as u32;
pub const CSTATS_DHCP_DECLINE: u32 = 12 as u32;

// enum cstats_types
pub const CSTATS_HOST_TYPE: u32 = 0 as u32;
pub const CSTATS_FW_TYPE: u32 = 1 as u32;
pub const CSTATS_MAX_TYPE: u32 = 2 as u32;

// enum ctrl_rx_aggr_client_id
pub const CTRL_RX_AGGR_ID_WLM: u32 = 0 as u32;
pub const CTRL_RX_AGGR_ID_QDISK: u32 = 1 as u32;
pub const CTRL_RX_AGGR_ID_MAX: u32 = 2 as u32;

// enum data_stall_log_event_indicator
pub const DATA_STALL_LOG_INDICATOR_UNUSED: u32 = 0 as u32;
pub const DATA_STALL_LOG_INDICATOR_HOST_DRIVER: u32 = 1 as u32;
pub const DATA_STALL_LOG_INDICATOR_FIRMWARE: u32 = 2 as u32;
pub const DATA_STALL_LOG_INDICATOR_FRAMEWORK: u32 = 3 as u32;

// enum data_stall_log_event_type
pub const DATA_STALL_LOG_NONE: u32 = 0 as u32;
pub const DATA_STALL_LOG_FW_VDEV_PAUSE: u32 = 1 as u32;
pub const DATA_STALL_LOG_HWSCHED_CMD_FILTER: u32 = 2 as u32;
pub const DATA_STALL_LOG_HWSCHED_CMD_FLUSH: u32 = 3 as u32;
pub const DATA_STALL_LOG_FW_RX_REFILL_FAILED: u32 = 4 as u32;
pub const DATA_STALL_LOG_FW_RX_FCS_LEN_ERROR: u32 = 5 as u32;
pub const DATA_STALL_LOG_FW_WDOG_ERRORS: u32 = 6 as u32;
pub const DATA_STALL_LOG_BB_WDOG_ERROR: u32 = 7 as u32;
pub const DATA_STALL_LOG_POST_TIM_NO_TXRX_ERROR: u32 = 8 as u32;
pub const DATA_STALL_LOG_HOST_STA_TX_TIMEOUT: u32 = 256 as u32;
pub const DATA_STALL_LOG_HOST_SOFTAP_TX_TIMEOUT: u32 = 257 as u32;
pub const DATA_STALL_LOG_NUD_FAILURE: u32 = 258 as u32;

// enum data_stall_log_recovery_type
pub const DATA_STALL_LOG_RECOVERY_NONE: u32 = 0 as u32;
pub const DATA_STALL_LOG_RECOVERY_CONNECT_DISCONNECT: u32 = 1 as u32;
pub const DATA_STALL_LOG_RECOVERY_TRIGGER_PDR: u32 = 2 as u32;

// enum dhcp_nego_status
pub const DHCP_NEGO_STOP: u32 = 0 as u32;
pub const DHCP_NEGO_IN_PROGRESS: u32 = 1 as u32;

// enum dhcp_phase
pub const DHCP_PHASE_ACK: u32 = 0 as u32;
pub const DHCP_PHASE_DISCOVER: u32 = 1 as u32;
pub const DHCP_PHASE_OFFER: u32 = 2 as u32;
pub const DHCP_PHASE_REQUEST: u32 = 3 as u32;

// enum dp_ctxt_type
pub const DP_PDEV_TYPE: u32 = 0 as u32;
pub const DP_RX_RING_HIST_TYPE: u32 = 1 as u32;
pub const DP_RX_ERR_RING_HIST_TYPE: u32 = 2 as u32;
pub const DP_RX_REINJECT_RING_HIST_TYPE: u32 = 3 as u32;
pub const DP_TX_TCL_HIST_TYPE: u32 = 4 as u32;
pub const DP_TX_COMP_HIST_TYPE: u32 = 5 as u32;
pub const DP_FISA_RX_FT_TYPE: u32 = 6 as u32;
pub const DP_RX_REFILL_RING_HIST_TYPE: u32 = 7 as u32;
pub const DP_TX_HW_DESC_HIST_TYPE: u32 = 8 as u32;
pub const DP_MON_SOC_TYPE: u32 = 9 as u32;
pub const DP_MON_PDEV_TYPE: u32 = 10 as u32;
pub const DP_MON_STATUS_BUF_HIST_TYPE: u32 = 11 as u32;
pub const DP_CFG_EVENT_HIST_TYPE: u32 = 12 as u32;
pub const DP_MON_TX_DESC_POOL_TYPE: u32 = 13 as u32;
pub const DP_MON_RX_DESC_POOL_TYPE: u32 = 14 as u32;
pub const DP_STC_CONTEXT_TYPE: u32 = 15 as u32;
pub const DP_STC_SAMPLING_TABLE_TYPE: u32 = 16 as u32;
pub const DP_STC_RX_FLOW_TABLE_TYPE: u32 = 17 as u32;
pub const DP_STC_TX_FLOW_TABLE_TYPE: u32 = 18 as u32;
pub const DP_STC_CLASSIFIED_FLOW_TABLE_TYPE: u32 = 19 as u32;

// enum dp_fpm_status
pub const FLOW_MATCH_FOUND: u32 = 0 as u32;
pub const FLOW_MATCH_DO_NOT_FOUND: u32 = 1 as u32;
pub const FLOW_MATCH_SKIP: u32 = 2 as u32;
pub const FLOW_MATCH_FAIL: u32 = 3 as u32;

// enum dp_ft_action
pub const DP_FT_ADD: u32 = 0 as u32;
pub const DP_FT_DEL: u32 = 1 as u32;

// enum dp_htt_flow_fst_operation
pub const DP_HTT_FST_CACHE_OP_NONE: u32 = 0 as u32;
pub const DP_HTT_FST_CACHE_INVALIDATE_ENTRY: u32 = 1 as u32;
pub const DP_HTT_FST_CACHE_INVALIDATE_FULL: u32 = 2 as u32;
pub const DP_HTT_FST_ENABLE: u32 = 3 as u32;
pub const DP_HTT_FST_DISABLE: u32 = 4 as u32;

// enum dp_mic_work_status
pub const DP_MIC_UNINITIALIZED: u32 = 0 as u32;
pub const DP_MIC_INITIALIZED: u32 = 1 as u32;
pub const DP_MIC_SCHEDULED: u32 = 2 as u32;
pub const DP_MIC_DISABLED: u32 = 3 as u32;

// enum dp_mod_id
pub const DP_MOD_ID_TX_RX: u32 = 0 as u32;
pub const DP_MOD_ID_TX_COMP: u32 = 1 as u32;
pub const DP_MOD_ID_RX: u32 = 2 as u32;
pub const DP_MOD_ID_HTT_COMP: u32 = 3 as u32;
pub const DP_MOD_ID_RX_ERR: u32 = 4 as u32;
pub const DP_MOD_ID_TX_PPDU_STATS: u32 = 5 as u32;
pub const DP_MOD_ID_RX_PPDU_STATS: u32 = 6 as u32;
pub const DP_MOD_ID_CDP: u32 = 7 as u32;
pub const DP_MOD_ID_GENERIC_STATS: u32 = 8 as u32;
pub const DP_MOD_ID_TX_MULTIPASS: u32 = 9 as u32;
pub const DP_MOD_ID_TX_CAPTURE: u32 = 10 as u32;
pub const DP_MOD_ID_NSS_OFFLOAD: u32 = 11 as u32;
pub const DP_MOD_ID_CONFIG: u32 = 12 as u32;
pub const DP_MOD_ID_HTT: u32 = 13 as u32;
pub const DP_MOD_ID_IPA: u32 = 14 as u32;
pub const DP_MOD_ID_AST: u32 = 15 as u32;
pub const DP_MOD_ID_MCAST2UCAST: u32 = 16 as u32;
pub const DP_MOD_ID_CHILD: u32 = 17 as u32;
pub const DP_MOD_ID_MESH: u32 = 18 as u32;
pub const DP_MOD_ID_TX_EXCEPTION: u32 = 19 as u32;
pub const DP_MOD_ID_TDLS: u32 = 20 as u32;
pub const DP_MOD_ID_MISC: u32 = 21 as u32;
pub const DP_MOD_ID_MSCS: u32 = 22 as u32;
pub const DP_MOD_ID_TX: u32 = 23 as u32;
pub const DP_MOD_ID_SAWF: u32 = 24 as u32;
pub const DP_MOD_ID_REINJECT: u32 = 25 as u32;
pub const DP_MOD_ID_SCS: u32 = 26 as u32;
pub const DP_MOD_ID_UMAC_RESET: u32 = 27 as u32;
pub const DP_MOD_ID_TX_MCAST: u32 = 28 as u32;
pub const DP_MOD_ID_DS: u32 = 29 as u32;
pub const DP_MOD_ID_MLO_DEV: u32 = 30 as u32;
pub const DP_MOD_ID_MAX: u32 = 31 as u32;

// enum dp_nbuf_push_type
pub const DP_NBUF_PUSH_NI: u32 = 0 as u32;
pub const DP_NBUF_PUSH_NAPI: u32 = 1 as u32;
pub const DP_NBUF_PUSH_BH_DISABLE: u32 = 2 as u32;
pub const DP_NBUF_PUSH_SIMPLE: u32 = 3 as u32;

// enum dp_nud_state
pub const DP_NUD_NONE: u32 = 0 as u32;
pub const DP_NUD_INCOMPLETE: u32 = 1 as u32;
pub const DP_NUD_REACHABLE: u32 = 2 as u32;
pub const DP_NUD_STALE: u32 = 3 as u32;
pub const DP_NUD_DELAY: u32 = 4 as u32;
pub const DP_NUD_PROBE: u32 = 5 as u32;
pub const DP_NUD_FAILED: u32 = 6 as u32;
pub const DP_NUD_NOARP: u32 = 7 as u32;
pub const DP_NUD_PERMANENT: u32 = 8 as u32;
pub const DP_NUD_STATE_INVALID: u32 = 9 as u32;

// enum dp_rx_gro_flush_code
pub const DP_RX_GRO_NOT_FLUSH: u32 = 0 as u32;
pub const DP_RX_GRO_NORMAL_FLUSH: u32 = 1 as u32;
pub const DP_RX_GRO_LOW_TPUT_FLUSH: u32 = 2 as u32;

// enum dp_rx_offld_flush_cb
pub const DP_RX_FLUSH_LRO: u32 = 0 as u32;
pub const DP_RX_FLUSH_THREAD: u32 = 1 as u32;
pub const DP_RX_FLUSH_NAPI: u32 = 2 as u32;

// enum dp_rx_refill_thread_state
pub const DP_RX_REFILL_THREAD_INVALID: u32 = 0 as u32;
pub const DP_RX_REFILL_THREAD_RUNNING: u32 = 1 as u32;
pub const DP_RX_REFILL_THREAD_SUSPENDING: u32 = 2 as u32;
pub const DP_RX_REFILL_THREAD_SUSPENDED: u32 = 3 as u32;

// enum dp_rx_thread_state
pub const DP_RX_THREADS_INVALID: u32 = 0 as u32;
pub const DP_RX_THREADS_RUNNING: u32 = 1 as u32;
pub const DP_RX_THREADS_SUSPENDING: u32 = 2 as u32;
pub const DP_RX_THREADS_SUSPENDED: u32 = 3 as u32;

// enum dp_tx_frm_type
pub const dp_tx_frm_std: u32 = 0 as u32;
pub const dp_tx_frm_tso: u32 = 1 as u32;
pub const dp_tx_frm_sg: u32 = 2 as u32;
pub const dp_tx_frm_audio: u32 = 3 as u32;
pub const dp_tx_frm_me: u32 = 4 as u32;
pub const dp_tx_frm_raw: u32 = 5 as u32;
pub const dp_tx_frm_rmnet: u32 = 6 as u32;

// enum dp_wfds_event_type
pub const DP_WFDS_NEW_SERVER: u32 = 0 as u32;
pub const DP_WFDS_MEM_REQ: u32 = 1 as u32;
pub const DP_WFDS_IPCC_MAP_N_CFG: u32 = 2 as u32;

// enum dp_wfds_state
pub const DP_WFDS_SVC_DISCONNECTED: u32 = 0 as u32;
pub const DP_WFDS_SVC_CONNECTED: u32 = 1 as u32;
pub const DP_WFDS_SVC_CONFIG_DONE: u32 = 2 as u32;
pub const DP_WFDS_SVC_MEM_CONFIG_DONE: u32 = 3 as u32;
pub const DP_WFDS_SVC_IPCC_MAP_N_CFG_DONE: u32 = 4 as u32;

// enum fim_delete_type
pub const FIM_DELETE_ALL: u32 = 0 as u32;
pub const FIM_TIMEOUT: u32 = 1 as u32;
pub const FIM_POLICY_ID: u32 = 2 as u32;
pub const FIM_REGEX: u32 = 3 as u32;
pub const FIM_PRIO: u32 = 4 as u32;

// enum fisa_aggr_ret
pub const FISA_AGGR_DONE: u32 = 0 as u32;
pub const FISA_AGGR_NOT_ELIGIBLE: u32 = 1 as u32;
pub const FISA_FLUSH_FLOW: u32 = 2 as u32;

// enum gro_result
pub const GRO_MERGED: u32 = 0 as u32;
pub const GRO_MERGED_FREE: u32 = 1 as u32;
pub const GRO_HELD: u32 = 2 as u32;
pub const GRO_NORMAL: u32 = 3 as u32;
pub const GRO_CONSUMED: u32 = 4 as u32;

// enum hal_ring_type
pub const REO_DST: u32 = 0 as u32;
pub const REO_EXCEPTION: u32 = 1 as u32;
pub const REO_REINJECT: u32 = 2 as u32;
pub const REO_CMD: u32 = 3 as u32;
pub const REO_STATUS: u32 = 4 as u32;
pub const TCL_DATA: u32 = 5 as u32;
pub const TCL_CMD_CREDIT: u32 = 6 as u32;
pub const TCL_STATUS: u32 = 7 as u32;
pub const CE_SRC: u32 = 8 as u32;
pub const CE_DST: u32 = 9 as u32;
pub const CE_DST_STATUS: u32 = 10 as u32;
pub const WBM_IDLE_LINK: u32 = 11 as u32;
pub const SW2WBM_RELEASE: u32 = 12 as u32;
pub const WBM2SW_RELEASE: u32 = 13 as u32;
pub const RXDMA_BUF: u32 = 14 as u32;
pub const RXDMA_DST: u32 = 15 as u32;
pub const RXDMA_MONITOR_BUF: u32 = 16 as u32;
pub const RXDMA_MONITOR_STATUS: u32 = 17 as u32;
pub const RXDMA_MONITOR_DST: u32 = 18 as u32;
pub const RXDMA_MONITOR_DESC: u32 = 19 as u32;
pub const DIR_BUF_RX_DMA_SRC: u32 = 20 as u32;
pub const REO2PPE: u32 = 21 as u32;
pub const PPE2TCL: u32 = 22 as u32;
pub const PPE_RELEASE: u32 = 23 as u32;
pub const TX_MONITOR_BUF: u32 = 24 as u32;
pub const TX_MONITOR_DST: u32 = 25 as u32;
pub const SW2RXDMA_NEW: u32 = 26 as u32;
pub const SW2RXDMA_LINK_RELEASE: u32 = 27 as u32;
pub const MAX_RING_TYPES: u32 = 28 as u32;

// enum hal_srng_dir
pub const HAL_SRNG_SRC_RING: u32 = 0 as u32;
pub const HAL_SRNG_DST_RING: u32 = 1 as u32;

// enum hif_ce_event_type
pub const HIF_RX_DESC_POST: u32 = 0 as u32;
pub const HIF_RX_DESC_COMPLETION: u32 = 1 as u32;
pub const HIF_TX_GATHER_DESC_POST: u32 = 2 as u32;
pub const HIF_TX_DESC_POST: u32 = 3 as u32;
pub const HIF_TX_DESC_SOFTWARE_POST: u32 = 4 as u32;
pub const HIF_TX_DESC_COMPLETION: u32 = 5 as u32;
pub const FAST_RX_WRITE_INDEX_UPDATE: u32 = 6 as u32;
pub const FAST_RX_SOFTWARE_INDEX_UPDATE: u32 = 7 as u32;
pub const FAST_TX_WRITE_INDEX_UPDATE: u32 = 8 as u32;
pub const FAST_TX_WRITE_INDEX_SOFTWARE_UPDATE: u32 = 9 as u32;
pub const FAST_TX_SOFTWARE_INDEX_UPDATE: u32 = 10 as u32;
pub const RESUME_WRITE_INDEX_UPDATE: u32 = 11 as u32;
pub const HIF_IRQ_EVENT: u32 = 16 as u32;
pub const HIF_CE_TASKLET_ENTRY: u32 = 17 as u32;
pub const HIF_CE_TASKLET_RESCHEDULE: u32 = 18 as u32;
pub const HIF_CE_TASKLET_REAP_REPOLL: u32 = 19 as u32;
pub const HIF_CE_TASKLET_EXIT: u32 = 20 as u32;
pub const HIF_CE_REAP_ENTRY: u32 = 21 as u32;
pub const HIF_CE_REAP_EXIT: u32 = 22 as u32;
pub const NAPI_SCHEDULE: u32 = 23 as u32;
pub const NAPI_POLL_ENTER: u32 = 24 as u32;
pub const NAPI_COMPLETE: u32 = 25 as u32;
pub const NAPI_POLL_EXIT: u32 = 26 as u32;
pub const HIF_RX_NBUF_ALLOC_FAILURE: u32 = 32 as u32;
pub const HIF_RX_NBUF_MAP_FAILURE: u32 = 33 as u32;
pub const HIF_RX_NBUF_ENQUEUE_FAILURE: u32 = 34 as u32;
pub const HIF_CE_SRC_RING_BUFFER_POST: u32 = 35 as u32;
pub const HIF_CE_DEST_RING_BUFFER_POST: u32 = 36 as u32;
pub const HIF_CE_DEST_RING_BUFFER_REAP: u32 = 37 as u32;
pub const HIF_CE_DEST_STATUS_RING_REAP: u32 = 38 as u32;
pub const HIF_RX_DESC_PRE_NBUF_ALLOC: u32 = 39 as u32;
pub const HIF_RX_DESC_PRE_NBUF_MAP: u32 = 40 as u32;
pub const HIF_RX_DESC_POST_NBUF_MAP: u32 = 41 as u32;
pub const HIF_EVENT_TYPE_MAX: u32 = 42 as u32;

// enum hif_credit_exchange_type
pub const HIF_REQUEST_CREDIT: u32 = 0 as u32;
pub const HIF_PROCESS_CREDIT_REPORT: u32 = 1 as u32;

// enum hif_disable_type
pub const HIF_DISABLE_TYPE_PROBE_ERROR: u32 = 0 as u32;
pub const HIF_DISABLE_TYPE_REINIT_ERROR: u32 = 1 as u32;
pub const HIF_DISABLE_TYPE_REMOVE: u32 = 2 as u32;
pub const HIF_DISABLE_TYPE_SHUTDOWN: u32 = 3 as u32;
pub const HIF_DISABLE_TYPE_MAX: u32 = 4 as u32;

// enum hif_enable_type
pub const HIF_ENABLE_TYPE_PROBE: u32 = 0 as u32;
pub const HIF_ENABLE_TYPE_REINIT: u32 = 1 as u32;
pub const HIF_ENABLE_TYPE_MAX: u32 = 2 as u32;

// enum hif_event_type
pub const HIF_EVENT_IRQ_TRIGGER: u32 = 0 as u32;
pub const HIF_EVENT_TIMER_ENTRY: u32 = 1 as u32;
pub const HIF_EVENT_TIMER_EXIT: u32 = 2 as u32;
pub const HIF_EVENT_BH_SCHED: u32 = 3 as u32;
pub const HIF_EVENT_SRNG_ACCESS_START: u32 = 4 as u32;
pub const HIF_EVENT_SRNG_ACCESS_END: u32 = 5 as u32;
pub const HIF_EVENT_BH_COMPLETE: u32 = 6 as u32;
pub const HIF_EVENT_BH_FORCE_BREAK: u32 = 7 as u32;
pub const HIF_EVENT_IRQ_DISABLE_EXPIRED: u32 = 8 as u32;

// enum hif_exec_type
pub const HIF_EXEC_NAPI_TYPE: u32 = 0 as u32;
pub const HIF_EXEC_TASKLET_TYPE: u32 = 1 as u32;

// enum hif_pm_wake_irq_type
pub const HIF_PM_INVALID_WAKE: u32 = 0 as u32;
pub const HIF_PM_MSI_WAKE: u32 = 1 as u32;
pub const HIF_PM_CE_WAKE: u32 = 2 as u32;

// enum hif_rtpm_client_id
pub const HIF_RTPM_ID_RESERVED: u32 = 0 as u32;
pub const HIF_RTPM_ID_HAL_REO_CMD: u32 = 1 as u32;
pub const HIF_RTPM_ID_WMI: u32 = 2 as u32;
pub const HIF_RTPM_ID_HTT: u32 = 3 as u32;
pub const HIF_RTPM_ID_DP: u32 = 4 as u32;
pub const HIF_RTPM_ID_DP_RING_STATS: u32 = 5 as u32;
pub const HIF_RTPM_ID_CE: u32 = 6 as u32;
pub const HIF_RTPM_ID_FORCE_WAKE: u32 = 7 as u32;
pub const HIF_RTPM_ID_PM_QOS_NOTIFY: u32 = 8 as u32;
pub const HIF_RTPM_ID_WIPHY_SUSPEND: u32 = 9 as u32;
pub const HIF_RTPM_ID_MAX: u32 = 10 as u32;

// enum hif_rtpm_fill_type
pub const HIF_RTPM_FILL_TYPE_SYSFS: u32 = 0 as u32;
pub const HIF_RTPM_FILL_TYPE_DEBUGFS: u32 = 1 as u32;
pub const HIF_RTPM_FILL_TYPE_MAX: u32 = 2 as u32;

// enum hif_rtpm_state
pub const HIF_RTPM_STATE_NONE: u32 = 0 as u32;
pub const HIF_RTPM_STATE_ON: u32 = 1 as u32;
pub const HIF_RTPM_STATE_RESUMING_LINKUP: u32 = 2 as u32;
pub const HIF_RTPM_STATE_RESUMING: u32 = 3 as u32;
pub const HIF_RTPM_STATE_SUSPENDING: u32 = 4 as u32;
pub const HIF_RTPM_STATE_SUSPENDED: u32 = 5 as u32;

// enum hif_system_pm_state
pub const HIF_SYSTEM_PM_STATE_ON: u32 = 0 as u32;
pub const HIF_SYSTEM_PM_STATE_BUS_RESUMING: u32 = 1 as u32;
pub const HIF_SYSTEM_PM_STATE_BUS_SUSPENDING: u32 = 2 as u32;
pub const HIF_SYSTEM_PM_STATE_BUS_SUSPENDED: u32 = 3 as u32;

// enum hif_target_status
pub const TARGET_STATUS_CONNECTED: u32 = 0 as u32;
pub const TARGET_STATUS_RESET: u32 = 1 as u32;
pub const TARGET_STATUS_EJECT: u32 = 2 as u32;
pub const TARGET_STATUS_SUSPEND: u32 = 3 as u32;

// enum host_concurrent_ap_policy
pub const HOST_CONCURRENT_AP_POLICY_UNSPECIFIED: u32 = 0 as u32;
pub const HOST_CONCURRENT_AP_POLICY_GAMING_AUDIO: u32 = 1 as u32;
pub const HOST_CONCURRENT_AP_POLICY_LOSSLESS_AUDIO_STREAMING: u32 = 2 as u32;
pub const HOST_CONCURRENT_AP_POLICY_XR: u32 = 3 as u32;

// enum htc_credit_dist_reason
pub const HTC_CREDIT_DIST_SEND_COMPLETE: u32 = 0 as u32;
pub const HTC_CREDIT_DIST_ACTIVITY_CHANGE: u32 = 1 as u32;
pub const HTC_CREDIT_DIST_SEEK_CREDITS: u32 = 2 as u32;
pub const HTC_DUMP_CREDIT_STATE: u32 = 3 as u32;

// enum htc_credit_exchange_type
pub const HTC_REQUEST_CREDIT: u32 = 0 as u32;
pub const HTC_PROCESS_CREDIT_REPORT: u32 = 1 as u32;
pub const HTC_SUSPEND_ACK: u32 = 2 as u32;
pub const HTC_SUSPEND_NACK: u32 = 3 as u32;
pub const HTC_INITIAL_WAKE_UP: u32 = 4 as u32;

// enum htc_endpoint_stat_action
pub const HTC_EP_STAT_SAMPLE: u32 = 0 as u32;
pub const HTC_EP_STAT_SAMPLE_AND_CLEAR: u32 = 1 as u32;
pub const HTC_EP_STAT_CLEAR: u32 = 2 as u32;

// enum htc_link_vote_user_id
pub const HTC_LINK_VOTE_INVALID_MIN_USER_ID: u32 = 0 as u32;
pub const HTC_LINK_VOTE_SAP_USER_ID: u32 = 1 as u32;
pub const HTC_LINK_VOTE_GO_USER_ID: u32 = 2 as u32;
pub const HTC_LINK_VOTE_NDP_USER_ID: u32 = 3 as u32;
pub const HTC_LINK_VOTE_SAP_DFS_USER_ID: u32 = 4 as u32;
pub const HTC_LINK_VOTE_STA_USER_ID: u32 = 5 as u32;
pub const HTC_LINK_VOTE_DIRECT_LINK_USER_ID: u32 = 6 as u32;
pub const HTC_LINK_VOTE_INVALID_MAX_USER_ID: u32 = 7 as u32;

// enum htc_send_full_action
pub const HTC_SEND_FULL_KEEP: u32 = 0 as u32;
pub const HTC_SEND_FULL_DROP: u32 = 1 as u32;

// enum hw_mode_bandwidth
pub const HW_MODE_BW_NONE: u32 = 0 as u32;
pub const HW_MODE_5_MHZ: u32 = 1 as u32;
pub const HW_MODE_10_MHZ: u32 = 2 as u32;
pub const HW_MODE_20_MHZ: u32 = 3 as u32;
pub const HW_MODE_40_MHZ: u32 = 4 as u32;
pub const HW_MODE_80_MHZ: u32 = 5 as u32;
pub const HW_MODE_80_PLUS_80_MHZ: u32 = 6 as u32;
pub const HW_MODE_160_MHZ: u32 = 7 as u32;
pub const HW_MODE_320_MHZ: u32 = 8 as u32;
pub const HW_MODE_MAX_BANDWIDTH: u32 = 9 as u32;

// enum infra_cp_stats_action
pub const ACTION_REQ_CTRL_PATH_STAT_GET: u32 = 0 as u32;
pub const ACTION_REQ_CTRL_PATH_STAT_RESET: u32 = 1 as u32;
pub const ACTION_REQ_CTRL_PATH_STAT_START: u32 = 2 as u32;
pub const ACTION_REQ_CTRL_PATH_STAT_STOP: u32 = 3 as u32;
pub const ACTION_REQ_CTRL_PATH_STAT_PERIODIC_PUBLISH: u32 = 4 as u32;

// enum infra_cp_stats_id
pub const TYPE_REQ_CTRL_PATH_PDEV_TX_STAT: u32 = 0 as u32;
pub const TYPE_REQ_CTRL_PATH_VDEV_EXTD_STAT: u32 = 1 as u32;
pub const TYPE_REQ_CTRL_PATH_MEM_STAT: u32 = 2 as u32;
pub const TYPE_REQ_CTRL_PATH_TWT_STAT: u32 = 3 as u32;
pub const TYPE_REQ_CTRL_PATH_BMISS_STAT: u32 = 4 as u32;
pub const TYPE_REQ_CTRL_PATH_PMLO_STAT: u32 = 5 as u32;
pub const TYPE_REQ_CTRL_PATH_RRM_STA_STAT: u32 = 6 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum nan_datapath_accept_policy
pub const NAN_DATAPATH_ACCEPT_POLICY_NONE: u32 = 0 as u32;
pub const NAN_DATAPATH_ACCEPT_POLICY_ALL: u32 = 1 as u32;

// enum nan_datapath_response_code
pub const NAN_DATAPATH_RESPONSE_ACCEPT: u32 = 0 as u32;
pub const NAN_DATAPATH_RESPONSE_REJECT: u32 = 1 as u32;
pub const NAN_DATAPATH_RESPONSE_DEFER: u32 = 2 as u32;

// enum nan_datapath_self_role
pub const NAN_DATAPATH_ROLE_INITIATOR: u32 = 0 as u32;
pub const NAN_DATAPATH_ROLE_RESPONDER: u32 = 1 as u32;

// enum nan_datapath_state
pub const NAN_DATA_INVALID_STATE: i32 = -1 as i32;
pub const NAN_DATA_NDI_CREATING_STATE: i32 = 0 as i32;
pub const NAN_DATA_NDI_CREATED_STATE: i32 = 1 as i32;
pub const NAN_DATA_NDI_DELETING_STATE: i32 = 2 as i32;
pub const NAN_DATA_NDI_DELETED_STATE: i32 = 3 as i32;
pub const NAN_DATA_PEER_CREATE_STATE: i32 = 4 as i32;
pub const NAN_DATA_PEER_DELETE_STATE: i32 = 5 as i32;
pub const NAN_DATA_CONNECTING_STATE: i32 = 6 as i32;
pub const NAN_DATA_CONNECTED_STATE: i32 = 7 as i32;
pub const NAN_DATA_END_STATE: i32 = 8 as i32;
pub const NAN_DATA_DISCONNECTED_STATE: i32 = 9 as i32;

// enum nan_disc_state
pub const NAN_DISC_DISABLED: u32 = 0 as u32;
pub const NAN_DISC_ENABLE_IN_PROGRESS: u32 = 1 as u32;
pub const NAN_DISC_ENABLED: u32 = 2 as u32;
pub const NAN_DISC_DISABLE_IN_PROGRESS: u32 = 3 as u32;

// enum nan_event_id_types
pub const nan_event_id_error_rsp: u32 = 0 as u32;
pub const nan_event_id_enable_rsp: u32 = 1 as u32;
pub const nan_event_id_disable_ind: u32 = 2 as u32;
pub const nan_event_id_generic_rsp: u32 = 3 as u32;
pub const nan_event_id_de_ind: u32 = 4 as u32;
pub const nan_event_id_disable_rsp: u32 = 5 as u32;

// enum napi_decision_vector
pub const HIF_NAPI_NOEVENT: u32 = 0 as u32;
pub const HIF_NAPI_INITED: u32 = 1 as u32;
pub const HIF_NAPI_CONF_UP: u32 = 2 as u32;

// enum nl80211_key_type
pub const NL80211_KEYTYPE_GROUP: u32 = 0 as u32;
pub const NL80211_KEYTYPE_PAIRWISE: u32 = 1 as u32;
pub const NL80211_KEYTYPE_PEERKEY: u32 = 2 as u32;
pub const NL80211_KEYTYPE_CIGTK: u32 = 3 as u32;
pub const NUM_NL80211_KEYTYPES: u32 = 4 as u32;

// enum ol_txrx_peer_state
pub const OL_TXRX_PEER_STATE_INVALID: u32 = 0 as u32;
pub const OL_TXRX_PEER_STATE_DISC: u32 = 1 as u32;
pub const OL_TXRX_PEER_STATE_CONN: u32 = 2 as u32;
pub const OL_TXRX_PEER_STATE_AUTH: u32 = 3 as u32;

// enum os_if_qmi_wfds_ut_cmd_type
pub const WFDS_STOP_TRAFFIC: u32 = 0 as u32;
pub const WFDS_START_TRAFFIC: u32 = 1 as u32;
pub const WFDS_GET_STATS: u32 = 2 as u32;
pub const WFDS_START_WHC: u32 = 3 as u32;
pub const WFDS_START_TSF: u32 = 4 as u32;
pub const WFDS_CMD_MISC: u32 = 5 as u32;
pub const WFDS_CMD_MAX: u32 = 6 as u32;

// enum phy_ch_width
pub const CH_WIDTH_20MHZ: u32 = 0 as u32;
pub const CH_WIDTH_40MHZ: u32 = 1 as u32;
pub const CH_WIDTH_80MHZ: u32 = 2 as u32;
pub const CH_WIDTH_160MHZ: u32 = 3 as u32;
pub const CH_WIDTH_80P80MHZ: u32 = 4 as u32;
pub const CH_WIDTH_5MHZ: u32 = 5 as u32;
pub const CH_WIDTH_10MHZ: u32 = 6 as u32;
pub const CH_WIDTH_320MHZ: u32 = 7 as u32;
pub const CH_WIDTH_INVALID: u32 = 8 as u32;
pub const CH_WIDTH_MAX: u32 = 9 as u32;

// enum pkt_hash_types
pub const PKT_HASH_TYPE_NONE: u32 = 0 as u32;
pub const PKT_HASH_TYPE_L2: u32 = 1 as u32;
pub const PKT_HASH_TYPE_L3: u32 = 2 as u32;
pub const PKT_HASH_TYPE_L4: u32 = 3 as u32;

// enum pld_bus_width_type
pub const PLD_BUS_WIDTH_NONE: u32 = 0 as u32;
pub const PLD_BUS_WIDTH_IDLE: u32 = 1 as u32;
pub const PLD_BUS_WIDTH_LOW: u32 = 2 as u32;
pub const PLD_BUS_WIDTH_MEDIUM: u32 = 3 as u32;
pub const PLD_BUS_WIDTH_HIGH: u32 = 4 as u32;
pub const PLD_BUS_WIDTH_VERY_HIGH: u32 = 5 as u32;
pub const PLD_BUS_WIDTH_ULTRA_HIGH: u32 = 6 as u32;
pub const PLD_BUS_WIDTH_MAX: u32 = 7 as u32;
pub const PLD_BUS_WIDTH_LOW_LATENCY: u32 = 8 as u32;
pub const PLD_BUS_WIDTH_MID_HIGH: u32 = 9 as u32;

// enum pld_wlan_hw_channel_bw_info
pub const PLD_WLAN_HW_CHANNEL_BW_UNSPECIFIED: u32 = 0 as u32;
pub const PLD_WLAN_HW_CHANNEL_BW_80MHZ: u32 = 1 as u32;
pub const PLD_WLAN_HW_CHANNEL_BW_160MHZ: u32 = 2 as u32;

// enum pld_wlan_hw_nss_info
pub const PLD_WLAN_HW_CAP_NSS_UNSPECIFIED: u32 = 0 as u32;
pub const PLD_WLAN_HW_CAP_NSS_1x1: u32 = 1 as u32;
pub const PLD_WLAN_HW_CAP_NSS_2x2: u32 = 2 as u32;

// enum pld_wlan_hw_qam_info
pub const PLD_WLAN_HW_QAM_UNSPECIFIED: u32 = 0 as u32;
pub const PLD_WLAN_HW_QAM_1K: u32 = 1 as u32;
pub const PLD_WLAN_HW_QAM_4K: u32 = 2 as u32;

// enum policy_mgr_con_mode
pub const PM_STA_MODE: u32 = 0 as u32;
pub const PM_SAP_MODE: u32 = 1 as u32;
pub const PM_P2P_CLIENT_MODE: u32 = 2 as u32;
pub const PM_P2P_GO_MODE: u32 = 3 as u32;
pub const PM_NDI_MODE: u32 = 4 as u32;
pub const PM_NAN_DISC_MODE: u32 = 5 as u32;
pub const PM_LL_LT_SAP_MODE: u32 = 6 as u32;
pub const PM_PASSTHRU_MODE: u32 = 7 as u32;
pub const PM_MAX_NUM_OF_MODE: u32 = 8 as u32;

// enum policy_mgr_conn_update_reason
pub const POLICY_MGR_UPDATE_REASON_TIMER_START: u32 = 0 as u32;
pub const POLICY_MGR_UPDATE_REASON_SET_OPER_CHAN: u32 = 1 as u32;
pub const POLICY_MGR_UPDATE_REASON_START_AP: u32 = 2 as u32;
pub const POLICY_MGR_UPDATE_REASON_NORMAL_STA: u32 = 3 as u32;
pub const POLICY_MGR_UPDATE_REASON_OPPORTUNISTIC: u32 = 4 as u32;
pub const POLICY_MGR_UPDATE_REASON_NSS_UPDATE: u32 = 5 as u32;
pub const POLICY_MGR_UPDATE_REASON_AFTER_CHANNEL_SWITCH: u32 = 6 as u32;
pub const POLICY_MGR_UPDATE_REASON_CHANNEL_SWITCH_STA: u32 = 7 as u32;
pub const POLICY_MGR_UPDATE_REASON_CHANNEL_SWITCH_SAP: u32 = 8 as u32;
pub const POLICY_MGR_UPDATE_REASON_PRE_CAC: u32 = 9 as u32;
pub const POLICY_MGR_UPDATE_REASON_PRI_VDEV_CHANGE: u32 = 10 as u32;
pub const POLICY_MGR_UPDATE_REASON_NAN_DISCOVERY: u32 = 11 as u32;
pub const POLICY_MGR_UPDATE_REASON_NDP_UPDATE: u32 = 12 as u32;
pub const POLICY_MGR_UPDATE_REASON_LFR2_ROAM: u32 = 13 as u32;
pub const POLICY_MGR_UPDATE_REASON_STA_CONNECT: u32 = 14 as u32;
pub const POLICY_MGR_UPDATE_REASON_LFR3_ROAM: u32 = 15 as u32;
pub const POLICY_MGR_UPDATE_REASON_MAX: u32 = 16 as u32;

// enum policy_mgr_hw_mode_change
pub const POLICY_MGR_HW_MODE_NOT_IN_PROGRESS: u32 = 0 as u32;
pub const POLICY_MGR_SMM_IN_PROGRESS: u32 = 1 as u32;
pub const POLICY_MGR_DBS_IN_PROGRESS: u32 = 2 as u32;
pub const POLICY_MGR_SBS_IN_PROGRESS: u32 = 3 as u32;

// enum qca_async_stats_action
pub const QCA_ASYNC_STATS_ACTION_START: u32 = 0 as u32;
pub const QCA_ASYNC_STATS_ACTION_STOP: u32 = 1 as u32;

// enum qca_async_stats_type
pub const QCA_ASYNC_STATS_TYPE_POWERSAVE: u32 = 0 as u32;
pub const QCA_ASYNC_STATS_TYPE_FLOW_STATS: u32 = 1 as u32;
pub const QCA_ASYNC_STATS_TYPE_CLASSIFIED_FLOW_STATS: u32 = 2 as u32;

// enum qca_btc_chain_mode
pub const QCA_BTC_CHAIN_SHARED: u32 = 0 as u32;
pub const QCA_BTC_CHAIN_SEPARATED_HYBRID: u32 = 1 as u32;
pub const QCA_BTC_CHAIN_SEPARATED_FDD: u32 = 2 as u32;

// enum qca_denylist_op
pub const DENYLIST_QUERY: u32 = 0 as u32;
pub const DENYLIST_OFF: u32 = 1 as u32;
pub const DENYLIST_ON: u32 = 2 as u32;

// enum qca_napi_cpu_state
pub const QCA_NAPI_CPU_UNINITIALIZED: u32 = 0 as u32;
pub const QCA_NAPI_CPU_DOWN: u32 = 1 as u32;
pub const QCA_NAPI_CPU_UP: u32 = 2 as u32;

// enum qca_napi_event
pub const NAPI_EVT_INVALID: u32 = 0 as u32;
pub const NAPI_EVT_INI_FILE: u32 = 1 as u32;
pub const NAPI_EVT_CMD_STATE: u32 = 2 as u32;
pub const NAPI_EVT_INT_STATE: u32 = 3 as u32;
pub const NAPI_EVT_CPU_STATE: u32 = 4 as u32;
pub const NAPI_EVT_TPUT_STATE: u32 = 5 as u32;
pub const NAPI_EVT_USR_SERIAL: u32 = 6 as u32;
pub const NAPI_EVT_USR_NORMAL: u32 = 7 as u32;

// enum qca_napi_tput_state
pub const QCA_NAPI_TPUT_UNINITIALIZED: u32 = 0 as u32;
pub const QCA_NAPI_TPUT_LO: u32 = 1 as u32;
pub const QCA_NAPI_TPUT_HI: u32 = 2 as u32;

// enum qca_nl80211_vendor_subcmds_index
pub const QCA_NL80211_VENDOR_SUBCMD_AVOID_FREQUENCY_INDEX: u32 = 0 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_NAN_INDEX: u32 = 1 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_STATS_EXT_INDEX: u32 = 2 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_LL_STATS_SET_INDEX: u32 = 3 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_LL_STATS_GET_INDEX: u32 = 4 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_LL_STATS_CLR_INDEX: u32 = 5 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_LL_RADIO_STATS_INDEX: u32 = 6 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_LL_IFACE_STATS_INDEX: u32 = 7 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_LL_PEER_INFO_STATS_INDEX: u32 = 8 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_LL_STATS_EXT_INDEX: u32 = 9 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_TDLS_STATE_CHANGE_INDEX: u32 = 10 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_DO_ACS_INDEX: u32 = 11 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_KEY_MGMT_ROAM_AUTH_INDEX: u32 = 12 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_DFS_OFFLOAD_CAC_STARTED_INDEX: u32 = 13 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_DFS_OFFLOAD_CAC_FINISHED_INDEX: u32 = 14 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_DFS_OFFLOAD_CAC_ABORTED_INDEX: u32 = 15 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_DFS_OFFLOAD_CAC_NOP_FINISHED_INDEX: u32 = 16 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_DFS_OFFLOAD_RADAR_DETECTED_INDEX: u32 = 17 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_GET_WIFI_CONFIGURATION_INDEX: u32 = 18 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_MONITOR_RSSI_INDEX: u32 = 19 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_DCC_STATS_EVENT_INDEX: u32 = 20 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_SCAN_INDEX: u32 = 21 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_SCAN_DONE_INDEX: u32 = 22 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_GW_PARAM_CONFIG_INDEX: u32 = 23 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_INTEROP_ISSUES_AP_INDEX: u32 = 24 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_TSF_INDEX: u32 = 25 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_NDP_INDEX: u32 = 26 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_P2P_LO_EVENT_INDEX: u32 = 27 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_SAP_CONDITIONAL_CHAN_SWITCH_INDEX: u32 = 28 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_UPDATE_EXTERNAL_ACS_CONFIG: u32 = 29 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_PWR_SAVE_FAIL_DETECTED_INDEX: u32 = 30 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_NUD_STATS_GET_INDEX: u32 = 31 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_HANG_REASON_INDEX: u32 = 32 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_WLAN_MAC_INFO_INDEX: u32 = 33 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_NAN_EXT_INDEX: u32 = 34 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_THROUGHPUT_CHANGE_EVENT_INDEX: u32 = 35 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_LINK_PROPERTIES_INDEX: u32 = 36 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_PEER_STATS_CACHE_FLUSH_INDEX: u32 = 37 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_BEACON_REPORTING_INDEX: u32 = 38 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_ROAM_INDEX: u32 = 39 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_OEM_DATA_INDEX: u32 = 40 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_REQUEST_SAR_LIMITS_INDEX: u32 = 41 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_UPDATE_STA_INFO_INDEX: u32 = 42 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_MEDIUM_ASSESS_INDEX: u32 = 43 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_UPDATE_SSID_INDEX: u32 = 44 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_WIFI_FW_STATS_INDEX: u32 = 45 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_MBSSID_TX_VDEV_STATUS_INDEX: u32 = 46 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_THERMAL_INDEX: u32 = 47 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_DRIVER_DISCONNECT_REASON_INDEX: u32 = 48 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_CONFIG_TWT_INDEX: u32 = 49 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_PEER_CFR_CAPTURE_CFG_INDEX: u32 = 50 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_ROAM_EVENTS_INDEX: u32 = 51 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_MCC_QUOTA_INDEX: u32 = 52 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_PEER_FLUSH_PENDING_INDEX: u32 = 53 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_DRIVER_READY_INDEX: u32 = 54 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_PASN_AUTH_STATUS_INDEX: u32 = 55 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_SCS_RULE_CONFIG_INDEX: u32 = 56 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_SR_INDEX: u32 = 57 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_MLO_PEER_PRIM_NETDEV_EVENT_INDEX: u32 = 58 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_DOZED_AP_INDEX: u32 = 59 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_ROAM_STATS_INDEX: u32 = 60 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_CONNECTED_CHANNEL_STATS_INDEX: u32 = 61 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_TID_TO_LINK_MAP_INDEX: u32 = 62 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_LINK_RECONFIG_INDEX: u32 = 63 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_AUDIO_TRANSPORT_SWITCH_INDEX: u32 = 64 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_HIGH_AP_AVAILABILITY_INDEX: u32 = 65 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_TTLM_LINK_UPDATE_INDEX: u32 = 66 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_FW_PAGE_FAULT_REPORT_INDEX: u32 = 67 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_DISABLE_MU_MODES_INDEX: u32 = 68 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_SPECTRAL_SCAN_COMPLETE_INDEX: u32 = 69 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_FLOW_STATS_INDEX: u32 = 70 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_CLASSIFIED_FLOW_REPORT_INDEX: u32 = 71 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_ASYNC_GET_STATION_INDEX: u32 = 72 as u32;
pub const QCA_NL80211_VENDOR_SUBCMD_IDLE_SHUTDOWN_INDEX: u32 = 73 as u32;

// enum qca_traffic_type
pub const QCA_TRAFFIC_TYPE_STREAMING: u32 = 0 as u32;
pub const QCA_TRAFFIC_TYPE_GAMING: u32 = 1 as u32;
pub const QCA_TRAFFIC_TYPE_VOICE_CALL: u32 = 2 as u32;
pub const QCA_TRAFFIC_TYPE_VIDEO_CALL: u32 = 3 as u32;
pub const QCA_TRAFFIC_TYPE_SCREEN_SHARE: u32 = 4 as u32;
pub const QCA_TRAFFIC_TYPE_UNKNOWN: u32 = 5 as u32;
pub const QCA_TRAFFIC_TYPE_INVALID: u32 = 6 as u32;

// enum qca_wlan_802_11_mode
pub const QCA_WLAN_802_11_MODE_11B: u32 = 0 as u32;
pub const QCA_WLAN_802_11_MODE_11G: u32 = 1 as u32;
pub const QCA_WLAN_802_11_MODE_11N: u32 = 2 as u32;
pub const QCA_WLAN_802_11_MODE_11A: u32 = 3 as u32;
pub const QCA_WLAN_802_11_MODE_11AC: u32 = 4 as u32;
pub const QCA_WLAN_802_11_MODE_11AX: u32 = 5 as u32;
pub const QCA_WLAN_802_11_MODE_11BE: u32 = 6 as u32;
pub const QCA_WLAN_802_11_MODE_INVALID: u32 = 7 as u32;

// enum qca_wlan_ac_type
pub const QCA_WLAN_AC_BE: u32 = 0 as u32;
pub const QCA_WLAN_AC_BK: u32 = 1 as u32;
pub const QCA_WLAN_AC_VI: u32 = 2 as u32;
pub const QCA_WLAN_AC_VO: u32 = 3 as u32;
pub const QCA_WLAN_AC_ALL: u32 = 4 as u32;

// enum qca_wlan_twt_operation
pub const QCA_WLAN_TWT_SET: u32 = 0 as u32;
pub const QCA_WLAN_TWT_GET: u32 = 1 as u32;
pub const QCA_WLAN_TWT_TERMINATE: u32 = 2 as u32;
pub const QCA_WLAN_TWT_SUSPEND: u32 = 3 as u32;
pub const QCA_WLAN_TWT_RESUME: u32 = 4 as u32;
pub const QCA_WLAN_TWT_NUDGE: u32 = 5 as u32;
pub const QCA_WLAN_TWT_GET_STATS: u32 = 6 as u32;
pub const QCA_WLAN_TWT_CLEAR_STATS: u32 = 7 as u32;
pub const QCA_WLAN_TWT_GET_CAPABILITIES: u32 = 8 as u32;
pub const QCA_WLAN_TWT_SETUP_READY_NOTIFY: u32 = 9 as u32;
pub const QCA_WLAN_TWT_SET_PARAM: u32 = 10 as u32;
pub const QCA_WLAN_TWT_NOTIFY: u32 = 11 as u32;

// enum qca_wlan_twt_setup_state
pub const QCA_WLAN_TWT_SETUP_STATE_NOT_ESTABLISHED: u32 = 0 as u32;
pub const QCA_WLAN_TWT_SETUP_STATE_ACTIVE: u32 = 1 as u32;
pub const QCA_WLAN_TWT_SETUP_STATE_SUSPEND: u32 = 2 as u32;

// enum qca_wlan_vendor_flow_policy_operation
pub const QCA_WLAN_VENDOR_FLOW_POLICY_OPER_ADD: u32 = 0 as u32;
pub const QCA_WLAN_VENDOR_FLOW_POLICY_OPER_DELETE: u32 = 1 as u32;
pub const QCA_WLAN_VENDOR_FLOW_POLICY_OPER_UPDATE: u32 = 2 as u32;
pub const QCA_WLAN_VENDOR_FLOW_POLICY_OPER_QUERY: u32 = 3 as u32;

// enum qca_wlan_vendor_flow_policy_proto
pub const QCA_WLAN_VENDOR_FLOW_POLICY_PROTO_UDP: u32 = 0 as u32;
pub const QCA_WLAN_VENDOR_FLOW_POLICY_PROTO_TCP: u32 = 1 as u32;

// enum qca_wlan_vendor_flow_policy_type
pub const QCA_WLAN_VENDOR_FLOW_POLICY_TYPE_IPV4: u32 = 0 as u32;
pub const QCA_WLAN_VENDOR_FLOW_POLICY_TYPE_IPV6: u32 = 1 as u32;

// enum qca_wlan_vendor_twt_status
pub const QCA_WLAN_VENDOR_TWT_STATUS_OK: u32 = 0 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_TWT_NOT_ENABLED: u32 = 1 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_USED_DIALOG_ID: u32 = 2 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_SESSION_BUSY: u32 = 3 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_SESSION_NOT_EXIST: u32 = 4 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_NOT_SUSPENDED: u32 = 5 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_INVALID_PARAM: u32 = 6 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_NOT_READY: u32 = 7 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_NO_RESOURCE: u32 = 8 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_NO_ACK: u32 = 9 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_NO_RESPONSE: u32 = 10 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_DENIED: u32 = 11 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_UNKNOWN_ERROR: u32 = 12 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_ALREADY_SUSPENDED: u32 = 13 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_IE_INVALID: u32 = 14 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_PARAMS_NOT_IN_RANGE: u32 = 15 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_PEER_INITIATED_TERMINATE: u32 = 16 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_ROAM_INITIATED_TERMINATE: u32 = 17 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_SCC_MCC_CONCURRENCY_TERMINATE: u32 = 18 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_ROAMING_IN_PROGRESS: u32 = 19 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_CHANNEL_SWITCH_IN_PROGRESS: u32 = 20 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_SCAN_IN_PROGRESS: u32 = 21 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_POWER_SAVE_EXIT_TERMINATE: u32 = 22 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_TWT_REQUIRED: u32 = 23 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_TWT_NOT_REQUIRED: u32 = 24 as u32;
pub const QCA_WLAN_VENDOR_TWT_STATUS_MULTIPLE_LINKS_ACTIVE_TERMINATE: u32 = 25 as u32;

// enum qdf_bus_type
pub const QDF_BUS_TYPE_NONE: i32 = -1 as i32;
pub const QDF_BUS_TYPE_PCI: i32 = 0 as i32;
pub const QDF_BUS_TYPE_AHB: i32 = 1 as i32;
pub const QDF_BUS_TYPE_SNOC: i32 = 2 as i32;
pub const QDF_BUS_TYPE_SIM: i32 = 3 as i32;
pub const QDF_BUS_TYPE_SDIO: i32 = 4 as i32;
pub const QDF_BUS_TYPE_USB: i32 = 5 as i32;
pub const QDF_BUS_TYPE_IPCI: i32 = 6 as i32;

// enum qdf_clock_id
pub const QDF_CLOCK_REALTIME: u32 = 0 as u32;
pub const QDF_CLOCK_MONOTONIC: u32 = 1 as u32;

// enum qdf_context_mode
pub const QDF_CONTEXT_HARDWARE: u32 = 0 as u32;
pub const QDF_CONTEXT_TASKLET: u32 = 1 as u32;

// enum qdf_dma_dir_t
pub const QDF_DMA_BIDIRECTIONAL: u32 = 0 as u32;
pub const QDF_DMA_TO_DEVICE: u32 = 1 as u32;
pub const QDF_DMA_FROM_DEVICE: u32 = 2 as u32;

// enum qdf_dp_desc_type
pub const QDF_DP_TX_DESC_TYPE: u32 = 0 as u32;
pub const QDF_DP_TX_SPCL_DESC_TYPE: u32 = 1 as u32;
pub const QDF_DP_TX_PPEDS_DESC_TYPE: u32 = 2 as u32;
pub const QDF_DP_TX_EXT_DESC_TYPE: u32 = 3 as u32;
pub const QDF_DP_TX_EXT_DESC_LINK_TYPE: u32 = 4 as u32;
pub const QDF_DP_TX_TSO_DESC_TYPE: u32 = 5 as u32;
pub const QDF_DP_TX_TSO_NUM_SEG_TYPE: u32 = 6 as u32;
pub const QDF_DP_RX_DESC_BUF_TYPE: u32 = 7 as u32;
pub const QDF_DP_RX_DESC_STATUS_TYPE: u32 = 8 as u32;
pub const QDF_DP_HW_LINK_DESC_TYPE: u32 = 9 as u32;
pub const QDF_DP_TX_HW_CC_SPT_PAGE_TYPE: u32 = 10 as u32;
pub const QDF_DP_RX_HW_CC_SPT_PAGE_TYPE: u32 = 11 as u32;
pub const QDF_DP_TX_TCL_DESC_TYPE: u32 = 12 as u32;
pub const QDF_DP_TX_DIRECT_LINK_CE_BUF_TYPE: u32 = 13 as u32;
pub const QDF_DP_TX_DIRECT_LINK_BUF_TYPE: u32 = 14 as u32;
pub const QDF_DP_RX_DIRECT_LINK_CE_BUF_TYPE: u32 = 15 as u32;
pub const QDF_DP_DESC_TYPE_MAX: u32 = 16 as u32;

// enum qdf_dp_tx_pp_type
pub const QDF_DP_PAGE_POOL_RX: u32 = 0 as u32;
pub const QDF_DP_PAGE_POOL_TX: u32 = 1 as u32;
pub const QDF_DP_PAGE_POOL_MAX: u32 = 2 as u32;

// enum qdf_dp_tx_rx_status
pub const QDF_TX_RX_STATUS_INVALID: u32 = 0 as u32;
pub const QDF_TX_RX_STATUS_OK: u32 = 1 as u32;
pub const QDF_TX_RX_STATUS_FW_DISCARD: u32 = 2 as u32;
pub const QDF_TX_RX_STATUS_NO_ACK: u32 = 3 as u32;
pub const QDF_TX_RX_STATUS_DROP: u32 = 4 as u32;
pub const QDF_TX_RX_STATUS_DOWNLOAD_SUCC: u32 = 5 as u32;
pub const QDF_TX_RX_STATUS_DEFAULT: u32 = 6 as u32;
pub const QDF_TX_RX_STATUS_MAX: u32 = 7 as u32;

// enum qdf_hang_reason
pub const QDF_REASON_UNSPECIFIED: u32 = 0 as u32;
pub const QDF_RX_HASH_NO_ENTRY_FOUND: u32 = 1 as u32;
pub const QDF_PEER_DELETION_TIMEDOUT: u32 = 2 as u32;
pub const QDF_PEER_UNMAP_TIMEDOUT: u32 = 3 as u32;
pub const QDF_SCAN_REQ_EXPIRED: u32 = 4 as u32;
pub const QDF_SCAN_ATTEMPT_FAILURES: u32 = 5 as u32;
pub const QDF_GET_MSG_BUFF_FAILURE: u32 = 6 as u32;
pub const QDF_ACTIVE_LIST_TIMEOUT: u32 = 7 as u32;
pub const QDF_SUSPEND_TIMEOUT: u32 = 8 as u32;
pub const QDF_RESUME_TIMEOUT: u32 = 9 as u32;
pub const QDF_WMI_EXCEED_MAX_PENDING_CMDS: u32 = 10 as u32;
pub const QDF_AP_STA_CONNECT_REQ_TIMEOUT: u32 = 11 as u32;
pub const QDF_STA_AP_CONNECT_REQ_TIMEOUT: u32 = 12 as u32;
pub const QDF_MAC_HW_MODE_CHANGE_TIMEOUT: u32 = 13 as u32;
pub const QDF_MAC_HW_MODE_CONFIG_TIMEOUT: u32 = 14 as u32;
pub const QDF_VDEV_START_RESPONSE_TIMED_OUT: u32 = 15 as u32;
pub const QDF_VDEV_RESTART_RESPONSE_TIMED_OUT: u32 = 16 as u32;
pub const QDF_VDEV_STOP_RESPONSE_TIMED_OUT: u32 = 17 as u32;
pub const QDF_VDEV_DELETE_RESPONSE_TIMED_OUT: u32 = 18 as u32;
pub const QDF_VDEV_PEER_DELETE_ALL_RESPONSE_TIMED_OUT: u32 = 19 as u32;
pub const QDF_WMI_BUF_SEQUENCE_MISMATCH: u32 = 20 as u32;
pub const QDF_HAL_REG_WRITE_FAILURE: u32 = 21 as u32;
pub const QDF_SUSPEND_NO_CREDIT: u32 = 22 as u32;
pub const QCA_HANG_BUS_FAILURE: u32 = 23 as u32;
pub const QDF_TASKLET_CREDIT_LATENCY_DETECT: u32 = 24 as u32;
pub const QDF_RX_REG_PKT_ROUTE_ERR: u32 = 25 as u32;
pub const QDF_VDEV_SM_OUT_OF_SYNC: u32 = 26 as u32;
pub const QDF_STATS_REQ_TIMEDOUT: u32 = 27 as u32;
pub const QDF_TX_DESC_LEAK: u32 = 28 as u32;
pub const QDF_HOST_WAKEUP_REASON_PAGEFAULT: u32 = 29 as u32;
pub const QDF_SCHED_TIMEOUT: u32 = 30 as u32;
pub const QDF_SELF_PEER_DEL_FAILED: u32 = 31 as u32;
pub const QDF_DEL_SELF_STA_FAILED: u32 = 32 as u32;
pub const QDF_FLUSH_LOGS: u32 = 33 as u32;
pub const QDF_VDEV_MAC_ADDR_UPDATE_RESPONSE_TIMED_OUT: u32 = 34 as u32;
pub const QDF_MGMT_RX_REO_INCONSISTENT_SNAPSHOT: u32 = 35 as u32;
pub const QDF_MGMT_RX_REO_OUT_OF_ORDER_PKT: u32 = 36 as u32;
pub const QDF_MGMT_RX_REO_ZERO_DURATION_PKT: u32 = 37 as u32;
pub const QDF_VDEV_ACTIVE_SER_CONNECT_TIMEOUT: u32 = 38 as u32;
pub const QDF_VDEV_ACTIVE_SER_DISCONNECT_TIMEOUT: u32 = 39 as u32;
pub const QDF_VDEV_ACTIVE_SER_REASSOC_TIMEOUT: u32 = 40 as u32;
pub const QDF_VDEV_ACTIVE_SER_LINK_SWITCH_TIMEOUT: u32 = 41 as u32;
pub const QDF_DIRECT_LINK_ADSP_NMI_CRASH: u32 = 42 as u32;
pub const QDF_ENABLE_IRQ_FAILURE: u32 = 43 as u32;
pub const QDF_VDEV_LINK_MISMATCH: u32 = 44 as u32;
pub const QDF_DP_PEER_ID_DUPLICATE_USE: u32 = 45 as u32;

// enum qdf_hrtimer_mode
pub const QDF_HRTIMER_MODE_ABS: u32 = 0 as u32;
pub const QDF_HRTIMER_MODE_REL: u32 = 1 as u32;
pub const QDF_HRTIMER_MODE_PINNED: u32 = 2 as u32;

// enum qdf_hrtimer_restart_status
pub const QDF_HRTIMER_NORESTART: u32 = 0 as u32;
pub const QDF_HRTIMER_RESTART: u32 = 1 as u32;

// enum qdf_pkt_timestamp_index
pub const QDF_PKT_TX_DRIVER_ENTRY: u32 = 0 as u32;
pub const QDF_PKT_TX_DRIVER_EXIT: u32 = 1 as u32;
pub const QDF_PKT_RX_DRIVER_ENTRY: u32 = 2 as u32;
pub const QDF_PKT_RX_DRIVER_EXIT: u32 = 3 as u32;
pub const QDF_PKT_TIMESTAMP_MAX: u32 = 4 as u32;

// enum qdf_proto_dir
pub const QDF_TX: u32 = 0 as u32;
pub const QDF_RX: u32 = 1 as u32;
pub const QDF_NA: u32 = 2 as u32;

// enum qdf_proto_subtype
pub const QDF_PROTO_INVALID: u32 = 0 as u32;
pub const QDF_PROTO_EAPOL_M1: u32 = 1 as u32;
pub const QDF_PROTO_EAPOL_M2: u32 = 2 as u32;
pub const QDF_PROTO_EAPOL_M3: u32 = 3 as u32;
pub const QDF_PROTO_EAPOL_M4: u32 = 4 as u32;
pub const QDF_PROTO_DHCP_DISCOVER: u32 = 5 as u32;
pub const QDF_PROTO_DHCP_REQUEST: u32 = 6 as u32;
pub const QDF_PROTO_DHCP_OFFER: u32 = 7 as u32;
pub const QDF_PROTO_DHCP_ACK: u32 = 8 as u32;
pub const QDF_PROTO_DHCP_NACK: u32 = 9 as u32;
pub const QDF_PROTO_DHCP_RELEASE: u32 = 10 as u32;
pub const QDF_PROTO_DHCP_INFORM: u32 = 11 as u32;
pub const QDF_PROTO_DHCP_DECLINE: u32 = 12 as u32;
pub const QDF_PROTO_ARP_REQ: u32 = 13 as u32;
pub const QDF_PROTO_ARP_RES: u32 = 14 as u32;
pub const QDF_PROTO_ICMP_REQ: u32 = 15 as u32;
pub const QDF_PROTO_ICMP_RES: u32 = 16 as u32;
pub const QDF_PROTO_ICMPV6_REQ: u32 = 17 as u32;
pub const QDF_PROTO_ICMPV6_RES: u32 = 18 as u32;
pub const QDF_PROTO_ICMPV6_RS: u32 = 19 as u32;
pub const QDF_PROTO_ICMPV6_RA: u32 = 20 as u32;
pub const QDF_PROTO_ICMPV6_NS: u32 = 21 as u32;
pub const QDF_PROTO_ICMPV6_NA: u32 = 22 as u32;
pub const QDF_PROTO_IPV4_UDP: u32 = 23 as u32;
pub const QDF_PROTO_IPV4_TCP: u32 = 24 as u32;
pub const QDF_PROTO_IPV6_UDP: u32 = 25 as u32;
pub const QDF_PROTO_IPV6_TCP: u32 = 26 as u32;
pub const QDF_PROTO_MGMT_ASSOC: u32 = 27 as u32;
pub const QDF_PROTO_MGMT_DISASSOC: u32 = 28 as u32;
pub const QDF_PROTO_MGMT_AUTH: u32 = 29 as u32;
pub const QDF_PROTO_MGMT_DEAUTH: u32 = 30 as u32;
pub const QDF_ROAM_SYNCH: u32 = 31 as u32;
pub const QDF_ROAM_COMPLETE: u32 = 32 as u32;
pub const QDF_ROAM_EVENTID: u32 = 33 as u32;
pub const QDF_PROTO_DNS_QUERY: u32 = 34 as u32;
pub const QDF_PROTO_DNS_RES: u32 = 35 as u32;
pub const QDF_PROTO_EAP_REQUEST: u32 = 36 as u32;
pub const QDF_PROTO_EAP_RESPONSE: u32 = 37 as u32;
pub const QDF_PROTO_EAP_SUCCESS: u32 = 38 as u32;
pub const QDF_PROTO_EAP_FAILURE: u32 = 39 as u32;
pub const QDF_PROTO_EAP_INITIATE: u32 = 40 as u32;
pub const QDF_PROTO_EAP_FINISH: u32 = 41 as u32;
pub const QDF_PROTO_EAPOL_START: u32 = 42 as u32;
pub const QDF_PROTO_EAPOL_LOGOFF: u32 = 43 as u32;
pub const QDF_PROTO_EAPOL_ASF: u32 = 44 as u32;
pub const QDF_PROTO_EAP_REQ_ID: u32 = 45 as u32;
pub const QDF_PROTO_EAP_RSP_ID: u32 = 46 as u32;
pub const QDF_PROTO_EAP_M1: u32 = 47 as u32;
pub const QDF_PROTO_EAP_M2: u32 = 48 as u32;
pub const QDF_PROTO_EAP_M3: u32 = 49 as u32;
pub const QDF_PROTO_EAP_M4: u32 = 50 as u32;
pub const QDF_PROTO_EAP_M5: u32 = 51 as u32;
pub const QDF_PROTO_EAP_M6: u32 = 52 as u32;
pub const QDF_PROTO_EAP_M7: u32 = 53 as u32;
pub const QDF_PROTO_EAP_M8: u32 = 54 as u32;
pub const QDF_PROTO_EAP_WSC_START: u32 = 55 as u32;
pub const QDF_PROTO_EAP_WSC_ACK: u32 = 56 as u32;
pub const QDF_PROTO_EAP_WSC_NACK: u32 = 57 as u32;
pub const QDF_PROTO_EAP_WSC_DONE: u32 = 58 as u32;
pub const QDF_PROTO_EAP_WSC_FRAG_ACK: u32 = 59 as u32;
pub const QDF_PROTO_EAPOL_G1: u32 = 60 as u32;
pub const QDF_PROTO_EAPOL_G2: u32 = 61 as u32;
pub const QDF_PROTO_SUBTYPE_MAX: u32 = 62 as u32;

// enum qdf_proto_type
pub const QDF_PROTO_TYPE_DHCP: u32 = 0 as u32;
pub const QDF_PROTO_TYPE_EAPOL: u32 = 1 as u32;
pub const QDF_PROTO_TYPE_ARP: u32 = 2 as u32;
pub const QDF_PROTO_TYPE_MGMT: u32 = 3 as u32;
pub const QDF_PROTO_TYPE_ICMP: u32 = 4 as u32;
pub const QDF_PROTO_TYPE_ICMPv6: u32 = 5 as u32;
pub const QDF_PROTO_TYPE_EVENT: u32 = 6 as u32;
pub const QDF_PROTO_TYPE_DNS: u32 = 7 as u32;
pub const QDF_PROTO_TYPE_MAX: u32 = 8 as u32;

// enum qdf_stats_verbosity_level
pub const QDF_STATS_VERBOSITY_LEVEL_LOW: u32 = 0 as u32;
pub const QDF_STATS_VERBOSITY_LEVEL_HIGH: u32 = 1 as u32;

// enum qdisc_filter_status
pub const QDISC_FILTER_RTNL_LOCK_FAIL: u32 = 0 as u32;
pub const QDISC_FILTER_PRIO_MATCH: u32 = 1 as u32;
pub const QDISC_FILTER_PRIO_MISMATCH: u32 = 2 as u32;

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

// enum reg_6g_ap_type
pub const REG_INDOOR_AP: u32 = 0 as u32;
pub const REG_STANDARD_POWER_AP: u32 = 1 as u32;
pub const REG_VERY_LOW_POWER_AP: u32 = 2 as u32;
pub const REG_INDOOR_ENABLED_AP: u32 = 3 as u32;
pub const REG_CURRENT_MAX_AP_TYPE: u32 = 4 as u32;
pub const REG_MAX_SUPP_AP_TYPE: u32 = 3 as u32;
pub const REG_INDOOR_SP_AP: u32 = 8 as u32;
pub const REG_MAX_AP_TYPE: u32 = 9 as u32;

// enum reg_wifi_band
pub const REG_BAND_2G: u32 = 0 as u32;
pub const REG_BAND_5G: u32 = 1 as u32;
pub const REG_BAND_6G: u32 = 2 as u32;
pub const REG_BAND_UNKNOWN: u32 = 3 as u32;

// enum scm_scan_status
pub const SCAN_NOT_IN_PROGRESS: u32 = 0 as u32;
pub const SCAN_IS_ACTIVE: u32 = 1 as u32;
pub const SCAN_IS_PENDING: u32 = 2 as u32;
pub const SCAN_IS_ACTIVE_AND_PENDING: u32 = 3 as u32;

// enum sr_osif_operation
pub const SR_OPERATION_SUSPEND: u32 = 0 as u32;
pub const SR_OPERATION_RESUME: u32 = 1 as u32;
pub const SR_OPERATION_UPDATE_PARAMS: u32 = 2 as u32;

// enum sr_osif_reason_code
pub const SR_REASON_CODE_ROAMING: u32 = 0 as u32;
pub const SR_REASON_CODE_CONCURRENCY: u32 = 1 as u32;
pub const SR_REASON_CODE_BCN_IE_CHANGE: u32 = 2 as u32;

// enum stats_req_type
pub const TYPE_CONNECTION_TX_POWER: u32 = 0 as u32;
pub const TYPE_STATION_STATS: u32 = 1 as u32;
pub const TYPE_PEER_STATS: u32 = 2 as u32;
pub const TYPE_MIB_STATS: u32 = 3 as u32;
pub const TYPE_PEER_STATS_INFO_EXT: u32 = 4 as u32;
pub const TYPE_CONGESTION_STATS: u32 = 5 as u32;
pub const TYPE_BIG_DATA_STATS: u32 = 6 as u32;
pub const TYPE_MAX: u32 = 7 as u32;

// enum supported_6g_pwr_types
pub const REG_BEST_PWR_MODE: i32 = -1 as i32;
pub const REG_CURRENT_PWR_MODE: i32 = 0 as i32;
pub const REG_AP_LPI: i32 = 1 as i32;
pub const REG_AP_SP: i32 = 2 as i32;
pub const REG_AP_VLP: i32 = 3 as i32;
pub const REG_CLI_DEF_LPI: i32 = 4 as i32;
pub const REG_CLI_DEF_SP: i32 = 5 as i32;
pub const REG_CLI_DEF_VLP: i32 = 6 as i32;
pub const REG_CLI_SUB_LPI: i32 = 7 as i32;
pub const REG_CLI_SUB_SP: i32 = 8 as i32;
pub const REG_CLI_SUB_VLP: i32 = 9 as i32;
pub const REG_AP_C2C: i32 = 10 as i32;
pub const REG_CLI_DEF_C2C: i32 = 11 as i32;
pub const REG_CLI_SUB_C2C: i32 = 12 as i32;
pub const REG_MAX_POWER_MODE: i32 = 13 as i32;
pub const REG_INVALID_PWR_MODE: i32 = 13 as i32;

// enum tput_level
pub const TPUT_LEVEL_NONE: u32 = 0 as u32;
pub const TPUT_LEVEL_IDLE: u32 = 1 as u32;
pub const TPUT_LEVEL_LOW: u32 = 2 as u32;
pub const TPUT_LEVEL_MEDIUM: u32 = 3 as u32;
pub const TPUT_LEVEL_HIGH: u32 = 4 as u32;
pub const TPUT_LEVEL_MID_HIGH: u32 = 5 as u32;
pub const TPUT_LEVEL_VERY_HIGH: u32 = 6 as u32;
pub const TPUT_LEVEL_ULTRA_HIGH: u32 = 7 as u32;
pub const TPUT_LEVEL_SUPER_HIGH: u32 = 8 as u32;
pub const TPUT_LEVEL_MAX: u32 = 9 as u32;

// enum twt_disable_reason
pub const REASON_PMO_SUSPEND: u32 = 1 as u32;

// enum twt_traffic_ac
pub const TWT_AC_VO: u32 = 0 as u32;
pub const TWT_AC_VI: u32 = 1 as u32;
pub const TWT_AC_BE: u32 = 2 as u32;
pub const TWT_AC_BK: u32 = 3 as u32;
pub const TWT_AC_MAX: u32 = 4 as u32;

// enum tx_rate_info
pub const TX_RATE_LEGACY: u32 = 1 as u32;
pub const TX_RATE_HT20: u32 = 2 as u32;
pub const TX_RATE_HT40: u32 = 4 as u32;
pub const TX_RATE_SGI: u32 = 8 as u32;
pub const TX_RATE_LGI: u32 = 16 as u32;
pub const TX_RATE_VHT20: u32 = 32 as u32;
pub const TX_RATE_VHT40: u32 = 64 as u32;
pub const TX_RATE_VHT80: u32 = 128 as u32;
pub const TX_RATE_HE20: u32 = 256 as u32;
pub const TX_RATE_HE40: u32 = 512 as u32;
pub const TX_RATE_HE80: u32 = 1024 as u32;
pub const TX_RATE_HE160: u32 = 2048 as u32;
pub const TX_RATE_VHT160: u32 = 4096 as u32;
pub const TX_RATE_EHT20: u32 = 8192 as u32;
pub const TX_RATE_EHT40: u32 = 16384 as u32;
pub const TX_RATE_EHT80: u32 = 32768 as u32;
pub const TX_RATE_EHT160: u32 = 65536 as u32;
pub const TX_RATE_EHT320: u32 = 131072 as u32;

// enum wifi_drv_qmi_event_v01
pub const WIFI_DRV_QMI_EVENT_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WFDS_EVENT_WLAN_HOST_RMMOD_V01: i32 = 0 as i32;
pub const WFDS_EVENT_WLAN_SSR_V01: i32 = 1 as i32;
pub const WFDS_EVENT_LPASS_SSR_V01: i32 = 2 as i32;
pub const WIFI_DRV_QMI_EVENT_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wifi_drv_qmi_pipe_dir_v01
pub const WIFI_DRV_QMI_PIPE_DIR_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WFDS_PIPEDIR_NONE_V01: i32 = 0 as i32;
pub const WFDS_PIPEDIR_IN_V01: i32 = 1 as i32;
pub const WFDS_PIPEDIR_OUT_V01: i32 = 2 as i32;
pub const WIFI_DRV_QMI_PIPE_DIR_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wifi_drv_qmi_srng_direction_v01
pub const WIFI_DRV_QMI_SRNG_DIRECTION_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WFDS_SRNG_SOURCE_RING_V01: i32 = 0 as i32;
pub const WFDS_SRNG_DESTINATION_RING_V01: i32 = 1 as i32;
pub const WIFI_DRV_QMI_SRNG_DIRECTION_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wifi_drv_qmi_ut_cmd_v01
pub const WIFI_DRV_QMI_UT_CMD_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WFDS_UT_CMD_STOP_V01: i32 = 0 as i32;
pub const WFDS_UT_CMD_START_V01: i32 = 1 as i32;
pub const WFDS_UT_CMD_STATS_V01: i32 = 2 as i32;
pub const WFDS_UT_CMD_START_WHC_V01: i32 = 3 as i32;
pub const WFDS_UT_CMD_START_TSF_SYNC_V01: i32 = 4 as i32;
pub const WFDS_UT_CMD_MISC_V01: i32 = 5 as i32;
pub const WIFI_DRV_QMI_UT_CMD_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wifi_drv_qmi_wifi_target_type_v01
pub const WIFI_DRV_QMI_WIFI_TARGET_TYPE_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const WFDS_TARGET_TYPE_DISCRETE_V01: i32 = 0 as i32;
pub const WFDS_TARGET_TYPE_INTG_V01: i32 = 1 as i32;
pub const WIFI_DRV_QMI_WIFI_TARGET_TYPE_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum wlan_cp_stats_cfg_state
pub const WLAN_CP_STATS_OBJ_DETACH: u32 = 0 as u32;
pub const WLAN_CP_STATS_OBJ_ATTACH: u32 = 1 as u32;
pub const WLAN_CP_STATS_OBJ_INVALID: u32 = 2 as u32;

// enum wlan_cp_stats_comp_id
pub const WLAN_CP_STATS_ATF: u32 = 0 as u32;
pub const WLAN_CP_STATS_MAX_COMPONENTS: u32 = 1 as u32;

// enum wlan_dcs_chan_seg
pub const WLAN_DCS_SEG_INVALID: u32 = 0 as u32;
pub const WLAN_DCS_SEG_PRI20: u32 = 1 as u32;
pub const WLAN_DCS_SEG_SEC20: u32 = 2 as u32;
pub const WLAN_DCS_SEG_SEC40: u32 = 3 as u32;
pub const WLAN_DCS_SEG_SEC80: u32 = 4 as u32;
pub const WLAN_DCS_SEG_SEC160: u32 = 5 as u32;

// enum wlan_dcs_debug_level
pub const DCS_DEBUG_DISABLE: u32 = 0 as u32;
pub const DCS_DEBUG_CRITICAL: u32 = 1 as u32;
pub const DCS_DEBUG_VERBOSE: u32 = 2 as u32;

// enum wlan_dcs_mode
pub const DCS_SAP: u32 = 0 as u32;
pub const DCS_XPAN: u32 = 1 as u32;
pub const DCS_XR: u32 = 2 as u32;
pub const DCS_GO: u32 = 3 as u32;
pub const MAX_DCS_MODE_NUM: u32 = 4 as u32;

// enum wlan_dp_cfg_param_type
pub const DP_TX_DESC_NUM_CFG: u32 = 0 as u32;
pub const DP_TX_EXT_DESC_NUM_CFG: u32 = 1 as u32;
pub const DP_TX_RING_SIZE_CFG: u32 = 2 as u32;
pub const DP_TX_COMPL_RING_SIZE_CFG: u32 = 3 as u32;
pub const DP_RX_SW_DESC_NUM_CFG: u32 = 4 as u32;
pub const DP_REO_DST_RING_SIZE_CFG: u32 = 5 as u32;
pub const DP_RXDMA_BUF_RING_SIZE_CFG: u32 = 6 as u32;
pub const DP_RXDMA_REFILL_RING_SIZE_CFG: u32 = 7 as u32;
pub const DP_RX_REFILL_POOL_NUM_CFG: u32 = 8 as u32;

// enum wlan_dp_fb_status
pub const FLOW_BALANCE_SUCCESS: u32 = 0 as u32;
pub const FLOW_BALANCE_NOT_ELIGIBLE: u32 = 1 as u32;

// enum wlan_dp_flow_dir
pub const WLAN_DP_FLOW_DIR_INVALID: u32 = 0 as u32;
pub const WLAN_DP_FLOW_DIR_TX: u32 = 1 as u32;
pub const WLAN_DP_FLOW_DIR_RX: u32 = 2 as u32;
pub const WLAN_DP_FLOW_DIR_BIDI: u32 = 3 as u32;

// enum wlan_dp_resource_level
pub const RESOURCE_LVL_1: u32 = 0 as u32;
pub const RESOURCE_LVL_2: u32 = 1 as u32;
pub const RESOURCE_LVL_MAX: u32 = 2 as u32;

// enum wlan_dp_spm_event_type
pub const WLAN_DP_SPM_EVENT_ACTIVE_FLOW_ADD: u32 = 0 as u32;
pub const WLAN_DP_SPM_EVENT_ACTIVE_FLOW_RETIRE: u32 = 1 as u32;
pub const WLAN_DP_SPM_EVENT_POLICY_ADD: u32 = 2 as u32;
pub const WLAN_DP_SPM_EVENT_POLICY_DELETE: u32 = 3 as u32;
pub const WLAN_DP_SPM_EVENT_SERVICE_MAP: u32 = 4 as u32;
pub const WLAN_DP_SPM_EVENT_SERVICE_DELETE: u32 = 5 as u32;

// enum wlan_dp_stc_burst_state
pub const BURST_DETECTION_INIT: u32 = 0 as u32;
pub const BURST_DETECTION_START: u32 = 1 as u32;
pub const BURST_DETECTION_BURST_START: u32 = 2 as u32;

// enum wlan_dp_stc_periodic_work_state
pub const WLAN_DP_STC_WORK_INIT: u32 = 0 as u32;
pub const WLAN_DP_STC_WORK_STOPPED: u32 = 1 as u32;
pub const WLAN_DP_STC_WORK_STARTED: u32 = 2 as u32;
pub const WLAN_DP_STC_WORK_RUNNING: u32 = 3 as u32;

// enum wlan_dp_stc_timer_state
pub const WLAN_DP_STC_TIMER_INIT: u32 = 0 as u32;
pub const WLAN_DP_STC_TIMER_STOPPED: u32 = 1 as u32;
pub const WLAN_DP_STC_TIMER_STARTED: u32 = 2 as u32;
pub const WLAN_DP_STC_TIMER_RUNNING: u32 = 3 as u32;

// enum wlan_host_dcs_type
pub const WLAN_HOST_DCS_NONE: u32 = 0 as u32;
pub const WLAN_HOST_DCS_CWIM: u32 = 1 as u32;
pub const WLAN_HOST_DCS_WLANIM: u32 = 2 as u32;
pub const WLAN_HOST_DCS_AWGNIM: u32 = 4 as u32;
pub const WLAN_HOST_DCS_AFC: u32 = 8 as u32;

// enum wlan_if_mgr_evt
pub const WLAN_IF_MGR_EV_CONNECT_START: u32 = 0 as u32;
pub const WLAN_IF_MGR_EV_CONNECT_COMPLETE: u32 = 1 as u32;
pub const WLAN_IF_MGR_EV_DISCONNECT_START: u32 = 2 as u32;
pub const WLAN_IF_MGR_EV_DISCONNECT_COMPLETE: u32 = 3 as u32;
pub const WLAN_IF_MGR_EV_VALIDATE_CANDIDATE: u32 = 4 as u32;
pub const WLAN_IF_MGR_EV_AP_START_BSS: u32 = 5 as u32;
pub const WLAN_IF_MGR_EV_AP_START_BSS_COMPLETE: u32 = 6 as u32;
pub const WLAN_IF_MGR_EV_AP_STOP_BSS: u32 = 7 as u32;
pub const WLAN_IF_MGR_EV_AP_STOP_BSS_COMPLETE: u32 = 8 as u32;
pub const WLAN_IF_MGR_EV_AP_START_ACS: u32 = 9 as u32;
pub const WLAN_IF_MGR_EV_AP_STOP_ACS: u32 = 10 as u32;
pub const WLAN_IF_MGR_EV_AP_DONE_ACS: u32 = 11 as u32;
pub const WLAN_IF_MGR_EV_AP_CANCEL_ACS: u32 = 12 as u32;
pub const WLAN_IF_MGR_EV_AP_START_HT40: u32 = 13 as u32;
pub const WLAN_IF_MGR_EV_AP_STOP_HT40: u32 = 14 as u32;
pub const WLAN_IF_MGR_EV_AP_DONE_HT40: u32 = 15 as u32;
pub const WLAN_IF_MGR_EV_AP_CANCEL_HT40: u32 = 16 as u32;
pub const WLAN_IF_MGR_EV_AP_CSA_START: u32 = 17 as u32;
pub const WLAN_IF_MGR_EV_AP_CSA_COMPLETE: u32 = 18 as u32;
pub const WLAN_IF_MGR_EV_STA_CSA_COMPLETE: u32 = 19 as u32;
pub const WLAN_IF_MGR_EV_CONNECT_ACTIVE: u32 = 20 as u32;
pub const WLAN_IF_MGR_EV_NAN_PRE_ENABLE: u32 = 21 as u32;
pub const WLAN_IF_MGR_EV_NAN_POST_ENABLE: u32 = 22 as u32;
pub const WLAN_IF_MGR_EV_NAN_POST_DISABLE: u32 = 23 as u32;
pub const WLAN_IF_MGR_EV_AP_CHANNEL_SELECTED: u32 = 24 as u32;
pub const WLAN_IF_MGR_EV_MAX: u32 = 25 as u32;

// enum wlan_mlo_link_switch_notify_reason
pub const MLO_LINK_SWITCH_NOTIFY_REASON_PRE_START_PRE_SER: u32 = 0 as u32;
pub const MLO_LINK_SWITCH_NOTIFY_REASON_PRE_START_POST_SER: u32 = 1 as u32;
pub const MLO_LINK_SWITCH_NOTIFY_REASON_STOP_FAILURE: u32 = 2 as u32;
pub const MLO_LINK_SWITCH_NOTIFY_REASON_STOP_SUCCESS: u32 = 3 as u32;

// enum wlan_objmgr_obj_type
pub const WLAN_PSOC_OP: u32 = 0 as u32;
pub const WLAN_PDEV_OP: u32 = 1 as u32;
pub const WLAN_VDEV_OP: u32 = 2 as u32;
pub const WLAN_PEER_OP: u32 = 3 as u32;
pub const WLAN_OBJ_TYPE_MAX: u32 = 4 as u32;

// enum wlan_objmgr_ref_dbgid
pub const WLAN_OBJMGR_ID: u32 = 0 as u32;
pub const WLAN_MLME_SB_ID: u32 = 1 as u32;
pub const WLAN_MLME_NB_ID: u32 = 2 as u32;
pub const WLAN_MGMT_SB_ID: u32 = 3 as u32;
pub const WLAN_MGMT_NB_ID: u32 = 4 as u32;
pub const WLAN_HDD_ID_OBJ_MGR: u32 = 5 as u32;
pub const WLAN_OSIF_ID: u32 = 6 as u32;
pub const WLAN_LEGACY_MAC_ID: u32 = 7 as u32;
pub const WLAN_LEGACY_WMA_ID: u32 = 8 as u32;
pub const WLAN_SERIALIZATION_ID: u32 = 9 as u32;
pub const WLAN_PMO_ID: u32 = 10 as u32;
pub const WLAN_LEGACY_SME_ID: u32 = 11 as u32;
pub const WLAN_SCAN_ID: u32 = 12 as u32;
pub const WLAN_WIFI_POS_CORE_ID: u32 = 13 as u32;
pub const WLAN_DFS_ID: u32 = 14 as u32;
pub const WLAN_P2P_ID: u32 = 15 as u32;
pub const WLAN_TDLS_SB_ID: u32 = 16 as u32;
pub const WLAN_TDLS_NB_ID: u32 = 17 as u32;
pub const WLAN_ATF_ID: u32 = 18 as u32;
pub const WLAN_CRYPTO_ID: u32 = 19 as u32;
pub const WLAN_NAN_ID: u32 = 20 as u32;
pub const WLAN_REGULATORY_SB_ID: u32 = 21 as u32;
pub const WLAN_REGULATORY_NB_ID: u32 = 22 as u32;
pub const WLAN_OFFCHAN_TXRX_ID: u32 = 23 as u32;
pub const WLAN_POLICY_MGR_ID: u32 = 24 as u32;
pub const WLAN_SON_ID: u32 = 25 as u32;
pub const WLAN_SA_API_ID: u32 = 26 as u32;
pub const WLAN_SPECTRAL_ID: u32 = 27 as u32;
pub const WLAN_SPLITMAC_ID: u32 = 28 as u32;
pub const WLAN_DEBUG_ID: u32 = 29 as u32;
pub const WLAN_DIRECT_BUF_RX_ID: u32 = 30 as u32;
pub const WLAN_DISA_ID: u32 = 31 as u32;
pub const WLAN_FTM_ID: u32 = 32 as u32;
pub const WLAN_FD_ID: u32 = 33 as u32;
pub const WLAN_OCB_NB_ID: u32 = 34 as u32;
pub const WLAN_OCB_SB_ID: u32 = 35 as u32;
pub const WLAN_INIT_DEINIT_ID: u32 = 36 as u32;
pub const WLAN_IPA_ID: u32 = 37 as u32;
pub const WLAN_CP_STATS_ID: u32 = 38 as u32;
pub const WLAN_GREEN_AP_ID: u32 = 39 as u32;
pub const WLAN_WIFI_POS_OSIF_ID: u32 = 40 as u32;
pub const WLAN_WIFI_POS_TGT_IF_ID: u32 = 41 as u32;
pub const WLAN_MLME_OBJ_DEL_ID: u32 = 42 as u32;
pub const WLAN_ACTION_OUI_ID: u32 = 43 as u32;
pub const WLAN_LEGACY_SAP_ID: u32 = 44 as u32;
pub const WLAN_PDEV_TARGET_IF_ID: u32 = 45 as u32;
pub const WLAN_MLME_SER_IF_ID: u32 = 46 as u32;
pub const WLAN_SCHEDULER_ID: u32 = 47 as u32;
pub const WLAN_CFR_ID: u32 = 48 as u32;
pub const WLAN_VDEV_TARGET_IF_ID: u32 = 49 as u32;
pub const WLAN_RX_PKT_TAG_ID: u32 = 50 as u32;
pub const WLAN_INTEROP_ISSUES_AP_ID: u32 = 51 as u32;
pub const WLAN_WDS_ID: u32 = 52 as u32;
pub const WLAN_PROXY_ARP_ID: u32 = 53 as u32;
pub const WLAN_WNM_ID: u32 = 54 as u32;
pub const WLAN_RRM_ID: u32 = 55 as u32;
pub const WLAN_TR69_ID: u32 = 56 as u32;
pub const WLAN_MGMT_RX_ID: u32 = 57 as u32;
pub const WLAN_MGMT_TX_ID: u32 = 58 as u32;
pub const WLAN_NSS_IF_ID: u32 = 59 as u32;
pub const WLAN_MBO_ID: u32 = 60 as u32;
pub const WLAN_RTT_ID: u32 = 61 as u32;
pub const WLAN_ALD_ID: u32 = 62 as u32;
pub const WLAN_ME_ID: u32 = 63 as u32;
pub const WLAN_MGMT_HANDLER_ID: u32 = 64 as u32;
pub const WLAN_MLME_HANDLER_ID: u32 = 65 as u32;
pub const WLAN_DBDC_ID: u32 = 66 as u32;
pub const WLAN_MLME_OBJMGR_ID: u32 = 67 as u32;
pub const WLAN_OFFCHAN_TX_ID: u32 = 68 as u32;
pub const WLAN_MISC_ID: u32 = 69 as u32;
pub const WLAN_FWOL_NB_ID: u32 = 70 as u32;
pub const WLAN_FWOL_SB_ID: u32 = 71 as u32;
pub const WLAN_PSOC_TARGET_IF_ID: u32 = 72 as u32;
pub const FTM_TIME_SYNC_ID: u32 = 73 as u32;
pub const WLAN_PKT_CAPTURE_ID: u32 = 74 as u32;
pub const WLAN_DCS_ID: u32 = 75 as u32;
pub const WLAN_IOT_SIM_ID: u32 = 76 as u32;
pub const WLAN_MLME_CM_ID: u32 = 77 as u32;
pub const WLAN_IF_MGR_ID: u32 = 78 as u32;
pub const WLAN_OSIF_SCAN_ID: u32 = 79 as u32;
pub const WLAN_OSIF_MGMT_ID: u32 = 80 as u32;
pub const WLAN_OSIF_STATS_ID: u32 = 81 as u32;
pub const WLAN_OSIF_NAN_ID: u32 = 82 as u32;
pub const WLAN_OSIF_P2P_ID: u32 = 83 as u32;
pub const WLAN_OSIF_OCB_ID: u32 = 84 as u32;
pub const WLAN_OSIF_SPECTRAL_ID: u32 = 85 as u32;
pub const WLAN_OSIF_POWER_ID: u32 = 86 as u32;
pub const WLAN_OSIF_TDLS_ID: u32 = 87 as u32;
pub const WLAN_OSIF_CM_ID: u32 = 88 as u32;
pub const WLAN_TXRX_STREAMS_ID: u32 = 89 as u32;
pub const WLAN_MLO_MGR_ID: u32 = 90 as u32;
pub const WLAN_MBSS_ID: u32 = 91 as u32;
pub const WLAN_MGMT_RX_REO_ID: u32 = 92 as u32;
pub const WLAN_MGMT_RX_REO_SIM_ID: u32 = 93 as u32;
pub const WLAN_TWT_ID: u32 = 94 as u32;
pub const WLAN_LITE_MON_ID: u32 = 95 as u32;
pub const WLAN_PRE_CAC_ID: u32 = 96 as u32;
pub const WLAN_DP_ID: u32 = 97 as u32;
pub const WLAN_UMAC_RESET_ID: u32 = 98 as u32;
pub const WLAN_COAP_ID: u32 = 99 as u32;
pub const WLAN_SAWF_ID: u32 = 100 as u32;
pub const WLAN_QMI_ID: u32 = 101 as u32;
pub const WLAN_AFC_ID: u32 = 102 as u32;
pub const WLAN_INTRA_BSS: u32 = 103 as u32;
pub const WLAN_ROAM_ID: u32 = 104 as u32;
pub const WLAN_LL_SAP_ID: u32 = 105 as u32;
pub const WLAN_COEX_ID: u32 = 106 as u32;
pub const WLAN_WIFI_RADAR_ID: u32 = 107 as u32;
pub const WLAN_REF_ID_MAX: u32 = 108 as u32;

// enum wlan_op_mode
pub const wlan_op_mode_unknown: u32 = 0 as u32;
pub const wlan_op_mode_ap: u32 = 1 as u32;
pub const wlan_op_mode_ibss: u32 = 2 as u32;
pub const wlan_op_mode_sta: u32 = 3 as u32;
pub const wlan_op_mode_monitor: u32 = 4 as u32;
pub const wlan_op_mode_ocb: u32 = 5 as u32;
pub const wlan_op_mode_ndi: u32 = 6 as u32;
pub const wlan_op_mode_passthru: u32 = 7 as u32;

// enum wlan_peer_type
pub const WLAN_PEER_SELF: u32 = 1 as u32;
pub const WLAN_PEER_AP: u32 = 2 as u32;
pub const WLAN_PEER_P2P_GO: u32 = 3 as u32;
pub const WLAN_PEER_STA: u32 = 4 as u32;
pub const WLAN_PEER_P2P_CLI: u32 = 5 as u32;
pub const WLAN_PEER_TDLS: u32 = 6 as u32;
pub const WLAN_PEER_NAWDS: u32 = 7 as u32;
pub const WLAN_PEER_STA_TEMP: u32 = 8 as u32;
pub const WLAN_PEER_IBSS: u32 = 9 as u32;
pub const WLAN_PEER_NDP: u32 = 10 as u32;
pub const WLAN_PEER_MLO_TEMP: u32 = 11 as u32;
pub const WLAN_PEER_RTT_PASN: u32 = 12 as u32;
pub const WLAN_PEER_MLO_BRIDGE: u32 = 13 as u32;
pub const WLAN_PEER_NAN_PASN: u32 = 14 as u32;
pub const WLAN_PEER_PASSTHRU: u32 = 15 as u32;

// enum wlan_phymode
pub const WLAN_PHYMODE_AUTO: u32 = 0 as u32;
pub const WLAN_PHYMODE_11A: u32 = 1 as u32;
pub const WLAN_PHYMODE_11B: u32 = 2 as u32;
pub const WLAN_PHYMODE_11G: u32 = 3 as u32;
pub const WLAN_PHYMODE_11G_ONLY: u32 = 4 as u32;
pub const WLAN_PHYMODE_11NA_HT20: u32 = 5 as u32;
pub const WLAN_PHYMODE_11NG_HT20: u32 = 6 as u32;
pub const WLAN_PHYMODE_11NA_HT40: u32 = 7 as u32;
pub const WLAN_PHYMODE_11NG_HT40PLUS: u32 = 8 as u32;
pub const WLAN_PHYMODE_11NG_HT40MINUS: u32 = 9 as u32;
pub const WLAN_PHYMODE_11NG_HT40: u32 = 10 as u32;
pub const WLAN_PHYMODE_11AC_VHT20: u32 = 11 as u32;
pub const WLAN_PHYMODE_11AC_VHT20_2G: u32 = 12 as u32;
pub const WLAN_PHYMODE_11AC_VHT40: u32 = 13 as u32;
pub const WLAN_PHYMODE_11AC_VHT40PLUS_2G: u32 = 14 as u32;
pub const WLAN_PHYMODE_11AC_VHT40MINUS_2G: u32 = 15 as u32;
pub const WLAN_PHYMODE_11AC_VHT40_2G: u32 = 16 as u32;
pub const WLAN_PHYMODE_11AC_VHT80: u32 = 17 as u32;
pub const WLAN_PHYMODE_11AC_VHT80_2G: u32 = 18 as u32;
pub const WLAN_PHYMODE_11AC_VHT160: u32 = 19 as u32;
pub const WLAN_PHYMODE_11AC_VHT80_80: u32 = 20 as u32;
pub const WLAN_PHYMODE_11AXA_HE20: u32 = 21 as u32;
pub const WLAN_PHYMODE_11AXG_HE20: u32 = 22 as u32;
pub const WLAN_PHYMODE_11AXA_HE40: u32 = 23 as u32;
pub const WLAN_PHYMODE_11AXG_HE40PLUS: u32 = 24 as u32;
pub const WLAN_PHYMODE_11AXG_HE40MINUS: u32 = 25 as u32;
pub const WLAN_PHYMODE_11AXG_HE40: u32 = 26 as u32;
pub const WLAN_PHYMODE_11AXA_HE80: u32 = 27 as u32;
pub const WLAN_PHYMODE_11AXG_HE80: u32 = 28 as u32;
pub const WLAN_PHYMODE_11AXA_HE160: u32 = 29 as u32;
pub const WLAN_PHYMODE_11AXA_HE80_80: u32 = 30 as u32;
pub const WLAN_PHYMODE_11BEA_EHT20: u32 = 31 as u32;
pub const WLAN_PHYMODE_11BEG_EHT20: u32 = 32 as u32;
pub const WLAN_PHYMODE_11BEA_EHT40: u32 = 33 as u32;
pub const WLAN_PHYMODE_11BEG_EHT40PLUS: u32 = 34 as u32;
pub const WLAN_PHYMODE_11BEG_EHT40MINUS: u32 = 35 as u32;
pub const WLAN_PHYMODE_11BEG_EHT40: u32 = 36 as u32;
pub const WLAN_PHYMODE_11BEA_EHT80: u32 = 37 as u32;
pub const WLAN_PHYMODE_11BEG_EHT80: u32 = 38 as u32;
pub const WLAN_PHYMODE_11BEA_EHT160: u32 = 39 as u32;
pub const WLAN_PHYMODE_11BEA_EHT320: u32 = 40 as u32;
pub const WLAN_PHYMODE_MAX: u32 = 41 as u32;

// enum wlan_qmi_wfds_mem_arenas
pub const QMI_WFDS_MEM_ARENA_TX_BUFFERS: u32 = 0 as u32;
pub const QMI_WFDS_MEM_ARENA_CE_TX_MSG_BUFFERS: u32 = 1 as u32;
pub const QMI_WFDS_MEM_ARENA_CE_RX_MSG_BUFFERS: u32 = 2 as u32;

// enum wlan_qmi_wfds_pipe_dir
pub const QMI_WFDS_PIPEDIR_NONE: u32 = 0 as u32;
pub const QMI_WFDS_PIPEDIR_IN: u32 = 1 as u32;
pub const QMI_WFDS_PIPEDIR_OUT: u32 = 2 as u32;

// enum wlan_qmi_wfds_srng_dir
pub const QMI_WFDS_SRNG_SOURCE_RING: u32 = 0 as u32;
pub const QMI_WFDS_SRNG_DESTINATION_RING: u32 = 1 as u32;

// enum wlan_qmi_wfds_status
pub const QMI_WFDS_STATUS_SUCCESS: u32 = 0 as u32;
pub const QMI_WFDS_STATUS_FAILURE: u32 = 1 as u32;

// enum wlan_serialization_cancel_type
pub const WLAN_SER_CANCEL_SINGLE_SCAN: u32 = 0 as u32;
pub const WLAN_SER_CANCEL_PDEV_SCANS: u32 = 1 as u32;
pub const WLAN_SER_CANCEL_VDEV_SCANS: u32 = 2 as u32;
pub const WLAN_SER_CANCEL_VDEV_HOST_SCANS: u32 = 3 as u32;
pub const WLAN_SER_CANCEL_PDEV_NON_SCAN_CMD: u32 = 4 as u32;
pub const WLAN_SER_CANCEL_VDEV_NON_SCAN_CMD: u32 = 5 as u32;
pub const WLAN_SER_CANCEL_VDEV_NON_SCAN_CMD_TYPE: u32 = 6 as u32;
pub const WLAN_SER_CANCEL_VDEV_NON_SCAN_NB_CMD: u32 = 7 as u32;
pub const WLAN_SER_CANCEL_NON_SCAN_CMD: u32 = 8 as u32;
pub const WLAN_SER_CANCEL_MAX: u32 = 9 as u32;

// enum wlan_serialization_cb_reason
pub const WLAN_SER_CB_ACTIVATE_CMD: u32 = 0 as u32;
pub const WLAN_SER_CB_CANCEL_CMD: u32 = 1 as u32;
pub const WLAN_SER_CB_RELEASE_MEM_CMD: u32 = 2 as u32;
pub const WLAN_SER_CB_ACTIVE_CMD_TIMEOUT: u32 = 3 as u32;

// enum wlan_serialization_cmd_type
pub const WLAN_SER_CMD_SCAN: u32 = 0 as u32;
pub const WLAN_SER_CMD_NONSCAN: u32 = 1 as u32;
pub const WLAN_SER_CMD_FORCE_DISASSOC_STA: u32 = 2 as u32;
pub const WLAN_SER_CMD_FORCE_DEAUTH_STA: u32 = 3 as u32;
pub const WLAN_SER_CMD_PERFORM_PRE_AUTH: u32 = 4 as u32;
pub const WLAN_SER_CMD_WM_STATUS_CHANGE: u32 = 5 as u32;
pub const WLAN_SER_CMD_NDP_INIT_REQ: u32 = 6 as u32;
pub const WLAN_SER_CMD_NDP_RESP_REQ: u32 = 7 as u32;
pub const WLAN_SER_CMD_NDP_DATA_END_INIT_REQ: u32 = 8 as u32;
pub const WLAN_SER_CMD_NDP_END_ALL_REQ: u32 = 9 as u32;
pub const WLAN_SER_CMD_ADDTS: u32 = 10 as u32;
pub const WLAN_SER_CMD_DELTS: u32 = 11 as u32;
pub const WLAN_SER_CMD_TDLS_SEND_MGMT: u32 = 12 as u32;
pub const WLAN_SER_CMD_TDLS_ADD_PEER: u32 = 13 as u32;
pub const WLAN_SER_CMD_TDLS_DEL_PEER: u32 = 14 as u32;
pub const WLAN_SER_CMD_SET_HW_MODE: u32 = 15 as u32;
pub const WLAN_SER_CMD_NSS_UPDATE: u32 = 16 as u32;
pub const WLAN_SER_CMD_SET_DUAL_MAC_CONFIG: u32 = 17 as u32;
pub const WLAN_SER_CMD_SET_ANTENNA_MODE: u32 = 18 as u32;
pub const WLAN_SER_CMD_VDEV_DELETE: u32 = 19 as u32;
pub const WLAN_SER_CMD_VDEV_START_BSS: u32 = 20 as u32;
pub const WLAN_SER_CMD_VDEV_STOP_BSS: u32 = 21 as u32;
pub const WLAN_SER_CMD_VDEV_CONNECT: u32 = 22 as u32;
pub const WLAN_SER_CMD_VDEV_DISCONNECT: u32 = 23 as u32;
pub const WLAN_SER_CMD_VDEV_RESTART: u32 = 24 as u32;
pub const WLAN_SER_CMD_PDEV_RESTART: u32 = 25 as u32;
pub const WLAN_SER_CMD_PDEV_CSA_RESTART: u32 = 26 as u32;
pub const WLAN_SER_CMD_VDEV_ROAM: u32 = 27 as u32;
pub const WLAN_SER_CMD_SET_MLO_LINK: u32 = 28 as u32;
pub const WLAN_SER_CMD_MLO_VDEV_LINK_SWITCH: u32 = 29 as u32;
pub const WLAN_SER_CMD_SAP_BW_UPDATE: u32 = 30 as u32;
pub const WLAN_SER_CMD_HIGH_AP_AVAILABILITY: u32 = 31 as u32;
pub const WLAN_SER_CMD_MAX: u32 = 32 as u32;

// enum wlan_serialization_status
pub const WLAN_SER_CMD_PENDING: u32 = 0 as u32;
pub const WLAN_SER_CMD_ACTIVE: u32 = 1 as u32;
pub const WLAN_SER_CMD_DENIED_RULES_FAILED: u32 = 2 as u32;
pub const WLAN_SER_CMD_DENIED_LIST_FULL: u32 = 3 as u32;
pub const WLAN_SER_CMD_QUEUE_DISABLED: u32 = 4 as u32;
pub const WLAN_SER_CMD_ALREADY_EXISTS: u32 = 5 as u32;
pub const WLAN_SER_CMD_DENIED_UNSPECIFIED: u32 = 6 as u32;

// enum wlan_stc_sampling_state
pub const WLAN_DP_SAMPLING_STATE_INIT: u32 = 0 as u32;
pub const WLAN_DP_SAMPLING_STATE_FLOW_ADDED: u32 = 1 as u32;
pub const WLAN_DP_SAMPLING_STATE_SAMPLING_START: u32 = 2 as u32;
pub const WLAN_DP_SAMPLING_STATE_SAMPLING_BURST_STATS: u32 = 3 as u32;
pub const WLAN_DP_SAMPLING_STATE_SAMPLING_DONE: u32 = 4 as u32;
pub const WLAN_DP_SAMPLING_STATE_SAMPLING_FAIL: u32 = 5 as u32;
pub const WLAN_DP_SAMPLING_STATE_SAMPLES_SENT: u32 = 6 as u32;
pub const WLAN_DP_SAMPLING_STATE_CLASSIFIED: u32 = 7 as u32;

// enum wlan_tp_level
pub const WLAN_SVC_TP_NONE: u32 = 0 as u32;
pub const WLAN_SVC_TP_LOW: u32 = 1 as u32;
pub const WLAN_SVC_TP_MEDIUM: u32 = 2 as u32;
pub const WLAN_SVC_TP_HIGH: u32 = 3 as u32;

// enum wlan_twt_commands
pub const WLAN_TWT_NONE: u32 = 0 as u32;
pub const WLAN_TWT_SETUP: u32 = 1 as u32;
pub const WLAN_TWT_TERMINATE: u32 = 2 as u32;
pub const WLAN_TWT_SUSPEND: u32 = 4 as u32;
pub const WLAN_TWT_RESUME: u32 = 8 as u32;
pub const WLAN_TWT_NUDGE: u32 = 16 as u32;
pub const WLAN_TWT_STATISTICS: u32 = 32 as u32;
pub const WLAN_TWT_CLEAR_STATISTICS: u32 = 64 as u32;
pub const WLAN_TWT_ANY: u32 = 255 as u32;

// enum wlan_twt_session_state
pub const WLAN_TWT_SETUP_STATE_NOT_ESTABLISHED: u32 = 0 as u32;
pub const WLAN_TWT_SETUP_STATE_ACTIVE: u32 = 1 as u32;
pub const WLAN_TWT_SETUP_STATE_SUSPEND: u32 = 2 as u32;

// enum wlan_umac_comp_id
pub const WLAN_UMAC_COMP_MLME: u32 = 0 as u32;
pub const WLAN_UMAC_COMP_MGMT_TXRX: u32 = 1 as u32;
pub const WLAN_UMAC_COMP_SERIALIZATION: u32 = 2 as u32;
pub const WLAN_UMAC_COMP_SCAN: u32 = 3 as u32;
pub const WLAN_UMAC_COMP_PMO: u32 = 4 as u32;
pub const WLAN_UMAC_COMP_P2P: u32 = 5 as u32;
pub const WLAN_UMAC_COMP_POLICY_MGR: u32 = 6 as u32;
pub const WLAN_UMAC_COMP_CONFIG: u32 = 7 as u32;
pub const WLAN_TARGET_IF_COMP_DIRECT_BUF_RX: u32 = 8 as u32;
pub const WLAN_UMAC_COMP_WIFI_POS: u32 = 9 as u32;
pub const WLAN_UMAC_COMP_TDLS: u32 = 10 as u32;
pub const WLAN_UMAC_COMP_ATF: u32 = 11 as u32;
pub const WLAN_UMAC_COMP_SA_API: u32 = 12 as u32;
pub const WLAN_UMAC_COMP_REGULATORY: u32 = 13 as u32;
pub const WLAN_UMAC_COMP_CRYPTO: u32 = 14 as u32;
pub const WLAN_UMAC_COMP_NAN: u32 = 15 as u32;
pub const WLAN_UMAC_COMP_DFS: u32 = 16 as u32;
pub const WLAN_UMAC_COMP_OFFCHAN_TXRX: u32 = 17 as u32;
pub const WLAN_UMAC_COMP_SON: u32 = 18 as u32;
pub const WLAN_UMAC_COMP_SPECTRAL: u32 = 19 as u32;
pub const WLAN_UMAC_COMP_SPLITMAC: u32 = 20 as u32;
pub const WLAN_UMAC_COMP_DISA: u32 = 21 as u32;
pub const WLAN_UMAC_COMP_GREEN_AP: u32 = 22 as u32;
pub const WLAN_UMAC_COMP_FTM: u32 = 23 as u32;
pub const WLAN_UMAC_COMP_FD: u32 = 24 as u32;
pub const WLAN_UMAC_COMP_OCB: u32 = 25 as u32;
pub const WLAN_UMAC_COMP_IPA: u32 = 26 as u32;
pub const WLAN_UMAC_COMP_CP_STATS: u32 = 27 as u32;
pub const WLAN_UMAC_COMP_ACTION_OUI: u32 = 28 as u32;
pub const WLAN_UMAC_COMP_FWOL: u32 = 29 as u32;
pub const WLAN_UMAC_COMP_CFR: u32 = 30 as u32;
pub const WLAN_UMAC_COMP_INTEROP_ISSUES_AP: u32 = 31 as u32;
pub const WLAN_UMAC_COMP_DENYLIST_MGR: u32 = 32 as u32;
pub const WLAN_UMAC_COMP_COEX: u32 = 33 as u32;
pub const WLAN_UMAC_COMP_FTM_TIME_SYNC: u32 = 34 as u32;
pub const WLAN_UMAC_COMP_PKT_CAPTURE: u32 = 35 as u32;
pub const WLAN_UMAC_COMP_DCS: u32 = 36 as u32;
pub const WLAN_IOT_SIM_COMP: u32 = 37 as u32;
pub const WLAN_UMAC_COMP_IF_MGR: u32 = 38 as u32;
pub const WLAN_UMAC_COMP_GPIO: u32 = 39 as u32;
pub const WLAN_UMAC_COMP_MLO_MGR: u32 = 40 as u32;
pub const WLAN_UMAC_COMP_REPEATER: u32 = 41 as u32;
pub const WLAN_UMAC_COMP_MBSS: u32 = 42 as u32;
pub const WLAN_UMAC_COMP_WIFI_RADAR: u32 = 43 as u32;
pub const WLAN_UMAC_COMP_TWT: u32 = 44 as u32;
pub const WLAN_UMAC_COMP_PRE_CAC: u32 = 45 as u32;
pub const WLAN_COMP_DP: u32 = 46 as u32;
pub const WLAN_COMP_TELEMETRY_AGENT: u32 = 47 as u32;
pub const WLAN_UMAC_COMP_COAP: u32 = 48 as u32;
pub const WLAN_UMAC_COMP_QMI: u32 = 49 as u32;
pub const WLAN_UMAC_COMP_AFC: u32 = 50 as u32;
pub const WLAN_UMAC_COMP_SAWF: u32 = 51 as u32;
pub const WLAN_UMAC_COMP_LL_SAP: u32 = 52 as u32;
pub const WLAN_UMAC_COMP_MGMT_RX_SRNG: u32 = 53 as u32;
pub const WLAN_UMAC_COMP_ID_MAX: u32 = 54 as u32;

// enum wlan_vdev_state
pub const WLAN_VDEV_S_INIT: u32 = 0 as u32;
pub const WLAN_VDEV_S_START: u32 = 1 as u32;
pub const WLAN_VDEV_S_DFS_CAC_WAIT: u32 = 2 as u32;
pub const WLAN_VDEV_S_UP: u32 = 3 as u32;
pub const WLAN_VDEV_S_SUSPEND: u32 = 4 as u32;
pub const WLAN_VDEV_S_STOP: u32 = 5 as u32;
pub const WLAN_VDEV_S_MAX: u32 = 6 as u32;
pub const WLAN_VDEV_SS_START_START_PROGRESS: u32 = 7 as u32;
pub const WLAN_VDEV_SS_START_RESTART_PROGRESS: u32 = 8 as u32;
pub const WLAN_VDEV_SS_START_CONN_PROGRESS: u32 = 9 as u32;
pub const WLAN_VDEV_SS_START_DISCONN_PROGRESS: u32 = 10 as u32;
pub const WLAN_VDEV_SS_SUSPEND_SUSPEND_DOWN: u32 = 11 as u32;
pub const WLAN_VDEV_SS_SUSPEND_SUSPEND_RESTART: u32 = 12 as u32;
pub const WLAN_VDEV_SS_SUSPEND_HOST_RESTART: u32 = 13 as u32;
pub const WLAN_VDEV_SS_SUSPEND_CSA_RESTART: u32 = 14 as u32;
pub const WLAN_VDEV_SS_STOP_STOP_PROGRESS: u32 = 15 as u32;
pub const WLAN_VDEV_SS_STOP_DOWN_PROGRESS: u32 = 16 as u32;
pub const WLAN_VDEV_SS_IDLE: u32 = 17 as u32;
pub const WLAN_VDEV_SS_MLO_SYNC_WAIT: u32 = 18 as u32;
pub const WLAN_VDEV_SS_UP_ACTIVE: u32 = 19 as u32;
pub const WLAN_VDEV_SS_MAX: u32 = 20 as u32;

// enum wlm_ll_level
pub const WLM_LL_NORMAL: u32 = 0 as u32;
pub const WLM_LL_LOW: u32 = 1 as u32;
pub const WLM_LL_MAX: u32 = 2 as u32;

// enum wmi_conv_event_id
pub const wmi_service_ready_event_id: u32 = 0 as u32;
pub const wmi_ready_event_id: u32 = 1 as u32;
pub const wmi_dbg_msg_event_id: u32 = 2 as u32;
pub const wmi_scan_event_id: u32 = 3 as u32;
pub const wmi_echo_event_id: u32 = 4 as u32;
pub const wmi_update_stats_event_id: u32 = 5 as u32;
pub const wmi_inst_rssi_stats_event_id: u32 = 6 as u32;
pub const wmi_vdev_start_resp_event_id: u32 = 7 as u32;
pub const wmi_vdev_standby_req_event_id: u32 = 8 as u32;
pub const wmi_vdev_resume_req_event_id: u32 = 9 as u32;
pub const wmi_vdev_stopped_event_id: u32 = 10 as u32;
pub const wmi_peer_sta_kickout_event_id: u32 = 11 as u32;
pub const wmi_host_swba_event_id: u32 = 12 as u32;
pub const wmi_tbttoffset_update_event_id: u32 = 13 as u32;
pub const wmi_mgmt_rx_event_id: u32 = 14 as u32;
pub const wmi_chan_info_event_id: u32 = 15 as u32;
pub const wmi_phyerr_event_id: u32 = 16 as u32;
pub const wmi_roam_event_id: u32 = 17 as u32;
pub const wmi_profile_match: u32 = 18 as u32;
pub const wmi_debug_print_event_id: u32 = 19 as u32;
pub const wmi_pdev_qvit_event_id: u32 = 20 as u32;
pub const wmi_wlan_profile_data_event_id: u32 = 21 as u32;
pub const wmi_rtt_meas_report_event_id: u32 = 22 as u32;
pub const wmi_tsf_meas_report_event_id: u32 = 23 as u32;
pub const wmi_rtt_error_report_event_id: u32 = 24 as u32;
pub const wmi_rtt_keepalive_event_id: u32 = 25 as u32;
pub const wmi_oem_cap_event_id: u32 = 26 as u32;
pub const wmi_oem_meas_report_event_id: u32 = 27 as u32;
pub const wmi_oem_report_event_id: u32 = 28 as u32;
pub const wmi_nan_event_id: u32 = 29 as u32;
pub const wmi_wow_wakeup_host_event_id: u32 = 30 as u32;
pub const wmi_gtk_offload_status_event_id: u32 = 31 as u32;
pub const wmi_gtk_rekey_fail_event_id: u32 = 32 as u32;
pub const wmi_dcs_interference_event_id: u32 = 33 as u32;
pub const wmi_pdev_tpc_config_event_id: u32 = 34 as u32;
pub const wmi_csa_handling_event_id: u32 = 35 as u32;
pub const wmi_gpio_input_event_id: u32 = 36 as u32;
pub const wmi_peer_ratecode_list_event_id: u32 = 37 as u32;
pub const wmi_generic_buffer_event_id: u32 = 38 as u32;
pub const wmi_mcast_buf_release_event_id: u32 = 39 as u32;
pub const wmi_mcast_list_ageout_event_id: u32 = 40 as u32;
pub const wmi_vdev_get_keepalive_event_id: u32 = 41 as u32;
pub const wmi_wds_peer_event_id: u32 = 42 as u32;
pub const wmi_peer_sta_ps_statechg_event_id: u32 = 43 as u32;
pub const wmi_pdev_fips_event_id: u32 = 44 as u32;
pub const wmi_tt_stats_event_id: u32 = 45 as u32;
pub const wmi_pdev_channel_hopping_event_id: u32 = 46 as u32;
pub const wmi_pdev_ani_cck_level_event_id: u32 = 47 as u32;
pub const wmi_pdev_ani_ofdm_level_event_id: u32 = 48 as u32;
pub const wmi_pdev_reserve_ast_entry_event_id: u32 = 49 as u32;
pub const wmi_pdev_nfcal_power_event_id: u32 = 50 as u32;
pub const wmi_pdev_tpc_event_id: u32 = 51 as u32;
pub const wmi_pdev_get_ast_info_event_id: u32 = 52 as u32;
pub const wmi_pdev_temperature_event_id: u32 = 53 as u32;
pub const wmi_pdev_nfcal_power_all_channels_event_id: u32 = 54 as u32;
pub const wmi_pdev_bss_chan_info_event_id: u32 = 55 as u32;
pub const wmi_mu_report_event_id: u32 = 56 as u32;
pub const wmi_pdev_utf_event_id: u32 = 57 as u32;
pub const wmi_pdev_dump_event_id: u32 = 58 as u32;
pub const wmi_tx_pause_event_id: u32 = 59 as u32;
pub const wmi_dfs_radar_event_id: u32 = 60 as u32;
pub const wmi_pdev_l1ss_track_event_id: u32 = 61 as u32;
pub const wmi_service_ready_ext_event_id: u32 = 62 as u32;
pub const wmi_vdev_install_key_complete_event_id: u32 = 63 as u32;
pub const wmi_vdev_mcc_bcn_intvl_change_req_event_id: u32 = 64 as u32;
pub const wmi_vdev_tsf_report_event_id: u32 = 65 as u32;
pub const wmi_peer_info_event_id: u32 = 66 as u32;
pub const wmi_peer_tx_fail_cnt_thr_event_id: u32 = 67 as u32;
pub const wmi_peer_estimated_linkspeed_event_id: u32 = 68 as u32;
pub const wmi_peer_state_event_id: u32 = 69 as u32;
pub const wmi_offload_bcn_tx_status_event_id: u32 = 70 as u32;
pub const wmi_offload_prob_resp_tx_status_event_id: u32 = 71 as u32;
pub const wmi_mgmt_tx_completion_event_id: u32 = 72 as u32;
pub const wmi_tx_delba_complete_event_id: u32 = 73 as u32;
pub const wmi_tx_addba_complete_event_id: u32 = 74 as u32;
pub const wmi_ba_rsp_ssn_event_id: u32 = 75 as u32;
pub const wmi_aggr_state_trig_event_id: u32 = 76 as u32;
pub const wmi_roam_synch_event_id: u32 = 77 as u32;
pub const wmi_roam_synch_frame_event_id: u32 = 78 as u32;
pub const wmi_p2p_disc_event_id: u32 = 79 as u32;
pub const wmi_p2p_noa_event_id: u32 = 80 as u32;
pub const wmi_p2p_lo_stop_event_id: u32 = 81 as u32;
pub const wmi_vdev_add_macaddr_rx_filter_event_id: u32 = 82 as u32;
pub const wmi_pdev_resume_event_id: u32 = 83 as u32;
pub const wmi_d0_wow_disable_ack_event_id: u32 = 84 as u32;
pub const wmi_wow_initial_wakeup_event_id: u32 = 85 as u32;
pub const wmi_stats_ext_event_id: u32 = 86 as u32;
pub const wmi_iface_link_stats_event_id: u32 = 87 as u32;
pub const wmi_peer_link_stats_event_id: u32 = 88 as u32;
pub const wmi_radio_link_stats_link: u32 = 89 as u32;
pub const wmi_update_fw_mem_dump_event_id: u32 = 90 as u32;
pub const wmi_diag_event_id_log_supported_event_id: u32 = 91 as u32;
pub const wmi_nlo_match_event_id: u32 = 92 as u32;
pub const wmi_nlo_scan_complete_event_id: u32 = 93 as u32;
pub const wmi_apfind_event_id: u32 = 94 as u32;
pub const wmi_passpoint_match_event_id: u32 = 95 as u32;
pub const wmi_chatter_pc_query_event_id: u32 = 96 as u32;
pub const wmi_pdev_ftm_intg_event_id: u32 = 97 as u32;
pub const wmi_wlan_freq_avoid_event_id: u32 = 98 as u32;
pub const wmi_thermal_mgmt_event_id: u32 = 99 as u32;
pub const wmi_diag_container_event_id: u32 = 100 as u32;
pub const wmi_host_auto_shutdown_event_id: u32 = 101 as u32;
pub const wmi_update_whal_mib_stats_event_id: u32 = 102 as u32;
pub const wmi_update_vdev_rate_stats_event_id: u32 = 103 as u32;
pub const wmi_diag_event_id: u32 = 104 as u32;
pub const wmi_unit_test_event_id: u32 = 105 as u32;
pub const wmi_ocb_set_sched_event_id: u32 = 106 as u32;
pub const wmi_dbg_mesg_flush_complete_event_id: u32 = 107 as u32;
pub const wmi_rssi_breach_event_id: u32 = 108 as u32;
pub const wmi_uploadh_event_id: u32 = 109 as u32;
pub const wmi_captureh_event_id: u32 = 110 as u32;
pub const wmi_rfkill_state_change_event_id: u32 = 111 as u32;
pub const wmi_tdls_peer_event_id: u32 = 112 as u32;
pub const wmi_batch_scan_enabled_event_id: u32 = 113 as u32;
pub const wmi_batch_scan_result_event_id: u32 = 114 as u32;
pub const wmi_lpi_result_event_id: u32 = 115 as u32;
pub const wmi_lpi_status_event_id: u32 = 116 as u32;
pub const wmi_lpi_handoff_event_id: u32 = 117 as u32;
pub const wmi_extscan_start_stop_event_id: u32 = 118 as u32;
pub const wmi_extscan_operation_event_id: u32 = 119 as u32;
pub const wmi_extscan_table_usage_event_id: u32 = 120 as u32;
pub const wmi_extscan_cached_results_event_id: u32 = 121 as u32;
pub const wmi_extscan_wlan_change_results_event_id: u32 = 122 as u32;
pub const wmi_extscan_hotlist_match_event_id: u32 = 123 as u32;
pub const wmi_extscan_capabilities_event_id: u32 = 124 as u32;
pub const wmi_extscan_hotlist_ssid_match_event_id: u32 = 125 as u32;
pub const wmi_mdns_stats_event_id: u32 = 126 as u32;
pub const wmi_sap_ofl_add_sta_event_id: u32 = 127 as u32;
pub const wmi_sap_ofl_del_sta_event_id: u32 = 128 as u32;
pub const wmi_ocb_set_config_resp_event_id: u32 = 129 as u32;
pub const wmi_ocb_get_tsf_timer_resp_event_id: u32 = 130 as u32;
pub const wmi_vdev_chan_hop_status_report_event_id: u32 = 131 as u32;
pub const wmi_dcc_get_stats_resp_event_id: u32 = 132 as u32;
pub const wmi_dcc_update_ndl_resp_event_id: u32 = 133 as u32;
pub const wmi_dcc_stats_event_id: u32 = 134 as u32;
pub const wmi_soc_set_hw_mode_resp_event_id: u32 = 135 as u32;
pub const wmi_soc_hw_mode_transition_event_id: u32 = 136 as u32;
pub const wmi_soc_set_dual_mac_config_resp_event_id: u32 = 137 as u32;
pub const wmi_tx_data_traffic_ctrl_event_id: u32 = 138 as u32;
pub const wmi_peer_tx_mu_txmit_count_event_id: u32 = 139 as u32;
pub const wmi_peer_gid_userpos_list_event_id: u32 = 140 as u32;
pub const wmi_pdev_check_cal_version_event_id: u32 = 141 as u32;
pub const wmi_atf_peer_stats_event_id: u32 = 142 as u32;
pub const wmi_peer_delete_response_event_id: u32 = 143 as u32;
pub const wmi_peer_delete_all_response_event_id: u32 = 144 as u32;
pub const wmi_pdev_csa_switch_count_status_event_id: u32 = 145 as u32;
pub const wmi_reg_chan_list_cc_event_id: u32 = 146 as u32;
pub const wmi_reg_chan_list_cc_ext_event_id: u32 = 147 as u32;
pub const wmi_offchan_data_tx_completion_event: u32 = 148 as u32;
pub const wmi_dfs_cac_complete_id: u32 = 149 as u32;
pub const wmi_dfs_radar_detection_event_id: u32 = 150 as u32;
pub const wmi_ext_tbttoffset_update_event_id: u32 = 151 as u32;
pub const wmi_11d_new_country_event_id: u32 = 152 as u32;
pub const wmi_get_arp_stats_req_id: u32 = 153 as u32;
pub const wmi_service_available_event_id: u32 = 154 as u32;
pub const wmi_update_rcpi_event_id: u32 = 155 as u32;
pub const wmi_pdev_wds_entry_list_event_id: u32 = 156 as u32;
pub const wmi_ndp_initiator_rsp_event_id: u32 = 157 as u32;
pub const wmi_ndp_indication_event_id: u32 = 158 as u32;
pub const wmi_ndp_confirm_event_id: u32 = 159 as u32;
pub const wmi_ndp_responder_rsp_event_id: u32 = 160 as u32;
pub const wmi_ndp_end_indication_event_id: u32 = 161 as u32;
pub const wmi_ndp_end_rsp_event_id: u32 = 162 as u32;
pub const wmi_nan_dmesg_event_id: u32 = 163 as u32;
pub const wmi_ndl_schedule_update_event_id: u32 = 164 as u32;
pub const wmi_ndp_event_id: u32 = 165 as u32;
pub const wmi_oem_response_event_id: u32 = 166 as u32;
pub const wmi_peer_stats_info_event_id: u32 = 167 as u32;
pub const wmi_pdev_chip_power_stats_event_id: u32 = 168 as u32;
pub const wmi_ap_ps_egap_info_event_id: u32 = 169 as u32;
pub const wmi_peer_assoc_conf_event_id: u32 = 170 as u32;
pub const wmi_vdev_delete_resp_event_id: u32 = 171 as u32;
pub const wmi_apf_capability_info_event_id: u32 = 172 as u32;
pub const wmi_vdev_encrypt_decrypt_data_rsp_event_id: u32 = 173 as u32;
pub const wmi_report_rx_aggr_failure_event_id: u32 = 174 as u32;
pub const wmi_pdev_chip_pwr_save_failure_detect_event_id: u32 = 175 as u32;
pub const wmi_peer_antdiv_info_event_id: u32 = 176 as u32;
pub const wmi_pdev_set_hw_mode_rsp_event_id: u32 = 177 as u32;
pub const wmi_pdev_hw_mode_transition_event_id: u32 = 178 as u32;
pub const wmi_pdev_set_mac_config_resp_event_id: u32 = 179 as u32;
pub const wmi_coex_bt_activity_event_id: u32 = 180 as u32;
pub const wmi_mgmt_tx_bundle_completion_event_id: u32 = 181 as u32;
pub const wmi_radio_tx_power_level_stats_event_id: u32 = 182 as u32;
pub const wmi_report_stats_event_id: u32 = 183 as u32;
pub const wmi_dma_buf_release_event_id: u32 = 184 as u32;
pub const wmi_sap_obss_detection_report_event_id: u32 = 185 as u32;
pub const wmi_obss_color_collision_report_event_id: u32 = 186 as u32;
pub const wmi_host_swfda_event_id: u32 = 187 as u32;
pub const wmi_sar_get_limits_event_id: u32 = 188 as u32;
pub const wmi_pdev_div_rssi_antid_event_id: u32 = 189 as u32;
pub const wmi_twt_enable_complete_event_id: u32 = 190 as u32;
pub const wmi_twt_disable_complete_event_id: u32 = 191 as u32;
pub const wmi_twt_add_dialog_complete_event_id: u32 = 192 as u32;
pub const wmi_twt_del_dialog_complete_event_id: u32 = 193 as u32;
pub const wmi_twt_pause_dialog_complete_event_id: u32 = 194 as u32;
pub const wmi_twt_resume_dialog_complete_event_id: u32 = 195 as u32;
pub const wmi_twt_nudge_dialog_complete_event_id: u32 = 196 as u32;
pub const wmi_twt_session_stats_event_id: u32 = 197 as u32;
pub const wmi_twt_notify_event_id: u32 = 198 as u32;
pub const wmi_twt_ack_complete_event_id: u32 = 199 as u32;
pub const wmi_apf_get_vdev_work_memory_resp_event_id: u32 = 200 as u32;
pub const wmi_roam_scan_stats_event_id: u32 = 201 as u32;
pub const wmi_vdev_ocac_complete_event_id: u32 = 202 as u32;
pub const wmi_wlan_sar2_result_event_id: u32 = 203 as u32;
pub const wmi_esp_estimate_event_id: u32 = 204 as u32;
pub const wmi_pdev_ctl_failsafe_check_event_id: u32 = 205 as u32;
pub const wmi_vdev_bcn_reception_stats_event_id: u32 = 206 as u32;
pub const wmi_roam_denylist_event_id: u32 = 207 as u32;
pub const wmi_wlm_stats_event_id: u32 = 208 as u32;
pub const wmi_peer_cfr_capture_event_id: u32 = 209 as u32;
pub const wmi_pdev_cold_boot_cal_event_id: u32 = 210 as u32;
pub const wmi_vdev_get_mws_coex_state_eventid: u32 = 211 as u32;
pub const wmi_vdev_get_mws_coex_dpwb_state_eventid: u32 = 212 as u32;
pub const wmi_vdev_get_mws_coex_tdm_state_eventid: u32 = 213 as u32;
pub const wmi_vdev_get_mws_coex_idrx_state_eventid: u32 = 214 as u32;
pub const wmi_vdev_get_mws_coex_antenna_sharing_state_eventid: u32 = 215 as u32;
pub const wmi_pdev_interop_issues_ap_event_id: u32 = 216 as u32;
pub const wmi_coex_report_antenna_isolation_event_id: u32 = 217 as u32;
pub const wmi_chan_rf_characterization_info_event_id: u32 = 218 as u32;
pub const wmi_roam_auth_offload_event_id: u32 = 219 as u32;
pub const wmi_service_ready_ext2_event_id: u32 = 220 as u32;
pub const wmi_get_elna_bypass_event_id: u32 = 221 as u32;
pub const wmi_motion_det_host_eventid: u32 = 222 as u32;
pub const wmi_motion_det_base_line_host_eventid: u32 = 223 as u32;
pub const wmi_get_ani_level_event_id: u32 = 224 as u32;
pub const wmi_peer_tx_pn_response_event_id: u32 = 225 as u32;
pub const wmi_roam_stats_event_id: u32 = 226 as u32;
pub const wmi_oem_data_event_id: u32 = 227 as u32;
pub const wmi_mgmt_offload_data_event_id: u32 = 228 as u32;
pub const wmi_pdev_multi_vdev_restart_response_event_id: u32 = 229 as u32;
pub const wmi_roam_pmkid_request_event_id: u32 = 230 as u32;
pub const wmi_roam_scan_chan_list_id: u32 = 231 as u32;
pub const wmi_muedca_params_config_eventid: u32 = 232 as u32;
pub const wmi_pdev_sscan_fw_param_eventid: u32 = 233 as u32;
pub const wmi_roam_cap_report_event_id: u32 = 234 as u32;
pub const wmi_vdev_bcn_latency_event_id: u32 = 235 as u32;
pub const wmi_vdev_disconnect_event_id: u32 = 236 as u32;
pub const wmi_peer_create_conf_event_id: u32 = 237 as u32;
pub const wmi_pdev_cp_fwstats_eventid: u32 = 238 as u32;
pub const wmi_pdev_halphy_fwstats_eventid: u32 = 239 as u32;
pub const wmi_vdev_send_big_data_p2_eventid: u32 = 240 as u32;
pub const wmi_pdev_get_dpd_status_event_id: u32 = 241 as u32;
pub const wmi_pdev_get_halphy_cal_status_event_id: u32 = 242 as u32;
pub const wmi_pdev_set_halphy_cal_event_id: u32 = 243 as u32;
pub const wmi_pdev_aoa_phasedelta_event_id: u32 = 244 as u32;
pub const wmi_mlo_link_info_sync_event_id: u32 = 245 as u32;
pub const wmi_mlo_setup_complete_event_id: u32 = 246 as u32;
pub const wmi_mlo_teardown_complete_event_id: u32 = 247 as u32;
pub const wmi_mlo_link_set_active_resp_eventid: u32 = 248 as u32;
pub const wmi_mlo_link_removal_eventid: u32 = 249 as u32;
pub const wmi_mlo_tlt_selection_for_tid_eventid: u32 = 250 as u32;
pub const wmi_mlo_link_disable_request_eventid: u32 = 251 as u32;
pub const wmi_mlo_link_switch_request_eventid: u32 = 252 as u32;
pub const wmi_mlo_link_state_switch_eventid: u32 = 253 as u32;
pub const wmi_pdev_fips_extend_event_id: u32 = 254 as u32;
pub const wmi_roam_frame_event_id: u32 = 255 as u32;
pub const wmi_vdev_update_mac_addr_conf_eventid: u32 = 256 as u32;
pub const wmi_vdev_quiet_offload_eventid: u32 = 257 as u32;
pub const wmi_resmgr_chan_time_quota_changed_eventid: u32 = 258 as u32;
pub const wmi_peer_rx_pn_response_event_id: u32 = 259 as u32;
pub const wmi_extract_pktlog_decode_info_eventid: u32 = 260 as u32;
pub const wmi_vdev_latency_event_id: u32 = 261 as u32;
pub const wmi_rtt_pasn_peer_create_req_eventid: u32 = 262 as u32;
pub const wmi_rtt_pasn_peer_delete_eventid: u32 = 263 as u32;
pub const wmi_get_roam_vendor_control_param_event_id: u32 = 264 as u32;
pub const wmi_coex_dbam_complete_event_id: u32 = 265 as u32;
pub const wmi_spectral_capabilities_eventid: u32 = 266 as u32;
pub const wmi_wow_coap_buf_info_eventid: u32 = 267 as u32;
pub const wmi_mlo_ap_vdev_tid_to_link_map_eventid: u32 = 268 as u32;
pub const wmi_xgap_enable_complete_eventid: u32 = 269 as u32;
pub const wmi_pdev_set_tgtr2p_table_eventid: u32 = 270 as u32;
pub const wmi_csa_ie_received_event_id: u32 = 271 as u32;
pub const wmi_mlo_link_state_info_eventid: u32 = 272 as u32;
pub const wmi_roam_synch_key_event_id: u32 = 273 as u32;
pub const wmi_pdev_set_rf_path_resp_eventid: u32 = 274 as u32;
pub const wmi_peer_oper_mode_change_event_id: u32 = 275 as u32;
pub const wmi_audio_transport_switch_type_event_id: u32 = 276 as u32;
pub const wmi_vdev_oob_connection_response_event_id: u32 = 277 as u32;
pub const wmi_sched_mode_probe_resp_event_id: u32 = 278 as u32;
pub const wmi_p2p_cli_dfs_ap_bmiss_detected_eventid: u32 = 279 as u32;
pub const wmi_scan_cache_result_eventid: u32 = 280 as u32;
pub const wmi_events_max: u32 = 281 as u32;

// enum wmi_host_stats_id
pub const WMI_HOST_REQUEST_PEER_STAT: u32 = 1 as u32;
pub const WMI_HOST_REQUEST_AP_STAT: u32 = 2 as u32;
pub const WMI_HOST_REQUEST_PDEV_STAT: u32 = 4 as u32;
pub const WMI_HOST_REQUEST_VDEV_STAT: u32 = 8 as u32;
pub const WMI_HOST_REQUEST_BCNFLT_STAT: u32 = 16 as u32;
pub const WMI_HOST_REQUEST_VDEV_RATE_STAT: u32 = 32 as u32;
pub const WMI_HOST_REQUEST_INST_STAT: u32 = 64 as u32;
pub const WMI_HOST_REQUEST_PEER_EXTD_STAT: u32 = 128 as u32;
pub const WMI_HOST_REQUEST_VDEV_EXTD_STAT: u32 = 256 as u32;
pub const WMI_HOST_REQUEST_NAC_RSSI: u32 = 512 as u32;
pub const WMI_HOST_REQUEST_BCN_STAT: u32 = 2048 as u32;
pub const WMI_HOST_REQUEST_BCN_STAT_RESET: u32 = 4096 as u32;
pub const WMI_HOST_REQUEST_PEER_RETRY_STAT: u32 = 8192 as u32;
pub const WMI_HOST_REQUEST_PEER_ADV_STATS: u32 = 16384 as u32;
pub const WMI_HOST_REQUEST_PMF_BCN_PROTECT_STAT: u32 = 32768 as u32;
pub const WMI_HOST_REQUEST_VDEV_PRB_FILS_STAT: u32 = 65536 as u32;
pub const WMI_HOST_REQUEST_PDEV_EXTD_STAT: u32 = 131072 as u32;
pub const WMI_HOST_REQUEST_PDEV_TELEMETRY_STAT: u32 = 262144 as u32;
pub const WMI_HOST_REQUEST_VDEV_RECV_BCN_STAT: u32 = 524288 as u32;

// enum wmi_traffic_ac
pub const WMI_AC_VO: u32 = 0 as u32;
pub const WMI_AC_VI: u32 = 1 as u32;
pub const WMI_AC_BE: u32 = 2 as u32;
pub const WMI_AC_BK: u32 = 3 as u32;
pub const WMI_AC_MAX: u32 = 4 as u32;

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ATH_DEBUG_MASK_DESCRIPTION {
    pub Mask: u32, // offset=0
    pub Description: [u8; 32], // offset=4
}
unsafe impl Sync for ATH_DEBUG_MASK_DESCRIPTION {}
const _: [(); 36] = [(); core::mem::size_of::<ATH_DEBUG_MASK_DESCRIPTION>()];
const _: [(); 4] = [(); core::mem::align_of::<ATH_DEBUG_MASK_DESCRIPTION>()];
const _: [(); 0] = [(); core::mem::offset_of!(ATH_DEBUG_MASK_DESCRIPTION, Mask)];
const _: [(); 4] = [(); core::mem::offset_of!(ATH_DEBUG_MASK_DESCRIPTION, Description)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct CE_attr {
    pub flags: u32, // offset=0
    _pad_0: [u8; 28],
}
unsafe impl Sync for CE_attr {}
const _: [(); 32] = [(); core::mem::size_of::<CE_attr>()];
const _: [(); 8] = [(); core::mem::align_of::<CE_attr>()];
const _: [(); 0] = [(); core::mem::offset_of!(CE_attr, flags)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CE_handle { _opaque: [u8; 0] }
unsafe impl Sync for CE_handle {}

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct CE_ring_state {
    _pad_0: [u8; 12],
    pub write_index: u32, // offset=12
    _pad_1: [u8; 120],
}
unsafe impl Sync for CE_ring_state {}
const _: [(); 136] = [(); core::mem::size_of::<CE_ring_state>()];
const _: [(); 8] = [(); core::mem::align_of::<CE_ring_state>()];
const _: [(); 12] = [(); core::mem::offset_of!(CE_ring_state, write_index)];

// kernel-abi | clang sizeof=312 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CE_state {
    pub scn: *mut hif_softc, // offset=0
    pub id: u32, // offset=8
    _pad_0: [u8; 4],
    pub ctrl_addr: u32, // offset=16
    _pad_1: [u8; 116],
    pub src_ring: *mut CE_ring_state, // offset=136
    _pad_2: [u8; 24],
    pub ce_index_lock: qdf_spinlock, // offset=168
    _pad_3: [u8; 16],
    pub ce_service_start_time: u64, // offset=200
    _pad_4: [u8; 65],
    pub htt_rx_data: bool, // offset=273
    _pad_5: [u8; 38],
}
unsafe impl Sync for CE_state {}
const _: [(); 312] = [(); core::mem::size_of::<CE_state>()];
const _: [(); 8] = [(); core::mem::align_of::<CE_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(CE_state, scn)];
const _: [(); 8] = [(); core::mem::offset_of!(CE_state, id)];
const _: [(); 16] = [(); core::mem::offset_of!(CE_state, ctrl_addr)];
const _: [(); 136] = [(); core::mem::offset_of!(CE_state, src_ring)];
const _: [(); 168] = [(); core::mem::offset_of!(CE_state, ce_index_lock)];
const _: [(); 200] = [(); core::mem::offset_of!(CE_state, ce_service_start_time)];
const _: [(); 273] = [(); core::mem::offset_of!(CE_state, htt_rx_data)];

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HIF_CE_pipe_info {
    _pad_0: [u8; 88],
    pub pipe_callbacks: hif_msg_callbacks, // offset=88
}
unsafe impl Sync for HIF_CE_pipe_info {}
const _: [(); 136] = [(); core::mem::size_of::<HIF_CE_pipe_info>()];
const _: [(); 8] = [(); core::mem::align_of::<HIF_CE_pipe_info>()];
const _: [(); 88] = [(); core::mem::offset_of!(HIF_CE_pipe_info, pipe_callbacks)];

// kernel-abi | clang sizeof=29408 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HIF_CE_state {
    pub ol_sc: hif_softc, // offset=0
    _pad_0: [u8; 680],
    pub hif_ext_group: [*mut hif_exec_context; 18], // offset=25808
    pub hif_num_extgroup: u32, // offset=25952
    _pad_1: [u8; 132],
    pub host_ce_config: *mut CE_attr, // offset=26088
    _pad_2: [u8; 8],
    pub pipe_info: [HIF_CE_pipe_info; 12], // offset=26104
    _pad_3: [u8; 1672],
}
unsafe impl Sync for HIF_CE_state {}
const _: [(); 29408] = [(); core::mem::size_of::<HIF_CE_state>()];
const _: [(); 8] = [(); core::mem::align_of::<HIF_CE_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(HIF_CE_state, ol_sc)];
const _: [(); 25808] = [(); core::mem::offset_of!(HIF_CE_state, hif_ext_group)];
const _: [(); 25952] = [(); core::mem::offset_of!(HIF_CE_state, hif_num_extgroup)];
const _: [(); 26088] = [(); core::mem::offset_of!(HIF_CE_state, host_ce_config)];
const _: [(); 26104] = [(); core::mem::offset_of!(HIF_CE_state, pipe_info)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct HTC_CONNECT_SERVICE_MSG {
    _pad_0: [u8; 8],
}
unsafe impl Sync for HTC_CONNECT_SERVICE_MSG {}
const _: [(); 8] = [(); core::mem::size_of::<HTC_CONNECT_SERVICE_MSG>()];
const _: [(); 1] = [(); core::mem::align_of::<HTC_CONNECT_SERVICE_MSG>()];

// kernel-abi | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct HTC_CONNECT_SERVICE_RESPONSE_MSG {
    _pad_0: [u8; 12],
}
unsafe impl Sync for HTC_CONNECT_SERVICE_RESPONSE_MSG {}
const _: [(); 12] = [(); core::mem::size_of::<HTC_CONNECT_SERVICE_RESPONSE_MSG>()];
const _: [(); 1] = [(); core::mem::align_of::<HTC_CONNECT_SERVICE_RESPONSE_MSG>()];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HTC_CREDIT_HISTORY {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub time: u64, // offset=8
    pub tx_credit: u32, // offset=16
    pub htc_tx_queue_depth: u32, // offset=20
}
unsafe impl Sync for HTC_CREDIT_HISTORY {}
const _: [(); 24] = [(); core::mem::size_of::<HTC_CREDIT_HISTORY>()];
const _: [(); 8] = [(); core::mem::align_of::<HTC_CREDIT_HISTORY>()];
const _: [(); 0] = [(); core::mem::offset_of!(HTC_CREDIT_HISTORY, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(HTC_CREDIT_HISTORY, time)];
const _: [(); 16] = [(); core::mem::offset_of!(HTC_CREDIT_HISTORY, tx_credit)];
const _: [(); 20] = [(); core::mem::offset_of!(HTC_CREDIT_HISTORY, htc_tx_queue_depth)];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct HTC_CREDIT_REPORT {
    _pad_0: [u8; 4],
}
unsafe impl Sync for HTC_CREDIT_REPORT {}
const _: [(); 4] = [(); core::mem::size_of::<HTC_CREDIT_REPORT>()];
const _: [(); 1] = [(); core::mem::align_of::<HTC_CREDIT_REPORT>()];

// kernel-abi | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct HTC_READY_EX_MSG {
    pub Version2_0_Info: HTC_READY_MSG, // offset=0
    _pad_0: [u8; 4],
}
unsafe impl Sync for HTC_READY_EX_MSG {}
impl HTC_READY_EX_MSG {
    #[inline(always)]
    pub const unsafe fn __bf_get_MaxMsgsPerHTCBundle(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_MaxMsgsPerHTCBundle(this: *mut Self, __val: u32) {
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
const _: [(); 12] = [(); core::mem::size_of::<HTC_READY_EX_MSG>()];
const _: [(); 1] = [(); core::mem::align_of::<HTC_READY_EX_MSG>()];
const _: [(); 0] = [(); core::mem::offset_of!(HTC_READY_EX_MSG, Version2_0_Info)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct HTC_READY_MSG {
    _pad_0: [u8; 8],
}
unsafe impl Sync for HTC_READY_MSG {}
const _: [(); 8] = [(); core::mem::size_of::<HTC_READY_MSG>()];
const _: [(); 1] = [(); core::mem::align_of::<HTC_READY_MSG>()];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct HTC_RECORD_HDR {
    _pad_0: [u8; 4],
}
unsafe impl Sync for HTC_RECORD_HDR {}
const _: [(); 4] = [(); core::mem::size_of::<HTC_RECORD_HDR>()];
const _: [(); 1] = [(); core::mem::align_of::<HTC_RECORD_HDR>()];

// kernel-abi | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct HTC_SETUP_COMPLETE_EX_MSG {
    _pad_0: [u8; 12],
}
unsafe impl Sync for HTC_SETUP_COMPLETE_EX_MSG {}
impl HTC_SETUP_COMPLETE_EX_MSG {
    #[inline(always)]
    pub const unsafe fn __bf_get_MaxMsgsPerBundledRecv(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_MaxMsgsPerBundledRecv(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_SetupFlags(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 4 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 32) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_SetupFlags(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 4 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 32) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 32) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 4 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 12] = [(); core::mem::size_of::<HTC_SETUP_COMPLETE_EX_MSG>()];
const _: [(); 1] = [(); core::mem::align_of::<HTC_SETUP_COMPLETE_EX_MSG>()];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct HTC_UNKNOWN_MSG {
    _pad_0: [u8; 4],
}
unsafe impl Sync for HTC_UNKNOWN_MSG {}
const _: [(); 4] = [(); core::mem::size_of::<HTC_UNKNOWN_MSG>()];
const _: [(); 1] = [(); core::mem::align_of::<HTC_UNKNOWN_MSG>()];

// kernel-abi | clang sizeof=384 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct Qdisc {
    _pad_0: [u8; 24],
    pub ops: *const Qdisc_ops, // offset=24
    _pad_1: [u8; 352],
}
unsafe impl Sync for Qdisc {}
const _: [(); 384] = [(); core::mem::size_of::<Qdisc>()];
const _: [(); 64] = [(); core::mem::align_of::<Qdisc>()];
const _: [(); 24] = [(); core::mem::offset_of!(Qdisc, ops)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Qdisc_class_ops {
    _pad_0: [u8; 72],
    pub tcf_block: Option<unsafe extern "C" fn(*mut Qdisc, u64, *mut netlink_ext_ack) -> *mut tcf_block>, // offset=72
    _pad_1: [u8; 32],
}
unsafe impl Sync for Qdisc_class_ops {}
const _: [(); 112] = [(); core::mem::size_of::<Qdisc_class_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<Qdisc_class_ops>()];
const _: [(); 72] = [(); core::mem::offset_of!(Qdisc_class_ops, tcf_block)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Qdisc_ops {
    _pad_0: [u8; 8],
    pub cl_ops: *const Qdisc_class_ops, // offset=8
    pub id: [u8; 16], // offset=16
    _pad_1: [u8; 144],
}
unsafe impl Sync for Qdisc_ops {}
const _: [(); 176] = [(); core::mem::size_of::<Qdisc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<Qdisc_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(Qdisc_ops, cl_ops)];
const _: [(); 16] = [(); core::mem::offset_of!(Qdisc_ops, id)];

// kernel-abi | clang sizeof=16 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union WMI_IP_ADDR {
    pub ipv4_addr: [u8; 4],
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for WMI_IP_ADDR {}
const _: [(); 16] = [(); core::mem::size_of::<WMI_IP_ADDR>()];
const _: [(); 1] = [(); core::mem::align_of::<WMI_IP_ADDR>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMI_VDEV_GET_ARP_STAT_EVENTID_param_tlvs {
    pub fixed_param: *mut wmi_vdev_get_arp_stats_event_fixed_param, // offset=0
    _pad_0: [u8; 24],
}
unsafe impl Sync for WMI_VDEV_GET_ARP_STAT_EVENTID_param_tlvs {}
const _: [(); 32] = [(); core::mem::size_of::<WMI_VDEV_GET_ARP_STAT_EVENTID_param_tlvs>()];
const _: [(); 8] = [(); core::mem::align_of::<WMI_VDEV_GET_ARP_STAT_EVENTID_param_tlvs>()];
const _: [(); 0] = [(); core::mem::offset_of!(WMI_VDEV_GET_ARP_STAT_EVENTID_param_tlvs, fixed_param)];

// kernel-abi | clang sizeof=64 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param {
    pub tlv_header: u32, // offset=0
    pub vdev_id: u32, // offset=4
    pub pattern_id: u32, // offset=8
    pub pattern_type: u32, // offset=12
    pub udp_local_ip: WMI_IP_ADDR, // offset=16
    pub udp_local_port: u32, // offset=32
    pub udp_remote_ip: WMI_IP_ADDR, // offset=36
    pub udp_remote_port: u32, // offset=52
    pub timeout: u32, // offset=56
    pub coapmsg_len: u32, // offset=60
}
unsafe impl Sync for WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param {}
const _: [(); 64] = [(); core::mem::size_of::<WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param>()];
const _: [(); 4] = [(); core::mem::align_of::<WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param, tlv_header)];
const _: [(); 4] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param, pattern_id)];
const _: [(); 12] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param, pattern_type)];
const _: [(); 16] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param, udp_local_ip)];
const _: [(); 32] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param, udp_local_port)];
const _: [(); 36] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param, udp_remote_ip)];
const _: [(); 52] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param, udp_remote_port)];
const _: [(); 56] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param, timeout)];
const _: [(); 60] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_KEEPALIVE_PATTERN_CMD_fixed_param, coapmsg_len)];

// kernel-abi | clang sizeof=72 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param {
    pub tlv_header: u32, // offset=0
    pub vdev_id: u32, // offset=4
    pub pattern_id: u32, // offset=8
    pub pattern_type: u32, // offset=12
    pub timeout: u32, // offset=16
    pub match_udp_ip: WMI_IP_ADDR, // offset=20
    pub match_udp_port: u32, // offset=36
    pub udp_local_ip: WMI_IP_ADDR, // offset=40
    pub udp_local_port: u32, // offset=56
    pub verify_offset: u32, // offset=60
    pub verify_len: u32, // offset=64
    pub coapmsg_len: u32, // offset=68
}
unsafe impl Sync for WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param {}
const _: [(); 72] = [(); core::mem::size_of::<WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param>()];
const _: [(); 4] = [(); core::mem::align_of::<WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param, tlv_header)];
const _: [(); 4] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param, pattern_id)];
const _: [(); 12] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param, pattern_type)];
const _: [(); 16] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param, timeout)];
const _: [(); 20] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param, match_udp_ip)];
const _: [(); 36] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param, match_udp_port)];
const _: [(); 40] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param, udp_local_ip)];
const _: [(); 56] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param, udp_local_port)];
const _: [(); 60] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param, verify_offset)];
const _: [(); 64] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param, verify_len)];
const _: [(); 68] = [(); core::mem::offset_of!(WMI_WOW_COAP_ADD_PATTERN_CMD_fixed_param, coapmsg_len)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMI_WOW_COAP_BUF_INFO_EVENTID_param_tlvs {
    pub fixed_param: *mut WMI_WOW_COAP_BUF_INFO_EVENT_fixed_param, // offset=0
    _pad_0: [u8; 8],
    pub coap_tuple: *mut wmi_coap_tuple, // offset=16
    pub num_coap_tuple: u32, // offset=24
    _pad_1: [u8; 4],
    pub payloads: *mut u8, // offset=32
    pub num_payloads: u32, // offset=40
    _pad_2: [u8; 4],
}
unsafe impl Sync for WMI_WOW_COAP_BUF_INFO_EVENTID_param_tlvs {}
const _: [(); 48] = [(); core::mem::size_of::<WMI_WOW_COAP_BUF_INFO_EVENTID_param_tlvs>()];
const _: [(); 8] = [(); core::mem::align_of::<WMI_WOW_COAP_BUF_INFO_EVENTID_param_tlvs>()];
const _: [(); 0] = [(); core::mem::offset_of!(WMI_WOW_COAP_BUF_INFO_EVENTID_param_tlvs, fixed_param)];
const _: [(); 16] = [(); core::mem::offset_of!(WMI_WOW_COAP_BUF_INFO_EVENTID_param_tlvs, coap_tuple)];
const _: [(); 24] = [(); core::mem::offset_of!(WMI_WOW_COAP_BUF_INFO_EVENTID_param_tlvs, num_coap_tuple)];
const _: [(); 32] = [(); core::mem::offset_of!(WMI_WOW_COAP_BUF_INFO_EVENTID_param_tlvs, payloads)];
const _: [(); 40] = [(); core::mem::offset_of!(WMI_WOW_COAP_BUF_INFO_EVENTID_param_tlvs, num_payloads)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMI_WOW_COAP_BUF_INFO_EVENT_fixed_param {
    _pad_0: [u8; 4],
    pub vdev_id: u32, // offset=4
    pub pattern_id: u32, // offset=8
    pub more_tuples: u32, // offset=12
}
unsafe impl Sync for WMI_WOW_COAP_BUF_INFO_EVENT_fixed_param {}
const _: [(); 16] = [(); core::mem::size_of::<WMI_WOW_COAP_BUF_INFO_EVENT_fixed_param>()];
const _: [(); 4] = [(); core::mem::align_of::<WMI_WOW_COAP_BUF_INFO_EVENT_fixed_param>()];
const _: [(); 4] = [(); core::mem::offset_of!(WMI_WOW_COAP_BUF_INFO_EVENT_fixed_param, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(WMI_WOW_COAP_BUF_INFO_EVENT_fixed_param, pattern_id)];
const _: [(); 12] = [(); core::mem::offset_of!(WMI_WOW_COAP_BUF_INFO_EVENT_fixed_param, more_tuples)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMI_WOW_COAP_DEL_KEEPALIVE_PATTERN_CMD_fixed_param {
    pub tlv_header: u32, // offset=0
    pub vdev_id: u32, // offset=4
    pub pattern_id: u32, // offset=8
}
unsafe impl Sync for WMI_WOW_COAP_DEL_KEEPALIVE_PATTERN_CMD_fixed_param {}
const _: [(); 12] = [(); core::mem::size_of::<WMI_WOW_COAP_DEL_KEEPALIVE_PATTERN_CMD_fixed_param>()];
const _: [(); 4] = [(); core::mem::align_of::<WMI_WOW_COAP_DEL_KEEPALIVE_PATTERN_CMD_fixed_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(WMI_WOW_COAP_DEL_KEEPALIVE_PATTERN_CMD_fixed_param, tlv_header)];
const _: [(); 4] = [(); core::mem::offset_of!(WMI_WOW_COAP_DEL_KEEPALIVE_PATTERN_CMD_fixed_param, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(WMI_WOW_COAP_DEL_KEEPALIVE_PATTERN_CMD_fixed_param, pattern_id)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMI_WOW_COAP_DEL_PATTERN_CMD_fixed_param {
    pub tlv_header: u32, // offset=0
    pub vdev_id: u32, // offset=4
    pub pattern_id: u32, // offset=8
}
unsafe impl Sync for WMI_WOW_COAP_DEL_PATTERN_CMD_fixed_param {}
const _: [(); 12] = [(); core::mem::size_of::<WMI_WOW_COAP_DEL_PATTERN_CMD_fixed_param>()];
const _: [(); 4] = [(); core::mem::align_of::<WMI_WOW_COAP_DEL_PATTERN_CMD_fixed_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(WMI_WOW_COAP_DEL_PATTERN_CMD_fixed_param, tlv_header)];
const _: [(); 4] = [(); core::mem::offset_of!(WMI_WOW_COAP_DEL_PATTERN_CMD_fixed_param, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(WMI_WOW_COAP_DEL_PATTERN_CMD_fixed_param, pattern_id)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WMI_WOW_COAP_GET_BUF_INFO_CMD_fixed_param {
    pub tlv_header: u32, // offset=0
    pub vdev_id: u32, // offset=4
    pub pattern_id: u32, // offset=8
}
unsafe impl Sync for WMI_WOW_COAP_GET_BUF_INFO_CMD_fixed_param {}
const _: [(); 12] = [(); core::mem::size_of::<WMI_WOW_COAP_GET_BUF_INFO_CMD_fixed_param>()];
const _: [(); 4] = [(); core::mem::align_of::<WMI_WOW_COAP_GET_BUF_INFO_CMD_fixed_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(WMI_WOW_COAP_GET_BUF_INFO_CMD_fixed_param, tlv_header)];
const _: [(); 4] = [(); core::mem::offset_of!(WMI_WOW_COAP_GET_BUF_INFO_CMD_fixed_param, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(WMI_WOW_COAP_GET_BUF_INFO_CMD_fixed_param, pattern_id)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct _ATH_DEBUG_MODULE_DBG_INFO {
    pub pNext: *mut _ATH_DEBUG_MODULE_DBG_INFO, // offset=0
    pub ModuleName: [u8; 16], // offset=8
    pub ModuleDescription: [u8; 64], // offset=24
    pub Flags: u32, // offset=88
    pub CurrentMask: u32, // offset=92
    pub MaxDescriptions: i32, // offset=96
    _pad_0: [u8; 4],
    pub pMaskDescriptions: *mut ATH_DEBUG_MASK_DESCRIPTION, // offset=104
}
unsafe impl Sync for _ATH_DEBUG_MODULE_DBG_INFO {}
const _: [(); 112] = [(); core::mem::size_of::<_ATH_DEBUG_MODULE_DBG_INFO>()];
const _: [(); 8] = [(); core::mem::align_of::<_ATH_DEBUG_MODULE_DBG_INFO>()];
const _: [(); 0] = [(); core::mem::offset_of!(_ATH_DEBUG_MODULE_DBG_INFO, pNext)];
const _: [(); 8] = [(); core::mem::offset_of!(_ATH_DEBUG_MODULE_DBG_INFO, ModuleName)];
const _: [(); 24] = [(); core::mem::offset_of!(_ATH_DEBUG_MODULE_DBG_INFO, ModuleDescription)];
const _: [(); 88] = [(); core::mem::offset_of!(_ATH_DEBUG_MODULE_DBG_INFO, Flags)];
const _: [(); 92] = [(); core::mem::offset_of!(_ATH_DEBUG_MODULE_DBG_INFO, CurrentMask)];
const _: [(); 96] = [(); core::mem::offset_of!(_ATH_DEBUG_MODULE_DBG_INFO, MaxDescriptions)];
const _: [(); 104] = [(); core::mem::offset_of!(_ATH_DEBUG_MODULE_DBG_INFO, pMaskDescriptions)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct _DL_LIST {
    pub pPrev: *mut _DL_LIST, // offset=0
    pub pNext: *mut _DL_LIST, // offset=8
}
unsafe impl Sync for _DL_LIST {}
const _: [(); 16] = [(); core::mem::size_of::<_DL_LIST>()];
const _: [(); 8] = [(); core::mem::align_of::<_DL_LIST>()];
const _: [(); 0] = [(); core::mem::offset_of!(_DL_LIST, pPrev)];
const _: [(); 8] = [(); core::mem::offset_of!(_DL_LIST, pNext)];

// kernel-abi | clang sizeof=328 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct _HTC_ENDPOINT {
    pub Id: i32, // offset=0
    pub service_id: u16, // offset=4
    _pad_0: [u8; 2],
    pub EpCallBacks: htc_ep_callbacks, // offset=8
    pub TxQueue: _HTC_PACKET_QUEUE, // offset=104
    pub MaxTxQueueDepth: i32, // offset=128
    pub MaxMsgLength: i32, // offset=132
    pub UL_PipeID: u8, // offset=136
    pub DL_PipeID: u8, // offset=137
    _pad_1: [u8; 2],
    pub ul_is_polled: i32, // offset=140
    pub ul_poll_timer: __qdf_timer_t, // offset=144
    _pad_2: [u8; 4],
    pub ul_outstanding_cnt: i32, // offset=204
    pub htc_send_cnt: u32, // offset=208
    pub htc_comp_cnt: u32, // offset=212
    pub dl_is_polled: i32, // offset=216
    _pad_3: [u8; 4],
    pub TxLookupQueue: _HTC_PACKET_QUEUE, // offset=224
    pub RxBufferHoldQueue: _HTC_PACKET_QUEUE, // offset=248
    pub SeqNo: u8, // offset=272
    _pad_4: [u8; 3],
    pub TxProcessCount: atomic_t, // offset=276
    pub target: *mut _HTC_TARGET, // offset=280
    pub TxCredits: i32, // offset=288
    pub TxCreditSize: i32, // offset=292
    pub TxCreditsPerMaxMsg: i32, // offset=296
    pub TxCreditFlowEnabled: bool, // offset=300
    pub async_update: bool, // offset=301
    _pad_5: [u8; 2],
    pub lookup_queue_lock: qdf_spinlock, // offset=304
    pub num_requeues_warn: u32, // offset=320
    pub total_num_requeues: u32, // offset=324
}
unsafe impl Sync for _HTC_ENDPOINT {}
const _: [(); 328] = [(); core::mem::size_of::<_HTC_ENDPOINT>()];
const _: [(); 8] = [(); core::mem::align_of::<_HTC_ENDPOINT>()];
const _: [(); 0] = [(); core::mem::offset_of!(_HTC_ENDPOINT, Id)];
const _: [(); 4] = [(); core::mem::offset_of!(_HTC_ENDPOINT, service_id)];
const _: [(); 8] = [(); core::mem::offset_of!(_HTC_ENDPOINT, EpCallBacks)];
const _: [(); 104] = [(); core::mem::offset_of!(_HTC_ENDPOINT, TxQueue)];
const _: [(); 128] = [(); core::mem::offset_of!(_HTC_ENDPOINT, MaxTxQueueDepth)];
const _: [(); 132] = [(); core::mem::offset_of!(_HTC_ENDPOINT, MaxMsgLength)];
const _: [(); 136] = [(); core::mem::offset_of!(_HTC_ENDPOINT, UL_PipeID)];
const _: [(); 137] = [(); core::mem::offset_of!(_HTC_ENDPOINT, DL_PipeID)];
const _: [(); 140] = [(); core::mem::offset_of!(_HTC_ENDPOINT, ul_is_polled)];
const _: [(); 144] = [(); core::mem::offset_of!(_HTC_ENDPOINT, ul_poll_timer)];
const _: [(); 204] = [(); core::mem::offset_of!(_HTC_ENDPOINT, ul_outstanding_cnt)];
const _: [(); 208] = [(); core::mem::offset_of!(_HTC_ENDPOINT, htc_send_cnt)];
const _: [(); 212] = [(); core::mem::offset_of!(_HTC_ENDPOINT, htc_comp_cnt)];
const _: [(); 216] = [(); core::mem::offset_of!(_HTC_ENDPOINT, dl_is_polled)];
const _: [(); 224] = [(); core::mem::offset_of!(_HTC_ENDPOINT, TxLookupQueue)];
const _: [(); 248] = [(); core::mem::offset_of!(_HTC_ENDPOINT, RxBufferHoldQueue)];
const _: [(); 272] = [(); core::mem::offset_of!(_HTC_ENDPOINT, SeqNo)];
const _: [(); 276] = [(); core::mem::offset_of!(_HTC_ENDPOINT, TxProcessCount)];
const _: [(); 280] = [(); core::mem::offset_of!(_HTC_ENDPOINT, target)];
const _: [(); 288] = [(); core::mem::offset_of!(_HTC_ENDPOINT, TxCredits)];
const _: [(); 292] = [(); core::mem::offset_of!(_HTC_ENDPOINT, TxCreditSize)];
const _: [(); 296] = [(); core::mem::offset_of!(_HTC_ENDPOINT, TxCreditsPerMaxMsg)];
const _: [(); 300] = [(); core::mem::offset_of!(_HTC_ENDPOINT, TxCreditFlowEnabled)];
const _: [(); 301] = [(); core::mem::offset_of!(_HTC_ENDPOINT, async_update)];
const _: [(); 304] = [(); core::mem::offset_of!(_HTC_ENDPOINT, lookup_queue_lock)];
const _: [(); 320] = [(); core::mem::offset_of!(_HTC_ENDPOINT, num_requeues_warn)];
const _: [(); 324] = [(); core::mem::offset_of!(_HTC_ENDPOINT, total_num_requeues)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct _HTC_FRAME_HDR {
    _pad_0: [u8; 8],
}
unsafe impl Sync for _HTC_FRAME_HDR {}
const _: [(); 8] = [(); core::mem::size_of::<_HTC_FRAME_HDR>()];
const _: [(); 1] = [(); core::mem::align_of::<_HTC_FRAME_HDR>()];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct _HTC_PACKET {
    pub ListLink: _DL_LIST, // offset=0
    pub pPktContext: *mut core::ffi::c_void, // offset=16
    _pad_0: [u8; 8],
    pub pBuffer: *mut u8, // offset=32
    pub BufferLength: u32, // offset=40
    pub ActualLength: u32, // offset=44
    pub Endpoint: i32, // offset=48
    pub Status: u32, // offset=52
    pub PktInfo: __anon_rec_44476c31cbae, // offset=56
    pub netbufOrigHeadRoom: u32, // offset=76
    _pad_1: [u8; 8],
    pub pContext: *mut core::ffi::c_void, // offset=88
    pub pNetBufContext: *mut core::ffi::c_void, // offset=96
    _pad_2: [u8; 8],
}
unsafe impl Sync for _HTC_PACKET {}
const _: [(); 112] = [(); core::mem::size_of::<_HTC_PACKET>()];
const _: [(); 8] = [(); core::mem::align_of::<_HTC_PACKET>()];
const _: [(); 0] = [(); core::mem::offset_of!(_HTC_PACKET, ListLink)];
const _: [(); 16] = [(); core::mem::offset_of!(_HTC_PACKET, pPktContext)];
const _: [(); 32] = [(); core::mem::offset_of!(_HTC_PACKET, pBuffer)];
const _: [(); 40] = [(); core::mem::offset_of!(_HTC_PACKET, BufferLength)];
const _: [(); 44] = [(); core::mem::offset_of!(_HTC_PACKET, ActualLength)];
const _: [(); 48] = [(); core::mem::offset_of!(_HTC_PACKET, Endpoint)];
const _: [(); 52] = [(); core::mem::offset_of!(_HTC_PACKET, Status)];
const _: [(); 56] = [(); core::mem::offset_of!(_HTC_PACKET, PktInfo)];
const _: [(); 76] = [(); core::mem::offset_of!(_HTC_PACKET, netbufOrigHeadRoom)];
const _: [(); 88] = [(); core::mem::offset_of!(_HTC_PACKET, pContext)];
const _: [(); 96] = [(); core::mem::offset_of!(_HTC_PACKET, pNetBufContext)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct _HTC_PACKET_QUEUE {
    pub QueueHead: _DL_LIST, // offset=0
    pub Depth: i32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for _HTC_PACKET_QUEUE {}
const _: [(); 24] = [(); core::mem::size_of::<_HTC_PACKET_QUEUE>()];
const _: [(); 8] = [(); core::mem::align_of::<_HTC_PACKET_QUEUE>()];
const _: [(); 0] = [(); core::mem::offset_of!(_HTC_PACKET_QUEUE, QueueHead)];
const _: [(); 16] = [(); core::mem::offset_of!(_HTC_PACKET_QUEUE, Depth)];

// kernel-abi | clang sizeof=3584 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct _HTC_TARGET {
    pub hif_dev: *mut hif_opaque_softc, // offset=0
    pub endpoint: [_HTC_ENDPOINT; 9], // offset=8
    pub HTCLock: qdf_spinlock, // offset=2960
    pub HTCRxLock: qdf_spinlock, // offset=2976
    pub HTCTxLock: qdf_spinlock, // offset=2992
    pub HTCStateFlags: u32, // offset=3008
    _pad_0: [u8; 4],
    pub host_handle: *mut core::ffi::c_void, // offset=3016
    pub HTCInitInfo: htc_init_info, // offset=3024
    pub pHTCPacketStructPool: *mut _HTC_PACKET, // offset=3072
    pub ControlBufferTXFreeList: _HTC_PACKET_QUEUE, // offset=3080
    pub CtrlResponseBuffer: [u8; 256], // offset=3104
    pub CtrlResponseLength: i32, // offset=3360
    _pad_1: [u8; 4],
    pub ctrl_response_valid: qdf_evt, // offset=3368
    pub CtrlResponseProcessing: bool, // offset=3408
    _pad_2: [u8; 3],
    pub TotalTransmitCredits: i32, // offset=3412
    pub ServiceTxAllocTable: [htc_service_tx_credit_allocation; 8], // offset=3416
    pub TargetCreditSize: i32, // offset=3448
    _pad_3: [u8; 4],
    pub osdev: *mut __qdf_device, // offset=3456
    pub htc_pkt_stats: ol_ath_htc_stats, // offset=3464
    _pad_4: [u8; 4],
    pub pBundleFreeList: *mut _HTC_PACKET, // offset=3480
    pub ce_send_cnt: u32, // offset=3488
    pub TX_comp_cnt: u32, // offset=3492
    pub MaxMsgsPerHTCBundle: u8, // offset=3496
    _pad_5: [u8; 7],
    pub queue_kicker: __qdf_work_t, // offset=3504
    _pad_6: [u8; 4],
    pub con_mode: u32, // offset=3556
    pub is_nodrop_pkt: bool, // offset=3560
    pub wmi_ep_count: u8, // offset=3561
    pub htc_hdr_length_check: bool, // offset=3562
    pub htc_pkt_dbg: bool, // offset=3563
    pub htc_htt_runtime_cnt: atomic_t, // offset=3564
    pub htc_wmi_runtime_cnt: atomic_t, // offset=3568
    pub nbuf_nfc_map_count: u32, // offset=3572
    pub nbuf_nfc_unmap_count: u32, // offset=3576
    _pad_7: [u8; 4],
}
unsafe impl Sync for _HTC_TARGET {}
const _: [(); 3584] = [(); core::mem::size_of::<_HTC_TARGET>()];
const _: [(); 8] = [(); core::mem::align_of::<_HTC_TARGET>()];
const _: [(); 0] = [(); core::mem::offset_of!(_HTC_TARGET, hif_dev)];
const _: [(); 8] = [(); core::mem::offset_of!(_HTC_TARGET, endpoint)];
const _: [(); 2960] = [(); core::mem::offset_of!(_HTC_TARGET, HTCLock)];
const _: [(); 2976] = [(); core::mem::offset_of!(_HTC_TARGET, HTCRxLock)];
const _: [(); 2992] = [(); core::mem::offset_of!(_HTC_TARGET, HTCTxLock)];
const _: [(); 3008] = [(); core::mem::offset_of!(_HTC_TARGET, HTCStateFlags)];
const _: [(); 3016] = [(); core::mem::offset_of!(_HTC_TARGET, host_handle)];
const _: [(); 3024] = [(); core::mem::offset_of!(_HTC_TARGET, HTCInitInfo)];
const _: [(); 3072] = [(); core::mem::offset_of!(_HTC_TARGET, pHTCPacketStructPool)];
const _: [(); 3080] = [(); core::mem::offset_of!(_HTC_TARGET, ControlBufferTXFreeList)];
const _: [(); 3104] = [(); core::mem::offset_of!(_HTC_TARGET, CtrlResponseBuffer)];
const _: [(); 3360] = [(); core::mem::offset_of!(_HTC_TARGET, CtrlResponseLength)];
const _: [(); 3368] = [(); core::mem::offset_of!(_HTC_TARGET, ctrl_response_valid)];
const _: [(); 3408] = [(); core::mem::offset_of!(_HTC_TARGET, CtrlResponseProcessing)];
const _: [(); 3412] = [(); core::mem::offset_of!(_HTC_TARGET, TotalTransmitCredits)];
const _: [(); 3416] = [(); core::mem::offset_of!(_HTC_TARGET, ServiceTxAllocTable)];
const _: [(); 3448] = [(); core::mem::offset_of!(_HTC_TARGET, TargetCreditSize)];
const _: [(); 3456] = [(); core::mem::offset_of!(_HTC_TARGET, osdev)];
const _: [(); 3464] = [(); core::mem::offset_of!(_HTC_TARGET, htc_pkt_stats)];
const _: [(); 3480] = [(); core::mem::offset_of!(_HTC_TARGET, pBundleFreeList)];
const _: [(); 3488] = [(); core::mem::offset_of!(_HTC_TARGET, ce_send_cnt)];
const _: [(); 3492] = [(); core::mem::offset_of!(_HTC_TARGET, TX_comp_cnt)];
const _: [(); 3496] = [(); core::mem::offset_of!(_HTC_TARGET, MaxMsgsPerHTCBundle)];
const _: [(); 3504] = [(); core::mem::offset_of!(_HTC_TARGET, queue_kicker)];
const _: [(); 3556] = [(); core::mem::offset_of!(_HTC_TARGET, con_mode)];
const _: [(); 3560] = [(); core::mem::offset_of!(_HTC_TARGET, is_nodrop_pkt)];
const _: [(); 3561] = [(); core::mem::offset_of!(_HTC_TARGET, wmi_ep_count)];
const _: [(); 3562] = [(); core::mem::offset_of!(_HTC_TARGET, htc_hdr_length_check)];
const _: [(); 3563] = [(); core::mem::offset_of!(_HTC_TARGET, htc_pkt_dbg)];
const _: [(); 3564] = [(); core::mem::offset_of!(_HTC_TARGET, htc_htt_runtime_cnt)];
const _: [(); 3568] = [(); core::mem::offset_of!(_HTC_TARGET, htc_wmi_runtime_cnt)];
const _: [(); 3572] = [(); core::mem::offset_of!(_HTC_TARGET, nbuf_nfc_map_count)];
const _: [(); 3576] = [(); core::mem::offset_of!(_HTC_TARGET, nbuf_nfc_unmap_count)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __anon_rec_0514e34a0cc9 {
    _pad_0: [u8; 4],
    pub dp_ext: __anon_rec_53d8f1ec4bfa, // offset=4
    pub dp: __anon_rec_7dc5962acf1e, // offset=12
    _pad_1: [u8; 8],
}
unsafe impl Sync for __anon_rec_0514e34a0cc9 {}
impl __anon_rec_0514e34a0cc9 {
    #[inline(always)]
    pub const unsafe fn __bf_get_l3_hdr_pad(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_l3_hdr_pad(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_peer_cached_buf_frm(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_peer_cached_buf_frm(this: *mut Self, __val: u32) {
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
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_0514e34a0cc9>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0514e34a0cc9>()];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_0514e34a0cc9, dp_ext)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_0514e34a0cc9, dp)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_06429726ecc9 {
    pub __val: *mut dp_svc_data,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_06429726ecc9 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_06429726ecc9>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_06429726ecc9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_08c1cefc0954 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_08c1cefc0954 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_08c1cefc0954>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_08c1cefc0954>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_09649bc783fc {
    pub priv_cb_m: __anon_rec_0514e34a0cc9,
    pub _kforge_size_pad: [u8; 24],
}
unsafe impl Sync for __anon_rec_09649bc783fc {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_09649bc783fc>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_09649bc783fc>()];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_099dc4e4abc5 {
    _pad_0: [u8; 1],
}
unsafe impl Sync for __anon_rec_099dc4e4abc5 {}
impl __anon_rec_099dc4e4abc5 {
    #[inline(always)]
    pub const unsafe fn __bf_get_is_critical(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_is_critical(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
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
const _: [(); 1] = [(); core::mem::size_of::<__anon_rec_099dc4e4abc5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_099dc4e4abc5>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0c6fe05032fe {
    pub user_level: u32, // offset=0
    pub set: bool, // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for __anon_rec_0c6fe05032fe {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_0c6fe05032fe>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_0c6fe05032fe>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_0c6fe05032fe, user_level)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_0c6fe05032fe, set)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_11249f0285db {
    pub msdu_len: u16, // offset=0
    pub peer_id: u16, // offset=2
}
unsafe impl Sync for __anon_rec_11249f0285db {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_11249f0285db>()];
const _: [(); 2] = [(); core::mem::align_of::<__anon_rec_11249f0285db>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_11249f0285db, msdu_len)];
const _: [(); 2] = [(); core::mem::offset_of!(__anon_rec_11249f0285db, peer_id)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_185dc9ff47d2 {
    pub get_peer_rssi_cb: Option<unsafe extern "C" fn(*mut stats_event, *mut core::ffi::c_void)>,
    pub get_mib_stats_cb: Option<unsafe extern "C" fn(*mut stats_event, *mut core::ffi::c_void)>,
    pub get_peer_stats_cb: Option<unsafe extern "C" fn(*mut stats_event, *mut core::ffi::c_void)>,
    pub congestion_notif_cb: Option<unsafe extern "C" fn(u8, *mut medium_assess_data, bool)>,
    pub get_tx_power_cb: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void)>,
    pub get_station_stats_cb: Option<unsafe extern "C" fn(*mut stats_event, *mut core::ffi::c_void)>,
    pub get_big_data_stats_cb: Option<unsafe extern "C" fn(*mut big_data_stats_event, *mut core::ffi::c_void)>,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_185dc9ff47d2 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_185dc9ff47d2>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_185dc9ff47d2>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2dd3c106a710 {
    pub tqh_first: *mut cdp_vdev, // offset=0
    pub tqh_last: *mut *mut cdp_vdev, // offset=8
}
unsafe impl Sync for __anon_rec_2dd3c106a710 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_2dd3c106a710>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_2dd3c106a710>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_2dd3c106a710, tqh_first)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_2dd3c106a710, tqh_last)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union __anon_rec_2e40d0e5063c {
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_2e40d0e5063c {}
impl __anon_rec_2e40d0e5063c {
    #[inline(always)]
    pub const unsafe fn __bf_get_mlo_sta_nan_ndi_allowed(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_mlo_sta_nan_ndi_allowed(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_nan_conc_control(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_nan_conc_control(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_nan_dbs_supported(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_nan_dbs_supported(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_nan_pairing_peer_create_cap(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_nan_pairing_peer_create_cap(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_nan_sap_supported(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_nan_sap_supported(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_nan_vdev_allowed(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_nan_vdev_allowed(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_ndi_dbs_supported(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_ndi_dbs_supported(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_ndi_txbf_supported(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_ndi_txbf_supported(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_sta_nan_ndi_ndi_allowed(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_sta_nan_ndi_ndi_allowed(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_sta_p2p_ndp_conc(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_sta_p2p_ndp_conc(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_sta_sap_ndp_support(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_sta_sap_ndp_support(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_2e40d0e5063c>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_2e40d0e5063c>()];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_2e574b4e4492 {
    pub ipv4_addr: u32,
    pub ipv6_addr: [u32; 4],
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_2e574b4e4492 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_2e574b4e4492>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_2e574b4e4492>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_32cab81bb447 {
    pub dev: __anon_rec_09649bc783fc, // offset=0
    _pad_0: [u8; 8],
    pub flow_id: u32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for __anon_rec_32cab81bb447 {}
impl __anon_rec_32cab81bb447 {
    #[inline(always)]
    pub const unsafe fn __bf_get_num_elements_in_list(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(27);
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
    pub const unsafe fn __bf_set_num_elements_in_list(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(27);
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
    pub const unsafe fn __bf_get_rx_ctx_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(26);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rx_ctx_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(26);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_tcp_proto(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(24);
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
    pub const unsafe fn __bf_set_tcp_proto(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(24);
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
    pub const unsafe fn __bf_get_vdev_id(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(38);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_vdev_id(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(38);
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
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_32cab81bb447>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_32cab81bb447>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_32cab81bb447, dev)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_32cab81bb447, flow_id)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_3839eed83814 {
    pub bits: __anon_rec_099dc4e4abc5,
    pub _kforge_size_pad: [u8; 1],
}
unsafe impl Sync for __anon_rec_3839eed83814 {}
const _: [(); 1] = [(); core::mem::size_of::<__anon_rec_3839eed83814>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3839eed83814>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct __anon_rec_396bdd23e807 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for __anon_rec_396bdd23e807 {}
impl __anon_rec_396bdd23e807 {
    #[inline(always)]
    pub const unsafe fn __bf_get_sample_idx(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_sample_idx(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_win_idx(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_win_idx(this: *mut Self, __val: u32) {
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
}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_396bdd23e807>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_396bdd23e807>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3e1355ff3a5f {
    _pad_0: [u8; 4],
    pub rx_flow_mdata: u32, // offset=4
}
unsafe impl Sync for __anon_rec_3e1355ff3a5f {}
impl __anon_rec_3e1355ff3a5f {
    #[inline(always)]
    pub const unsafe fn __bf_get_rx_flow_id(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_rx_flow_id(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_track_flow(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_track_flow(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_3e1355ff3a5f>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_3e1355ff3a5f>()];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_3e1355ff3a5f, rx_flow_mdata)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_415e43a9aa82 {
    pub skip_fisa: atomic_t, // offset=0
    pub fisa_force_flush: [u8; 8], // offset=4
}
unsafe impl Sync for __anon_rec_415e43a9aa82 {}
const _: [(); 12] = [(); core::mem::size_of::<__anon_rec_415e43a9aa82>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_415e43a9aa82>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_415e43a9aa82, skip_fisa)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_415e43a9aa82, fisa_force_flush)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_44476c31cbae {
    pub AsTx: htc_tx_packet_info,
    pub _kforge_size_pad: [u8; 20],
}
unsafe impl Sync for __anon_rec_44476c31cbae {}
const _: [(); 20] = [(); core::mem::size_of::<__anon_rec_44476c31cbae>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_44476c31cbae>()];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4a1cca9fa3fe {
    pub rx_aggregation: atomic_t, // offset=0
    pub gro_force_flush: [u8; 8], // offset=4
    pub tc_based_dyn_gro: bool, // offset=12
    _pad_0: [u8; 3],
    pub tc_ingress_prio: u32, // offset=16
}
unsafe impl Sync for __anon_rec_4a1cca9fa3fe {}
const _: [(); 20] = [(); core::mem::size_of::<__anon_rec_4a1cca9fa3fe>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_4a1cca9fa3fe>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_4a1cca9fa3fe, rx_aggregation)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_4a1cca9fa3fe, gro_force_flush)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_4a1cca9fa3fe, tc_based_dyn_gro)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_4a1cca9fa3fe, tc_ingress_prio)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4f665854ceb1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4f665854ceb1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4f665854ceb1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4f665854ceb1>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_53d8f1ec4bfa {
    pub ext: __anon_rec_3e1355ff3a5f,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_53d8f1ec4bfa {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_53d8f1ec4bfa>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_53d8f1ec4bfa>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5ac1d98493be {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5ac1d98493be {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5ac1d98493be>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5ac1d98493be>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5adb14ac0168 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5adb14ac0168 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5adb14ac0168>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5adb14ac0168>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_624283ec92da {
    pub __val: *mut dp_svc_data,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_624283ec92da {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_624283ec92da>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_624283ec92da>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_63125b09735e {
    pub intf_mode: u32, // offset=0
    pub set: bool, // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for __anon_rec_63125b09735e {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_63125b09735e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_63125b09735e>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_63125b09735e, intf_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_63125b09735e, set)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_69ebb64a286c {
    pub rx: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>, // offset=0
    pub rx_stack: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>, // offset=8
    pub rx_flush: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u8) -> u32>, // offset=16
    pub rx_gro_flush: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> u32>, // offset=24
    _pad_0: [u8; 8],
    pub mon: Option<unsafe extern "C" fn(*mut ol_osif_vdev_t, *mut sk_buff, *mut core::ffi::c_void)>, // offset=40
    pub stats_rx: Option<unsafe extern "C" fn(*mut sk_buff, *mut core::ffi::c_void, u32, *mut u8)>, // offset=48
    _pad_1: [u8; 8],
    pub osif_fisa_rx: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut sk_buff) -> u32>, // offset=64
    pub osif_fisa_flush: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> u32>, // offset=72
}
unsafe impl Sync for __anon_rec_69ebb64a286c {}
const _: [(); 80] = [(); core::mem::size_of::<__anon_rec_69ebb64a286c>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_69ebb64a286c>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_69ebb64a286c, rx)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_69ebb64a286c, rx_stack)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_69ebb64a286c, rx_flush)];
const _: [(); 24] = [(); core::mem::offset_of!(__anon_rec_69ebb64a286c, rx_gro_flush)];
const _: [(); 40] = [(); core::mem::offset_of!(__anon_rec_69ebb64a286c, mon)];
const _: [(); 48] = [(); core::mem::offset_of!(__anon_rec_69ebb64a286c, stats_rx)];
const _: [(); 64] = [(); core::mem::offset_of!(__anon_rec_69ebb64a286c, osif_fisa_rx)];
const _: [(); 72] = [(); core::mem::offset_of!(__anon_rec_69ebb64a286c, osif_fisa_flush)];

// kernel-abi | clang sizeof=76 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6bc95fa0bf28 {
    pub tx_called: u32, // offset=0
    pub tx_dropped: u32, // offset=4
    pub tx_orphaned: u32, // offset=8
    _pad_0: [u8; 48],
    pub rx_packets: u32, // offset=60
    pub rx_dropped: u32, // offset=64
    pub rx_delivered: u32, // offset=68
    pub rx_refused: u32, // offset=72
}
unsafe impl Sync for __anon_rec_6bc95fa0bf28 {}
const _: [(); 76] = [(); core::mem::size_of::<__anon_rec_6bc95fa0bf28>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_6bc95fa0bf28>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_6bc95fa0bf28, tx_called)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_6bc95fa0bf28, tx_dropped)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_6bc95fa0bf28, tx_orphaned)];
const _: [(); 60] = [(); core::mem::offset_of!(__anon_rec_6bc95fa0bf28, rx_packets)];
const _: [(); 64] = [(); core::mem::offset_of!(__anon_rec_6bc95fa0bf28, rx_dropped)];
const _: [(); 68] = [(); core::mem::offset_of!(__anon_rec_6bc95fa0bf28, rx_delivered)];
const _: [(); 72] = [(); core::mem::offset_of!(__anon_rec_6bc95fa0bf28, rx_refused)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_6fe79078c7f0 {
    pub ipv4_addr: u32,
    pub ipv6_addr: [u32; 4],
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_6fe79078c7f0 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_6fe79078c7f0>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_6fe79078c7f0>()];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_70df23f1a396 {
    pub egress: [cdp_pkt_info; 5], // offset=0
    _pad_0: [u8; 176],
}
unsafe impl Sync for __anon_rec_70df23f1a396 {}
const _: [(); 256] = [(); core::mem::size_of::<__anon_rec_70df23f1a396>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_70df23f1a396>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_70df23f1a396, egress)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7464a16c88dd {
    pub tqe_next: *mut wlan_dp_link, // offset=0
    pub tqe_prev: *mut *mut wlan_dp_link, // offset=8
}
unsafe impl Sync for __anon_rec_7464a16c88dd {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_7464a16c88dd>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_7464a16c88dd>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_7464a16c88dd, tqe_next)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_7464a16c88dd, tqe_prev)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_748cf16c1230 {
    pub next: *mut sk_buff,
    pub _kforge_size_pad: [u8; 24],
}
unsafe impl Sync for __anon_rec_748cf16c1230 {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_748cf16c1230>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_748cf16c1230>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_772ab5f77965 {
    pub __val: *mut dp_svc_data,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_772ab5f77965 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_772ab5f77965>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_772ab5f77965>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union __anon_rec_7dc5962acf1e {
    pub wifi3: __anon_rec_11249f0285db,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_7dc5962acf1e {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_7dc5962acf1e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_7dc5962acf1e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8381dc3e7a49 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8381dc3e7a49 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8381dc3e7a49>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8381dc3e7a49>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8381dc464bf7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8381dc464bf7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8381dc464bf7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8381dc464bf7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_83c1de9913ac {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_83c1de9913ac {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_83c1de9913ac>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_83c1de9913ac>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8564a7ca9a59 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8564a7ca9a59 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8564a7ca9a59>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8564a7ca9a59>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8dc1c10ffc1f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8dc1c10ffc1f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8dc1c10ffc1f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8dc1c10ffc1f>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8e64e1bc8b83 {
    pub dev: __anon_rec_e8853339b304, // offset=0
    _pad_0: [u8; 4],
    pub flags: __anon_rec_3839eed83814, // offset=20
    pub trace: __anon_rec_a55ed686e158, // offset=21
    _pad_1: [u8; 16],
}
unsafe impl Sync for __anon_rec_8e64e1bc8b83 {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_8e64e1bc8b83>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_8e64e1bc8b83>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_8e64e1bc8b83, dev)];
const _: [(); 20] = [(); core::mem::offset_of!(__anon_rec_8e64e1bc8b83, flags)];
const _: [(); 21] = [(); core::mem::offset_of!(__anon_rec_8e64e1bc8b83, trace)];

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

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9e4022c18416 {
    pub tx: Option<unsafe extern "C" fn(*mut cdp_soc_t, u8, *mut sk_buff) -> *mut sk_buff>, // offset=0
    _pad_0: [u8; 8],
    pub tx_exception: Option<unsafe extern "C" fn(*mut cdp_soc_t, u8, *mut sk_buff, *mut cdp_tx_exception_metadata) -> *mut sk_buff>, // offset=16
    _pad_1: [u8; 8],
    pub tx_comp: Option<unsafe extern "C" fn(*mut sk_buff, *mut core::ffi::c_void, u16)>, // offset=32
    _pad_2: [u8; 8],
}
unsafe impl Sync for __anon_rec_9e4022c18416 {}
const _: [(); 48] = [(); core::mem::size_of::<__anon_rec_9e4022c18416>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_9e4022c18416>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_9e4022c18416, tx)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_9e4022c18416, tx_exception)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_9e4022c18416, tx_comp)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct __anon_rec_a0a318d712e1 {
    _pad_0: [u8; 16],
}
unsafe impl Sync for __anon_rec_a0a318d712e1 {}
impl __anon_rec_a0a318d712e1 {
    #[inline(always)]
    pub const unsafe fn __bf_get_flag_notify_comp(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(13);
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
    pub const unsafe fn __bf_set_flag_notify_comp(this: *mut Self, __val: u8) {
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
}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_a0a318d712e1>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_a0a318d712e1>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_a50dbde4843b {
    pub next: *mut sk_buff,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_a50dbde4843b {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_a50dbde4843b>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_a50dbde4843b>()];

// kernel-abi | clang sizeof=3 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a55ed686e158 {
    _pad_0: [u8; 3],
}
unsafe impl Sync for __anon_rec_a55ed686e158 {}
impl __anon_rec_a55ed686e158 {
    #[inline(always)]
    pub const unsafe fn __bf_get_is_bcast(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(2);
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
    pub const unsafe fn __bf_set_is_bcast(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(2);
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
    pub const unsafe fn __bf_get_is_mcast(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(2);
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
    pub const unsafe fn __bf_set_is_mcast(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(2);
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
    pub const unsafe fn __bf_get_packet_track(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 3) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_track(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_packet_type(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_type(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_to_fw(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_to_fw(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(1);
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
}
const _: [(); 3] = [(); core::mem::size_of::<__anon_rec_a55ed686e158>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a55ed686e158>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ae64acf89aad {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ae64acf89aad {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ae64acf89aad>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ae64acf89aad>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b35f47ca2526 {
    pub tqh_first: *mut wlan_dp_link, // offset=0
    pub tqh_last: *mut *mut wlan_dp_link, // offset=8
}
unsafe impl Sync for __anon_rec_b35f47ca2526 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_b35f47ca2526>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_b35f47ca2526>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_b35f47ca2526, tqh_first)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_b35f47ca2526, tqh_last)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b428589478ca {
    pub timer_flush_success: u32, // offset=0
    pub timer_flush_fail: u32, // offset=4
    pub tid_fail: u32, // offset=8
    pub sp_frames: u32, // offset=12
    pub ll_connection: u32, // offset=16
    pub bytes_thresh_reached: u32, // offset=20
    pub time_thresh_reached: u32, // offset=24
    pub tput_criteria_fail: u32, // offset=28
    pub coalesce_success: u32, // offset=32
    pub coalesce_fail: u32, // offset=36
}
unsafe impl Sync for __anon_rec_b428589478ca {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_b428589478ca>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_b428589478ca>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_b428589478ca, timer_flush_success)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_b428589478ca, timer_flush_fail)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_b428589478ca, tid_fail)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_b428589478ca, sp_frames)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_b428589478ca, ll_connection)];
const _: [(); 20] = [(); core::mem::offset_of!(__anon_rec_b428589478ca, bytes_thresh_reached)];
const _: [(); 24] = [(); core::mem::offset_of!(__anon_rec_b428589478ca, time_thresh_reached)];
const _: [(); 28] = [(); core::mem::offset_of!(__anon_rec_b428589478ca, tput_criteria_fail)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_b428589478ca, coalesce_success)];
const _: [(); 36] = [(); core::mem::offset_of!(__anon_rec_b428589478ca, coalesce_fail)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b43f0aa7f4f2 {
    pub tqe_next: *mut cdp_vdev, // offset=0
    pub tqe_prev: *mut *mut cdp_vdev, // offset=8
}
unsafe impl Sync for __anon_rec_b43f0aa7f4f2 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_b43f0aa7f4f2>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_b43f0aa7f4f2>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_b43f0aa7f4f2, tqe_next)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_b43f0aa7f4f2, tqe_prev)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_bf313f627703 {
    pub __val: *mut dp_svc_data,
    pub __c: [u8; 1],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_bf313f627703 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_bf313f627703>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_bf313f627703>()];

// kernel-abi | clang sizeof=2872 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c1dd0516eb46 {
    pub ingress: cdp_pkt_info, // offset=0
    _pad_0: [u8; 2856],
}
unsafe impl Sync for __anon_rec_c1dd0516eb46 {}
const _: [(); 2872] = [(); core::mem::size_of::<__anon_rec_c1dd0516eb46>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_c1dd0516eb46>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_c1dd0516eb46, ingress)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_caa1bdb3535e {
    pub u6_addr32: [u32; 4],
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_caa1bdb3535e {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_caa1bdb3535e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_caa1bdb3535e>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d10c92e315e2 {
    pub fisa_fst_size: u32, // offset=0
    pub rx_flow_max_search: u16, // offset=4
    _pad_0: [u8; 2],
    pub rx_toeplitz_hash_key: *mut u8, // offset=8
}
unsafe impl Sync for __anon_rec_d10c92e315e2 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_d10c92e315e2>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_d10c92e315e2>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_d10c92e315e2, fisa_fst_size)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_d10c92e315e2, rx_flow_max_search)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_d10c92e315e2, rx_toeplitz_hash_key)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_dd513b2b9854 {
    pub s: __anon_rec_396bdd23e807,
    pub sample_win_idx: u32,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_dd513b2b9854 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_dd513b2b9854>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_dd513b2b9854>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e2718d5eb1d0 {
    _pad_0: [u8; 8],
    pub pkts: cdp_pkt_info, // offset=8
}
unsafe impl Sync for __anon_rec_e2718d5eb1d0 {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_e2718d5eb1d0>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_e2718d5eb1d0>()];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_e2718d5eb1d0, pkts)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_e8853339b304 {
    pub priv_cb_m: __anon_rec_a0a318d712e1,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_e8853339b304 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_e8853339b304>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_e8853339b304>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e914ca878512 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e914ca878512 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e914ca878512>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e914ca878512>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e914caa8d726 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e914caa8d726 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e914caa8d726>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e914caa8d726>()];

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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f3e2a05ae80e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f3e2a05ae80e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f3e2a05ae80e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f3e2a05ae80e>()];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_fc4048c2939f {
    pub hash: u32,
    pub protocol: u16,
    pub _kforge_size_pad: [u8; 56],
}
unsafe impl Sync for __anon_rec_fc4048c2939f {}
impl __anon_rec_fc4048c2939f {
    #[inline(always)]
    pub const unsafe fn __bf_get_sw_hash(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(2);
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
    pub const unsafe fn __bf_set_sw_hash(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(2);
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
}
const _: [(); 56] = [(); core::mem::size_of::<__anon_rec_fc4048c2939f>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_fc4048c2939f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fdc27f18dad8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fdc27f18dad8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fdc27f18dad8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fdc27f18dad8>()];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_feec10d386c3 {
    _pad_0: [u8; 36],
    pub mark: u32, // offset=36
    _pad_1: [u8; 16],
}
unsafe impl Sync for __anon_rec_feec10d386c3 {}
const _: [(); 56] = [(); core::mem::size_of::<__anon_rec_feec10d386c3>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_feec10d386c3>()];
const _: [(); 36] = [(); core::mem::offset_of!(__anon_rec_feec10d386c3, mark)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_ff0a257cc1c2 {
    pub tx: __anon_rec_8e64e1bc8b83,
    pub rx: __anon_rec_32cab81bb447,
    pub _kforge_size_pad: [u8; 40],
}
unsafe impl Sync for __anon_rec_ff0a257cc1c2 {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_ff0a257cc1c2>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_ff0a257cc1c2>()];

// kernel-abi | clang sizeof=632 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __qdf_device {
    _pad_0: [u8; 40],
    pub dev: *mut device, // offset=40
    _pad_1: [u8; 544],
    pub bus_type: i32, // offset=592
    _pad_2: [u8; 36],
}
unsafe impl Sync for __qdf_device {}
const _: [(); 632] = [(); core::mem::size_of::<__qdf_device>()];
const _: [(); 8] = [(); core::mem::align_of::<__qdf_device>()];
const _: [(); 40] = [(); core::mem::offset_of!(__qdf_device, dev)];
const _: [(); 592] = [(); core::mem::offset_of!(__qdf_device, bus_type)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __qdf_hrtimer_data_internal_t {
    _pad_0: [u8; 104],
}
unsafe impl Sync for __qdf_hrtimer_data_internal_t {}
const _: [(); 104] = [(); core::mem::size_of::<__qdf_hrtimer_data_internal_t>()];
const _: [(); 8] = [(); core::mem::align_of::<__qdf_hrtimer_data_internal_t>()];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __qdf_timer_t {
    _pad_0: [u8; 56],
}
unsafe impl Sync for __qdf_timer_t {}
const _: [(); 56] = [(); core::mem::size_of::<__qdf_timer_t>()];
const _: [(); 8] = [(); core::mem::align_of::<__qdf_timer_t>()];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __qdf_work_t {
    _pad_0: [u8; 48],
}
unsafe impl Sync for __qdf_work_t {}
const _: [(); 48] = [(); core::mem::size_of::<__qdf_work_t>()];
const _: [(); 8] = [(); core::mem::align_of::<__qdf_work_t>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __va_list {
    _pad_0: [u8; 32],
}
unsafe impl Sync for __va_list {}
const _: [(); 32] = [(); core::mem::size_of::<__va_list>()];
const _: [(); 8] = [(); core::mem::align_of::<__va_list>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct _wmi_mac_addr {
    pub mac_addr31to0: u32, // offset=0
    pub mac_addr47to32: u32, // offset=4
}
unsafe impl Sync for _wmi_mac_addr {}
const _: [(); 8] = [(); core::mem::size_of::<_wmi_mac_addr>()];
const _: [(); 4] = [(); core::mem::align_of::<_wmi_mac_addr>()];
const _: [(); 0] = [(); core::mem::offset_of!(_wmi_mac_addr, mac_addr31to0)];
const _: [(); 4] = [(); core::mem::offset_of!(_wmi_mac_addr, mac_addr47to32)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic_notifier_head {
    pub lock: spinlock, // offset=0
    _pad_0: [u8; 4],
    pub head: *mut notifier_block, // offset=8
}
unsafe impl Sync for atomic_notifier_head {}
const _: [(); 16] = [(); core::mem::size_of::<atomic_notifier_head>()];
const _: [(); 8] = [(); core::mem::align_of::<atomic_notifier_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic_notifier_head, lock)];
const _: [(); 8] = [(); core::mem::offset_of!(atomic_notifier_head, head)];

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

// module-local | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bbm_context {
    pub curr_bus_bw_lookup_table: *mut [[u32; 9]; 7], // offset=0
    pub curr_vote_level: u32, // offset=8
    pub per_policy_vote: [u32; 6], // offset=12
    pub intf_policy_vote: [u32; 18], // offset=36
    _pad_0: [u8; 4],
    pub bbm_lock: qdf_lock_s, // offset=112
}
unsafe impl Sync for bbm_context {}
const _: [(); 152] = [(); core::mem::size_of::<bbm_context>()];
const _: [(); 8] = [(); core::mem::align_of::<bbm_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(bbm_context, curr_bus_bw_lookup_table)];
const _: [(); 8] = [(); core::mem::offset_of!(bbm_context, curr_vote_level)];
const _: [(); 12] = [(); core::mem::offset_of!(bbm_context, per_policy_vote)];
const _: [(); 36] = [(); core::mem::offset_of!(bbm_context, intf_policy_vote)];
const _: [(); 112] = [(); core::mem::offset_of!(bbm_context, bbm_lock)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bbm_params {
    pub policy: u32, // offset=0
    pub policy_info: bbm_policy_info, // offset=4
}
unsafe impl Sync for bbm_params {}
const _: [(); 12] = [(); core::mem::size_of::<bbm_params>()];
const _: [(); 4] = [(); core::mem::align_of::<bbm_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(bbm_params, policy)];
const _: [(); 4] = [(); core::mem::offset_of!(bbm_params, policy_info)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union bbm_policy_info {
    pub tput_level: u32,
    pub flag: u32,
    pub driver_mode: u32,
    pub wlm_level: u32,
    pub usr: __anon_rec_0c6fe05032fe,
    pub intf: __anon_rec_63125b09735e,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for bbm_policy_info {}
const _: [(); 8] = [(); core::mem::size_of::<bbm_policy_info>()];
const _: [(); 4] = [(); core::mem::align_of::<bbm_policy_info>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct bcn_his_info {
    _pad_0: [u8; 8],
}
unsafe impl Sync for bcn_his_info {}
const _: [(); 8] = [(); core::mem::size_of::<bcn_his_info>()];
const _: [(); 4] = [(); core::mem::align_of::<bcn_his_info>()];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct big_data_stats_event {
    pub vdev_id: u32, // offset=0
    pub tsf_out_of_sync: u32, // offset=4
    pub ani_level: i32, // offset=8
    pub last_data_tx_pwr: u32, // offset=12
    pub target_power_dsss: u32, // offset=16
    pub target_power_ofdm: u32, // offset=20
    pub last_tx_data_rix: u32, // offset=24
    pub last_tx_data_rate_kbps: u32, // offset=28
}
unsafe impl Sync for big_data_stats_event {}
const _: [(); 32] = [(); core::mem::size_of::<big_data_stats_event>()];
const _: [(); 4] = [(); core::mem::align_of::<big_data_stats_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(big_data_stats_event, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(big_data_stats_event, tsf_out_of_sync)];
const _: [(); 8] = [(); core::mem::offset_of!(big_data_stats_event, ani_level)];
const _: [(); 12] = [(); core::mem::offset_of!(big_data_stats_event, last_data_tx_pwr)];
const _: [(); 16] = [(); core::mem::offset_of!(big_data_stats_event, target_power_dsss)];
const _: [(); 20] = [(); core::mem::offset_of!(big_data_stats_event, target_power_ofdm)];
const _: [(); 24] = [(); core::mem::offset_of!(big_data_stats_event, last_tx_data_rix)];
const _: [(); 28] = [(); core::mem::offset_of!(big_data_stats_event, last_tx_data_rate_kbps)];

// kernel-abi | clang sizeof=132 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bmiss_infra_cp_stats_event {
    _pad_0: [u8; 1],
    pub peer_macaddr: qdf_mac_addr, // offset=1
    _pad_1: [u8; 1],
    pub num_pre_bmiss: u32, // offset=8
    pub rssi_samples: [bmiss_stats_rssi_samples; 10], // offset=12
    pub rssi_sample_curr_index: u32, // offset=92
    pub num_first_bmiss: u32, // offset=96
    pub num_final_bmiss: u32, // offset=100
    pub num_null_sent_in_first_bmiss: u32, // offset=104
    pub num_null_failed_in_first_bmiss: u32, // offset=108
    pub num_null_sent_in_final_bmiss: u32, // offset=112
    pub num_null_failed_in_final_bmiss: u32, // offset=116
    pub cons_bmiss_stats: consecutive_bmiss_stats, // offset=120
}
unsafe impl Sync for bmiss_infra_cp_stats_event {}
const _: [(); 132] = [(); core::mem::size_of::<bmiss_infra_cp_stats_event>()];
const _: [(); 4] = [(); core::mem::align_of::<bmiss_infra_cp_stats_event>()];
const _: [(); 1] = [(); core::mem::offset_of!(bmiss_infra_cp_stats_event, peer_macaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(bmiss_infra_cp_stats_event, num_pre_bmiss)];
const _: [(); 12] = [(); core::mem::offset_of!(bmiss_infra_cp_stats_event, rssi_samples)];
const _: [(); 92] = [(); core::mem::offset_of!(bmiss_infra_cp_stats_event, rssi_sample_curr_index)];
const _: [(); 96] = [(); core::mem::offset_of!(bmiss_infra_cp_stats_event, num_first_bmiss)];
const _: [(); 100] = [(); core::mem::offset_of!(bmiss_infra_cp_stats_event, num_final_bmiss)];
const _: [(); 104] = [(); core::mem::offset_of!(bmiss_infra_cp_stats_event, num_null_sent_in_first_bmiss)];
const _: [(); 108] = [(); core::mem::offset_of!(bmiss_infra_cp_stats_event, num_null_failed_in_first_bmiss)];
const _: [(); 112] = [(); core::mem::offset_of!(bmiss_infra_cp_stats_event, num_null_sent_in_final_bmiss)];
const _: [(); 116] = [(); core::mem::offset_of!(bmiss_infra_cp_stats_event, num_null_failed_in_final_bmiss)];
const _: [(); 120] = [(); core::mem::offset_of!(bmiss_infra_cp_stats_event, cons_bmiss_stats)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bmiss_stats_rssi_samples {
    pub rssi: i32, // offset=0
    pub sample_time: u32, // offset=4
}
unsafe impl Sync for bmiss_stats_rssi_samples {}
const _: [(); 8] = [(); core::mem::size_of::<bmiss_stats_rssi_samples>()];
const _: [(); 4] = [(); core::mem::align_of::<bmiss_stats_rssi_samples>()];
const _: [(); 0] = [(); core::mem::offset_of!(bmiss_stats_rssi_samples, rssi)];
const _: [(); 4] = [(); core::mem::offset_of!(bmiss_stats_rssi_samples, sample_time)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bonded_channel_freq {
    pub start_freq: u16, // offset=0
    pub end_freq: u16, // offset=2
}
unsafe impl Sync for bonded_channel_freq {}
const _: [(); 4] = [(); core::mem::size_of::<bonded_channel_freq>()];
const _: [(); 2] = [(); core::mem::align_of::<bonded_channel_freq>()];
const _: [(); 0] = [(); core::mem::offset_of!(bonded_channel_freq, start_freq)];
const _: [(); 2] = [(); core::mem::offset_of!(bonded_channel_freq, end_freq)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct callback_head {
    _pad_0: [u8; 16],
}
unsafe impl Sync for callback_head {}
const _: [(); 16] = [(); core::mem::size_of::<callback_head>()];
const _: [(); 8] = [(); core::mem::align_of::<callback_head>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cca_stats {
    pub congestion: u32, // offset=0
}
unsafe impl Sync for cca_stats {}
const _: [(); 4] = [(); core::mem::size_of::<cca_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<cca_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(cca_stats, congestion)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union cdp_config_param_t {
    pub cdp_pdev_param_chn_noise_flr: u16,
    pub cdp_peer_param_nawds: bool,
    pub cdp_peer_param_in_twt: bool,
    pub new_vdev_id: u8,
    pub cdp_vdev_tx_to_fw: bool,
    pub cdp_rx_refill_buf_pool_size: i32,
    pub cdp_tx_desc_num: i32,
    pub cdp_tx_ext_desc_num: i32,
    pub cdp_tx_ring_size: i32,
    pub cdp_tx_comp_ring_size: i32,
    pub cdp_rx_sw_desc_num: i32,
    pub cdp_reo_dst_ring_size: i32,
    pub cdp_rxdma_refill_ring_size: i32,
    pub cdp_rxdma_buf_ring_size: i32,
    pub mac_addr: [u8; 6],
    pub hal_soc_hdl: *mut core::ffi::c_void,
    pub cdp_vdev_param_traffic_end_ind: bool,
    pub cdp_monitor_flag: u8,
    pub cdp_pdev_param_tidmap_prty: u8,
    pub pkt_info: __anon_rec_e2718d5eb1d0,
    pub rx_pkt_tlv_size: u16,
    pub fisa_params: __anon_rec_d10c92e315e2,
    pub cdp_reo_rings_mapping: u32,
    pub cdp_dyn_resource_mgr_support: bool,
    pub _kforge_size_pad: [u8; 24],
}
unsafe impl Sync for cdp_config_param_t {}
const _: [(); 24] = [(); core::mem::size_of::<cdp_config_param_t>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_config_param_t>()];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_config_params {
    _pad_0: [u8; 2],
    pub tx_flow_stop_queue_threshold: u8, // offset=2
    pub tx_flow_start_queue_offset: u8, // offset=3
    pub tx_comp_loop_pkt_limit: u32, // offset=4
    pub rx_reap_loop_pkt_limit: u32, // offset=8
    pub rx_hp_oos_update_limit: u32, // offset=12
}
unsafe impl Sync for cdp_config_params {}
impl cdp_config_params {
    #[inline(always)]
    pub const unsafe fn __bf_get_flow_steering_enable(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_flow_steering_enable(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_gro_enable(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_gro_enable(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_ipa_enable(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_ipa_enable(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_lro_enable(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_lro_enable(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_nan_tcp_udp_checksumoffload(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_nan_tcp_udp_checksumoffload(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_napi_enable(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_napi_enable(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_p2p_tcp_udp_checksumoffload(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_p2p_tcp_udp_checksumoffload(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_tcp_udp_checksumoffload(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_tcp_udp_checksumoffload(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_tso_enable(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_tso_enable(this: *mut Self, __val: u32) {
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
}
const _: [(); 16] = [(); core::mem::size_of::<cdp_config_params>()];
const _: [(); 4] = [(); core::mem::align_of::<cdp_config_params>()];
const _: [(); 2] = [(); core::mem::offset_of!(cdp_config_params, tx_flow_stop_queue_threshold)];
const _: [(); 3] = [(); core::mem::offset_of!(cdp_config_params, tx_flow_start_queue_offset)];
const _: [(); 4] = [(); core::mem::offset_of!(cdp_config_params, tx_comp_loop_pkt_limit)];
const _: [(); 8] = [(); core::mem::offset_of!(cdp_config_params, rx_reap_loop_pkt_limit)];
const _: [(); 12] = [(); core::mem::offset_of!(cdp_config_params, rx_hp_oos_update_limit)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_ctrl_objmgr_psoc { _opaque: [u8; 0] }
unsafe impl Sync for cdp_ctrl_objmgr_psoc {}

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union cdp_fisa_config {
    pub fse_op_cmd: *mut dp_htt_rx_flow_fst_operation,
    pub fse_setup_info: *mut dp_htt_rx_flow_fst_setup,
    pub fisa_config: *mut dp_htt_rx_fisa_cfg,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for cdp_fisa_config {}
const _: [(); 8] = [(); core::mem::size_of::<cdp_fisa_config>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_fisa_config>()];

// kernel-abi | clang sizeof=72 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_lro_hash_config {
    pub lro_enable: u32, // offset=0
    _pad_0: [u8; 4],
    pub toeplitz_hash_ipv4: [u32; 5], // offset=8
    pub toeplitz_hash_ipv6: [u32; 11], // offset=28
}
unsafe impl Sync for cdp_lro_hash_config {}
impl cdp_lro_hash_config {
    #[inline(always)]
    pub const unsafe fn __bf_get_tcp_flag(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_tcp_flag(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_tcp_flag_mask(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 9) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tcp_flag_mask(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 9) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 9) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 72] = [(); core::mem::size_of::<cdp_lro_hash_config>()];
const _: [(); 4] = [(); core::mem::align_of::<cdp_lro_hash_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdp_lro_hash_config, lro_enable)];
const _: [(); 8] = [(); core::mem::offset_of!(cdp_lro_hash_config, toeplitz_hash_ipv4)];
const _: [(); 28] = [(); core::mem::offset_of!(cdp_lro_hash_config, toeplitz_hash_ipv6)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_pdev { _opaque: [u8; 0] }
unsafe impl Sync for cdp_pdev {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_pdev_attach_params {
    pub htc_handle: *mut opaque_htc_handle, // offset=0
    pub qdf_osdev: *mut __qdf_device, // offset=8
    pub pdev_id: u8, // offset=16
    _pad_0: [u8; 7],
}
unsafe impl Sync for cdp_pdev_attach_params {}
const _: [(); 24] = [(); core::mem::size_of::<cdp_pdev_attach_params>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_pdev_attach_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdp_pdev_attach_params, htc_handle)];
const _: [(); 8] = [(); core::mem::offset_of!(cdp_pdev_attach_params, qdf_osdev)];
const _: [(); 16] = [(); core::mem::offset_of!(cdp_pdev_attach_params, pdev_id)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_peer_output_param {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 1],
    pub peer_id: u16, // offset=2
    pub state: u32, // offset=4
    pub mld_peer: bool, // offset=8
    _pad_1: [u8; 3],
}
unsafe impl Sync for cdp_peer_output_param {}
const _: [(); 12] = [(); core::mem::size_of::<cdp_peer_output_param>()];
const _: [(); 4] = [(); core::mem::align_of::<cdp_peer_output_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdp_peer_output_param, vdev_id)];
const _: [(); 2] = [(); core::mem::offset_of!(cdp_peer_output_param, peer_id)];
const _: [(); 4] = [(); core::mem::offset_of!(cdp_peer_output_param, state)];
const _: [(); 8] = [(); core::mem::offset_of!(cdp_peer_output_param, mld_peer)];

// kernel-abi | clang sizeof=4032 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_peer_stats {
    _pad_0: [u8; 2240],
    pub rx: cdp_rx_stats, // offset=2240
}
unsafe impl Sync for cdp_peer_stats {}
const _: [(); 4032] = [(); core::mem::size_of::<cdp_peer_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_peer_stats>()];
const _: [(); 2240] = [(); core::mem::offset_of!(cdp_peer_stats, rx)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_pkt_info {
    pub num: u64, // offset=0
    pub bytes: u64, // offset=8
}
unsafe impl Sync for cdp_pkt_info {}
const _: [(); 16] = [(); core::mem::size_of::<cdp_pkt_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_pkt_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdp_pkt_info, num)];
const _: [(); 8] = [(); core::mem::offset_of!(cdp_pkt_info, bytes)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cdp_rx_flow_info {
    _pad_0: [u8; 4],
    pub op_code: u32, // offset=4
    pub flow_tuple_info: cdp_rx_flow_tuple_info, // offset=8
    pub fse_metadata: u16, // offset=52
    _pad_1: [u8; 18],
}
unsafe impl Sync for cdp_rx_flow_info {}
impl cdp_rx_flow_info {
    #[inline(always)]
    pub const unsafe fn __bf_get_is_addr_ipv4(this: *const Self) -> u8 {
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
    pub const unsafe fn __bf_set_is_addr_ipv4(this: *mut Self, __val: u8) {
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
}
const _: [(); 72] = [(); core::mem::size_of::<cdp_rx_flow_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_rx_flow_info>()];
const _: [(); 4] = [(); core::mem::offset_of!(cdp_rx_flow_info, op_code)];
const _: [(); 8] = [(); core::mem::offset_of!(cdp_rx_flow_info, flow_tuple_info)];
const _: [(); 52] = [(); core::mem::offset_of!(cdp_rx_flow_info, fse_metadata)];

// kernel-abi | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_rx_flow_tuple_info {
    pub tuple_populated: u8, // offset=0
    pub is_exception: u8, // offset=1
    pub bypass_fisa: bool, // offset=2
    _pad_0: [u8; 1],
    pub dest_ip_127_96: u32, // offset=4
    pub dest_ip_95_64: u32, // offset=8
    pub dest_ip_63_32: u32, // offset=12
    pub dest_ip_31_0: u32, // offset=16
    pub src_ip_127_96: u32, // offset=20
    pub src_ip_95_64: u32, // offset=24
    pub src_ip_63_32: u32, // offset=28
    pub src_ip_31_0: u32, // offset=32
    pub dest_port: u16, // offset=36
    pub src_port: u16, // offset=38
    pub l4_protocol: u16, // offset=40
    _pad_1: [u8; 2],
}
unsafe impl Sync for cdp_rx_flow_tuple_info {}
const _: [(); 44] = [(); core::mem::size_of::<cdp_rx_flow_tuple_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cdp_rx_flow_tuple_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, tuple_populated)];
const _: [(); 1] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, is_exception)];
const _: [(); 2] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, bypass_fisa)];
const _: [(); 4] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, dest_ip_127_96)];
const _: [(); 8] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, dest_ip_95_64)];
const _: [(); 12] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, dest_ip_63_32)];
const _: [(); 16] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, dest_ip_31_0)];
const _: [(); 20] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, src_ip_127_96)];
const _: [(); 24] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, src_ip_95_64)];
const _: [(); 28] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, src_ip_63_32)];
const _: [(); 32] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, src_ip_31_0)];
const _: [(); 36] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, dest_port)];
const _: [(); 38] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, src_port)];
const _: [(); 40] = [(); core::mem::offset_of!(cdp_rx_flow_tuple_info, l4_protocol)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cdp_rx_mic_err_info {
    _pad_0: [u8; 16],
    pub ta_mac_addr: qdf_mac_addr, // offset=16
    _pad_1: [u8; 6],
    pub tsc: [u8; 6], // offset=28
    pub key_id: u8, // offset=34
    pub multicast: bool, // offset=35
    pub vdev_id: u16, // offset=36
    _pad_2: [u8; 2],
}
unsafe impl Sync for cdp_rx_mic_err_info {}
const _: [(); 40] = [(); core::mem::size_of::<cdp_rx_mic_err_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_rx_mic_err_info>()];
const _: [(); 16] = [(); core::mem::offset_of!(cdp_rx_mic_err_info, ta_mac_addr)];
const _: [(); 28] = [(); core::mem::offset_of!(cdp_rx_mic_err_info, tsc)];
const _: [(); 34] = [(); core::mem::offset_of!(cdp_rx_mic_err_info, key_id)];
const _: [(); 35] = [(); core::mem::offset_of!(cdp_rx_mic_err_info, multicast)];
const _: [(); 36] = [(); core::mem::offset_of!(cdp_rx_mic_err_info, vdev_id)];

// kernel-abi | clang sizeof=1792 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_rx_stats {
    _pad_0: [u8; 208],
    pub multicast: cdp_pkt_info, // offset=208
    pub bcast: cdp_pkt_info, // offset=224
    _pad_1: [u8; 1040],
    pub last_rx_rate: u32, // offset=1280
    _pad_2: [u8; 508],
}
unsafe impl Sync for cdp_rx_stats {}
const _: [(); 1792] = [(); core::mem::size_of::<cdp_rx_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_rx_stats>()];
const _: [(); 208] = [(); core::mem::offset_of!(cdp_rx_stats, multicast)];
const _: [(); 224] = [(); core::mem::offset_of!(cdp_rx_stats, bcast)];
const _: [(); 1280] = [(); core::mem::offset_of!(cdp_rx_stats, last_rx_rate)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_soc { _opaque: [u8; 0] }
unsafe impl Sync for cdp_soc {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cdp_soc_t {
    _pad_0: [u8; 16],
}
unsafe impl Sync for cdp_soc_t {}
const _: [(); 16] = [(); core::mem::size_of::<cdp_soc_t>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_soc_t>()];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct cdp_tx_exception_metadata {
    pub peer_id: u16, // offset=0
    _pad_0: [u8; 14],
}
unsafe impl Sync for cdp_tx_exception_metadata {}
const _: [(); 16] = [(); core::mem::size_of::<cdp_tx_exception_metadata>()];
const _: [(); 4] = [(); core::mem::align_of::<cdp_tx_exception_metadata>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdp_tx_exception_metadata, peer_id)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_vdev {
    pub cdp_vdev_list_elem: __anon_rec_b43f0aa7f4f2, // offset=0
}
unsafe impl Sync for cdp_vdev {}
const _: [(); 16] = [(); core::mem::size_of::<cdp_vdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_vdev>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdp_vdev, cdp_vdev_list_elem)];

// kernel-abi | clang sizeof=4616 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cdp_vdev_stats {
    _pad_0: [u8; 4616],
}
unsafe impl Sync for cdp_vdev_stats {}
const _: [(); 4616] = [(); core::mem::size_of::<cdp_vdev_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_vdev_stats>()];

// kernel-abi | clang sizeof=148 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct cds_config_info {
    _pad_0: [u8; 15],
    pub uc_offload_enabled: u8, // offset=15
    _pad_1: [u8; 106],
    pub rps_enabled: bool, // offset=122
    _pad_2: [u8; 25],
}
unsafe impl Sync for cds_config_info {}
const _: [(); 148] = [(); core::mem::size_of::<cds_config_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cds_config_info>()];
const _: [(); 15] = [(); core::mem::offset_of!(cds_config_info, uc_offload_enabled)];
const _: [(); 122] = [(); core::mem::offset_of!(cds_config_info, rps_enabled)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union ce_desc {
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for ce_desc {}
const _: [(); 8] = [(); core::mem::size_of::<ce_desc>()];
const _: [(); 4] = [(); core::mem::align_of::<ce_desc>()];

// kernel-abi | clang sizeof=30812 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cfg_values {
    _pad_0: [u8; 410],
    pub __CFG_DP_TSO_internal: bool, // offset=410
    pub __CFG_DP_LRO_internal: bool, // offset=411
    _pad_1: [u8; 4],
    pub __CFG_DP_GRO_internal: u32, // offset=416
    _pad_2: [u8; 9],
    pub __CFG_DP_TCP_UDP_CKSUM_OFFLOAD_internal: bool, // offset=429
    pub __CFG_DP_NAN_TCP_UDP_CKSUM_OFFLOAD_internal: bool, // offset=430
    pub __CFG_DP_P2P_TCP_UDP_CKSUM_OFFLOAD_internal: bool, // offset=431
    _pad_3: [u8; 128],
    pub __CFG_DP_TX_FLOW_START_QUEUE_OFFSET_internal: u32, // offset=560
    pub __CFG_DP_TX_FLOW_STOP_QUEUE_TH_internal: u32, // offset=564
    _pad_4: [u8; 204],
    pub __CFG_CE_STATUS_RING_TIMER_THRESHOLD_internal: u32, // offset=772
    pub __CFG_CE_STATUS_RING_BATCH_COUNT_THRESHOLD_internal: u32, // offset=776
    pub __CFG_DISABLE_WAKE_IRQ_internal: bool, // offset=780
    pub __CFG_IRQ_AFFINE_AUDIO_USE_CASE_internal: bool, // offset=781
    _pad_5: [u8; 2],
    pub __CFG_DCS_ENABLE_internal: u32, // offset=784
    pub __CFG_DCS_DEBUG_internal: u32, // offset=788
    pub __CFG_DCS_COCH_INTFR_THRESHOLD_internal: u32, // offset=792
    pub __CFG_DCS_TRANSPORT_SWITCH_RJT_TH_CU_internal: u32, // offset=796
    pub __CFG_DCS_TX_ERR_THRESHOLD_internal: u32, // offset=800
    pub __CFG_DCS_PHY_ERR_PENALTY_internal: u32, // offset=804
    pub __CFG_DCS_PHY_ERR_THRESHOLD_internal: u32, // offset=808
    pub __CFG_DCS_USER_MAX_CU_internal: u32, // offset=812
    pub __CFG_DCS_RADAR_ERR_THRESHOLD_internal: u32, // offset=816
    pub __CFG_DCS_INTFR_DETECTION_THRESHOLD_internal: u32, // offset=820
    pub __CFG_DCS_INTFR_DETECTION_WINDOW_internal: u32, // offset=824
    pub __CFG_DCS_DISABLE_THRESHOLD_PER_5MINS_internal: u32, // offset=828
    pub __CFG_DCS_RESTART_DELAY_internal: u32, // offset=832
    pub __CFG_DCS_DISABLE_ALGORITHM_internal: bool, // offset=836
    _pad_6: [u8; 3],
    pub __CFG_DCS_ENABLE_PER_MODE_internal: u32, // offset=840
    pub __CFG_DCS_INTFR_DETECTION_THRESHOLD_PER_MODE_internal: u32, // offset=844
    _pad_7: [u8; 274],
    pub __CHIPSET_STATS_ENABLE_internal: bool, // offset=1122
    pub __CHIPSET_STATS_DEBUG_LOGGING_ENABLE_internal: bool, // offset=1123
    pub __CFG_ENABLE_BCN_RSSI_HISTORY_REPORT_internal: bool, // offset=1124
    _pad_8: [u8; 2844],
    pub __CFG_SAP_STA_NDP_CONCURRENCY_internal: bool, // offset=3969
    _pad_9: [u8; 1],
    pub __CFG_STA_P2P_NDP_CONCURRENCY_internal: bool, // offset=3971
    pub __CFG_PREFER_NAN_CHAN_FOR_P2P_internal: bool, // offset=3972
    _pad_10: [u8; 3],
    pub __CFG_CHIPSET_STATS_PUSH_RBS_DELAY_VAL_MS_internal: u32, // offset=3976
    _pad_11: [u8; 24],
    pub __CFG_DP_RX_THREAD_CPU_MASK_internal: u32, // offset=4004
    pub __CFG_DP_RX_THREAD_UL_CPU_MASK_internal: u32, // offset=4008
    pub __CFG_DP_RPS_RX_QUEUE_CPU_MAP_LIST_internal: [u8; 31], // offset=4012
    pub __CFG_DP_TX_ORPHAN_ENABLE_internal: bool, // offset=4043
    pub __CFG_DP_RX_MODE_internal: u32, // offset=4044
    pub __CFG_DP_TX_COMP_LOOP_PKT_LIMIT_internal: u32, // offset=4048
    pub __CFG_DP_RX_REAP_LOOP_PKT_LIMIT_internal: u32, // offset=4052
    pub __CFG_DP_RX_HP_OOS_UPDATE_LIMIT_internal: u32, // offset=4056
    pub __CFG_DP_RX_SOFTIRQ_MAX_YIELD_TIME_NS_internal: u32, // offset=4060
    _pad_12: [u8; 8],
    pub __CFG_DP_ENABLE_TCP_PARAM_UPDATE_internal: bool, // offset=4072
    pub __CFG_DP_FILTER_MULTICAST_REPLAY_internal: bool, // offset=4073
    _pad_13: [u8; 2],
    pub __CFG_DP_RX_WAKELOCK_TIMEOUT_internal: u32, // offset=4076
    pub __CFG_DP_NUM_DP_RX_THREADS_internal: u32, // offset=4080
    pub __CFG_DP_ICMP_REQ_TO_FW_MARK_INTERVAL_internal: i32, // offset=4084
    _pad_14: [u8; 1],
    pub __CFG_DP_APPLY_MEM_PROFILE_internal: bool, // offset=4089
    pub __CFG_DP_WLM_RX_AGGR_CTRL_internal: bool, // offset=4090
    _pad_15: [u8; 1],
    pub __CFG_DP_BUS_BANDWIDTH_SUPER_HIGH_THRESHOLD_internal: u32, // offset=4092
    pub __CFG_DP_BUS_BANDWIDTH_ULTRA_HIGH_THRESHOLD_internal: u32, // offset=4096
    pub __CFG_DP_BUS_BANDWIDTH_VERY_HIGH_THRESHOLD_internal: u32, // offset=4100
    pub __CFG_DP_BUS_BANDWIDTH_MID_HIGH_THRESHOLD_internal: u32, // offset=4104
    pub __CFG_DP_BUS_BANDWIDTH_DBS_THRESHOLD_internal: u32, // offset=4108
    pub __CFG_DP_BUS_BANDWIDTH_HIGH_THRESHOLD_internal: u32, // offset=4112
    pub __CFG_DP_BUS_BANDWIDTH_MEDIUM_THRESHOLD_internal: u32, // offset=4116
    pub __CFG_DP_BUS_BANDWIDTH_LOW_THRESHOLD_internal: u32, // offset=4120
    pub __CFG_DP_BUS_BANDWIDTH_COMPUTE_INTERVAL_internal: u32, // offset=4124
    pub __CFG_DP_ENABLE_TCP_LIMIT_OUTPUT_internal: bool, // offset=4128
    _pad_16: [u8; 3],
    pub __CFG_DP_ENABLE_TCP_ADV_WIN_SCALE_internal: u32, // offset=4132
    pub __CFG_DP_ENABLE_TCP_DELACK_internal: bool, // offset=4136
    _pad_17: [u8; 3],
    pub __CFG_DP_TCP_DELACK_THRESHOLD_HIGH_internal: u32, // offset=4140
    pub __CFG_DP_TCP_DELACK_THRESHOLD_LOW_internal: u32, // offset=4144
    pub __CFG_DP_TCP_DELACK_TIMER_COUNT_internal: u32, // offset=4148
    pub __CFG_DP_TCP_TX_HIGH_TPUT_THRESHOLD_internal: u32, // offset=4152
    pub __CFG_DP_BUS_LOW_BW_CNT_THRESHOLD_internal: u32, // offset=4156
    pub __CFG_DP_BUS_HANDLE_LATENCY_CRITICAL_CLIENTS_internal: bool, // offset=4160
    _pad_18: [u8; 3],
    pub __CFG_DP_ENABLE_NUD_TRACKING_internal: u32, // offset=4164
    pub __CFG_DP_RX_FISA_ENABLE_internal: bool, // offset=4168
    pub __CFG_DP_RX_FISA_LRU_DEL_ENABLE_internal: bool, // offset=4169
    pub __CFG_DP_DIRECT_LINK_ENABLE_internal: bool, // offset=4170
    pub __CFG_DP_ENABLE_LOAD_BALANCE_internal: bool, // offset=4171
    pub __CFG_DP_ENABLE_FLOW_BALANCE_internal: bool, // offset=4172
    pub __CFG_DP_STC_ENABLE_internal: bool, // offset=4173
    pub __CFG_DP_DYNAMIC_RESOURCE_MGMT_ENABLE_internal: bool, // offset=4174
    _pad_19: [u8; 1],
    pub __CFG_DP_IPA_DEBUG_ENABLE_internal: u32, // offset=4176
    pub __CFG_DP_IRQ_AFFINITY_MASK_internal: u32, // offset=4180
    pub __CFG_DP_FLOW_STEERING_ENABLED_internal: bool, // offset=4184
    _pad_20: [u8; 5923],
    pub __CFG_ENABLE_TWT_internal: bool, // offset=10108
    pub __CFG_TWT_REQUESTOR_internal: bool, // offset=10109
    pub __CFG_TWT_RESPONDER_internal: bool, // offset=10110
    _pad_21: [u8; 1],
    pub __CFG_TWT_CONGESTION_TIMEOUT_internal: u32, // offset=10112
    pub __CFG_BCAST_TWT_REQ_RESP_internal: u32, // offset=10116
    pub __CFG_ENABLE_TWT_24GHZ_internal: bool, // offset=10120
    _pad_22: [u8; 1],
    pub __CFG_TWT_ENABLE_IN_11N_internal: bool, // offset=10122
    _pad_23: [u8; 1],
    pub __CFG_RTWT_REQ_RESP_internal: u32, // offset=10124
    _pad_24: [u8; 208],
    pub __CFG_NAN_ENABLE_internal: bool, // offset=10336
    pub __CFG_DISABLE_6G_NAN_internal: bool, // offset=10337
    _pad_25: [u8; 2],
    pub __CFG_NDP_KEEP_ALIVE_PERIOD_internal: u32, // offset=10340
    pub __CFG_SUPPORT_MP0_DISCOVERY_internal: bool, // offset=10344
    pub __CFG_NAN_DATAPATH_ENABLE_internal: bool, // offset=10345
    pub __CFG_NAN_RANDOMIZE_NDI_MAC_internal: bool, // offset=10346
    _pad_26: [u8; 1],
    pub __CFG_NAN_NDP_INACTIVITY_TIMEOUT_internal: u32, // offset=10348
    pub __CFG_NAN_SEPARATE_IFACE_SUPP_internal: bool, // offset=10352
    _pad_27: [u8; 3],
    pub __CFG_NDP_MAX_SESSIONS_internal: u32, // offset=10356
    pub __CFG_NDI_MAX_SUPPORT_internal: u32, // offset=10360
    pub __CFG_NAN_FEATURE_CONFIG_internal: u32, // offset=10364
    pub __CFG_NAN_ENABLE_EHT_CAP_internal: bool, // offset=10368
    _pad_28: [u8; 3],
    pub __CFG_NAN_CONFIG_internal: u32, // offset=10372
    _pad_29: [u8; 20436],
}
unsafe impl Sync for cfg_values {}
const _: [(); 30812] = [(); core::mem::size_of::<cfg_values>()];
const _: [(); 4] = [(); core::mem::align_of::<cfg_values>()];
const _: [(); 410] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TSO_internal)];
const _: [(); 411] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_LRO_internal)];
const _: [(); 416] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_GRO_internal)];
const _: [(); 429] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TCP_UDP_CKSUM_OFFLOAD_internal)];
const _: [(); 430] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_NAN_TCP_UDP_CKSUM_OFFLOAD_internal)];
const _: [(); 431] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_P2P_TCP_UDP_CKSUM_OFFLOAD_internal)];
const _: [(); 560] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TX_FLOW_START_QUEUE_OFFSET_internal)];
const _: [(); 564] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TX_FLOW_STOP_QUEUE_TH_internal)];
const _: [(); 772] = [(); core::mem::offset_of!(cfg_values, __CFG_CE_STATUS_RING_TIMER_THRESHOLD_internal)];
const _: [(); 776] = [(); core::mem::offset_of!(cfg_values, __CFG_CE_STATUS_RING_BATCH_COUNT_THRESHOLD_internal)];
const _: [(); 780] = [(); core::mem::offset_of!(cfg_values, __CFG_DISABLE_WAKE_IRQ_internal)];
const _: [(); 781] = [(); core::mem::offset_of!(cfg_values, __CFG_IRQ_AFFINE_AUDIO_USE_CASE_internal)];
const _: [(); 784] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_ENABLE_internal)];
const _: [(); 788] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_DEBUG_internal)];
const _: [(); 792] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_COCH_INTFR_THRESHOLD_internal)];
const _: [(); 796] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_TRANSPORT_SWITCH_RJT_TH_CU_internal)];
const _: [(); 800] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_TX_ERR_THRESHOLD_internal)];
const _: [(); 804] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_PHY_ERR_PENALTY_internal)];
const _: [(); 808] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_PHY_ERR_THRESHOLD_internal)];
const _: [(); 812] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_USER_MAX_CU_internal)];
const _: [(); 816] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_RADAR_ERR_THRESHOLD_internal)];
const _: [(); 820] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_INTFR_DETECTION_THRESHOLD_internal)];
const _: [(); 824] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_INTFR_DETECTION_WINDOW_internal)];
const _: [(); 828] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_DISABLE_THRESHOLD_PER_5MINS_internal)];
const _: [(); 832] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_RESTART_DELAY_internal)];
const _: [(); 836] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_DISABLE_ALGORITHM_internal)];
const _: [(); 840] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_ENABLE_PER_MODE_internal)];
const _: [(); 844] = [(); core::mem::offset_of!(cfg_values, __CFG_DCS_INTFR_DETECTION_THRESHOLD_PER_MODE_internal)];
const _: [(); 1122] = [(); core::mem::offset_of!(cfg_values, __CHIPSET_STATS_ENABLE_internal)];
const _: [(); 1123] = [(); core::mem::offset_of!(cfg_values, __CHIPSET_STATS_DEBUG_LOGGING_ENABLE_internal)];
const _: [(); 1124] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_BCN_RSSI_HISTORY_REPORT_internal)];
const _: [(); 3969] = [(); core::mem::offset_of!(cfg_values, __CFG_SAP_STA_NDP_CONCURRENCY_internal)];
const _: [(); 3971] = [(); core::mem::offset_of!(cfg_values, __CFG_STA_P2P_NDP_CONCURRENCY_internal)];
const _: [(); 3972] = [(); core::mem::offset_of!(cfg_values, __CFG_PREFER_NAN_CHAN_FOR_P2P_internal)];
const _: [(); 3976] = [(); core::mem::offset_of!(cfg_values, __CFG_CHIPSET_STATS_PUSH_RBS_DELAY_VAL_MS_internal)];
const _: [(); 4004] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_RX_THREAD_CPU_MASK_internal)];
const _: [(); 4008] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_RX_THREAD_UL_CPU_MASK_internal)];
const _: [(); 4012] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_RPS_RX_QUEUE_CPU_MAP_LIST_internal)];
const _: [(); 4043] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TX_ORPHAN_ENABLE_internal)];
const _: [(); 4044] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_RX_MODE_internal)];
const _: [(); 4048] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TX_COMP_LOOP_PKT_LIMIT_internal)];
const _: [(); 4052] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_RX_REAP_LOOP_PKT_LIMIT_internal)];
const _: [(); 4056] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_RX_HP_OOS_UPDATE_LIMIT_internal)];
const _: [(); 4060] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_RX_SOFTIRQ_MAX_YIELD_TIME_NS_internal)];
const _: [(); 4072] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_ENABLE_TCP_PARAM_UPDATE_internal)];
const _: [(); 4073] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_FILTER_MULTICAST_REPLAY_internal)];
const _: [(); 4076] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_RX_WAKELOCK_TIMEOUT_internal)];
const _: [(); 4080] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_NUM_DP_RX_THREADS_internal)];
const _: [(); 4084] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_ICMP_REQ_TO_FW_MARK_INTERVAL_internal)];
const _: [(); 4089] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_APPLY_MEM_PROFILE_internal)];
const _: [(); 4090] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_WLM_RX_AGGR_CTRL_internal)];
const _: [(); 4092] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_BUS_BANDWIDTH_SUPER_HIGH_THRESHOLD_internal)];
const _: [(); 4096] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_BUS_BANDWIDTH_ULTRA_HIGH_THRESHOLD_internal)];
const _: [(); 4100] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_BUS_BANDWIDTH_VERY_HIGH_THRESHOLD_internal)];
const _: [(); 4104] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_BUS_BANDWIDTH_MID_HIGH_THRESHOLD_internal)];
const _: [(); 4108] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_BUS_BANDWIDTH_DBS_THRESHOLD_internal)];
const _: [(); 4112] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_BUS_BANDWIDTH_HIGH_THRESHOLD_internal)];
const _: [(); 4116] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_BUS_BANDWIDTH_MEDIUM_THRESHOLD_internal)];
const _: [(); 4120] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_BUS_BANDWIDTH_LOW_THRESHOLD_internal)];
const _: [(); 4124] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_BUS_BANDWIDTH_COMPUTE_INTERVAL_internal)];
const _: [(); 4128] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_ENABLE_TCP_LIMIT_OUTPUT_internal)];
const _: [(); 4132] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_ENABLE_TCP_ADV_WIN_SCALE_internal)];
const _: [(); 4136] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_ENABLE_TCP_DELACK_internal)];
const _: [(); 4140] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TCP_DELACK_THRESHOLD_HIGH_internal)];
const _: [(); 4144] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TCP_DELACK_THRESHOLD_LOW_internal)];
const _: [(); 4148] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TCP_DELACK_TIMER_COUNT_internal)];
const _: [(); 4152] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TCP_TX_HIGH_TPUT_THRESHOLD_internal)];
const _: [(); 4156] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_BUS_LOW_BW_CNT_THRESHOLD_internal)];
const _: [(); 4160] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_BUS_HANDLE_LATENCY_CRITICAL_CLIENTS_internal)];
const _: [(); 4164] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_ENABLE_NUD_TRACKING_internal)];
const _: [(); 4168] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_RX_FISA_ENABLE_internal)];
const _: [(); 4169] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_RX_FISA_LRU_DEL_ENABLE_internal)];
const _: [(); 4170] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_DIRECT_LINK_ENABLE_internal)];
const _: [(); 4171] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_ENABLE_LOAD_BALANCE_internal)];
const _: [(); 4172] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_ENABLE_FLOW_BALANCE_internal)];
const _: [(); 4173] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_STC_ENABLE_internal)];
const _: [(); 4174] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_DYNAMIC_RESOURCE_MGMT_ENABLE_internal)];
const _: [(); 4176] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_IPA_DEBUG_ENABLE_internal)];
const _: [(); 4180] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_IRQ_AFFINITY_MASK_internal)];
const _: [(); 4184] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_FLOW_STEERING_ENABLED_internal)];
const _: [(); 10108] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_TWT_internal)];
const _: [(); 10109] = [(); core::mem::offset_of!(cfg_values, __CFG_TWT_REQUESTOR_internal)];
const _: [(); 10110] = [(); core::mem::offset_of!(cfg_values, __CFG_TWT_RESPONDER_internal)];
const _: [(); 10112] = [(); core::mem::offset_of!(cfg_values, __CFG_TWT_CONGESTION_TIMEOUT_internal)];
const _: [(); 10116] = [(); core::mem::offset_of!(cfg_values, __CFG_BCAST_TWT_REQ_RESP_internal)];
const _: [(); 10120] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_TWT_24GHZ_internal)];
const _: [(); 10122] = [(); core::mem::offset_of!(cfg_values, __CFG_TWT_ENABLE_IN_11N_internal)];
const _: [(); 10124] = [(); core::mem::offset_of!(cfg_values, __CFG_RTWT_REQ_RESP_internal)];
const _: [(); 10336] = [(); core::mem::offset_of!(cfg_values, __CFG_NAN_ENABLE_internal)];
const _: [(); 10337] = [(); core::mem::offset_of!(cfg_values, __CFG_DISABLE_6G_NAN_internal)];
const _: [(); 10340] = [(); core::mem::offset_of!(cfg_values, __CFG_NDP_KEEP_ALIVE_PERIOD_internal)];
const _: [(); 10344] = [(); core::mem::offset_of!(cfg_values, __CFG_SUPPORT_MP0_DISCOVERY_internal)];
const _: [(); 10345] = [(); core::mem::offset_of!(cfg_values, __CFG_NAN_DATAPATH_ENABLE_internal)];
const _: [(); 10346] = [(); core::mem::offset_of!(cfg_values, __CFG_NAN_RANDOMIZE_NDI_MAC_internal)];
const _: [(); 10348] = [(); core::mem::offset_of!(cfg_values, __CFG_NAN_NDP_INACTIVITY_TIMEOUT_internal)];
const _: [(); 10352] = [(); core::mem::offset_of!(cfg_values, __CFG_NAN_SEPARATE_IFACE_SUPP_internal)];
const _: [(); 10356] = [(); core::mem::offset_of!(cfg_values, __CFG_NDP_MAX_SESSIONS_internal)];
const _: [(); 10360] = [(); core::mem::offset_of!(cfg_values, __CFG_NDI_MAX_SUPPORT_internal)];
const _: [(); 10364] = [(); core::mem::offset_of!(cfg_values, __CFG_NAN_FEATURE_CONFIG_internal)];
const _: [(); 10368] = [(); core::mem::offset_of!(cfg_values, __CFG_NAN_ENABLE_EHT_CAP_internal)];
const _: [(); 10372] = [(); core::mem::offset_of!(cfg_values, __CFG_NAN_CONFIG_internal)];

// kernel-abi | clang sizeof=3 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct chain_rssi_event {
    pub vdev_id: u8, // offset=0
    pub chain_rssi: [i8; 2], // offset=1
}
unsafe impl Sync for chain_rssi_event {}
const _: [(); 3] = [(); core::mem::size_of::<chain_rssi_event>()];
const _: [(); 1] = [(); core::mem::align_of::<chain_rssi_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(chain_rssi_event, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(chain_rssi_event, chain_rssi)];

// kernel-abi | clang sizeof=124 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct channel_status {
    pub channel_freq: u32, // offset=0
    _pad_0: [u8; 4],
    pub rx_clear_count: u32, // offset=8
    pub cycle_count: u32, // offset=12
    _pad_1: [u8; 8],
    pub rx_frame_count: u32, // offset=24
    pub bss_rx_cycle_count: u32, // offset=28
    _pad_2: [u8; 4],
    pub tx_frame_count: u32, // offset=36
    _pad_3: [u8; 4],
    pub channel_id: u32, // offset=44
    pub cmd_flags: u32, // offset=48
    pub subband_info: wide_band_scan_chan_info, // offset=52
}
unsafe impl Sync for channel_status {}
const _: [(); 124] = [(); core::mem::size_of::<channel_status>()];
const _: [(); 4] = [(); core::mem::align_of::<channel_status>()];
const _: [(); 0] = [(); core::mem::offset_of!(channel_status, channel_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(channel_status, rx_clear_count)];
const _: [(); 12] = [(); core::mem::offset_of!(channel_status, cycle_count)];
const _: [(); 24] = [(); core::mem::offset_of!(channel_status, rx_frame_count)];
const _: [(); 28] = [(); core::mem::offset_of!(channel_status, bss_rx_cycle_count)];
const _: [(); 36] = [(); core::mem::offset_of!(channel_status, tx_frame_count)];
const _: [(); 44] = [(); core::mem::offset_of!(channel_status, channel_id)];
const _: [(); 48] = [(); core::mem::offset_of!(channel_status, cmd_flags)];
const _: [(); 52] = [(); core::mem::offset_of!(channel_status, subband_info)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct chipset_stats {
    pub cstat_free_list: [qdf_list_s; 2], // offset=0
    pub cstat_filled_list: [qdf_list_s; 2], // offset=48
    pub cstats_lock: [qdf_spinlock; 2], // offset=96
    pub ccur_node: [*mut cstats_node; 2], // offset=128
    pub cstat_drop_cnt: [u32; 2], // offset=144
    pub chipset_stats_push_rbs_delay_val_ms: u64, // offset=152
    pub chipset_stats_push_rbs_delay_interval: u64, // offset=160
    pub cstats_no_flush: [bool; 2], // offset=168
    _pad_0: [u8; 6],
    pub ops: cstats_tx_rx_ops, // offset=176
    pub is_cstats_ini_enabled: bool, // offset=184
    pub is_cp_stats_debug_logging_enable: bool, // offset=185
    _pad_1: [u8; 6],
}
unsafe impl Sync for chipset_stats {}
const _: [(); 192] = [(); core::mem::size_of::<chipset_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<chipset_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(chipset_stats, cstat_free_list)];
const _: [(); 48] = [(); core::mem::offset_of!(chipset_stats, cstat_filled_list)];
const _: [(); 96] = [(); core::mem::offset_of!(chipset_stats, cstats_lock)];
const _: [(); 128] = [(); core::mem::offset_of!(chipset_stats, ccur_node)];
const _: [(); 144] = [(); core::mem::offset_of!(chipset_stats, cstat_drop_cnt)];
const _: [(); 152] = [(); core::mem::offset_of!(chipset_stats, chipset_stats_push_rbs_delay_val_ms)];
const _: [(); 160] = [(); core::mem::offset_of!(chipset_stats, chipset_stats_push_rbs_delay_interval)];
const _: [(); 168] = [(); core::mem::offset_of!(chipset_stats, cstats_no_flush)];
const _: [(); 176] = [(); core::mem::offset_of!(chipset_stats, ops)];
const _: [(); 184] = [(); core::mem::offset_of!(chipset_stats, is_cstats_ini_enabled)];
const _: [(); 185] = [(); core::mem::offset_of!(chipset_stats, is_cp_stats_debug_logging_enable)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coap_buf_info {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub req_id: u32, // offset=4
    pub more_info: bool, // offset=8
    _pad_1: [u8; 7],
    pub info_list: qdf_list_s, // offset=16
}
unsafe impl Sync for coap_buf_info {}
const _: [(); 40] = [(); core::mem::size_of::<coap_buf_info>()];
const _: [(); 8] = [(); core::mem::align_of::<coap_buf_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(coap_buf_info, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(coap_buf_info, req_id)];
const _: [(); 8] = [(); core::mem::offset_of!(coap_buf_info, more_info)];
const _: [(); 16] = [(); core::mem::offset_of!(coap_buf_info, info_list)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coap_buf_node {
    pub node: list_head, // offset=0
    pub tsf: u64, // offset=16
    pub src_ip: u32, // offset=24
    pub len: u32, // offset=28
    pub payload: *mut u8, // offset=32
}
unsafe impl Sync for coap_buf_node {}
const _: [(); 40] = [(); core::mem::size_of::<coap_buf_node>()];
const _: [(); 8] = [(); core::mem::align_of::<coap_buf_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(coap_buf_node, node)];
const _: [(); 16] = [(); core::mem::offset_of!(coap_buf_node, tsf)];
const _: [(); 24] = [(); core::mem::offset_of!(coap_buf_node, src_ip)];
const _: [(); 28] = [(); core::mem::offset_of!(coap_buf_node, len)];
const _: [(); 32] = [(); core::mem::offset_of!(coap_buf_node, payload)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coap_offload_periodic_tx_param {
    pub vdev_id: u32, // offset=0
    pub pattern_id: u32, // offset=4
    pub src_ip_v4: u32, // offset=8
    pub src_udp_port: u16, // offset=12
    _pad_0: [u8; 2],
    pub dest_ip_v4: u32, // offset=16
    pub dest_ip_v4_is_bc: bool, // offset=20
    _pad_1: [u8; 1],
    pub dest_udp_port: u16, // offset=22
    pub timeout: u32, // offset=24
    pub coapmsg_len: u32, // offset=28
    pub coapmsg: *mut u8, // offset=32
}
unsafe impl Sync for coap_offload_periodic_tx_param {}
const _: [(); 40] = [(); core::mem::size_of::<coap_offload_periodic_tx_param>()];
const _: [(); 8] = [(); core::mem::align_of::<coap_offload_periodic_tx_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(coap_offload_periodic_tx_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(coap_offload_periodic_tx_param, pattern_id)];
const _: [(); 8] = [(); core::mem::offset_of!(coap_offload_periodic_tx_param, src_ip_v4)];
const _: [(); 12] = [(); core::mem::offset_of!(coap_offload_periodic_tx_param, src_udp_port)];
const _: [(); 16] = [(); core::mem::offset_of!(coap_offload_periodic_tx_param, dest_ip_v4)];
const _: [(); 20] = [(); core::mem::offset_of!(coap_offload_periodic_tx_param, dest_ip_v4_is_bc)];
const _: [(); 22] = [(); core::mem::offset_of!(coap_offload_periodic_tx_param, dest_udp_port)];
const _: [(); 24] = [(); core::mem::offset_of!(coap_offload_periodic_tx_param, timeout)];
const _: [(); 28] = [(); core::mem::offset_of!(coap_offload_periodic_tx_param, coapmsg_len)];
const _: [(); 32] = [(); core::mem::offset_of!(coap_offload_periodic_tx_param, coapmsg)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coap_offload_reply_param {
    pub vdev_id: u32, // offset=0
    pub pattern_id: u32, // offset=4
    pub cache_timeout: u32, // offset=8
    pub src_ip_v4: u32, // offset=12
    pub src_udp_port: u16, // offset=16
    _pad_0: [u8; 2],
    pub dest_ip_v4: u32, // offset=20
    pub dest_ip_v4_is_bc: bool, // offset=24
    _pad_1: [u8; 1],
    pub dest_udp_port: u16, // offset=26
    pub verify_offset: u32, // offset=28
    pub verify_len: u32, // offset=32
    _pad_2: [u8; 4],
    pub verify: *mut u8, // offset=40
    pub coapmsg_len: u32, // offset=48
    _pad_3: [u8; 4],
    pub coapmsg: *mut u8, // offset=56
}
unsafe impl Sync for coap_offload_reply_param {}
const _: [(); 64] = [(); core::mem::size_of::<coap_offload_reply_param>()];
const _: [(); 8] = [(); core::mem::align_of::<coap_offload_reply_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(coap_offload_reply_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(coap_offload_reply_param, pattern_id)];
const _: [(); 8] = [(); core::mem::offset_of!(coap_offload_reply_param, cache_timeout)];
const _: [(); 12] = [(); core::mem::offset_of!(coap_offload_reply_param, src_ip_v4)];
const _: [(); 16] = [(); core::mem::offset_of!(coap_offload_reply_param, src_udp_port)];
const _: [(); 20] = [(); core::mem::offset_of!(coap_offload_reply_param, dest_ip_v4)];
const _: [(); 24] = [(); core::mem::offset_of!(coap_offload_reply_param, dest_ip_v4_is_bc)];
const _: [(); 26] = [(); core::mem::offset_of!(coap_offload_reply_param, dest_udp_port)];
const _: [(); 28] = [(); core::mem::offset_of!(coap_offload_reply_param, verify_offset)];
const _: [(); 32] = [(); core::mem::offset_of!(coap_offload_reply_param, verify_len)];
const _: [(); 40] = [(); core::mem::offset_of!(coap_offload_reply_param, verify)];
const _: [(); 48] = [(); core::mem::offset_of!(coap_offload_reply_param, coapmsg_len)];
const _: [(); 56] = [(); core::mem::offset_of!(coap_offload_reply_param, coapmsg)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coex_config_item {
    pub config_type: u32, // offset=0
    pub config_arg1: u32, // offset=4
    pub config_arg2: u32, // offset=8
    pub config_arg3: u32, // offset=12
    pub config_arg4: u32, // offset=16
    pub config_arg5: u32, // offset=20
    pub config_arg6: u32, // offset=24
}
unsafe impl Sync for coex_config_item {}
const _: [(); 28] = [(); core::mem::size_of::<coex_config_item>()];
const _: [(); 4] = [(); core::mem::align_of::<coex_config_item>()];
const _: [(); 0] = [(); core::mem::offset_of!(coex_config_item, config_type)];
const _: [(); 4] = [(); core::mem::offset_of!(coex_config_item, config_arg1)];
const _: [(); 8] = [(); core::mem::offset_of!(coex_config_item, config_arg2)];
const _: [(); 12] = [(); core::mem::offset_of!(coex_config_item, config_arg3)];
const _: [(); 16] = [(); core::mem::offset_of!(coex_config_item, config_arg4)];
const _: [(); 20] = [(); core::mem::offset_of!(coex_config_item, config_arg5)];
const _: [(); 24] = [(); core::mem::offset_of!(coex_config_item, config_arg6)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coex_config_params {
    pub vdev_id: u32, // offset=0
    pub config_type: u32, // offset=4
    pub config_arg1: u32, // offset=8
    pub config_arg2: u32, // offset=12
    pub config_arg3: u32, // offset=16
    pub config_arg4: u32, // offset=20
    pub config_arg5: u32, // offset=24
    pub config_arg6: u32, // offset=28
}
unsafe impl Sync for coex_config_params {}
const _: [(); 32] = [(); core::mem::size_of::<coex_config_params>()];
const _: [(); 4] = [(); core::mem::align_of::<coex_config_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(coex_config_params, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(coex_config_params, config_type)];
const _: [(); 8] = [(); core::mem::offset_of!(coex_config_params, config_arg1)];
const _: [(); 12] = [(); core::mem::offset_of!(coex_config_params, config_arg2)];
const _: [(); 16] = [(); core::mem::offset_of!(coex_config_params, config_arg3)];
const _: [(); 20] = [(); core::mem::offset_of!(coex_config_params, config_arg4)];
const _: [(); 24] = [(); core::mem::offset_of!(coex_config_params, config_arg5)];
const _: [(); 28] = [(); core::mem::offset_of!(coex_config_params, config_arg6)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coex_dbam_config_params {
    pub vdev_id: u32, // offset=0
    pub dbam_mode: u32, // offset=4
}
unsafe impl Sync for coex_dbam_config_params {}
const _: [(); 8] = [(); core::mem::size_of::<coex_dbam_config_params>()];
const _: [(); 4] = [(); core::mem::align_of::<coex_dbam_config_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(coex_dbam_config_params, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(coex_dbam_config_params, dbam_mode)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coex_dbam_config_resp {
    pub dbam_resp: u32, // offset=0
}
unsafe impl Sync for coex_dbam_config_resp {}
const _: [(); 4] = [(); core::mem::size_of::<coex_dbam_config_resp>()];
const _: [(); 4] = [(); core::mem::align_of::<coex_dbam_config_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(coex_dbam_config_resp, dbam_resp)];

// kernel-abi | clang sizeof=904 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coex_multi_config {
    pub vdev_id: u32, // offset=0
    pub num_configs: u32, // offset=4
    pub cfg_items: [coex_config_item; 32], // offset=8
}
unsafe impl Sync for coex_multi_config {}
const _: [(); 904] = [(); core::mem::size_of::<coex_multi_config>()];
const _: [(); 4] = [(); core::mem::align_of::<coex_multi_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(coex_multi_config, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(coex_multi_config, num_configs)];
const _: [(); 8] = [(); core::mem::offset_of!(coex_multi_config, cfg_items)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct coex_psoc_obj {
    pub btc_chain_mode: u32, // offset=0
    _pad_0: [u8; 4],
    pub coex_config_updated: [Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> u32>; 1], // offset=8
    pub cb: wlan_coex_callback, // offset=16
}
unsafe impl Sync for coex_psoc_obj {}
const _: [(); 32] = [(); core::mem::size_of::<coex_psoc_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<coex_psoc_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(coex_psoc_obj, btc_chain_mode)];
const _: [(); 8] = [(); core::mem::offset_of!(coex_psoc_obj, coex_config_updated)];
const _: [(); 16] = [(); core::mem::offset_of!(coex_psoc_obj, cb)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct congestion_stats_event {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub congestion: u32, // offset=4
}
unsafe impl Sync for congestion_stats_event {}
const _: [(); 8] = [(); core::mem::size_of::<congestion_stats_event>()];
const _: [(); 4] = [(); core::mem::align_of::<congestion_stats_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(congestion_stats_event, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(congestion_stats_event, congestion)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct consecutive_bmiss_stats {
    pub num_of_bmiss_sequences: u32, // offset=0
    pub num_bitmask_wraparound: u32, // offset=4
    pub num_bcn_hist_lost: u32, // offset=8
}
unsafe impl Sync for consecutive_bmiss_stats {}
const _: [(); 12] = [(); core::mem::size_of::<consecutive_bmiss_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<consecutive_bmiss_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(consecutive_bmiss_stats, num_of_bmiss_sequences)];
const _: [(); 4] = [(); core::mem::offset_of!(consecutive_bmiss_stats, num_bitmask_wraparound)];
const _: [(); 8] = [(); core::mem::offset_of!(consecutive_bmiss_stats, num_bcn_hist_lost)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct cp_sta_stats {
    _pad_0: [u8; 36],
}
unsafe impl Sync for cp_sta_stats {}
const _: [(); 36] = [(); core::mem::size_of::<cp_sta_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<cp_sta_stats>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cp_stats_cfg_params {
    pub chipset_stats_enable: bool, // offset=0
    pub is_cp_stats_logging_enabled: bool, // offset=1
    _pad_0: [u8; 6],
    pub chipset_stats_push_rbs_delay_val_ms: u64, // offset=8
    pub chipset_stats_push_rbs_delay_interval: u64, // offset=16
    pub bcn_rssi_history_report_enable: bool, // offset=24
    _pad_1: [u8; 7],
}
unsafe impl Sync for cp_stats_cfg_params {}
const _: [(); 32] = [(); core::mem::size_of::<cp_stats_cfg_params>()];
const _: [(); 8] = [(); core::mem::align_of::<cp_stats_cfg_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cp_stats_cfg_params, chipset_stats_enable)];
const _: [(); 1] = [(); core::mem::offset_of!(cp_stats_cfg_params, is_cp_stats_logging_enabled)];
const _: [(); 8] = [(); core::mem::offset_of!(cp_stats_cfg_params, chipset_stats_push_rbs_delay_val_ms)];
const _: [(); 16] = [(); core::mem::offset_of!(cp_stats_cfg_params, chipset_stats_push_rbs_delay_interval)];
const _: [(); 24] = [(); core::mem::offset_of!(cp_stats_cfg_params, bcn_rssi_history_report_enable)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cp_stats_context {
    pub csc_lock: qdf_spinlock, // offset=0
    pub psoc_obj: *mut wlan_objmgr_psoc, // offset=16
    pub psoc_cs: *mut psoc_cp_stats, // offset=24
    pub host_params: cp_stats_cfg_params, // offset=32
    pub cp_stats_ctx_init: Option<unsafe extern "C" fn(*mut cp_stats_context) -> u32>, // offset=64
    pub cp_stats_ctx_deinit: Option<unsafe extern "C" fn(*mut cp_stats_context) -> u32>, // offset=72
    pub cp_stats_psoc_obj_init: Option<unsafe extern "C" fn(*mut psoc_cp_stats) -> u32>, // offset=80
    pub cp_stats_psoc_obj_deinit: Option<unsafe extern "C" fn(*mut psoc_cp_stats) -> u32>, // offset=88
    pub cp_stats_pdev_obj_init: Option<unsafe extern "C" fn(*mut pdev_cp_stats) -> u32>, // offset=96
    pub cp_stats_pdev_obj_deinit: Option<unsafe extern "C" fn(*mut pdev_cp_stats) -> u32>, // offset=104
    pub cp_stats_vdev_obj_init: Option<unsafe extern "C" fn(*mut vdev_cp_stats) -> u32>, // offset=112
    pub cp_stats_vdev_obj_deinit: Option<unsafe extern "C" fn(*mut vdev_cp_stats) -> u32>, // offset=120
    pub cp_stats_peer_obj_init: Option<unsafe extern "C" fn(*mut peer_cp_stats) -> u32>, // offset=128
    pub cp_stats_peer_obj_deinit: Option<unsafe extern "C" fn(*mut peer_cp_stats) -> u32>, // offset=136
    pub cp_stats_comp_obj_config: Option<unsafe extern "C" fn(u32, u32, u32, *mut core::ffi::c_void, *mut core::ffi::c_void) -> u32>, // offset=144
    pub cp_stats_open: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=152
    pub cp_stats_close: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=160
    pub cp_stats_enable: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=168
    pub cp_stats_disable: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=176
}
unsafe impl Sync for cp_stats_context {}
const _: [(); 184] = [(); core::mem::size_of::<cp_stats_context>()];
const _: [(); 8] = [(); core::mem::align_of::<cp_stats_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(cp_stats_context, csc_lock)];
const _: [(); 16] = [(); core::mem::offset_of!(cp_stats_context, psoc_obj)];
const _: [(); 24] = [(); core::mem::offset_of!(cp_stats_context, psoc_cs)];
const _: [(); 32] = [(); core::mem::offset_of!(cp_stats_context, host_params)];
const _: [(); 64] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_ctx_init)];
const _: [(); 72] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_ctx_deinit)];
const _: [(); 80] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_psoc_obj_init)];
const _: [(); 88] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_psoc_obj_deinit)];
const _: [(); 96] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_pdev_obj_init)];
const _: [(); 104] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_pdev_obj_deinit)];
const _: [(); 112] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_vdev_obj_init)];
const _: [(); 120] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_vdev_obj_deinit)];
const _: [(); 128] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_peer_obj_init)];
const _: [(); 136] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_peer_obj_deinit)];
const _: [(); 144] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_comp_obj_config)];
const _: [(); 152] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_open)];
const _: [(); 160] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_close)];
const _: [(); 168] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_enable)];
const _: [(); 176] = [(); core::mem::offset_of!(cp_stats_context, cp_stats_disable)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpu_irq_load {
    pub irq_time_prev: u64, // offset=0
    pub wlan_irq_time_prev: u64, // offset=8
    pub wlan_ksoftirqd_time_prev: u64, // offset=16
    pub last_avg_calc_time: u64, // offset=24
    pub cpu_id: u32, // offset=32
    pub total_cpu_avg_load: u8, // offset=36
    pub wlan_avg_load: u8, // offset=37
    _pad_0: [u8; 2],
}
unsafe impl Sync for cpu_irq_load {}
const _: [(); 40] = [(); core::mem::size_of::<cpu_irq_load>()];
const _: [(); 8] = [(); core::mem::align_of::<cpu_irq_load>()];
const _: [(); 0] = [(); core::mem::offset_of!(cpu_irq_load, irq_time_prev)];
const _: [(); 8] = [(); core::mem::offset_of!(cpu_irq_load, wlan_irq_time_prev)];
const _: [(); 16] = [(); core::mem::offset_of!(cpu_irq_load, wlan_ksoftirqd_time_prev)];
const _: [(); 24] = [(); core::mem::offset_of!(cpu_irq_load, last_avg_calc_time)];
const _: [(); 32] = [(); core::mem::offset_of!(cpu_irq_load, cpu_id)];
const _: [(); 36] = [(); core::mem::offset_of!(cpu_irq_load, total_cpu_avg_load)];
const _: [(); 37] = [(); core::mem::offset_of!(cpu_irq_load, wlan_avg_load)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpu_load {
    pub allowed_wtg: i32, // offset=0
    pub total_cpu_avg_load: u8, // offset=4
    pub wlan_avg_load: u8, // offset=5
    pub cpu_id: u8, // offset=6
    _pad_0: [u8; 1],
}
unsafe impl Sync for cpu_load {}
const _: [(); 8] = [(); core::mem::size_of::<cpu_load>()];
const _: [(); 4] = [(); core::mem::align_of::<cpu_load>()];
const _: [(); 0] = [(); core::mem::offset_of!(cpu_load, allowed_wtg)];
const _: [(); 4] = [(); core::mem::offset_of!(cpu_load, total_cpu_avg_load)];
const _: [(); 5] = [(); core::mem::offset_of!(cpu_load, wlan_avg_load)];
const _: [(); 6] = [(); core::mem::offset_of!(cpu_load, cpu_id)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpu_topology {
    _pad_0: [u8; 4],
    pub core_id: i32, // offset=4
    _pad_1: [u8; 4],
    pub package_id: i32, // offset=12
    pub thread_sibling: cpumask, // offset=16
    pub core_sibling: cpumask, // offset=24
    _pad_2: [u8; 16],
}
unsafe impl Sync for cpu_topology {}
const _: [(); 48] = [(); core::mem::size_of::<cpu_topology>()];
const _: [(); 8] = [(); core::mem::align_of::<cpu_topology>()];
const _: [(); 4] = [(); core::mem::offset_of!(cpu_topology, core_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cpu_topology, package_id)];
const _: [(); 16] = [(); core::mem::offset_of!(cpu_topology, thread_sibling)];
const _: [(); 24] = [(); core::mem::offset_of!(cpu_topology, core_sibling)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpumask {
    pub bits: [u64; 1], // offset=0
}
unsafe impl Sync for cpumask {}
const _: [(); 8] = [(); core::mem::size_of::<cpumask>()];
const _: [(); 8] = [(); core::mem::align_of::<cpumask>()];
const _: [(); 0] = [(); core::mem::offset_of!(cpumask, bits)];

// kernel-abi | clang sizeof=22 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_cmn {
    pub hdr: cstats_hdr, // offset=0
    pub opmode: u8, // offset=4
    pub vdev_id: u8, // offset=5
    pub timestamp_us: u64, // offset=6
    pub time_tick: u64, // offset=14
}
unsafe impl Sync for cstats_cmn {}
const _: [(); 22] = [(); core::mem::size_of::<cstats_cmn>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_cmn>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_cmn, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(cstats_cmn, opmode)];
const _: [(); 5] = [(); core::mem::offset_of!(cstats_cmn, vdev_id)];
const _: [(); 6] = [(); core::mem::offset_of!(cstats_cmn, timestamp_us)];
const _: [(); 14] = [(); core::mem::offset_of!(cstats_cmn, time_tick)];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_hdr {
    pub evt_id: u16, // offset=0
    pub length: u16, // offset=2
}
unsafe impl Sync for cstats_hdr {}
const _: [(); 4] = [(); core::mem::size_of::<cstats_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_hdr, evt_id)];
const _: [(); 2] = [(); core::mem::offset_of!(cstats_hdr, length)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_disc_disable_req {
    pub cmn: cstats_cmn, // offset=0
    pub disable_2g_discovery: u8, // offset=22
    pub disable_5g_discovery: u8, // offset=23
}
unsafe impl Sync for cstats_nan_disc_disable_req {}
const _: [(); 24] = [(); core::mem::size_of::<cstats_nan_disc_disable_req>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_disc_disable_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_disc_disable_req, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_disc_disable_req, disable_2g_discovery)];
const _: [(); 23] = [(); core::mem::offset_of!(cstats_nan_disc_disable_req, disable_5g_discovery)];

// kernel-abi | clang sizeof=23 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_disc_disable_resp {
    pub cmn: cstats_cmn, // offset=0
    pub disc_state: u8, // offset=22
}
unsafe impl Sync for cstats_nan_disc_disable_resp {}
const _: [(); 23] = [(); core::mem::size_of::<cstats_nan_disc_disable_resp>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_disc_disable_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_disc_disable_resp, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_disc_disable_resp, disc_state)];

// kernel-abi | clang sizeof=31 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_disc_enable {
    pub cmn: cstats_cmn, // offset=0
    pub social_chan_2g_freq: u16, // offset=22
    pub social_chan_5g_freq: u16, // offset=24
    pub rtt_cap: u32, // offset=26
    pub disable_6g_nan: u8, // offset=30
}
unsafe impl Sync for cstats_nan_disc_enable {}
const _: [(); 31] = [(); core::mem::size_of::<cstats_nan_disc_enable>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_disc_enable>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_disc_enable, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_disc_enable, social_chan_2g_freq)];
const _: [(); 24] = [(); core::mem::offset_of!(cstats_nan_disc_enable, social_chan_5g_freq)];
const _: [(); 26] = [(); core::mem::offset_of!(cstats_nan_disc_enable, rtt_cap)];
const _: [(); 30] = [(); core::mem::offset_of!(cstats_nan_disc_enable, disable_6g_nan)];

// kernel-abi | clang sizeof=25 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_disc_enable_resp {
    pub cmn: cstats_cmn, // offset=0
    pub is_enable_success: u8, // offset=22
    pub mac_id: u8, // offset=23
    pub disc_state: u8, // offset=24
}
unsafe impl Sync for cstats_nan_disc_enable_resp {}
const _: [(); 25] = [(); core::mem::size_of::<cstats_nan_disc_enable_resp>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_disc_enable_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_disc_enable_resp, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_disc_enable_resp, is_enable_success)];
const _: [(); 23] = [(); core::mem::offset_of!(cstats_nan_disc_enable_resp, mac_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cstats_nan_disc_enable_resp, disc_state)];

// kernel-abi | clang sizeof=26 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_ndi_delete_resp {
    pub cmn: cstats_cmn, // offset=0
    pub transaction_id: u16, // offset=22
    pub status: u8, // offset=24
    pub reason: u8, // offset=25
}
unsafe impl Sync for cstats_nan_ndi_delete_resp {}
const _: [(); 26] = [(); core::mem::size_of::<cstats_nan_ndi_delete_resp>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_ndi_delete_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_ndi_delete_resp, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_ndi_delete_resp, transaction_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cstats_nan_ndi_delete_resp, status)];
const _: [(); 25] = [(); core::mem::offset_of!(cstats_nan_ndi_delete_resp, reason)];

// kernel-abi | clang sizeof=33 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_ndp_confirm_ind {
    pub cmn: cstats_cmn, // offset=0
    pub instance_id: u32, // offset=22
    pub reason_code: u16, // offset=26
    pub peer_addr: [u8; 4], // offset=28
    pub rsp_code: u8, // offset=32
}
unsafe impl Sync for cstats_nan_ndp_confirm_ind {}
const _: [(); 33] = [(); core::mem::size_of::<cstats_nan_ndp_confirm_ind>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_ndp_confirm_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_ndp_confirm_ind, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_ndp_confirm_ind, instance_id)];
const _: [(); 26] = [(); core::mem::offset_of!(cstats_nan_ndp_confirm_ind, reason_code)];
const _: [(); 28] = [(); core::mem::offset_of!(cstats_nan_ndp_confirm_ind, peer_addr)];
const _: [(); 32] = [(); core::mem::offset_of!(cstats_nan_ndp_confirm_ind, rsp_code)];

// kernel-abi | clang sizeof=25 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_ndp_end_req {
    pub cmn: cstats_cmn, // offset=0
    pub transaction_id: u16, // offset=22
    pub num_ndp_instances: u8, // offset=24
}
unsafe impl Sync for cstats_nan_ndp_end_req {}
const _: [(); 25] = [(); core::mem::size_of::<cstats_nan_ndp_end_req>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_ndp_end_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_ndp_end_req, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_ndp_end_req, transaction_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cstats_nan_ndp_end_req, num_ndp_instances)];

// kernel-abi | clang sizeof=26 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_ndp_end_resp {
    pub cmn: cstats_cmn, // offset=0
    pub status: u8, // offset=22
    pub reason: u8, // offset=23
    pub transaction_id: u16, // offset=24
}
unsafe impl Sync for cstats_nan_ndp_end_resp {}
const _: [(); 26] = [(); core::mem::size_of::<cstats_nan_ndp_end_resp>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_ndp_end_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_ndp_end_resp, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_ndp_end_resp, status)];
const _: [(); 23] = [(); core::mem::offset_of!(cstats_nan_ndp_end_resp, reason)];
const _: [(); 24] = [(); core::mem::offset_of!(cstats_nan_ndp_end_resp, transaction_id)];

// kernel-abi | clang sizeof=36 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_ndp_ind {
    pub cmn: cstats_cmn, // offset=0
    pub peer_mac: [u8; 4], // offset=22
    pub peer_discovery_mac_addr: [u8; 4], // offset=26
    pub ndp_instance_id: u16, // offset=30
    pub service_instance_id: u32, // offset=32
}
unsafe impl Sync for cstats_nan_ndp_ind {}
const _: [(); 36] = [(); core::mem::size_of::<cstats_nan_ndp_ind>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_ndp_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_ndp_ind, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_ndp_ind, peer_mac)];
const _: [(); 26] = [(); core::mem::offset_of!(cstats_nan_ndp_ind, peer_discovery_mac_addr)];
const _: [(); 30] = [(); core::mem::offset_of!(cstats_nan_ndp_ind, ndp_instance_id)];
const _: [(); 32] = [(); core::mem::offset_of!(cstats_nan_ndp_ind, service_instance_id)];

// kernel-abi | clang sizeof=40 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_ndp_initiator_req {
    pub cmn: cstats_cmn, // offset=0
    pub transaction_id: u16, // offset=22
    pub channel: u16, // offset=24
    pub channel_cfg: u32, // offset=26
    pub service_instance_id: u16, // offset=30
    pub self_ndi_mac_addr: [u8; 4], // offset=32
    pub peer_discovery_mac_addr: [u8; 4], // offset=36
}
unsafe impl Sync for cstats_nan_ndp_initiator_req {}
const _: [(); 40] = [(); core::mem::size_of::<cstats_nan_ndp_initiator_req>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_ndp_initiator_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_ndp_initiator_req, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_ndp_initiator_req, transaction_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cstats_nan_ndp_initiator_req, channel)];
const _: [(); 26] = [(); core::mem::offset_of!(cstats_nan_ndp_initiator_req, channel_cfg)];
const _: [(); 30] = [(); core::mem::offset_of!(cstats_nan_ndp_initiator_req, service_instance_id)];
const _: [(); 32] = [(); core::mem::offset_of!(cstats_nan_ndp_initiator_req, self_ndi_mac_addr)];
const _: [(); 36] = [(); core::mem::offset_of!(cstats_nan_ndp_initiator_req, peer_discovery_mac_addr)];

// kernel-abi | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_ndp_initiator_resp {
    pub cmn: cstats_cmn, // offset=0
    pub status: u8, // offset=22
    pub reason: u8, // offset=23
    pub transaction_id: u16, // offset=24
    pub service_instance_id: u16, // offset=26
}
unsafe impl Sync for cstats_nan_ndp_initiator_resp {}
const _: [(); 28] = [(); core::mem::size_of::<cstats_nan_ndp_initiator_resp>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_ndp_initiator_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_ndp_initiator_resp, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_ndp_initiator_resp, status)];
const _: [(); 23] = [(); core::mem::offset_of!(cstats_nan_ndp_initiator_resp, reason)];
const _: [(); 24] = [(); core::mem::offset_of!(cstats_nan_ndp_initiator_resp, transaction_id)];
const _: [(); 26] = [(); core::mem::offset_of!(cstats_nan_ndp_initiator_resp, service_instance_id)];

// kernel-abi | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_ndp_new_peer_ind {
    pub cmn: cstats_cmn, // offset=0
    pub peer_mac: [u8; 4], // offset=22
    pub sta_id: u16, // offset=26
}
unsafe impl Sync for cstats_nan_ndp_new_peer_ind {}
const _: [(); 28] = [(); core::mem::size_of::<cstats_nan_ndp_new_peer_ind>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_ndp_new_peer_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_ndp_new_peer_ind, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_ndp_new_peer_ind, peer_mac)];
const _: [(); 26] = [(); core::mem::offset_of!(cstats_nan_ndp_new_peer_ind, sta_id)];

// kernel-abi | clang sizeof=31 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_ndp_responder_req {
    pub cmn: cstats_cmn, // offset=0
    pub transaction_id: u16, // offset=22
    pub ndp_instance_id: u16, // offset=24
    pub ndp_rsp: u8, // offset=26
    pub ncs_sk_type: u32, // offset=27
}
unsafe impl Sync for cstats_nan_ndp_responder_req {}
const _: [(); 31] = [(); core::mem::size_of::<cstats_nan_ndp_responder_req>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_ndp_responder_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_ndp_responder_req, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_ndp_responder_req, transaction_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cstats_nan_ndp_responder_req, ndp_instance_id)];
const _: [(); 26] = [(); core::mem::offset_of!(cstats_nan_ndp_responder_req, ndp_rsp)];
const _: [(); 27] = [(); core::mem::offset_of!(cstats_nan_ndp_responder_req, ncs_sk_type)];

// kernel-abi | clang sizeof=26 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_nan_ndp_responder_resp {
    pub cmn: cstats_cmn, // offset=0
    pub transaction_id: u16, // offset=22
    pub status: u8, // offset=24
    pub reason: u8, // offset=25
}
unsafe impl Sync for cstats_nan_ndp_responder_resp {}
const _: [(); 26] = [(); core::mem::size_of::<cstats_nan_ndp_responder_resp>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_nan_ndp_responder_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_nan_ndp_responder_resp, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_nan_ndp_responder_resp, transaction_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cstats_nan_ndp_responder_resp, status)];
const _: [(); 25] = [(); core::mem::offset_of!(cstats_nan_ndp_responder_resp, reason)];

// kernel-abi | clang sizeof=2080 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cstats_node {
    pub node: list_head, // offset=0
    _pad_0: [u8; 4],
    pub index: u32, // offset=20
    pub filled_length: u32, // offset=24
    pub logbuf: [u8; 2048], // offset=28
    _pad_1: [u8; 4],
}
unsafe impl Sync for cstats_node {}
const _: [(); 2080] = [(); core::mem::size_of::<cstats_node>()];
const _: [(); 8] = [(); core::mem::align_of::<cstats_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_node, node)];
const _: [(); 20] = [(); core::mem::offset_of!(cstats_node, index)];
const _: [(); 24] = [(); core::mem::offset_of!(cstats_node, filled_length)];
const _: [(); 28] = [(); core::mem::offset_of!(cstats_node, logbuf)];

// kernel-abi | clang sizeof=33 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cstats_pkt_info {
    pub cmn: cstats_cmn, // offset=0
    pub src_mac: [u8; 4], // offset=22
    pub dst_mac: [u8; 4], // offset=26
    pub r#type: u8, // offset=30
    pub dir: u8, // offset=31
    pub status: u8, // offset=32
}
unsafe impl Sync for cstats_pkt_info {}
const _: [(); 33] = [(); core::mem::size_of::<cstats_pkt_info>()];
const _: [(); 1] = [(); core::mem::align_of::<cstats_pkt_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_pkt_info, cmn)];
const _: [(); 22] = [(); core::mem::offset_of!(cstats_pkt_info, src_mac)];
const _: [(); 26] = [(); core::mem::offset_of!(cstats_pkt_info, dst_mac)];
const _: [(); 30] = [(); core::mem::offset_of!(cstats_pkt_info, r#type)];
const _: [(); 31] = [(); core::mem::offset_of!(cstats_pkt_info, dir)];
const _: [(); 32] = [(); core::mem::offset_of!(cstats_pkt_info, status)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cstats_tx_rx_ops {
    pub cstats_send_data_to_usr: Option<unsafe extern "C" fn(*mut u8, u32, u32, bool) -> i32>, // offset=0
}
unsafe impl Sync for cstats_tx_rx_ops {}
const _: [(); 8] = [(); core::mem::size_of::<cstats_tx_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<cstats_tx_rx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(cstats_tx_rx_ops, cstats_send_data_to_usr)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dcs_afc_select_chan_cbk {
    pub cbk: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, u32, *mut u32) -> u32>, // offset=0
    pub arg: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for dcs_afc_select_chan_cbk {}
const _: [(); 16] = [(); core::mem::size_of::<dcs_afc_select_chan_cbk>()];
const _: [(); 8] = [(); core::mem::align_of::<dcs_afc_select_chan_cbk>()];
const _: [(); 0] = [(); core::mem::offset_of!(dcs_afc_select_chan_cbk, cbk)];
const _: [(); 8] = [(); core::mem::offset_of!(dcs_afc_select_chan_cbk, arg)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dcs_param {
    pub mac_id: u32, // offset=0
    pub vdev_id: u8, // offset=4
    pub interference_type: u8, // offset=5
    _pad_0: [u8; 2],
}
unsafe impl Sync for dcs_param {}
const _: [(); 8] = [(); core::mem::size_of::<dcs_param>()];
const _: [(); 4] = [(); core::mem::align_of::<dcs_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(dcs_param, mac_id)];
const _: [(); 4] = [(); core::mem::offset_of!(dcs_param, vdev_id)];
const _: [(); 5] = [(); core::mem::offset_of!(dcs_param, interference_type)];

// kernel-abi | clang sizeof=384 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dcs_pdev_priv_obj {
    pub dcs_host_params: pdev_dcs_params, // offset=0
    pub dcs_im_stats: pdev_dcs_im_stats, // offset=60
    pub dcs_freq_ctrl_params: pdev_dcs_freq_ctrl_params, // offset=176
    pub dcs_disable_timer: __qdf_timer_t, // offset=280
    pub dcs_timer_args: pdev_dcs_timer_args, // offset=336
    pub lock: qdf_spinlock, // offset=352
    pub requestor_vdev_id: u8, // offset=368
    _pad_0: [u8; 7],
    pub user_cb: Option<unsafe extern "C" fn(u8, *mut wlan_host_dcs_im_user_stats, i32)>, // offset=376
}
unsafe impl Sync for dcs_pdev_priv_obj {}
const _: [(); 384] = [(); core::mem::size_of::<dcs_pdev_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<dcs_pdev_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(dcs_pdev_priv_obj, dcs_host_params)];
const _: [(); 60] = [(); core::mem::offset_of!(dcs_pdev_priv_obj, dcs_im_stats)];
const _: [(); 176] = [(); core::mem::offset_of!(dcs_pdev_priv_obj, dcs_freq_ctrl_params)];
const _: [(); 280] = [(); core::mem::offset_of!(dcs_pdev_priv_obj, dcs_disable_timer)];
const _: [(); 336] = [(); core::mem::offset_of!(dcs_pdev_priv_obj, dcs_timer_args)];
const _: [(); 352] = [(); core::mem::offset_of!(dcs_pdev_priv_obj, lock)];
const _: [(); 368] = [(); core::mem::offset_of!(dcs_pdev_priv_obj, requestor_vdev_id)];
const _: [(); 376] = [(); core::mem::offset_of!(dcs_pdev_priv_obj, user_cb)];

// kernel-abi | clang sizeof=1192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dcs_psoc_priv_obj {
    pub dcs_pdev_priv: [dcs_pdev_priv_obj; 3], // offset=0
    pub dcs_cbk: psoc_dcs_cbk, // offset=1152
    pub switch_chan_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32) -> u32>, // offset=1168
    pub afc_sel_chan_cbk: dcs_afc_select_chan_cbk, // offset=1176
}
unsafe impl Sync for dcs_psoc_priv_obj {}
const _: [(); 1192] = [(); core::mem::size_of::<dcs_psoc_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<dcs_psoc_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(dcs_psoc_priv_obj, dcs_pdev_priv)];
const _: [(); 1152] = [(); core::mem::offset_of!(dcs_psoc_priv_obj, dcs_cbk)];
const _: [(); 1168] = [(); core::mem::offset_of!(dcs_psoc_priv_obj, switch_chan_cb)];
const _: [(); 1176] = [(); core::mem::offset_of!(dcs_psoc_priv_obj, afc_sel_chan_cbk)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

// kernel-abi | clang sizeof=336 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dev_pm_info {
    _pad_0: [u8; 232],
    pub usage_count: atomic_t, // offset=232
    _pad_1: [u8; 100],
}
unsafe impl Sync for dev_pm_info {}
const _: [(); 336] = [(); core::mem::size_of::<dev_pm_info>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_info>()];
const _: [(); 232] = [(); core::mem::offset_of!(dev_pm_info, usage_count)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 224],
    pub power: dev_pm_info, // offset=224
    _pad_1: [u8; 264],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 224] = [(); core::mem::offset_of!(device, power)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct direct_link_info {
    pub config_set: bool, // offset=0
    pub low_latency: bool, // offset=1
}
unsafe impl Sync for direct_link_info {}
const _: [(); 2] = [(); core::mem::size_of::<direct_link_info>()];
const _: [(); 1] = [(); core::mem::align_of::<direct_link_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(direct_link_info, config_set)];
const _: [(); 1] = [(); core::mem::offset_of!(direct_link_info, low_latency)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_active_traffic_map_params {
    pub vdev_id: u32, // offset=0
    pub mac: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub active_traffic_map: u32, // offset=12
}
unsafe impl Sync for dp_active_traffic_map_params {}
const _: [(); 16] = [(); core::mem::size_of::<dp_active_traffic_map_params>()];
const _: [(); 4] = [(); core::mem::align_of::<dp_active_traffic_map_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_active_traffic_map_params, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_active_traffic_map_params, mac)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_active_traffic_map_params, active_traffic_map)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union dp_align_mac_addr {
    pub raw: [u8; 6],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for dp_align_mac_addr {}
const _: [(); 8] = [(); core::mem::size_of::<dp_align_mac_addr>()];
const _: [(); 4] = [(); core::mem::align_of::<dp_align_mac_addr>()];

// kernel-abi | clang sizeof=736 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_arch_ops {
    _pad_0: [u8; 664],
    pub dp_flush_tx_ring: Option<unsafe extern "C" fn(*mut dp_pdev, i32) -> i32>, // offset=664
    _pad_1: [u8; 64],
}
unsafe impl Sync for dp_arch_ops {}
const _: [(); 736] = [(); core::mem::size_of::<dp_arch_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_arch_ops>()];
const _: [(); 664] = [(); core::mem::offset_of!(dp_arch_ops, dp_flush_tx_ring)];

// kernel-abi | clang sizeof=20 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_arp_stats {
    pub tx_arp_req_count: u16, // offset=0
    pub rx_arp_rsp_count: u16, // offset=2
    pub tx_dropped: u16, // offset=4
    _pad_0: [u8; 2],
    pub rx_delivered: u16, // offset=8
    pub rx_refused: u16, // offset=10
    pub tx_host_fw_sent: u16, // offset=12
    pub rx_host_drop_reorder: u16, // offset=14
    pub rx_fw_cnt: u16, // offset=16
    pub tx_ack_cnt: u16, // offset=18
}
unsafe impl Sync for dp_arp_stats {}
const _: [(); 20] = [(); core::mem::size_of::<dp_arp_stats>()];
const _: [(); 2] = [(); core::mem::align_of::<dp_arp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_arp_stats, tx_arp_req_count)];
const _: [(); 2] = [(); core::mem::offset_of!(dp_arp_stats, rx_arp_rsp_count)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_arp_stats, tx_dropped)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_arp_stats, rx_delivered)];
const _: [(); 10] = [(); core::mem::offset_of!(dp_arp_stats, rx_refused)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_arp_stats, tx_host_fw_sent)];
const _: [(); 14] = [(); core::mem::offset_of!(dp_arp_stats, rx_host_drop_reorder)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_arp_stats, rx_fw_cnt)];
const _: [(); 18] = [(); core::mem::offset_of!(dp_arp_stats, tx_ack_cnt)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_consistent_prealloc {
    pub ring_type: u32, // offset=0
    pub size: u32, // offset=4
    pub in_use: u8, // offset=8
    _pad_0: [u8; 7],
    pub va_unaligned: *mut core::ffi::c_void, // offset=16
    pub va_aligned: *mut core::ffi::c_void, // offset=24
    pub pa_unaligned: u64, // offset=32
    pub pa_aligned: u64, // offset=40
}
unsafe impl Sync for dp_consistent_prealloc {}
const _: [(); 48] = [(); core::mem::size_of::<dp_consistent_prealloc>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_consistent_prealloc>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_consistent_prealloc, ring_type)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_consistent_prealloc, size)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_consistent_prealloc, in_use)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_consistent_prealloc, va_unaligned)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_consistent_prealloc, va_aligned)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_consistent_prealloc, pa_unaligned)];
const _: [(); 40] = [(); core::mem::offset_of!(dp_consistent_prealloc, pa_aligned)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_consistent_prealloc_unaligned {
    pub ring_type: u32, // offset=0
    pub size: u32, // offset=4
    pub in_use: bool, // offset=8
    _pad_0: [u8; 7],
    pub va_unaligned: *mut core::ffi::c_void, // offset=16
    pub pa_unaligned: u64, // offset=24
}
unsafe impl Sync for dp_consistent_prealloc_unaligned {}
const _: [(); 32] = [(); core::mem::size_of::<dp_consistent_prealloc_unaligned>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_consistent_prealloc_unaligned>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_consistent_prealloc_unaligned, ring_type)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_consistent_prealloc_unaligned, size)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_consistent_prealloc_unaligned, in_use)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_consistent_prealloc_unaligned, va_unaligned)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_consistent_prealloc_unaligned, pa_unaligned)];

// kernel-abi | clang sizeof=14 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_dhcp_ind {
    pub dhcp_start: bool, // offset=0
    pub device_mode: u8, // offset=1
    pub intf_mac_addr: qdf_mac_addr, // offset=2
    pub peer_mac_addr: qdf_mac_addr, // offset=8
}
unsafe impl Sync for dp_dhcp_ind {}
const _: [(); 14] = [(); core::mem::size_of::<dp_dhcp_ind>()];
const _: [(); 1] = [(); core::mem::align_of::<dp_dhcp_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_dhcp_ind, dhcp_start)];
const _: [(); 1] = [(); core::mem::offset_of!(dp_dhcp_ind, device_mode)];
const _: [(); 2] = [(); core::mem::offset_of!(dp_dhcp_ind, intf_mac_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_dhcp_ind, peer_mac_addr)];

// kernel-abi | clang sizeof=40 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_dhcp_stats {
    pub dhcp_dis_count: u16, // offset=0
    pub dhcp_off_count: u16, // offset=2
    pub dhcp_req_count: u16, // offset=4
    pub dhcp_ack_count: u16, // offset=6
    pub tx_dropped: [u16; 4], // offset=8
    pub tx_noack_cnt: [u16; 4], // offset=16
    pub rx_delivered: [u16; 4], // offset=24
    pub rx_refused: [u16; 4], // offset=32
}
unsafe impl Sync for dp_dhcp_stats {}
const _: [(); 40] = [(); core::mem::size_of::<dp_dhcp_stats>()];
const _: [(); 2] = [(); core::mem::align_of::<dp_dhcp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_dhcp_stats, dhcp_dis_count)];
const _: [(); 2] = [(); core::mem::offset_of!(dp_dhcp_stats, dhcp_off_count)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_dhcp_stats, dhcp_req_count)];
const _: [(); 6] = [(); core::mem::offset_of!(dp_dhcp_stats, dhcp_ack_count)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_dhcp_stats, tx_dropped)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_dhcp_stats, tx_noack_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_dhcp_stats, rx_delivered)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_dhcp_stats, rx_refused)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_direct_link_context {
    pub dp_ctx: *mut wlan_dp_psoc_context, // offset=0
    pub lpass_ep_id: i32, // offset=8
    _pad_0: [u8; 4],
    pub direct_link_refill_ring_hdl: *mut dp_srng, // offset=16
    pub dl_wfds: *mut dp_direct_link_wfds_context, // offset=24
    pub lpass_ssr_notif_hdl: *mut core::ffi::c_void, // offset=32
}
unsafe impl Sync for dp_direct_link_context {}
const _: [(); 40] = [(); core::mem::size_of::<dp_direct_link_context>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_direct_link_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_direct_link_context, dp_ctx)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_direct_link_context, lpass_ep_id)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_direct_link_context, direct_link_refill_ring_hdl)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_direct_link_context, dl_wfds)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_direct_link_context, lpass_ssr_notif_hdl)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_direct_link_iommu_config {
    pub shadow_rdptr_paddr: u64, // offset=0
    pub shadow_rdptr_map_size: u16, // offset=8
    _pad_0: [u8; 6],
    pub shadow_wrptr_paddr: u64, // offset=16
    pub shadow_wrptr_map_size: u16, // offset=24
    _pad_1: [u8; 6],
    pub direct_link_srng_ring_base_paddr: [u64; 3], // offset=32
    pub direct_link_srng_ring_map_size: [u16; 3], // offset=56
    _pad_2: [u8; 2],
    pub direct_link_refill_ring_base_paddr: u64, // offset=64
    pub direct_link_refill_ring_map_size: u16, // offset=72
    _pad_3: [u8; 6],
}
unsafe impl Sync for dp_direct_link_iommu_config {}
const _: [(); 80] = [(); core::mem::size_of::<dp_direct_link_iommu_config>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_direct_link_iommu_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_direct_link_iommu_config, shadow_rdptr_paddr)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_direct_link_iommu_config, shadow_rdptr_map_size)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_direct_link_iommu_config, shadow_wrptr_paddr)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_direct_link_iommu_config, shadow_wrptr_map_size)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_direct_link_iommu_config, direct_link_srng_ring_base_paddr)];
const _: [(); 56] = [(); core::mem::offset_of!(dp_direct_link_iommu_config, direct_link_srng_ring_map_size)];
const _: [(); 64] = [(); core::mem::offset_of!(dp_direct_link_iommu_config, direct_link_refill_ring_base_paddr)];
const _: [(); 72] = [(); core::mem::offset_of!(dp_direct_link_iommu_config, direct_link_refill_ring_map_size)];

// kernel-abi | clang sizeof=248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_direct_link_wfds_context {
    pub direct_link_ctx: *mut dp_direct_link_context, // offset=0
    pub wfds_work: __qdf_work_t, // offset=8
    pub wfds_wq: *mut workqueue_struct, // offset=56
    pub wfds_event_list_lock: qdf_spinlock, // offset=64
    pub wfds_event_list: qdf_list_s, // offset=80
    pub wfds_state: atomic_t, // offset=104
    pub num_mem_arenas: u32, // offset=108
    pub mem_arena_pages: *mut qdf_mem_multi_page_t, // offset=112
    pub ipcc_dma_addr: u32, // offset=120
    pub ipcc_ce_id: [u8; 3], // offset=124
    pub ipcc_ce_id_len: u8, // offset=127
    pub iommu_cfg: dp_direct_link_iommu_config, // offset=128
    pub apss_lpass_shared_mem_va: *mut u32, // offset=208
    pub apss_lpass_shared_mem_pa: u64, // offset=216
    pub apss_lpass_shared_mem_size: u32, // offset=224
    _pad_0: [u8; 4],
    pub fw_lpass_shared_mem_pa: u64, // offset=232
    pub fw_lpass_shared_mem_size: u32, // offset=240
    pub is_audio_shared_iommu_group: bool, // offset=244
    _pad_1: [u8; 3],
}
unsafe impl Sync for dp_direct_link_wfds_context {}
const _: [(); 248] = [(); core::mem::size_of::<dp_direct_link_wfds_context>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_direct_link_wfds_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, direct_link_ctx)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, wfds_work)];
const _: [(); 56] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, wfds_wq)];
const _: [(); 64] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, wfds_event_list_lock)];
const _: [(); 80] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, wfds_event_list)];
const _: [(); 104] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, wfds_state)];
const _: [(); 108] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, num_mem_arenas)];
const _: [(); 112] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, mem_arena_pages)];
const _: [(); 120] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, ipcc_dma_addr)];
const _: [(); 124] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, ipcc_ce_id)];
const _: [(); 127] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, ipcc_ce_id_len)];
const _: [(); 128] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, iommu_cfg)];
const _: [(); 208] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, apss_lpass_shared_mem_va)];
const _: [(); 216] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, apss_lpass_shared_mem_pa)];
const _: [(); 224] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, apss_lpass_shared_mem_size)];
const _: [(); 232] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, fw_lpass_shared_mem_pa)];
const _: [(); 240] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, fw_lpass_shared_mem_size)];
const _: [(); 244] = [(); core::mem::offset_of!(dp_direct_link_wfds_context, is_audio_shared_iommu_group)];

// kernel-abi | clang sizeof=16 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_dns_stats {
    pub tx_dns_req_count: u16, // offset=0
    pub rx_dns_rsp_count: u16, // offset=2
    pub tx_dropped: u16, // offset=4
    pub rx_delivered: u16, // offset=6
    pub rx_refused: u16, // offset=8
    pub tx_host_fw_sent: u16, // offset=10
    pub rx_host_drop: u16, // offset=12
    pub tx_ack_cnt: u16, // offset=14
}
unsafe impl Sync for dp_dns_stats {}
const _: [(); 16] = [(); core::mem::size_of::<dp_dns_stats>()];
const _: [(); 2] = [(); core::mem::align_of::<dp_dns_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_dns_stats, tx_dns_req_count)];
const _: [(); 2] = [(); core::mem::offset_of!(dp_dns_stats, rx_dns_rsp_count)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_dns_stats, tx_dropped)];
const _: [(); 6] = [(); core::mem::offset_of!(dp_dns_stats, rx_delivered)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_dns_stats, rx_refused)];
const _: [(); 10] = [(); core::mem::offset_of!(dp_dns_stats, tx_host_fw_sent)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_dns_stats, rx_host_drop)];
const _: [(); 14] = [(); core::mem::offset_of!(dp_dns_stats, tx_ack_cnt)];

// kernel-abi | clang sizeof=40 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_eapol_stats {
    pub eapol_m1_count: u16, // offset=0
    pub eapol_m2_count: u16, // offset=2
    pub eapol_m3_count: u16, // offset=4
    pub eapol_m4_count: u16, // offset=6
    pub tx_dropped: [u16; 4], // offset=8
    pub tx_noack_cnt: [u16; 4], // offset=16
    pub rx_delivered: [u16; 4], // offset=24
    pub rx_refused: [u16; 4], // offset=32
}
unsafe impl Sync for dp_eapol_stats {}
const _: [(); 40] = [(); core::mem::size_of::<dp_eapol_stats>()];
const _: [(); 2] = [(); core::mem::align_of::<dp_eapol_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_eapol_stats, eapol_m1_count)];
const _: [(); 2] = [(); core::mem::offset_of!(dp_eapol_stats, eapol_m2_count)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_eapol_stats, eapol_m3_count)];
const _: [(); 6] = [(); core::mem::offset_of!(dp_eapol_stats, eapol_m4_count)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_eapol_stats, tx_dropped)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_eapol_stats, tx_noack_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_eapol_stats, rx_delivered)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_eapol_stats, rx_refused)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_fisa_reo_mismatch_stats {
    pub allow_cce_match: u32, // offset=0
    pub allow_fse_metdata_mismatch: u32, // offset=4
    pub allow_non_aggr: u32, // offset=8
    pub allow_mig_mismatch: u32, // offset=12
}
unsafe impl Sync for dp_fisa_reo_mismatch_stats {}
const _: [(); 16] = [(); core::mem::size_of::<dp_fisa_reo_mismatch_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<dp_fisa_reo_mismatch_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_fisa_reo_mismatch_stats, allow_cce_match)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_fisa_reo_mismatch_stats, allow_fse_metdata_mismatch)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_fisa_reo_mismatch_stats, allow_non_aggr)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_fisa_reo_mismatch_stats, allow_mig_mismatch)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_fisa_rx_fst_update_elem {
    pub node: list_head, // offset=0
    pub flow_tuple_info: cdp_rx_flow_tuple_info, // offset=16
    _pad_0: [u8; 4],
    pub vdev: *mut dp_vdev, // offset=64
    pub peer_id: u16, // offset=72
    pub vdev_id: u8, // offset=74
    _pad_1: [u8; 1],
    pub flow_idx: u32, // offset=76
    pub action_code: u32, // offset=80
    pub reo_dest_indication: u32, // offset=84
    pub is_tcp_flow: bool, // offset=88
    pub is_udp_flow: bool, // offset=89
    pub reo_id: u8, // offset=90
    _pad_2: [u8; 5],
}
unsafe impl Sync for dp_fisa_rx_fst_update_elem {}
const _: [(); 96] = [(); core::mem::size_of::<dp_fisa_rx_fst_update_elem>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_fisa_rx_fst_update_elem>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_fisa_rx_fst_update_elem, node)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_fisa_rx_fst_update_elem, flow_tuple_info)];
const _: [(); 64] = [(); core::mem::offset_of!(dp_fisa_rx_fst_update_elem, vdev)];
const _: [(); 72] = [(); core::mem::offset_of!(dp_fisa_rx_fst_update_elem, peer_id)];
const _: [(); 74] = [(); core::mem::offset_of!(dp_fisa_rx_fst_update_elem, vdev_id)];
const _: [(); 76] = [(); core::mem::offset_of!(dp_fisa_rx_fst_update_elem, flow_idx)];
const _: [(); 80] = [(); core::mem::offset_of!(dp_fisa_rx_fst_update_elem, action_code)];
const _: [(); 84] = [(); core::mem::offset_of!(dp_fisa_rx_fst_update_elem, reo_dest_indication)];
const _: [(); 88] = [(); core::mem::offset_of!(dp_fisa_rx_fst_update_elem, is_tcp_flow)];
const _: [(); 89] = [(); core::mem::offset_of!(dp_fisa_rx_fst_update_elem, is_udp_flow)];
const _: [(); 90] = [(); core::mem::offset_of!(dp_fisa_rx_fst_update_elem, reo_id)];

// kernel-abi | clang sizeof=328 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_fisa_rx_sw_ft {
    pub hw_fse: *mut core::ffi::c_void, // offset=0
    pub flow_hash: u32, // offset=8
    pub flow_id_toeplitz: u32, // offset=12
    pub flow_id: u32, // offset=16
    _pad_0: [u8; 18],
    pub is_populated: u8, // offset=38
    pub is_flow_udp: u8, // offset=39
    pub is_flow_tcp: u8, // offset=40
    _pad_1: [u8; 7],
    pub head_skb: *mut sk_buff, // offset=48
    pub cumulative_l4_checksum: u16, // offset=56
    pub adjusted_cumulative_ip_length: u16, // offset=58
    pub cur_aggr: u16, // offset=60
    pub napi_flush_cumulative_l4_checksum: u16, // offset=62
    pub napi_flush_cumulative_ip_length: u16, // offset=64
    _pad_2: [u8; 6],
    pub last_skb: *mut sk_buff, // offset=72
    pub head_skb_ip_hdr_offset: u32, // offset=80
    pub head_skb_l4_hdr_offset: u32, // offset=84
    pub rx_flow_tuple_info: cdp_rx_flow_tuple_info, // offset=88
    _pad_3: [u8; 4],
    pub flow_tuple_hash: u64, // offset=136
    pub napi_id: u8, // offset=144
    pub prev_napi_id: u8, // offset=145
    pub is_mig: bool, // offset=146
    _pad_4: [u8; 5],
    pub vdev: *mut dp_vdev, // offset=152
    pub vdev_id: u8, // offset=160
    _pad_5: [u8; 7],
    pub dp_intf: *mut wlan_dp_intf, // offset=168
    pub bytes_aggregated: u64, // offset=176
    pub flush_count: u32, // offset=184
    pub aggr_count: u32, // offset=188
    pub do_not_aggregate: u8, // offset=192
    _pad_6: [u8; 1],
    pub hal_cumultive_ip_len: u16, // offset=194
    _pad_7: [u8; 4],
    pub dp_ctx: *mut wlan_dp_psoc_context, // offset=200
    _pad_8: [u8; 8],
    pub last_hal_aggr_count: u32, // offset=216
    pub cur_aggr_gso_size: u32, // offset=220
    pub head_skb_udp_hdr: *mut qdf_net_udphdr_t, // offset=224
    pub frags_cumulative_len: u16, // offset=232
    _pad_9: [u8; 2],
    pub cmem_offset: u32, // offset=236
    pub metadata: u32, // offset=240
    pub reo_dest_indication: u32, // offset=244
    pub flow_init_ts: u64, // offset=248
    pub last_accessed_ts: u64, // offset=256
    pub same_mld_vdev_mismatch: u64, // offset=264
    pub add_timestamp: u64, // offset=272
    pub num_pkts: u64, // offset=280
    pub num_pkts_prev: u64, // offset=288
    pub avg_pkts_per_sec: u32, // offset=296
    _pad_10: [u8; 4],
    pub last_pkt_rcvd_time: u64, // offset=304
    pub last_avg_cal_time: u64, // offset=312
    pub elig_for_balance: bool, // offset=320
    pub track_flow_stats: u8, // offset=321
    pub selected_to_sample: u8, // offset=322
    pub classified: u8, // offset=323
    pub peer_id: u16, // offset=324
    pub c_flow_id: u16, // offset=326
}
unsafe impl Sync for dp_fisa_rx_sw_ft {}
const _: [(); 328] = [(); core::mem::size_of::<dp_fisa_rx_sw_ft>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_fisa_rx_sw_ft>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, hw_fse)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, flow_hash)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, flow_id_toeplitz)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, flow_id)];
const _: [(); 38] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, is_populated)];
const _: [(); 39] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, is_flow_udp)];
const _: [(); 40] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, is_flow_tcp)];
const _: [(); 48] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, head_skb)];
const _: [(); 56] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, cumulative_l4_checksum)];
const _: [(); 58] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, adjusted_cumulative_ip_length)];
const _: [(); 60] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, cur_aggr)];
const _: [(); 62] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, napi_flush_cumulative_l4_checksum)];
const _: [(); 64] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, napi_flush_cumulative_ip_length)];
const _: [(); 72] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, last_skb)];
const _: [(); 80] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, head_skb_ip_hdr_offset)];
const _: [(); 84] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, head_skb_l4_hdr_offset)];
const _: [(); 88] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, rx_flow_tuple_info)];
const _: [(); 136] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, flow_tuple_hash)];
const _: [(); 144] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, napi_id)];
const _: [(); 145] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, prev_napi_id)];
const _: [(); 146] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, is_mig)];
const _: [(); 152] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, vdev)];
const _: [(); 160] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, vdev_id)];
const _: [(); 168] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, dp_intf)];
const _: [(); 176] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, bytes_aggregated)];
const _: [(); 184] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, flush_count)];
const _: [(); 188] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, aggr_count)];
const _: [(); 192] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, do_not_aggregate)];
const _: [(); 194] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, hal_cumultive_ip_len)];
const _: [(); 200] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, dp_ctx)];
const _: [(); 216] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, last_hal_aggr_count)];
const _: [(); 220] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, cur_aggr_gso_size)];
const _: [(); 224] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, head_skb_udp_hdr)];
const _: [(); 232] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, frags_cumulative_len)];
const _: [(); 236] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, cmem_offset)];
const _: [(); 240] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, metadata)];
const _: [(); 244] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, reo_dest_indication)];
const _: [(); 248] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, flow_init_ts)];
const _: [(); 256] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, last_accessed_ts)];
const _: [(); 264] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, same_mld_vdev_mismatch)];
const _: [(); 272] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, add_timestamp)];
const _: [(); 280] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, num_pkts)];
const _: [(); 288] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, num_pkts_prev)];
const _: [(); 296] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, avg_pkts_per_sec)];
const _: [(); 304] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, last_pkt_rcvd_time)];
const _: [(); 312] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, last_avg_cal_time)];
const _: [(); 320] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, elig_for_balance)];
const _: [(); 321] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, track_flow_stats)];
const _: [(); 322] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, selected_to_sample)];
const _: [(); 323] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, classified)];
const _: [(); 324] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, peer_id)];
const _: [(); 326] = [(); core::mem::offset_of!(dp_fisa_rx_sw_ft, c_flow_id)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_fisa_stats {
    pub invalid_flow_index: u32, // offset=0
    pub update_deferred: u32, // offset=4
    pub reo_mismatch: dp_fisa_reo_mismatch_stats, // offset=8
    pub incorrect_rdi: u32, // offset=24
}
unsafe impl Sync for dp_fisa_stats {}
const _: [(); 28] = [(); core::mem::size_of::<dp_fisa_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<dp_fisa_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_fisa_stats, invalid_flow_index)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_fisa_stats, update_deferred)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_fisa_stats, reo_mismatch)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_fisa_stats, incorrect_rdi)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_get_arp_stats_params {
    pub pkt_type: u8, // offset=0
    _pad_0: [u8; 3],
    pub vdev_id: u32, // offset=4
}
unsafe impl Sync for dp_get_arp_stats_params {}
const _: [(); 8] = [(); core::mem::size_of::<dp_get_arp_stats_params>()];
const _: [(); 4] = [(); core::mem::align_of::<dp_get_arp_stats_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_get_arp_stats_params, pkt_type)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_get_arp_stats_params, vdev_id)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_htt_rx_fisa_cfg {
    pub pdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub fisa_timeout: u32, // offset=4
    pub max_aggr_supported: u8, // offset=8
    _pad_1: [u8; 3],
}
unsafe impl Sync for dp_htt_rx_fisa_cfg {}
const _: [(); 12] = [(); core::mem::size_of::<dp_htt_rx_fisa_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<dp_htt_rx_fisa_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_htt_rx_fisa_cfg, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_htt_rx_fisa_cfg, fisa_timeout)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_htt_rx_fisa_cfg, max_aggr_supported)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_htt_rx_flow_fst_operation {
    pub pdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub op_code: u32, // offset=4
    pub rx_flow: *mut cdp_rx_flow_info, // offset=8
}
unsafe impl Sync for dp_htt_rx_flow_fst_operation {}
const _: [(); 16] = [(); core::mem::size_of::<dp_htt_rx_flow_fst_operation>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_htt_rx_flow_fst_operation>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_htt_rx_flow_fst_operation, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_htt_rx_flow_fst_operation, op_code)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_htt_rx_flow_fst_operation, rx_flow)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_htt_rx_flow_fst_setup {
    pub pdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub max_entries: u32, // offset=4
    pub max_search: u32, // offset=8
    pub base_addr_lo: u32, // offset=12
    pub base_addr_hi: u32, // offset=16
    pub ip_da_sa_prefix: u32, // offset=20
    pub hash_key_len: u32, // offset=24
    _pad_1: [u8; 4],
    pub hash_key: *mut u8, // offset=32
}
unsafe impl Sync for dp_htt_rx_flow_fst_setup {}
const _: [(); 40] = [(); core::mem::size_of::<dp_htt_rx_flow_fst_setup>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_htt_rx_flow_fst_setup>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_htt_rx_flow_fst_setup, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_htt_rx_flow_fst_setup, max_entries)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_htt_rx_flow_fst_setup, max_search)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_htt_rx_flow_fst_setup, base_addr_lo)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_htt_rx_flow_fst_setup, base_addr_hi)];
const _: [(); 20] = [(); core::mem::offset_of!(dp_htt_rx_flow_fst_setup, ip_da_sa_prefix)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_htt_rx_flow_fst_setup, hash_key_len)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_htt_rx_flow_fst_setup, hash_key)];

// kernel-abi | clang sizeof=18 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_icmpv4_stats {
    pub tx_icmpv4_req_count: u16, // offset=0
    pub rx_icmpv4_rsp_count: u16, // offset=2
    pub tx_dropped: u16, // offset=4
    pub rx_delivered: u16, // offset=6
    pub rx_refused: u16, // offset=8
    pub tx_host_fw_sent: u16, // offset=10
    pub rx_host_drop: u16, // offset=12
    pub rx_fw_cnt: u16, // offset=14
    pub tx_ack_cnt: u16, // offset=16
}
unsafe impl Sync for dp_icmpv4_stats {}
const _: [(); 18] = [(); core::mem::size_of::<dp_icmpv4_stats>()];
const _: [(); 2] = [(); core::mem::align_of::<dp_icmpv4_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_icmpv4_stats, tx_icmpv4_req_count)];
const _: [(); 2] = [(); core::mem::offset_of!(dp_icmpv4_stats, rx_icmpv4_rsp_count)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_icmpv4_stats, tx_dropped)];
const _: [(); 6] = [(); core::mem::offset_of!(dp_icmpv4_stats, rx_delivered)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_icmpv4_stats, rx_refused)];
const _: [(); 10] = [(); core::mem::offset_of!(dp_icmpv4_stats, tx_host_fw_sent)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_icmpv4_stats, rx_host_drop)];
const _: [(); 14] = [(); core::mem::offset_of!(dp_icmpv4_stats, rx_fw_cnt)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_icmpv4_stats, tx_ack_cnt)];

// kernel-abi | clang sizeof=16 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_mic_error_info {
    pub ta_mac_addr: qdf_mac_addr, // offset=0
    pub multicast: bool, // offset=6
    pub key_id: u8, // offset=7
    pub tsc: [u8; 6], // offset=8
    pub vdev_id: u16, // offset=14
}
unsafe impl Sync for dp_mic_error_info {}
const _: [(); 16] = [(); core::mem::size_of::<dp_mic_error_info>()];
const _: [(); 2] = [(); core::mem::align_of::<dp_mic_error_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_mic_error_info, ta_mac_addr)];
const _: [(); 6] = [(); core::mem::offset_of!(dp_mic_error_info, multicast)];
const _: [(); 7] = [(); core::mem::offset_of!(dp_mic_error_info, key_id)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_mic_error_info, tsc)];
const _: [(); 14] = [(); core::mem::offset_of!(dp_mic_error_info, vdev_id)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_mic_work {
    pub work: __qdf_work_t, // offset=0
    pub status: u32, // offset=48
    _pad_0: [u8; 4],
    pub info: *mut dp_mic_error_info, // offset=56
    pub lock: qdf_spinlock, // offset=64
}
unsafe impl Sync for dp_mic_work {}
const _: [(); 80] = [(); core::mem::size_of::<dp_mic_work>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_mic_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_mic_work, work)];
const _: [(); 48] = [(); core::mem::offset_of!(dp_mic_work, status)];
const _: [(); 56] = [(); core::mem::offset_of!(dp_mic_work, info)];
const _: [(); 64] = [(); core::mem::offset_of!(dp_mic_work, lock)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_multi_page_prealloc {
    pub desc_type: u32, // offset=0
    _pad_0: [u8; 4],
    pub element_size: u64, // offset=8
    pub element_num: u16, // offset=16
    pub in_use: bool, // offset=18
    pub cacheable: bool, // offset=19
    _pad_1: [u8; 4],
    pub pages: qdf_mem_multi_page_t, // offset=24
}
unsafe impl Sync for dp_multi_page_prealloc {}
const _: [(); 64] = [(); core::mem::size_of::<dp_multi_page_prealloc>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_multi_page_prealloc>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_multi_page_prealloc, desc_type)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_multi_page_prealloc, element_size)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_multi_page_prealloc, element_num)];
const _: [(); 18] = [(); core::mem::offset_of!(dp_multi_page_prealloc, in_use)];
const _: [(); 19] = [(); core::mem::offset_of!(dp_multi_page_prealloc, cacheable)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_multi_page_prealloc, pages)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_nud_tracking_info {
    pub curr_state: u8, // offset=0
    pub ignore_nud_tracking: bool, // offset=1
    _pad_0: [u8; 2],
    pub tx_rx_stats: dp_nud_tx_rx_stats, // offset=4
    pub gw_mac_addr: qdf_mac_addr, // offset=32
    _pad_1: [u8; 2],
    pub nud_event_work: __qdf_work_t, // offset=40
    pub is_gw_rx_pkt_track_enabled: bool, // offset=88
    pub is_gw_updated: bool, // offset=89
    _pad_2: [u8; 6],
}
unsafe impl Sync for dp_nud_tracking_info {}
const _: [(); 96] = [(); core::mem::size_of::<dp_nud_tracking_info>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_nud_tracking_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_nud_tracking_info, curr_state)];
const _: [(); 1] = [(); core::mem::offset_of!(dp_nud_tracking_info, ignore_nud_tracking)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_nud_tracking_info, tx_rx_stats)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_nud_tracking_info, gw_mac_addr)];
const _: [(); 40] = [(); core::mem::offset_of!(dp_nud_tracking_info, nud_event_work)];
const _: [(); 88] = [(); core::mem::offset_of!(dp_nud_tracking_info, is_gw_rx_pkt_track_enabled)];
const _: [(); 89] = [(); core::mem::offset_of!(dp_nud_tracking_info, is_gw_updated)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_nud_tx_rx_stats {
    pub pre_tx_packets: u32, // offset=0
    pub pre_tx_acked: u32, // offset=4
    pub pre_rx_packets: u32, // offset=8
    pub post_tx_packets: u32, // offset=12
    pub post_tx_acked: u32, // offset=16
    pub post_rx_packets: u32, // offset=20
    pub gw_rx_packets: atomic_t, // offset=24
}
unsafe impl Sync for dp_nud_tx_rx_stats {}
const _: [(); 28] = [(); core::mem::size_of::<dp_nud_tx_rx_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<dp_nud_tx_rx_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_nud_tx_rx_stats, pre_tx_packets)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_nud_tx_rx_stats, pre_tx_acked)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_nud_tx_rx_stats, pre_rx_packets)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_nud_tx_rx_stats, post_tx_packets)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_nud_tx_rx_stats, post_tx_acked)];
const _: [(); 20] = [(); core::mem::offset_of!(dp_nud_tx_rx_stats, post_rx_packets)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_nud_tx_rx_stats, gw_rx_packets)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_page_pool_t {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub pp: *mut page_pool, // offset=8
    pub pool_size: u32, // offset=16
    _pad_1: [u8; 4],
    pub pp_size: u64, // offset=24
    pub page_size: u64, // offset=32
    pub in_use: bool, // offset=40
    _pad_2: [u8; 7],
}
unsafe impl Sync for dp_page_pool_t {}
const _: [(); 48] = [(); core::mem::size_of::<dp_page_pool_t>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_page_pool_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_page_pool_t, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_page_pool_t, pp)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_page_pool_t, pool_size)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_page_pool_t, pp_size)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_page_pool_t, page_size)];
const _: [(); 40] = [(); core::mem::offset_of!(dp_page_pool_t, in_use)];

// kernel-abi | clang sizeof=83648 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dp_pdev {
    _pad_0: [u8; 83648],
}
unsafe impl Sync for dp_pdev {}
const _: [(); 83648] = [(); core::mem::size_of::<dp_pdev>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_pdev>()];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_policy {
    pub node: hlist_node, // offset=0
    pub rcu: callback_head, // offset=16
    pub prio: u8, // offset=32
    _pad_0: [u8; 7],
    pub policy_id: u64, // offset=40
    pub flow: flow_info, // offset=48
    pub flags: u32, // offset=96
    pub target_tid: u8, // offset=100
    pub svc_id: u8, // offset=101
    _pad_1: [u8; 2],
}
unsafe impl Sync for dp_policy {}
const _: [(); 104] = [(); core::mem::size_of::<dp_policy>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_policy>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_policy, node)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_policy, rcu)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_policy, prio)];
const _: [(); 40] = [(); core::mem::offset_of!(dp_policy, policy_id)];
const _: [(); 48] = [(); core::mem::offset_of!(dp_policy, flow)];
const _: [(); 96] = [(); core::mem::offset_of!(dp_policy, flags)];
const _: [(); 100] = [(); core::mem::offset_of!(dp_policy, target_tid)];
const _: [(); 101] = [(); core::mem::offset_of!(dp_policy, svc_id)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_prealloc_context {
    pub ctxt_type: u32, // offset=0
    pub size: u32, // offset=4
    pub in_use: bool, // offset=8
    pub is_critical: bool, // offset=9
    _pad_0: [u8; 6],
    pub addr: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for dp_prealloc_context {}
const _: [(); 24] = [(); core::mem::size_of::<dp_prealloc_context>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_prealloc_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_prealloc_context, ctxt_type)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_prealloc_context, size)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_prealloc_context, in_use)];
const _: [(); 9] = [(); core::mem::offset_of!(dp_prealloc_context, is_critical)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_prealloc_context, addr)];

// kernel-abi | clang sizeof=48 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_rsp_stats {
    pub vdev_id: u32, // offset=0
    pub arp_req_enqueue: u32, // offset=4
    pub arp_req_tx_success: u32, // offset=8
    pub arp_req_tx_failure: u32, // offset=12
    pub arp_rsp_recvd: u32, // offset=16
    pub out_of_order_arp_rsp_drop_cnt: u32, // offset=20
    pub dad_detected: u32, // offset=24
    pub connect_status: u32, // offset=28
    pub ba_session_establishment_status: u32, // offset=32
    pub connect_stats_present: bool, // offset=36
    _pad_0: [u8; 3],
    pub tcp_ack_recvd: u32, // offset=40
    pub icmpv4_rsp_recvd: u32, // offset=44
}
unsafe impl Sync for dp_rsp_stats {}
const _: [(); 48] = [(); core::mem::size_of::<dp_rsp_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<dp_rsp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_rsp_stats, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_rsp_stats, arp_req_enqueue)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_rsp_stats, arp_req_tx_success)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_rsp_stats, arp_req_tx_failure)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_rsp_stats, arp_rsp_recvd)];
const _: [(); 20] = [(); core::mem::offset_of!(dp_rsp_stats, out_of_order_arp_rsp_drop_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_rsp_stats, dad_detected)];
const _: [(); 28] = [(); core::mem::offset_of!(dp_rsp_stats, connect_status)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_rsp_stats, ba_session_establishment_status)];
const _: [(); 36] = [(); core::mem::offset_of!(dp_rsp_stats, connect_stats_present)];
const _: [(); 40] = [(); core::mem::offset_of!(dp_rsp_stats, tcp_ack_recvd)];
const _: [(); 44] = [(); core::mem::offset_of!(dp_rsp_stats, icmpv4_rsp_recvd)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_rtpm_tput_policy_context {
    pub rtpm_lock: qdf_runtime_lock, // offset=0
    pub high_tput_vote: u64, // offset=8
}
unsafe impl Sync for dp_rtpm_tput_policy_context {}
const _: [(); 16] = [(); core::mem::size_of::<dp_rtpm_tput_policy_context>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_rtpm_tput_policy_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_rtpm_tput_policy_context, rtpm_lock)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_rtpm_tput_policy_context, high_tput_vote)];

// kernel-abi | clang sizeof=656 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_rx_fst {
    pub base: *mut u8, // offset=0
    pub dp_ctx: *mut wlan_dp_psoc_context, // offset=8
    pub hal_rx_fst: *mut hal_rx_fst, // offset=16
    pub hal_rx_fst_base_paddr: u64, // offset=24
    pub max_entries: u16, // offset=32
    pub num_entries: u16, // offset=34
    pub max_skid_length: u16, // offset=36
    _pad_0: [u8; 2],
    pub hash_mask: u32, // offset=40
    _pad_1: [u8; 4],
    pub dp_rx_fst_lock: qdf_spinlock, // offset=48
    pub add_flow_count: u32, // offset=64
    pub del_flow_count: u32, // offset=68
    pub hash_collision_cnt: u32, // offset=72
    _pad_2: [u8; 4],
    pub soc_hdl: *mut dp_soc, // offset=80
    pub fse_cache_flush_posted: atomic_t, // offset=88
    _pad_3: [u8; 4],
    pub fse_cache_flush_timer: __qdf_timer_t, // offset=96
    pub fse_cache_flush_allow: bool, // offset=152
    _pad_4: [u8; 7],
    pub cache_fl_rec: [fse_cache_flush_history; 10], // offset=160
    pub stats: dp_fisa_stats, // offset=320
    _pad_5: [u8; 4],
    pub fst_update_work: __qdf_work_t, // offset=352
    pub fst_update_wq: *mut workqueue_struct, // offset=400
    pub fst_update_list: qdf_list_s, // offset=408
    pub last_update_time_ns: u64, // offset=432
    pub update_count: u32, // offset=440
    pub meta_counter: u32, // offset=444
    pub cmem_ba: u32, // offset=448
    _pad_6: [u8; 4],
    pub dp_rx_sw_ft_lock: [qdf_spinlock; 8], // offset=456
    pub cmem_resp_event: qdf_evt, // offset=584
    pub flow_deletion_supported: bool, // offset=624
    pub fst_in_cmem: bool, // offset=625
    _pad_7: [u8; 2],
    pub pm_suspended: atomic_t, // offset=628
    pub fst_wq_defer: bool, // offset=632
    pub rx_hash_enabled: bool, // offset=633
    _pad_8: [u8; 6],
    pub rx_toeplitz_hash_key: *mut u8, // offset=640
    pub rx_pkt_tlv_size: u16, // offset=648
    pub add_tcp_flow_to_fst: bool, // offset=650
    _pad_9: [u8; 5],
}
unsafe impl Sync for dp_rx_fst {}
const _: [(); 656] = [(); core::mem::size_of::<dp_rx_fst>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_rx_fst>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_rx_fst, base)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_rx_fst, dp_ctx)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_rx_fst, hal_rx_fst)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_rx_fst, hal_rx_fst_base_paddr)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_rx_fst, max_entries)];
const _: [(); 34] = [(); core::mem::offset_of!(dp_rx_fst, num_entries)];
const _: [(); 36] = [(); core::mem::offset_of!(dp_rx_fst, max_skid_length)];
const _: [(); 40] = [(); core::mem::offset_of!(dp_rx_fst, hash_mask)];
const _: [(); 48] = [(); core::mem::offset_of!(dp_rx_fst, dp_rx_fst_lock)];
const _: [(); 64] = [(); core::mem::offset_of!(dp_rx_fst, add_flow_count)];
const _: [(); 68] = [(); core::mem::offset_of!(dp_rx_fst, del_flow_count)];
const _: [(); 72] = [(); core::mem::offset_of!(dp_rx_fst, hash_collision_cnt)];
const _: [(); 80] = [(); core::mem::offset_of!(dp_rx_fst, soc_hdl)];
const _: [(); 88] = [(); core::mem::offset_of!(dp_rx_fst, fse_cache_flush_posted)];
const _: [(); 96] = [(); core::mem::offset_of!(dp_rx_fst, fse_cache_flush_timer)];
const _: [(); 152] = [(); core::mem::offset_of!(dp_rx_fst, fse_cache_flush_allow)];
const _: [(); 160] = [(); core::mem::offset_of!(dp_rx_fst, cache_fl_rec)];
const _: [(); 320] = [(); core::mem::offset_of!(dp_rx_fst, stats)];
const _: [(); 352] = [(); core::mem::offset_of!(dp_rx_fst, fst_update_work)];
const _: [(); 400] = [(); core::mem::offset_of!(dp_rx_fst, fst_update_wq)];
const _: [(); 408] = [(); core::mem::offset_of!(dp_rx_fst, fst_update_list)];
const _: [(); 432] = [(); core::mem::offset_of!(dp_rx_fst, last_update_time_ns)];
const _: [(); 440] = [(); core::mem::offset_of!(dp_rx_fst, update_count)];
const _: [(); 444] = [(); core::mem::offset_of!(dp_rx_fst, meta_counter)];
const _: [(); 448] = [(); core::mem::offset_of!(dp_rx_fst, cmem_ba)];
const _: [(); 456] = [(); core::mem::offset_of!(dp_rx_fst, dp_rx_sw_ft_lock)];
const _: [(); 584] = [(); core::mem::offset_of!(dp_rx_fst, cmem_resp_event)];
const _: [(); 624] = [(); core::mem::offset_of!(dp_rx_fst, flow_deletion_supported)];
const _: [(); 625] = [(); core::mem::offset_of!(dp_rx_fst, fst_in_cmem)];
const _: [(); 628] = [(); core::mem::offset_of!(dp_rx_fst, pm_suspended)];
const _: [(); 632] = [(); core::mem::offset_of!(dp_rx_fst, fst_wq_defer)];
const _: [(); 633] = [(); core::mem::offset_of!(dp_rx_fst, rx_hash_enabled)];
const _: [(); 640] = [(); core::mem::offset_of!(dp_rx_fst, rx_toeplitz_hash_key)];
const _: [(); 648] = [(); core::mem::offset_of!(dp_rx_fst, rx_pkt_tlv_size)];
const _: [(); 650] = [(); core::mem::offset_of!(dp_rx_fst, add_tcp_flow_to_fst)];

// kernel-abi | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_rx_refill_thread {
    pub task: *mut task_struct, // offset=0
    pub start_event: qdf_evt, // offset=8
    pub suspend_event: qdf_evt, // offset=48
    pub resume_event: qdf_evt, // offset=88
    pub shutdown_event: qdf_evt, // offset=128
    pub event_flag: u64, // offset=168
    pub wait_q: wait_queue_head, // offset=176
    pub enabled: bool, // offset=200
    _pad_0: [u8; 7],
    pub soc: *mut core::ffi::c_void, // offset=208
    pub state: u32, // offset=216
    _pad_1: [u8; 4],
}
unsafe impl Sync for dp_rx_refill_thread {}
const _: [(); 224] = [(); core::mem::size_of::<dp_rx_refill_thread>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_rx_refill_thread>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_rx_refill_thread, task)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_rx_refill_thread, start_event)];
const _: [(); 48] = [(); core::mem::offset_of!(dp_rx_refill_thread, suspend_event)];
const _: [(); 88] = [(); core::mem::offset_of!(dp_rx_refill_thread, resume_event)];
const _: [(); 128] = [(); core::mem::offset_of!(dp_rx_refill_thread, shutdown_event)];
const _: [(); 168] = [(); core::mem::offset_of!(dp_rx_refill_thread, event_flag)];
const _: [(); 176] = [(); core::mem::offset_of!(dp_rx_refill_thread, wait_q)];
const _: [(); 200] = [(); core::mem::offset_of!(dp_rx_refill_thread, enabled)];
const _: [(); 208] = [(); core::mem::offset_of!(dp_rx_refill_thread, soc)];
const _: [(); 216] = [(); core::mem::offset_of!(dp_rx_refill_thread, state)];

// kernel-abi | clang sizeof=1168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_rx_thread {
    pub id: u8, // offset=0
    _pad_0: [u8; 7],
    pub task: *mut task_struct, // offset=8
    pub start_event: qdf_evt, // offset=16
    pub suspend_event: qdf_evt, // offset=56
    pub resume_event: qdf_evt, // offset=96
    pub shutdown_event: qdf_evt, // offset=136
    pub vdev_del_event: [qdf_evt; 6], // offset=176
    pub gro_flush_ind: atomic_t, // offset=416
    _pad_1: [u8; 4],
    pub event_flag: u64, // offset=424
    pub vdev_del_event_flag: u64, // offset=432
    pub nbuf_queue: sk_buff_head, // offset=440
    _pad_2: [u8; 8],
    pub stats: dp_rx_thread_stats, // offset=472
    _pad_3: [u8; 4],
    pub rtm_handle_cmn: *mut dp_rx_tm_handle_cmn, // offset=568
    pub napi: napi_struct, // offset=576
    pub wait_q: wait_queue_head, // offset=1088
    pub netdev: *mut net_device, // offset=1112
    pub net_dev: [*mut net_device; 6], // offset=1120
}
unsafe impl Sync for dp_rx_thread {}
const _: [(); 1168] = [(); core::mem::size_of::<dp_rx_thread>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_rx_thread>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_rx_thread, id)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_rx_thread, task)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_rx_thread, start_event)];
const _: [(); 56] = [(); core::mem::offset_of!(dp_rx_thread, suspend_event)];
const _: [(); 96] = [(); core::mem::offset_of!(dp_rx_thread, resume_event)];
const _: [(); 136] = [(); core::mem::offset_of!(dp_rx_thread, shutdown_event)];
const _: [(); 176] = [(); core::mem::offset_of!(dp_rx_thread, vdev_del_event)];
const _: [(); 416] = [(); core::mem::offset_of!(dp_rx_thread, gro_flush_ind)];
const _: [(); 424] = [(); core::mem::offset_of!(dp_rx_thread, event_flag)];
const _: [(); 432] = [(); core::mem::offset_of!(dp_rx_thread, vdev_del_event_flag)];
const _: [(); 440] = [(); core::mem::offset_of!(dp_rx_thread, nbuf_queue)];
const _: [(); 472] = [(); core::mem::offset_of!(dp_rx_thread, stats)];
const _: [(); 568] = [(); core::mem::offset_of!(dp_rx_thread, rtm_handle_cmn)];
const _: [(); 576] = [(); core::mem::offset_of!(dp_rx_thread, napi)];
const _: [(); 1088] = [(); core::mem::offset_of!(dp_rx_thread, wait_q)];
const _: [(); 1112] = [(); core::mem::offset_of!(dp_rx_thread, netdev)];
const _: [(); 1120] = [(); core::mem::offset_of!(dp_rx_thread, net_dev)];

// kernel-abi | clang sizeof=92 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_rx_thread_stats {
    pub nbuf_queued: [u32; 8], // offset=0
    pub nbuf_queued_total: u32, // offset=32
    pub nbuf_dequeued: u32, // offset=36
    pub nbuf_sent_to_stack: u32, // offset=40
    pub gro_flushes: u32, // offset=44
    pub gro_flushes_by_vdev_del: u32, // offset=48
    pub nbufq_max_len: u32, // offset=52
    pub dropped_invalid_vdev: u32, // offset=56
    pub rx_flushed: u32, // offset=60
    pub dropped_invalid_peer: u32, // offset=64
    pub dropped_invalid_os_rx_handles: u32, // offset=68
    pub dropped_others: u32, // offset=72
    pub dropped_enq_fail: u32, // offset=76
    pub rx_nbufq_loop_yield: u32, // offset=80
    pub num_ndev_hold: u32, // offset=84
    pub num_ndev_release: u32, // offset=88
}
unsafe impl Sync for dp_rx_thread_stats {}
const _: [(); 92] = [(); core::mem::size_of::<dp_rx_thread_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<dp_rx_thread_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_rx_thread_stats, nbuf_queued)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_rx_thread_stats, nbuf_queued_total)];
const _: [(); 36] = [(); core::mem::offset_of!(dp_rx_thread_stats, nbuf_dequeued)];
const _: [(); 40] = [(); core::mem::offset_of!(dp_rx_thread_stats, nbuf_sent_to_stack)];
const _: [(); 44] = [(); core::mem::offset_of!(dp_rx_thread_stats, gro_flushes)];
const _: [(); 48] = [(); core::mem::offset_of!(dp_rx_thread_stats, gro_flushes_by_vdev_del)];
const _: [(); 52] = [(); core::mem::offset_of!(dp_rx_thread_stats, nbufq_max_len)];
const _: [(); 56] = [(); core::mem::offset_of!(dp_rx_thread_stats, dropped_invalid_vdev)];
const _: [(); 60] = [(); core::mem::offset_of!(dp_rx_thread_stats, rx_flushed)];
const _: [(); 64] = [(); core::mem::offset_of!(dp_rx_thread_stats, dropped_invalid_peer)];
const _: [(); 68] = [(); core::mem::offset_of!(dp_rx_thread_stats, dropped_invalid_os_rx_handles)];
const _: [(); 72] = [(); core::mem::offset_of!(dp_rx_thread_stats, dropped_others)];
const _: [(); 76] = [(); core::mem::offset_of!(dp_rx_thread_stats, dropped_enq_fail)];
const _: [(); 80] = [(); core::mem::offset_of!(dp_rx_thread_stats, rx_nbufq_loop_yield)];
const _: [(); 84] = [(); core::mem::offset_of!(dp_rx_thread_stats, num_ndev_hold)];
const _: [(); 88] = [(); core::mem::offset_of!(dp_rx_thread_stats, num_ndev_release)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_rx_tm_handle {
    pub num_dp_rx_threads: u8, // offset=0
    _pad_0: [u8; 7],
    pub txrx_handle_cmn: *mut dp_txrx_handle_cmn, // offset=8
    pub state: u32, // offset=16
    _pad_1: [u8; 4],
    pub rx_thread: *mut *mut dp_rx_thread, // offset=24
    pub allow_dropping: atomic_t, // offset=32
    _pad_2: [u8; 4],
}
unsafe impl Sync for dp_rx_tm_handle {}
const _: [(); 40] = [(); core::mem::size_of::<dp_rx_tm_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_rx_tm_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_rx_tm_handle, num_dp_rx_threads)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_rx_tm_handle, txrx_handle_cmn)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_rx_tm_handle, state)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_rx_tm_handle, rx_thread)];
const _: [(); 32] = [(); core::mem::offset_of!(dp_rx_tm_handle, allow_dropping)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_rx_tm_handle_cmn { _opaque: [u8; 0] }
unsafe impl Sync for dp_rx_tm_handle_cmn {}

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_set_arp_stats_params {
    pub vdev_id: u32, // offset=0
    pub flag: u8, // offset=4
    pub pkt_type: u8, // offset=5
    _pad_0: [u8; 2],
    pub ip_addr: u32, // offset=8
    pub pkt_type_bitmap: u32, // offset=12
    pub tcp_src_port: u32, // offset=16
    pub tcp_dst_port: u32, // offset=20
    pub icmp_ipv4: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for dp_set_arp_stats_params {}
const _: [(); 32] = [(); core::mem::size_of::<dp_set_arp_stats_params>()];
const _: [(); 4] = [(); core::mem::align_of::<dp_set_arp_stats_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_set_arp_stats_params, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_set_arp_stats_params, flag)];
const _: [(); 5] = [(); core::mem::offset_of!(dp_set_arp_stats_params, pkt_type)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_set_arp_stats_params, ip_addr)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_set_arp_stats_params, pkt_type_bitmap)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_set_arp_stats_params, tcp_src_port)];
const _: [(); 20] = [(); core::mem::offset_of!(dp_set_arp_stats_params, tcp_dst_port)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_set_arp_stats_params, icmp_ipv4)];

// kernel-abi | clang sizeof=19656 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_soc {
    _pad_0: [u8; 24],
    pub osdev: *mut __qdf_device, // offset=24
    _pad_1: [u8; 8],
    pub wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt, // offset=40
    _pad_2: [u8; 16],
    pub hif_handle: *mut hif_opaque_softc, // offset=64
    pub pdev_list: [*mut dp_pdev; 1], // offset=72
    _pad_3: [u8; 1048],
    pub hal_soc: *mut hal_soc_handle, // offset=1128
    _pad_4: [u8; 2],
    pub rx_pkt_tlv_size: u16, // offset=1138
    _pad_5: [u8; 4],
    pub arch_ops: dp_arch_ops, // offset=1144
    _pad_6: [u8; 4320],
    pub tcl_data_ring: [dp_srng; 5], // offset=6200
    _pad_7: [u8; 1],
    pub num_tcl_data_rings: u8, // offset=6601
    _pad_8: [u8; 6094],
    pub stats: dp_soc_stats, // offset=12696
    _pad_9: [u8; 904],
    pub swlm: dp_swlm, // offset=16784
    pub lapb: wlan_lapb, // offset=17624
    _pad_10: [u8; 12],
    pub tx_pending_rtpm: atomic_t, // offset=17780
    _pad_11: [u8; 1872],
}
unsafe impl Sync for dp_soc {}
const _: [(); 19656] = [(); core::mem::size_of::<dp_soc>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_soc>()];
const _: [(); 24] = [(); core::mem::offset_of!(dp_soc, osdev)];
const _: [(); 40] = [(); core::mem::offset_of!(dp_soc, wlan_cfg_ctx)];
const _: [(); 64] = [(); core::mem::offset_of!(dp_soc, hif_handle)];
const _: [(); 72] = [(); core::mem::offset_of!(dp_soc, pdev_list)];
const _: [(); 1128] = [(); core::mem::offset_of!(dp_soc, hal_soc)];
const _: [(); 1138] = [(); core::mem::offset_of!(dp_soc, rx_pkt_tlv_size)];
const _: [(); 1144] = [(); core::mem::offset_of!(dp_soc, arch_ops)];
const _: [(); 6200] = [(); core::mem::offset_of!(dp_soc, tcl_data_ring)];
const _: [(); 6601] = [(); core::mem::offset_of!(dp_soc, num_tcl_data_rings)];
const _: [(); 12696] = [(); core::mem::offset_of!(dp_soc, stats)];
const _: [(); 16784] = [(); core::mem::offset_of!(dp_soc, swlm)];
const _: [(); 17624] = [(); core::mem::offset_of!(dp_soc, lapb)];
const _: [(); 17780] = [(); core::mem::offset_of!(dp_soc, tx_pending_rtpm)];

// kernel-abi | clang sizeof=3184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_soc_stats {
    _pad_0: [u8; 32],
    pub tx: __anon_rec_70df23f1a396, // offset=32
    pub rx: __anon_rec_c1dd0516eb46, // offset=288
    _pad_1: [u8; 24],
}
unsafe impl Sync for dp_soc_stats {}
const _: [(); 3184] = [(); core::mem::size_of::<dp_soc_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_soc_stats>()];
const _: [(); 32] = [(); core::mem::offset_of!(dp_soc_stats, tx)];
const _: [(); 288] = [(); core::mem::offset_of!(dp_soc_stats, rx)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_srng {
    pub hal_srng: *mut hal_ring_handle, // offset=0
    _pad_0: [u8; 72],
}
unsafe impl Sync for dp_srng {}
const _: [(); 80] = [(); core::mem::size_of::<dp_srng>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_srng>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_srng, hal_srng)];

// kernel-abi | clang sizeof=2656 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_stats {
    pub tx_rx_stats: dp_tx_rx_stats, // offset=0
    pub arp_stats: dp_arp_stats, // offset=2488
    pub dns_stats: dp_dns_stats, // offset=2508
    pub tcp_stats: dp_tcp_stats, // offset=2524
    pub icmpv4_stats: dp_icmpv4_stats, // offset=2552
    pub dhcp_stats: dp_dhcp_stats, // offset=2570
    pub eapol_stats: dp_eapol_stats, // offset=2610
    _pad_0: [u8; 6],
}
unsafe impl Sync for dp_stats {}
const _: [(); 2656] = [(); core::mem::size_of::<dp_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_stats, tx_rx_stats)];
const _: [(); 2488] = [(); core::mem::offset_of!(dp_stats, arp_stats)];
const _: [(); 2508] = [(); core::mem::offset_of!(dp_stats, dns_stats)];
const _: [(); 2524] = [(); core::mem::offset_of!(dp_stats, tcp_stats)];
const _: [(); 2552] = [(); core::mem::offset_of!(dp_stats, icmpv4_stats)];
const _: [(); 2570] = [(); core::mem::offset_of!(dp_stats, dhcp_stats)];
const _: [(); 2610] = [(); core::mem::offset_of!(dp_stats, eapol_stats)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_svc_ctx {
    pub svc_table: [*mut dp_svc_data; 32], // offset=0
    pub valid_svc_count: u32, // offset=256
    _pad_0: [u8; 4],
    pub dp_svc_lock: qdf_spinlock, // offset=264
}
unsafe impl Sync for dp_svc_ctx {}
const _: [(); 280] = [(); core::mem::size_of::<dp_svc_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_svc_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_svc_ctx, svc_table)];
const _: [(); 256] = [(); core::mem::offset_of!(dp_svc_ctx, valid_svc_count)];
const _: [(); 264] = [(); core::mem::offset_of!(dp_svc_ctx, dp_svc_lock)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_svc_data {
    pub node: list_head, // offset=0
    pub svc_id: u8, // offset=16
    pub policy_ref_count: u8, // offset=17
    _pad_0: [u8; 2],
    pub buffer_latency_tolerance: u32, // offset=20
    pub app_ind_default_dscp: u8, // offset=24
    pub app_ind_special_dscp: u8, // offset=25
    _pad_1: [u8; 2],
    pub flags: u32, // offset=28
}
unsafe impl Sync for dp_svc_data {}
const _: [(); 32] = [(); core::mem::size_of::<dp_svc_data>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_svc_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_svc_data, node)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_svc_data, svc_id)];
const _: [(); 17] = [(); core::mem::offset_of!(dp_svc_data, policy_ref_count)];
const _: [(); 20] = [(); core::mem::offset_of!(dp_svc_data, buffer_latency_tolerance)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_svc_data, app_ind_default_dscp)];
const _: [(); 25] = [(); core::mem::offset_of!(dp_svc_data, app_ind_special_dscp)];
const _: [(); 28] = [(); core::mem::offset_of!(dp_svc_data, flags)];

// kernel-abi | clang sizeof=840 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_swlm {
    pub ops: *mut dp_swlm_ops, // offset=0
    _pad_0: [u8; 4],
    pub stats: dp_swlm_stats, // offset=12
    _pad_1: [u8; 4],
    pub params: dp_swlm_params, // offset=216
}
unsafe impl Sync for dp_swlm {}
impl dp_swlm {
    #[inline(always)]
    pub const unsafe fn __bf_get_is_enabled(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(8);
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
    pub const unsafe fn __bf_set_is_enabled(this: *mut Self, __val: u8) {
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
    #[inline(always)]
    pub const unsafe fn __bf_get_is_init(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(8);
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
    pub const unsafe fn __bf_set_is_init(this: *mut Self, __val: u8) {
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
}
const _: [(); 840] = [(); core::mem::size_of::<dp_swlm>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_swlm>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_swlm, ops)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_swlm, stats)];
const _: [(); 216] = [(); core::mem::offset_of!(dp_swlm, params)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_swlm_ops {
    pub tcl_wr_coalesce_check: Option<unsafe extern "C" fn(*mut dp_soc, *mut dp_swlm_tcl_data) -> i32>, // offset=0
}
unsafe impl Sync for dp_swlm_ops {}
const _: [(); 8] = [(); core::mem::size_of::<dp_swlm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_swlm_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_swlm_ops, tcl_wr_coalesce_check)];

// kernel-abi | clang sizeof=624 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_swlm_params {
    pub rx_traffic_thresh: u32, // offset=0
    pub tx_traffic_thresh: u32, // offset=4
    pub sampling_time: u32, // offset=8
    pub time_flush_thresh: u32, // offset=12
    pub tx_thresh_multiplier: u32, // offset=16
    pub tx_pkt_thresh: u32, // offset=20
    pub tcl: [dp_swlm_tcl_params; 5], // offset=24
}
unsafe impl Sync for dp_swlm_params {}
const _: [(); 624] = [(); core::mem::size_of::<dp_swlm_params>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_swlm_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_swlm_params, rx_traffic_thresh)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_swlm_params, tx_traffic_thresh)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_swlm_params, sampling_time)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_swlm_params, time_flush_thresh)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_swlm_params, tx_thresh_multiplier)];
const _: [(); 20] = [(); core::mem::offset_of!(dp_swlm_params, tx_pkt_thresh)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_swlm_params, tcl)];

// kernel-abi | clang sizeof=200 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_swlm_stats {
    pub tcl: [__anon_rec_b428589478ca; 5], // offset=0
}
unsafe impl Sync for dp_swlm_stats {}
const _: [(); 200] = [(); core::mem::size_of::<dp_swlm_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<dp_swlm_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_swlm_stats, tcl)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dp_swlm_tcl_data {
    _pad_0: [u8; 10],
    pub ring_id: u8, // offset=10
    _pad_1: [u8; 1],
    pub pkt_len: u32, // offset=12
}
unsafe impl Sync for dp_swlm_tcl_data {}
const _: [(); 16] = [(); core::mem::size_of::<dp_swlm_tcl_data>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_swlm_tcl_data>()];
const _: [(); 10] = [(); core::mem::offset_of!(dp_swlm_tcl_data, ring_id)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_swlm_tcl_data, pkt_len)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_swlm_tcl_params {
    pub soc: *mut dp_soc, // offset=0
    pub ring_id: u32, // offset=8
    _pad_0: [u8; 4],
    pub flush_timer: __qdf_timer_t, // offset=16
    pub sampling_session_tx_bytes: u32, // offset=72
    pub bytes_flush_thresh: u32, // offset=76
    pub coalesce_end_time: u64, // offset=80
    pub bytes_coalesced: u32, // offset=88
    pub prev_tx_packets: u32, // offset=92
    pub prev_tx_bytes: u32, // offset=96
    pub prev_rx_bytes: u32, // offset=100
    pub expire_time: u64, // offset=104
    pub tput_pass_cnt: u32, // offset=112
    _pad_1: [u8; 4],
}
unsafe impl Sync for dp_swlm_tcl_params {}
const _: [(); 120] = [(); core::mem::size_of::<dp_swlm_tcl_params>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_swlm_tcl_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_swlm_tcl_params, soc)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_swlm_tcl_params, ring_id)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_swlm_tcl_params, flush_timer)];
const _: [(); 72] = [(); core::mem::offset_of!(dp_swlm_tcl_params, sampling_session_tx_bytes)];
const _: [(); 76] = [(); core::mem::offset_of!(dp_swlm_tcl_params, bytes_flush_thresh)];
const _: [(); 80] = [(); core::mem::offset_of!(dp_swlm_tcl_params, coalesce_end_time)];
const _: [(); 88] = [(); core::mem::offset_of!(dp_swlm_tcl_params, bytes_coalesced)];
const _: [(); 92] = [(); core::mem::offset_of!(dp_swlm_tcl_params, prev_tx_packets)];
const _: [(); 96] = [(); core::mem::offset_of!(dp_swlm_tcl_params, prev_tx_bytes)];
const _: [(); 100] = [(); core::mem::offset_of!(dp_swlm_tcl_params, prev_rx_bytes)];
const _: [(); 104] = [(); core::mem::offset_of!(dp_swlm_tcl_params, expire_time)];
const _: [(); 112] = [(); core::mem::offset_of!(dp_swlm_tcl_params, tput_pass_cnt)];

// kernel-abi | clang sizeof=28 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_tcp_stats {
    pub tx_tcp_syn_count: u16, // offset=0
    pub tx_tcp_ack_count: u16, // offset=2
    pub rx_tcp_syn_ack_count: u16, // offset=4
    pub tx_tcp_syn_dropped: u16, // offset=6
    pub tx_tcp_ack_dropped: u16, // offset=8
    pub rx_delivered: u16, // offset=10
    pub rx_refused: u16, // offset=12
    pub tx_tcp_syn_host_fw_sent: u16, // offset=14
    pub tx_tcp_ack_host_fw_sent: u16, // offset=16
    pub rx_host_drop: u16, // offset=18
    pub rx_fw_cnt: u16, // offset=20
    pub tx_tcp_syn_ack_cnt: u16, // offset=22
    pub tx_tcp_ack_ack_cnt: u16, // offset=24
    pub is_tcp_syn_ack_rcv: bool, // offset=26
    pub is_tcp_ack_sent: bool, // offset=27
}
unsafe impl Sync for dp_tcp_stats {}
const _: [(); 28] = [(); core::mem::size_of::<dp_tcp_stats>()];
const _: [(); 2] = [(); core::mem::align_of::<dp_tcp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_tcp_stats, tx_tcp_syn_count)];
const _: [(); 2] = [(); core::mem::offset_of!(dp_tcp_stats, tx_tcp_ack_count)];
const _: [(); 4] = [(); core::mem::offset_of!(dp_tcp_stats, rx_tcp_syn_ack_count)];
const _: [(); 6] = [(); core::mem::offset_of!(dp_tcp_stats, tx_tcp_syn_dropped)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_tcp_stats, tx_tcp_ack_dropped)];
const _: [(); 10] = [(); core::mem::offset_of!(dp_tcp_stats, rx_delivered)];
const _: [(); 12] = [(); core::mem::offset_of!(dp_tcp_stats, rx_refused)];
const _: [(); 14] = [(); core::mem::offset_of!(dp_tcp_stats, tx_tcp_syn_host_fw_sent)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_tcp_stats, tx_tcp_ack_host_fw_sent)];
const _: [(); 18] = [(); core::mem::offset_of!(dp_tcp_stats, rx_host_drop)];
const _: [(); 20] = [(); core::mem::offset_of!(dp_tcp_stats, rx_fw_cnt)];
const _: [(); 22] = [(); core::mem::offset_of!(dp_tcp_stats, tx_tcp_syn_ack_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_tcp_stats, tx_tcp_ack_ack_cnt)];
const _: [(); 26] = [(); core::mem::offset_of!(dp_tcp_stats, is_tcp_syn_ack_rcv)];
const _: [(); 27] = [(); core::mem::offset_of!(dp_tcp_stats, is_tcp_ack_sent)];

// kernel-abi | clang sizeof=3 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_traffic_end_indication {
    pub enabled: bool, // offset=0
    pub def_dscp: u8, // offset=1
    pub spl_dscp: u8, // offset=2
}
unsafe impl Sync for dp_traffic_end_indication {}
const _: [(); 3] = [(); core::mem::size_of::<dp_traffic_end_indication>()];
const _: [(); 1] = [(); core::mem::align_of::<dp_traffic_end_indication>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_traffic_end_indication, enabled)];
const _: [(); 1] = [(); core::mem::offset_of!(dp_traffic_end_indication, def_dscp)];
const _: [(); 2] = [(); core::mem::offset_of!(dp_traffic_end_indication, spl_dscp)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dp_tx_msdu_info_s {
    pub frm_type: u32, // offset=0
    _pad_0: [u8; 91],
    pub skip_hp_update: u8, // offset=95
}
unsafe impl Sync for dp_tx_msdu_info_s {}
const _: [(); 96] = [(); core::mem::size_of::<dp_tx_msdu_info_s>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_tx_msdu_info_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_tx_msdu_info_s, frm_type)];
const _: [(); 95] = [(); core::mem::offset_of!(dp_tx_msdu_info_s, skip_hp_update)];

// kernel-abi | clang sizeof=2488 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_tx_rx_stats {
    pub per_cpu: [__anon_rec_6bc95fa0bf28; 32], // offset=0
    pub rx_usolict_arp_n_mcast_drp: atomic_t, // offset=2432
    pub rx_aggregated: u32, // offset=2436
    pub rx_gro_dropped: u32, // offset=2440
    pub rx_non_aggregated: u32, // offset=2444
    pub rx_gro_flush_skip: u32, // offset=2448
    pub rx_gro_low_tput_flush: u32, // offset=2452
    _pad_0: [u8; 16],
    pub tx_timeout_cnt: u32, // offset=2472
    pub cont_txtimeout_cnt: u32, // offset=2476
    pub last_txtimeout: u64, // offset=2480
}
unsafe impl Sync for dp_tx_rx_stats {}
const _: [(); 2488] = [(); core::mem::size_of::<dp_tx_rx_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_tx_rx_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_tx_rx_stats, per_cpu)];
const _: [(); 2432] = [(); core::mem::offset_of!(dp_tx_rx_stats, rx_usolict_arp_n_mcast_drp)];
const _: [(); 2436] = [(); core::mem::offset_of!(dp_tx_rx_stats, rx_aggregated)];
const _: [(); 2440] = [(); core::mem::offset_of!(dp_tx_rx_stats, rx_gro_dropped)];
const _: [(); 2444] = [(); core::mem::offset_of!(dp_tx_rx_stats, rx_non_aggregated)];
const _: [(); 2448] = [(); core::mem::offset_of!(dp_tx_rx_stats, rx_gro_flush_skip)];
const _: [(); 2452] = [(); core::mem::offset_of!(dp_tx_rx_stats, rx_gro_low_tput_flush)];
const _: [(); 2472] = [(); core::mem::offset_of!(dp_tx_rx_stats, tx_timeout_cnt)];
const _: [(); 2476] = [(); core::mem::offset_of!(dp_tx_rx_stats, cont_txtimeout_cnt)];
const _: [(); 2480] = [(); core::mem::offset_of!(dp_tx_rx_stats, last_txtimeout)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_txrx_config {
    pub enable_rx_threads: bool, // offset=0
}
unsafe impl Sync for dp_txrx_config {}
const _: [(); 1] = [(); core::mem::size_of::<dp_txrx_config>()];
const _: [(); 1] = [(); core::mem::align_of::<dp_txrx_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_txrx_config, enable_rx_threads)];

// kernel-abi | clang sizeof=288 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_txrx_handle {
    pub soc: *mut cdp_soc_t, // offset=0
    pub pdev: *mut cdp_pdev, // offset=8
    pub rx_tm_hdl: dp_rx_tm_handle, // offset=16
    pub refill_thread: dp_rx_refill_thread, // offset=56
    pub config: dp_txrx_config, // offset=280
    _pad_0: [u8; 7],
}
unsafe impl Sync for dp_txrx_handle {}
const _: [(); 288] = [(); core::mem::size_of::<dp_txrx_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_txrx_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_txrx_handle, soc)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_txrx_handle, pdev)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_txrx_handle, rx_tm_hdl)];
const _: [(); 56] = [(); core::mem::offset_of!(dp_txrx_handle, refill_thread)];
const _: [(); 280] = [(); core::mem::offset_of!(dp_txrx_handle, config)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_txrx_handle_cmn { _opaque: [u8; 0] }
unsafe impl Sync for dp_txrx_handle_cmn {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_txrx_soc_attach_params {
    pub dp_ol_if_ops: *mut ol_if_ops, // offset=0
    pub target_psoc: *mut core::ffi::c_void, // offset=8
    pub target_type: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for dp_txrx_soc_attach_params {}
const _: [(); 24] = [(); core::mem::size_of::<dp_txrx_soc_attach_params>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_txrx_soc_attach_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_txrx_soc_attach_params, dp_ol_if_ops)];
const _: [(); 8] = [(); core::mem::offset_of!(dp_txrx_soc_attach_params, target_psoc)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_txrx_soc_attach_params, target_type)];

// kernel-abi | clang sizeof=5384 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_vdev {
    _pad_0: [u8; 32],
    pub opmode: u32, // offset=32
    _pad_1: [u8; 23],
    pub vdev_id: u8, // offset=59
    _pad_2: [u8; 28],
    pub osif_vdev: *mut ol_osif_vdev_t, // offset=88
    _pad_3: [u8; 8],
    pub mld_mac_addr: dp_align_mac_addr, // offset=104
    _pad_4: [u8; 56],
    pub osif_rx: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>, // offset=168
    _pad_5: [u8; 5208],
}
unsafe impl Sync for dp_vdev {}
const _: [(); 5384] = [(); core::mem::size_of::<dp_vdev>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_vdev>()];
const _: [(); 32] = [(); core::mem::offset_of!(dp_vdev, opmode)];
const _: [(); 59] = [(); core::mem::offset_of!(dp_vdev, vdev_id)];
const _: [(); 88] = [(); core::mem::offset_of!(dp_vdev, osif_vdev)];
const _: [(); 104] = [(); core::mem::offset_of!(dp_vdev, mld_mac_addr)];
const _: [(); 168] = [(); core::mem::offset_of!(dp_vdev, osif_rx)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_wfds_event {
    pub list_node: list_head, // offset=0
    pub wfds_evt_type: u32, // offset=16
    _pad_0: [u8; 4],
    pub data: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for dp_wfds_event {}
const _: [(); 32] = [(); core::mem::size_of::<dp_wfds_event>()];
const _: [(); 8] = [(); core::mem::align_of::<dp_wfds_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(dp_wfds_event, list_node)];
const _: [(); 16] = [(); core::mem::offset_of!(dp_wfds_event, wfds_evt_type)];
const _: [(); 24] = [(); core::mem::offset_of!(dp_wfds_event, data)];

// kernel-abi | clang sizeof=14 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct ethhdr {
    pub h_dest: [u8; 6], // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for ethhdr {}
const _: [(); 14] = [(); core::mem::size_of::<ethhdr>()];
const _: [(); 1] = [(); core::mem::align_of::<ethhdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(ethhdr, h_dest)];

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
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 8],
    pub llseek: Option<unsafe extern "C" fn(*mut file, i64, i32) -> i64>, // offset=16
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    _pad_1: [u8; 72],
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
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=2064 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fim_hash_table {
    pub lock: qdf_spinlock, // offset=0
    pub hlist_hash_table_head: [hlist_head; 256], // offset=16
}
unsafe impl Sync for fim_hash_table {}
const _: [(); 2064] = [(); core::mem::size_of::<fim_hash_table>()];
const _: [(); 8] = [(); core::mem::align_of::<fim_hash_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(fim_hash_table, lock)];
const _: [(); 16] = [(); core::mem::offset_of!(fim_hash_table, hlist_hash_table_head)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fim_node {
    pub hnode: hlist_node, // offset=0
    pub rcu: callback_head, // offset=16
    pub flow: flow_info, // offset=32
    pub sk: *mut sock, // offset=80
    pub metadata: u32, // offset=88
    pub hash: u32, // offset=92
    pub last_timestamp: u64, // offset=96
    pub policy_id: u64, // offset=104
    pub prio: u8, // offset=112
    _pad_0: [u8; 3],
    pub stats: fim_per_flow_stats, // offset=116
}
unsafe impl Sync for fim_node {}
const _: [(); 120] = [(); core::mem::size_of::<fim_node>()];
const _: [(); 8] = [(); core::mem::align_of::<fim_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(fim_node, hnode)];
const _: [(); 16] = [(); core::mem::offset_of!(fim_node, rcu)];
const _: [(); 32] = [(); core::mem::offset_of!(fim_node, flow)];
const _: [(); 80] = [(); core::mem::offset_of!(fim_node, sk)];
const _: [(); 88] = [(); core::mem::offset_of!(fim_node, metadata)];
const _: [(); 92] = [(); core::mem::offset_of!(fim_node, hash)];
const _: [(); 96] = [(); core::mem::offset_of!(fim_node, last_timestamp)];
const _: [(); 104] = [(); core::mem::offset_of!(fim_node, policy_id)];
const _: [(); 112] = [(); core::mem::offset_of!(fim_node, prio)];
const _: [(); 116] = [(); core::mem::offset_of!(fim_node, stats)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fim_per_flow_stats {
    pub num_pkt: u32, // offset=0
}
unsafe impl Sync for fim_per_flow_stats {}
const _: [(); 4] = [(); core::mem::size_of::<fim_per_flow_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<fim_per_flow_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(fim_per_flow_stats, num_pkt)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fim_stats {
    pub policy_added: u32, // offset=0
    pub policy_removed: u32, // offset=4
    pub policy_update: u32, // offset=8
    pub num_flow_node: u32, // offset=12
    pub pkt_not_support: u32, // offset=16
    pub sk_valid: u32, // offset=20
    pub sk_invalid: u32, // offset=24
}
unsafe impl Sync for fim_stats {}
const _: [(); 28] = [(); core::mem::size_of::<fim_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<fim_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(fim_stats, policy_added)];
const _: [(); 4] = [(); core::mem::offset_of!(fim_stats, policy_removed)];
const _: [(); 8] = [(); core::mem::offset_of!(fim_stats, policy_update)];
const _: [(); 12] = [(); core::mem::offset_of!(fim_stats, num_flow_node)];
const _: [(); 16] = [(); core::mem::offset_of!(fim_stats, pkt_not_support)];
const _: [(); 20] = [(); core::mem::offset_of!(fim_stats, sk_valid)];
const _: [(); 24] = [(); core::mem::offset_of!(fim_stats, sk_invalid)];

// kernel-abi | clang sizeof=2192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fim_vdev_ctx {
    pub fim_enable: bool, // offset=0
    _pad_0: [u8; 7],
    pub ht: fim_hash_table, // offset=8
    pub fim_policy_update_notifier: qdf_notif_block, // offset=2072
    pub stats: fim_stats, // offset=2104
    _pad_1: [u8; 4],
    pub flow_expiry_timer: __qdf_timer_t, // offset=2136
}
unsafe impl Sync for fim_vdev_ctx {}
const _: [(); 2192] = [(); core::mem::size_of::<fim_vdev_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<fim_vdev_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(fim_vdev_ctx, fim_enable)];
const _: [(); 8] = [(); core::mem::offset_of!(fim_vdev_ctx, ht)];
const _: [(); 2072] = [(); core::mem::offset_of!(fim_vdev_ctx, fim_policy_update_notifier)];
const _: [(); 2104] = [(); core::mem::offset_of!(fim_vdev_ctx, stats)];
const _: [(); 2136] = [(); core::mem::offset_of!(fim_vdev_ctx, flow_expiry_timer)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct fisa_pkt_hist {
    _pad_0: [u8; 144],
}
unsafe impl Sync for fisa_pkt_hist {}
const _: [(); 144] = [(); core::mem::size_of::<fisa_pkt_hist>()];
const _: [(); 8] = [(); core::mem::align_of::<fisa_pkt_hist>()];

// kernel-abi | clang sizeof=48 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct flow_info {
    pub src_ip: __anon_rec_2e574b4e4492, // offset=0
    pub dst_ip: __anon_rec_6fe79078c7f0, // offset=16
    pub src_port: u16, // offset=32
    pub dst_port: u16, // offset=34
    pub proto: u8, // offset=36
    _pad_0: [u8; 3],
    pub flags: u32, // offset=40
    pub flow_label: u32, // offset=44
}
unsafe impl Sync for flow_info {}
const _: [(); 48] = [(); core::mem::size_of::<flow_info>()];
const _: [(); 4] = [(); core::mem::align_of::<flow_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(flow_info, src_ip)];
const _: [(); 16] = [(); core::mem::offset_of!(flow_info, dst_ip)];
const _: [(); 32] = [(); core::mem::offset_of!(flow_info, src_port)];
const _: [(); 34] = [(); core::mem::offset_of!(flow_info, dst_port)];
const _: [(); 36] = [(); core::mem::offset_of!(flow_info, proto)];
const _: [(); 40] = [(); core::mem::offset_of!(flow_info, flags)];
const _: [(); 44] = [(); core::mem::offset_of!(flow_info, flow_label)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fpm_table {
    pub lock: qdf_spinlock, // offset=0
    pub policy_tab: [hlist_head; 8], // offset=16
    pub policy_id_bitmap: u32, // offset=80
    pub policy_count: u8, // offset=84
    _pad_0: [u8; 3],
    pub fpm_policy_event_notif_head: atomic_notifier_head, // offset=88
}
unsafe impl Sync for fpm_table {}
const _: [(); 104] = [(); core::mem::size_of::<fpm_table>()];
const _: [(); 8] = [(); core::mem::align_of::<fpm_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(fpm_table, lock)];
const _: [(); 16] = [(); core::mem::offset_of!(fpm_table, policy_tab)];
const _: [(); 80] = [(); core::mem::offset_of!(fpm_table, policy_id_bitmap)];
const _: [(); 84] = [(); core::mem::offset_of!(fpm_table, policy_count)];
const _: [(); 88] = [(); core::mem::offset_of!(fpm_table, fpm_policy_event_notif_head)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fse_cache_flush_history {
    pub timestamp: u64, // offset=0
    pub flows_added: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for fse_cache_flush_history {}
const _: [(); 16] = [(); core::mem::size_of::<fse_cache_flush_history>()];
const _: [(); 8] = [(); core::mem::align_of::<fse_cache_flush_history>()];
const _: [(); 0] = [(); core::mem::offset_of!(fse_cache_flush_history, timestamp)];
const _: [(); 8] = [(); core::mem::offset_of!(fse_cache_flush_history, flows_added)];

// kernel-abi | clang sizeof=26 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub union generic_ethhdr {
    pub eth_II: ethhdr,
    pub _kforge_size_pad: [u8; 26],
}
unsafe impl Sync for generic_ethhdr {}
const _: [(); 26] = [(); core::mem::size_of::<generic_ethhdr>()];
const _: [(); 2] = [(); core::mem::align_of::<generic_ethhdr>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct get_arp_stats {
    _pad_0: [u8; 8],
}
unsafe impl Sync for get_arp_stats {}
const _: [(); 8] = [(); core::mem::size_of::<get_arp_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<get_arp_stats>()];

// kernel-abi | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gro_node {
    _pad_0: [u8; 200],
    pub rx_list: list_head, // offset=200
    pub rx_count: u32, // offset=216
    _pad_1: [u8; 4],
}
unsafe impl Sync for gro_node {}
const _: [(); 224] = [(); core::mem::size_of::<gro_node>()];
const _: [(); 8] = [(); core::mem::align_of::<gro_node>()];
const _: [(); 200] = [(); core::mem::offset_of!(gro_node, rx_list)];
const _: [(); 216] = [(); core::mem::offset_of!(gro_node, rx_count)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hal_flow_tuple_info {
    pub dest_ip_127_96: u32, // offset=0
    pub dest_ip_95_64: u32, // offset=4
    pub dest_ip_63_32: u32, // offset=8
    pub dest_ip_31_0: u32, // offset=12
    pub src_ip_127_96: u32, // offset=16
    pub src_ip_95_64: u32, // offset=20
    pub src_ip_63_32: u32, // offset=24
    pub src_ip_31_0: u32, // offset=28
    pub dest_port: u16, // offset=32
    pub src_port: u16, // offset=34
    pub l4_protocol: u16, // offset=36
    _pad_0: [u8; 2],
}
unsafe impl Sync for hal_flow_tuple_info {}
const _: [(); 40] = [(); core::mem::size_of::<hal_flow_tuple_info>()];
const _: [(); 4] = [(); core::mem::align_of::<hal_flow_tuple_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(hal_flow_tuple_info, dest_ip_127_96)];
const _: [(); 4] = [(); core::mem::offset_of!(hal_flow_tuple_info, dest_ip_95_64)];
const _: [(); 8] = [(); core::mem::offset_of!(hal_flow_tuple_info, dest_ip_63_32)];
const _: [(); 12] = [(); core::mem::offset_of!(hal_flow_tuple_info, dest_ip_31_0)];
const _: [(); 16] = [(); core::mem::offset_of!(hal_flow_tuple_info, src_ip_127_96)];
const _: [(); 20] = [(); core::mem::offset_of!(hal_flow_tuple_info, src_ip_95_64)];
const _: [(); 24] = [(); core::mem::offset_of!(hal_flow_tuple_info, src_ip_63_32)];
const _: [(); 28] = [(); core::mem::offset_of!(hal_flow_tuple_info, src_ip_31_0)];
const _: [(); 32] = [(); core::mem::offset_of!(hal_flow_tuple_info, dest_port)];
const _: [(); 34] = [(); core::mem::offset_of!(hal_flow_tuple_info, src_port)];
const _: [(); 36] = [(); core::mem::offset_of!(hal_flow_tuple_info, l4_protocol)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hal_mem_info {
    pub dev_base_addr: *mut core::ffi::c_void, // offset=0
    pub dev_base_paddr: *mut core::ffi::c_void, // offset=8
    _pad_0: [u8; 24],
    pub shadow_rdptr_mem_paddr: *mut core::ffi::c_void, // offset=40
    _pad_1: [u8; 8],
    pub shadow_wrptr_mem_paddr: *mut core::ffi::c_void, // offset=56
    _pad_2: [u8; 8],
}
unsafe impl Sync for hal_mem_info {}
const _: [(); 72] = [(); core::mem::size_of::<hal_mem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<hal_mem_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(hal_mem_info, dev_base_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(hal_mem_info, dev_base_paddr)];
const _: [(); 40] = [(); core::mem::offset_of!(hal_mem_info, shadow_rdptr_mem_paddr)];
const _: [(); 56] = [(); core::mem::offset_of!(hal_mem_info, shadow_wrptr_mem_paddr)];

// kernel-abi | clang sizeof=3 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hal_proto_params {
    pub tcp_proto: u8, // offset=0
    pub udp_proto: u8, // offset=1
    pub ipv6_proto: u8, // offset=2
}
unsafe impl Sync for hal_proto_params {}
const _: [(); 3] = [(); core::mem::size_of::<hal_proto_params>()];
const _: [(); 1] = [(); core::mem::align_of::<hal_proto_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(hal_proto_params, tcp_proto)];
const _: [(); 1] = [(); core::mem::offset_of!(hal_proto_params, udp_proto)];
const _: [(); 2] = [(); core::mem::offset_of!(hal_proto_params, ipv6_proto)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hal_ring_handle { _opaque: [u8; 0] }
unsafe impl Sync for hal_ring_handle {}

// kernel-abi | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hal_rx_flow {
    pub tuple_info: hal_flow_tuple_info, // offset=0
    pub reo_destination_handler: u8, // offset=40
    pub reo_destination_indication: u8, // offset=41
    _pad_0: [u8; 2],
    pub fse_metadata: u32, // offset=44
    _pad_1: [u8; 4],
}
unsafe impl Sync for hal_rx_flow {}
const _: [(); 52] = [(); core::mem::size_of::<hal_rx_flow>()];
const _: [(); 4] = [(); core::mem::align_of::<hal_rx_flow>()];
const _: [(); 0] = [(); core::mem::offset_of!(hal_rx_flow, tuple_info)];
const _: [(); 40] = [(); core::mem::offset_of!(hal_rx_flow, reo_destination_handler)];
const _: [(); 41] = [(); core::mem::offset_of!(hal_rx_flow, reo_destination_indication)];
const _: [(); 44] = [(); core::mem::offset_of!(hal_rx_flow, fse_metadata)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct hal_rx_fst {
    _pad_0: [u8; 48],
}
unsafe impl Sync for hal_rx_fst {}
const _: [(); 48] = [(); core::mem::size_of::<hal_rx_fst>()];
const _: [(); 8] = [(); core::mem::align_of::<hal_rx_fst>()];

// kernel-abi | clang sizeof=56072 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hal_soc {
    pub hif_handle: *mut hif_opaque_softc, // offset=0
    _pad_0: [u8; 56064],
}
unsafe impl Sync for hal_soc {}
const _: [(); 56072] = [(); core::mem::size_of::<hal_soc>()];
const _: [(); 8] = [(); core::mem::align_of::<hal_soc>()];
const _: [(); 0] = [(); core::mem::offset_of!(hal_soc, hif_handle)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hal_soc_handle { _opaque: [u8; 0] }
unsafe impl Sync for hal_soc_handle {}

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hal_srng_params {
    pub ring_base_paddr: u64, // offset=0
    _pad_0: [u8; 8],
    pub num_entries: u32, // offset=16
    _pad_1: [u8; 32],
    pub ring_id: u8, // offset=52
    _pad_2: [u8; 3],
    pub ring_dir: u32, // offset=56
    pub entry_size: u32, // offset=60
    _pad_3: [u8; 24],
}
unsafe impl Sync for hal_srng_params {}
const _: [(); 88] = [(); core::mem::size_of::<hal_srng_params>()];
const _: [(); 8] = [(); core::mem::align_of::<hal_srng_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(hal_srng_params, ring_base_paddr)];
const _: [(); 16] = [(); core::mem::offset_of!(hal_srng_params, num_entries)];
const _: [(); 52] = [(); core::mem::offset_of!(hal_srng_params, ring_id)];
const _: [(); 56] = [(); core::mem::offset_of!(hal_srng_params, ring_dir)];
const _: [(); 60] = [(); core::mem::offset_of!(hal_srng_params, entry_size)];

// kernel-abi | clang sizeof=71480 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdd_adapter {
    _pad_0: [u8; 40],
    pub device_mode: u32, // offset=40
    _pad_1: [u8; 53164],
    pub deflink: *mut wlan_hdd_link_info, // offset=53208
    _pad_2: [u8; 18264],
}
unsafe impl Sync for hdd_adapter {}
const _: [(); 71480] = [(); core::mem::size_of::<hdd_adapter>()];
const _: [(); 8] = [(); core::mem::align_of::<hdd_adapter>()];
const _: [(); 40] = [(); core::mem::offset_of!(hdd_adapter, device_mode)];
const _: [(); 53208] = [(); core::mem::offset_of!(hdd_adapter, deflink)];

// kernel-abi | clang sizeof=7936 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdd_context {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    _pad_0: [u8; 16],
    pub wiphy: *mut wiphy, // offset=24
    _pad_1: [u8; 7904],
}
unsafe impl Sync for hdd_context {}
const _: [(); 7936] = [(); core::mem::size_of::<hdd_context>()];
const _: [(); 8] = [(); core::mem::align_of::<hdd_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdd_context, psoc)];
const _: [(); 24] = [(); core::mem::offset_of!(hdd_context, wiphy)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_bus_id { _opaque: [u8; 0] }
unsafe impl Sync for hif_bus_id {}

// kernel-abi | clang sizeof=400 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_bus_ops {
    pub hif_bus_open: Option<unsafe extern "C" fn(*mut hif_softc, i32) -> u32>, // offset=0
    pub hif_bus_close: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=8
    pub hif_bus_prevent_linkdown: Option<unsafe extern "C" fn(*mut hif_softc, bool)>, // offset=16
    pub hif_reset_soc: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=24
    pub hif_bus_early_suspend: Option<unsafe extern "C" fn(*mut hif_softc) -> i32>, // offset=32
    pub hif_bus_late_resume: Option<unsafe extern "C" fn(*mut hif_softc) -> i32>, // offset=40
    pub hif_bus_suspend: Option<unsafe extern "C" fn(*mut hif_softc) -> i32>, // offset=48
    pub hif_bus_resume: Option<unsafe extern "C" fn(*mut hif_softc) -> i32>, // offset=56
    pub hif_bus_suspend_noirq: Option<unsafe extern "C" fn(*mut hif_softc) -> i32>, // offset=64
    pub hif_bus_resume_noirq: Option<unsafe extern "C" fn(*mut hif_softc) -> i32>, // offset=72
    pub hif_target_sleep_state_adjust: Option<unsafe extern "C" fn(*mut hif_softc, bool, bool) -> i32>, // offset=80
    pub hif_disable_isr: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=88
    pub hif_nointrs: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=96
    pub hif_enable_bus: Option<unsafe extern "C" fn(*mut hif_softc, *mut device, *mut core::ffi::c_void, *const hif_bus_id, u32) -> u32>, // offset=104
    pub hif_disable_bus: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=112
    pub hif_bus_configure: Option<unsafe extern "C" fn(*mut hif_softc) -> i32>, // offset=120
    pub hif_get_config_item: Option<unsafe extern "C" fn(*mut hif_softc, i32, *mut core::ffi::c_void, u32) -> u32>, // offset=128
    pub hif_set_mailbox_swap: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=136
    pub hif_claim_device: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=144
    pub hif_shutdown_device: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=152
    pub hif_stop: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=160
    pub hif_cancel_deferred_target_sleep: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=168
    pub hif_irq_disable: Option<unsafe extern "C" fn(*mut hif_softc, i32)>, // offset=176
    pub hif_irq_enable: Option<unsafe extern "C" fn(*mut hif_softc, i32)>, // offset=184
    pub hif_grp_irq_configure: Option<unsafe extern "C" fn(*mut hif_softc, *mut hif_exec_context) -> i32>, // offset=192
    pub hif_grp_irq_deconfigure: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=200
    pub hif_dump_registers: Option<unsafe extern "C" fn(*mut hif_softc) -> i32>, // offset=208
    pub hif_dump_target_memory: Option<unsafe extern "C" fn(*mut hif_softc, *mut core::ffi::c_void, u32, u32)>, // offset=216
    _pad_0: [u8; 16],
    pub hif_ipa_get_ce_resource: Option<unsafe extern "C" fn(*mut hif_softc, *mut *mut qdf_shared_mem, *mut u32, *mut u64)>, // offset=240
    pub hif_mask_interrupt_call: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=248
    pub hif_enable_power_management: Option<unsafe extern "C" fn(*mut hif_softc, bool)>, // offset=256
    pub hif_disable_power_management: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=264
    pub hif_display_stats: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=272
    pub hif_clear_stats: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=280
    pub hif_set_bundle_mode: Option<unsafe extern "C" fn(*mut hif_softc, bool, i32)>, // offset=288
    pub hif_bus_reset_resume: Option<unsafe extern "C" fn(*mut hif_softc) -> i32>, // offset=296
    pub hif_map_ce_to_irq: Option<unsafe extern "C" fn(*mut hif_softc, i32) -> i32>, // offset=304
    pub hif_addr_in_boundary: Option<unsafe extern "C" fn(*mut hif_softc, u32) -> i32>, // offset=312
    _pad_1: [u8; 8],
    pub hif_config_irq_affinity: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=328
    pub hif_config_irq_by_ceid: Option<unsafe extern "C" fn(*mut hif_softc, i32) -> i32>, // offset=336
    pub hif_config_irq_clear_cpu_affinity: Option<unsafe extern "C" fn(*mut hif_softc, i32, i32)>, // offset=344
    pub hif_log_bus_info: Option<unsafe extern "C" fn(*mut hif_softc, *mut u8, *mut u32) -> bool>, // offset=352
    pub hif_enable_grp_irqs: Option<unsafe extern "C" fn(*mut hif_softc) -> i32>, // offset=360
    pub hif_disable_grp_irqs: Option<unsafe extern "C" fn(*mut hif_softc) -> i32>, // offset=368
    pub hif_set_grp_intr_affinity: Option<unsafe extern "C" fn(*mut hif_softc, u32, u32, bool)>, // offset=376
    pub hif_affinity_mgr_set_affinity: Option<unsafe extern "C" fn(*mut hif_softc)>, // offset=384
    pub hif_bus_get_device_handle: Option<unsafe extern "C" fn(*mut hif_softc, *mut *mut core::ffi::c_void) -> u32>, // offset=392
}
unsafe impl Sync for hif_bus_ops {}
const _: [(); 400] = [(); core::mem::size_of::<hif_bus_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_bus_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_bus_ops, hif_bus_open)];
const _: [(); 8] = [(); core::mem::offset_of!(hif_bus_ops, hif_bus_close)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_bus_ops, hif_bus_prevent_linkdown)];
const _: [(); 24] = [(); core::mem::offset_of!(hif_bus_ops, hif_reset_soc)];
const _: [(); 32] = [(); core::mem::offset_of!(hif_bus_ops, hif_bus_early_suspend)];
const _: [(); 40] = [(); core::mem::offset_of!(hif_bus_ops, hif_bus_late_resume)];
const _: [(); 48] = [(); core::mem::offset_of!(hif_bus_ops, hif_bus_suspend)];
const _: [(); 56] = [(); core::mem::offset_of!(hif_bus_ops, hif_bus_resume)];
const _: [(); 64] = [(); core::mem::offset_of!(hif_bus_ops, hif_bus_suspend_noirq)];
const _: [(); 72] = [(); core::mem::offset_of!(hif_bus_ops, hif_bus_resume_noirq)];
const _: [(); 80] = [(); core::mem::offset_of!(hif_bus_ops, hif_target_sleep_state_adjust)];
const _: [(); 88] = [(); core::mem::offset_of!(hif_bus_ops, hif_disable_isr)];
const _: [(); 96] = [(); core::mem::offset_of!(hif_bus_ops, hif_nointrs)];
const _: [(); 104] = [(); core::mem::offset_of!(hif_bus_ops, hif_enable_bus)];
const _: [(); 112] = [(); core::mem::offset_of!(hif_bus_ops, hif_disable_bus)];
const _: [(); 120] = [(); core::mem::offset_of!(hif_bus_ops, hif_bus_configure)];
const _: [(); 128] = [(); core::mem::offset_of!(hif_bus_ops, hif_get_config_item)];
const _: [(); 136] = [(); core::mem::offset_of!(hif_bus_ops, hif_set_mailbox_swap)];
const _: [(); 144] = [(); core::mem::offset_of!(hif_bus_ops, hif_claim_device)];
const _: [(); 152] = [(); core::mem::offset_of!(hif_bus_ops, hif_shutdown_device)];
const _: [(); 160] = [(); core::mem::offset_of!(hif_bus_ops, hif_stop)];
const _: [(); 168] = [(); core::mem::offset_of!(hif_bus_ops, hif_cancel_deferred_target_sleep)];
const _: [(); 176] = [(); core::mem::offset_of!(hif_bus_ops, hif_irq_disable)];
const _: [(); 184] = [(); core::mem::offset_of!(hif_bus_ops, hif_irq_enable)];
const _: [(); 192] = [(); core::mem::offset_of!(hif_bus_ops, hif_grp_irq_configure)];
const _: [(); 200] = [(); core::mem::offset_of!(hif_bus_ops, hif_grp_irq_deconfigure)];
const _: [(); 208] = [(); core::mem::offset_of!(hif_bus_ops, hif_dump_registers)];
const _: [(); 216] = [(); core::mem::offset_of!(hif_bus_ops, hif_dump_target_memory)];
const _: [(); 240] = [(); core::mem::offset_of!(hif_bus_ops, hif_ipa_get_ce_resource)];
const _: [(); 248] = [(); core::mem::offset_of!(hif_bus_ops, hif_mask_interrupt_call)];
const _: [(); 256] = [(); core::mem::offset_of!(hif_bus_ops, hif_enable_power_management)];
const _: [(); 264] = [(); core::mem::offset_of!(hif_bus_ops, hif_disable_power_management)];
const _: [(); 272] = [(); core::mem::offset_of!(hif_bus_ops, hif_display_stats)];
const _: [(); 280] = [(); core::mem::offset_of!(hif_bus_ops, hif_clear_stats)];
const _: [(); 288] = [(); core::mem::offset_of!(hif_bus_ops, hif_set_bundle_mode)];
const _: [(); 296] = [(); core::mem::offset_of!(hif_bus_ops, hif_bus_reset_resume)];
const _: [(); 304] = [(); core::mem::offset_of!(hif_bus_ops, hif_map_ce_to_irq)];
const _: [(); 312] = [(); core::mem::offset_of!(hif_bus_ops, hif_addr_in_boundary)];
const _: [(); 328] = [(); core::mem::offset_of!(hif_bus_ops, hif_config_irq_affinity)];
const _: [(); 336] = [(); core::mem::offset_of!(hif_bus_ops, hif_config_irq_by_ceid)];
const _: [(); 344] = [(); core::mem::offset_of!(hif_bus_ops, hif_config_irq_clear_cpu_affinity)];
const _: [(); 352] = [(); core::mem::offset_of!(hif_bus_ops, hif_log_bus_info)];
const _: [(); 360] = [(); core::mem::offset_of!(hif_bus_ops, hif_enable_grp_irqs)];
const _: [(); 368] = [(); core::mem::offset_of!(hif_bus_ops, hif_disable_grp_irqs)];
const _: [(); 376] = [(); core::mem::offset_of!(hif_bus_ops, hif_set_grp_intr_affinity)];
const _: [(); 384] = [(); core::mem::offset_of!(hif_bus_ops, hif_affinity_mgr_set_affinity)];
const _: [(); 392] = [(); core::mem::offset_of!(hif_bus_ops, hif_bus_get_device_handle)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_ce_ring_info {
    pub ring_id: u8, // offset=0
    pub ring_dir: u8, // offset=1
    _pad_0: [u8; 2],
    pub num_entries: u32, // offset=4
    pub entry_size: u32, // offset=8
    _pad_1: [u8; 4],
    pub ring_base_paddr: u64, // offset=16
    pub hp_paddr: u64, // offset=24
    pub tp_paddr: u64, // offset=32
}
unsafe impl Sync for hif_ce_ring_info {}
const _: [(); 40] = [(); core::mem::size_of::<hif_ce_ring_info>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_ce_ring_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_ce_ring_info, ring_id)];
const _: [(); 1] = [(); core::mem::offset_of!(hif_ce_ring_info, ring_dir)];
const _: [(); 4] = [(); core::mem::offset_of!(hif_ce_ring_info, num_entries)];
const _: [(); 8] = [(); core::mem::offset_of!(hif_ce_ring_info, entry_size)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_ce_ring_info, ring_base_paddr)];
const _: [(); 24] = [(); core::mem::offset_of!(hif_ce_ring_info, hp_paddr)];
const _: [(); 32] = [(); core::mem::offset_of!(hif_ce_ring_info, tp_paddr)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_cfg {
    pub ce_status_ring_timer_threshold: u16, // offset=0
    pub ce_status_ring_batch_count_threshold: u8, // offset=2
    pub disable_wake_irq: bool, // offset=3
}
unsafe impl Sync for hif_cfg {}
const _: [(); 4] = [(); core::mem::size_of::<hif_cfg>()];
const _: [(); 2] = [(); core::mem::align_of::<hif_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_cfg, ce_status_ring_timer_threshold)];
const _: [(); 2] = [(); core::mem::offset_of!(hif_cfg, ce_status_ring_batch_count_threshold)];
const _: [(); 3] = [(); core::mem::offset_of!(hif_cfg, disable_wake_irq)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_config_info {
    _pad_0: [u8; 1],
    pub enable_runtime_pm: u8, // offset=1
    _pad_1: [u8; 2],
    pub runtime_pm_delay: u32, // offset=4
    pub rx_softirq_max_yield_duration_ns: u64, // offset=8
}
unsafe impl Sync for hif_config_info {}
const _: [(); 16] = [(); core::mem::size_of::<hif_config_info>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_config_info>()];
const _: [(); 1] = [(); core::mem::offset_of!(hif_config_info, enable_runtime_pm)];
const _: [(); 4] = [(); core::mem::offset_of!(hif_config_info, runtime_pm_delay)];
const _: [(); 8] = [(); core::mem::offset_of!(hif_config_info, rx_softirq_max_yield_duration_ns)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_cpu_affinity {
    pub current_irq_mask: cpumask, // offset=0
    pub wlan_requested_mask: cpumask, // offset=8
    pub walt_taken_mask: cpumask, // offset=16
    pub last_updated: u64, // offset=24
    pub last_affined_away: u64, // offset=32
    pub update_requested: bool, // offset=40
    _pad_0: [u8; 3],
    pub irq: i32, // offset=44
}
unsafe impl Sync for hif_cpu_affinity {}
const _: [(); 48] = [(); core::mem::size_of::<hif_cpu_affinity>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_cpu_affinity>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_cpu_affinity, current_irq_mask)];
const _: [(); 8] = [(); core::mem::offset_of!(hif_cpu_affinity, wlan_requested_mask)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_cpu_affinity, walt_taken_mask)];
const _: [(); 24] = [(); core::mem::offset_of!(hif_cpu_affinity, last_updated)];
const _: [(); 32] = [(); core::mem::offset_of!(hif_cpu_affinity, last_affined_away)];
const _: [(); 40] = [(); core::mem::offset_of!(hif_cpu_affinity, update_requested)];
const _: [(); 44] = [(); core::mem::offset_of!(hif_cpu_affinity, irq)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_direct_link_ce_info {
    pub ce_id: u8, // offset=0
    pub pipe_dir: u8, // offset=1
    _pad_0: [u8; 6],
    pub ring_info: hif_ce_ring_info, // offset=8
}
unsafe impl Sync for hif_direct_link_ce_info {}
const _: [(); 48] = [(); core::mem::size_of::<hif_direct_link_ce_info>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_direct_link_ce_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_direct_link_ce_info, ce_id)];
const _: [(); 1] = [(); core::mem::offset_of!(hif_direct_link_ce_info, pipe_dir)];
const _: [(); 8] = [(); core::mem::offset_of!(hif_direct_link_ce_info, ring_info)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_driver_state_callbacks {
    pub context: *mut core::ffi::c_void, // offset=0
    _pad_0: [u8; 8],
    pub is_recovery_in_progress: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> bool>, // offset=16
    pub is_load_unload_in_progress: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> bool>, // offset=24
    pub is_driver_unloading: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> bool>, // offset=32
    pub is_target_ready: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> bool>, // offset=40
    pub get_bandwidth_level: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=48
    pub prealloc_get_consistent_mem_unaligned: Option<unsafe extern "C" fn(u64, *mut u64, u32) -> *mut core::ffi::c_void>, // offset=56
    pub prealloc_put_consistent_mem_unaligned: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=64
    pub prealloc_get_multi_pages: Option<unsafe extern "C" fn(u32, u64, u16, *mut qdf_mem_multi_page_t, bool)>, // offset=72
    pub prealloc_put_multi_pages: Option<unsafe extern "C" fn(u32, *mut qdf_mem_multi_page_t)>, // offset=80
}
unsafe impl Sync for hif_driver_state_callbacks {}
const _: [(); 88] = [(); core::mem::size_of::<hif_driver_state_callbacks>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_driver_state_callbacks>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_driver_state_callbacks, context)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_driver_state_callbacks, is_recovery_in_progress)];
const _: [(); 24] = [(); core::mem::offset_of!(hif_driver_state_callbacks, is_load_unload_in_progress)];
const _: [(); 32] = [(); core::mem::offset_of!(hif_driver_state_callbacks, is_driver_unloading)];
const _: [(); 40] = [(); core::mem::offset_of!(hif_driver_state_callbacks, is_target_ready)];
const _: [(); 48] = [(); core::mem::offset_of!(hif_driver_state_callbacks, get_bandwidth_level)];
const _: [(); 56] = [(); core::mem::offset_of!(hif_driver_state_callbacks, prealloc_get_consistent_mem_unaligned)];
const _: [(); 64] = [(); core::mem::offset_of!(hif_driver_state_callbacks, prealloc_put_consistent_mem_unaligned)];
const _: [(); 72] = [(); core::mem::offset_of!(hif_driver_state_callbacks, prealloc_get_multi_pages)];
const _: [(); 80] = [(); core::mem::offset_of!(hif_driver_state_callbacks, prealloc_put_multi_pages)];

// kernel-abi | clang sizeof=3464 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_exec_context {
    pub sched_ops: *mut hif_execution_ops, // offset=0
    pub hif: *mut hif_opaque_softc, // offset=8
    pub numirq: u32, // offset=16
    pub irq: [u32; 25], // offset=20
    pub os_irq: [u32; 25], // offset=120
    _pad_0: [u8; 4],
    pub cpumask: cpumask, // offset=224
    pub grp_id: u32, // offset=232
    pub scale_bin_shift: u32, // offset=236
    pub context_name: *const u8, // offset=240
    pub context: *mut core::ffi::c_void, // offset=248
    pub handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, i32) -> u32>, // offset=256
    pub work_complete: Option<unsafe extern "C" fn(*mut hif_exec_context, i32) -> bool>, // offset=264
    pub irq_enable: Option<unsafe extern "C" fn(*mut hif_exec_context)>, // offset=272
    pub irq_disable: Option<unsafe extern "C" fn(*mut hif_exec_context)>, // offset=280
    _pad_1: [u8; 8],
    pub sched_latency_stats: [u64; 8], // offset=296
    _pad_2: [u8; 8],
    pub cpu: u8, // offset=368
    _pad_3: [u8; 7],
    pub stats: [qca_napi_stat; 32], // offset=376
    pub inited: bool, // offset=2680
    pub configured: bool, // offset=2681
    pub irq_requested: bool, // offset=2682
    pub irq_enabled: bool, // offset=2683
    _pad_4: [u8; 4],
    pub irq_lock: qdf_spinlock, // offset=2688
    pub r#type: u32, // offset=2704
    _pad_5: [u8; 4],
    pub poll_start_time: u64, // offset=2712
    pub force_break: bool, // offset=2720
    _pad_6: [u8; 7],
    pub new_cpu_mask: [cpumask; 25], // offset=2728
    pub force_napi_complete: atomic_t, // offset=2928
    _pad_7: [u8; 4],
    pub irq_disabled_start_time: u64, // offset=2936
    pub irq_start_time: u64, // offset=2944
    pub total_irq_time: [u64; 32], // offset=2952
    pub ksoftirqd_time: [u64; 32], // offset=3208
}
unsafe impl Sync for hif_exec_context {}
const _: [(); 3464] = [(); core::mem::size_of::<hif_exec_context>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_exec_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_exec_context, sched_ops)];
const _: [(); 8] = [(); core::mem::offset_of!(hif_exec_context, hif)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_exec_context, numirq)];
const _: [(); 20] = [(); core::mem::offset_of!(hif_exec_context, irq)];
const _: [(); 120] = [(); core::mem::offset_of!(hif_exec_context, os_irq)];
const _: [(); 224] = [(); core::mem::offset_of!(hif_exec_context, cpumask)];
const _: [(); 232] = [(); core::mem::offset_of!(hif_exec_context, grp_id)];
const _: [(); 236] = [(); core::mem::offset_of!(hif_exec_context, scale_bin_shift)];
const _: [(); 240] = [(); core::mem::offset_of!(hif_exec_context, context_name)];
const _: [(); 248] = [(); core::mem::offset_of!(hif_exec_context, context)];
const _: [(); 256] = [(); core::mem::offset_of!(hif_exec_context, handler)];
const _: [(); 264] = [(); core::mem::offset_of!(hif_exec_context, work_complete)];
const _: [(); 272] = [(); core::mem::offset_of!(hif_exec_context, irq_enable)];
const _: [(); 280] = [(); core::mem::offset_of!(hif_exec_context, irq_disable)];
const _: [(); 296] = [(); core::mem::offset_of!(hif_exec_context, sched_latency_stats)];
const _: [(); 368] = [(); core::mem::offset_of!(hif_exec_context, cpu)];
const _: [(); 376] = [(); core::mem::offset_of!(hif_exec_context, stats)];
const _: [(); 2680] = [(); core::mem::offset_of!(hif_exec_context, inited)];
const _: [(); 2681] = [(); core::mem::offset_of!(hif_exec_context, configured)];
const _: [(); 2682] = [(); core::mem::offset_of!(hif_exec_context, irq_requested)];
const _: [(); 2683] = [(); core::mem::offset_of!(hif_exec_context, irq_enabled)];
const _: [(); 2688] = [(); core::mem::offset_of!(hif_exec_context, irq_lock)];
const _: [(); 2704] = [(); core::mem::offset_of!(hif_exec_context, r#type)];
const _: [(); 2712] = [(); core::mem::offset_of!(hif_exec_context, poll_start_time)];
const _: [(); 2720] = [(); core::mem::offset_of!(hif_exec_context, force_break)];
const _: [(); 2728] = [(); core::mem::offset_of!(hif_exec_context, new_cpu_mask)];
const _: [(); 2928] = [(); core::mem::offset_of!(hif_exec_context, force_napi_complete)];
const _: [(); 2936] = [(); core::mem::offset_of!(hif_exec_context, irq_disabled_start_time)];
const _: [(); 2944] = [(); core::mem::offset_of!(hif_exec_context, irq_start_time)];
const _: [(); 2952] = [(); core::mem::offset_of!(hif_exec_context, total_irq_time)];
const _: [(); 3208] = [(); core::mem::offset_of!(hif_exec_context, ksoftirqd_time)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_execution_ops {
    _pad_0: [u8; 8],
    pub schedule: Option<unsafe extern "C" fn(*mut hif_exec_context)>, // offset=8
    _pad_1: [u8; 8],
    pub kill: Option<unsafe extern "C" fn(*mut hif_exec_context)>, // offset=24
}
unsafe impl Sync for hif_execution_ops {}
const _: [(); 32] = [(); core::mem::size_of::<hif_execution_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_execution_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(hif_execution_ops, schedule)];
const _: [(); 24] = [(); core::mem::offset_of!(hif_execution_ops, kill)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_msg_callbacks {
    pub Context: *mut core::ffi::c_void, // offset=0
    pub txCompletionHandler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, u32) -> u32>, // offset=8
    pub rxCompletionHandler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u8) -> u32>, // offset=16
    pub txResourceAvailHandler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u8)>, // offset=24
    pub fwEventHandler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32)>, // offset=32
    pub update_bundle_stats: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u8)>, // offset=40
}
unsafe impl Sync for hif_msg_callbacks {}
const _: [(); 48] = [(); core::mem::size_of::<hif_msg_callbacks>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_msg_callbacks>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_msg_callbacks, Context)];
const _: [(); 8] = [(); core::mem::offset_of!(hif_msg_callbacks, txCompletionHandler)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_msg_callbacks, rxCompletionHandler)];
const _: [(); 24] = [(); core::mem::offset_of!(hif_msg_callbacks, txResourceAvailHandler)];
const _: [(); 32] = [(); core::mem::offset_of!(hif_msg_callbacks, fwEventHandler)];
const _: [(); 40] = [(); core::mem::offset_of!(hif_msg_callbacks, update_bundle_stats)];

// kernel-abi | clang sizeof=3984 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_napi_exec_context {
    pub exec_ctx: hif_exec_context, // offset=0
    pub netdev: *mut net_device, // offset=3464
    pub napi: napi_struct, // offset=3472
}
unsafe impl Sync for hif_napi_exec_context {}
const _: [(); 3984] = [(); core::mem::size_of::<hif_napi_exec_context>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_napi_exec_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_napi_exec_context, exec_ctx)];
const _: [(); 3464] = [(); core::mem::offset_of!(hif_napi_exec_context, netdev)];
const _: [(); 3472] = [(); core::mem::offset_of!(hif_napi_exec_context, napi)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_opaque_softc {
    _empty: [u8; 0],
}
unsafe impl Sync for hif_opaque_softc {}
const _: [(); 0] = [(); core::mem::size_of::<hif_opaque_softc>()];
const _: [(); 1] = [(); core::mem::align_of::<hif_opaque_softc>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_pm_runtime_lock {
    pub list: list_head, // offset=0
    pub active: bool, // offset=16
    _pad_0: [u8; 7],
    pub name: *const u8, // offset=24
}
unsafe impl Sync for hif_pm_runtime_lock {}
const _: [(); 32] = [(); core::mem::size_of::<hif_pm_runtime_lock>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_pm_runtime_lock>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_pm_runtime_lock, list)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_pm_runtime_lock, active)];
const _: [(); 24] = [(); core::mem::offset_of!(hif_pm_runtime_lock, name)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_rtpm_client {
    pub hif_rtpm_cbk: Option<unsafe extern "C" fn()>, // offset=0
    pub active_count: atomic_t, // offset=8
    pub get_count: atomic_t, // offset=12
    pub put_count: atomic_t, // offset=16
    pub last_busy_cnt: u32, // offset=20
    pub get_ts: u64, // offset=24
    pub put_ts: u64, // offset=32
    pub last_busy_ts: u64, // offset=40
}
unsafe impl Sync for hif_rtpm_client {}
const _: [(); 48] = [(); core::mem::size_of::<hif_rtpm_client>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_rtpm_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_rtpm_client, hif_rtpm_cbk)];
const _: [(); 8] = [(); core::mem::offset_of!(hif_rtpm_client, active_count)];
const _: [(); 12] = [(); core::mem::offset_of!(hif_rtpm_client, get_count)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_rtpm_client, put_count)];
const _: [(); 20] = [(); core::mem::offset_of!(hif_rtpm_client, last_busy_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(hif_rtpm_client, get_ts)];
const _: [(); 32] = [(); core::mem::offset_of!(hif_rtpm_client, put_ts)];
const _: [(); 40] = [(); core::mem::offset_of!(hif_rtpm_client, last_busy_ts)];

// kernel-abi | clang sizeof=400 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_rtpm_ctx {
    pub enable_rpm: bool, // offset=0
    _pad_0: [u8; 7],
    pub dev: *mut device, // offset=8
    pub runtime_lock: qdf_spinlock, // offset=16
    pub runtime_suspend_lock: qdf_spinlock, // offset=32
    pub client_count: u32, // offset=48
    _pad_1: [u8; 4],
    pub clients: [*mut hif_rtpm_client; 10], // offset=56
    pub prevent_list_lock: qdf_spinlock, // offset=136
    pub prevent_list: list_head, // offset=152
    pub prevent_cnt: u32, // offset=168
    pub pm_state: atomic_t, // offset=172
    pub pending_job: u64, // offset=176
    pub monitor_wake_intr: atomic_t, // offset=184
    _pad_2: [u8; 4],
    pub stats: hif_rtpm_state_stats, // offset=192
    pub pm_dentry: *mut dentry, // offset=288
    pub cfg_delay: i32, // offset=296
    pub delay: i32, // offset=300
    pub busy_hist: [*mut hif_rtpm_last_busy_hist; 12], // offset=304
}
unsafe impl Sync for hif_rtpm_ctx {}
const _: [(); 400] = [(); core::mem::size_of::<hif_rtpm_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_rtpm_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_rtpm_ctx, enable_rpm)];
const _: [(); 8] = [(); core::mem::offset_of!(hif_rtpm_ctx, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_rtpm_ctx, runtime_lock)];
const _: [(); 32] = [(); core::mem::offset_of!(hif_rtpm_ctx, runtime_suspend_lock)];
const _: [(); 48] = [(); core::mem::offset_of!(hif_rtpm_ctx, client_count)];
const _: [(); 56] = [(); core::mem::offset_of!(hif_rtpm_ctx, clients)];
const _: [(); 136] = [(); core::mem::offset_of!(hif_rtpm_ctx, prevent_list_lock)];
const _: [(); 152] = [(); core::mem::offset_of!(hif_rtpm_ctx, prevent_list)];
const _: [(); 168] = [(); core::mem::offset_of!(hif_rtpm_ctx, prevent_cnt)];
const _: [(); 172] = [(); core::mem::offset_of!(hif_rtpm_ctx, pm_state)];
const _: [(); 176] = [(); core::mem::offset_of!(hif_rtpm_ctx, pending_job)];
const _: [(); 184] = [(); core::mem::offset_of!(hif_rtpm_ctx, monitor_wake_intr)];
const _: [(); 192] = [(); core::mem::offset_of!(hif_rtpm_ctx, stats)];
const _: [(); 288] = [(); core::mem::offset_of!(hif_rtpm_ctx, pm_dentry)];
const _: [(); 296] = [(); core::mem::offset_of!(hif_rtpm_ctx, cfg_delay)];
const _: [(); 300] = [(); core::mem::offset_of!(hif_rtpm_ctx, delay)];
const _: [(); 304] = [(); core::mem::offset_of!(hif_rtpm_ctx, busy_hist)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_rtpm_last_busy_hist {
    pub last_busy_cnt: u64, // offset=0
    pub last_busy_idx: u64, // offset=8
    pub last_busy_ts: [u64; 16], // offset=16
}
unsafe impl Sync for hif_rtpm_last_busy_hist {}
const _: [(); 144] = [(); core::mem::size_of::<hif_rtpm_last_busy_hist>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_rtpm_last_busy_hist>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_rtpm_last_busy_hist, last_busy_cnt)];
const _: [(); 8] = [(); core::mem::offset_of!(hif_rtpm_last_busy_hist, last_busy_idx)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_rtpm_last_busy_hist, last_busy_ts)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_rtpm_state_stats {
    pub resume_count: u32, // offset=0
    pub suspend_count: u32, // offset=4
    pub suspend_err_count: u32, // offset=8
    _pad_0: [u8; 4],
    pub resume_ts: u64, // offset=16
    pub suspend_ts: u64, // offset=24
    pub suspend_err_ts: u64, // offset=32
    pub last_busy_ts: u64, // offset=40
    pub last_busy_id: u32, // offset=48
    _pad_1: [u8; 4],
    pub last_busy_marker: *mut core::ffi::c_void, // offset=56
    pub request_resume_ts: u64, // offset=64
    pub request_resume_id: u64, // offset=72
    pub prevent_suspend: u32, // offset=80
    pub allow_suspend: u32, // offset=84
    pub runtime_get_err: u32, // offset=88
    _pad_2: [u8; 4],
}
unsafe impl Sync for hif_rtpm_state_stats {}
const _: [(); 96] = [(); core::mem::size_of::<hif_rtpm_state_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_rtpm_state_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_rtpm_state_stats, resume_count)];
const _: [(); 4] = [(); core::mem::offset_of!(hif_rtpm_state_stats, suspend_count)];
const _: [(); 8] = [(); core::mem::offset_of!(hif_rtpm_state_stats, suspend_err_count)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_rtpm_state_stats, resume_ts)];
const _: [(); 24] = [(); core::mem::offset_of!(hif_rtpm_state_stats, suspend_ts)];
const _: [(); 32] = [(); core::mem::offset_of!(hif_rtpm_state_stats, suspend_err_ts)];
const _: [(); 40] = [(); core::mem::offset_of!(hif_rtpm_state_stats, last_busy_ts)];
const _: [(); 48] = [(); core::mem::offset_of!(hif_rtpm_state_stats, last_busy_id)];
const _: [(); 56] = [(); core::mem::offset_of!(hif_rtpm_state_stats, last_busy_marker)];
const _: [(); 64] = [(); core::mem::offset_of!(hif_rtpm_state_stats, request_resume_ts)];
const _: [(); 72] = [(); core::mem::offset_of!(hif_rtpm_state_stats, request_resume_id)];
const _: [(); 80] = [(); core::mem::offset_of!(hif_rtpm_state_stats, prevent_suspend)];
const _: [(); 84] = [(); core::mem::offset_of!(hif_rtpm_state_stats, allow_suspend)];
const _: [(); 88] = [(); core::mem::offset_of!(hif_rtpm_state_stats, runtime_get_err)];

// kernel-abi | clang sizeof=25128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_softc {
    pub hif_config: hif_config_info, // offset=0
    pub target_info: hif_target_info, // offset=16
    pub mem: *mut core::ffi::c_void, // offset=40
    pub mem_ce: *mut core::ffi::c_void, // offset=48
    pub mem_cmem: *mut core::ffi::c_void, // offset=56
    pub mem_pmm_base: *mut core::ffi::c_void, // offset=64
    pub bus_type: i32, // offset=72
    _pad_0: [u8; 4],
    pub bus_ops: hif_bus_ops, // offset=80
    pub ce_id_to_state: [*mut core::ffi::c_void; 12], // offset=480
    pub qdf_dev: *mut __qdf_device, // offset=576
    pub hif_init_done: bool, // offset=584
    _pad_1: [u8; 1],
    pub ext_grp_irq_configured: bool, // offset=586
    _pad_2: [u8; 13],
    pub target_status: u32, // offset=600
    _pad_3: [u8; 12],
    pub targetdef: *mut targetdef_s, // offset=616
    _pad_4: [u8; 24],
    pub recovery: bool, // offset=648
    pub notice_send: bool, // offset=649
    _pad_5: [u8; 6],
    pub ce_count: u32, // offset=656
    _pad_6: [u8; 12],
    pub active_tasklet_cnt: atomic_t, // offset=672
    pub active_grp_tasklet_cnt: atomic_t, // offset=676
    pub active_oom_work_cnt: atomic_t, // offset=680
    pub link_suspended: atomic_t, // offset=684
    _pad_7: [u8; 24],
    pub linkstate_vote: i32, // offset=712
    pub fastpath_mode_on: bool, // offset=716
    _pad_8: [u8; 3],
    pub tasklet_from_intr: atomic_t, // offset=720
    pub htc_htt_tx_endpoint: i32, // offset=724
    pub mem_pa: u64, // offset=728
    pub athdiag_procfs_inited: bool, // offset=736
    _pad_9: [u8; 7],
    pub napi_data: qca_napi_data, // offset=744
    pub ce_service_max_yield_time: u64, // offset=2448
    pub ce_service_max_rx_ind_flush: u8, // offset=2456
    _pad_10: [u8; 7],
    pub callbacks: hif_driver_state_callbacks, // offset=2464
    pub hif_con_param: u32, // offset=2552
    _pad_11: [u8; 4],
    pub hal_soc: *mut core::ffi::c_void, // offset=2560
    _pad_12: [u8; 4],
    pub wake_irq: i32, // offset=2572
    pub wake_irq_type: u32, // offset=2576
    _pad_13: [u8; 4],
    pub initial_wakeup_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=2584
    pub initial_wakeup_priv: *mut core::ffi::c_void, // offset=2592
    _pad_14: [u8; 8],
    pub ini_cfg: hif_cfg, // offset=2608
    _pad_15: [u8; 4],
    pub hif_recovery_notifier: qdf_notif_block, // offset=2616
    _pad_16: [u8; 4],
    pub bus_suspended: bool, // offset=2652
    _pad_17: [u8; 11],
    pub prevent_linkdown_lock: qdf_runtime_lock, // offset=2664
    pub sys_pm_state: atomic_t, // offset=2672
    pub dp_ep_vote_access: atomic_t, // offset=2676
    pub ep_vote_access: atomic_t, // offset=2680
    _pad_18: [u8; 184],
    pub affinity_mgr_supported: bool, // offset=2868
    _pad_19: [u8; 3],
    pub time_threshold: u64, // offset=2872
    pub ce_irq_cpu_mask: [hif_cpu_affinity; 12], // offset=2880
    pub irq_cpu_mask: [[hif_cpu_affinity; 25]; 18], // offset=3456
    pub allowed_mask: cpumask, // offset=25056
    _pad_20: [u8; 40],
    pub dl_recv_pipe_num: i32, // offset=25104
    _pad_21: [u8; 12],
    pub is_load_balance_enabled: bool, // offset=25120
    _pad_22: [u8; 7],
}
unsafe impl Sync for hif_softc {}
impl hif_softc {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_osc(this: *mut Self) -> *mut hif_opaque_softc {
        (this as *mut u8).add(0) as *mut hif_opaque_softc
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_osc(this: *const Self) -> hif_opaque_softc {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const hif_opaque_softc)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_osc(this: *mut Self, __val: hif_opaque_softc) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut hif_opaque_softc, __val);
    }
}
const _: [(); 25128] = [(); core::mem::size_of::<hif_softc>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_softc>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_softc, hif_config)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_softc, target_info)];
const _: [(); 40] = [(); core::mem::offset_of!(hif_softc, mem)];
const _: [(); 48] = [(); core::mem::offset_of!(hif_softc, mem_ce)];
const _: [(); 56] = [(); core::mem::offset_of!(hif_softc, mem_cmem)];
const _: [(); 64] = [(); core::mem::offset_of!(hif_softc, mem_pmm_base)];
const _: [(); 72] = [(); core::mem::offset_of!(hif_softc, bus_type)];
const _: [(); 80] = [(); core::mem::offset_of!(hif_softc, bus_ops)];
const _: [(); 480] = [(); core::mem::offset_of!(hif_softc, ce_id_to_state)];
const _: [(); 576] = [(); core::mem::offset_of!(hif_softc, qdf_dev)];
const _: [(); 584] = [(); core::mem::offset_of!(hif_softc, hif_init_done)];
const _: [(); 586] = [(); core::mem::offset_of!(hif_softc, ext_grp_irq_configured)];
const _: [(); 600] = [(); core::mem::offset_of!(hif_softc, target_status)];
const _: [(); 616] = [(); core::mem::offset_of!(hif_softc, targetdef)];
const _: [(); 648] = [(); core::mem::offset_of!(hif_softc, recovery)];
const _: [(); 649] = [(); core::mem::offset_of!(hif_softc, notice_send)];
const _: [(); 656] = [(); core::mem::offset_of!(hif_softc, ce_count)];
const _: [(); 672] = [(); core::mem::offset_of!(hif_softc, active_tasklet_cnt)];
const _: [(); 676] = [(); core::mem::offset_of!(hif_softc, active_grp_tasklet_cnt)];
const _: [(); 680] = [(); core::mem::offset_of!(hif_softc, active_oom_work_cnt)];
const _: [(); 684] = [(); core::mem::offset_of!(hif_softc, link_suspended)];
const _: [(); 712] = [(); core::mem::offset_of!(hif_softc, linkstate_vote)];
const _: [(); 716] = [(); core::mem::offset_of!(hif_softc, fastpath_mode_on)];
const _: [(); 720] = [(); core::mem::offset_of!(hif_softc, tasklet_from_intr)];
const _: [(); 724] = [(); core::mem::offset_of!(hif_softc, htc_htt_tx_endpoint)];
const _: [(); 728] = [(); core::mem::offset_of!(hif_softc, mem_pa)];
const _: [(); 736] = [(); core::mem::offset_of!(hif_softc, athdiag_procfs_inited)];
const _: [(); 744] = [(); core::mem::offset_of!(hif_softc, napi_data)];
const _: [(); 2448] = [(); core::mem::offset_of!(hif_softc, ce_service_max_yield_time)];
const _: [(); 2456] = [(); core::mem::offset_of!(hif_softc, ce_service_max_rx_ind_flush)];
const _: [(); 2464] = [(); core::mem::offset_of!(hif_softc, callbacks)];
const _: [(); 2552] = [(); core::mem::offset_of!(hif_softc, hif_con_param)];
const _: [(); 2560] = [(); core::mem::offset_of!(hif_softc, hal_soc)];
const _: [(); 2572] = [(); core::mem::offset_of!(hif_softc, wake_irq)];
const _: [(); 2576] = [(); core::mem::offset_of!(hif_softc, wake_irq_type)];
const _: [(); 2584] = [(); core::mem::offset_of!(hif_softc, initial_wakeup_cb)];
const _: [(); 2592] = [(); core::mem::offset_of!(hif_softc, initial_wakeup_priv)];
const _: [(); 2608] = [(); core::mem::offset_of!(hif_softc, ini_cfg)];
const _: [(); 2616] = [(); core::mem::offset_of!(hif_softc, hif_recovery_notifier)];
const _: [(); 2652] = [(); core::mem::offset_of!(hif_softc, bus_suspended)];
const _: [(); 2664] = [(); core::mem::offset_of!(hif_softc, prevent_linkdown_lock)];
const _: [(); 2672] = [(); core::mem::offset_of!(hif_softc, sys_pm_state)];
const _: [(); 2676] = [(); core::mem::offset_of!(hif_softc, dp_ep_vote_access)];
const _: [(); 2680] = [(); core::mem::offset_of!(hif_softc, ep_vote_access)];
const _: [(); 2868] = [(); core::mem::offset_of!(hif_softc, affinity_mgr_supported)];
const _: [(); 2872] = [(); core::mem::offset_of!(hif_softc, time_threshold)];
const _: [(); 2880] = [(); core::mem::offset_of!(hif_softc, ce_irq_cpu_mask)];
const _: [(); 3456] = [(); core::mem::offset_of!(hif_softc, irq_cpu_mask)];
const _: [(); 25056] = [(); core::mem::offset_of!(hif_softc, allowed_mask)];
const _: [(); 25104] = [(); core::mem::offset_of!(hif_softc, dl_recv_pipe_num)];
const _: [(); 25120] = [(); core::mem::offset_of!(hif_softc, is_load_balance_enabled)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_target_info {
    pub target_version: u32, // offset=0
    pub target_type: u32, // offset=4
    pub target_revision: u32, // offset=8
    pub soc_version: u32, // offset=12
    pub hw_name: *mut u8, // offset=16
}
unsafe impl Sync for hif_target_info {}
const _: [(); 24] = [(); core::mem::size_of::<hif_target_info>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_target_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_target_info, target_version)];
const _: [(); 4] = [(); core::mem::offset_of!(hif_target_info, target_type)];
const _: [(); 8] = [(); core::mem::offset_of!(hif_target_info, target_revision)];
const _: [(); 12] = [(); core::mem::offset_of!(hif_target_info, soc_version)];
const _: [(); 16] = [(); core::mem::offset_of!(hif_target_info, hw_name)];

// kernel-abi | clang sizeof=3504 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_tasklet_exec_context {
    pub exec_ctx: hif_exec_context, // offset=0
    pub tasklet: tasklet_struct, // offset=3464
}
unsafe impl Sync for hif_tasklet_exec_context {}
const _: [(); 3504] = [(); core::mem::size_of::<hif_tasklet_exec_context>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_tasklet_exec_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(hif_tasklet_exec_context, exec_ctx)];
const _: [(); 3464] = [(); core::mem::offset_of!(hif_tasklet_exec_context, tasklet)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hlist_head {
    pub first: *mut hlist_node, // offset=0
}
unsafe impl Sync for hlist_head {}
const _: [(); 8] = [(); core::mem::size_of::<hlist_head>()];
const _: [(); 8] = [(); core::mem::align_of::<hlist_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(hlist_head, first)];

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

// kernel-abi | clang sizeof=18 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct host_event_wlan_eapol {
    pub event_sub_type: u8, // offset=0
    pub eapol_packet_type: u8, // offset=1
    pub eapol_key_info: u16, // offset=2
    pub eapol_rate: u16, // offset=4
    pub dest_addr: [u8; 6], // offset=6
    pub src_addr: [u8; 6], // offset=12
}
unsafe impl Sync for host_event_wlan_eapol {}
const _: [(); 18] = [(); core::mem::size_of::<host_event_wlan_eapol>()];
const _: [(); 2] = [(); core::mem::align_of::<host_event_wlan_eapol>()];
const _: [(); 0] = [(); core::mem::offset_of!(host_event_wlan_eapol, event_sub_type)];
const _: [(); 1] = [(); core::mem::offset_of!(host_event_wlan_eapol, eapol_packet_type)];
const _: [(); 2] = [(); core::mem::offset_of!(host_event_wlan_eapol, eapol_key_info)];
const _: [(); 4] = [(); core::mem::offset_of!(host_event_wlan_eapol, eapol_rate)];
const _: [(); 6] = [(); core::mem::offset_of!(host_event_wlan_eapol, dest_addr)];
const _: [(); 12] = [(); core::mem::offset_of!(host_event_wlan_eapol, src_addr)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct htc_endpoint_credit_dist {
    _pad_0: [u8; 80],
}
unsafe impl Sync for htc_endpoint_credit_dist {}
const _: [(); 80] = [(); core::mem::size_of::<htc_endpoint_credit_dist>()];
const _: [(); 8] = [(); core::mem::align_of::<htc_endpoint_credit_dist>()];

// kernel-abi | clang sizeof=88 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct htc_endpoint_stats {
    _pad_0: [u8; 88],
}
unsafe impl Sync for htc_endpoint_stats {}
const _: [(); 88] = [(); core::mem::size_of::<htc_endpoint_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<htc_endpoint_stats>()];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct htc_ep_callbacks {
    pub pContext: *mut core::ffi::c_void, // offset=0
    pub EpTxComplete: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET)>, // offset=8
    pub EpRecv: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET)>, // offset=16
    _pad_0: [u8; 8],
    pub EpSendFull: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET) -> u32>, // offset=32
    _pad_1: [u8; 24],
    pub ep_resume_tx_queue: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=64
    pub ep_padding_credit_update: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32>, // offset=72
    _pad_2: [u8; 8],
    pub ep_log_pkt: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET)>, // offset=88
}
unsafe impl Sync for htc_ep_callbacks {}
const _: [(); 96] = [(); core::mem::size_of::<htc_ep_callbacks>()];
const _: [(); 8] = [(); core::mem::align_of::<htc_ep_callbacks>()];
const _: [(); 0] = [(); core::mem::offset_of!(htc_ep_callbacks, pContext)];
const _: [(); 8] = [(); core::mem::offset_of!(htc_ep_callbacks, EpTxComplete)];
const _: [(); 16] = [(); core::mem::offset_of!(htc_ep_callbacks, EpRecv)];
const _: [(); 32] = [(); core::mem::offset_of!(htc_ep_callbacks, EpSendFull)];
const _: [(); 64] = [(); core::mem::offset_of!(htc_ep_callbacks, ep_resume_tx_queue)];
const _: [(); 72] = [(); core::mem::offset_of!(htc_ep_callbacks, ep_padding_credit_update)];
const _: [(); 88] = [(); core::mem::offset_of!(htc_ep_callbacks, ep_log_pkt)];

// module-local | clang sizeof=26 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct htc_hang_data_fixed_param {
    pub tlv_header: u16, // offset=0
    pub credit_hist: HTC_CREDIT_HISTORY, // offset=2
}
unsafe impl Sync for htc_hang_data_fixed_param {}
const _: [(); 26] = [(); core::mem::size_of::<htc_hang_data_fixed_param>()];
const _: [(); 1] = [(); core::mem::align_of::<htc_hang_data_fixed_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(htc_hang_data_fixed_param, tlv_header)];
const _: [(); 2] = [(); core::mem::offset_of!(htc_hang_data_fixed_param, credit_hist)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct htc_init_info {
    pub pContext: *mut core::ffi::c_void, // offset=0
    pub TargetFailure: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32)>, // offset=8
    pub TargetSendSuspendComplete: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool, u16)>, // offset=16
    pub target_initial_wakeup_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=24
    pub target_psoc: *mut core::ffi::c_void, // offset=32
    pub cfg_wmi_credit_cnt: u32, // offset=40
    pub htc_ready_timeout_ms: u32, // offset=44
}
unsafe impl Sync for htc_init_info {}
const _: [(); 48] = [(); core::mem::size_of::<htc_init_info>()];
const _: [(); 8] = [(); core::mem::align_of::<htc_init_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(htc_init_info, pContext)];
const _: [(); 8] = [(); core::mem::offset_of!(htc_init_info, TargetFailure)];
const _: [(); 16] = [(); core::mem::offset_of!(htc_init_info, TargetSendSuspendComplete)];
const _: [(); 24] = [(); core::mem::offset_of!(htc_init_info, target_initial_wakeup_cb)];
const _: [(); 32] = [(); core::mem::offset_of!(htc_init_info, target_psoc)];
const _: [(); 40] = [(); core::mem::offset_of!(htc_init_info, cfg_wmi_credit_cnt)];
const _: [(); 44] = [(); core::mem::offset_of!(htc_init_info, htc_ready_timeout_ms)];

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct htc_service_connect_req {
    pub service_id: u16, // offset=0
    pub ConnectionFlags: u16, // offset=2
    _pad_0: [u8; 4],
    pub pMetaData: *mut u8, // offset=8
    pub MetaDataLength: u8, // offset=16
    _pad_1: [u8; 7],
    pub EpCallbacks: htc_ep_callbacks, // offset=24
    pub MaxSendQueueDepth: i32, // offset=120
    _pad_2: [u8; 12],
}
unsafe impl Sync for htc_service_connect_req {}
const _: [(); 136] = [(); core::mem::size_of::<htc_service_connect_req>()];
const _: [(); 8] = [(); core::mem::align_of::<htc_service_connect_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(htc_service_connect_req, service_id)];
const _: [(); 2] = [(); core::mem::offset_of!(htc_service_connect_req, ConnectionFlags)];
const _: [(); 8] = [(); core::mem::offset_of!(htc_service_connect_req, pMetaData)];
const _: [(); 16] = [(); core::mem::offset_of!(htc_service_connect_req, MetaDataLength)];
const _: [(); 24] = [(); core::mem::offset_of!(htc_service_connect_req, EpCallbacks)];
const _: [(); 120] = [(); core::mem::offset_of!(htc_service_connect_req, MaxSendQueueDepth)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct htc_service_connect_resp {
    pub pMetaData: *mut u8, // offset=0
    pub BufferLength: u8, // offset=8
    pub ActualLength: u8, // offset=9
    _pad_0: [u8; 2],
    pub Endpoint: i32, // offset=12
    pub MaxMsgLength: u32, // offset=16
    pub ConnectRespCode: u8, // offset=20
    _pad_1: [u8; 3],
}
unsafe impl Sync for htc_service_connect_resp {}
const _: [(); 24] = [(); core::mem::size_of::<htc_service_connect_resp>()];
const _: [(); 8] = [(); core::mem::align_of::<htc_service_connect_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(htc_service_connect_resp, pMetaData)];
const _: [(); 8] = [(); core::mem::offset_of!(htc_service_connect_resp, BufferLength)];
const _: [(); 9] = [(); core::mem::offset_of!(htc_service_connect_resp, ActualLength)];
const _: [(); 12] = [(); core::mem::offset_of!(htc_service_connect_resp, Endpoint)];
const _: [(); 16] = [(); core::mem::offset_of!(htc_service_connect_resp, MaxMsgLength)];
const _: [(); 20] = [(); core::mem::offset_of!(htc_service_connect_resp, ConnectRespCode)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct htc_service_tx_credit_allocation {
    pub service_id: u16, // offset=0
    pub CreditAllocation: u8, // offset=2
    _pad_0: [u8; 1],
}
unsafe impl Sync for htc_service_tx_credit_allocation {}
const _: [(); 4] = [(); core::mem::size_of::<htc_service_tx_credit_allocation>()];
const _: [(); 2] = [(); core::mem::align_of::<htc_service_tx_credit_allocation>()];
const _: [(); 0] = [(); core::mem::offset_of!(htc_service_tx_credit_allocation, service_id)];
const _: [(); 2] = [(); core::mem::offset_of!(htc_service_tx_credit_allocation, CreditAllocation)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct htc_tx_packet_info {
    pub Tag: u16, // offset=0
    _pad_0: [u8; 2],
    pub CreditsUsed: i32, // offset=4
    pub SendFlags: u8, // offset=8
    _pad_1: [u8; 3],
    pub SeqNo: i32, // offset=12
    pub Flags: u32, // offset=16
}
unsafe impl Sync for htc_tx_packet_info {}
const _: [(); 20] = [(); core::mem::size_of::<htc_tx_packet_info>()];
const _: [(); 4] = [(); core::mem::align_of::<htc_tx_packet_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(htc_tx_packet_info, Tag)];
const _: [(); 4] = [(); core::mem::offset_of!(htc_tx_packet_info, CreditsUsed)];
const _: [(); 8] = [(); core::mem::offset_of!(htc_tx_packet_info, SendFlags)];
const _: [(); 12] = [(); core::mem::offset_of!(htc_tx_packet_info, SeqNo)];
const _: [(); 16] = [(); core::mem::offset_of!(htc_tx_packet_info, Flags)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct if_mgr_event_data {
    _pad_0: [u8; 56],
}
unsafe impl Sync for if_mgr_event_data {}
const _: [(); 56] = [(); core::mem::size_of::<if_mgr_event_data>()];
const _: [(); 8] = [(); core::mem::align_of::<if_mgr_event_data>()];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct in6_addr {
    pub in6_u: __anon_rec_caa1bdb3535e, // offset=0
}
unsafe impl Sync for in6_addr {}
const _: [(); 16] = [(); core::mem::size_of::<in6_addr>()];
const _: [(); 4] = [(); core::mem::align_of::<in6_addr>()];
const _: [(); 0] = [(); core::mem::offset_of!(in6_addr, in6_u)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct infra_cp_stats_cmd_info {
    pub stats_id: u32, // offset=0
    pub action: u32, // offset=4
    pub request_cookie: *mut core::ffi::c_void, // offset=8
    _pad_0: [u8; 4],
    pub num_pdev_ids: u32, // offset=20
    _pad_1: [u8; 4],
    pub num_vdev_ids: u32, // offset=28
    pub vdev_id: [u32; 1], // offset=32
    pub num_mac_addr_list: u32, // offset=36
    pub peer_mac_addr: [[u8; 6]; 1], // offset=40
    _pad_2: [u8; 2],
    pub dialog_id: u32, // offset=48
    _pad_3: [u8; 4],
    pub infra_cp_stats_resp_cb: Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>, // offset=56
    _pad_4: [u8; 8],
}
unsafe impl Sync for infra_cp_stats_cmd_info {}
const _: [(); 72] = [(); core::mem::size_of::<infra_cp_stats_cmd_info>()];
const _: [(); 8] = [(); core::mem::align_of::<infra_cp_stats_cmd_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(infra_cp_stats_cmd_info, stats_id)];
const _: [(); 4] = [(); core::mem::offset_of!(infra_cp_stats_cmd_info, action)];
const _: [(); 8] = [(); core::mem::offset_of!(infra_cp_stats_cmd_info, request_cookie)];
const _: [(); 20] = [(); core::mem::offset_of!(infra_cp_stats_cmd_info, num_pdev_ids)];
const _: [(); 28] = [(); core::mem::offset_of!(infra_cp_stats_cmd_info, num_vdev_ids)];
const _: [(); 32] = [(); core::mem::offset_of!(infra_cp_stats_cmd_info, vdev_id)];
const _: [(); 36] = [(); core::mem::offset_of!(infra_cp_stats_cmd_info, num_mac_addr_list)];
const _: [(); 40] = [(); core::mem::offset_of!(infra_cp_stats_cmd_info, peer_mac_addr)];
const _: [(); 48] = [(); core::mem::offset_of!(infra_cp_stats_cmd_info, dialog_id)];
const _: [(); 56] = [(); core::mem::offset_of!(infra_cp_stats_cmd_info, infra_cp_stats_resp_cb)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct infra_cp_stats_event {
    pub action: u32, // offset=0
    pub request_id: u32, // offset=4
    pub status: u32, // offset=8
    pub num_twt_infra_cp_stats: u32, // offset=12
    pub twt_infra_cp_stats: *mut twt_infra_cp_stats_event, // offset=16
    pub bmiss_infra_cp_stats: *mut bmiss_infra_cp_stats_event, // offset=24
    pub sta_stats: *mut cp_sta_stats, // offset=32
}
unsafe impl Sync for infra_cp_stats_event {}
const _: [(); 40] = [(); core::mem::size_of::<infra_cp_stats_event>()];
const _: [(); 8] = [(); core::mem::align_of::<infra_cp_stats_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(infra_cp_stats_event, action)];
const _: [(); 4] = [(); core::mem::offset_of!(infra_cp_stats_event, request_id)];
const _: [(); 8] = [(); core::mem::offset_of!(infra_cp_stats_event, status)];
const _: [(); 12] = [(); core::mem::offset_of!(infra_cp_stats_event, num_twt_infra_cp_stats)];
const _: [(); 16] = [(); core::mem::offset_of!(infra_cp_stats_event, twt_infra_cp_stats)];
const _: [(); 24] = [(); core::mem::offset_of!(infra_cp_stats_event, bmiss_infra_cp_stats)];
const _: [(); 32] = [(); core::mem::offset_of!(infra_cp_stats_event, sta_stats)];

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct interop_issues_ap_psoc_priv_obj {
    pub lock: qdf_spinlock, // offset=0
    _pad_0: [u8; 8],
    pub cbs: wlan_interop_issues_ap_callbacks, // offset=24
    pub tx_ops: wlan_interop_issues_ap_tx_ops, // offset=32
}
unsafe impl Sync for interop_issues_ap_psoc_priv_obj {}
const _: [(); 40] = [(); core::mem::size_of::<interop_issues_ap_psoc_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<interop_issues_ap_psoc_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(interop_issues_ap_psoc_priv_obj, lock)];
const _: [(); 24] = [(); core::mem::offset_of!(interop_issues_ap_psoc_priv_obj, cbs)];
const _: [(); 32] = [(); core::mem::offset_of!(interop_issues_ap_psoc_priv_obj, tx_ops)];

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kernel_cpustat {
    _pad_0: [u8; 56],
    pub cpustat: [u64; 10], // offset=56
}
unsafe impl Sync for kernel_cpustat {}
const _: [(); 136] = [(); core::mem::size_of::<kernel_cpustat>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_cpustat>()];
const _: [(); 56] = [(); core::mem::offset_of!(kernel_cpustat, cpustat)];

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

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct link_monitoring {
    pub enabled: u8, // offset=0
    _pad_0: [u8; 3],
    pub rx_linkspeed_threshold: u32, // offset=4
    pub is_rx_linkspeed_good: u8, // offset=8
    _pad_1: [u8; 3],
}
unsafe impl Sync for link_monitoring {}
const _: [(); 12] = [(); core::mem::size_of::<link_monitoring>()];
const _: [(); 4] = [(); core::mem::align_of::<link_monitoring>()];
const _: [(); 0] = [(); core::mem::offset_of!(link_monitoring, enabled)];
const _: [(); 4] = [(); core::mem::offset_of!(link_monitoring, rx_linkspeed_threshold)];
const _: [(); 8] = [(); core::mem::offset_of!(link_monitoring, is_rx_linkspeed_good)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct list_head {
    pub next: *mut list_head, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct medium_assess_data {
    pub part1_valid: bool, // offset=0
    _pad_0: [u8; 3],
    pub cycle_count: u32, // offset=4
    pub rx_clear_count: u32, // offset=8
    pub tx_frame_count: u32, // offset=12
    pub part2_valid: bool, // offset=16
    _pad_1: [u8; 3],
    pub my_rx_count: u32, // offset=20
}
unsafe impl Sync for medium_assess_data {}
const _: [(); 24] = [(); core::mem::size_of::<medium_assess_data>()];
const _: [(); 4] = [(); core::mem::align_of::<medium_assess_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(medium_assess_data, part1_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(medium_assess_data, cycle_count)];
const _: [(); 8] = [(); core::mem::offset_of!(medium_assess_data, rx_clear_count)];
const _: [(); 12] = [(); core::mem::offset_of!(medium_assess_data, tx_frame_count)];
const _: [(); 16] = [(); core::mem::offset_of!(medium_assess_data, part2_valid)];
const _: [(); 20] = [(); core::mem::offset_of!(medium_assess_data, my_rx_count)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mib_stats_metrics {
    _pad_0: [u8; 176],
}
unsafe impl Sync for mib_stats_metrics {}
const _: [(); 176] = [(); core::mem::size_of::<mib_stats_metrics>()];
const _: [(); 8] = [(); core::mem::align_of::<mib_stats_metrics>()];

// kernel-abi | clang sizeof=24992 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mlme_legacy_priv {
    _pad_0: [u8; 24764],
    pub mac_id: u32, // offset=24764
    _pad_1: [u8; 224],
}
unsafe impl Sync for mlme_legacy_priv {}
const _: [(); 24992] = [(); core::mem::size_of::<mlme_legacy_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<mlme_legacy_priv>()];
const _: [(); 24764] = [(); core::mem::offset_of!(mlme_legacy_priv, mac_id)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlme_twt_ops {
    pub mlme_twt_enable_complete_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_enable_complete_event_param, *mut core::ffi::c_void) -> u32>, // offset=0
    pub mlme_twt_disable_complete_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_disable_complete_event_param, *mut core::ffi::c_void) -> u32>, // offset=8
    pub mlme_twt_ack_complete_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_ack_complete_event_param, *mut core::ffi::c_void) -> u32>, // offset=16
    pub mlme_twt_setup_complete_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_add_dialog_complete_event, bool) -> u32>, // offset=24
    pub mlme_twt_teardown_complete_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_del_dialog_complete_event_param) -> u32>, // offset=32
    pub mlme_twt_pause_complete_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_pause_dialog_complete_event_param) -> u32>, // offset=40
    pub mlme_twt_resume_complete_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_resume_dialog_complete_event_param) -> u32>, // offset=48
    pub mlme_twt_nudge_complete_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_nudge_dialog_complete_event_param) -> u32>, // offset=56
    pub mlme_twt_notify_complete_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_notify_event_param) -> u32>, // offset=64
    pub mlme_twt_vdev_create_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> u32>, // offset=72
    pub mlme_twt_vdev_destroy_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> u32>, // offset=80
}
unsafe impl Sync for mlme_twt_ops {}
const _: [(); 88] = [(); core::mem::size_of::<mlme_twt_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<mlme_twt_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlme_twt_ops, mlme_twt_enable_complete_cb)];
const _: [(); 8] = [(); core::mem::offset_of!(mlme_twt_ops, mlme_twt_disable_complete_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(mlme_twt_ops, mlme_twt_ack_complete_cb)];
const _: [(); 24] = [(); core::mem::offset_of!(mlme_twt_ops, mlme_twt_setup_complete_cb)];
const _: [(); 32] = [(); core::mem::offset_of!(mlme_twt_ops, mlme_twt_teardown_complete_cb)];
const _: [(); 40] = [(); core::mem::offset_of!(mlme_twt_ops, mlme_twt_pause_complete_cb)];
const _: [(); 48] = [(); core::mem::offset_of!(mlme_twt_ops, mlme_twt_resume_complete_cb)];
const _: [(); 56] = [(); core::mem::offset_of!(mlme_twt_ops, mlme_twt_nudge_complete_cb)];
const _: [(); 64] = [(); core::mem::offset_of!(mlme_twt_ops, mlme_twt_notify_complete_cb)];
const _: [(); 72] = [(); core::mem::offset_of!(mlme_twt_ops, mlme_twt_vdev_create_cb)];
const _: [(); 80] = [(); core::mem::offset_of!(mlme_twt_ops, mlme_twt_vdev_destroy_cb)];

// kernel-abi | clang sizeof=3 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_stats_vdev_params {
    pub ml_vdev_count: u8, // offset=0
    pub ml_vdev_id: [u8; 2], // offset=1
}
unsafe impl Sync for mlo_stats_vdev_params {}
const _: [(); 3] = [(); core::mem::size_of::<mlo_stats_vdev_params>()];
const _: [(); 1] = [(); core::mem::align_of::<mlo_stats_vdev_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_stats_vdev_params, ml_vdev_count)];
const _: [(); 1] = [(); core::mem::offset_of!(mlo_stats_vdev_params, ml_vdev_id)];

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

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_callbacks {
    pub os_if_nan_event_handler: Option<unsafe extern "C" fn(*mut nan_event_params)>, // offset=0
    pub os_if_ndp_event_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_vdev, u32, *mut core::ffi::c_void)>, // offset=8
    pub ucfg_nan_request_process_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=16
    pub ndi_open: Option<unsafe extern "C" fn(*const u8, bool) -> i32>, // offset=24
    pub ndi_set_mode: Option<unsafe extern "C" fn(*const u8) -> i32>, // offset=32
    pub ndi_start: Option<unsafe extern "C" fn(*const u8, u16) -> i32>, // offset=40
    pub ndi_close: Option<unsafe extern "C" fn(u8)>, // offset=48
    pub ndi_delete: Option<unsafe extern "C" fn(u8, *const u8, u16) -> i32>, // offset=56
    pub drv_ndi_create_rsp_handler: Option<unsafe extern "C" fn(u8, *mut nan_datapath_inf_create_rsp)>, // offset=64
    pub drv_ndi_delete_rsp_handler: Option<unsafe extern "C" fn(u8)>, // offset=72
    pub new_peer_ind: Option<unsafe extern "C" fn(u8, u16, *mut qdf_mac_addr, bool) -> i32>, // offset=80
    pub add_ndi_peer: Option<unsafe extern "C" fn(u32, qdf_mac_addr) -> u32>, // offset=88
    pub peer_departed_ind: Option<unsafe extern "C" fn(u8, u16, *mut qdf_mac_addr, bool)>, // offset=96
    pub ndp_delete_peers: Option<unsafe extern "C" fn(*mut peer_nan_datapath_map, u8)>, // offset=104
    pub delete_peers_by_addr: Option<unsafe extern "C" fn(u8, qdf_mac_addr)>, // offset=112
    pub update_ndi_conn: Option<unsafe extern "C" fn(u8, *mut nan_datapath_channel_info) -> u32>, // offset=120
    pub nan_concurrency_update: Option<unsafe extern "C" fn()>, // offset=128
    pub set_mc_list: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev)>, // offset=136
    pub nan_sr_concurrency_update: Option<unsafe extern "C" fn(*mut nan_event_params)>, // offset=144
    pub pasn_peer_ops: nan_pasn_peer_ops, // offset=152
}
unsafe impl Sync for nan_callbacks {}
const _: [(); 184] = [(); core::mem::size_of::<nan_callbacks>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_callbacks>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_callbacks, os_if_nan_event_handler)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_callbacks, os_if_ndp_event_handler)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_callbacks, ucfg_nan_request_process_cb)];
const _: [(); 24] = [(); core::mem::offset_of!(nan_callbacks, ndi_open)];
const _: [(); 32] = [(); core::mem::offset_of!(nan_callbacks, ndi_set_mode)];
const _: [(); 40] = [(); core::mem::offset_of!(nan_callbacks, ndi_start)];
const _: [(); 48] = [(); core::mem::offset_of!(nan_callbacks, ndi_close)];
const _: [(); 56] = [(); core::mem::offset_of!(nan_callbacks, ndi_delete)];
const _: [(); 64] = [(); core::mem::offset_of!(nan_callbacks, drv_ndi_create_rsp_handler)];
const _: [(); 72] = [(); core::mem::offset_of!(nan_callbacks, drv_ndi_delete_rsp_handler)];
const _: [(); 80] = [(); core::mem::offset_of!(nan_callbacks, new_peer_ind)];
const _: [(); 88] = [(); core::mem::offset_of!(nan_callbacks, add_ndi_peer)];
const _: [(); 96] = [(); core::mem::offset_of!(nan_callbacks, peer_departed_ind)];
const _: [(); 104] = [(); core::mem::offset_of!(nan_callbacks, ndp_delete_peers)];
const _: [(); 112] = [(); core::mem::offset_of!(nan_callbacks, delete_peers_by_addr)];
const _: [(); 120] = [(); core::mem::offset_of!(nan_callbacks, update_ndi_conn)];
const _: [(); 128] = [(); core::mem::offset_of!(nan_callbacks, nan_concurrency_update)];
const _: [(); 136] = [(); core::mem::offset_of!(nan_callbacks, set_mc_list)];
const _: [(); 144] = [(); core::mem::offset_of!(nan_callbacks, nan_sr_concurrency_update)];
const _: [(); 152] = [(); core::mem::offset_of!(nan_callbacks, pasn_peer_ops)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_cfg_params {
    _pad_0: [u8; 4],
    pub ndp_inactivity_timeout: u16, // offset=4
    pub ndp_keep_alive_period: u16, // offset=6
    pub max_ndp_sessions: u32, // offset=8
    pub max_ndi: u32, // offset=12
    pub nan_feature_config: u32, // offset=16
    pub nan_config: u32, // offset=20
}
unsafe impl Sync for nan_cfg_params {}
impl nan_cfg_params {
    #[inline(always)]
    pub const unsafe fn __bf_get_disable_6g_nan(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_disable_6g_nan(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_dp_enable(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_dp_enable(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_enable(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_enable(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_enable_nan_eht_cap(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_enable_nan_eht_cap(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_nan_separate_iface_support(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_nan_separate_iface_support(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_ndi_mac_randomize(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_ndi_mac_randomize(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_prefer_nan_chan_for_p2p(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_prefer_nan_chan_for_p2p(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_reserved(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 22) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 22) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 22) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 3 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_support_mp0_discovery(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_support_mp0_discovery(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_support_sta_p2p_ndp(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_support_sta_p2p_ndp(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_support_sta_sap_ndp(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_support_sta_sap_ndp(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
const _: [(); 24] = [(); core::mem::size_of::<nan_cfg_params>()];
const _: [(); 4] = [(); core::mem::align_of::<nan_cfg_params>()];
const _: [(); 4] = [(); core::mem::offset_of!(nan_cfg_params, ndp_inactivity_timeout)];
const _: [(); 6] = [(); core::mem::offset_of!(nan_cfg_params, ndp_keep_alive_period)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_cfg_params, max_ndp_sessions)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_cfg_params, max_ndi)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_cfg_params, nan_feature_config)];
const _: [(); 20] = [(); core::mem::offset_of!(nan_cfg_params, nan_config)];

// kernel-abi | clang sizeof=260 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_app_info {
    pub ndp_app_info_len: u32, // offset=0
    pub ndp_app_info: [u8; 255], // offset=4
    _pad_0: [u8; 1],
}
unsafe impl Sync for nan_datapath_app_info {}
const _: [(); 260] = [(); core::mem::size_of::<nan_datapath_app_info>()];
const _: [(); 4] = [(); core::mem::align_of::<nan_datapath_app_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_app_info, ndp_app_info_len)];
const _: [(); 4] = [(); core::mem::offset_of!(nan_datapath_app_info, ndp_app_info)];

// kernel-abi | clang sizeof=260 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_cfg {
    pub ndp_cfg_len: u32, // offset=0
    pub ndp_cfg: [u8; 255], // offset=4
    _pad_0: [u8; 1],
}
unsafe impl Sync for nan_datapath_cfg {}
const _: [(); 260] = [(); core::mem::size_of::<nan_datapath_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<nan_datapath_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_cfg, ndp_cfg_len)];
const _: [(); 4] = [(); core::mem::offset_of!(nan_datapath_cfg, ndp_cfg)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_channel_info {
    pub phymode: u32, // offset=0
    pub freq: u32, // offset=4
    pub ch_width: u32, // offset=8
    pub nss: u32, // offset=12
    pub mac_id: u8, // offset=16
    _pad_0: [u8; 3],
}
unsafe impl Sync for nan_datapath_channel_info {}
const _: [(); 20] = [(); core::mem::size_of::<nan_datapath_channel_info>()];
const _: [(); 4] = [(); core::mem::align_of::<nan_datapath_channel_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_channel_info, phymode)];
const _: [(); 4] = [(); core::mem::offset_of!(nan_datapath_channel_info, freq)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_datapath_channel_info, ch_width)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_datapath_channel_info, nss)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_datapath_channel_info, mac_id)];

// kernel-abi | clang sizeof=400 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_confirm_event {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub ndp_instance_id: u32, // offset=8
    pub reason_code: u32, // offset=12
    pub num_active_ndps_on_peer: u32, // offset=16
    pub peer_ndi_mac_addr: qdf_mac_addr, // offset=20
    _pad_0: [u8; 2],
    pub rsp_code: u32, // offset=28
    pub num_channels: u32, // offset=32
    pub ch: [nan_datapath_channel_info; 4], // offset=36
    pub ndp_info: nan_datapath_app_info, // offset=116
    pub is_ipv6_addr_present: bool, // offset=376
    pub ipv6_addr: [u8; 16], // offset=377
    pub is_port_present: bool, // offset=393
    pub port: u16, // offset=394
    pub is_protocol_present: bool, // offset=396
    pub protocol: u8, // offset=397
    _pad_1: [u8; 2],
}
unsafe impl Sync for nan_datapath_confirm_event {}
const _: [(); 400] = [(); core::mem::size_of::<nan_datapath_confirm_event>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_datapath_confirm_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_confirm_event, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_datapath_confirm_event, ndp_instance_id)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_datapath_confirm_event, reason_code)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_datapath_confirm_event, num_active_ndps_on_peer)];
const _: [(); 20] = [(); core::mem::offset_of!(nan_datapath_confirm_event, peer_ndi_mac_addr)];
const _: [(); 28] = [(); core::mem::offset_of!(nan_datapath_confirm_event, rsp_code)];
const _: [(); 32] = [(); core::mem::offset_of!(nan_datapath_confirm_event, num_channels)];
const _: [(); 36] = [(); core::mem::offset_of!(nan_datapath_confirm_event, ch)];
const _: [(); 116] = [(); core::mem::offset_of!(nan_datapath_confirm_event, ndp_info)];
const _: [(); 376] = [(); core::mem::offset_of!(nan_datapath_confirm_event, is_ipv6_addr_present)];
const _: [(); 377] = [(); core::mem::offset_of!(nan_datapath_confirm_event, ipv6_addr)];
const _: [(); 393] = [(); core::mem::offset_of!(nan_datapath_confirm_event, is_port_present)];
const _: [(); 394] = [(); core::mem::offset_of!(nan_datapath_confirm_event, port)];
const _: [(); 396] = [(); core::mem::offset_of!(nan_datapath_confirm_event, is_protocol_present)];
const _: [(); 397] = [(); core::mem::offset_of!(nan_datapath_confirm_event, protocol)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_end_all_ndps {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
}
unsafe impl Sync for nan_datapath_end_all_ndps {}
const _: [(); 8] = [(); core::mem::size_of::<nan_datapath_end_all_ndps>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_datapath_end_all_ndps>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_end_all_ndps, vdev)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_end_indication_event {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub num_ndp_ids: u32, // offset=8
    pub ndp_map: [peer_nan_datapath_map; 0], // offset=12
    _pad_0: [u8; 4],
}
unsafe impl Sync for nan_datapath_end_indication_event {}
const _: [(); 16] = [(); core::mem::size_of::<nan_datapath_end_indication_event>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_datapath_end_indication_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_end_indication_event, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_datapath_end_indication_event, num_ndp_ids)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_datapath_end_indication_event, ndp_map)];

// kernel-abi | clang sizeof=1040 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_end_req {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub transaction_id: u32, // offset=8
    pub num_ndp_instances: u32, // offset=12
    pub ndp_ids: [u32; 255], // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for nan_datapath_end_req {}
const _: [(); 1040] = [(); core::mem::size_of::<nan_datapath_end_req>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_datapath_end_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_end_req, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_datapath_end_req, transaction_id)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_datapath_end_req, num_ndp_instances)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_datapath_end_req, ndp_ids)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_end_rsp_event {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub transaction_id: u32, // offset=8
    pub status: u32, // offset=12
    pub reason: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for nan_datapath_end_rsp_event {}
const _: [(); 24] = [(); core::mem::size_of::<nan_datapath_end_rsp_event>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_datapath_end_rsp_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_end_rsp_event, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_datapath_end_rsp_event, transaction_id)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_datapath_end_rsp_event, status)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_datapath_end_rsp_event, reason)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_host_event {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for nan_datapath_host_event {}
const _: [(); 16] = [(); core::mem::size_of::<nan_datapath_host_event>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_datapath_host_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_host_event, vdev)];

// kernel-abi | clang sizeof=856 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_indication_event {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub service_instance_id: u32, // offset=8
    pub peer_discovery_mac_addr: qdf_mac_addr, // offset=12
    pub peer_mac_addr: qdf_mac_addr, // offset=18
    pub ndp_instance_id: u32, // offset=24
    pub role: u32, // offset=28
    pub policy: u32, // offset=32
    pub ndp_config: nan_datapath_cfg, // offset=36
    pub ndp_info: nan_datapath_app_info, // offset=296
    pub ncs_sk_type: u32, // offset=556
    pub scid: nan_datapath_scid, // offset=560
    pub is_ipv6_addr_present: bool, // offset=820
    pub ipv6_addr: [u8; 16], // offset=821
    pub is_service_id_present: bool, // offset=837
    pub service_id: [u8; 6], // offset=838
    pub ndp_add_params: ndp_additional_params, // offset=844
    _pad_0: [u8; 4],
}
unsafe impl Sync for nan_datapath_indication_event {}
const _: [(); 856] = [(); core::mem::size_of::<nan_datapath_indication_event>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_datapath_indication_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_indication_event, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_datapath_indication_event, service_instance_id)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_datapath_indication_event, peer_discovery_mac_addr)];
const _: [(); 18] = [(); core::mem::offset_of!(nan_datapath_indication_event, peer_mac_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(nan_datapath_indication_event, ndp_instance_id)];
const _: [(); 28] = [(); core::mem::offset_of!(nan_datapath_indication_event, role)];
const _: [(); 32] = [(); core::mem::offset_of!(nan_datapath_indication_event, policy)];
const _: [(); 36] = [(); core::mem::offset_of!(nan_datapath_indication_event, ndp_config)];
const _: [(); 296] = [(); core::mem::offset_of!(nan_datapath_indication_event, ndp_info)];
const _: [(); 556] = [(); core::mem::offset_of!(nan_datapath_indication_event, ncs_sk_type)];
const _: [(); 560] = [(); core::mem::offset_of!(nan_datapath_indication_event, scid)];
const _: [(); 820] = [(); core::mem::offset_of!(nan_datapath_indication_event, is_ipv6_addr_present)];
const _: [(); 821] = [(); core::mem::offset_of!(nan_datapath_indication_event, ipv6_addr)];
const _: [(); 837] = [(); core::mem::offset_of!(nan_datapath_indication_event, is_service_id_present)];
const _: [(); 838] = [(); core::mem::offset_of!(nan_datapath_indication_event, service_id)];
const _: [(); 844] = [(); core::mem::offset_of!(nan_datapath_indication_event, ndp_add_params)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_inf_create_rsp {
    pub status: u32, // offset=0
    pub reason: u32, // offset=4
}
unsafe impl Sync for nan_datapath_inf_create_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<nan_datapath_inf_create_rsp>()];
const _: [(); 4] = [(); core::mem::align_of::<nan_datapath_inf_create_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_inf_create_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(nan_datapath_inf_create_rsp, reason)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_inf_delete_rsp {
    pub status: u32, // offset=0
    pub reason: u32, // offset=4
}
unsafe impl Sync for nan_datapath_inf_delete_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<nan_datapath_inf_delete_rsp>()];
const _: [(); 4] = [(); core::mem::align_of::<nan_datapath_inf_delete_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_inf_delete_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(nan_datapath_inf_delete_rsp, reason)];

// kernel-abi | clang sizeof=952 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_initiator_req {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub transaction_id: u32, // offset=8
    pub channel: u32, // offset=12
    pub channel_cfg: u32, // offset=16
    pub service_instance_id: u32, // offset=20
    pub ncs_sk_type: u32, // offset=24
    pub peer_discovery_mac_addr: qdf_mac_addr, // offset=28
    pub self_ndi_mac_addr: qdf_mac_addr, // offset=34
    pub ndp_config: nan_datapath_cfg, // offset=40
    pub ndp_info: nan_datapath_app_info, // offset=300
    pub pmk: nan_datapath_pmk, // offset=560
    pub passphrase: ndp_passphrase, // offset=596
    pub service_name: ndp_service_name, // offset=664
    pub is_ipv6_addr_present: bool, // offset=924
    pub ipv6_addr: [u8; 16], // offset=925
    _pad_0: [u8; 3],
    pub ndp_add_params: ndp_additional_params, // offset=944
}
unsafe impl Sync for nan_datapath_initiator_req {}
const _: [(); 952] = [(); core::mem::size_of::<nan_datapath_initiator_req>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_datapath_initiator_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_initiator_req, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_datapath_initiator_req, transaction_id)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_datapath_initiator_req, channel)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_datapath_initiator_req, channel_cfg)];
const _: [(); 20] = [(); core::mem::offset_of!(nan_datapath_initiator_req, service_instance_id)];
const _: [(); 24] = [(); core::mem::offset_of!(nan_datapath_initiator_req, ncs_sk_type)];
const _: [(); 28] = [(); core::mem::offset_of!(nan_datapath_initiator_req, peer_discovery_mac_addr)];
const _: [(); 34] = [(); core::mem::offset_of!(nan_datapath_initiator_req, self_ndi_mac_addr)];
const _: [(); 40] = [(); core::mem::offset_of!(nan_datapath_initiator_req, ndp_config)];
const _: [(); 300] = [(); core::mem::offset_of!(nan_datapath_initiator_req, ndp_info)];
const _: [(); 560] = [(); core::mem::offset_of!(nan_datapath_initiator_req, pmk)];
const _: [(); 596] = [(); core::mem::offset_of!(nan_datapath_initiator_req, passphrase)];
const _: [(); 664] = [(); core::mem::offset_of!(nan_datapath_initiator_req, service_name)];
const _: [(); 924] = [(); core::mem::offset_of!(nan_datapath_initiator_req, is_ipv6_addr_present)];
const _: [(); 925] = [(); core::mem::offset_of!(nan_datapath_initiator_req, ipv6_addr)];
const _: [(); 944] = [(); core::mem::offset_of!(nan_datapath_initiator_req, ndp_add_params)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_initiator_rsp {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub transaction_id: u32, // offset=8
    pub ndp_instance_id: u32, // offset=12
    pub status: u32, // offset=16
    pub reason: u32, // offset=20
}
unsafe impl Sync for nan_datapath_initiator_rsp {}
const _: [(); 24] = [(); core::mem::size_of::<nan_datapath_initiator_rsp>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_datapath_initiator_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_initiator_rsp, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_datapath_initiator_rsp, transaction_id)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_datapath_initiator_rsp, ndp_instance_id)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_datapath_initiator_rsp, status)];
const _: [(); 20] = [(); core::mem::offset_of!(nan_datapath_initiator_rsp, reason)];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_peer_ind {
    pub peer_mac_addr: qdf_mac_addr, // offset=0
    pub sta_id: u16, // offset=6
}
unsafe impl Sync for nan_datapath_peer_ind {}
const _: [(); 8] = [(); core::mem::size_of::<nan_datapath_peer_ind>()];
const _: [(); 2] = [(); core::mem::align_of::<nan_datapath_peer_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_peer_ind, peer_mac_addr)];
const _: [(); 6] = [(); core::mem::offset_of!(nan_datapath_peer_ind, sta_id)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_pmk {
    pub pmk_len: u32, // offset=0
    pub pmk: [u8; 32], // offset=4
}
unsafe impl Sync for nan_datapath_pmk {}
const _: [(); 36] = [(); core::mem::size_of::<nan_datapath_pmk>()];
const _: [(); 4] = [(); core::mem::align_of::<nan_datapath_pmk>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_pmk, pmk_len)];
const _: [(); 4] = [(); core::mem::offset_of!(nan_datapath_pmk, pmk)];

// kernel-abi | clang sizeof=944 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_responder_req {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub transaction_id: u32, // offset=8
    pub ndp_instance_id: u32, // offset=12
    pub ndp_rsp: u32, // offset=16
    pub ndp_config: nan_datapath_cfg, // offset=20
    pub ndp_info: nan_datapath_app_info, // offset=280
    pub pmk: nan_datapath_pmk, // offset=540
    pub ncs_sk_type: u32, // offset=576
    pub passphrase: ndp_passphrase, // offset=580
    pub service_name: ndp_service_name, // offset=648
    pub is_ipv6_addr_present: bool, // offset=908
    pub ipv6_addr: [u8; 16], // offset=909
    pub is_port_present: bool, // offset=925
    pub port: u16, // offset=926
    pub is_protocol_present: bool, // offset=928
    pub protocol: u8, // offset=929
    _pad_0: [u8; 2],
    pub ndp_add_params: ndp_additional_params, // offset=932
    _pad_1: [u8; 4],
}
unsafe impl Sync for nan_datapath_responder_req {}
const _: [(); 944] = [(); core::mem::size_of::<nan_datapath_responder_req>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_datapath_responder_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_responder_req, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_datapath_responder_req, transaction_id)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_datapath_responder_req, ndp_instance_id)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_datapath_responder_req, ndp_rsp)];
const _: [(); 20] = [(); core::mem::offset_of!(nan_datapath_responder_req, ndp_config)];
const _: [(); 280] = [(); core::mem::offset_of!(nan_datapath_responder_req, ndp_info)];
const _: [(); 540] = [(); core::mem::offset_of!(nan_datapath_responder_req, pmk)];
const _: [(); 576] = [(); core::mem::offset_of!(nan_datapath_responder_req, ncs_sk_type)];
const _: [(); 580] = [(); core::mem::offset_of!(nan_datapath_responder_req, passphrase)];
const _: [(); 648] = [(); core::mem::offset_of!(nan_datapath_responder_req, service_name)];
const _: [(); 908] = [(); core::mem::offset_of!(nan_datapath_responder_req, is_ipv6_addr_present)];
const _: [(); 909] = [(); core::mem::offset_of!(nan_datapath_responder_req, ipv6_addr)];
const _: [(); 925] = [(); core::mem::offset_of!(nan_datapath_responder_req, is_port_present)];
const _: [(); 926] = [(); core::mem::offset_of!(nan_datapath_responder_req, port)];
const _: [(); 928] = [(); core::mem::offset_of!(nan_datapath_responder_req, is_protocol_present)];
const _: [(); 929] = [(); core::mem::offset_of!(nan_datapath_responder_req, protocol)];
const _: [(); 932] = [(); core::mem::offset_of!(nan_datapath_responder_req, ndp_add_params)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_responder_rsp {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub transaction_id: u32, // offset=8
    pub status: u32, // offset=12
    pub reason: u32, // offset=16
    pub peer_mac_addr: qdf_mac_addr, // offset=20
    pub create_peer: bool, // offset=26
    _pad_0: [u8; 5],
}
unsafe impl Sync for nan_datapath_responder_rsp {}
const _: [(); 32] = [(); core::mem::size_of::<nan_datapath_responder_rsp>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_datapath_responder_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_responder_rsp, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_datapath_responder_rsp, transaction_id)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_datapath_responder_rsp, status)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_datapath_responder_rsp, reason)];
const _: [(); 20] = [(); core::mem::offset_of!(nan_datapath_responder_rsp, peer_mac_addr)];
const _: [(); 26] = [(); core::mem::offset_of!(nan_datapath_responder_rsp, create_peer)];

// kernel-abi | clang sizeof=1128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_sch_update_event {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub peer_addr: qdf_mac_addr, // offset=8
    _pad_0: [u8; 2],
    pub flags: u32, // offset=16
    pub num_channels: u32, // offset=20
    pub num_ndp_instances: u32, // offset=24
    pub ch: [nan_datapath_channel_info; 4], // offset=28
    pub ndp_instances: [u32; 255], // offset=108
}
unsafe impl Sync for nan_datapath_sch_update_event {}
const _: [(); 1128] = [(); core::mem::size_of::<nan_datapath_sch_update_event>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_datapath_sch_update_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_sch_update_event, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_datapath_sch_update_event, peer_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_datapath_sch_update_event, flags)];
const _: [(); 20] = [(); core::mem::offset_of!(nan_datapath_sch_update_event, num_channels)];
const _: [(); 24] = [(); core::mem::offset_of!(nan_datapath_sch_update_event, num_ndp_instances)];
const _: [(); 28] = [(); core::mem::offset_of!(nan_datapath_sch_update_event, ch)];
const _: [(); 108] = [(); core::mem::offset_of!(nan_datapath_sch_update_event, ndp_instances)];

// kernel-abi | clang sizeof=260 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_datapath_scid {
    pub scid_len: u32, // offset=0
    pub scid: [u8; 256], // offset=4
}
unsafe impl Sync for nan_datapath_scid {}
const _: [(); 260] = [(); core::mem::size_of::<nan_datapath_scid>()];
const _: [(); 4] = [(); core::mem::align_of::<nan_datapath_scid>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_datapath_scid, scid_len)];
const _: [(); 4] = [(); core::mem::offset_of!(nan_datapath_scid, scid)];

// kernel-abi | clang sizeof=12 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_disable_ind_msg {
    pub msg_hdr: nan_msg_hdr, // offset=0
    pub reason: u16, // offset=8
    _pad_0: [u8; 2],
}
unsafe impl Sync for nan_disable_ind_msg {}
const _: [(); 12] = [(); core::mem::size_of::<nan_disable_ind_msg>()];
const _: [(); 2] = [(); core::mem::align_of::<nan_disable_ind_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_disable_ind_msg, msg_hdr)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_disable_ind_msg, reason)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_disable_req {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub disable_2g_discovery: bool, // offset=8
    pub disable_5g_discovery: bool, // offset=9
    _pad_0: [u8; 2],
    pub params: nan_msg_params, // offset=12
}
unsafe impl Sync for nan_disable_req {}
const _: [(); 24] = [(); core::mem::size_of::<nan_disable_req>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_disable_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_disable_req, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_disable_req, disable_2g_discovery)];
const _: [(); 9] = [(); core::mem::offset_of!(nan_disable_req, disable_5g_discovery)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_disable_req, params)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_dump_msg {
    pub msg: *mut u8, // offset=0
    pub data_len: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for nan_dump_msg {}
const _: [(); 16] = [(); core::mem::size_of::<nan_dump_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_dump_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_dump_msg, msg)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_dump_msg, data_len)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_enable_req {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub social_chan_2g_freq: u32, // offset=8
    pub social_chan_5g_freq: u32, // offset=12
    pub pdev: *mut wlan_objmgr_pdev, // offset=16
    pub params: nan_msg_params, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for nan_enable_req {}
const _: [(); 40] = [(); core::mem::size_of::<nan_enable_req>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_enable_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_enable_req, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_enable_req, social_chan_2g_freq)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_enable_req, social_chan_5g_freq)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_enable_req, pdev)];
const _: [(); 24] = [(); core::mem::offset_of!(nan_enable_req, params)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_event_params {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub evt_type: u32, // offset=8
    pub is_nan_enable_success: bool, // offset=12
    pub mac_id: u8, // offset=13
    pub vdev_id: u8, // offset=14
    _pad_0: [u8; 1],
    pub buf_len: u32, // offset=16
    pub nan_mac_addr: qdf_mac_addr, // offset=20
    pub buf: [u8; 0], // offset=26
    _pad_1: [u8; 6],
}
unsafe impl Sync for nan_event_params {}
const _: [(); 32] = [(); core::mem::size_of::<nan_event_params>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_event_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_event_params, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_event_params, evt_type)];
const _: [(); 12] = [(); core::mem::offset_of!(nan_event_params, is_nan_enable_success)];
const _: [(); 13] = [(); core::mem::offset_of!(nan_event_params, mac_id)];
const _: [(); 14] = [(); core::mem::offset_of!(nan_event_params, vdev_id)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_event_params, buf_len)];
const _: [(); 20] = [(); core::mem::offset_of!(nan_event_params, nan_mac_addr)];
const _: [(); 26] = [(); core::mem::offset_of!(nan_event_params, buf)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_generic_req {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub params: nan_msg_params, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for nan_generic_req {}
const _: [(); 24] = [(); core::mem::size_of::<nan_generic_req>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_generic_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_generic_req, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_generic_req, params)];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct nan_msg_hdr {
    _pad_0: [u8; 8],
}
unsafe impl Sync for nan_msg_hdr {}
impl nan_msg_hdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_msg_id(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 12) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_msg_id(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 12) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 12) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 8] = [(); core::mem::size_of::<nan_msg_hdr>()];
const _: [(); 2] = [(); core::mem::align_of::<nan_msg_hdr>()];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_msg_params {
    pub request_data_len: u16, // offset=0
    _pad_0: [u8; 2],
    pub rtt_cap: u32, // offset=4
    pub disable_6g_nan: bool, // offset=8
    pub request_data: [u8; 0], // offset=9
    _pad_1: [u8; 3],
}
unsafe impl Sync for nan_msg_params {}
const _: [(); 12] = [(); core::mem::size_of::<nan_msg_params>()];
const _: [(); 4] = [(); core::mem::align_of::<nan_msg_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_msg_params, request_data_len)];
const _: [(); 4] = [(); core::mem::offset_of!(nan_msg_params, rtt_cap)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_msg_params, disable_6g_nan)];
const _: [(); 9] = [(); core::mem::offset_of!(nan_msg_params, request_data)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_pasn_peer_ops {
    pub nan_pasn_peer_create_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut qdf_mac_addr, u8, u8) -> u32>, // offset=0
    pub nan_pasn_peer_delete_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, *mut qdf_mac_addr, u8, bool) -> u32>, // offset=8
    pub nan_pasn_peer_delete_all_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> u32>, // offset=16
    pub nan_pasn_peer_delete_all_complete_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> u32>, // offset=24
}
unsafe impl Sync for nan_pasn_peer_ops {}
const _: [(); 32] = [(); core::mem::size_of::<nan_pasn_peer_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_pasn_peer_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_pasn_peer_ops, nan_pasn_peer_create_cb)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_pasn_peer_ops, nan_pasn_peer_delete_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_pasn_peer_ops, nan_pasn_peer_delete_all_cb)];
const _: [(); 24] = [(); core::mem::offset_of!(nan_pasn_peer_ops, nan_pasn_peer_delete_all_complete_cb)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_pasn_peer_req {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub peer_addr: qdf_mac_addr, // offset=8
    pub vdev_id: u8, // offset=14
    _pad_0: [u8; 1],
}
unsafe impl Sync for nan_pasn_peer_req {}
const _: [(); 16] = [(); core::mem::size_of::<nan_pasn_peer_req>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_pasn_peer_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_pasn_peer_req, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(nan_pasn_peer_req, peer_addr)];
const _: [(); 14] = [(); core::mem::offset_of!(nan_pasn_peer_req, vdev_id)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_peer_priv_obj {
    pub lock: qdf_spinlock, // offset=0
    pub active_ndp_sessions: u32, // offset=16
    pub home_chan_info: nan_datapath_channel_info, // offset=20
    pub ndi_vdev_id: u8, // offset=40
    _pad_0: [u8; 7],
}
unsafe impl Sync for nan_peer_priv_obj {}
const _: [(); 48] = [(); core::mem::size_of::<nan_peer_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_peer_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_peer_priv_obj, lock)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_peer_priv_obj, active_ndp_sessions)];
const _: [(); 20] = [(); core::mem::offset_of!(nan_peer_priv_obj, home_chan_info)];
const _: [(); 40] = [(); core::mem::offset_of!(nan_peer_priv_obj, ndi_vdev_id)];

// module-local | clang sizeof=376 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_psoc_priv_obj {
    pub lock: qdf_spinlock, // offset=0
    pub cb_obj: nan_callbacks, // offset=16
    pub cfg_param: nan_cfg_params, // offset=200
    pub nan_caps: nan_tgt_caps, // offset=224
    _pad_0: [u8; 4],
    pub tx_ops: wlan_nan_tx_ops, // offset=232
    pub rx_ops: wlan_nan_rx_ops, // offset=248
    pub disc_state: u32, // offset=264
    pub nan_social_ch_2g_freq: u32, // offset=268
    pub nan_social_ch_5g_freq: u32, // offset=272
    pub nan_disc_mac_id: u8, // offset=276
    pub is_explicit_disable: bool, // offset=277
    _pad_1: [u8; 2],
    pub ndp_request_ctx: *mut core::ffi::c_void, // offset=280
    pub nan_disc_request_ctx: *mut core::ffi::c_void, // offset=288
    pub nan_pairing_create_ctx: *mut core::ffi::c_void, // offset=296
    pub nan_pairing_delete_ctx: *mut core::ffi::c_void, // offset=304
    pub nan_delete_all_peer_ctx: *mut core::ffi::c_void, // offset=312
    pub fw_nan_addr: qdf_mac_addr, // offset=320
    pub ndp_peer_mac_addr: [qdf_mac_addr; 8], // offset=326
    pub num_ndp_peers: u8, // offset=374
    _pad_2: [u8; 1],
}
unsafe impl Sync for nan_psoc_priv_obj {}
const _: [(); 376] = [(); core::mem::size_of::<nan_psoc_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_psoc_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_psoc_priv_obj, lock)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_psoc_priv_obj, cb_obj)];
const _: [(); 200] = [(); core::mem::offset_of!(nan_psoc_priv_obj, cfg_param)];
const _: [(); 224] = [(); core::mem::offset_of!(nan_psoc_priv_obj, nan_caps)];
const _: [(); 232] = [(); core::mem::offset_of!(nan_psoc_priv_obj, tx_ops)];
const _: [(); 248] = [(); core::mem::offset_of!(nan_psoc_priv_obj, rx_ops)];
const _: [(); 264] = [(); core::mem::offset_of!(nan_psoc_priv_obj, disc_state)];
const _: [(); 268] = [(); core::mem::offset_of!(nan_psoc_priv_obj, nan_social_ch_2g_freq)];
const _: [(); 272] = [(); core::mem::offset_of!(nan_psoc_priv_obj, nan_social_ch_5g_freq)];
const _: [(); 276] = [(); core::mem::offset_of!(nan_psoc_priv_obj, nan_disc_mac_id)];
const _: [(); 277] = [(); core::mem::offset_of!(nan_psoc_priv_obj, is_explicit_disable)];
const _: [(); 280] = [(); core::mem::offset_of!(nan_psoc_priv_obj, ndp_request_ctx)];
const _: [(); 288] = [(); core::mem::offset_of!(nan_psoc_priv_obj, nan_disc_request_ctx)];
const _: [(); 296] = [(); core::mem::offset_of!(nan_psoc_priv_obj, nan_pairing_create_ctx)];
const _: [(); 304] = [(); core::mem::offset_of!(nan_psoc_priv_obj, nan_pairing_delete_ctx)];
const _: [(); 312] = [(); core::mem::offset_of!(nan_psoc_priv_obj, nan_delete_all_peer_ctx)];
const _: [(); 320] = [(); core::mem::offset_of!(nan_psoc_priv_obj, fw_nan_addr)];
const _: [(); 326] = [(); core::mem::offset_of!(nan_psoc_priv_obj, ndp_peer_mac_addr)];
const _: [(); 374] = [(); core::mem::offset_of!(nan_psoc_priv_obj, num_ndp_peers)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct nan_tgt_caps {
    _pad_0: [u8; 4],
}
unsafe impl Sync for nan_tgt_caps {}
impl nan_tgt_caps {
    #[inline(always)]
    pub const unsafe fn __bf_get_mlo_sta_nan_ndi_allowed(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_mlo_sta_nan_ndi_allowed(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_nan_conc_control(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_nan_conc_control(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_nan_dbs_supported(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_nan_dbs_supported(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_nan_pairing_peer_create_cap(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_nan_pairing_peer_create_cap(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_nan_sap_supported(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_nan_sap_supported(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_nan_vdev_allowed(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_nan_vdev_allowed(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_ndi_dbs_supported(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_ndi_dbs_supported(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_ndi_txbf_supported(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_ndi_txbf_supported(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_sta_nan_ndi_ndi_allowed(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_sta_nan_ndi_ndi_allowed(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_sta_p2p_ndp_conc(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_sta_p2p_ndp_conc(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_sta_sap_ndp_support(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_sta_sap_ndp_support(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
}
const _: [(); 4] = [(); core::mem::size_of::<nan_tgt_caps>()];
const _: [(); 4] = [(); core::mem::align_of::<nan_tgt_caps>()];

// module-local | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nan_vdev_priv_obj {
    pub lock: qdf_spinlock, // offset=0
    pub state: i32, // offset=16
    pub active_ndp_peers: u32, // offset=20
    pub ndp_create_transaction_id: u16, // offset=24
    pub ndp_delete_transaction_id: u16, // offset=26
    pub ndi_delete_rsp_reason: u32, // offset=28
    pub ndi_delete_rsp_status: u32, // offset=32
    pub primary_peer_mac: qdf_mac_addr, // offset=36
    _pad_0: [u8; 6],
    pub disable_context: *mut core::ffi::c_void, // offset=48
    pub ndp_init_done: bool, // offset=56
    pub peer_mc_addr_list: [qdf_mac_addr; 8], // offset=57
    pub num_pasn_peers: u8, // offset=105
    pub is_delete_all_pasn_peer_in_progress: bool, // offset=106
    pub num_peer_migrated: u8, // offset=107
    pub peer_migrated_addr_list: [qdf_mac_addr; 5], // offset=108
    pub nan_disable_req_info: u8, // offset=138
    _pad_1: [u8; 5],
}
unsafe impl Sync for nan_vdev_priv_obj {}
const _: [(); 144] = [(); core::mem::size_of::<nan_vdev_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<nan_vdev_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(nan_vdev_priv_obj, lock)];
const _: [(); 16] = [(); core::mem::offset_of!(nan_vdev_priv_obj, state)];
const _: [(); 20] = [(); core::mem::offset_of!(nan_vdev_priv_obj, active_ndp_peers)];
const _: [(); 24] = [(); core::mem::offset_of!(nan_vdev_priv_obj, ndp_create_transaction_id)];
const _: [(); 26] = [(); core::mem::offset_of!(nan_vdev_priv_obj, ndp_delete_transaction_id)];
const _: [(); 28] = [(); core::mem::offset_of!(nan_vdev_priv_obj, ndi_delete_rsp_reason)];
const _: [(); 32] = [(); core::mem::offset_of!(nan_vdev_priv_obj, ndi_delete_rsp_status)];
const _: [(); 36] = [(); core::mem::offset_of!(nan_vdev_priv_obj, primary_peer_mac)];
const _: [(); 48] = [(); core::mem::offset_of!(nan_vdev_priv_obj, disable_context)];
const _: [(); 56] = [(); core::mem::offset_of!(nan_vdev_priv_obj, ndp_init_done)];
const _: [(); 57] = [(); core::mem::offset_of!(nan_vdev_priv_obj, peer_mc_addr_list)];
const _: [(); 105] = [(); core::mem::offset_of!(nan_vdev_priv_obj, num_pasn_peers)];
const _: [(); 106] = [(); core::mem::offset_of!(nan_vdev_priv_obj, is_delete_all_pasn_peer_in_progress)];
const _: [(); 107] = [(); core::mem::offset_of!(nan_vdev_priv_obj, num_peer_migrated)];
const _: [(); 108] = [(); core::mem::offset_of!(nan_vdev_priv_obj, peer_migrated_addr_list)];
const _: [(); 138] = [(); core::mem::offset_of!(nan_vdev_priv_obj, nan_disable_req_info)];

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct napi_struct {
    pub state: u64, // offset=0
    _pad_0: [u8; 24],
    pub poll: Option<unsafe extern "C" fn(*mut napi_struct, i32) -> i32>, // offset=32
    _pad_1: [u8; 24],
    pub gro: gro_node, // offset=64
    _pad_2: [u8; 224],
}
unsafe impl Sync for napi_struct {}
const _: [(); 512] = [(); core::mem::size_of::<napi_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<napi_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(napi_struct, state)];
const _: [(); 32] = [(); core::mem::offset_of!(napi_struct, poll)];
const _: [(); 64] = [(); core::mem::offset_of!(napi_struct, gro)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ndi_find_vdev_filter {
    pub ifname: *const u8, // offset=0
    pub found_vdev: *mut wlan_objmgr_vdev, // offset=8
}
unsafe impl Sync for ndi_find_vdev_filter {}
const _: [(); 16] = [(); core::mem::size_of::<ndi_find_vdev_filter>()];
const _: [(); 8] = [(); core::mem::align_of::<ndi_find_vdev_filter>()];
const _: [(); 0] = [(); core::mem::offset_of!(ndi_find_vdev_filter, ifname)];
const _: [(); 8] = [(); core::mem::offset_of!(ndi_find_vdev_filter, found_vdev)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ndp_additional_params {
    pub csid_cap: u32, // offset=0
    pub gtk: u32, // offset=4
}
unsafe impl Sync for ndp_additional_params {}
const _: [(); 8] = [(); core::mem::size_of::<ndp_additional_params>()];
const _: [(); 4] = [(); core::mem::align_of::<ndp_additional_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(ndp_additional_params, csid_cap)];
const _: [(); 4] = [(); core::mem::offset_of!(ndp_additional_params, gtk)];

// kernel-abi | clang sizeof=68 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ndp_passphrase {
    pub passphrase_len: u32, // offset=0
    pub passphrase: [u8; 63], // offset=4
    _pad_0: [u8; 1],
}
unsafe impl Sync for ndp_passphrase {}
const _: [(); 68] = [(); core::mem::size_of::<ndp_passphrase>()];
const _: [(); 4] = [(); core::mem::align_of::<ndp_passphrase>()];
const _: [(); 0] = [(); core::mem::offset_of!(ndp_passphrase, passphrase_len)];
const _: [(); 4] = [(); core::mem::offset_of!(ndp_passphrase, passphrase)];

// kernel-abi | clang sizeof=260 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ndp_service_name {
    pub service_name_len: u32, // offset=0
    pub service_name: [u8; 255], // offset=4
    _pad_0: [u8; 1],
}
unsafe impl Sync for ndp_service_name {}
const _: [(); 260] = [(); core::mem::size_of::<ndp_service_name>()];
const _: [(); 4] = [(); core::mem::align_of::<ndp_service_name>()];
const _: [(); 0] = [(); core::mem::offset_of!(ndp_service_name, service_name_len)];
const _: [(); 4] = [(); core::mem::offset_of!(ndp_service_name, service_name)];

// kernel-abi | clang sizeof=392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct neighbour {
    _pad_0: [u8; 156],
    pub nud_state: u8, // offset=156
    _pad_1: [u8; 19],
    pub ha: [u8; 32], // offset=176
    _pad_2: [u8; 176],
    pub dev: *mut net_device, // offset=384
}
unsafe impl Sync for neighbour {}
const _: [(); 392] = [(); core::mem::size_of::<neighbour>()];
const _: [(); 8] = [(); core::mem::align_of::<neighbour>()];
const _: [(); 156] = [(); core::mem::offset_of!(neighbour, nud_state)];
const _: [(); 176] = [(); core::mem::offset_of!(neighbour, ha)];
const _: [(); 384] = [(); core::mem::offset_of!(neighbour, dev)];

// kernel-abi | clang sizeof=2816 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct net_device {
    _pad_0: [u8; 176],
    pub flags: u32, // offset=176
    _pad_1: [u8; 100],
    pub name: [u8; 16], // offset=280
    _pad_2: [u8; 864],
    pub dev_addr: *const u8, // offset=1160
    _pad_3: [u8; 8],
    pub ingress_queue: *mut netdev_queue, // offset=1176
    _pad_4: [u8; 1632],
}
unsafe impl Sync for net_device {}
const _: [(); 2816] = [(); core::mem::size_of::<net_device>()];
const _: [(); 64] = [(); core::mem::align_of::<net_device>()];
const _: [(); 176] = [(); core::mem::offset_of!(net_device, flags)];
const _: [(); 280] = [(); core::mem::offset_of!(net_device, name)];
const _: [(); 1160] = [(); core::mem::offset_of!(net_device, dev_addr)];
const _: [(); 1176] = [(); core::mem::offset_of!(net_device, ingress_queue)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct net_device_stats {
    pub rx_packets: u64, // offset=0
    pub tx_packets: u64, // offset=8
    _pad_0: [u8; 168],
}
unsafe impl Sync for net_device_stats {}
const _: [(); 184] = [(); core::mem::size_of::<net_device_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<net_device_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(net_device_stats, rx_packets)];
const _: [(); 8] = [(); core::mem::offset_of!(net_device_stats, tx_packets)];

// kernel-abi | clang sizeof=320 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct netdev_queue {
    _pad_0: [u8; 8],
    pub qdisc: *mut Qdisc, // offset=8
    _pad_1: [u8; 248],
    pub trans_start: u64, // offset=264
    _pad_2: [u8; 48],
}
unsafe impl Sync for netdev_queue {}
const _: [(); 320] = [(); core::mem::size_of::<netdev_queue>()];
const _: [(); 64] = [(); core::mem::align_of::<netdev_queue>()];
const _: [(); 8] = [(); core::mem::offset_of!(netdev_queue, qdisc)];
const _: [(); 264] = [(); core::mem::offset_of!(netdev_queue, trans_start)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct netlink_ext_ack {
    _pad_0: [u8; 128],
}
unsafe impl Sync for netlink_ext_ack {}
const _: [(); 128] = [(); core::mem::size_of::<netlink_ext_ack>()];
const _: [(); 8] = [(); core::mem::align_of::<netlink_ext_ack>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nla_policy {
    pub r#type: u8, // offset=0
    pub validation_type: u8, // offset=1
    pub len: u16, // offset=2
    _pad_0: [u8; 4],
    pub nested_policy: *const nla_policy, // offset=8
}
unsafe impl Sync for nla_policy {}
impl nla_policy {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_max(this: *mut Self) -> *mut i16 {
        (this as *mut u8).add(10) as *mut i16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_max(this: *const Self) -> i16 {
        core::ptr::read_unaligned((this as *const u8).add(10) as *const i16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_max(this: *mut Self, __val: i16) {
        core::ptr::write_unaligned((this as *mut u8).add(10) as *mut i16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_min(this: *mut Self) -> *mut i16 {
        (this as *mut u8).add(8) as *mut i16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_min(this: *const Self) -> i16 {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const i16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_min(this: *mut Self, __val: i16) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut i16, __val);
    }
}
const _: [(); 16] = [(); core::mem::size_of::<nla_policy>()];
const _: [(); 8] = [(); core::mem::align_of::<nla_policy>()];
const _: [(); 0] = [(); core::mem::offset_of!(nla_policy, r#type)];
const _: [(); 1] = [(); core::mem::offset_of!(nla_policy, validation_type)];
const _: [(); 2] = [(); core::mem::offset_of!(nla_policy, len)];
const _: [(); 8] = [(); core::mem::offset_of!(nla_policy, nested_policy)];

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

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ol_ath_htc_stats {
    pub htc_get_pkt_q_fail_count: i32, // offset=0
    pub htc_pkt_q_empty_count: i32, // offset=4
    pub htc_send_q_empty_count: i32, // offset=8
}
unsafe impl Sync for ol_ath_htc_stats {}
const _: [(); 12] = [(); core::mem::size_of::<ol_ath_htc_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<ol_ath_htc_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ol_ath_htc_stats, htc_get_pkt_q_fail_count)];
const _: [(); 4] = [(); core::mem::offset_of!(ol_ath_htc_stats, htc_pkt_q_empty_count)];
const _: [(); 8] = [(); core::mem::offset_of!(ol_ath_htc_stats, htc_send_q_empty_count)];

// kernel-abi | clang sizeof=368 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ol_if_ops {
    _pad_0: [u8; 368],
}
unsafe impl Sync for ol_if_ops {}
const _: [(); 368] = [(); core::mem::size_of::<ol_if_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<ol_if_ops>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ol_osif_vdev_t { _opaque: [u8; 0] }
unsafe impl Sync for ol_osif_vdev_t {}

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ol_txrx_ops {
    pub tx: __anon_rec_9e4022c18416, // offset=0
    pub rx: __anon_rec_69ebb64a286c, // offset=48
    _pad_0: [u8; 24],
    pub get_tsf_time: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64, *mut u64) -> u32>, // offset=152
    pub vdev_del_notify: Option<unsafe extern "C" fn(*mut ol_osif_vdev_t, *mut cdp_vdev)>, // offset=160
}
unsafe impl Sync for ol_txrx_ops {}
const _: [(); 168] = [(); core::mem::size_of::<ol_txrx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<ol_txrx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(ol_txrx_ops, tx)];
const _: [(); 48] = [(); core::mem::offset_of!(ol_txrx_ops, rx)];
const _: [(); 152] = [(); core::mem::offset_of!(ol_txrx_ops, get_tsf_time)];
const _: [(); 160] = [(); core::mem::offset_of!(ol_txrx_ops, vdev_del_notify)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct opaque_hdd_callback_handle { _opaque: [u8; 0] }
unsafe impl Sync for opaque_hdd_callback_handle {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct opaque_htc_handle { _opaque: [u8; 0] }
unsafe impl Sync for opaque_htc_handle {}

// kernel-abi | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct os_if_qmi_wfds_ut_cmd_info {
    pub cmd: u32, // offset=0
    pub duration: u32, // offset=4
    pub flush_period: u32, // offset=8
    pub num_pkts: u32, // offset=12
    pub buf_size: u32, // offset=16
    pub ether_type: u16, // offset=20
    pub dest_mac: qdf_mac_addr, // offset=22
    pub src_mac: qdf_mac_addr, // offset=28
    pub dest_ip: qdf_ipv4_addr, // offset=34
    pub src_ip: qdf_ipv4_addr, // offset=38
    pub dest_port: u16, // offset=42
}
unsafe impl Sync for os_if_qmi_wfds_ut_cmd_info {}
const _: [(); 44] = [(); core::mem::size_of::<os_if_qmi_wfds_ut_cmd_info>()];
const _: [(); 4] = [(); core::mem::align_of::<os_if_qmi_wfds_ut_cmd_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(os_if_qmi_wfds_ut_cmd_info, cmd)];
const _: [(); 4] = [(); core::mem::offset_of!(os_if_qmi_wfds_ut_cmd_info, duration)];
const _: [(); 8] = [(); core::mem::offset_of!(os_if_qmi_wfds_ut_cmd_info, flush_period)];
const _: [(); 12] = [(); core::mem::offset_of!(os_if_qmi_wfds_ut_cmd_info, num_pkts)];
const _: [(); 16] = [(); core::mem::offset_of!(os_if_qmi_wfds_ut_cmd_info, buf_size)];
const _: [(); 20] = [(); core::mem::offset_of!(os_if_qmi_wfds_ut_cmd_info, ether_type)];
const _: [(); 22] = [(); core::mem::offset_of!(os_if_qmi_wfds_ut_cmd_info, dest_mac)];
const _: [(); 28] = [(); core::mem::offset_of!(os_if_qmi_wfds_ut_cmd_info, src_mac)];
const _: [(); 34] = [(); core::mem::offset_of!(os_if_qmi_wfds_ut_cmd_info, dest_ip)];
const _: [(); 38] = [(); core::mem::offset_of!(os_if_qmi_wfds_ut_cmd_info, src_ip)];
const _: [(); 42] = [(); core::mem::offset_of!(os_if_qmi_wfds_ut_cmd_info, dest_port)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct osif_dp_lpass_ssr_nb_params {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub dp_lpass_ssr_nb: notifier_block, // offset=8
}
unsafe impl Sync for osif_dp_lpass_ssr_nb_params {}
const _: [(); 32] = [(); core::mem::size_of::<osif_dp_lpass_ssr_nb_params>()];
const _: [(); 8] = [(); core::mem::align_of::<osif_dp_lpass_ssr_nb_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(osif_dp_lpass_ssr_nb_params, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(osif_dp_lpass_ssr_nb_params, dp_lpass_ssr_nb)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct osif_psoc_sync { _opaque: [u8; 0] }
unsafe impl Sync for osif_psoc_sync {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct osif_request { _opaque: [u8; 0] }
unsafe impl Sync for osif_request {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct osif_request_params {
    pub priv_size: u32, // offset=0
    pub timeout_ms: u32, // offset=4
    pub dealloc: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=8
}
unsafe impl Sync for osif_request_params {}
const _: [(); 16] = [(); core::mem::size_of::<osif_request_params>()];
const _: [(); 8] = [(); core::mem::align_of::<osif_request_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(osif_request_params, priv_size)];
const _: [(); 4] = [(); core::mem::offset_of!(osif_request_params, timeout_ms)];
const _: [(); 8] = [(); core::mem::offset_of!(osif_request_params, dealloc)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct osif_vdev_sync {
    _pad_0: [u8; 24],
}
unsafe impl Sync for osif_vdev_sync {}
const _: [(); 24] = [(); core::mem::size_of::<osif_vdev_sync>()];
const _: [(); 8] = [(); core::mem::align_of::<osif_vdev_sync>()];

// kernel-abi | clang sizeof=64 align=16 packed=false
#[repr(C, align(16))]
#[derive(Copy, Clone)]
pub struct page {
    _pad_0: [u8; 64],
}
unsafe impl Sync for page {}
const _: [(); 64] = [(); core::mem::size_of::<page>()];
const _: [(); 16] = [(); core::mem::align_of::<page>()];

// kernel-abi | clang sizeof=1664 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct page_pool {
    _pad_0: [u8; 1664],
}
unsafe impl Sync for page_pool {}
const _: [(); 1664] = [(); core::mem::size_of::<page_pool>()];
const _: [(); 64] = [(); core::mem::align_of::<page_pool>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_cp_stats {
    pub pdev_obj: *mut wlan_objmgr_pdev, // offset=0
    pub pdev_stats: *mut pdev_mc_cp_stats, // offset=8
    pub pdev_comp_priv_obj: [*mut core::ffi::c_void; 1], // offset=16
    pub pdev_cp_stats_lock: qdf_spinlock, // offset=24
}
unsafe impl Sync for pdev_cp_stats {}
const _: [(); 40] = [(); core::mem::size_of::<pdev_cp_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<pdev_cp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(pdev_cp_stats, pdev_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(pdev_cp_stats, pdev_stats)];
const _: [(); 16] = [(); core::mem::offset_of!(pdev_cp_stats, pdev_comp_priv_obj)];
const _: [(); 24] = [(); core::mem::offset_of!(pdev_cp_stats, pdev_cp_stats_lock)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_dcs_freq_ctrl_params {
    pub disable_threshold_per_5mins: u8, // offset=0
    _pad_0: [u8; 3],
    pub restart_delay: u32, // offset=4
    pub timestamp: [u64; 10], // offset=8
    pub dcs_happened_count: u64, // offset=88
    pub disable_delay_process: bool, // offset=96
    _pad_1: [u8; 7],
}
unsafe impl Sync for pdev_dcs_freq_ctrl_params {}
const _: [(); 104] = [(); core::mem::size_of::<pdev_dcs_freq_ctrl_params>()];
const _: [(); 8] = [(); core::mem::align_of::<pdev_dcs_freq_ctrl_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pdev_dcs_freq_ctrl_params, disable_threshold_per_5mins)];
const _: [(); 4] = [(); core::mem::offset_of!(pdev_dcs_freq_ctrl_params, restart_delay)];
const _: [(); 8] = [(); core::mem::offset_of!(pdev_dcs_freq_ctrl_params, timestamp)];
const _: [(); 88] = [(); core::mem::offset_of!(pdev_dcs_freq_ctrl_params, dcs_happened_count)];
const _: [(); 96] = [(); core::mem::offset_of!(pdev_dcs_freq_ctrl_params, disable_delay_process)];

// kernel-abi | clang sizeof=116 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_dcs_im_stats {
    pub prev_dcs_im_stats: wlan_host_dcs_im_tgt_stats, // offset=0
    pub user_dcs_im_stats: wlan_host_dcs_im_user_stats, // offset=68
    pub dcs_ch_util_im_stats: wlan_host_dcs_ch_util_stats, // offset=92
    pub im_intfr_cnt: u8, // offset=112
    pub im_samp_cnt: u8, // offset=113
    _pad_0: [u8; 2],
}
unsafe impl Sync for pdev_dcs_im_stats {}
const _: [(); 116] = [(); core::mem::size_of::<pdev_dcs_im_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<pdev_dcs_im_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(pdev_dcs_im_stats, prev_dcs_im_stats)];
const _: [(); 68] = [(); core::mem::offset_of!(pdev_dcs_im_stats, user_dcs_im_stats)];
const _: [(); 92] = [(); core::mem::offset_of!(pdev_dcs_im_stats, dcs_ch_util_im_stats)];
const _: [(); 112] = [(); core::mem::offset_of!(pdev_dcs_im_stats, im_intfr_cnt)];
const _: [(); 113] = [(); core::mem::offset_of!(pdev_dcs_im_stats, im_samp_cnt)];

// kernel-abi | clang sizeof=60 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_dcs_params {
    pub dcs_enable_cfg: u8, // offset=0
    pub dcs_enable: u8, // offset=1
    pub dcs_algorithm_process: bool, // offset=2
    pub force_disable_algorithm: bool, // offset=3
    pub dcs_debug: u32, // offset=4
    pub phy_err_penalty: u32, // offset=8
    pub phy_err_threshold: u32, // offset=12
    pub radar_err_threshold: u32, // offset=16
    pub coch_intfr_threshold: u32, // offset=20
    pub dcs_trnsprt_rjt_threshold_cu: u32, // offset=24
    pub user_max_cu: u32, // offset=28
    pub intfr_detection_threshold: u32, // offset=32
    pub intfr_detection_window: u32, // offset=36
    pub tx_err_threshold: u32, // offset=40
    pub user_request_count: u32, // offset=44
    pub notify_user: u8, // offset=48
    pub dcs_enable_cfg_per_mode: [wlan_dcs_cfg; 4], // offset=49
    pub intfr_detection_threshold_per_mode: [u8; 4], // offset=53
    _pad_0: [u8; 3],
}
unsafe impl Sync for pdev_dcs_params {}
const _: [(); 60] = [(); core::mem::size_of::<pdev_dcs_params>()];
const _: [(); 4] = [(); core::mem::align_of::<pdev_dcs_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pdev_dcs_params, dcs_enable_cfg)];
const _: [(); 1] = [(); core::mem::offset_of!(pdev_dcs_params, dcs_enable)];
const _: [(); 2] = [(); core::mem::offset_of!(pdev_dcs_params, dcs_algorithm_process)];
const _: [(); 3] = [(); core::mem::offset_of!(pdev_dcs_params, force_disable_algorithm)];
const _: [(); 4] = [(); core::mem::offset_of!(pdev_dcs_params, dcs_debug)];
const _: [(); 8] = [(); core::mem::offset_of!(pdev_dcs_params, phy_err_penalty)];
const _: [(); 12] = [(); core::mem::offset_of!(pdev_dcs_params, phy_err_threshold)];
const _: [(); 16] = [(); core::mem::offset_of!(pdev_dcs_params, radar_err_threshold)];
const _: [(); 20] = [(); core::mem::offset_of!(pdev_dcs_params, coch_intfr_threshold)];
const _: [(); 24] = [(); core::mem::offset_of!(pdev_dcs_params, dcs_trnsprt_rjt_threshold_cu)];
const _: [(); 28] = [(); core::mem::offset_of!(pdev_dcs_params, user_max_cu)];
const _: [(); 32] = [(); core::mem::offset_of!(pdev_dcs_params, intfr_detection_threshold)];
const _: [(); 36] = [(); core::mem::offset_of!(pdev_dcs_params, intfr_detection_window)];
const _: [(); 40] = [(); core::mem::offset_of!(pdev_dcs_params, tx_err_threshold)];
const _: [(); 44] = [(); core::mem::offset_of!(pdev_dcs_params, user_request_count)];
const _: [(); 48] = [(); core::mem::offset_of!(pdev_dcs_params, notify_user)];
const _: [(); 49] = [(); core::mem::offset_of!(pdev_dcs_params, dcs_enable_cfg_per_mode)];
const _: [(); 53] = [(); core::mem::offset_of!(pdev_dcs_params, intfr_detection_threshold_per_mode)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_dcs_timer_args {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub pdev_id: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for pdev_dcs_timer_args {}
const _: [(); 16] = [(); core::mem::size_of::<pdev_dcs_timer_args>()];
const _: [(); 8] = [(); core::mem::align_of::<pdev_dcs_timer_args>()];
const _: [(); 0] = [(); core::mem::offset_of!(pdev_dcs_timer_args, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(pdev_dcs_timer_args, pdev_id)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_mc_cp_extd_stats {
    pub pdev_id: u32, // offset=0
    pub my_rx_count: u32, // offset=4
    pub rx_matched_11ax_msdu_cnt: u32, // offset=8
    pub rx_other_11ax_msdu_cnt: u32, // offset=12
}
unsafe impl Sync for pdev_mc_cp_extd_stats {}
const _: [(); 16] = [(); core::mem::size_of::<pdev_mc_cp_extd_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<pdev_mc_cp_extd_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(pdev_mc_cp_extd_stats, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(pdev_mc_cp_extd_stats, my_rx_count)];
const _: [(); 8] = [(); core::mem::offset_of!(pdev_mc_cp_extd_stats, rx_matched_11ax_msdu_cnt)];
const _: [(); 12] = [(); core::mem::offset_of!(pdev_mc_cp_extd_stats, rx_other_11ax_msdu_cnt)];

// kernel-abi | clang sizeof=12672 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_mc_cp_stats {
    pub max_pwr: i32, // offset=0
    pub pdev_id: u32, // offset=4
    pub rx_clear_count: u32, // offset=8
    pub cycle_count: u32, // offset=12
    pub tx_frame_count: u32, // offset=16
    pub chan_stats: per_channel_stats, // offset=20
}
unsafe impl Sync for pdev_mc_cp_stats {}
const _: [(); 12672] = [(); core::mem::size_of::<pdev_mc_cp_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<pdev_mc_cp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(pdev_mc_cp_stats, max_pwr)];
const _: [(); 4] = [(); core::mem::offset_of!(pdev_mc_cp_stats, pdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(pdev_mc_cp_stats, rx_clear_count)];
const _: [(); 12] = [(); core::mem::offset_of!(pdev_mc_cp_stats, cycle_count)];
const _: [(); 16] = [(); core::mem::offset_of!(pdev_mc_cp_stats, tx_frame_count)];
const _: [(); 20] = [(); core::mem::offset_of!(pdev_mc_cp_stats, chan_stats)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_osif_priv {
    pub wiphy: *mut wiphy, // offset=0
    _pad_0: [u8; 32],
}
unsafe impl Sync for pdev_osif_priv {}
const _: [(); 40] = [(); core::mem::size_of::<pdev_osif_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<pdev_osif_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(pdev_osif_priv, wiphy)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_params {
    pub param_id: u32, // offset=0
    pub param_value: u32, // offset=4
    _pad_0: [u8; 4],
}
unsafe impl Sync for pdev_params {}
const _: [(); 12] = [(); core::mem::size_of::<pdev_params>()];
const _: [(); 4] = [(); core::mem::align_of::<pdev_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pdev_params, param_id)];
const _: [(); 4] = [(); core::mem::offset_of!(pdev_params, param_value)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_active_traffic_map_params {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub active_traffic_map: u32, // offset=12
}
unsafe impl Sync for peer_active_traffic_map_params {}
const _: [(); 16] = [(); core::mem::size_of::<peer_active_traffic_map_params>()];
const _: [(); 4] = [(); core::mem::align_of::<peer_active_traffic_map_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_active_traffic_map_params, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(peer_active_traffic_map_params, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(peer_active_traffic_map_params, active_traffic_map)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_adv_mc_cp_stats {
    pub peer_macaddr: [u8; 6], // offset=0
    _pad_0: [u8; 2],
    pub fcs_count: u32, // offset=8
    pub rx_count: u32, // offset=12
    pub rx_bytes: u64, // offset=16
}
unsafe impl Sync for peer_adv_mc_cp_stats {}
const _: [(); 24] = [(); core::mem::size_of::<peer_adv_mc_cp_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<peer_adv_mc_cp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_adv_mc_cp_stats, peer_macaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(peer_adv_mc_cp_stats, fcs_count)];
const _: [(); 12] = [(); core::mem::offset_of!(peer_adv_mc_cp_stats, rx_count)];
const _: [(); 16] = [(); core::mem::offset_of!(peer_adv_mc_cp_stats, rx_bytes)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_cp_stats {
    pub peer_obj: *mut wlan_objmgr_peer, // offset=0
    pub peer_stats: *mut peer_mc_cp_stats, // offset=8
    pub peer_comp_priv_obj: [*mut core::ffi::c_void; 1], // offset=16
    pub peer_cp_stats_lock: qdf_spinlock, // offset=24
    pub rx_pnerr_stats_inc: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, u32)>, // offset=40
    pub twt_param: [twt_session_stats_info; 1], // offset=48
    _pad_0: [u8; 4],
}
unsafe impl Sync for peer_cp_stats {}
const _: [(); 104] = [(); core::mem::size_of::<peer_cp_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<peer_cp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_cp_stats, peer_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(peer_cp_stats, peer_stats)];
const _: [(); 16] = [(); core::mem::offset_of!(peer_cp_stats, peer_comp_priv_obj)];
const _: [(); 24] = [(); core::mem::offset_of!(peer_cp_stats, peer_cp_stats_lock)];
const _: [(); 40] = [(); core::mem::offset_of!(peer_cp_stats, rx_pnerr_stats_inc)];
const _: [(); 48] = [(); core::mem::offset_of!(peer_cp_stats, twt_param)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_delete_all_params {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub peer_type_bitmap: u32, // offset=4
}
unsafe impl Sync for peer_delete_all_params {}
const _: [(); 8] = [(); core::mem::size_of::<peer_delete_all_params>()];
const _: [(); 4] = [(); core::mem::align_of::<peer_delete_all_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_delete_all_params, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(peer_delete_all_params, peer_type_bitmap)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_extd_stats {
    pub peer_macaddr: [u8; 6], // offset=0
    _pad_0: [u8; 22],
    pub rx_mc_bc_cnt: u32, // offset=28
}
unsafe impl Sync for peer_extd_stats {}
const _: [(); 32] = [(); core::mem::size_of::<peer_extd_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<peer_extd_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_extd_stats, peer_macaddr)];
const _: [(); 28] = [(); core::mem::offset_of!(peer_extd_stats, rx_mc_bc_cnt)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_mc_cp_stats {
    pub tx_rate: u32, // offset=0
    pub rx_rate: u32, // offset=4
    pub peer_rssi: i8, // offset=8
    pub peer_macaddr: [u8; 6], // offset=9
    _pad_0: [u8; 1],
    pub extd_stats: *mut peer_extd_stats, // offset=16
    pub adv_stats: *mut peer_adv_mc_cp_stats, // offset=24
    pub twt_param: [wmi_host_twt_session_stats_info; 1], // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for peer_mc_cp_stats {}
const _: [(); 88] = [(); core::mem::size_of::<peer_mc_cp_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<peer_mc_cp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_mc_cp_stats, tx_rate)];
const _: [(); 4] = [(); core::mem::offset_of!(peer_mc_cp_stats, rx_rate)];
const _: [(); 8] = [(); core::mem::offset_of!(peer_mc_cp_stats, peer_rssi)];
const _: [(); 9] = [(); core::mem::offset_of!(peer_mc_cp_stats, peer_macaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(peer_mc_cp_stats, extd_stats)];
const _: [(); 24] = [(); core::mem::offset_of!(peer_mc_cp_stats, adv_stats)];
const _: [(); 32] = [(); core::mem::offset_of!(peer_mc_cp_stats, twt_param)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_nan_datapath_map {
    pub vdev_id: u32, // offset=0
    pub peer_ndi_mac_addr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 14],
    pub ndp_instance_id: u32, // offset=24
}
unsafe impl Sync for peer_nan_datapath_map {}
const _: [(); 28] = [(); core::mem::size_of::<peer_nan_datapath_map>()];
const _: [(); 4] = [(); core::mem::align_of::<peer_nan_datapath_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_nan_datapath_map, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(peer_nan_datapath_map, peer_ndi_mac_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(peer_nan_datapath_map, ndp_instance_id)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_stats_info_ext_event {
    pub peer_macaddr: qdf_mac_addr, // offset=0
    _pad_0: [u8; 2],
    pub tx_packets: u32, // offset=8
    _pad_1: [u8; 4],
    pub tx_bytes: u64, // offset=16
    pub rx_packets: u32, // offset=24
    _pad_2: [u8; 4],
    pub rx_bytes: u64, // offset=32
    pub tx_retries: u32, // offset=40
    pub tx_failed: u32, // offset=44
    pub tx_succeed: u32, // offset=48
    pub rssi: i32, // offset=52
    pub tx_rate: u32, // offset=56
    pub tx_rate_code: u32, // offset=60
    pub rx_rate: u32, // offset=64
    pub rx_rate_code: u32, // offset=68
    pub peer_rssi_per_chain: [i32; 8], // offset=72
    pub num_tx_rate_counts: u32, // offset=104
    pub num_rx_rate_counts: u32, // offset=108
    pub tx_pkt_per_mcs: *mut u32, // offset=112
    pub rx_pkt_per_mcs: *mut u32, // offset=120
}
unsafe impl Sync for peer_stats_info_ext_event {}
const _: [(); 128] = [(); core::mem::size_of::<peer_stats_info_ext_event>()];
const _: [(); 8] = [(); core::mem::align_of::<peer_stats_info_ext_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_stats_info_ext_event, peer_macaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(peer_stats_info_ext_event, tx_packets)];
const _: [(); 16] = [(); core::mem::offset_of!(peer_stats_info_ext_event, tx_bytes)];
const _: [(); 24] = [(); core::mem::offset_of!(peer_stats_info_ext_event, rx_packets)];
const _: [(); 32] = [(); core::mem::offset_of!(peer_stats_info_ext_event, rx_bytes)];
const _: [(); 40] = [(); core::mem::offset_of!(peer_stats_info_ext_event, tx_retries)];
const _: [(); 44] = [(); core::mem::offset_of!(peer_stats_info_ext_event, tx_failed)];
const _: [(); 48] = [(); core::mem::offset_of!(peer_stats_info_ext_event, tx_succeed)];
const _: [(); 52] = [(); core::mem::offset_of!(peer_stats_info_ext_event, rssi)];
const _: [(); 56] = [(); core::mem::offset_of!(peer_stats_info_ext_event, tx_rate)];
const _: [(); 60] = [(); core::mem::offset_of!(peer_stats_info_ext_event, tx_rate_code)];
const _: [(); 64] = [(); core::mem::offset_of!(peer_stats_info_ext_event, rx_rate)];
const _: [(); 68] = [(); core::mem::offset_of!(peer_stats_info_ext_event, rx_rate_code)];
const _: [(); 72] = [(); core::mem::offset_of!(peer_stats_info_ext_event, peer_rssi_per_chain)];
const _: [(); 104] = [(); core::mem::offset_of!(peer_stats_info_ext_event, num_tx_rate_counts)];
const _: [(); 108] = [(); core::mem::offset_of!(peer_stats_info_ext_event, num_rx_rate_counts)];
const _: [(); 112] = [(); core::mem::offset_of!(peer_stats_info_ext_event, tx_pkt_per_mcs)];
const _: [(); 120] = [(); core::mem::offset_of!(peer_stats_info_ext_event, rx_pkt_per_mcs)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_stats_request_params {
    pub request_type: u32, // offset=0
    pub vdev_id: u32, // offset=4
    pub peer_mac_addr: [u8; 6], // offset=8
    _pad_0: [u8; 2],
    pub reset_after_request: u32, // offset=16
}
unsafe impl Sync for peer_stats_request_params {}
const _: [(); 20] = [(); core::mem::size_of::<peer_stats_request_params>()];
const _: [(); 4] = [(); core::mem::align_of::<peer_stats_request_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_stats_request_params, request_type)];
const _: [(); 4] = [(); core::mem::offset_of!(peer_stats_request_params, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(peer_stats_request_params, peer_mac_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(peer_stats_request_params, reset_after_request)];

// kernel-abi | clang sizeof=344 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pending_stats_requests {
    pub type_map: u32, // offset=0
    _pad_0: [u8; 4],
    pub req: [request_info; 7], // offset=8
}
unsafe impl Sync for pending_stats_requests {}
const _: [(); 344] = [(); core::mem::size_of::<pending_stats_requests>()];
const _: [(); 8] = [(); core::mem::align_of::<pending_stats_requests>()];
const _: [(); 0] = [(); core::mem::offset_of!(pending_stats_requests, type_map)];
const _: [(); 8] = [(); core::mem::offset_of!(pending_stats_requests, req)];

// kernel-abi | clang sizeof=12652 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct per_channel_stats {
    pub total_channel: u8, // offset=0
    _pad_0: [u8; 3],
    pub channel_status_list: [channel_status; 102], // offset=4
}
unsafe impl Sync for per_channel_stats {}
const _: [(); 12652] = [(); core::mem::size_of::<per_channel_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<per_channel_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(per_channel_stats, total_channel)];
const _: [(); 4] = [(); core::mem::offset_of!(per_channel_stats, channel_status_list)];

// kernel-abi | clang sizeof=296 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pld_soc_info {
    pub v_addr: *mut core::ffi::c_void, // offset=0
    _pad_0: [u8; 276],
    pub hw_cap_info: pld_wlan_hw_cap_info, // offset=284
}
unsafe impl Sync for pld_soc_info {}
const _: [(); 296] = [(); core::mem::size_of::<pld_soc_info>()];
const _: [(); 8] = [(); core::mem::align_of::<pld_soc_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(pld_soc_info, v_addr)];
const _: [(); 284] = [(); core::mem::offset_of!(pld_soc_info, hw_cap_info)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pld_wlan_hw_cap_info {
    pub nss: u32, // offset=0
    pub bw: u32, // offset=4
    pub qam: u32, // offset=8
}
unsafe impl Sync for pld_wlan_hw_cap_info {}
const _: [(); 12] = [(); core::mem::size_of::<pld_wlan_hw_cap_info>()];
const _: [(); 4] = [(); core::mem::align_of::<pld_wlan_hw_cap_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(pld_wlan_hw_cap_info, nss)];
const _: [(); 4] = [(); core::mem::offset_of!(pld_wlan_hw_cap_info, bw)];
const _: [(); 8] = [(); core::mem::offset_of!(pld_wlan_hw_cap_info, qam)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmf_bcn_protect_stats {
    pub pmf_bcn_stats_valid: bool, // offset=0
    _pad_0: [u8; 3],
    pub igtk_mic_fail_cnt: u32, // offset=4
    pub igtk_replay_cnt: u32, // offset=8
    pub bcn_mic_fail_cnt: u32, // offset=12
    pub bcn_replay_cnt: u32, // offset=16
}
unsafe impl Sync for pmf_bcn_protect_stats {}
const _: [(); 20] = [(); core::mem::size_of::<pmf_bcn_protect_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<pmf_bcn_protect_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmf_bcn_protect_stats, pmf_bcn_stats_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(pmf_bcn_protect_stats, igtk_mic_fail_cnt)];
const _: [(); 8] = [(); core::mem::offset_of!(pmf_bcn_protect_stats, igtk_replay_cnt)];
const _: [(); 12] = [(); core::mem::offset_of!(pmf_bcn_protect_stats, bcn_mic_fail_cnt)];
const _: [(); 16] = [(); core::mem::offset_of!(pmf_bcn_protect_stats, bcn_replay_cnt)];

// kernel-abi | clang sizeof=516 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct policy_mgr_pcl_list {
    pub pcl_list: [u32; 102], // offset=0
    pub weight_list: [u8; 102], // offset=408
    _pad_0: [u8; 2],
    pub pcl_len: u32, // offset=512
}
unsafe impl Sync for policy_mgr_pcl_list {}
const _: [(); 516] = [(); core::mem::size_of::<policy_mgr_pcl_list>()];
const _: [(); 4] = [(); core::mem::align_of::<policy_mgr_pcl_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(policy_mgr_pcl_list, pcl_list)];
const _: [(); 408] = [(); core::mem::offset_of!(policy_mgr_pcl_list, weight_list)];
const _: [(); 512] = [(); core::mem::offset_of!(policy_mgr_pcl_list, pcl_len)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct policy_mgr_vdev_entry_info {
    _pad_0: [u8; 12],
    pub mhz: u32, // offset=12
    pub chan_width: u32, // offset=16
    pub mac_id: u32, // offset=20
    _pad_1: [u8; 4],
}
unsafe impl Sync for policy_mgr_vdev_entry_info {}
const _: [(); 28] = [(); core::mem::size_of::<policy_mgr_vdev_entry_info>()];
const _: [(); 4] = [(); core::mem::align_of::<policy_mgr_vdev_entry_info>()];
const _: [(); 12] = [(); core::mem::offset_of!(policy_mgr_vdev_entry_info, mhz)];
const _: [(); 16] = [(); core::mem::offset_of!(policy_mgr_vdev_entry_info, chan_width)];
const _: [(); 20] = [(); core::mem::offset_of!(policy_mgr_vdev_entry_info, mac_id)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct policy_notifier_data {
    pub flow: flow_info, // offset=0
    pub policy_id: u64, // offset=48
    pub prio: u8, // offset=56
    _pad_0: [u8; 7],
}
unsafe impl Sync for policy_notifier_data {}
const _: [(); 64] = [(); core::mem::size_of::<policy_notifier_data>()];
const _: [(); 8] = [(); core::mem::align_of::<policy_notifier_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(policy_notifier_data, flow)];
const _: [(); 48] = [(); core::mem::offset_of!(policy_notifier_data, policy_id)];
const _: [(); 56] = [(); core::mem::offset_of!(policy_notifier_data, prio)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_dir_entry { _opaque: [u8; 0] }
unsafe impl Sync for proc_dir_entry {}

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_ops {
    _pad_0: [u8; 16],
    pub proc_read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=16
    _pad_1: [u8; 8],
    pub proc_write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    pub proc_lseek: Option<unsafe extern "C" fn(*mut file, i64, i32) -> i64>, // offset=40
    _pad_2: [u8; 40],
}
unsafe impl Sync for proc_ops {}
const _: [(); 88] = [(); core::mem::size_of::<proc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<proc_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(proc_ops, proc_read)];
const _: [(); 32] = [(); core::mem::offset_of!(proc_ops, proc_write)];
const _: [(); 40] = [(); core::mem::offset_of!(proc_ops, proc_lseek)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct psoc_cp_stats {
    pub psoc_obj: *mut wlan_objmgr_psoc, // offset=0
    pub psoc_comp_priv_obj: [*mut core::ffi::c_void; 1], // offset=8
    pub psoc_cp_stats_lock: qdf_spinlock, // offset=16
    _pad_0: [u8; 8],
    pub obj_stats: *mut psoc_mc_cp_stats, // offset=40
    pub legacy_stats_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=48
    pub get_infra_cp_stats: Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>, // offset=56
    pub infra_cp_stats_req_context: *mut core::ffi::c_void, // offset=64
}
unsafe impl Sync for psoc_cp_stats {}
const _: [(); 72] = [(); core::mem::size_of::<psoc_cp_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<psoc_cp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(psoc_cp_stats, psoc_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(psoc_cp_stats, psoc_comp_priv_obj)];
const _: [(); 16] = [(); core::mem::offset_of!(psoc_cp_stats, psoc_cp_stats_lock)];
const _: [(); 40] = [(); core::mem::offset_of!(psoc_cp_stats, obj_stats)];
const _: [(); 48] = [(); core::mem::offset_of!(psoc_cp_stats, legacy_stats_cb)];
const _: [(); 56] = [(); core::mem::offset_of!(psoc_cp_stats, get_infra_cp_stats)];
const _: [(); 64] = [(); core::mem::offset_of!(psoc_cp_stats, infra_cp_stats_req_context)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct psoc_dcs_cbk {
    pub cbk: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut dcs_param, *mut core::ffi::c_void)>, // offset=0
    pub arg: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for psoc_dcs_cbk {}
const _: [(); 16] = [(); core::mem::size_of::<psoc_dcs_cbk>()];
const _: [(); 8] = [(); core::mem::align_of::<psoc_dcs_cbk>()];
const _: [(); 0] = [(); core::mem::offset_of!(psoc_dcs_cbk, cbk)];
const _: [(); 8] = [(); core::mem::offset_of!(psoc_dcs_cbk, arg)];

// kernel-abi | clang sizeof=472 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct psoc_mc_cp_stats {
    pub is_cp_stats_suspended: bool, // offset=0
    _pad_0: [u8; 7],
    pub pending: pending_stats_requests, // offset=8
    pub wow_unspecified_wake_up_count: u32, // offset=352
    pub wow_stats: wake_lock_stats, // offset=356
    pub big_data_fw_support_enable: bool, // offset=464
    _pad_1: [u8; 7],
}
unsafe impl Sync for psoc_mc_cp_stats {}
const _: [(); 472] = [(); core::mem::size_of::<psoc_mc_cp_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<psoc_mc_cp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(psoc_mc_cp_stats, is_cp_stats_suspended)];
const _: [(); 8] = [(); core::mem::offset_of!(psoc_mc_cp_stats, pending)];
const _: [(); 352] = [(); core::mem::offset_of!(psoc_mc_cp_stats, wow_unspecified_wake_up_count)];
const _: [(); 356] = [(); core::mem::offset_of!(psoc_mc_cp_stats, wow_stats)];
const _: [(); 464] = [(); core::mem::offset_of!(psoc_mc_cp_stats, big_data_fw_support_enable)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qca_napi_cpu {
    pub state: u32, // offset=0
    pub core_id: i32, // offset=4
    pub cluster_id: i32, // offset=8
    _pad_0: [u8; 4],
    pub core_mask: cpumask, // offset=16
    pub thread_mask: cpumask, // offset=24
    pub max_freq: u32, // offset=32
    pub napis: u32, // offset=36
    _pad_1: [u8; 4],
    pub cluster_nxt: i32, // offset=44
}
unsafe impl Sync for qca_napi_cpu {}
const _: [(); 48] = [(); core::mem::size_of::<qca_napi_cpu>()];
const _: [(); 8] = [(); core::mem::align_of::<qca_napi_cpu>()];
const _: [(); 0] = [(); core::mem::offset_of!(qca_napi_cpu, state)];
const _: [(); 4] = [(); core::mem::offset_of!(qca_napi_cpu, core_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qca_napi_cpu, cluster_id)];
const _: [(); 16] = [(); core::mem::offset_of!(qca_napi_cpu, core_mask)];
const _: [(); 24] = [(); core::mem::offset_of!(qca_napi_cpu, thread_mask)];
const _: [(); 32] = [(); core::mem::offset_of!(qca_napi_cpu, max_freq)];
const _: [(); 36] = [(); core::mem::offset_of!(qca_napi_cpu, napis)];
const _: [(); 44] = [(); core::mem::offset_of!(qca_napi_cpu, cluster_nxt)];

// kernel-abi | clang sizeof=1704 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qca_napi_data {
    pub hif_softc: *mut hif_softc, // offset=0
    pub lock: qdf_spinlock, // offset=8
    pub state: u32, // offset=24
    pub ce_map: u32, // offset=28
    pub exec_map: u32, // offset=32
    pub user_cpu_affin_mask: u32, // offset=36
    pub napis: [*mut qca_napi_info; 12], // offset=40
    pub napi_cpu: [qca_napi_cpu; 32], // offset=136
    pub lilcl_head: i32, // offset=1672
    pub bigcl_head: i32, // offset=1676
    pub napi_mode: u32, // offset=1680
    _pad_0: [u8; 4],
    pub cpuhp_handler: *mut qdf_cpuhp_handler, // offset=1688
    pub flags: u8, // offset=1696
    _pad_1: [u8; 7],
}
unsafe impl Sync for qca_napi_data {}
const _: [(); 1704] = [(); core::mem::size_of::<qca_napi_data>()];
const _: [(); 8] = [(); core::mem::align_of::<qca_napi_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(qca_napi_data, hif_softc)];
const _: [(); 8] = [(); core::mem::offset_of!(qca_napi_data, lock)];
const _: [(); 24] = [(); core::mem::offset_of!(qca_napi_data, state)];
const _: [(); 28] = [(); core::mem::offset_of!(qca_napi_data, ce_map)];
const _: [(); 32] = [(); core::mem::offset_of!(qca_napi_data, exec_map)];
const _: [(); 36] = [(); core::mem::offset_of!(qca_napi_data, user_cpu_affin_mask)];
const _: [(); 40] = [(); core::mem::offset_of!(qca_napi_data, napis)];
const _: [(); 136] = [(); core::mem::offset_of!(qca_napi_data, napi_cpu)];
const _: [(); 1672] = [(); core::mem::offset_of!(qca_napi_data, lilcl_head)];
const _: [(); 1676] = [(); core::mem::offset_of!(qca_napi_data, bigcl_head)];
const _: [(); 1680] = [(); core::mem::offset_of!(qca_napi_data, napi_mode)];
const _: [(); 1688] = [(); core::mem::offset_of!(qca_napi_data, cpuhp_handler)];
const _: [(); 1696] = [(); core::mem::offset_of!(qca_napi_data, flags)];

// kernel-abi | clang sizeof=3392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qca_napi_info {
    pub netdev: *mut net_device, // offset=0
    pub hif_ctx: *mut core::ffi::c_void, // offset=8
    pub napi: napi_struct, // offset=16
    pub scale: u8, // offset=528
    pub id: u8, // offset=529
    pub cpu: u8, // offset=530
    _pad_0: [u8; 1],
    pub irq: i32, // offset=532
    pub cpumask: cpumask, // offset=536
    pub stats: [qca_napi_stat; 32], // offset=544
    pub offld_flush_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=2848
    pub rx_thread_napi: napi_struct, // offset=2856
    pub rx_thread_netdev: *mut net_device, // offset=3368
    pub lro_ctx: *mut qdf_lro_s, // offset=3376
    _pad_1: [u8; 8],
}
unsafe impl Sync for qca_napi_info {}
const _: [(); 3392] = [(); core::mem::size_of::<qca_napi_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qca_napi_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qca_napi_info, netdev)];
const _: [(); 8] = [(); core::mem::offset_of!(qca_napi_info, hif_ctx)];
const _: [(); 16] = [(); core::mem::offset_of!(qca_napi_info, napi)];
const _: [(); 528] = [(); core::mem::offset_of!(qca_napi_info, scale)];
const _: [(); 529] = [(); core::mem::offset_of!(qca_napi_info, id)];
const _: [(); 530] = [(); core::mem::offset_of!(qca_napi_info, cpu)];
const _: [(); 532] = [(); core::mem::offset_of!(qca_napi_info, irq)];
const _: [(); 536] = [(); core::mem::offset_of!(qca_napi_info, cpumask)];
const _: [(); 544] = [(); core::mem::offset_of!(qca_napi_info, stats)];
const _: [(); 2848] = [(); core::mem::offset_of!(qca_napi_info, offld_flush_cb)];
const _: [(); 2856] = [(); core::mem::offset_of!(qca_napi_info, rx_thread_napi)];
const _: [(); 3368] = [(); core::mem::offset_of!(qca_napi_info, rx_thread_netdev)];
const _: [(); 3376] = [(); core::mem::offset_of!(qca_napi_info, lro_ctx)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qca_napi_stat {
    pub napi_schedules: u32, // offset=0
    pub napi_polls: u32, // offset=4
    pub napi_completes: u32, // offset=8
    pub napi_workdone: u32, // offset=12
    pub cpu_corrected: u32, // offset=16
    pub napi_budget_uses: [u32; 4], // offset=20
    pub time_limit_reached: u32, // offset=36
    pub rxpkt_thresh_reached: u32, // offset=40
    _pad_0: [u8; 4],
    pub napi_max_poll_time: u64, // offset=48
    pub poll_time_buckets: [u32; 4], // offset=56
}
unsafe impl Sync for qca_napi_stat {}
const _: [(); 72] = [(); core::mem::size_of::<qca_napi_stat>()];
const _: [(); 8] = [(); core::mem::align_of::<qca_napi_stat>()];
const _: [(); 0] = [(); core::mem::offset_of!(qca_napi_stat, napi_schedules)];
const _: [(); 4] = [(); core::mem::offset_of!(qca_napi_stat, napi_polls)];
const _: [(); 8] = [(); core::mem::offset_of!(qca_napi_stat, napi_completes)];
const _: [(); 12] = [(); core::mem::offset_of!(qca_napi_stat, napi_workdone)];
const _: [(); 16] = [(); core::mem::offset_of!(qca_napi_stat, cpu_corrected)];
const _: [(); 20] = [(); core::mem::offset_of!(qca_napi_stat, napi_budget_uses)];
const _: [(); 36] = [(); core::mem::offset_of!(qca_napi_stat, time_limit_reached)];
const _: [(); 40] = [(); core::mem::offset_of!(qca_napi_stat, rxpkt_thresh_reached)];
const _: [(); 48] = [(); core::mem::offset_of!(qca_napi_stat, napi_max_poll_time)];
const _: [(); 56] = [(); core::mem::offset_of!(qca_napi_stat, poll_time_buckets)];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_cpu_mask { _opaque: [u8; 0] }
unsafe impl Sync for qdf_cpu_mask {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_cpuhp_handler { _opaque: [u8; 0] }
unsafe impl Sync for qdf_cpuhp_handler {}

// kernel-abi | clang sizeof=14 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct qdf_ether_header_t {
    pub ether_dhost: [u8; 6], // offset=0
    pub ether_shost: [u8; 6], // offset=6
    _pad_0: [u8; 2],
}
unsafe impl Sync for qdf_ether_header_t {}
const _: [(); 14] = [(); core::mem::size_of::<qdf_ether_header_t>()];
const _: [(); 2] = [(); core::mem::align_of::<qdf_ether_header_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(qdf_ether_header_t, ether_dhost)];
const _: [(); 6] = [(); core::mem::offset_of!(qdf_ether_header_t, ether_shost)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_evt {
    _pad_0: [u8; 40],
}
unsafe impl Sync for qdf_evt {}
const _: [(); 40] = [(); core::mem::size_of::<qdf_evt>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_evt>()];

// kernel-abi | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_ipv4_addr {
    pub bytes: [u8; 4], // offset=0
}
unsafe impl Sync for qdf_ipv4_addr {}
const _: [(); 4] = [(); core::mem::size_of::<qdf_ipv4_addr>()];
const _: [(); 1] = [(); core::mem::align_of::<qdf_ipv4_addr>()];
const _: [(); 0] = [(); core::mem::offset_of!(qdf_ipv4_addr, bytes)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_list_s {
    pub anchor: list_head, // offset=0
    pub count: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for qdf_list_s {}
const _: [(); 24] = [(); core::mem::size_of::<qdf_list_s>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_list_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(qdf_list_s, anchor)];
const _: [(); 16] = [(); core::mem::offset_of!(qdf_list_s, count)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_lock_s {
    _pad_0: [u8; 40],
}
unsafe impl Sync for qdf_lock_s {}
const _: [(); 40] = [(); core::mem::size_of::<qdf_lock_s>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_lock_s>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_lro_s {
    _empty: [u8; 0],
}
unsafe impl Sync for qdf_lro_s {}
const _: [(); 0] = [(); core::mem::size_of::<qdf_lro_s>()];
const _: [(); 1] = [(); core::mem::align_of::<qdf_lro_s>()];

// kernel-abi | clang sizeof=6 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_mac_addr {
    pub bytes: [u8; 6], // offset=0
}
unsafe impl Sync for qdf_mac_addr {}
const _: [(); 6] = [(); core::mem::size_of::<qdf_mac_addr>()];
const _: [(); 1] = [(); core::mem::align_of::<qdf_mac_addr>()];
const _: [(); 0] = [(); core::mem::offset_of!(qdf_mac_addr, bytes)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_mem_dma_page_t {
    _pad_0: [u8; 16],
    pub page_p_addr: u64, // offset=16
}
unsafe impl Sync for qdf_mem_dma_page_t {}
const _: [(); 24] = [(); core::mem::size_of::<qdf_mem_dma_page_t>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_mem_dma_page_t>()];
const _: [(); 16] = [(); core::mem::offset_of!(qdf_mem_dma_page_t, page_p_addr)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_mem_multi_page_t {
    pub num_element_per_page: u16, // offset=0
    pub num_pages: u16, // offset=2
    _pad_0: [u8; 4],
    pub dma_pages: *mut qdf_mem_dma_page_t, // offset=8
    pub cacheable_pages: *mut *mut core::ffi::c_void, // offset=16
    pub page_size: u64, // offset=24
    pub is_mem_prealloc: u8, // offset=32
    _pad_1: [u8; 7],
}
unsafe impl Sync for qdf_mem_multi_page_t {}
const _: [(); 40] = [(); core::mem::size_of::<qdf_mem_multi_page_t>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_mem_multi_page_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(qdf_mem_multi_page_t, num_element_per_page)];
const _: [(); 2] = [(); core::mem::offset_of!(qdf_mem_multi_page_t, num_pages)];
const _: [(); 8] = [(); core::mem::offset_of!(qdf_mem_multi_page_t, dma_pages)];
const _: [(); 16] = [(); core::mem::offset_of!(qdf_mem_multi_page_t, cacheable_pages)];
const _: [(); 24] = [(); core::mem::offset_of!(qdf_mem_multi_page_t, page_size)];
const _: [(); 32] = [(); core::mem::offset_of!(qdf_mem_multi_page_t, is_mem_prealloc)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_nbuf_cb {
    _pad_0: [u8; 8],
    pub u: __anon_rec_ff0a257cc1c2, // offset=8
}
unsafe impl Sync for qdf_nbuf_cb {}
const _: [(); 48] = [(); core::mem::size_of::<qdf_nbuf_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_nbuf_cb>()];
const _: [(); 8] = [(); core::mem::offset_of!(qdf_nbuf_cb, u)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_net_if { _opaque: [u8; 0] }
unsafe impl Sync for qdf_net_if {}

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_net_iphdr_t {
    _pad_0: [u8; 2],
    pub ip_len: u16, // offset=2
    _pad_1: [u8; 5],
    pub ip_proto: u8, // offset=9
    pub ip_check: u16, // offset=10
    pub ip_saddr: u32, // offset=12
    pub ip_daddr: u32, // offset=16
}
unsafe impl Sync for qdf_net_iphdr_t {}
impl qdf_net_iphdr_t {
    #[inline(always)]
    pub const unsafe fn __bf_get_ip_hl(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ip_hl(this: *mut Self, __val: u8) {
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
}
const _: [(); 20] = [(); core::mem::size_of::<qdf_net_iphdr_t>()];
const _: [(); 4] = [(); core::mem::align_of::<qdf_net_iphdr_t>()];
const _: [(); 2] = [(); core::mem::offset_of!(qdf_net_iphdr_t, ip_len)];
const _: [(); 9] = [(); core::mem::offset_of!(qdf_net_iphdr_t, ip_proto)];
const _: [(); 10] = [(); core::mem::offset_of!(qdf_net_iphdr_t, ip_check)];
const _: [(); 12] = [(); core::mem::offset_of!(qdf_net_iphdr_t, ip_saddr)];
const _: [(); 16] = [(); core::mem::offset_of!(qdf_net_iphdr_t, ip_daddr)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct qdf_net_tcphdr_t {
    pub source: u16, // offset=0
    pub dest: u16, // offset=2
    _pad_0: [u8; 16],
}
unsafe impl Sync for qdf_net_tcphdr_t {}
const _: [(); 20] = [(); core::mem::size_of::<qdf_net_tcphdr_t>()];
const _: [(); 4] = [(); core::mem::align_of::<qdf_net_tcphdr_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(qdf_net_tcphdr_t, source)];
const _: [(); 2] = [(); core::mem::offset_of!(qdf_net_tcphdr_t, dest)];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_net_udphdr_t {
    _pad_0: [u8; 4],
    pub udp_len: u16, // offset=4
    pub udp_cksum: u16, // offset=6
}
unsafe impl Sync for qdf_net_udphdr_t {}
const _: [(); 8] = [(); core::mem::size_of::<qdf_net_udphdr_t>()];
const _: [(); 2] = [(); core::mem::align_of::<qdf_net_udphdr_t>()];
const _: [(); 4] = [(); core::mem::offset_of!(qdf_net_udphdr_t, udp_len)];
const _: [(); 6] = [(); core::mem::offset_of!(qdf_net_udphdr_t, udp_cksum)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_notif_block {
    pub notif_block: notifier_block, // offset=0
    pub priv_data: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for qdf_notif_block {}
const _: [(); 32] = [(); core::mem::size_of::<qdf_notif_block>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_notif_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(qdf_notif_block, notif_block)];
const _: [(); 24] = [(); core::mem::offset_of!(qdf_notif_block, priv_data)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_notifer_data {
    pub hang_data: *mut u8, // offset=0
    pub offset: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for qdf_notifer_data {}
const _: [(); 16] = [(); core::mem::size_of::<qdf_notifer_data>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_notifer_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(qdf_notifer_data, hang_data)];
const _: [(); 8] = [(); core::mem::offset_of!(qdf_notifer_data, offset)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_op_sync { _opaque: [u8; 0] }
unsafe impl Sync for qdf_op_sync {}

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_periodic_work {
    _pad_0: [u8; 112],
}
unsafe impl Sync for qdf_periodic_work {}
const _: [(); 112] = [(); core::mem::size_of::<qdf_periodic_work>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_periodic_work>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_runtime_lock {
    pub lock: *mut hif_pm_runtime_lock, // offset=0
}
unsafe impl Sync for qdf_runtime_lock {}
const _: [(); 8] = [(); core::mem::size_of::<qdf_runtime_lock>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_runtime_lock>()];
const _: [(); 0] = [(); core::mem::offset_of!(qdf_runtime_lock, lock)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_shared_mem {
    _pad_0: [u8; 64],
}
unsafe impl Sync for qdf_shared_mem {}
const _: [(); 64] = [(); core::mem::size_of::<qdf_shared_mem>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_shared_mem>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_spinlock {
    _pad_0: [u8; 16],
}
unsafe impl Sync for qdf_spinlock {}
const _: [(); 16] = [(); core::mem::size_of::<qdf_spinlock>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_spinlock>()];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_tso_seg_elem_t {
    _pad_0: [u8; 192],
}
unsafe impl Sync for qdf_tso_seg_elem_t {}
const _: [(); 192] = [(); core::mem::size_of::<qdf_tso_seg_elem_t>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_tso_seg_elem_t>()];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_wake_lock {
    _pad_0: [u8; 200],
}
unsafe impl Sync for qdf_wake_lock {}
const _: [(); 200] = [(); core::mem::size_of::<qdf_wake_lock>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_wake_lock>()];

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
    _pad_0: [u8; 72],
}
unsafe impl Sync for qmi_txn {}
const _: [(); 72] = [(); core::mem::size_of::<qmi_txn>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_txn>()];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qwlan_hw {
    pub id: u32, // offset=0
    pub subid: u32, // offset=4
    pub name: *const u8, // offset=8
}
unsafe impl Sync for qwlan_hw {}
const _: [(); 16] = [(); core::mem::size_of::<qwlan_hw>()];
const _: [(); 8] = [(); core::mem::align_of::<qwlan_hw>()];
const _: [(); 0] = [(); core::mem::offset_of!(qwlan_hw, id)];
const _: [(); 4] = [(); core::mem::offset_of!(qwlan_hw, subid)];
const _: [(); 8] = [(); core::mem::offset_of!(qwlan_hw, name)];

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

// kernel-abi | clang sizeof=84 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct recv_bcn_stats {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub bcn_history: [bcn_his_info; 10], // offset=4
}
unsafe impl Sync for recv_bcn_stats {}
const _: [(); 84] = [(); core::mem::size_of::<recv_bcn_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<recv_bcn_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(recv_bcn_stats, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(recv_bcn_stats, bcn_history)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulatory_channel {
    pub center_freq: u32, // offset=0
    _pad_0: [u8; 4],
    pub state: u32, // offset=8
    _pad_1: [u8; 24],
}
unsafe impl Sync for regulatory_channel {}
const _: [(); 36] = [(); core::mem::size_of::<regulatory_channel>()];
const _: [(); 4] = [(); core::mem::align_of::<regulatory_channel>()];
const _: [(); 0] = [(); core::mem::offset_of!(regulatory_channel, center_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(regulatory_channel, state)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct request_info {
    pub cookie: *mut core::ffi::c_void, // offset=0
    pub u: __anon_rec_185dc9ff47d2, // offset=8
    pub vdev_id: u32, // offset=16
    pub pdev_id: u32, // offset=20
    pub peer_mac_addr: [u8; 6], // offset=24
    pub ml_vdev_info: mlo_stats_vdev_params, // offset=30
    pub ml_peer_mac_addr: [[u8; 6]; 2], // offset=33
    _pad_0: [u8; 3],
}
unsafe impl Sync for request_info {}
const _: [(); 48] = [(); core::mem::size_of::<request_info>()];
const _: [(); 8] = [(); core::mem::align_of::<request_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(request_info, cookie)];
const _: [(); 8] = [(); core::mem::offset_of!(request_info, u)];
const _: [(); 16] = [(); core::mem::offset_of!(request_info, vdev_id)];
const _: [(); 20] = [(); core::mem::offset_of!(request_info, pdev_id)];
const _: [(); 24] = [(); core::mem::offset_of!(request_info, peer_mac_addr)];
const _: [(); 30] = [(); core::mem::offset_of!(request_info, ml_vdev_info)];
const _: [(); 33] = [(); core::mem::offset_of!(request_info, ml_peer_mac_addr)];

// kernel-abi | clang sizeof=64 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct rx_flow_search_entry {
    _pad_0: [u8; 64],
}
unsafe impl Sync for rx_flow_search_entry {}
impl rx_flow_search_entry {
    #[inline(always)]
    pub const unsafe fn __bf_get_timestamp(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(52);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 4 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 32) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_timestamp(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(52);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 4 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 32) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 32) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 4 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 64] = [(); core::mem::size_of::<rx_flow_search_entry>()];
const _: [(); 4] = [(); core::mem::align_of::<rx_flow_search_entry>()];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scheduler_msg {
    pub r#type: u16, // offset=0
    _pad_0: [u8; 6],
    pub bodyptr: *mut core::ffi::c_void, // offset=8
    pub callback: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>, // offset=16
    pub flush_callback: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>, // offset=24
    _pad_1: [u8; 16],
}
unsafe impl Sync for scheduler_msg {}
const _: [(); 48] = [(); core::mem::size_of::<scheduler_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<scheduler_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(scheduler_msg, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(scheduler_msg, bodyptr)];
const _: [(); 16] = [(); core::mem::offset_of!(scheduler_msg, callback)];
const _: [(); 24] = [(); core::mem::offset_of!(scheduler_msg, flush_callback)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct seq_file {
    _pad_0: [u8; 112],
}
unsafe impl Sync for seq_file {}
const _: [(); 112] = [(); core::mem::size_of::<seq_file>()];
const _: [(); 8] = [(); core::mem::align_of::<seq_file>()];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct set_arp_stats {
    _pad_0: [u8; 32],
}
unsafe impl Sync for set_arp_stats {}
const _: [(); 32] = [(); core::mem::size_of::<set_arp_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<set_arp_stats>()];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sk_buff {
    pub next: *mut sk_buff, // offset=0
    _pad_0: [u8; 16],
    pub sk: *mut sock, // offset=24
    _pad_1: [u8; 8],
    pub cb: [u8; 48], // offset=40
    _pad_2: [u8; 36],
    pub queue_mapping: u16, // offset=124
    _pad_3: [u8; 22],
    pub hash: u32, // offset=148
    _pad_4: [u8; 12],
    pub mark: u32, // offset=164
    _pad_5: [u8; 8],
    pub protocol: u16, // offset=176
    _pad_6: [u8; 30],
    pub data: *mut u8, // offset=208
    _pad_7: [u8; 16],
}
unsafe impl Sync for sk_buff {}
impl sk_buff {
    #[inline(always)]
    pub const unsafe fn __bf_get_sw_hash(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(130);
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
    pub const unsafe fn __bf_set_sw_hash(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(130);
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
}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];
const _: [(); 0] = [(); core::mem::offset_of!(sk_buff, next)];
const _: [(); 24] = [(); core::mem::offset_of!(sk_buff, sk)];
const _: [(); 40] = [(); core::mem::offset_of!(sk_buff, cb)];
const _: [(); 124] = [(); core::mem::offset_of!(sk_buff, queue_mapping)];
const _: [(); 148] = [(); core::mem::offset_of!(sk_buff, hash)];
const _: [(); 164] = [(); core::mem::offset_of!(sk_buff, mark)];
const _: [(); 176] = [(); core::mem::offset_of!(sk_buff, protocol)];
const _: [(); 208] = [(); core::mem::offset_of!(sk_buff, data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sk_buff_head {
    pub next: *mut sk_buff, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for sk_buff_head {}
const _: [(); 24] = [(); core::mem::size_of::<sk_buff_head>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(sk_buff_head, next)];

// kernel-abi | clang sizeof=320 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct skb_shared_info {
    _pad_0: [u8; 24],
    pub gso_type: u32, // offset=24
    _pad_1: [u8; 292],
}
unsafe impl Sync for skb_shared_info {}
const _: [(); 320] = [(); core::mem::size_of::<skb_shared_info>()];
const _: [(); 8] = [(); core::mem::align_of::<skb_shared_info>()];
const _: [(); 24] = [(); core::mem::offset_of!(skb_shared_info, gso_type)];

// kernel-abi | clang sizeof=800 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sock {
    _pad_0: [u8; 572],
    pub sk_txhash: u32, // offset=572
    _pad_1: [u8; 224],
}
unsafe impl Sync for sock {}
impl sock {
    #[inline(always)]
    pub const unsafe fn __bf_get_sk_txtime_unused(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(670);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 6) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sk_txtime_unused(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(670);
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
}
const _: [(); 800] = [(); core::mem::size_of::<sock>()];
const _: [(); 8] = [(); core::mem::align_of::<sock>()];
const _: [(); 572] = [(); core::mem::offset_of!(sock, sk_txhash)];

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

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sr_cb {
    pub send_osif_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32)>, // offset=0
}
unsafe impl Sync for sr_cb {}
const _: [(); 8] = [(); core::mem::size_of::<sr_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<sr_cb>()];
const _: [(); 0] = [(); core::mem::offset_of!(sr_cb, send_osif_event)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sr_prohibit_param {
    pub vdev_id: u8, // offset=0
    pub sr_he_siga_val15_allowed: bool, // offset=1
}
unsafe impl Sync for sr_prohibit_param {}
const _: [(); 2] = [(); core::mem::size_of::<sr_prohibit_param>()];
const _: [(); 1] = [(); core::mem::align_of::<sr_prohibit_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(sr_prohibit_param, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(sr_prohibit_param, sr_he_siga_val15_allowed)];

// kernel-abi | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct stats_event {
    pub num_pdev_stats: u32, // offset=0
    _pad_0: [u8; 4],
    pub pdev_stats: *mut pdev_mc_cp_stats, // offset=8
    pub num_pdev_extd_stats: u32, // offset=16
    _pad_1: [u8; 4],
    pub pdev_extd_stats: *mut pdev_mc_cp_extd_stats, // offset=24
    pub num_peer_stats: u32, // offset=32
    _pad_2: [u8; 4],
    pub peer_stats: *mut peer_mc_cp_stats, // offset=40
    pub num_peer_adv_stats: u32, // offset=48
    _pad_3: [u8; 4],
    pub peer_adv_stats: *mut peer_adv_mc_cp_stats, // offset=56
    pub num_peer_extd_stats: u32, // offset=64
    _pad_4: [u8; 4],
    pub peer_extended_stats: *mut peer_extd_stats, // offset=72
    pub cca_stats: *mut congestion_stats_event, // offset=80
    pub num_summary_stats: u32, // offset=88
    _pad_5: [u8; 4],
    pub vdev_summary_stats: *mut summary_stats_event, // offset=96
    pub num_mib_stats: u32, // offset=104
    _pad_6: [u8; 4],
    pub mib_stats: *mut mib_stats_metrics, // offset=112
    pub num_chain_rssi_stats: u32, // offset=120
    _pad_7: [u8; 4],
    pub vdev_chain_rssi: *mut chain_rssi_event, // offset=128
    pub tx_rate: u32, // offset=136
    pub rx_rate: u32, // offset=140
    pub tx_rate_flags: u32, // offset=144
    pub last_event: u32, // offset=148
    pub mac_seq_num: u8, // offset=152
    _pad_8: [u8; 3],
    pub num_peer_stats_info_ext: u32, // offset=156
    pub peer_stats_info_ext: *mut peer_stats_info_ext_event, // offset=160
    pub bcn_protect_stats: pmf_bcn_protect_stats, // offset=168
    pub num_vdev_extd_stats: u32, // offset=188
    pub vdev_extd_stats: *mut vdev_summary_extd_stats, // offset=192
    pub num_recv_bcn_stats: u32, // offset=200
    _pad_9: [u8; 4],
    pub bcn_stats: *mut recv_bcn_stats, // offset=208
}
unsafe impl Sync for stats_event {}
const _: [(); 216] = [(); core::mem::size_of::<stats_event>()];
const _: [(); 8] = [(); core::mem::align_of::<stats_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(stats_event, num_pdev_stats)];
const _: [(); 8] = [(); core::mem::offset_of!(stats_event, pdev_stats)];
const _: [(); 16] = [(); core::mem::offset_of!(stats_event, num_pdev_extd_stats)];
const _: [(); 24] = [(); core::mem::offset_of!(stats_event, pdev_extd_stats)];
const _: [(); 32] = [(); core::mem::offset_of!(stats_event, num_peer_stats)];
const _: [(); 40] = [(); core::mem::offset_of!(stats_event, peer_stats)];
const _: [(); 48] = [(); core::mem::offset_of!(stats_event, num_peer_adv_stats)];
const _: [(); 56] = [(); core::mem::offset_of!(stats_event, peer_adv_stats)];
const _: [(); 64] = [(); core::mem::offset_of!(stats_event, num_peer_extd_stats)];
const _: [(); 72] = [(); core::mem::offset_of!(stats_event, peer_extended_stats)];
const _: [(); 80] = [(); core::mem::offset_of!(stats_event, cca_stats)];
const _: [(); 88] = [(); core::mem::offset_of!(stats_event, num_summary_stats)];
const _: [(); 96] = [(); core::mem::offset_of!(stats_event, vdev_summary_stats)];
const _: [(); 104] = [(); core::mem::offset_of!(stats_event, num_mib_stats)];
const _: [(); 112] = [(); core::mem::offset_of!(stats_event, mib_stats)];
const _: [(); 120] = [(); core::mem::offset_of!(stats_event, num_chain_rssi_stats)];
const _: [(); 128] = [(); core::mem::offset_of!(stats_event, vdev_chain_rssi)];
const _: [(); 136] = [(); core::mem::offset_of!(stats_event, tx_rate)];
const _: [(); 140] = [(); core::mem::offset_of!(stats_event, rx_rate)];
const _: [(); 144] = [(); core::mem::offset_of!(stats_event, tx_rate_flags)];
const _: [(); 148] = [(); core::mem::offset_of!(stats_event, last_event)];
const _: [(); 152] = [(); core::mem::offset_of!(stats_event, mac_seq_num)];
const _: [(); 156] = [(); core::mem::offset_of!(stats_event, num_peer_stats_info_ext)];
const _: [(); 160] = [(); core::mem::offset_of!(stats_event, peer_stats_info_ext)];
const _: [(); 168] = [(); core::mem::offset_of!(stats_event, bcn_protect_stats)];
const _: [(); 188] = [(); core::mem::offset_of!(stats_event, num_vdev_extd_stats)];
const _: [(); 192] = [(); core::mem::offset_of!(stats_event, vdev_extd_stats)];
const _: [(); 200] = [(); core::mem::offset_of!(stats_event, num_recv_bcn_stats)];
const _: [(); 208] = [(); core::mem::offset_of!(stats_event, bcn_stats)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct stats_request_params {
    pub stats_id: u32, // offset=0
    pub vdev_id: u8, // offset=4
    pub pdev_id: u8, // offset=5
    _pad_0: [u8; 4],
    pub is_qmi_send_support: bool, // offset=10
    _pad_1: [u8; 1],
}
unsafe impl Sync for stats_request_params {}
const _: [(); 12] = [(); core::mem::size_of::<stats_request_params>()];
const _: [(); 4] = [(); core::mem::align_of::<stats_request_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(stats_request_params, stats_id)];
const _: [(); 4] = [(); core::mem::offset_of!(stats_request_params, vdev_id)];
const _: [(); 5] = [(); core::mem::offset_of!(stats_request_params, pdev_id)];
const _: [(); 10] = [(); core::mem::offset_of!(stats_request_params, is_qmi_send_support)];

// kernel-abi | clang sizeof=100 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct summary_stats {
    pub snr: u32, // offset=0
    pub rssi: i8, // offset=4
    _pad_0: [u8; 19],
    pub multiple_retry_cnt: [u32; 4], // offset=24
    pub tx_frm_cnt: [u32; 4], // offset=40
    pub rx_frm_cnt: u32, // offset=56
    _pad_1: [u8; 4],
    pub fail_cnt: [u32; 4], // offset=64
    pub rts_fail_cnt: u32, // offset=80
    pub ack_fail_cnt: u32, // offset=84
    pub rts_succ_cnt: u32, // offset=88
    pub rx_discard_cnt: u32, // offset=92
    pub rx_error_cnt: u32, // offset=96
}
unsafe impl Sync for summary_stats {}
const _: [(); 100] = [(); core::mem::size_of::<summary_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<summary_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(summary_stats, snr)];
const _: [(); 4] = [(); core::mem::offset_of!(summary_stats, rssi)];
const _: [(); 24] = [(); core::mem::offset_of!(summary_stats, multiple_retry_cnt)];
const _: [(); 40] = [(); core::mem::offset_of!(summary_stats, tx_frm_cnt)];
const _: [(); 56] = [(); core::mem::offset_of!(summary_stats, rx_frm_cnt)];
const _: [(); 64] = [(); core::mem::offset_of!(summary_stats, fail_cnt)];
const _: [(); 80] = [(); core::mem::offset_of!(summary_stats, rts_fail_cnt)];
const _: [(); 84] = [(); core::mem::offset_of!(summary_stats, ack_fail_cnt)];
const _: [(); 88] = [(); core::mem::offset_of!(summary_stats, rts_succ_cnt)];
const _: [(); 92] = [(); core::mem::offset_of!(summary_stats, rx_discard_cnt)];
const _: [(); 96] = [(); core::mem::offset_of!(summary_stats, rx_error_cnt)];

// kernel-abi | clang sizeof=104 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct summary_stats_event {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub stats: summary_stats, // offset=4
}
unsafe impl Sync for summary_stats_event {}
const _: [(); 104] = [(); core::mem::size_of::<summary_stats_event>()];
const _: [(); 4] = [(); core::mem::align_of::<summary_stats_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(summary_stats_event, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(summary_stats_event, stats)];

// kernel-abi | clang sizeof=968 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct targetdef_s {
    _pad_0: [u8; 352],
    pub d_SR_WR_INDEX_ADDRESS: u32, // offset=352
    _pad_1: [u8; 612],
}
unsafe impl Sync for targetdef_s {}
const _: [(); 968] = [(); core::mem::size_of::<targetdef_s>()];
const _: [(); 4] = [(); core::mem::align_of::<targetdef_s>()];
const _: [(); 352] = [(); core::mem::offset_of!(targetdef_s, d_SR_WR_INDEX_ADDRESS)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 3968],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct tasklet_struct {
    _pad_0: [u8; 40],
}
unsafe impl Sync for tasklet_struct {}
const _: [(); 40] = [(); core::mem::size_of::<tasklet_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<tasklet_struct>()];

// kernel-abi | clang sizeof=1264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tcf_block {
    _pad_0: [u8; 16],
    pub lock: mutex, // offset=16
    pub chain_list: list_head, // offset=40
    _pad_1: [u8; 1208],
}
unsafe impl Sync for tcf_block {}
const _: [(); 1264] = [(); core::mem::size_of::<tcf_block>()];
const _: [(); 8] = [(); core::mem::align_of::<tcf_block>()];
const _: [(); 16] = [(); core::mem::offset_of!(tcf_block, lock)];
const _: [(); 40] = [(); core::mem::offset_of!(tcf_block, chain_list)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tcf_chain {
    pub filter_chain_lock: mutex, // offset=0
    pub filter_chain: *mut tcf_proto, // offset=24
    pub list: list_head, // offset=32
    _pad_0: [u8; 56],
}
unsafe impl Sync for tcf_chain {}
const _: [(); 104] = [(); core::mem::size_of::<tcf_chain>()];
const _: [(); 8] = [(); core::mem::align_of::<tcf_chain>()];
const _: [(); 0] = [(); core::mem::offset_of!(tcf_chain, filter_chain_lock)];
const _: [(); 24] = [(); core::mem::offset_of!(tcf_chain, filter_chain)];
const _: [(); 32] = [(); core::mem::offset_of!(tcf_chain, list)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tcf_proto {
    pub next: *mut tcf_proto, // offset=0
    _pad_0: [u8; 20],
    pub prio: u32, // offset=28
    _pad_1: [u8; 72],
}
unsafe impl Sync for tcf_proto {}
const _: [(); 104] = [(); core::mem::size_of::<tcf_proto>()];
const _: [(); 8] = [(); core::mem::align_of::<tcf_proto>()];
const _: [(); 0] = [(); core::mem::offset_of!(tcf_proto, next)];
const _: [(); 28] = [(); core::mem::offset_of!(tcf_proto, prio)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct thread_info {
    _pad_0: [u8; 16],
    pub cpu: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for thread_info {}
const _: [(); 24] = [(); core::mem::size_of::<thread_info>()];
const _: [(); 8] = [(); core::mem::align_of::<thread_info>()];
const _: [(); 16] = [(); core::mem::offset_of!(thread_info, cpu)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_ack_complete_event_param {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=12
    pub twt_cmd_ack: u32, // offset=16
    pub status: u32, // offset=20
}
unsafe impl Sync for twt_ack_complete_event_param {}
const _: [(); 24] = [(); core::mem::size_of::<twt_ack_complete_event_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_ack_complete_event_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_ack_complete_event_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_ack_complete_event_param, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_ack_complete_event_param, dialog_id)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_ack_complete_event_param, twt_cmd_ack)];
const _: [(); 20] = [(); core::mem::offset_of!(twt_ack_complete_event_param, status)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_ack_context {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=12
    pub twt_cmd_ack: u32, // offset=16
    pub status: u32, // offset=20
}
unsafe impl Sync for twt_ack_context {}
const _: [(); 24] = [(); core::mem::size_of::<twt_ack_context>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_ack_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_ack_context, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_ack_context, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_ack_context, dialog_id)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_ack_context, twt_cmd_ack)];
const _: [(); 20] = [(); core::mem::offset_of!(twt_ack_context, status)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_add_dialog_additional_params {
    _pad_0: [u8; 4],
    pub wake_dur_us: u32, // offset=4
    pub wake_intvl_us: u32, // offset=8
    pub sp_offset_us: u32, // offset=12
    pub sp_tsf_us_lo: u32, // offset=16
    pub sp_tsf_us_hi: u32, // offset=20
}
unsafe impl Sync for twt_add_dialog_additional_params {}
impl twt_add_dialog_additional_params {
    #[inline(always)]
    pub const unsafe fn __bf_get_announce(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_announce(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_bcast(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_bcast(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_implicit(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_implicit(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_info_frame_disabled(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_info_frame_disabled(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_protection(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_protection(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_renegotiate(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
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
    pub const unsafe fn __bf_set_renegotiate(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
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
    pub const unsafe fn __bf_get_trig_en(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_trig_en(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_twt_cmd(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_twt_cmd(this: *mut Self, __val: u32) {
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
const _: [(); 24] = [(); core::mem::size_of::<twt_add_dialog_additional_params>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_add_dialog_additional_params>()];
const _: [(); 4] = [(); core::mem::offset_of!(twt_add_dialog_additional_params, wake_dur_us)];
const _: [(); 8] = [(); core::mem::offset_of!(twt_add_dialog_additional_params, wake_intvl_us)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_add_dialog_additional_params, sp_offset_us)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_add_dialog_additional_params, sp_tsf_us_lo)];
const _: [(); 20] = [(); core::mem::offset_of!(twt_add_dialog_additional_params, sp_tsf_us_hi)];

// kernel-abi | clang sizeof=48 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_add_dialog_complete_event {
    pub params: twt_add_dialog_complete_event_param, // offset=0
    pub additional_params: twt_add_dialog_additional_params, // offset=24
}
unsafe impl Sync for twt_add_dialog_complete_event {}
const _: [(); 48] = [(); core::mem::size_of::<twt_add_dialog_complete_event>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_add_dialog_complete_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_add_dialog_complete_event, params)];
const _: [(); 24] = [(); core::mem::offset_of!(twt_add_dialog_complete_event, additional_params)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_add_dialog_complete_event_param {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=12
    pub status: u32, // offset=16
    pub num_additional_twt_params: u32, // offset=20
}
unsafe impl Sync for twt_add_dialog_complete_event_param {}
const _: [(); 24] = [(); core::mem::size_of::<twt_add_dialog_complete_event_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_add_dialog_complete_event_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_add_dialog_complete_event_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_add_dialog_complete_event_param, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_add_dialog_complete_event_param, dialog_id)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_add_dialog_complete_event_param, status)];
const _: [(); 20] = [(); core::mem::offset_of!(twt_add_dialog_complete_event_param, num_additional_twt_params)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_add_dialog_param {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=12
    pub wake_intvl_us: u32, // offset=16
    pub wake_intvl_mantis: u32, // offset=20
    pub min_wake_intvl_us: u32, // offset=24
    pub max_wake_intvl_us: u32, // offset=28
    pub wake_dura_us: u32, // offset=32
    pub min_wake_dura_us: u32, // offset=36
    pub max_wake_dura_us: u32, // offset=40
    pub sp_offset_us: u32, // offset=44
    pub twt_cmd: u32, // offset=48
    _pad_1: [u8; 4],
    pub wake_time_tsf: u64, // offset=56
    pub announce_timeout_us: u32, // offset=64
    _pad_2: [u8; 12],
}
unsafe impl Sync for twt_add_dialog_param {}
impl twt_add_dialog_param {
    #[inline(always)]
    pub const unsafe fn __bf_get_b_twt_persistence(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(54);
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
    pub const unsafe fn __bf_set_b_twt_persistence(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(54);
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
    pub const unsafe fn __bf_get_b_twt_recommendation(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(55);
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
    pub const unsafe fn __bf_set_b_twt_recommendation(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(55);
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
    pub const unsafe fn __bf_get_flag_bcast(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(52);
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
    pub const unsafe fn __bf_set_flag_bcast(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(52);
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
    pub const unsafe fn __bf_get_flag_flow_type(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(52);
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
    pub const unsafe fn __bf_set_flag_flow_type(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(52);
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
    pub const unsafe fn __bf_get_flag_protection(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(52);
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
    pub const unsafe fn __bf_set_flag_protection(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(52);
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
    pub const unsafe fn __bf_get_flag_trigger(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(52);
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
    pub const unsafe fn __bf_set_flag_trigger(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(52);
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
const _: [(); 80] = [(); core::mem::size_of::<twt_add_dialog_param>()];
const _: [(); 8] = [(); core::mem::align_of::<twt_add_dialog_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_add_dialog_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_add_dialog_param, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_add_dialog_param, dialog_id)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_add_dialog_param, wake_intvl_us)];
const _: [(); 20] = [(); core::mem::offset_of!(twt_add_dialog_param, wake_intvl_mantis)];
const _: [(); 24] = [(); core::mem::offset_of!(twt_add_dialog_param, min_wake_intvl_us)];
const _: [(); 28] = [(); core::mem::offset_of!(twt_add_dialog_param, max_wake_intvl_us)];
const _: [(); 32] = [(); core::mem::offset_of!(twt_add_dialog_param, wake_dura_us)];
const _: [(); 36] = [(); core::mem::offset_of!(twt_add_dialog_param, min_wake_dura_us)];
const _: [(); 40] = [(); core::mem::offset_of!(twt_add_dialog_param, max_wake_dura_us)];
const _: [(); 44] = [(); core::mem::offset_of!(twt_add_dialog_param, sp_offset_us)];
const _: [(); 48] = [(); core::mem::offset_of!(twt_add_dialog_param, twt_cmd)];
const _: [(); 56] = [(); core::mem::offset_of!(twt_add_dialog_param, wake_time_tsf)];
const _: [(); 64] = [(); core::mem::offset_of!(twt_add_dialog_param, announce_timeout_us)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_conc_context {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
}
unsafe impl Sync for twt_conc_context {}
const _: [(); 8] = [(); core::mem::size_of::<twt_conc_context>()];
const _: [(); 8] = [(); core::mem::align_of::<twt_conc_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_conc_context, psoc)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_del_dialog_complete_event_param {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=12
    pub status: u32, // offset=16
}
unsafe impl Sync for twt_del_dialog_complete_event_param {}
const _: [(); 20] = [(); core::mem::size_of::<twt_del_dialog_complete_event_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_del_dialog_complete_event_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_del_dialog_complete_event_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_del_dialog_complete_event_param, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_del_dialog_complete_event_param, dialog_id)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_del_dialog_complete_event_param, status)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_del_dialog_param {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=12
}
unsafe impl Sync for twt_del_dialog_param {}
const _: [(); 16] = [(); core::mem::size_of::<twt_del_dialog_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_del_dialog_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_del_dialog_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_del_dialog_param, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_del_dialog_param, dialog_id)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_disable_complete_event_param {
    pub pdev_id: u32, // offset=0
    pub status: u32, // offset=4
}
unsafe impl Sync for twt_disable_complete_event_param {}
const _: [(); 8] = [(); core::mem::size_of::<twt_disable_complete_event_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_disable_complete_event_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_disable_complete_event_param, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_disable_complete_event_param, status)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_disable_param {
    pub pdev_id: u32, // offset=0
    pub ext_conf_present: bool, // offset=4
    _pad_0: [u8; 3],
    pub twt_role: u32, // offset=8
    _pad_1: [u8; 4],
    pub dis_reason_code: u32, // offset=16
}
unsafe impl Sync for twt_disable_param {}
const _: [(); 20] = [(); core::mem::size_of::<twt_disable_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_disable_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_disable_param, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_disable_param, ext_conf_present)];
const _: [(); 8] = [(); core::mem::offset_of!(twt_disable_param, twt_role)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_disable_param, dis_reason_code)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_en_dis_context {
    pub twt_role: u32, // offset=0
    _pad_0: [u8; 4],
    pub context: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for twt_en_dis_context {}
const _: [(); 16] = [(); core::mem::size_of::<twt_en_dis_context>()];
const _: [(); 8] = [(); core::mem::align_of::<twt_en_dis_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_en_dis_context, twt_role)];
const _: [(); 8] = [(); core::mem::offset_of!(twt_en_dis_context, context)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_en_dis_priv {
    pub pdev_id: u32, // offset=0
    pub status: u32, // offset=4
}
unsafe impl Sync for twt_en_dis_priv {}
const _: [(); 8] = [(); core::mem::size_of::<twt_en_dis_priv>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_en_dis_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_en_dis_priv, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_en_dis_priv, status)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_enable_complete_event_param {
    pub pdev_id: u32, // offset=0
    pub status: u32, // offset=4
}
unsafe impl Sync for twt_enable_complete_event_param {}
const _: [(); 8] = [(); core::mem::size_of::<twt_enable_complete_event_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_enable_complete_event_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_enable_complete_event_param, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_enable_complete_event_param, status)];

// kernel-abi | clang sizeof=80 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_enable_param {
    pub pdev_id: u32, // offset=0
    pub sta_cong_timer_ms: u32, // offset=4
    _pad_0: [u8; 60],
    pub twt_role: u32, // offset=68
    pub twt_oper: u32, // offset=72
    pub ext_conf_present: bool, // offset=76
    _pad_1: [u8; 1],
    pub r_twt_enable: bool, // offset=78
    _pad_2: [u8; 1],
}
unsafe impl Sync for twt_enable_param {}
impl twt_enable_param {
    #[inline(always)]
    pub const unsafe fn __bf_get_b_twt_enable(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(77);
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
    pub const unsafe fn __bf_set_b_twt_enable(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(77);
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
const _: [(); 80] = [(); core::mem::size_of::<twt_enable_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_enable_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_enable_param, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_enable_param, sta_cong_timer_ms)];
const _: [(); 68] = [(); core::mem::offset_of!(twt_enable_param, twt_role)];
const _: [(); 72] = [(); core::mem::offset_of!(twt_enable_param, twt_oper)];
const _: [(); 76] = [(); core::mem::offset_of!(twt_enable_param, ext_conf_present)];
const _: [(); 78] = [(); core::mem::offset_of!(twt_enable_param, r_twt_enable)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_infra_cp_stats_event {
    _pad_0: [u8; 1],
    pub peer_macaddr: qdf_mac_addr, // offset=1
    _pad_1: [u8; 1],
    pub dialog_id: u32, // offset=8
    pub status: u32, // offset=12
    pub num_sp_cycles: u32, // offset=16
    pub avg_sp_dur_us: u32, // offset=20
    pub min_sp_dur_us: u32, // offset=24
    pub max_sp_dur_us: u32, // offset=28
    pub tx_mpdu_per_sp: u32, // offset=32
    pub rx_mpdu_per_sp: u32, // offset=36
    pub tx_bytes_per_sp: u32, // offset=40
    pub rx_bytes_per_sp: u32, // offset=44
    pub avg_eosp_sp_dur_us: u32, // offset=48
    pub eosp_sp_count: u32, // offset=52
}
unsafe impl Sync for twt_infra_cp_stats_event {}
const _: [(); 56] = [(); core::mem::size_of::<twt_infra_cp_stats_event>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_infra_cp_stats_event>()];
const _: [(); 1] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, peer_macaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, dialog_id)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, status)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, num_sp_cycles)];
const _: [(); 20] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, avg_sp_dur_us)];
const _: [(); 24] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, min_sp_dur_us)];
const _: [(); 28] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, max_sp_dur_us)];
const _: [(); 32] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, tx_mpdu_per_sp)];
const _: [(); 36] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, rx_mpdu_per_sp)];
const _: [(); 40] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, tx_bytes_per_sp)];
const _: [(); 44] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, rx_bytes_per_sp)];
const _: [(); 48] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, avg_eosp_sp_dur_us)];
const _: [(); 52] = [(); core::mem::offset_of!(twt_infra_cp_stats_event, eosp_sp_count)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_mc_cfg_params {
    pub enable_twt: bool, // offset=0
    pub twt_responder: bool, // offset=1
    pub twt_responder_orig: bool, // offset=2
    pub twt_requestor: bool, // offset=3
    pub twt_congestion_timeout: u32, // offset=4
    pub bcast_requestor_enabled: bool, // offset=8
    pub bcast_responder_enabled: bool, // offset=9
    pub enable_twt_24ghz: bool, // offset=10
    pub flex_twt_sched: bool, // offset=11
    pub req_flag: bool, // offset=12
    pub res_flag: bool, // offset=13
    pub is_twt_enabled_in_11n: bool, // offset=14
    pub rtwt_requestor_enabled: bool, // offset=15
    pub rtwt_responder_enabled: bool, // offset=16
    _pad_0: [u8; 3],
}
unsafe impl Sync for twt_mc_cfg_params {}
const _: [(); 20] = [(); core::mem::size_of::<twt_mc_cfg_params>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_mc_cfg_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_mc_cfg_params, enable_twt)];
const _: [(); 1] = [(); core::mem::offset_of!(twt_mc_cfg_params, twt_responder)];
const _: [(); 2] = [(); core::mem::offset_of!(twt_mc_cfg_params, twt_responder_orig)];
const _: [(); 3] = [(); core::mem::offset_of!(twt_mc_cfg_params, twt_requestor)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_mc_cfg_params, twt_congestion_timeout)];
const _: [(); 8] = [(); core::mem::offset_of!(twt_mc_cfg_params, bcast_requestor_enabled)];
const _: [(); 9] = [(); core::mem::offset_of!(twt_mc_cfg_params, bcast_responder_enabled)];
const _: [(); 10] = [(); core::mem::offset_of!(twt_mc_cfg_params, enable_twt_24ghz)];
const _: [(); 11] = [(); core::mem::offset_of!(twt_mc_cfg_params, flex_twt_sched)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_mc_cfg_params, req_flag)];
const _: [(); 13] = [(); core::mem::offset_of!(twt_mc_cfg_params, res_flag)];
const _: [(); 14] = [(); core::mem::offset_of!(twt_mc_cfg_params, is_twt_enabled_in_11n)];
const _: [(); 15] = [(); core::mem::offset_of!(twt_mc_cfg_params, rtwt_requestor_enabled)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_mc_cfg_params, rtwt_responder_enabled)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_notify_event_param {
    pub vdev_id: u32, // offset=0
    pub status: u32, // offset=4
}
unsafe impl Sync for twt_notify_event_param {}
const _: [(); 8] = [(); core::mem::size_of::<twt_notify_event_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_notify_event_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_notify_event_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_notify_event_param, status)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_nudge_dialog_cmd_param {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=12
    pub suspend_duration: u32, // offset=16
    pub next_twt_size: u32, // offset=20
    pub sp_start_offset: i32, // offset=24
}
unsafe impl Sync for twt_nudge_dialog_cmd_param {}
const _: [(); 28] = [(); core::mem::size_of::<twt_nudge_dialog_cmd_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_nudge_dialog_cmd_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_nudge_dialog_cmd_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_nudge_dialog_cmd_param, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_nudge_dialog_cmd_param, dialog_id)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_nudge_dialog_cmd_param, suspend_duration)];
const _: [(); 20] = [(); core::mem::offset_of!(twt_nudge_dialog_cmd_param, next_twt_size)];
const _: [(); 24] = [(); core::mem::offset_of!(twt_nudge_dialog_cmd_param, sp_start_offset)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_nudge_dialog_complete_event_param {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=12
    pub status: u32, // offset=16
    pub next_twt_tsf_us_lo: u32, // offset=20
    pub next_twt_tsf_us_hi: u32, // offset=24
}
unsafe impl Sync for twt_nudge_dialog_complete_event_param {}
const _: [(); 28] = [(); core::mem::size_of::<twt_nudge_dialog_complete_event_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_nudge_dialog_complete_event_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_nudge_dialog_complete_event_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_nudge_dialog_complete_event_param, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_nudge_dialog_complete_event_param, dialog_id)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_nudge_dialog_complete_event_param, status)];
const _: [(); 20] = [(); core::mem::offset_of!(twt_nudge_dialog_complete_event_param, next_twt_tsf_us_lo)];
const _: [(); 24] = [(); core::mem::offset_of!(twt_nudge_dialog_complete_event_param, next_twt_tsf_us_hi)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_pause_dialog_cmd_param {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=12
}
unsafe impl Sync for twt_pause_dialog_cmd_param {}
const _: [(); 16] = [(); core::mem::size_of::<twt_pause_dialog_cmd_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_pause_dialog_cmd_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_pause_dialog_cmd_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_pause_dialog_cmd_param, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_pause_dialog_cmd_param, dialog_id)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_pause_dialog_complete_event_param {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=12
    pub status: u32, // offset=16
}
unsafe impl Sync for twt_pause_dialog_complete_event_param {}
const _: [(); 20] = [(); core::mem::size_of::<twt_pause_dialog_complete_event_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_pause_dialog_complete_event_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_pause_dialog_complete_event_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_pause_dialog_complete_event_param, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_pause_dialog_complete_event_param, dialog_id)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_pause_dialog_complete_event_param, status)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_peer_priv_obj {
    pub twt_peer_lock: qdf_lock_s, // offset=0
    pub peer_capability: u8, // offset=40
    pub num_twt_sessions: u8, // offset=41
    _pad_0: [u8; 6],
    pub session_info: [twt_session; 1], // offset=48
}
unsafe impl Sync for twt_peer_priv_obj {}
const _: [(); 72] = [(); core::mem::size_of::<twt_peer_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<twt_peer_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_peer_priv_obj, twt_peer_lock)];
const _: [(); 40] = [(); core::mem::offset_of!(twt_peer_priv_obj, peer_capability)];
const _: [(); 41] = [(); core::mem::offset_of!(twt_peer_priv_obj, num_twt_sessions)];
const _: [(); 48] = [(); core::mem::offset_of!(twt_peer_priv_obj, session_info)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_psoc_priv_obj {
    pub cfg_params: twt_mc_cfg_params, // offset=0
    pub twt_caps: twt_tgt_caps, // offset=20
    pub enable_context: twt_en_dis_context, // offset=40
    pub disable_context: twt_en_dis_context, // offset=56
    pub twt_pmo_disabled: u32, // offset=72
    pub twt_requestor_enable_pending: atomic_t, // offset=76
}
unsafe impl Sync for twt_psoc_priv_obj {}
const _: [(); 80] = [(); core::mem::size_of::<twt_psoc_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<twt_psoc_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_psoc_priv_obj, cfg_params)];
const _: [(); 20] = [(); core::mem::offset_of!(twt_psoc_priv_obj, twt_caps)];
const _: [(); 40] = [(); core::mem::offset_of!(twt_psoc_priv_obj, enable_context)];
const _: [(); 56] = [(); core::mem::offset_of!(twt_psoc_priv_obj, disable_context)];
const _: [(); 72] = [(); core::mem::offset_of!(twt_psoc_priv_obj, twt_pmo_disabled)];
const _: [(); 76] = [(); core::mem::offset_of!(twt_psoc_priv_obj, twt_requestor_enable_pending)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_resume_dialog_cmd_param {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=12
    pub sp_offset_us: u32, // offset=16
    pub next_twt_size: u32, // offset=20
}
unsafe impl Sync for twt_resume_dialog_cmd_param {}
const _: [(); 24] = [(); core::mem::size_of::<twt_resume_dialog_cmd_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_resume_dialog_cmd_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_resume_dialog_cmd_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_resume_dialog_cmd_param, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_resume_dialog_cmd_param, dialog_id)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_resume_dialog_cmd_param, sp_offset_us)];
const _: [(); 20] = [(); core::mem::offset_of!(twt_resume_dialog_cmd_param, next_twt_size)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_resume_dialog_complete_event_param {
    pub vdev_id: u32, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=12
    pub status: u32, // offset=16
}
unsafe impl Sync for twt_resume_dialog_complete_event_param {}
const _: [(); 20] = [(); core::mem::size_of::<twt_resume_dialog_complete_event_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_resume_dialog_complete_event_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_resume_dialog_complete_event_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_resume_dialog_complete_event_param, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_resume_dialog_complete_event_param, dialog_id)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_resume_dialog_complete_event_param, status)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_session {
    pub dialog_id: u8, // offset=0
    pub state: u8, // offset=1
    pub setup_done: bool, // offset=2
    _pad_0: [u8; 1],
    pub active_cmd: u32, // offset=4
    pub twt_ack_ctx: *mut core::ffi::c_void, // offset=8
    pub wake_dur: u32, // offset=16
    pub wake_interval: u32, // offset=20
}
unsafe impl Sync for twt_session {}
const _: [(); 24] = [(); core::mem::size_of::<twt_session>()];
const _: [(); 8] = [(); core::mem::align_of::<twt_session>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_session, dialog_id)];
const _: [(); 1] = [(); core::mem::offset_of!(twt_session, state)];
const _: [(); 2] = [(); core::mem::offset_of!(twt_session, setup_done)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_session, active_cmd)];
const _: [(); 8] = [(); core::mem::offset_of!(twt_session, twt_ack_ctx)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_session, wake_dur)];
const _: [(); 20] = [(); core::mem::offset_of!(twt_session, wake_interval)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_session_stats_event_param {
    pub pdev_id: u32, // offset=0
    pub num_sessions: u32, // offset=4
}
unsafe impl Sync for twt_session_stats_event_param {}
const _: [(); 8] = [(); core::mem::size_of::<twt_session_stats_event_param>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_session_stats_event_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_session_stats_event_param, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_session_stats_event_param, num_sessions)];

// kernel-abi | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_session_stats_info {
    pub vdev_id: u32, // offset=0
    pub peer_mac: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
    pub event_type: u32, // offset=12
    _pad_1: [u8; 4],
    pub dialog_id: u32, // offset=20
    pub wake_dura_us: u32, // offset=24
    pub wake_intvl_us: u32, // offset=28
    _pad_2: [u8; 4],
    pub sp_tsf_us_lo: u32, // offset=36
    pub sp_tsf_us_hi: u32, // offset=40
    _pad_3: [u8; 8],
}
unsafe impl Sync for twt_session_stats_info {}
impl twt_session_stats_info {
    #[inline(always)]
    pub const unsafe fn __bf_get_announ(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(18);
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
    pub const unsafe fn __bf_set_announ(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(18);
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
    pub const unsafe fn __bf_get_bcast(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(18);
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
    pub const unsafe fn __bf_set_bcast(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(18);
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
    pub const unsafe fn __bf_get_info_frame_disabled(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_info_frame_disabled(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_pm_responder_bit(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(18);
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
    pub const unsafe fn __bf_set_pm_responder_bit(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(18);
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
    pub const unsafe fn __bf_get_pm_responder_bit_valid(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(18);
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
    pub const unsafe fn __bf_set_pm_responder_bit_valid(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(18);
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
    pub const unsafe fn __bf_get_protection(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(18);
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
    pub const unsafe fn __bf_set_protection(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(18);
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
    pub const unsafe fn __bf_get_trig(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(18);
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
    pub const unsafe fn __bf_set_trig(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(18);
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
const _: [(); 52] = [(); core::mem::size_of::<twt_session_stats_info>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_session_stats_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_session_stats_info, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_session_stats_info, peer_mac)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_session_stats_info, event_type)];
const _: [(); 20] = [(); core::mem::offset_of!(twt_session_stats_info, dialog_id)];
const _: [(); 24] = [(); core::mem::offset_of!(twt_session_stats_info, wake_dura_us)];
const _: [(); 28] = [(); core::mem::offset_of!(twt_session_stats_info, wake_intvl_us)];
const _: [(); 36] = [(); core::mem::offset_of!(twt_session_stats_info, sp_tsf_us_lo)];
const _: [(); 40] = [(); core::mem::offset_of!(twt_session_stats_info, sp_tsf_us_hi)];

// kernel-abi | clang sizeof=20 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_tgt_caps {
    pub twt_requestor: bool, // offset=0
    pub twt_responder: bool, // offset=1
    pub legacy_bcast_twt_support: bool, // offset=2
    pub twt_bcast_req_support: bool, // offset=3
    pub twt_bcast_res_support: bool, // offset=4
    pub twt_nudge_enabled: bool, // offset=5
    pub all_twt_enabled: bool, // offset=6
    pub twt_stats_enabled: bool, // offset=7
    pub twt_ack_supported: bool, // offset=8
    pub restricted_twt_support: bool, // offset=9
    pub p2p_go_concurrency_support: bool, // offset=10
    _pad_0: [u8; 1],
    pub min_wake_dur: u16, // offset=12
    pub max_wake_dur: u16, // offset=14
    pub min_wake_intvl: u16, // offset=16
    pub max_wake_intvl: u16, // offset=18
}
unsafe impl Sync for twt_tgt_caps {}
const _: [(); 20] = [(); core::mem::size_of::<twt_tgt_caps>()];
const _: [(); 2] = [(); core::mem::align_of::<twt_tgt_caps>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_tgt_caps, twt_requestor)];
const _: [(); 1] = [(); core::mem::offset_of!(twt_tgt_caps, twt_responder)];
const _: [(); 2] = [(); core::mem::offset_of!(twt_tgt_caps, legacy_bcast_twt_support)];
const _: [(); 3] = [(); core::mem::offset_of!(twt_tgt_caps, twt_bcast_req_support)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_tgt_caps, twt_bcast_res_support)];
const _: [(); 5] = [(); core::mem::offset_of!(twt_tgt_caps, twt_nudge_enabled)];
const _: [(); 6] = [(); core::mem::offset_of!(twt_tgt_caps, all_twt_enabled)];
const _: [(); 7] = [(); core::mem::offset_of!(twt_tgt_caps, twt_stats_enabled)];
const _: [(); 8] = [(); core::mem::offset_of!(twt_tgt_caps, twt_ack_supported)];
const _: [(); 9] = [(); core::mem::offset_of!(twt_tgt_caps, restricted_twt_support)];
const _: [(); 10] = [(); core::mem::offset_of!(twt_tgt_caps, p2p_go_concurrency_support)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_tgt_caps, min_wake_dur)];
const _: [(); 14] = [(); core::mem::offset_of!(twt_tgt_caps, max_wake_dur)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_tgt_caps, min_wake_intvl)];
const _: [(); 18] = [(); core::mem::offset_of!(twt_tgt_caps, max_wake_intvl)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_vdev_priv_obj {
    pub twt_wait_for_notify: bool, // offset=0
    _pad_0: [u8; 3],
    pub dialog_id: u32, // offset=4
    pub peer_macaddr: qdf_mac_addr, // offset=8
    pub is_ps_disabled: bool, // offset=14
    _pad_1: [u8; 1],
    pub next_action: u32, // offset=16
}
unsafe impl Sync for twt_vdev_priv_obj {}
const _: [(); 20] = [(); core::mem::size_of::<twt_vdev_priv_obj>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_vdev_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_vdev_priv_obj, twt_wait_for_notify)];
const _: [(); 4] = [(); core::mem::offset_of!(twt_vdev_priv_obj, dialog_id)];
const _: [(); 8] = [(); core::mem::offset_of!(twt_vdev_priv_obj, peer_macaddr)];
const _: [(); 14] = [(); core::mem::offset_of!(twt_vdev_priv_obj, is_ps_disabled)];
const _: [(); 16] = [(); core::mem::offset_of!(twt_vdev_priv_obj, next_action)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct twt_work_params {
    pub peer_macaddr: qdf_mac_addr, // offset=0
    _pad_0: [u8; 2],
    pub dialog_id: u32, // offset=8
    pub is_ps_disabled: bool, // offset=12
    _pad_1: [u8; 3],
}
unsafe impl Sync for twt_work_params {}
const _: [(); 16] = [(); core::mem::size_of::<twt_work_params>()];
const _: [(); 4] = [(); core::mem::align_of::<twt_work_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(twt_work_params, peer_macaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(twt_work_params, dialog_id)];
const _: [(); 12] = [(); core::mem::offset_of!(twt_work_params, is_ps_disabled)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tx_power_priv {
    pub dbm: i32, // offset=0
}
unsafe impl Sync for tx_power_priv {}
const _: [(); 4] = [(); core::mem::size_of::<tx_power_priv>()];
const _: [(); 4] = [(); core::mem::align_of::<tx_power_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(tx_power_priv, dbm)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tx_rx_histogram {
    pub interval_rx: u64, // offset=0
    pub interval_tx: u64, // offset=8
    pub next_vote_level: u32, // offset=16
    pub next_rx_level: u32, // offset=20
    pub next_tx_level: u32, // offset=24
    pub is_rx_pm_qos_high: bool, // offset=28
    pub is_tx_pm_qos_high: bool, // offset=29
    _pad_0: [u8; 2],
    pub qtime: u64, // offset=32
}
unsafe impl Sync for tx_rx_histogram {}
const _: [(); 40] = [(); core::mem::size_of::<tx_rx_histogram>()];
const _: [(); 8] = [(); core::mem::align_of::<tx_rx_histogram>()];
const _: [(); 0] = [(); core::mem::offset_of!(tx_rx_histogram, interval_rx)];
const _: [(); 8] = [(); core::mem::offset_of!(tx_rx_histogram, interval_tx)];
const _: [(); 16] = [(); core::mem::offset_of!(tx_rx_histogram, next_vote_level)];
const _: [(); 20] = [(); core::mem::offset_of!(tx_rx_histogram, next_rx_level)];
const _: [(); 24] = [(); core::mem::offset_of!(tx_rx_histogram, next_tx_level)];
const _: [(); 28] = [(); core::mem::offset_of!(tx_rx_histogram, is_rx_pm_qos_high)];
const _: [(); 29] = [(); core::mem::offset_of!(tx_rx_histogram, is_tx_pm_qos_high)];
const _: [(); 32] = [(); core::mem::offset_of!(tx_rx_histogram, qtime)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_cp_stats {
    pub vdev_obj: *mut wlan_objmgr_vdev, // offset=0
    pub vdev_stats: *mut vdev_mc_cp_stats, // offset=8
    pub vdev_comp_priv_obj: [*mut core::ffi::c_void; 1], // offset=16
    pub vdev_cp_stats_lock: qdf_spinlock, // offset=24
    pub mcast_rx_pnerr_stats_inc: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u64)>, // offset=40
}
unsafe impl Sync for vdev_cp_stats {}
const _: [(); 48] = [(); core::mem::size_of::<vdev_cp_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<vdev_cp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(vdev_cp_stats, vdev_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(vdev_cp_stats, vdev_stats)];
const _: [(); 16] = [(); core::mem::offset_of!(vdev_cp_stats, vdev_comp_priv_obj)];
const _: [(); 24] = [(); core::mem::offset_of!(vdev_cp_stats, vdev_cp_stats_lock)];
const _: [(); 40] = [(); core::mem::offset_of!(vdev_cp_stats, mcast_rx_pnerr_stats_inc)];

// kernel-abi | clang sizeof=312 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_mc_cp_stats {
    pub cca: cca_stats, // offset=0
    pub tx_rate_flags: u32, // offset=4
    pub chain_rssi: [i8; 2], // offset=8
    _pad_0: [u8; 2],
    pub vdev_summary_stats: summary_stats, // offset=12
    pub pmf_bcn_stats: pmf_bcn_protect_stats, // offset=112
    pub vdev_extd_stats: vdev_summary_extd_stats, // offset=132
    pub num_recv_bcn_stats: u32, // offset=140
    pub bcn_stats: [recv_bcn_stats; 2], // offset=144
}
unsafe impl Sync for vdev_mc_cp_stats {}
const _: [(); 312] = [(); core::mem::size_of::<vdev_mc_cp_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<vdev_mc_cp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(vdev_mc_cp_stats, cca)];
const _: [(); 4] = [(); core::mem::offset_of!(vdev_mc_cp_stats, tx_rate_flags)];
const _: [(); 8] = [(); core::mem::offset_of!(vdev_mc_cp_stats, chain_rssi)];
const _: [(); 12] = [(); core::mem::offset_of!(vdev_mc_cp_stats, vdev_summary_stats)];
const _: [(); 112] = [(); core::mem::offset_of!(vdev_mc_cp_stats, pmf_bcn_stats)];
const _: [(); 132] = [(); core::mem::offset_of!(vdev_mc_cp_stats, vdev_extd_stats)];
const _: [(); 140] = [(); core::mem::offset_of!(vdev_mc_cp_stats, num_recv_bcn_stats)];
const _: [(); 144] = [(); core::mem::offset_of!(vdev_mc_cp_stats, bcn_stats)];

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_mlme_obj {
    _pad_0: [u8; 520],
    pub vdev: *mut wlan_objmgr_vdev, // offset=520
    _pad_1: [u8; 496],
}
unsafe impl Sync for vdev_mlme_obj {}
const _: [(); 1024] = [(); core::mem::size_of::<vdev_mlme_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<vdev_mlme_obj>()];
const _: [(); 520] = [(); core::mem::offset_of!(vdev_mlme_obj, vdev)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_osif_priv {
    pub wdev: *mut wireless_dev, // offset=0
    _pad_0: [u8; 48],
}
unsafe impl Sync for vdev_osif_priv {}
const _: [(); 56] = [(); core::mem::size_of::<vdev_osif_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<vdev_osif_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(vdev_osif_priv, wdev)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_set_params {
    pub vdev_id: u32, // offset=0
    pub param_id: u32, // offset=4
    pub param_value: u32, // offset=8
}
unsafe impl Sync for vdev_set_params {}
const _: [(); 12] = [(); core::mem::size_of::<vdev_set_params>()];
const _: [(); 4] = [(); core::mem::align_of::<vdev_set_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(vdev_set_params, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(vdev_set_params, param_id)];
const _: [(); 8] = [(); core::mem::offset_of!(vdev_set_params, param_value)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_summary_extd_stats {
    pub vdev_id: u8, // offset=0
    pub is_mlo_vdev_active: bool, // offset=1
    _pad_0: [u8; 2],
    pub vdev_tx_power: u32, // offset=4
}
unsafe impl Sync for vdev_summary_extd_stats {}
const _: [(); 8] = [(); core::mem::size_of::<vdev_summary_extd_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<vdev_summary_extd_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(vdev_summary_extd_stats, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(vdev_summary_extd_stats, is_mlo_vdev_active)];
const _: [(); 4] = [(); core::mem::offset_of!(vdev_summary_extd_stats, vdev_tx_power)];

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

// kernel-abi | clang sizeof=108 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wake_lock_stats {
    pub ucast_wake_up_count: u32, // offset=0
    pub bcast_wake_up_count: u32, // offset=4
    pub ipv4_mcast_wake_up_count: u32, // offset=8
    pub ipv6_mcast_wake_up_count: u32, // offset=12
    pub ipv6_mcast_ra_stats: u32, // offset=16
    pub ipv6_mcast_ns_stats: u32, // offset=20
    pub ipv6_mcast_na_stats: u32, // offset=24
    pub icmpv4_count: u32, // offset=28
    pub icmpv6_count: u32, // offset=32
    pub rssi_breach_wake_up_count: u32, // offset=36
    pub low_rssi_wake_up_count: u32, // offset=40
    pub gscan_wake_up_count: u32, // offset=44
    pub pno_complete_wake_up_count: u32, // offset=48
    pub pno_match_wake_up_count: u32, // offset=52
    pub oem_response_wake_up_count: u32, // offset=56
    pub uc_drop_wake_up_count: u32, // offset=60
    pub fatal_event_wake_up_count: u32, // offset=64
    pub pwr_save_fail_detected: u32, // offset=68
    pub scan_11d: u32, // offset=72
    pub mgmt_assoc: u32, // offset=76
    pub mgmt_disassoc: u32, // offset=80
    pub mgmt_assoc_resp: u32, // offset=84
    pub mgmt_reassoc: u32, // offset=88
    pub mgmt_reassoc_resp: u32, // offset=92
    pub mgmt_auth: u32, // offset=96
    pub mgmt_deauth: u32, // offset=100
    pub mgmt_action: u32, // offset=104
}
unsafe impl Sync for wake_lock_stats {}
const _: [(); 108] = [(); core::mem::size_of::<wake_lock_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wake_lock_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wake_lock_stats, ucast_wake_up_count)];
const _: [(); 4] = [(); core::mem::offset_of!(wake_lock_stats, bcast_wake_up_count)];
const _: [(); 8] = [(); core::mem::offset_of!(wake_lock_stats, ipv4_mcast_wake_up_count)];
const _: [(); 12] = [(); core::mem::offset_of!(wake_lock_stats, ipv6_mcast_wake_up_count)];
const _: [(); 16] = [(); core::mem::offset_of!(wake_lock_stats, ipv6_mcast_ra_stats)];
const _: [(); 20] = [(); core::mem::offset_of!(wake_lock_stats, ipv6_mcast_ns_stats)];
const _: [(); 24] = [(); core::mem::offset_of!(wake_lock_stats, ipv6_mcast_na_stats)];
const _: [(); 28] = [(); core::mem::offset_of!(wake_lock_stats, icmpv4_count)];
const _: [(); 32] = [(); core::mem::offset_of!(wake_lock_stats, icmpv6_count)];
const _: [(); 36] = [(); core::mem::offset_of!(wake_lock_stats, rssi_breach_wake_up_count)];
const _: [(); 40] = [(); core::mem::offset_of!(wake_lock_stats, low_rssi_wake_up_count)];
const _: [(); 44] = [(); core::mem::offset_of!(wake_lock_stats, gscan_wake_up_count)];
const _: [(); 48] = [(); core::mem::offset_of!(wake_lock_stats, pno_complete_wake_up_count)];
const _: [(); 52] = [(); core::mem::offset_of!(wake_lock_stats, pno_match_wake_up_count)];
const _: [(); 56] = [(); core::mem::offset_of!(wake_lock_stats, oem_response_wake_up_count)];
const _: [(); 60] = [(); core::mem::offset_of!(wake_lock_stats, uc_drop_wake_up_count)];
const _: [(); 64] = [(); core::mem::offset_of!(wake_lock_stats, fatal_event_wake_up_count)];
const _: [(); 68] = [(); core::mem::offset_of!(wake_lock_stats, pwr_save_fail_detected)];
const _: [(); 72] = [(); core::mem::offset_of!(wake_lock_stats, scan_11d)];
const _: [(); 76] = [(); core::mem::offset_of!(wake_lock_stats, mgmt_assoc)];
const _: [(); 80] = [(); core::mem::offset_of!(wake_lock_stats, mgmt_disassoc)];
const _: [(); 84] = [(); core::mem::offset_of!(wake_lock_stats, mgmt_assoc_resp)];
const _: [(); 88] = [(); core::mem::offset_of!(wake_lock_stats, mgmt_reassoc)];
const _: [(); 92] = [(); core::mem::offset_of!(wake_lock_stats, mgmt_reassoc_resp)];
const _: [(); 96] = [(); core::mem::offset_of!(wake_lock_stats, mgmt_auth)];
const _: [(); 100] = [(); core::mem::offset_of!(wake_lock_stats, mgmt_deauth)];
const _: [(); 104] = [(); core::mem::offset_of!(wake_lock_stats, mgmt_action)];

// kernel-abi | clang sizeof=336 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wfds_config_req_msg_v01 {
    pub ce_info_len: u32, // offset=0
    _pad_0: [u8; 4],
    pub ce_info: [wifi_drv_qmi_ce_information_v01; 3], // offset=8
    pub rx_refill_ring: wifi_drv_qmi_srng_information_v01, // offset=152
    pub shadow_rdptr_mem_paddr: u64, // offset=192
    pub shadow_rdptr_mem_size: u64, // offset=200
    pub shadow_wrptr_mem_paddr: u64, // offset=208
    pub shadow_wrptr_mem_size: u64, // offset=216
    pub rx_pkt_tlv_len: u32, // offset=224
    pub rx_rbm: u32, // offset=228
    pub pcie_bar_pa: u64, // offset=232
    pub pci_slot: u32, // offset=240
    pub lpass_ep_id: u32, // offset=244
    pub apss_shared_wrmem_paddr_valid: u8, // offset=248
    _pad_1: [u8; 7],
    pub apss_shared_wrmem_paddr: u64, // offset=256
    pub apss_shared_wrmem_size_valid: u8, // offset=264
    _pad_2: [u8; 3],
    pub apss_shared_wrmem_size: u32, // offset=268
    pub fw_shared_rdmem_paddr_valid: u8, // offset=272
    _pad_3: [u8; 7],
    pub fw_shared_rdmem_paddr: u64, // offset=280
    pub fw_shared_rdmem_size_valid: u8, // offset=288
    _pad_4: [u8; 3],
    pub fw_shared_rdmem_size: u32, // offset=292
    pub fw_shared_wrmem_paddr_valid: u8, // offset=296
    _pad_5: [u8; 7],
    pub fw_shared_wrmem_paddr: u64, // offset=304
    pub fw_shared_wrmem_size_valid: u8, // offset=312
    _pad_6: [u8; 3],
    pub fw_shared_wrmem_size: u32, // offset=316
    pub target_type_valid: u8, // offset=320
    _pad_7: [u8; 3],
    pub target_type: i32, // offset=324
    pub wfds_lpass_sid_valid: u8, // offset=328
    _pad_8: [u8; 3],
    pub wfds_lpass_sid: u32, // offset=332
}
unsafe impl Sync for wfds_config_req_msg_v01 {}
const _: [(); 336] = [(); core::mem::size_of::<wfds_config_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wfds_config_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, ce_info_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, ce_info)];
const _: [(); 152] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, rx_refill_ring)];
const _: [(); 192] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, shadow_rdptr_mem_paddr)];
const _: [(); 200] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, shadow_rdptr_mem_size)];
const _: [(); 208] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, shadow_wrptr_mem_paddr)];
const _: [(); 216] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, shadow_wrptr_mem_size)];
const _: [(); 224] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, rx_pkt_tlv_len)];
const _: [(); 228] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, rx_rbm)];
const _: [(); 232] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, pcie_bar_pa)];
const _: [(); 240] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, pci_slot)];
const _: [(); 244] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, lpass_ep_id)];
const _: [(); 248] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, apss_shared_wrmem_paddr_valid)];
const _: [(); 256] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, apss_shared_wrmem_paddr)];
const _: [(); 264] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, apss_shared_wrmem_size_valid)];
const _: [(); 268] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, apss_shared_wrmem_size)];
const _: [(); 272] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, fw_shared_rdmem_paddr_valid)];
const _: [(); 280] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, fw_shared_rdmem_paddr)];
const _: [(); 288] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, fw_shared_rdmem_size_valid)];
const _: [(); 292] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, fw_shared_rdmem_size)];
const _: [(); 296] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, fw_shared_wrmem_paddr_valid)];
const _: [(); 304] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, fw_shared_wrmem_paddr)];
const _: [(); 312] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, fw_shared_wrmem_size_valid)];
const _: [(); 316] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, fw_shared_wrmem_size)];
const _: [(); 320] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, target_type_valid)];
const _: [(); 324] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, target_type)];
const _: [(); 328] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, wfds_lpass_sid_valid)];
const _: [(); 332] = [(); core::mem::offset_of!(wfds_config_req_msg_v01, wfds_lpass_sid)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct wfds_gen_resp_msg_v01 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for wfds_gen_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wfds_gen_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wfds_gen_resp_msg_v01>()];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wfds_ipcc_map_n_cfg_ind_msg_v01 {
    pub ipcc_ce_info_len: u32, // offset=0
    _pad_0: [u8; 4],
    pub ipcc_ce_info: [wifi_drv_qmi_ipcc_information_v01; 3], // offset=8
}
unsafe impl Sync for wfds_ipcc_map_n_cfg_ind_msg_v01 {}
const _: [(); 80] = [(); core::mem::size_of::<wfds_ipcc_map_n_cfg_ind_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wfds_ipcc_map_n_cfg_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wfds_ipcc_map_n_cfg_ind_msg_v01, ipcc_ce_info_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wfds_ipcc_map_n_cfg_ind_msg_v01, ipcc_ce_info)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wfds_ipcc_map_n_cfg_req_msg_v01 {
    pub status: u8, // offset=0
}
unsafe impl Sync for wfds_ipcc_map_n_cfg_req_msg_v01 {}
const _: [(); 1] = [(); core::mem::size_of::<wfds_ipcc_map_n_cfg_req_msg_v01>()];
const _: [(); 1] = [(); core::mem::align_of::<wfds_ipcc_map_n_cfg_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wfds_ipcc_map_n_cfg_req_msg_v01, status)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wfds_mem_ind_msg_v01 {
    pub mem_arena_info_len: u32, // offset=0
    pub mem_arena_info: [wifi_drv_qmi_mem_arena_information_v01; 8], // offset=4
}
unsafe impl Sync for wfds_mem_ind_msg_v01 {}
const _: [(); 36] = [(); core::mem::size_of::<wfds_mem_ind_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wfds_mem_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wfds_mem_ind_msg_v01, mem_arena_info_len)];
const _: [(); 4] = [(); core::mem::offset_of!(wfds_mem_ind_msg_v01, mem_arena_info)];

// kernel-abi | clang sizeof=16392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wfds_mem_req_msg_v01 {
    pub mem_arena_page_info_len: u32, // offset=0
    _pad_0: [u8; 4],
    pub mem_arena_page_info: [wifi_drv_qmi_mem_arena_page_information_v01; 8], // offset=8
}
unsafe impl Sync for wfds_mem_req_msg_v01 {}
const _: [(); 16392] = [(); core::mem::size_of::<wfds_mem_req_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wfds_mem_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wfds_mem_req_msg_v01, mem_arena_page_info_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wfds_mem_req_msg_v01, mem_arena_page_info)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wfds_misc_req_msg_v01 {
    pub event: i32, // offset=0
}
unsafe impl Sync for wfds_misc_req_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wfds_misc_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wfds_misc_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wfds_misc_req_msg_v01, event)];

// kernel-abi | clang sizeof=328 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wfds_ut_cmd_req_msg_v01 {
    pub cmd: i32, // offset=0
    pub duration: u32, // offset=4
    pub flush_period: u32, // offset=8
    pub num_pkts: u32, // offset=12
    pub buf_size: u32, // offset=16
    pub ether_type: u16, // offset=20
    pub src_mac: [u8; 6], // offset=22
    pub dest_mac: [u8; 6], // offset=28
    _pad_0: [u8; 1],
    pub src_ip_addr: [u8; 16], // offset=35
    pub dest_ip_addr: [u8; 16], // offset=51
    _pad_1: [u8; 1],
    pub dest_port: u16, // offset=68
    _pad_2: [u8; 258],
}
unsafe impl Sync for wfds_ut_cmd_req_msg_v01 {}
const _: [(); 328] = [(); core::mem::size_of::<wfds_ut_cmd_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<wfds_ut_cmd_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wfds_ut_cmd_req_msg_v01, cmd)];
const _: [(); 4] = [(); core::mem::offset_of!(wfds_ut_cmd_req_msg_v01, duration)];
const _: [(); 8] = [(); core::mem::offset_of!(wfds_ut_cmd_req_msg_v01, flush_period)];
const _: [(); 12] = [(); core::mem::offset_of!(wfds_ut_cmd_req_msg_v01, num_pkts)];
const _: [(); 16] = [(); core::mem::offset_of!(wfds_ut_cmd_req_msg_v01, buf_size)];
const _: [(); 20] = [(); core::mem::offset_of!(wfds_ut_cmd_req_msg_v01, ether_type)];
const _: [(); 22] = [(); core::mem::offset_of!(wfds_ut_cmd_req_msg_v01, src_mac)];
const _: [(); 28] = [(); core::mem::offset_of!(wfds_ut_cmd_req_msg_v01, dest_mac)];
const _: [(); 35] = [(); core::mem::offset_of!(wfds_ut_cmd_req_msg_v01, src_ip_addr)];
const _: [(); 51] = [(); core::mem::offset_of!(wfds_ut_cmd_req_msg_v01, dest_ip_addr)];
const _: [(); 68] = [(); core::mem::offset_of!(wfds_ut_cmd_req_msg_v01, dest_port)];

// kernel-abi | clang sizeof=72 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wide_band_scan_chan_info {
    _pad_0: [u8; 4],
    pub num_chan: u8, // offset=4
    pub is_wide_band_scan: bool, // offset=5
    _pad_1: [u8; 2],
    pub cca_busy_subband_info: [u32; 16], // offset=8
}
unsafe impl Sync for wide_band_scan_chan_info {}
const _: [(); 72] = [(); core::mem::size_of::<wide_band_scan_chan_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wide_band_scan_chan_info>()];
const _: [(); 4] = [(); core::mem::offset_of!(wide_band_scan_chan_info, num_chan)];
const _: [(); 5] = [(); core::mem::offset_of!(wide_band_scan_chan_info, is_wide_band_scan)];
const _: [(); 8] = [(); core::mem::offset_of!(wide_band_scan_chan_info, cca_busy_subband_info)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wifi_drv_qmi_ce_information_v01 {
    pub ce_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub ce_dir: i32, // offset=4
    pub srng_info: wifi_drv_qmi_srng_information_v01, // offset=8
}
unsafe impl Sync for wifi_drv_qmi_ce_information_v01 {}
const _: [(); 48] = [(); core::mem::size_of::<wifi_drv_qmi_ce_information_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wifi_drv_qmi_ce_information_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wifi_drv_qmi_ce_information_v01, ce_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wifi_drv_qmi_ce_information_v01, ce_dir)];
const _: [(); 8] = [(); core::mem::offset_of!(wifi_drv_qmi_ce_information_v01, srng_info)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wifi_drv_qmi_ipcc_information_v01 {
    pub ce_id: u8, // offset=0
    _pad_0: [u8; 7],
    pub ipcc_trig_addr: u64, // offset=8
    pub ipcc_trig_data: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for wifi_drv_qmi_ipcc_information_v01 {}
const _: [(); 24] = [(); core::mem::size_of::<wifi_drv_qmi_ipcc_information_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wifi_drv_qmi_ipcc_information_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wifi_drv_qmi_ipcc_information_v01, ce_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wifi_drv_qmi_ipcc_information_v01, ipcc_trig_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(wifi_drv_qmi_ipcc_information_v01, ipcc_trig_data)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wifi_drv_qmi_mem_arena_information_v01 {
    pub entry_size: u16, // offset=0
    pub num_entries: u16, // offset=2
}
unsafe impl Sync for wifi_drv_qmi_mem_arena_information_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<wifi_drv_qmi_mem_arena_information_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<wifi_drv_qmi_mem_arena_information_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wifi_drv_qmi_mem_arena_information_v01, entry_size)];
const _: [(); 2] = [(); core::mem::offset_of!(wifi_drv_qmi_mem_arena_information_v01, num_entries)];

// kernel-abi | clang sizeof=2048 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wifi_drv_qmi_mem_arena_page_information_v01 {
    pub num_entries_per_page: u16, // offset=0
    _pad_0: [u8; 2],
    pub page_dma_addr_len: u32, // offset=4
    pub page_dma_addr: [u64; 255], // offset=8
}
unsafe impl Sync for wifi_drv_qmi_mem_arena_page_information_v01 {}
const _: [(); 2048] = [(); core::mem::size_of::<wifi_drv_qmi_mem_arena_page_information_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wifi_drv_qmi_mem_arena_page_information_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wifi_drv_qmi_mem_arena_page_information_v01, num_entries_per_page)];
const _: [(); 4] = [(); core::mem::offset_of!(wifi_drv_qmi_mem_arena_page_information_v01, page_dma_addr_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wifi_drv_qmi_mem_arena_page_information_v01, page_dma_addr)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wifi_drv_qmi_srng_information_v01 {
    pub ring_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub dir: i32, // offset=4
    pub num_entries: u32, // offset=8
    pub entry_size: u32, // offset=12
    pub ring_base_paddr: u64, // offset=16
    pub hp_paddr: u64, // offset=24
    pub tp_paddr: u64, // offset=32
}
unsafe impl Sync for wifi_drv_qmi_srng_information_v01 {}
const _: [(); 40] = [(); core::mem::size_of::<wifi_drv_qmi_srng_information_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<wifi_drv_qmi_srng_information_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(wifi_drv_qmi_srng_information_v01, ring_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wifi_drv_qmi_srng_information_v01, dir)];
const _: [(); 8] = [(); core::mem::offset_of!(wifi_drv_qmi_srng_information_v01, num_entries)];
const _: [(); 12] = [(); core::mem::offset_of!(wifi_drv_qmi_srng_information_v01, entry_size)];
const _: [(); 16] = [(); core::mem::offset_of!(wifi_drv_qmi_srng_information_v01, ring_base_paddr)];
const _: [(); 24] = [(); core::mem::offset_of!(wifi_drv_qmi_srng_information_v01, hp_paddr)];
const _: [(); 32] = [(); core::mem::offset_of!(wifi_drv_qmi_srng_information_v01, tp_paddr)];

// kernel-abi | clang sizeof=1536 align=32 packed=false
#[repr(C, align(32))]
#[derive(Copy, Clone)]
pub struct wiphy {
    _pad_0: [u8; 1536],
}
unsafe impl Sync for wiphy {}
const _: [(); 1536] = [(); core::mem::size_of::<wiphy>()];
const _: [(); 32] = [(); core::mem::align_of::<wiphy>()];

// kernel-abi | clang sizeof=1856 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wireless_dev {
    pub wiphy: *mut wiphy, // offset=0
    _pad_0: [u8; 24],
    pub netdev: *mut net_device, // offset=32
    _pad_1: [u8; 1816],
}
unsafe impl Sync for wireless_dev {}
const _: [(); 1856] = [(); core::mem::size_of::<wireless_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<wireless_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(wireless_dev, wiphy)];
const _: [(); 32] = [(); core::mem::offset_of!(wireless_dev, netdev)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlan_cfg_dp_soc_ctxt {
    _pad_0: [u8; 824],
}
unsafe impl Sync for wlan_cfg_dp_soc_ctxt {}
const _: [(); 824] = [(); core::mem::size_of::<wlan_cfg_dp_soc_ctxt>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_cfg_dp_soc_ctxt>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlan_channel {
    pub ch_freq: u16, // offset=0
    _pad_0: [u8; 14],
    pub ch_cfreq1: u32, // offset=16
    pub ch_cfreq2: u32, // offset=20
    pub ch_width: u32, // offset=24
    pub ch_phymode: u32, // offset=28
    _pad_1: [u8; 8],
}
unsafe impl Sync for wlan_channel {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_channel>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_channel>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_channel, ch_freq)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_channel, ch_cfreq1)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_channel, ch_cfreq2)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_channel, ch_width)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_channel, ch_phymode)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_coap_comp_priv {
    pub req_id: u32, // offset=0
    _pad_0: [u8; 4],
    pub cache_get_cbk: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut coap_buf_info)>, // offset=8
    pub cache_get_context: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for wlan_coap_comp_priv {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_coap_comp_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_coap_comp_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_coap_comp_priv, req_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_coap_comp_priv, cache_get_cbk)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_coap_comp_priv, cache_get_context)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_coex_callback {
    pub set_dbam_config_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32)>, // offset=0
    pub set_dbam_config_ctx: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for wlan_coex_callback {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_coex_callback>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_coex_callback>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_coex_callback, set_dbam_config_cb)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_coex_callback, set_dbam_config_ctx)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union wlan_dcs_cfg {
    pub val: u8,
    pub _kforge_size_pad: [u8; 1],
}
unsafe impl Sync for wlan_dcs_cfg {}
const _: [(); 1] = [(); core::mem::size_of::<wlan_dcs_cfg>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_dcs_cfg>()];

// kernel-abi | clang sizeof=14 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_conn_info {
    pub bssid: qdf_mac_addr, // offset=0
    pub peer_macaddr: qdf_mac_addr, // offset=6
    pub proxy_arp_service: u8, // offset=12
    pub is_authenticated: u8, // offset=13
}
unsafe impl Sync for wlan_dp_conn_info {}
const _: [(); 14] = [(); core::mem::size_of::<wlan_dp_conn_info>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_dp_conn_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_conn_info, bssid)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_dp_conn_info, peer_macaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_dp_conn_info, proxy_arp_service)];
const _: [(); 13] = [(); core::mem::offset_of!(wlan_dp_conn_info, is_authenticated)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_flow {
    pub avg_pkt_cnt: u32, // offset=0
    pub flow_id: u16, // offset=4
    pub flow_wtg: u8, // offset=6
    _pad_0: [u8; 1],
}
unsafe impl Sync for wlan_dp_flow {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_dp_flow>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_dp_flow>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_flow, avg_pkt_cnt)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_flow, flow_id)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_dp_flow, flow_wtg)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_fwt_elem {
    pub flow_id: u16, // offset=0
    pub weightage: u8, // offset=2
    pub napi_id: u8, // offset=3
    _pad_0: [u8; 4],
    pub next: *mut wlan_dp_fwt_elem, // offset=8
}
unsafe impl Sync for wlan_dp_fwt_elem {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_dp_fwt_elem>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_fwt_elem>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_fwt_elem, flow_id)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_dp_fwt_elem, weightage)];
const _: [(); 3] = [(); core::mem::offset_of!(wlan_dp_fwt_elem, napi_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_fwt_elem, next)];

// kernel-abi | clang sizeof=3864 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_intf {
    pub dp_ctx: *mut wlan_dp_psoc_context, // offset=0
    pub link_monitoring: link_monitoring, // offset=8
    pub mac_addr: qdf_mac_addr, // offset=20
    _pad_0: [u8; 2],
    pub device_mode: u32, // offset=28
    pub node: list_head, // offset=32
    pub id: u8, // offset=48
    _pad_1: [u8; 3],
    pub guid: u32, // offset=52
    pub dev: *mut net_device, // offset=56
    pub txrx_ops: ol_txrx_ops, // offset=64
    pub dp_stats: dp_stats, // offset=232
    pub stats: net_device_stats, // offset=2888
    pub con_status: bool, // offset=3072
    pub dad: bool, // offset=3073
    _pad_2: [u8; 2],
    pub pkt_type_bitmap: u32, // offset=3076
    pub track_arp_ip: u32, // offset=3080
    pub dns_payload: [u8; 256], // offset=3084
    pub track_dns_domain_len: u32, // offset=3340
    pub track_src_port: u32, // offset=3344
    pub track_dest_port: u32, // offset=3348
    pub track_dest_ipv4: u32, // offset=3352
    _pad_3: [u8; 4],
    pub prev_rx_packets: u64, // offset=3360
    pub prev_tx_packets: u64, // offset=3368
    pub prev_tx_bytes: u64, // offset=3376
    pub prev_fwd_tx_packets: u64, // offset=3384
    pub prev_fwd_rx_packets: u64, // offset=3392
    pub mic_work: dp_mic_work, // offset=3400
    pub nud_tracking: dp_nud_tracking_info, // offset=3480
    pub num_active_task: atomic_t, // offset=3576
    pub sap_tx_block_mask: bool, // offset=3580
    _pad_4: [u8; 3],
    pub gro_disallowed: atomic_t, // offset=3584
    pub gro_flushed: [u8; 8], // offset=3588
    pub fisa_disallowed: [u8; 8], // offset=3596
    pub fisa_force_flushed: [u8; 8], // offset=3604
    pub route_to_latency_sensitive_reo: bool, // offset=3612
    pub runtime_disable_rx_fisa_aggr: bool, // offset=3613
    pub runtime_disable_rx_thread: bool, // offset=3614
    _pad_5: [u8; 1],
    pub qdf_sta_eap_frm_done_event: qdf_evt, // offset=3616
    pub traffic_end_ind: dp_traffic_end_indication, // offset=3656
    pub direct_link_config: direct_link_info, // offset=3659
    pub num_links: u8, // offset=3661
    _pad_6: [u8; 2],
    pub def_link: *mut wlan_dp_link, // offset=3664
    pub dp_link_list_lock: qdf_spinlock, // offset=3672
    pub dp_link_list: qdf_list_s, // offset=3688
    pub fpm_ctx: *mut fpm_table, // offset=3712
    pub fim_ctx: *mut fim_vdev_ctx, // offset=3720
    pub disable_rx_aggr: [bool; 2], // offset=3728
    _pad_7: [u8; 6],
    pub spm_intf_ctx: *mut wlan_dp_spm_intf_context, // offset=3736
    pub opm_stats_work: qdf_periodic_work, // offset=3744
    pub ipv4_addr: [u8; 4], // offset=3856
    _pad_8: [u8; 4],
}
unsafe impl Sync for wlan_dp_intf {}
const _: [(); 3864] = [(); core::mem::size_of::<wlan_dp_intf>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_intf>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_intf, dp_ctx)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_intf, link_monitoring)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_dp_intf, mac_addr)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_dp_intf, device_mode)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_intf, node)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_dp_intf, id)];
const _: [(); 52] = [(); core::mem::offset_of!(wlan_dp_intf, guid)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_dp_intf, dev)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_dp_intf, txrx_ops)];
const _: [(); 232] = [(); core::mem::offset_of!(wlan_dp_intf, dp_stats)];
const _: [(); 2888] = [(); core::mem::offset_of!(wlan_dp_intf, stats)];
const _: [(); 3072] = [(); core::mem::offset_of!(wlan_dp_intf, con_status)];
const _: [(); 3073] = [(); core::mem::offset_of!(wlan_dp_intf, dad)];
const _: [(); 3076] = [(); core::mem::offset_of!(wlan_dp_intf, pkt_type_bitmap)];
const _: [(); 3080] = [(); core::mem::offset_of!(wlan_dp_intf, track_arp_ip)];
const _: [(); 3084] = [(); core::mem::offset_of!(wlan_dp_intf, dns_payload)];
const _: [(); 3340] = [(); core::mem::offset_of!(wlan_dp_intf, track_dns_domain_len)];
const _: [(); 3344] = [(); core::mem::offset_of!(wlan_dp_intf, track_src_port)];
const _: [(); 3348] = [(); core::mem::offset_of!(wlan_dp_intf, track_dest_port)];
const _: [(); 3352] = [(); core::mem::offset_of!(wlan_dp_intf, track_dest_ipv4)];
const _: [(); 3360] = [(); core::mem::offset_of!(wlan_dp_intf, prev_rx_packets)];
const _: [(); 3368] = [(); core::mem::offset_of!(wlan_dp_intf, prev_tx_packets)];
const _: [(); 3376] = [(); core::mem::offset_of!(wlan_dp_intf, prev_tx_bytes)];
const _: [(); 3384] = [(); core::mem::offset_of!(wlan_dp_intf, prev_fwd_tx_packets)];
const _: [(); 3392] = [(); core::mem::offset_of!(wlan_dp_intf, prev_fwd_rx_packets)];
const _: [(); 3400] = [(); core::mem::offset_of!(wlan_dp_intf, mic_work)];
const _: [(); 3480] = [(); core::mem::offset_of!(wlan_dp_intf, nud_tracking)];
const _: [(); 3576] = [(); core::mem::offset_of!(wlan_dp_intf, num_active_task)];
const _: [(); 3580] = [(); core::mem::offset_of!(wlan_dp_intf, sap_tx_block_mask)];
const _: [(); 3584] = [(); core::mem::offset_of!(wlan_dp_intf, gro_disallowed)];
const _: [(); 3588] = [(); core::mem::offset_of!(wlan_dp_intf, gro_flushed)];
const _: [(); 3596] = [(); core::mem::offset_of!(wlan_dp_intf, fisa_disallowed)];
const _: [(); 3604] = [(); core::mem::offset_of!(wlan_dp_intf, fisa_force_flushed)];
const _: [(); 3612] = [(); core::mem::offset_of!(wlan_dp_intf, route_to_latency_sensitive_reo)];
const _: [(); 3613] = [(); core::mem::offset_of!(wlan_dp_intf, runtime_disable_rx_fisa_aggr)];
const _: [(); 3614] = [(); core::mem::offset_of!(wlan_dp_intf, runtime_disable_rx_thread)];
const _: [(); 3616] = [(); core::mem::offset_of!(wlan_dp_intf, qdf_sta_eap_frm_done_event)];
const _: [(); 3656] = [(); core::mem::offset_of!(wlan_dp_intf, traffic_end_ind)];
const _: [(); 3659] = [(); core::mem::offset_of!(wlan_dp_intf, direct_link_config)];
const _: [(); 3661] = [(); core::mem::offset_of!(wlan_dp_intf, num_links)];
const _: [(); 3664] = [(); core::mem::offset_of!(wlan_dp_intf, def_link)];
const _: [(); 3672] = [(); core::mem::offset_of!(wlan_dp_intf, dp_link_list_lock)];
const _: [(); 3688] = [(); core::mem::offset_of!(wlan_dp_intf, dp_link_list)];
const _: [(); 3712] = [(); core::mem::offset_of!(wlan_dp_intf, fpm_ctx)];
const _: [(); 3720] = [(); core::mem::offset_of!(wlan_dp_intf, fim_ctx)];
const _: [(); 3728] = [(); core::mem::offset_of!(wlan_dp_intf, disable_rx_aggr)];
const _: [(); 3736] = [(); core::mem::offset_of!(wlan_dp_intf, spm_intf_ctx)];
const _: [(); 3744] = [(); core::mem::offset_of!(wlan_dp_intf, opm_stats_work)];
const _: [(); 3856] = [(); core::mem::offset_of!(wlan_dp_intf, ipv4_addr)];

// kernel-abi | clang sizeof=1368 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_lb_data {
    pub cpu_load: [cpu_irq_load; 32], // offset=0
    pub def_cpumask: cpumask, // offset=1280
    pub preferred_cpu_mask: cpumask, // offset=1288
    pub curr_cpu_mask: cpumask, // offset=1296
    pub audio_taken_cpumask: cpumask, // offset=1304
    pub cpu_mask_change_time: u64, // offset=1312
    pub load_balance_lock: qdf_spinlock, // offset=1320
    pub last_stats_avg_comp_time: u64, // offset=1336
    pub last_load_balanced_time: u64, // offset=1344
    pub num_wlan_used_rx_rings: u8, // offset=1352
    pub in_default_affinity: bool, // offset=1353
    pub preferred_mask_change_by_cpuhp: bool, // offset=1354
    pub reo_cpu_map: [u8; 8], // offset=1355
    _pad_0: [u8; 5],
}
unsafe impl Sync for wlan_dp_lb_data {}
const _: [(); 1368] = [(); core::mem::size_of::<wlan_dp_lb_data>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_lb_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_lb_data, cpu_load)];
const _: [(); 1280] = [(); core::mem::offset_of!(wlan_dp_lb_data, def_cpumask)];
const _: [(); 1288] = [(); core::mem::offset_of!(wlan_dp_lb_data, preferred_cpu_mask)];
const _: [(); 1296] = [(); core::mem::offset_of!(wlan_dp_lb_data, curr_cpu_mask)];
const _: [(); 1304] = [(); core::mem::offset_of!(wlan_dp_lb_data, audio_taken_cpumask)];
const _: [(); 1312] = [(); core::mem::offset_of!(wlan_dp_lb_data, cpu_mask_change_time)];
const _: [(); 1320] = [(); core::mem::offset_of!(wlan_dp_lb_data, load_balance_lock)];
const _: [(); 1336] = [(); core::mem::offset_of!(wlan_dp_lb_data, last_stats_avg_comp_time)];
const _: [(); 1344] = [(); core::mem::offset_of!(wlan_dp_lb_data, last_load_balanced_time)];
const _: [(); 1352] = [(); core::mem::offset_of!(wlan_dp_lb_data, num_wlan_used_rx_rings)];
const _: [(); 1353] = [(); core::mem::offset_of!(wlan_dp_lb_data, in_default_affinity)];
const _: [(); 1354] = [(); core::mem::offset_of!(wlan_dp_lb_data, preferred_mask_change_by_cpuhp)];
const _: [(); 1355] = [(); core::mem::offset_of!(wlan_dp_lb_data, reo_cpu_map)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_link {
    pub node: list_head, // offset=0
    pub magic: u64, // offset=16
    pub link_id: u8, // offset=24
    pub mac_addr: qdf_mac_addr, // offset=25
    _pad_0: [u8; 1],
    pub dp_intf: *mut wlan_dp_intf, // offset=32
    pub vdev: *mut wlan_objmgr_vdev, // offset=40
    pub vdev_lock: qdf_spinlock, // offset=48
    pub conn_info: wlan_dp_conn_info, // offset=64
    _pad_1: [u8; 2],
    pub sap_tx_block_mask: u32, // offset=80
    pub bss_state: u32, // offset=84
    pub destroyed: u8, // offset=88
    _pad_2: [u8; 7],
    pub inactive_list_elem: __anon_rec_7464a16c88dd, // offset=96
    pub cdp_vdev_list: __anon_rec_2dd3c106a710, // offset=112
}
unsafe impl Sync for wlan_dp_link {}
const _: [(); 128] = [(); core::mem::size_of::<wlan_dp_link>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_link>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_link, node)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_link, magic)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_link, link_id)];
const _: [(); 25] = [(); core::mem::offset_of!(wlan_dp_link, mac_addr)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_link, dp_intf)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_dp_link, vdev)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_dp_link, vdev_lock)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_dp_link, conn_info)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_dp_link, sap_tx_block_mask)];
const _: [(); 84] = [(); core::mem::offset_of!(wlan_dp_link, bss_state)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_dp_link, destroyed)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_dp_link, inactive_list_elem)];
const _: [(); 112] = [(); core::mem::offset_of!(wlan_dp_link, cdp_vdev_list)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_memory_profile_ctx {
    pub param_type: u32, // offset=0
    pub size: u32, // offset=4
}
unsafe impl Sync for wlan_dp_memory_profile_ctx {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_dp_memory_profile_ctx>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_dp_memory_profile_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_memory_profile_ctx, param_type)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_memory_profile_ctx, size)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_memory_profile_info {
    pub is_selected: bool, // offset=0
    _pad_0: [u8; 7],
    pub ctx: *mut wlan_dp_memory_profile_ctx, // offset=8
    pub size: i32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for wlan_dp_memory_profile_info {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_dp_memory_profile_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_memory_profile_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_memory_profile_info, is_selected)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_memory_profile_info, ctx)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_memory_profile_info, size)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_mig_flow {
    pub flow_id: u16, // offset=0
    pub napi_id: u8, // offset=2
    _pad_0: [u8; 1],
}
unsafe impl Sync for wlan_dp_mig_flow {}
const _: [(); 4] = [(); core::mem::size_of::<wlan_dp_mig_flow>()];
const _: [(); 2] = [(); core::mem::align_of::<wlan_dp_mig_flow>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_mig_flow, flow_id)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_dp_mig_flow, napi_id)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_peer_priv_context {
    pub sta_info: wlan_dp_sta_info, // offset=0
    pub vote_node: *mut wlan_dp_resource_vote_node, // offset=24
}
unsafe impl Sync for wlan_dp_peer_priv_context {}
const _: [(); 32] = [(); core::mem::size_of::<wlan_dp_peer_priv_context>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_peer_priv_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_peer_priv_context, sta_info)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_peer_priv_context, vote_node)];

// kernel-abi | clang sizeof=60 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_prealloc_cfg {
    pub num_tx_ring_entries: i32, // offset=0
    pub num_tx_comp_ring_entries: i32, // offset=4
    pub num_wbm_rel_ring_entries: i32, // offset=8
    pub num_rxdma_err_dst_ring_entries: i32, // offset=12
    pub num_reo_exception_ring_entries: i32, // offset=16
    pub num_tx_desc: i32, // offset=20
    pub num_tx_ext_desc: i32, // offset=24
    pub num_rx_sw_desc: i32, // offset=28
    pub num_reo_dst_ring_entries: i32, // offset=32
    pub num_rxdma_buf_ring_entries: i32, // offset=36
    pub num_rxdma_refill_ring_entries: i32, // offset=40
    pub num_reo_status_ring_entries: i32, // offset=44
    pub num_mon_status_ring_entries: i32, // offset=48
    _pad_0: [u8; 8],
}
unsafe impl Sync for wlan_dp_prealloc_cfg {}
const _: [(); 60] = [(); core::mem::size_of::<wlan_dp_prealloc_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_dp_prealloc_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_tx_ring_entries)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_tx_comp_ring_entries)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_wbm_rel_ring_entries)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_rxdma_err_dst_ring_entries)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_reo_exception_ring_entries)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_tx_desc)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_tx_ext_desc)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_rx_sw_desc)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_reo_dst_ring_entries)];
const _: [(); 36] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_rxdma_buf_ring_entries)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_rxdma_refill_ring_entries)];
const _: [(); 44] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_reo_status_ring_entries)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_dp_prealloc_cfg, num_mon_status_ring_entries)];

// kernel-abi | clang sizeof=384 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_psoc_callbacks {
    pub callback_ctx: *mut opaque_hdd_callback_handle, // offset=0
    pub dp_get_netdev_by_vdev_mac: Option<unsafe extern "C" fn(*mut qdf_mac_addr) -> *mut net_device>, // offset=8
    pub dp_get_tx_flow_low_watermark: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, *mut net_device) -> u32>, // offset=16
    pub dp_get_tx_resource: Option<unsafe extern "C" fn(u8, *mut qdf_mac_addr)>, // offset=24
    pub dp_get_tsf_time: Option<unsafe extern "C" fn(*mut net_device, u64, *mut u64)>, // offset=32
    pub dp_tsf_timestamp_rx: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, *mut sk_buff)>, // offset=40
    pub dp_fils_hlp_rx: Option<unsafe extern "C" fn(u8, *mut opaque_hdd_callback_handle, *mut sk_buff)>, // offset=48
    pub dp_nbuf_push_pkt: Option<unsafe extern "C" fn(*mut sk_buff, u32) -> u32>, // offset=56
    pub dp_rx_napi_gro_flush: Option<unsafe extern "C" fn(*mut napi_struct, *mut sk_buff, *mut u8) -> u32>, // offset=64
    pub dp_rx_thread_napi_gro_flush: Option<unsafe extern "C" fn(*mut napi_struct, u32)>, // offset=72
    pub dp_rx_napi_gro_receive: Option<unsafe extern "C" fn(*mut napi_struct, *mut sk_buff) -> u32>, // offset=80
    pub dp_lro_rx_cb: Option<unsafe extern "C" fn(*mut net_device, *mut sk_buff) -> u32>, // offset=88
    pub dp_gro_rx_legacy_get_napi: Option<unsafe extern "C" fn(*mut sk_buff, bool) -> *mut napi_struct>, // offset=96
    pub dp_register_rx_offld_flush_cb: Option<unsafe extern "C" fn(u32)>, // offset=104
    pub dp_rx_check_qdisc_configured: Option<unsafe extern "C" fn(*mut net_device, u32) -> u32>, // offset=112
    pub dp_is_gratuitous_arp_unsolicited_na: Option<unsafe extern "C" fn(*mut sk_buff) -> bool>, // offset=120
    pub dp_send_rx_pkt_over_nl: Option<unsafe extern "C" fn(*mut net_device, *mut u8, *mut sk_buff, bool) -> bool>, // offset=128
    pub wlan_dp_sta_get_dot11mode: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, *mut net_device, *mut u32) -> bool>, // offset=136
    pub wlan_dp_get_ap_client_count: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, *mut net_device, *mut u16) -> bool>, // offset=144
    pub wlan_dp_sta_ndi_connected: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, *mut net_device) -> bool>, // offset=152
    pub dp_any_adapter_connected: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle) -> bool>, // offset=160
    pub dp_send_svc_nlink_msg: Option<unsafe extern "C" fn(i32, i32, *mut core::ffi::c_void, i32)>, // offset=168
    pub osif_dp_send_tcp_param_update_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_tp_data, u8)>, // offset=176
    pub dp_send_mscs_action_frame: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, *mut net_device)>, // offset=184
    pub dp_pm_qos_add_request: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle)>, // offset=192
    pub dp_pm_qos_remove_request: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle)>, // offset=200
    pub dp_pm_qos_update_request: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, *mut cpumask)>, // offset=208
    pub dp_pld_remove_pm_qos: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle)>, // offset=216
    pub dp_pld_request_pm_qos: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle)>, // offset=224
    pub dp_pktlog_enable_disable: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, bool, u8, i32) -> i32>, // offset=232
    pub dp_is_roaming_in_progress: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle) -> bool>, // offset=240
    pub dp_is_ap_active: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, *mut net_device) -> bool>, // offset=248
    pub dp_disable_rx_ol_for_low_tput: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, bool)>, // offset=256
    pub dp_napi_apply_throughput_policy: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, u64, u64) -> i32>, // offset=264
    pub wlan_dp_display_tx_multiq_stats: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, *mut net_device)>, // offset=272
    pub wlan_dp_display_netif_queue_history: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, u32)>, // offset=280
    pub osif_dp_process_mic_error: Option<unsafe extern "C" fn(*mut dp_mic_error_info, *mut wlan_objmgr_vdev)>, // offset=288
    pub dp_is_link_adapter: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, u8) -> bool>, // offset=296
    pub os_if_dp_nud_stats_info: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev)>, // offset=304
    pub dp_get_pause_map: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, *mut net_device) -> u32>, // offset=312
    pub dp_nud_failure_work: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, *mut net_device)>, // offset=320
    pub link_monitoring_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, bool)>, // offset=328
    pub dp_register_lpass_ssr_notifier: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=336
    pub dp_unregister_lpass_ssr_notifier: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc)>, // offset=344
    pub send_flow_stats_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_dp_stc_flow_samples, u32) -> i32>, // offset=352
    pub send_flow_report_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_dp_stc_flow_samples, u32) -> i32>, // offset=360
    pub dp_get_ndev_by_vdev_id: Option<unsafe extern "C" fn(u32, *mut *mut net_device) -> u32>, // offset=368
    pub wlan_dp_haps_update_qtime_sync_period: Option<unsafe extern "C" fn(*mut opaque_hdd_callback_handle, u32)>, // offset=376
}
unsafe impl Sync for wlan_dp_psoc_callbacks {}
const _: [(); 384] = [(); core::mem::size_of::<wlan_dp_psoc_callbacks>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_psoc_callbacks>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, callback_ctx)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_get_netdev_by_vdev_mac)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_get_tx_flow_low_watermark)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_get_tx_resource)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_get_tsf_time)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_tsf_timestamp_rx)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_fils_hlp_rx)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_nbuf_push_pkt)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_rx_napi_gro_flush)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_rx_thread_napi_gro_flush)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_rx_napi_gro_receive)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_lro_rx_cb)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_gro_rx_legacy_get_napi)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_register_rx_offld_flush_cb)];
const _: [(); 112] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_rx_check_qdisc_configured)];
const _: [(); 120] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_is_gratuitous_arp_unsolicited_na)];
const _: [(); 128] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_send_rx_pkt_over_nl)];
const _: [(); 136] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, wlan_dp_sta_get_dot11mode)];
const _: [(); 144] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, wlan_dp_get_ap_client_count)];
const _: [(); 152] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, wlan_dp_sta_ndi_connected)];
const _: [(); 160] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_any_adapter_connected)];
const _: [(); 168] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_send_svc_nlink_msg)];
const _: [(); 176] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, osif_dp_send_tcp_param_update_event)];
const _: [(); 184] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_send_mscs_action_frame)];
const _: [(); 192] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_pm_qos_add_request)];
const _: [(); 200] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_pm_qos_remove_request)];
const _: [(); 208] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_pm_qos_update_request)];
const _: [(); 216] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_pld_remove_pm_qos)];
const _: [(); 224] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_pld_request_pm_qos)];
const _: [(); 232] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_pktlog_enable_disable)];
const _: [(); 240] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_is_roaming_in_progress)];
const _: [(); 248] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_is_ap_active)];
const _: [(); 256] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_disable_rx_ol_for_low_tput)];
const _: [(); 264] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_napi_apply_throughput_policy)];
const _: [(); 272] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, wlan_dp_display_tx_multiq_stats)];
const _: [(); 280] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, wlan_dp_display_netif_queue_history)];
const _: [(); 288] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, osif_dp_process_mic_error)];
const _: [(); 296] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_is_link_adapter)];
const _: [(); 304] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, os_if_dp_nud_stats_info)];
const _: [(); 312] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_get_pause_map)];
const _: [(); 320] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_nud_failure_work)];
const _: [(); 328] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, link_monitoring_cb)];
const _: [(); 336] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_register_lpass_ssr_notifier)];
const _: [(); 344] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_unregister_lpass_ssr_notifier)];
const _: [(); 352] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, send_flow_stats_event)];
const _: [(); 360] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, send_flow_report_event)];
const _: [(); 368] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, dp_get_ndev_by_vdev_id)];
const _: [(); 376] = [(); core::mem::offset_of!(wlan_dp_psoc_callbacks, wlan_dp_haps_update_qtime_sync_period)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_psoc_cfg {
    pub tx_orphan_enable: bool, // offset=0
    _pad_0: [u8; 3],
    pub rx_mode: u32, // offset=4
    _pad_1: [u8; 16],
    pub rx_softirq_max_yield_duration_ns: u64, // offset=24
    pub bus_bw_super_high_threshold: u32, // offset=32
    pub bus_bw_ultra_high_threshold: u32, // offset=36
    pub bus_bw_very_high_threshold: u32, // offset=40
    pub bus_bw_dbs_threshold: u32, // offset=44
    pub bus_bw_mid_high_threshold: u32, // offset=48
    pub bus_bw_high_threshold: u32, // offset=52
    pub bus_bw_medium_threshold: u32, // offset=56
    pub bus_bw_low_threshold: u32, // offset=60
    pub bus_bw_compute_interval: u32, // offset=64
    pub enable_tcp_delack: u32, // offset=68
    pub enable_tcp_limit_output: bool, // offset=72
    _pad_2: [u8; 3],
    pub enable_tcp_adv_win_scale: u32, // offset=76
    pub tcp_adv_win_scl_disc_lvl_low: bool, // offset=80
    _pad_3: [u8; 3],
    pub tcp_delack_thres_high: u32, // offset=84
    pub tcp_delack_thres_low: u32, // offset=88
    pub tcp_tx_high_tput_thres: u32, // offset=92
    pub tcp_delack_timer_count: u32, // offset=96
    pub enable_tcp_param_update: bool, // offset=100
    _pad_4: [u8; 3],
    pub bus_low_cnt_threshold: u32, // offset=104
    pub enable_latency_crit_clients: bool, // offset=108
    _pad_5: [u8; 3],
    pub rx_thread_ul_affinity_mask: u32, // offset=112
    pub rx_thread_affinity_mask: u32, // offset=116
    pub cpu_map_list: [u8; 30], // offset=120
    pub multicast_replay_filter: bool, // offset=150
    _pad_6: [u8; 1],
    pub rx_wakelock_timeout: u32, // offset=152
    pub num_dp_rx_threads: u8, // offset=156
    pub enable_nud_tracking: u8, // offset=157
    _pad_7: [u8; 6],
    pub fisa_enable: u32, // offset=164
    pub icmp_req_to_fw_mark_interval: i32, // offset=168
    pub lro_enable: bool, // offset=172
    pub gro_enable: bool, // offset=173
    pub is_rx_fisa_enabled: bool, // offset=174
    pub is_rx_fisa_lru_del_enabled: bool, // offset=175
    pub is_direct_link_enabled: bool, // offset=176
    pub wlm_rx_aggr_control: bool, // offset=177
    pub is_load_balance_enabled: bool, // offset=178
    pub is_flow_balance_enabled: bool, // offset=179
    pub stc_enable: bool, // offset=180
    _pad_8: [u8; 3],
    pub dp_irq_affinity_mask: u32, // offset=184
    _pad_9: [u8; 4],
}
unsafe impl Sync for wlan_dp_psoc_cfg {}
const _: [(); 192] = [(); core::mem::size_of::<wlan_dp_psoc_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_psoc_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, tx_orphan_enable)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, rx_mode)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, rx_softirq_max_yield_duration_ns)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, bus_bw_super_high_threshold)];
const _: [(); 36] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, bus_bw_ultra_high_threshold)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, bus_bw_very_high_threshold)];
const _: [(); 44] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, bus_bw_dbs_threshold)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, bus_bw_mid_high_threshold)];
const _: [(); 52] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, bus_bw_high_threshold)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, bus_bw_medium_threshold)];
const _: [(); 60] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, bus_bw_low_threshold)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, bus_bw_compute_interval)];
const _: [(); 68] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, enable_tcp_delack)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, enable_tcp_limit_output)];
const _: [(); 76] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, enable_tcp_adv_win_scale)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, tcp_adv_win_scl_disc_lvl_low)];
const _: [(); 84] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, tcp_delack_thres_high)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, tcp_delack_thres_low)];
const _: [(); 92] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, tcp_tx_high_tput_thres)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, tcp_delack_timer_count)];
const _: [(); 100] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, enable_tcp_param_update)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, bus_low_cnt_threshold)];
const _: [(); 108] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, enable_latency_crit_clients)];
const _: [(); 112] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, rx_thread_ul_affinity_mask)];
const _: [(); 116] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, rx_thread_affinity_mask)];
const _: [(); 120] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, cpu_map_list)];
const _: [(); 150] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, multicast_replay_filter)];
const _: [(); 152] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, rx_wakelock_timeout)];
const _: [(); 156] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, num_dp_rx_threads)];
const _: [(); 157] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, enable_nud_tracking)];
const _: [(); 164] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, fisa_enable)];
const _: [(); 168] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, icmp_req_to_fw_mark_interval)];
const _: [(); 172] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, lro_enable)];
const _: [(); 173] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, gro_enable)];
const _: [(); 174] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, is_rx_fisa_enabled)];
const _: [(); 175] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, is_rx_fisa_lru_del_enabled)];
const _: [(); 176] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, is_direct_link_enabled)];
const _: [(); 177] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, wlm_rx_aggr_control)];
const _: [(); 178] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, is_load_balance_enabled)];
const _: [(); 179] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, is_flow_balance_enabled)];
const _: [(); 180] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, stc_enable)];
const _: [(); 184] = [(); core::mem::offset_of!(wlan_dp_psoc_cfg, dp_irq_affinity_mask)];

// kernel-abi | clang sizeof=2904 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_psoc_context {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub pdev: *mut wlan_objmgr_pdev, // offset=8
    pub qdf_dev: *mut __qdf_device, // offset=16
    pub dp_cfg: wlan_dp_psoc_cfg, // offset=24
    pub cdp_soc: *mut cdp_soc_t, // offset=216
    pub hif_handle: *mut hif_opaque_softc, // offset=224
    pub hal_soc: *mut core::ffi::c_void, // offset=232
    pub intf_list_lock: qdf_spinlock, // offset=240
    pub intf_list: qdf_list_s, // offset=256
    pub dp_intf_list: [*mut wlan_dp_intf; 6], // offset=280
    pub intf_guid: u32, // offset=328
    _pad_0: [u8; 4],
    pub wlan_dp_intf_id_map: [u64; 1], // offset=336
    pub rps: bool, // offset=344
    pub dynamic_rps: bool, // offset=345
    pub enable_rxthread: bool, // offset=346
    pub enable_dp_rx_threads: bool, // offset=347
    pub napi_enable: bool, // offset=348
    _pad_1: [u8; 3],
    pub dp_ops: wlan_dp_psoc_callbacks, // offset=352
    pub sb_ops: wlan_dp_psoc_sb_ops, // offset=736
    pub nb_ops: wlan_dp_psoc_nb_ops, // offset=808
    pub en_tcp_delack_no_lro: bool, // offset=816
    _pad_2: [u8; 7],
    pub no_rx_offload_pkt_cnt: u64, // offset=824
    pub no_tx_offload_pkt_cnt: u64, // offset=832
    pub is_suspend: bool, // offset=840
    pub is_wiphy_suspended: bool, // offset=841
    _pad_3: [u8; 2],
    pub num_latency_critical_clients: atomic_t, // offset=844
    pub high_bus_bw_request: u8, // offset=848
    _pad_4: [u8; 7],
    pub bw_vote_time: u64, // offset=856
    pub bus_bw_work: qdf_periodic_work, // offset=864
    pub cur_vote_level: i32, // offset=976
    _pad_5: [u8; 4],
    pub bus_bw_lock: qdf_spinlock, // offset=984
    pub cur_rx_level: i32, // offset=1000
    _pad_6: [u8; 4],
    pub prev_no_rx_offload_pkts: u64, // offset=1008
    pub prev_rx_offload_pkts: u64, // offset=1016
    pub prev_no_tx_offload_pkts: u64, // offset=1024
    pub prev_tx_offload_pkts: u64, // offset=1032
    pub cur_tx_level: i32, // offset=1040
    _pad_7: [u8; 4],
    pub prev_tx: u64, // offset=1048
    pub low_tput_gro_enable: atomic_t, // offset=1056
    pub bus_low_vote_cnt: u32, // offset=1060
    pub rtpm_tput_policy_ctx: dp_rtpm_tput_policy_context, // offset=1064
    pub disable_rx_ol_in_concurrency: atomic_t, // offset=1080
    pub disable_rx_ol_in_low_tput: atomic_t, // offset=1084
    pub txrx_hist_idx: u16, // offset=1088
    _pad_8: [u8; 6],
    pub txrx_hist: *mut tx_rx_histogram, // offset=1096
    pub rx_high_ind_cnt: u32, // offset=1104
    _pad_9: [u8; 4],
    pub bbm_ctx: *mut bbm_context, // offset=1112
    pub receive_offload_cb: Option<unsafe extern "C" fn(*mut wlan_dp_intf, *mut sk_buff) -> u32>, // offset=1120
    pub dp_agg_param: __anon_rec_4a1cca9fa3fe, // offset=1128
    pub arp_connectivity_map: u32, // offset=1148
    pub rx_wake_lock: qdf_wake_lock, // offset=1152
    pub ol_enable: u32, // offset=1352
    _pad_10: [u8; 4],
    pub dp_direct_link_lock: qdf_lock_s, // offset=1360
    pub dp_direct_link_ctx: *mut dp_direct_link_context, // offset=1400
    pub rx_fst: *mut dp_rx_fst, // offset=1408
    pub fst_cmem_base: u64, // offset=1416
    pub fst_in_cmem: bool, // offset=1424
    pub fisa_enable: u8, // offset=1425
    pub fisa_lru_del_enable: u8, // offset=1426
    pub fisa_dynamic_aggr_size_support: bool, // offset=1427
    pub skip_fisa_param: __anon_rec_415e43a9aa82, // offset=1428
    _pad_11: [u8; 8],
    pub inactive_dp_link_list: __anon_rec_b35f47ca2526, // offset=1448
    pub dp_link_del_lock: qdf_spinlock, // offset=1464
    pub svc_ctx: *mut dp_svc_ctx, // offset=1480
    pub lb_data: wlan_dp_lb_data, // offset=1488
    pub cpuhp_event_handle: *mut qdf_cpuhp_handler, // offset=2856
    pub dp_stc: *mut wlan_dp_stc, // offset=2864
    _pad_12: [u8; 8],
    pub gl_flow_recs: *mut wlan_dp_spm_flow_info, // offset=2880
    pub rsrc_mgr_ctx: *mut wlan_dp_resource_mgr_ctx, // offset=2888
    pub monitor_flag: u32, // offset=2896
    _pad_13: [u8; 4],
}
unsafe impl Sync for wlan_dp_psoc_context {}
const _: [(); 2904] = [(); core::mem::size_of::<wlan_dp_psoc_context>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_psoc_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_psoc_context, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_psoc_context, pdev)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_psoc_context, qdf_dev)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_psoc_context, dp_cfg)];
const _: [(); 216] = [(); core::mem::offset_of!(wlan_dp_psoc_context, cdp_soc)];
const _: [(); 224] = [(); core::mem::offset_of!(wlan_dp_psoc_context, hif_handle)];
const _: [(); 232] = [(); core::mem::offset_of!(wlan_dp_psoc_context, hal_soc)];
const _: [(); 240] = [(); core::mem::offset_of!(wlan_dp_psoc_context, intf_list_lock)];
const _: [(); 256] = [(); core::mem::offset_of!(wlan_dp_psoc_context, intf_list)];
const _: [(); 280] = [(); core::mem::offset_of!(wlan_dp_psoc_context, dp_intf_list)];
const _: [(); 328] = [(); core::mem::offset_of!(wlan_dp_psoc_context, intf_guid)];
const _: [(); 336] = [(); core::mem::offset_of!(wlan_dp_psoc_context, wlan_dp_intf_id_map)];
const _: [(); 344] = [(); core::mem::offset_of!(wlan_dp_psoc_context, rps)];
const _: [(); 345] = [(); core::mem::offset_of!(wlan_dp_psoc_context, dynamic_rps)];
const _: [(); 346] = [(); core::mem::offset_of!(wlan_dp_psoc_context, enable_rxthread)];
const _: [(); 347] = [(); core::mem::offset_of!(wlan_dp_psoc_context, enable_dp_rx_threads)];
const _: [(); 348] = [(); core::mem::offset_of!(wlan_dp_psoc_context, napi_enable)];
const _: [(); 352] = [(); core::mem::offset_of!(wlan_dp_psoc_context, dp_ops)];
const _: [(); 736] = [(); core::mem::offset_of!(wlan_dp_psoc_context, sb_ops)];
const _: [(); 808] = [(); core::mem::offset_of!(wlan_dp_psoc_context, nb_ops)];
const _: [(); 816] = [(); core::mem::offset_of!(wlan_dp_psoc_context, en_tcp_delack_no_lro)];
const _: [(); 824] = [(); core::mem::offset_of!(wlan_dp_psoc_context, no_rx_offload_pkt_cnt)];
const _: [(); 832] = [(); core::mem::offset_of!(wlan_dp_psoc_context, no_tx_offload_pkt_cnt)];
const _: [(); 840] = [(); core::mem::offset_of!(wlan_dp_psoc_context, is_suspend)];
const _: [(); 841] = [(); core::mem::offset_of!(wlan_dp_psoc_context, is_wiphy_suspended)];
const _: [(); 844] = [(); core::mem::offset_of!(wlan_dp_psoc_context, num_latency_critical_clients)];
const _: [(); 848] = [(); core::mem::offset_of!(wlan_dp_psoc_context, high_bus_bw_request)];
const _: [(); 856] = [(); core::mem::offset_of!(wlan_dp_psoc_context, bw_vote_time)];
const _: [(); 864] = [(); core::mem::offset_of!(wlan_dp_psoc_context, bus_bw_work)];
const _: [(); 976] = [(); core::mem::offset_of!(wlan_dp_psoc_context, cur_vote_level)];
const _: [(); 984] = [(); core::mem::offset_of!(wlan_dp_psoc_context, bus_bw_lock)];
const _: [(); 1000] = [(); core::mem::offset_of!(wlan_dp_psoc_context, cur_rx_level)];
const _: [(); 1008] = [(); core::mem::offset_of!(wlan_dp_psoc_context, prev_no_rx_offload_pkts)];
const _: [(); 1016] = [(); core::mem::offset_of!(wlan_dp_psoc_context, prev_rx_offload_pkts)];
const _: [(); 1024] = [(); core::mem::offset_of!(wlan_dp_psoc_context, prev_no_tx_offload_pkts)];
const _: [(); 1032] = [(); core::mem::offset_of!(wlan_dp_psoc_context, prev_tx_offload_pkts)];
const _: [(); 1040] = [(); core::mem::offset_of!(wlan_dp_psoc_context, cur_tx_level)];
const _: [(); 1048] = [(); core::mem::offset_of!(wlan_dp_psoc_context, prev_tx)];
const _: [(); 1056] = [(); core::mem::offset_of!(wlan_dp_psoc_context, low_tput_gro_enable)];
const _: [(); 1060] = [(); core::mem::offset_of!(wlan_dp_psoc_context, bus_low_vote_cnt)];
const _: [(); 1064] = [(); core::mem::offset_of!(wlan_dp_psoc_context, rtpm_tput_policy_ctx)];
const _: [(); 1080] = [(); core::mem::offset_of!(wlan_dp_psoc_context, disable_rx_ol_in_concurrency)];
const _: [(); 1084] = [(); core::mem::offset_of!(wlan_dp_psoc_context, disable_rx_ol_in_low_tput)];
const _: [(); 1088] = [(); core::mem::offset_of!(wlan_dp_psoc_context, txrx_hist_idx)];
const _: [(); 1096] = [(); core::mem::offset_of!(wlan_dp_psoc_context, txrx_hist)];
const _: [(); 1104] = [(); core::mem::offset_of!(wlan_dp_psoc_context, rx_high_ind_cnt)];
const _: [(); 1112] = [(); core::mem::offset_of!(wlan_dp_psoc_context, bbm_ctx)];
const _: [(); 1120] = [(); core::mem::offset_of!(wlan_dp_psoc_context, receive_offload_cb)];
const _: [(); 1128] = [(); core::mem::offset_of!(wlan_dp_psoc_context, dp_agg_param)];
const _: [(); 1148] = [(); core::mem::offset_of!(wlan_dp_psoc_context, arp_connectivity_map)];
const _: [(); 1152] = [(); core::mem::offset_of!(wlan_dp_psoc_context, rx_wake_lock)];
const _: [(); 1352] = [(); core::mem::offset_of!(wlan_dp_psoc_context, ol_enable)];
const _: [(); 1360] = [(); core::mem::offset_of!(wlan_dp_psoc_context, dp_direct_link_lock)];
const _: [(); 1400] = [(); core::mem::offset_of!(wlan_dp_psoc_context, dp_direct_link_ctx)];
const _: [(); 1408] = [(); core::mem::offset_of!(wlan_dp_psoc_context, rx_fst)];
const _: [(); 1416] = [(); core::mem::offset_of!(wlan_dp_psoc_context, fst_cmem_base)];
const _: [(); 1424] = [(); core::mem::offset_of!(wlan_dp_psoc_context, fst_in_cmem)];
const _: [(); 1425] = [(); core::mem::offset_of!(wlan_dp_psoc_context, fisa_enable)];
const _: [(); 1426] = [(); core::mem::offset_of!(wlan_dp_psoc_context, fisa_lru_del_enable)];
const _: [(); 1427] = [(); core::mem::offset_of!(wlan_dp_psoc_context, fisa_dynamic_aggr_size_support)];
const _: [(); 1428] = [(); core::mem::offset_of!(wlan_dp_psoc_context, skip_fisa_param)];
const _: [(); 1448] = [(); core::mem::offset_of!(wlan_dp_psoc_context, inactive_dp_link_list)];
const _: [(); 1464] = [(); core::mem::offset_of!(wlan_dp_psoc_context, dp_link_del_lock)];
const _: [(); 1480] = [(); core::mem::offset_of!(wlan_dp_psoc_context, svc_ctx)];
const _: [(); 1488] = [(); core::mem::offset_of!(wlan_dp_psoc_context, lb_data)];
const _: [(); 2856] = [(); core::mem::offset_of!(wlan_dp_psoc_context, cpuhp_event_handle)];
const _: [(); 2864] = [(); core::mem::offset_of!(wlan_dp_psoc_context, dp_stc)];
const _: [(); 2880] = [(); core::mem::offset_of!(wlan_dp_psoc_context, gl_flow_recs)];
const _: [(); 2888] = [(); core::mem::offset_of!(wlan_dp_psoc_context, rsrc_mgr_ctx)];
const _: [(); 2896] = [(); core::mem::offset_of!(wlan_dp_psoc_context, monitor_flag)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_psoc_nb_ops {
    pub osif_dp_get_arp_stats_evt: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut dp_rsp_stats)>, // offset=0
}
unsafe impl Sync for wlan_dp_psoc_nb_ops {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_dp_psoc_nb_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_psoc_nb_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_psoc_nb_ops, osif_dp_get_arp_stats_evt)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_psoc_sb_ops {
    pub dp_arp_stats_register_event_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=0
    pub dp_arp_stats_unregister_event_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=8
    pub dp_get_arp_req_stats: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut dp_get_arp_stats_params) -> u32>, // offset=16
    pub dp_set_arp_req_stats: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut dp_set_arp_stats_params) -> u32>, // offset=24
    pub arp_request_ctx: *mut core::ffi::c_void, // offset=32
    pub dp_lro_config_cmd: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut cdp_lro_hash_config) -> u32>, // offset=40
    pub dp_send_dhcp_ind: Option<unsafe extern "C" fn(u16, *mut dp_dhcp_ind) -> u32>, // offset=48
    pub dp_send_active_traffic_map: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut dp_active_traffic_map_params) -> u32>, // offset=56
    pub dp_send_opm_stats_cmd: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8) -> u32>, // offset=64
}
unsafe impl Sync for wlan_dp_psoc_sb_ops {}
const _: [(); 72] = [(); core::mem::size_of::<wlan_dp_psoc_sb_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_psoc_sb_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_psoc_sb_ops, dp_arp_stats_register_event_handler)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_psoc_sb_ops, dp_arp_stats_unregister_event_handler)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_psoc_sb_ops, dp_get_arp_req_stats)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_psoc_sb_ops, dp_set_arp_req_stats)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_psoc_sb_ops, arp_request_ctx)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_dp_psoc_sb_ops, dp_lro_config_cmd)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_dp_psoc_sb_ops, dp_send_dhcp_ind)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_dp_psoc_sb_ops, dp_send_active_traffic_map)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_dp_psoc_sb_ops, dp_send_opm_stats_cmd)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_resource_map {
    pub resource_level: u32, // offset=0
    pub max_tput: u16, // offset=4
    pub num_rx_buffers: u16, // offset=6
}
unsafe impl Sync for wlan_dp_resource_map {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_dp_resource_map>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_dp_resource_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_resource_map, resource_level)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_resource_map, max_tput)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_dp_resource_map, num_rx_buffers)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_resource_mgr_ctx {
    pub dp_ctx: *mut wlan_dp_psoc_context, // offset=0
    pub cur_rsrc_map: [wlan_dp_resource_map; 2], // offset=8
    pub cur_resource_level: u32, // offset=24
    pub monitor_vdev_vote: bool, // offset=28
    _pad_0: [u8; 3],
    pub cur_max_tput: u64, // offset=32
    pub mac_n_list: qdf_list_s, // offset=40
    pub mac_list: [qdf_list_s; 1], // offset=64
    pub nan_list: qdf_list_s, // offset=88
    pub mac_count: u32, // offset=112
    _pad_1: [u8; 4],
    pub timer: __qdf_timer_t, // offset=120
    pub max_phymode_nodes: [*mut wlan_dp_resource_vote_node; 1], // offset=176
    pub rsrc_mgr_lock: qdf_spinlock, // offset=184
    pub refill_thread_deinit: bool, // offset=200
    _pad_2: [u8; 7],
}
unsafe impl Sync for wlan_dp_resource_mgr_ctx {}
const _: [(); 208] = [(); core::mem::size_of::<wlan_dp_resource_mgr_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_resource_mgr_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, dp_ctx)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, cur_rsrc_map)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, cur_resource_level)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, monitor_vdev_vote)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, cur_max_tput)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, mac_n_list)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, mac_list)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, nan_list)];
const _: [(); 112] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, mac_count)];
const _: [(); 120] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, timer)];
const _: [(); 176] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, max_phymode_nodes)];
const _: [(); 184] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, rsrc_mgr_lock)];
const _: [(); 200] = [(); core::mem::offset_of!(wlan_dp_resource_mgr_ctx, refill_thread_deinit)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_resource_vote_node {
    _pad_0: [u8; 40],
    pub phymode: u32, // offset=40
    pub phymode0: u32, // offset=44
    pub phymode1: u32, // offset=48
    _pad_1: [u8; 4],
    pub node: list_head, // offset=56
    pub tput: u64, // offset=72
    pub tput0: u64, // offset=80
    pub tput1: u64, // offset=88
    _pad_2: [u8; 4],
    pub mac_id: u32, // offset=100
    pub nan_vote: bool, // offset=104
    _pad_3: [u8; 7],
}
unsafe impl Sync for wlan_dp_resource_vote_node {}
const _: [(); 112] = [(); core::mem::size_of::<wlan_dp_resource_vote_node>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_resource_vote_node>()];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_dp_resource_vote_node, phymode)];
const _: [(); 44] = [(); core::mem::offset_of!(wlan_dp_resource_vote_node, phymode0)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_dp_resource_vote_node, phymode1)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_dp_resource_vote_node, node)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_dp_resource_vote_node, tput)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_dp_resource_vote_node, tput0)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_dp_resource_vote_node, tput1)];
const _: [(); 100] = [(); core::mem::offset_of!(wlan_dp_resource_vote_node, mac_id)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_dp_resource_vote_node, nan_vote)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_rx_ring_fm_tbl {
    pub flow_list: *mut wlan_dp_flow, // offset=0
    pub num_flows: u32, // offset=8
    pub total_avg_pkts: u32, // offset=12
    pub ring_weightage: u8, // offset=16
    pub ring_id: u8, // offset=17
    _pad_0: [u8; 6],
}
unsafe impl Sync for wlan_dp_rx_ring_fm_tbl {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_dp_rx_ring_fm_tbl>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_rx_ring_fm_tbl>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_rx_ring_fm_tbl, flow_list)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_rx_ring_fm_tbl, num_flows)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_dp_rx_ring_fm_tbl, total_avg_pkts)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_rx_ring_fm_tbl, ring_weightage)];
const _: [(); 17] = [(); core::mem::offset_of!(wlan_dp_rx_ring_fm_tbl, ring_id)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_rx_ring_wtg {
    pub weight: u32, // offset=0
    pub ring_id: u8, // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for wlan_dp_rx_ring_wtg {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_dp_rx_ring_wtg>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_dp_rx_ring_wtg>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_rx_ring_wtg, weight)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_rx_ring_wtg, ring_id)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_spm_context {
    pub svc_class_db: *mut *mut wlan_dp_spm_svc_class, // offset=0
    pub max_supported_svc_class: u32, // offset=8
    _pad_0: [u8; 4],
    pub spm_wq: *mut workqueue_struct, // offset=16
    pub spm_work: __qdf_work_t, // offset=24
    pub evt_list: qdf_list_s, // offset=72
    pub evt_lock: qdf_spinlock, // offset=96
    pub spm_intf: *mut wlan_dp_spm_intf_context, // offset=112
    pub svc_cnt: u32, // offset=120
    pub policy_cnt: u32, // offset=124
}
unsafe impl Sync for wlan_dp_spm_context {}
const _: [(); 128] = [(); core::mem::size_of::<wlan_dp_spm_context>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_spm_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_spm_context, svc_class_db)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_spm_context, max_supported_svc_class)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_spm_context, spm_wq)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_spm_context, spm_work)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_dp_spm_context, evt_list)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_dp_spm_context, evt_lock)];
const _: [(); 112] = [(); core::mem::offset_of!(wlan_dp_spm_context, spm_intf)];
const _: [(); 120] = [(); core::mem::offset_of!(wlan_dp_spm_context, svc_cnt)];
const _: [(); 124] = [(); core::mem::offset_of!(wlan_dp_spm_context, policy_cnt)];

// module-local | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_spm_flow_info {
    pub node: list_head, // offset=0
    pub id: u16, // offset=16
    pub is_populated: bool, // offset=18
    _pad_0: [u8; 1],
    pub info: flow_info, // offset=20
    pub is_ipv4: bool, // offset=68
    _pad_1: [u8; 3],
    pub guid: u64, // offset=72
    pub peer_id: u16, // offset=80
    pub vdev_id: u8, // offset=82
    _pad_2: [u8; 1],
    pub svc_id: u16, // offset=84
    pub svc_metadata: u8, // offset=86
    _pad_3: [u8; 1],
    pub cookie: u64, // offset=88
    pub flags: u32, // offset=96
    _pad_4: [u8; 4],
    pub flow_add_ts: u64, // offset=104
    pub active_ts: u64, // offset=112
    pub num_pkts: u64, // offset=120
    pub c_flow_id: u8, // offset=128
    pub track_flow_stats: u8, // offset=129
    pub selected_to_sample: u8, // offset=130
    pub classified: u8, // offset=131
    _pad_5: [u8; 4],
    pub flow_tuple_hash: u64, // offset=136
}
unsafe impl Sync for wlan_dp_spm_flow_info {}
const _: [(); 144] = [(); core::mem::size_of::<wlan_dp_spm_flow_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_spm_flow_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, node)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, id)];
const _: [(); 18] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, is_populated)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, info)];
const _: [(); 68] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, is_ipv4)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, guid)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, peer_id)];
const _: [(); 82] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, vdev_id)];
const _: [(); 84] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, svc_id)];
const _: [(); 86] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, svc_metadata)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, cookie)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, flags)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, flow_add_ts)];
const _: [(); 112] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, active_ts)];
const _: [(); 120] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, num_pkts)];
const _: [(); 128] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, c_flow_id)];
const _: [(); 129] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, track_flow_stats)];
const _: [(); 130] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, selected_to_sample)];
const _: [(); 131] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, classified)];
const _: [(); 136] = [(); core::mem::offset_of!(wlan_dp_spm_flow_info, flow_tuple_hash)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_spm_flow_tbl_stats {
    pub total: u32, // offset=0
    pub active: u32, // offset=4
    pub deleted: u32, // offset=8
    pub mapped: u32, // offset=12
}
unsafe impl Sync for wlan_dp_spm_flow_tbl_stats {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_dp_spm_flow_tbl_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_dp_spm_flow_tbl_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_spm_flow_tbl_stats, total)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_spm_flow_tbl_stats, active)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_spm_flow_tbl_stats, deleted)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_dp_spm_flow_tbl_stats, mapped)];

// module-local | clang sizeof=576 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_spm_intf_context {
    pub origin_aft: [*mut wlan_dp_spm_flow_info; 64], // offset=0
    pub flow_rec_base: *mut wlan_dp_spm_flow_info, // offset=512
    pub o_flow_rec_freelist: qdf_list_s, // offset=520
    pub flow_list_lock: qdf_spinlock, // offset=544
    pub o_stats: wlan_dp_spm_flow_tbl_stats, // offset=560
}
unsafe impl Sync for wlan_dp_spm_intf_context {}
const _: [(); 576] = [(); core::mem::size_of::<wlan_dp_spm_intf_context>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_spm_intf_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_spm_intf_context, origin_aft)];
const _: [(); 512] = [(); core::mem::offset_of!(wlan_dp_spm_intf_context, flow_rec_base)];
const _: [(); 520] = [(); core::mem::offset_of!(wlan_dp_spm_intf_context, o_flow_rec_freelist)];
const _: [(); 544] = [(); core::mem::offset_of!(wlan_dp_spm_intf_context, flow_list_lock)];
const _: [(); 560] = [(); core::mem::offset_of!(wlan_dp_spm_intf_context, o_stats)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_spm_svc_class {
    pub id: u16, // offset=0
    pub tid: u8, // offset=2
    _pad_0: [u8; 1],
    pub msdu_loss_rate: u32, // offset=4
    pub policy_list: qdf_list_s, // offset=8
    pub queue_info: wlan_dp_spm_svc_queue_info, // offset=32
}
unsafe impl Sync for wlan_dp_spm_svc_class {}
const _: [(); 56] = [(); core::mem::size_of::<wlan_dp_spm_svc_class>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_spm_svc_class>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_spm_svc_class, id)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_dp_spm_svc_class, tid)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_spm_svc_class, msdu_loss_rate)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_spm_svc_class, policy_list)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_spm_svc_class, queue_info)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_spm_svc_queue_info {
    pub node: list_head, // offset=0
    pub peer_id: u16, // offset=16
    pub metadata: u8, // offset=18
    _pad_0: [u8; 5],
}
unsafe impl Sync for wlan_dp_spm_svc_queue_info {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_dp_spm_svc_queue_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_spm_svc_queue_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_spm_svc_queue_info, node)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_spm_svc_queue_info, peer_id)];
const _: [(); 18] = [(); core::mem::offset_of!(wlan_dp_spm_svc_queue_info, metadata)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_sta_info {
    pub sta_mac: qdf_mac_addr, // offset=0
    _pad_0: [u8; 2],
    pub pending_eap_frm_type: u64, // offset=8
    pub dhcp_phase: u32, // offset=16
    pub dhcp_nego_status: u32, // offset=20
}
unsafe impl Sync for wlan_dp_sta_info {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_dp_sta_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_sta_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_sta_info, sta_mac)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_sta_info, pending_eap_frm_type)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_sta_info, dhcp_phase)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_dp_sta_info, dhcp_nego_status)];

// kernel-abi | clang sizeof=8176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc {
    pub dp_ctx: *mut wlan_dp_psoc_context, // offset=0
    pub send_flow_stats: u8, // offset=8
    pub send_classified_flow_stats: u8, // offset=9
    _pad_0: [u8; 6],
    pub flow_monitor_work: qdf_periodic_work, // offset=16
    pub flow_monitor_interval: u32, // offset=128
    pub logmask: u32, // offset=132
    pub periodic_work_state: u32, // offset=136
    _pad_1: [u8; 4],
    pub flow_sampling_timer: __qdf_timer_t, // offset=144
    pub sample_timer_state: u32, // offset=200
    _pad_2: [u8; 4],
    pub peer_tc: [wlan_dp_stc_peer_traffic_context; 64], // offset=208
    pub sampling_flow_table: *mut wlan_dp_stc_sampling_table, // offset=5840
    pub rx_flow_table: *mut wlan_dp_stc_rx_flow_table, // offset=5848
    pub tx_flow_table: *mut wlan_dp_stc_tx_flow_table, // offset=5856
    pub classified_flow_table: *mut wlan_dp_stc_classified_flow_table, // offset=5864
    pub candidates: [wlan_dp_stc_sampling_candidate; 32], // offset=5872
}
unsafe impl Sync for wlan_dp_stc {}
const _: [(); 8176] = [(); core::mem::size_of::<wlan_dp_stc>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc, dp_ctx)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_stc, send_flow_stats)];
const _: [(); 9] = [(); core::mem::offset_of!(wlan_dp_stc, send_classified_flow_stats)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_stc, flow_monitor_work)];
const _: [(); 128] = [(); core::mem::offset_of!(wlan_dp_stc, flow_monitor_interval)];
const _: [(); 132] = [(); core::mem::offset_of!(wlan_dp_stc, logmask)];
const _: [(); 136] = [(); core::mem::offset_of!(wlan_dp_stc, periodic_work_state)];
const _: [(); 144] = [(); core::mem::offset_of!(wlan_dp_stc, flow_sampling_timer)];
const _: [(); 200] = [(); core::mem::offset_of!(wlan_dp_stc, sample_timer_state)];
const _: [(); 208] = [(); core::mem::offset_of!(wlan_dp_stc, peer_tc)];
const _: [(); 5840] = [(); core::mem::offset_of!(wlan_dp_stc, sampling_flow_table)];
const _: [(); 5848] = [(); core::mem::offset_of!(wlan_dp_stc, rx_flow_table)];
const _: [(); 5856] = [(); core::mem::offset_of!(wlan_dp_stc, tx_flow_table)];
const _: [(); 5864] = [(); core::mem::offset_of!(wlan_dp_stc, classified_flow_table)];
const _: [(); 5872] = [(); core::mem::offset_of!(wlan_dp_stc, candidates)];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_burst_samples {
    pub txrx_samples: wlan_dp_stc_txrx_samples, // offset=0
    pub tx: wlan_dp_stc_burst_stats, // offset=104
    pub rx: wlan_dp_stc_burst_stats, // offset=152
}
unsafe impl Sync for wlan_dp_stc_burst_samples {}
const _: [(); 200] = [(); core::mem::size_of::<wlan_dp_stc_burst_samples>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_burst_samples>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_burst_samples, txrx_samples)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_dp_stc_burst_samples, tx)];
const _: [(); 152] = [(); core::mem::offset_of!(wlan_dp_stc_burst_samples, rx)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_burst_stats {
    pub burst_duration_min: u64, // offset=0
    pub burst_duration_max: u64, // offset=8
    pub burst_duration_sum: u64, // offset=16
    pub burst_size_min: u32, // offset=24
    pub burst_size_max: u32, // offset=28
    pub burst_size_sum: u64, // offset=32
    pub burst_count: u32, // offset=40
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlan_dp_stc_burst_stats {}
const _: [(); 48] = [(); core::mem::size_of::<wlan_dp_stc_burst_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_burst_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_burst_stats, burst_duration_min)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_stc_burst_stats, burst_duration_max)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_stc_burst_stats, burst_duration_sum)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_stc_burst_stats, burst_size_min)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_dp_stc_burst_stats, burst_size_max)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_stc_burst_stats, burst_size_sum)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_dp_stc_burst_stats, burst_count)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_classified_flow_entry {
    pub flow_active: u8, // offset=0
    _pad_0: [u8; 1],
    pub tx_flow_id: u16, // offset=2
    pub rx_flow_id: u16, // offset=4
    pub peer_id: u16, // offset=6
    pub prev_tx_pkts: u32, // offset=8
    pub prev_rx_pkts: u32, // offset=12
    pub flags: u64, // offset=16
    pub del_flags: u64, // offset=24
    pub traffic_type: u32, // offset=32
    pub state: atomic_t, // offset=36
}
unsafe impl Sync for wlan_dp_stc_classified_flow_entry {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_dp_stc_classified_flow_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_classified_flow_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_classified_flow_entry, flow_active)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_dp_stc_classified_flow_entry, tx_flow_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_stc_classified_flow_entry, rx_flow_id)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_dp_stc_classified_flow_entry, peer_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_stc_classified_flow_entry, prev_tx_pkts)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_dp_stc_classified_flow_entry, prev_rx_pkts)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_stc_classified_flow_entry, flags)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_stc_classified_flow_entry, del_flags)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_stc_classified_flow_entry, traffic_type)];
const _: [(); 36] = [(); core::mem::offset_of!(wlan_dp_stc_classified_flow_entry, state)];

// kernel-abi | clang sizeof=10248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_classified_flow_table {
    pub num_valid_entries: atomic_t, // offset=0
    _pad_0: [u8; 4],
    pub entries: [wlan_dp_stc_classified_flow_entry; 256], // offset=8
}
unsafe impl Sync for wlan_dp_stc_classified_flow_table {}
const _: [(); 10248] = [(); core::mem::size_of::<wlan_dp_stc_classified_flow_table>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_classified_flow_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_classified_flow_table, num_valid_entries)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_stc_classified_flow_table, entries)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_flow_classify_result {
    pub flow_tuple: flow_info, // offset=0
    _pad_0: [u8; 4],
    pub traffic_type: u8, // offset=52
    _pad_1: [u8; 3],
}
unsafe impl Sync for wlan_dp_stc_flow_classify_result {}
const _: [(); 56] = [(); core::mem::size_of::<wlan_dp_stc_flow_classify_result>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_dp_stc_flow_classify_result>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_flow_classify_result, flow_tuple)];
const _: [(); 52] = [(); core::mem::offset_of!(wlan_dp_stc_flow_classify_result, traffic_type)];

// kernel-abi | clang sizeof=1296 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_flow_samples {
    _pad_0: [u8; 4],
    pub flow_tuple: flow_info, // offset=4
    _pad_1: [u8; 4],
    pub txrx_samples: [[wlan_dp_stc_txrx_samples; 2]; 5], // offset=56
    pub burst_sample: wlan_dp_stc_burst_samples, // offset=1096
}
unsafe impl Sync for wlan_dp_stc_flow_samples {}
const _: [(); 1296] = [(); core::mem::size_of::<wlan_dp_stc_flow_samples>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_flow_samples>()];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_stc_flow_samples, flow_tuple)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_dp_stc_flow_samples, txrx_samples)];
const _: [(); 1096] = [(); core::mem::offset_of!(wlan_dp_stc_flow_samples, burst_sample)];

// kernel-abi | clang sizeof=384 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_flow_table_entry {
    pub prev_pkt_arrival_ts: u64, // offset=0
    pub win_transition_complete: u8, // offset=8
    _pad_0: [u8; 3],
    pub metadata: u32, // offset=12
    pub burst_state: u32, // offset=16
    _pad_1: [u8; 4],
    pub burst_start_time: u64, // offset=24
    pub burst_start_detect_bytes: u32, // offset=32
    pub cur_burst_bytes: u32, // offset=36
    pub idx: __anon_rec_dd513b2b9854, // offset=40
    _pad_2: [u8; 4],
    pub txrx_stats: wlan_dp_stc_txrx_stats, // offset=48
    pub txrx_min_max_stats: [[wlan_dp_stc_txrx_min_max_stats; 2]; 5], // offset=96
    pub burst_stats: wlan_dp_stc_burst_stats, // offset=336
}
unsafe impl Sync for wlan_dp_stc_flow_table_entry {}
const _: [(); 384] = [(); core::mem::size_of::<wlan_dp_stc_flow_table_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_flow_table_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_flow_table_entry, prev_pkt_arrival_ts)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_stc_flow_table_entry, win_transition_complete)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_dp_stc_flow_table_entry, metadata)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_stc_flow_table_entry, burst_state)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_stc_flow_table_entry, burst_start_time)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_stc_flow_table_entry, burst_start_detect_bytes)];
const _: [(); 36] = [(); core::mem::offset_of!(wlan_dp_stc_flow_table_entry, cur_burst_bytes)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_dp_stc_flow_table_entry, idx)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_dp_stc_flow_table_entry, txrx_stats)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_dp_stc_flow_table_entry, txrx_min_max_stats)];
const _: [(); 336] = [(); core::mem::offset_of!(wlan_dp_stc_flow_table_entry, burst_stats)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_peer_traffic_context {
    pub mac_addr: qdf_mac_addr, // offset=0
    pub valid: u8, // offset=6
    pub vdev_id: u8, // offset=7
    pub peer_id: u16, // offset=8
    _pad_0: [u8; 6],
    pub last_ping_ts: u64, // offset=16
    pub prev_tx_pkts: u64, // offset=24
    pub prev_rx_pkts: u64, // offset=32
    _pad_1: [u8; 8],
    pub prev_tput_check_ts: u64, // offset=48
    pub num_streaming: atomic_t, // offset=56
    pub num_gaming: atomic_t, // offset=60
    pub num_voice_call: atomic_t, // offset=64
    pub num_video_call: atomic_t, // offset=68
    pub non_flow_traffic: u64, // offset=72
    pub send_fw_ind: atomic_t, // offset=80
    _pad_2: [u8; 4],
}
unsafe impl Sync for wlan_dp_stc_peer_traffic_context {}
const _: [(); 88] = [(); core::mem::size_of::<wlan_dp_stc_peer_traffic_context>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_peer_traffic_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, mac_addr)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, valid)];
const _: [(); 7] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, peer_id)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, last_ping_ts)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, prev_tx_pkts)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, prev_rx_pkts)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, prev_tput_check_ts)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, num_streaming)];
const _: [(); 60] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, num_gaming)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, num_voice_call)];
const _: [(); 68] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, num_video_call)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, non_flow_traffic)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_dp_stc_peer_traffic_context, send_fw_ind)];

// kernel-abi | clang sizeof=147456 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_rx_flow_table {
    pub entries: [wlan_dp_stc_flow_table_entry; 384], // offset=0
}
unsafe impl Sync for wlan_dp_stc_rx_flow_table {}
const _: [(); 147456] = [(); core::mem::size_of::<wlan_dp_stc_rx_flow_table>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_rx_flow_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_rx_flow_table, entries)];

// kernel-abi | clang sizeof=72 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_sampling_candidate {
    pub peer_id: u16, // offset=0
    _pad_0: [u8; 2],
    pub flags: u32, // offset=4
    pub tx_flow_id: u16, // offset=8
    pub rx_flow_id: u16, // offset=10
    pub tx_flow_metadata: u32, // offset=12
    pub rx_flow_metadata: u32, // offset=16
    _pad_1: [u8; 48],
    pub dir: u32, // offset=68
}
unsafe impl Sync for wlan_dp_stc_sampling_candidate {}
const _: [(); 72] = [(); core::mem::size_of::<wlan_dp_stc_sampling_candidate>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_dp_stc_sampling_candidate>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_candidate, peer_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_candidate, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_candidate, tx_flow_id)];
const _: [(); 10] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_candidate, rx_flow_id)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_candidate, tx_flow_metadata)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_candidate, rx_flow_metadata)];
const _: [(); 68] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_candidate, dir)];

// kernel-abi | clang sizeof=47888 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_sampling_table {
    pub num_valid_entries: atomic_t, // offset=0
    pub num_bidi_flows: atomic_t, // offset=4
    pub num_tx_only_flows: atomic_t, // offset=8
    pub num_rx_only_flows: atomic_t, // offset=12
    pub entries: [wlan_dp_stc_sampling_table_entry; 32], // offset=16
}
unsafe impl Sync for wlan_dp_stc_sampling_table {}
const _: [(); 47888] = [(); core::mem::size_of::<wlan_dp_stc_sampling_table>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_sampling_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table, num_valid_entries)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table, num_bidi_flows)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table, num_tx_only_flows)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table, num_rx_only_flows)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table, entries)];

// kernel-abi | clang sizeof=1496 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_sampling_table_entry {
    pub state: u32, // offset=0
    pub dir: u32, // offset=4
    pub burst_stats_report_ts: u64, // offset=8
    pub flags: u32, // offset=16
    pub flags1: u32, // offset=20
    pub next_sample_idx: u8, // offset=24
    pub next_win_idx: u8, // offset=25
    pub max_num_sample_attempts: u8, // offset=26
    pub traffic_type: u8, // offset=27
    pub peer_id: u16, // offset=28
    pub tx_flow_id: u16, // offset=30
    pub rx_flow_id: u16, // offset=32
    _pad_0: [u8; 2],
    pub tx_flow_metadata: u32, // offset=36
    pub rx_flow_metadata: u32, // offset=40
    _pad_1: [u8; 4],
    pub tuple_hash: u64, // offset=48
    _pad_2: [u8; 48],
    pub tx_stats_ref: wlan_dp_stc_txrx_stats, // offset=104
    pub rx_stats_ref: wlan_dp_stc_txrx_stats, // offset=152
    pub flow_samples: wlan_dp_stc_flow_samples, // offset=200
}
unsafe impl Sync for wlan_dp_stc_sampling_table_entry {}
const _: [(); 1496] = [(); core::mem::size_of::<wlan_dp_stc_sampling_table_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_sampling_table_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, state)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, dir)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, burst_stats_report_ts)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, flags)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, flags1)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, next_sample_idx)];
const _: [(); 25] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, next_win_idx)];
const _: [(); 26] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, max_num_sample_attempts)];
const _: [(); 27] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, traffic_type)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, peer_id)];
const _: [(); 30] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, tx_flow_id)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, rx_flow_id)];
const _: [(); 36] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, tx_flow_metadata)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, rx_flow_metadata)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, tuple_hash)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, tx_stats_ref)];
const _: [(); 152] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, rx_stats_ref)];
const _: [(); 200] = [(); core::mem::offset_of!(wlan_dp_stc_sampling_table_entry, flow_samples)];

// kernel-abi | clang sizeof=147456 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_tx_flow_table {
    pub entries: [wlan_dp_stc_flow_table_entry; 384], // offset=0
}
unsafe impl Sync for wlan_dp_stc_tx_flow_table {}
const _: [(); 147456] = [(); core::mem::size_of::<wlan_dp_stc_tx_flow_table>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_tx_flow_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_tx_flow_table, entries)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_txrx_min_max_stats {
    pub pkt_size_min: u32, // offset=0
    pub pkt_size_max: u32, // offset=4
    pub pkt_iat_min: u64, // offset=8
    pub pkt_iat_max: u64, // offset=16
}
unsafe impl Sync for wlan_dp_stc_txrx_min_max_stats {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_dp_stc_txrx_min_max_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_txrx_min_max_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_min_max_stats, pkt_size_min)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_min_max_stats, pkt_size_max)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_min_max_stats, pkt_iat_min)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_min_max_stats, pkt_iat_max)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_txrx_samples {
    pub win_size: u32, // offset=0
    _pad_0: [u8; 4],
    pub tx: wlan_dp_stc_txrx_stats, // offset=8
    pub rx: wlan_dp_stc_txrx_stats, // offset=56
}
unsafe impl Sync for wlan_dp_stc_txrx_samples {}
const _: [(); 104] = [(); core::mem::size_of::<wlan_dp_stc_txrx_samples>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_txrx_samples>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_samples, win_size)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_samples, tx)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_samples, rx)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_stc_txrx_stats {
    pub bytes: u64, // offset=0
    pub pkts: u32, // offset=8
    pub pkt_size_min: u32, // offset=12
    pub pkt_size_max: u32, // offset=16
    _pad_0: [u8; 4],
    pub pkt_iat_min: u64, // offset=24
    pub pkt_iat_max: u64, // offset=32
    pub pkt_iat_sum: u64, // offset=40
}
unsafe impl Sync for wlan_dp_stc_txrx_stats {}
const _: [(); 48] = [(); core::mem::size_of::<wlan_dp_stc_txrx_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_dp_stc_txrx_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_stats, bytes)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_stats, pkts)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_stats, pkt_size_min)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_stats, pkt_size_max)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_stats, pkt_iat_min)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_stats, pkt_iat_max)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_dp_stc_txrx_stats, pkt_iat_sum)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_dp_user_config {
    pub ipa_enable: bool, // offset=0
    _pad_0: [u8; 3],
    pub arp_connectivity_map: u32, // offset=4
}
unsafe impl Sync for wlan_dp_user_config {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_dp_user_config>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_dp_user_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_dp_user_config, ipa_enable)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_dp_user_config, arp_connectivity_map)];

// kernel-abi | clang sizeof=6064 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_hdd_link_info {
    _pad_0: [u8; 32],
    pub vdev: *mut wlan_objmgr_vdev, // offset=32
    _pad_1: [u8; 6024],
}
unsafe impl Sync for wlan_hdd_link_info {}
const _: [(); 6064] = [(); core::mem::size_of::<wlan_hdd_link_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_hdd_link_info>()];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_hdd_link_info, vdev)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_host_dcs_awgn_info {
    pub channel_width: u32, // offset=0
    pub center_freq: u32, // offset=4
    pub center_freq0: u32, // offset=8
    pub center_freq1: u32, // offset=12
    pub chan_bw_intf_bitmap: u32, // offset=16
}
unsafe impl Sync for wlan_host_dcs_awgn_info {}
const _: [(); 20] = [(); core::mem::size_of::<wlan_host_dcs_awgn_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_host_dcs_awgn_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_host_dcs_awgn_info, channel_width)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_host_dcs_awgn_info, center_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_host_dcs_awgn_info, center_freq0)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_host_dcs_awgn_info, center_freq1)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_host_dcs_awgn_info, chan_bw_intf_bitmap)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_host_dcs_ch_util_stats {
    pub rx_cu: u32, // offset=0
    pub tx_cu: u32, // offset=4
    pub obss_rx_cu: u32, // offset=8
    pub total_cu: u32, // offset=12
    pub chan_nf: u32, // offset=16
}
unsafe impl Sync for wlan_host_dcs_ch_util_stats {}
const _: [(); 20] = [(); core::mem::size_of::<wlan_host_dcs_ch_util_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_host_dcs_ch_util_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_host_dcs_ch_util_stats, rx_cu)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_host_dcs_ch_util_stats, tx_cu)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_host_dcs_ch_util_stats, obss_rx_cu)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_host_dcs_ch_util_stats, total_cu)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_host_dcs_ch_util_stats, chan_nf)];

// kernel-abi | clang sizeof=100 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_host_dcs_event {
    pub wlan_stat: wlan_host_dcs_im_tgt_stats, // offset=0
    pub dcs_param: wlan_host_dcs_interference_param, // offset=68
    pub awgn_info: wlan_host_dcs_awgn_info, // offset=80
}
unsafe impl Sync for wlan_host_dcs_event {}
const _: [(); 100] = [(); core::mem::size_of::<wlan_host_dcs_event>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_host_dcs_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_host_dcs_event, wlan_stat)];
const _: [(); 68] = [(); core::mem::offset_of!(wlan_host_dcs_event, dcs_param)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_host_dcs_event, awgn_info)];

// kernel-abi | clang sizeof=68 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_host_dcs_im_tgt_stats {
    pub reg_tsf32: u32, // offset=0
    pub last_ack_rssi: u32, // offset=4
    pub tx_waste_time: u32, // offset=8
    pub rx_time: u32, // offset=12
    pub phyerr_cnt: u32, // offset=16
    pub mib_stats: wlan_host_dcs_mib_stats, // offset=20
    pub chan_nf: u32, // offset=52
    pub my_bss_rx_cycle_count: u32, // offset=56
    _pad_0: [u8; 8],
}
unsafe impl Sync for wlan_host_dcs_im_tgt_stats {}
const _: [(); 68] = [(); core::mem::size_of::<wlan_host_dcs_im_tgt_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_host_dcs_im_tgt_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_host_dcs_im_tgt_stats, reg_tsf32)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_host_dcs_im_tgt_stats, last_ack_rssi)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_host_dcs_im_tgt_stats, tx_waste_time)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_host_dcs_im_tgt_stats, rx_time)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_host_dcs_im_tgt_stats, phyerr_cnt)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_host_dcs_im_tgt_stats, mib_stats)];
const _: [(); 52] = [(); core::mem::offset_of!(wlan_host_dcs_im_tgt_stats, chan_nf)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_host_dcs_im_tgt_stats, my_bss_rx_cycle_count)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_host_dcs_im_user_stats {
    pub max_rssi: u32, // offset=0
    pub min_rssi: u32, // offset=4
    pub cycle_count: u32, // offset=8
    pub rxclr_count: u32, // offset=12
    pub rx_frame_count: u32, // offset=16
    pub my_bss_rx_cycle_count: u32, // offset=20
}
unsafe impl Sync for wlan_host_dcs_im_user_stats {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_host_dcs_im_user_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_host_dcs_im_user_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_host_dcs_im_user_stats, max_rssi)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_host_dcs_im_user_stats, min_rssi)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_host_dcs_im_user_stats, cycle_count)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_host_dcs_im_user_stats, rxclr_count)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_host_dcs_im_user_stats, rx_frame_count)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_host_dcs_im_user_stats, my_bss_rx_cycle_count)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_host_dcs_interference_param {
    pub interference_type: u32, // offset=0
    pub pdev_id: u32, // offset=4
    pub vdev_id: u8, // offset=8
    _pad_0: [u8; 3],
}
unsafe impl Sync for wlan_host_dcs_interference_param {}
const _: [(); 12] = [(); core::mem::size_of::<wlan_host_dcs_interference_param>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_host_dcs_interference_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_host_dcs_interference_param, interference_type)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_host_dcs_interference_param, pdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_host_dcs_interference_param, vdev_id)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_host_dcs_mib_stats {
    pub listen_time: i32, // offset=0
    pub reg_tx_frame_cnt: u32, // offset=4
    pub reg_rx_frame_cnt: u32, // offset=8
    pub reg_rxclr_cnt: u32, // offset=12
    pub reg_cycle_cnt: u32, // offset=16
    pub reg_rxclr_ext_cnt: u32, // offset=20
    pub reg_ofdm_phyerr_cnt: u32, // offset=24
    pub reg_cck_phyerr_cnt: u32, // offset=28
}
unsafe impl Sync for wlan_host_dcs_mib_stats {}
const _: [(); 32] = [(); core::mem::size_of::<wlan_host_dcs_mib_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_host_dcs_mib_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_host_dcs_mib_stats, listen_time)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_host_dcs_mib_stats, reg_tx_frame_cnt)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_host_dcs_mib_stats, reg_rx_frame_cnt)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_host_dcs_mib_stats, reg_rxclr_cnt)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_host_dcs_mib_stats, reg_cycle_cnt)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_host_dcs_mib_stats, reg_rxclr_ext_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_host_dcs_mib_stats, reg_ofdm_phyerr_cnt)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_host_dcs_mib_stats, reg_cck_phyerr_cnt)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_interop_issues_ap_callbacks {
    pub os_if_interop_issues_ap_event_handler: Option<unsafe extern "C" fn(*mut wlan_interop_issues_ap_event)>, // offset=0
}
unsafe impl Sync for wlan_interop_issues_ap_callbacks {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_interop_issues_ap_callbacks>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_interop_issues_ap_callbacks>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_interop_issues_ap_callbacks, os_if_interop_issues_ap_event_handler)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_interop_issues_ap_event {
    pub pdev: *mut wlan_objmgr_pdev, // offset=0
    pub psoc: *mut wlan_objmgr_psoc, // offset=8
    pub pdev_id: u32, // offset=16
    pub rap_addr: qdf_mac_addr, // offset=20
    _pad_0: [u8; 6],
}
unsafe impl Sync for wlan_interop_issues_ap_event {}
const _: [(); 32] = [(); core::mem::size_of::<wlan_interop_issues_ap_event>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_interop_issues_ap_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_interop_issues_ap_event, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_interop_issues_ap_event, psoc)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_interop_issues_ap_event, pdev_id)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_interop_issues_ap_event, rap_addr)];

// kernel-abi | clang sizeof=128 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_interop_issues_ap_info {
    pub detect_enable: bool, // offset=0
    _pad_0: [u8; 3],
    pub count: u32, // offset=4
    pub rap_items: [qdf_mac_addr; 20], // offset=8
}
unsafe impl Sync for wlan_interop_issues_ap_info {}
const _: [(); 128] = [(); core::mem::size_of::<wlan_interop_issues_ap_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_interop_issues_ap_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_interop_issues_ap_info, detect_enable)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_interop_issues_ap_info, count)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_interop_issues_ap_info, rap_items)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_interop_issues_ap_tx_ops {
    pub set_rap_ps: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_interop_issues_ap_info) -> u32>, // offset=0
}
unsafe impl Sync for wlan_interop_issues_ap_tx_ops {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_interop_issues_ap_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_interop_issues_ap_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_interop_issues_ap_tx_ops, set_rap_ps)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lapb {
    pub is_init: bool, // offset=0
    pub ring_id: u8, // offset=1
    _pad_0: [u8; 6],
    pub ops: *mut wlan_lapb_ops, // offset=8
    pub soc: *mut dp_soc, // offset=16
    pub lapb_flow_timer: __qdf_hrtimer_data_internal_t, // offset=24
    pub stats: wlan_lapb_stats, // offset=128
    _pad_1: [u8; 4],
}
unsafe impl Sync for wlan_lapb {}
const _: [(); 144] = [(); core::mem::size_of::<wlan_lapb>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lapb>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lapb, is_init)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_lapb, ring_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lapb, ops)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lapb, soc)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lapb, lapb_flow_timer)];
const _: [(); 128] = [(); core::mem::offset_of!(wlan_lapb, stats)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lapb_ops {
    pub wlan_dp_lapb_handle_frame: Option<unsafe extern "C" fn(*mut dp_soc, *mut sk_buff, *mut i32, *mut dp_tx_msdu_info_s)>, // offset=0
}
unsafe impl Sync for wlan_lapb_ops {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_lapb_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lapb_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lapb_ops, wlan_dp_lapb_handle_frame)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lapb_stats {
    pub pkt_recvd: u32, // offset=0
    pub timer_expired: u32, // offset=4
    pub app_spcl_ind_recvd: u32, // offset=8
}
unsafe impl Sync for wlan_lapb_stats {}
const _: [(); 12] = [(); core::mem::size_of::<wlan_lapb_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_lapb_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lapb_stats, pkt_recvd)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_lapb_stats, timer_expired)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lapb_stats, app_spcl_ind_recvd)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_coap_tx_ops {
    pub attach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=0
    pub detach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=8
    pub offload_reply_enable: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut coap_offload_reply_param) -> u32>, // offset=16
    pub offload_reply_disable: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32) -> u32>, // offset=24
    pub offload_periodic_tx_enable: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut coap_offload_periodic_tx_param) -> u32>, // offset=32
    pub offload_periodic_tx_disable: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32) -> u32>, // offset=40
    pub offload_cache_get: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32) -> u32>, // offset=48
}
unsafe impl Sync for wlan_lmac_if_coap_tx_ops {}
const _: [(); 56] = [(); core::mem::size_of::<wlan_lmac_if_coap_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_coap_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_coap_tx_ops, attach)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_coap_tx_ops, detach)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_coap_tx_ops, offload_reply_enable)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_coap_tx_ops, offload_reply_disable)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_coap_tx_ops, offload_periodic_tx_enable)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_coap_tx_ops, offload_periodic_tx_disable)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_coap_tx_ops, offload_cache_get)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_coex_tx_ops {
    pub coex_config_send: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut coex_config_params) -> u32>, // offset=0
    pub coex_multi_config_send: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut coex_multi_config) -> u32>, // offset=8
    pub coex_get_multi_config_support: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> bool>, // offset=16
}
unsafe impl Sync for wlan_lmac_if_coex_tx_ops {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_lmac_if_coex_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_coex_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_coex_tx_ops, coex_config_send)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_coex_tx_ops, coex_multi_config_send)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_coex_tx_ops, coex_get_multi_config_support)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_cp_stats_rx_ops {
    _pad_0: [u8; 8],
    pub process_stats_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut stats_event) -> u32>, // offset=8
    pub process_infra_stats_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut infra_cp_stats_event) -> u32>, // offset=16
    pub process_big_data_stats_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut big_data_stats_event) -> u32>, // offset=24
    pub twt_get_session_param_resp: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_session_stats_info) -> u32>, // offset=32
}
unsafe impl Sync for wlan_lmac_if_cp_stats_rx_ops {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_lmac_if_cp_stats_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_cp_stats_rx_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_rx_ops, process_stats_event)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_rx_ops, process_infra_stats_event)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_rx_ops, process_big_data_stats_event)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_rx_ops, twt_get_session_param_resp)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_cp_stats_tx_ops {
    pub cp_stats_attach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=0
    pub cp_stats_detach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=8
    pub cp_stats_legacy_attach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=16
    pub cp_stats_legacy_detach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=24
    pub inc_wake_lock_stats: Option<unsafe extern "C" fn(u32, *mut wake_lock_stats, *mut u32)>, // offset=32
    pub send_req_stats: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, *mut request_info) -> u32>, // offset=40
    pub send_req_peer_stats: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut request_info) -> u32>, // offset=48
    pub set_pdev_stats_update_period: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, u32) -> u32>, // offset=56
    pub send_req_infra_cp_stats: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut infra_cp_stats_cmd_info) -> u32>, // offset=64
    pub send_req_big_data_stats: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut request_info) -> u32>, // offset=72
    pub send_cstats_enable: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u8) -> u32>, // offset=80
}
unsafe impl Sync for wlan_lmac_if_cp_stats_tx_ops {}
const _: [(); 88] = [(); core::mem::size_of::<wlan_lmac_if_cp_stats_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_cp_stats_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_tx_ops, cp_stats_attach)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_tx_ops, cp_stats_detach)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_tx_ops, cp_stats_legacy_attach)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_tx_ops, cp_stats_legacy_detach)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_tx_ops, inc_wake_lock_stats)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_tx_ops, send_req_stats)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_tx_ops, send_req_peer_stats)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_tx_ops, set_pdev_stats_update_period)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_tx_ops, send_req_infra_cp_stats)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_tx_ops, send_req_big_data_stats)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_lmac_if_cp_stats_tx_ops, send_cstats_enable)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_dbam_rx_ops {
    pub dbam_resp_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32) -> u32>, // offset=0
}
unsafe impl Sync for wlan_lmac_if_dbam_rx_ops {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_lmac_if_dbam_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_dbam_rx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_dbam_rx_ops, dbam_resp_event)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_dbam_tx_ops {
    pub set_dbam_config: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut coex_dbam_config_params) -> u32>, // offset=0
    pub dbam_event_attach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=8
    pub dbam_event_detach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=16
}
unsafe impl Sync for wlan_lmac_if_dbam_tx_ops {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_lmac_if_dbam_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_dbam_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_dbam_tx_ops, set_dbam_config)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_dbam_tx_ops, dbam_event_attach)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_dbam_tx_ops, dbam_event_detach)];

// kernel-abi | clang sizeof=1368 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_rx_ops {
    _pad_0: [u8; 168],
    pub cp_stats_rx_ops: wlan_lmac_if_cp_stats_rx_ops, // offset=168
    _pad_1: [u8; 1072],
    pub twt_rx_ops: wlan_lmac_if_twt_rx_ops, // offset=1280
    _pad_2: [u8; 16],
}
unsafe impl Sync for wlan_lmac_if_rx_ops {}
const _: [(); 1368] = [(); core::mem::size_of::<wlan_lmac_if_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_rx_ops>()];
const _: [(); 168] = [(); core::mem::offset_of!(wlan_lmac_if_rx_ops, cp_stats_rx_ops)];
const _: [(); 1280] = [(); core::mem::offset_of!(wlan_lmac_if_rx_ops, twt_rx_ops)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_spatial_reuse_tx_ops {
    pub send_cfg: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u8, u8) -> u32>, // offset=0
    pub send_sr_prohibit_cfg: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, bool) -> u32>, // offset=8
    pub target_if_set_sr_enable_disable: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_objmgr_pdev, bool, i32, i32) -> u32>, // offset=16
    pub target_if_sr_update: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u8, u32) -> u32>, // offset=24
}
unsafe impl Sync for wlan_lmac_if_spatial_reuse_tx_ops {}
const _: [(); 32] = [(); core::mem::size_of::<wlan_lmac_if_spatial_reuse_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_spatial_reuse_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_spatial_reuse_tx_ops, send_cfg)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_spatial_reuse_tx_ops, send_sr_prohibit_cfg)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_spatial_reuse_tx_ops, target_if_set_sr_enable_disable)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_spatial_reuse_tx_ops, target_if_sr_update)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_twt_rx_ops {
    pub twt_enable_comp_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_enable_complete_event_param) -> u32>, // offset=0
    pub twt_disable_comp_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_disable_complete_event_param) -> u32>, // offset=8
    pub twt_setup_comp_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_add_dialog_complete_event) -> u32>, // offset=16
    pub twt_teardown_comp_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_del_dialog_complete_event_param) -> u32>, // offset=24
    pub twt_pause_comp_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_pause_dialog_complete_event_param) -> u32>, // offset=32
    pub twt_resume_comp_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_resume_dialog_complete_event_param) -> u32>, // offset=40
    pub twt_nudge_comp_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_nudge_dialog_complete_event_param) -> u32>, // offset=48
    pub twt_notify_comp_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_notify_event_param) -> u32>, // offset=56
    pub twt_ack_comp_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_ack_complete_event_param) -> u32>, // offset=64
}
unsafe impl Sync for wlan_lmac_if_twt_rx_ops {}
const _: [(); 72] = [(); core::mem::size_of::<wlan_lmac_if_twt_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_twt_rx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_twt_rx_ops, twt_enable_comp_cb)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_twt_rx_ops, twt_disable_comp_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_twt_rx_ops, twt_setup_comp_cb)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_twt_rx_ops, twt_teardown_comp_cb)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_twt_rx_ops, twt_pause_comp_cb)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_twt_rx_ops, twt_resume_comp_cb)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_twt_rx_ops, twt_nudge_comp_cb)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_lmac_if_twt_rx_ops, twt_notify_comp_cb)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_lmac_if_twt_rx_ops, twt_ack_comp_cb)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_twt_tx_ops {
    pub enable_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_enable_param) -> u32>, // offset=0
    pub disable_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_disable_param) -> u32>, // offset=8
    pub setup_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_add_dialog_param) -> u32>, // offset=16
    pub teardown_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_del_dialog_param) -> u32>, // offset=24
    pub pause_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_pause_dialog_cmd_param) -> u32>, // offset=32
    pub resume_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_resume_dialog_cmd_param) -> u32>, // offset=40
    pub nudge_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut twt_nudge_dialog_cmd_param) -> u32>, // offset=48
    pub set_ac_param: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u8) -> u32>, // offset=56
    pub unavailability_mode: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_vdev, bool) -> u32>, // offset=64
    pub register_events: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=72
    pub deregister_events: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=80
}
unsafe impl Sync for wlan_lmac_if_twt_tx_ops {}
const _: [(); 88] = [(); core::mem::size_of::<wlan_lmac_if_twt_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_twt_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_twt_tx_ops, enable_req)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_twt_tx_ops, disable_req)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_twt_tx_ops, setup_req)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_twt_tx_ops, teardown_req)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_twt_tx_ops, pause_req)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_twt_tx_ops, resume_req)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_twt_tx_ops, nudge_req)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_lmac_if_twt_tx_ops, set_ac_param)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_lmac_if_twt_tx_ops, unavailability_mode)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_lmac_if_twt_tx_ops, register_events)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_lmac_if_twt_tx_ops, deregister_events)];

// kernel-abi | clang sizeof=2192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_tx_ops {
    _pad_0: [u8; 256],
    pub cp_stats_tx_ops: wlan_lmac_if_cp_stats_tx_ops, // offset=256
    pub dcs_tx_ops: wlan_target_if_dcs_tx_ops, // offset=344
    _pad_1: [u8; 1488],
    pub coex_ops: wlan_lmac_if_coex_tx_ops, // offset=1872
    pub dbam_tx_ops: wlan_lmac_if_dbam_tx_ops, // offset=1896
    _pad_2: [u8; 96],
    pub twt_tx_ops: wlan_lmac_if_twt_tx_ops, // offset=2016
    pub spatial_reuse_tx_ops: wlan_lmac_if_spatial_reuse_tx_ops, // offset=2104
    pub coap_ops: wlan_lmac_if_coap_tx_ops, // offset=2136
}
unsafe impl Sync for wlan_lmac_if_tx_ops {}
const _: [(); 2192] = [(); core::mem::size_of::<wlan_lmac_if_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_tx_ops>()];
const _: [(); 256] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, cp_stats_tx_ops)];
const _: [(); 344] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, dcs_tx_ops)];
const _: [(); 1872] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, coex_ops)];
const _: [(); 1896] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, dbam_tx_ops)];
const _: [(); 2016] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, twt_tx_ops)];
const _: [(); 2104] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, spatial_reuse_tx_ops)];
const _: [(); 2136] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, coap_ops)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlan_mlo_link_switch_req {
    _pad_0: [u8; 3],
    pub peer_mld_addr: qdf_mac_addr, // offset=3
    _pad_1: [u8; 31],
}
unsafe impl Sync for wlan_mlo_link_switch_req {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_mlo_link_switch_req>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlo_link_switch_req>()];
const _: [(); 3] = [(); core::mem::offset_of!(wlan_mlo_link_switch_req, peer_mld_addr)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_nan_rx_ops {
    pub nan_discovery_event_rx: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>, // offset=0
    pub nan_datapath_event_rx: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>, // offset=8
}
unsafe impl Sync for wlan_nan_rx_ops {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_nan_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_nan_rx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_nan_rx_ops, nan_discovery_event_rx)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_nan_rx_ops, nan_datapath_event_rx)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_nan_tx_ops {
    pub nan_discovery_req_tx: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> u32>, // offset=0
    pub nan_datapath_req_tx: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> u32>, // offset=8
}
unsafe impl Sync for wlan_nan_tx_ops {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_nan_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_nan_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_nan_tx_ops, nan_discovery_req_tx)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_nan_tx_ops, nan_datapath_req_tx)];

// kernel-abi | clang sizeof=1360 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_pdev {
    _pad_0: [u8; 40],
    pub pdev_objmgr: wlan_objmgr_pdev_objmgr, // offset=40
    _pad_1: [u8; 784],
}
unsafe impl Sync for wlan_objmgr_pdev {}
const _: [(); 1360] = [(); core::mem::size_of::<wlan_objmgr_pdev>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_pdev>()];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_objmgr_pdev, pdev_objmgr)];

// kernel-abi | clang sizeof=536 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_pdev_objmgr {
    pub wlan_pdev_id: u8, // offset=0
    _pad_0: [u8; 7],
    pub wlan_vdev_list: qdf_list_s, // offset=8
    _pad_1: [u8; 8],
    pub wlan_psoc: *mut wlan_objmgr_psoc, // offset=40
    _pad_2: [u8; 488],
}
unsafe impl Sync for wlan_objmgr_pdev_objmgr {}
const _: [(); 536] = [(); core::mem::size_of::<wlan_objmgr_pdev_objmgr>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_pdev_objmgr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, wlan_pdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, wlan_vdev_list)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, wlan_psoc)];

// kernel-abi | clang sizeof=808 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_peer {
    _pad_0: [u8; 16],
    pub vdev_peer: list_head, // offset=16
    _pad_1: [u8; 16],
    pub macaddr: [u8; 6], // offset=48
    _pad_2: [u8; 42],
    pub peer_objmgr: wlan_objmgr_peer_objmgr, // offset=96
    _pad_3: [u8; 696],
}
unsafe impl Sync for wlan_objmgr_peer {}
const _: [(); 808] = [(); core::mem::size_of::<wlan_objmgr_peer>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_peer>()];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_objmgr_peer, vdev_peer)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_objmgr_peer, macaddr)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_objmgr_peer, peer_objmgr)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_peer_objmgr {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for wlan_objmgr_peer_objmgr {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_objmgr_peer_objmgr>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_peer_objmgr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_peer_objmgr, vdev)];

// kernel-abi | clang sizeof=2840 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_psoc {
    _pad_0: [u8; 48],
    pub soc_objmgr: wlan_objmgr_psoc_objmgr, // offset=48
    _pad_1: [u8; 712],
}
unsafe impl Sync for wlan_objmgr_psoc {}
const _: [(); 2840] = [(); core::mem::size_of::<wlan_objmgr_psoc>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_psoc>()];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_objmgr_psoc, soc_objmgr)];

// kernel-abi | clang sizeof=2080 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_psoc_objmgr {
    _pad_0: [u8; 24],
    pub wlan_vdev_list: [*mut wlan_objmgr_vdev; 6], // offset=24
    _pad_1: [u8; 2008],
}
unsafe impl Sync for wlan_objmgr_psoc_objmgr {}
const _: [(); 2080] = [(); core::mem::size_of::<wlan_objmgr_psoc_objmgr>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_psoc_objmgr>()];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, wlan_vdev_list)];

// kernel-abi | clang sizeof=1400 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_vdev {
    _pad_0: [u8; 16],
    pub vdev_mlme: wlan_objmgr_vdev_mlme, // offset=16
    pub vdev_objmgr: wlan_objmgr_vdev_objmgr, // offset=144
    _pad_1: [u8; 688],
    pub twt_work: __qdf_work_t, // offset=1344
    _pad_2: [u8; 8],
}
unsafe impl Sync for wlan_objmgr_vdev {}
const _: [(); 1400] = [(); core::mem::size_of::<wlan_objmgr_vdev>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_vdev>()];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_objmgr_vdev, vdev_mlme)];
const _: [(); 144] = [(); core::mem::offset_of!(wlan_objmgr_vdev, vdev_objmgr)];
const _: [(); 1344] = [(); core::mem::offset_of!(wlan_objmgr_vdev, twt_work)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_vdev_mlme {
    pub vdev_opmode: u32, // offset=0
    pub mlme_state: u32, // offset=4
    _pad_0: [u8; 16],
    pub des_chan: *mut wlan_channel, // offset=24
    _pad_1: [u8; 96],
}
unsafe impl Sync for wlan_objmgr_vdev_mlme {}
const _: [(); 128] = [(); core::mem::size_of::<wlan_objmgr_vdev_mlme>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_vdev_mlme>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_vdev_mlme, vdev_opmode)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_objmgr_vdev_mlme, mlme_state)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_objmgr_vdev_mlme, des_chan)];

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_vdev_objmgr {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 23],
    pub wlan_peer_list: qdf_list_s, // offset=24
    _pad_1: [u8; 464],
}
unsafe impl Sync for wlan_objmgr_vdev_objmgr {}
const _: [(); 512] = [(); core::mem::size_of::<wlan_objmgr_vdev_objmgr>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_vdev_objmgr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_vdev_objmgr, vdev_id)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_objmgr_vdev_objmgr, wlan_peer_list)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_qmi_psoc_callbacks {
    pub qmi_wfds_init: Option<unsafe extern "C" fn() -> u32>, // offset=0
    pub qmi_wfds_deinit: Option<unsafe extern "C" fn()>, // offset=8
    pub qmi_wfds_send_config_msg: Option<unsafe extern "C" fn(*mut wlan_qmi_wfds_config_req_msg) -> u32>, // offset=16
    pub qmi_wfds_send_req_mem_msg: Option<unsafe extern "C" fn(*mut wlan_qmi_wfds_mem_req_msg) -> u32>, // offset=24
    pub qmi_wfds_send_ipcc_map_n_cfg_msg: Option<unsafe extern "C" fn(*mut wlan_qmi_wfds_ipcc_map_n_cfg_req_msg) -> u32>, // offset=32
    pub qmi_wfds_send_misc_req_msg: Option<unsafe extern "C" fn(bool) -> u32>, // offset=40
}
unsafe impl Sync for wlan_qmi_psoc_callbacks {}
const _: [(); 48] = [(); core::mem::size_of::<wlan_qmi_psoc_callbacks>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_qmi_psoc_callbacks>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_qmi_psoc_callbacks, qmi_wfds_init)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_qmi_psoc_callbacks, qmi_wfds_deinit)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_qmi_psoc_callbacks, qmi_wfds_send_config_msg)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_qmi_psoc_callbacks, qmi_wfds_send_req_mem_msg)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_qmi_psoc_callbacks, qmi_wfds_send_ipcc_map_n_cfg_msg)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_qmi_psoc_callbacks, qmi_wfds_send_misc_req_msg)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_qmi_psoc_context {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub qmi_cbs: wlan_qmi_psoc_callbacks, // offset=8
}
unsafe impl Sync for wlan_qmi_psoc_context {}
const _: [(); 56] = [(); core::mem::size_of::<wlan_qmi_psoc_context>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_qmi_psoc_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_qmi_psoc_context, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_qmi_psoc_context, qmi_cbs)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_qmi_wfds_ce_info {
    pub ce_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub ce_dir: u32, // offset=4
    pub srng_info: wlan_qmi_wfds_srng_info, // offset=8
}
unsafe impl Sync for wlan_qmi_wfds_ce_info {}
const _: [(); 48] = [(); core::mem::size_of::<wlan_qmi_wfds_ce_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_qmi_wfds_ce_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_qmi_wfds_ce_info, ce_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_qmi_wfds_ce_info, ce_dir)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_qmi_wfds_ce_info, srng_info)];

// kernel-abi | clang sizeof=336 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_qmi_wfds_config_req_msg {
    pub ce_info_len: u32, // offset=0
    _pad_0: [u8; 4],
    pub ce_info: [wlan_qmi_wfds_ce_info; 3], // offset=8
    pub rx_refill_ring: wlan_qmi_wfds_srng_info, // offset=152
    pub shadow_rdptr_mem_paddr: u64, // offset=192
    pub shadow_rdptr_mem_size: u64, // offset=200
    pub shadow_wrptr_mem_paddr: u64, // offset=208
    pub shadow_wrptr_mem_size: u64, // offset=216
    pub rx_pkt_tlv_len: u32, // offset=224
    pub rx_rbm: u32, // offset=228
    pub pcie_bar_pa: u64, // offset=232
    pub pci_slot: u32, // offset=240
    pub lpass_ep_id: u32, // offset=244
    pub apss_shared_wrmem_paddr_valid: u8, // offset=248
    _pad_1: [u8; 7],
    pub apss_shared_wrmem_paddr: u64, // offset=256
    pub apss_shared_wrmem_size_valid: u8, // offset=264
    _pad_2: [u8; 3],
    pub apss_shared_wrmem_size: u32, // offset=268
    pub fw_shared_rdmem_paddr_valid: u8, // offset=272
    _pad_3: [u8; 7],
    pub fw_shared_rdmem_paddr: u64, // offset=280
    pub fw_shared_rdmem_size_valid: u8, // offset=288
    _pad_4: [u8; 3],
    pub fw_shared_rdmem_size: u32, // offset=292
    pub fw_shared_wrmem_paddr_valid: u8, // offset=296
    _pad_5: [u8; 7],
    pub fw_shared_wrmem_paddr: u64, // offset=304
    pub fw_shared_wrmem_size_valid: u8, // offset=312
    _pad_6: [u8; 3],
    pub fw_shared_wrmem_size: u32, // offset=316
    pub target_type_valid: u8, // offset=320
    _pad_7: [u8; 3],
    pub target_type: u32, // offset=324
    pub wfds_lpass_sid_valid: u8, // offset=328
    _pad_8: [u8; 3],
    pub wfds_lpass_sid: u32, // offset=332
}
unsafe impl Sync for wlan_qmi_wfds_config_req_msg {}
const _: [(); 336] = [(); core::mem::size_of::<wlan_qmi_wfds_config_req_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_qmi_wfds_config_req_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, ce_info_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, ce_info)];
const _: [(); 152] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, rx_refill_ring)];
const _: [(); 192] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, shadow_rdptr_mem_paddr)];
const _: [(); 200] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, shadow_rdptr_mem_size)];
const _: [(); 208] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, shadow_wrptr_mem_paddr)];
const _: [(); 216] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, shadow_wrptr_mem_size)];
const _: [(); 224] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, rx_pkt_tlv_len)];
const _: [(); 228] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, rx_rbm)];
const _: [(); 232] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, pcie_bar_pa)];
const _: [(); 240] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, pci_slot)];
const _: [(); 244] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, lpass_ep_id)];
const _: [(); 248] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, apss_shared_wrmem_paddr_valid)];
const _: [(); 256] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, apss_shared_wrmem_paddr)];
const _: [(); 264] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, apss_shared_wrmem_size_valid)];
const _: [(); 268] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, apss_shared_wrmem_size)];
const _: [(); 272] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, fw_shared_rdmem_paddr_valid)];
const _: [(); 280] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, fw_shared_rdmem_paddr)];
const _: [(); 288] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, fw_shared_rdmem_size_valid)];
const _: [(); 292] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, fw_shared_rdmem_size)];
const _: [(); 296] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, fw_shared_wrmem_paddr_valid)];
const _: [(); 304] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, fw_shared_wrmem_paddr)];
const _: [(); 312] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, fw_shared_wrmem_size_valid)];
const _: [(); 316] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, fw_shared_wrmem_size)];
const _: [(); 320] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, target_type_valid)];
const _: [(); 324] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, target_type)];
const _: [(); 328] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, wfds_lpass_sid_valid)];
const _: [(); 332] = [(); core::mem::offset_of!(wlan_qmi_wfds_config_req_msg, wfds_lpass_sid)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_qmi_wfds_ipcc_info {
    pub ce_id: u8, // offset=0
    _pad_0: [u8; 7],
    pub ipcc_trig_addr: u64, // offset=8
    pub ipcc_trig_data: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for wlan_qmi_wfds_ipcc_info {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_qmi_wfds_ipcc_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_qmi_wfds_ipcc_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_qmi_wfds_ipcc_info, ce_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_qmi_wfds_ipcc_info, ipcc_trig_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_qmi_wfds_ipcc_info, ipcc_trig_data)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_qmi_wfds_ipcc_map_n_cfg_ind_msg {
    pub ipcc_ce_info_len: u32, // offset=0
    _pad_0: [u8; 4],
    pub ipcc_ce_info: [wlan_qmi_wfds_ipcc_info; 3], // offset=8
}
unsafe impl Sync for wlan_qmi_wfds_ipcc_map_n_cfg_ind_msg {}
const _: [(); 80] = [(); core::mem::size_of::<wlan_qmi_wfds_ipcc_map_n_cfg_ind_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_qmi_wfds_ipcc_map_n_cfg_ind_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_qmi_wfds_ipcc_map_n_cfg_ind_msg, ipcc_ce_info_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_qmi_wfds_ipcc_map_n_cfg_ind_msg, ipcc_ce_info)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_qmi_wfds_ipcc_map_n_cfg_req_msg {
    pub status: u32, // offset=0
}
unsafe impl Sync for wlan_qmi_wfds_ipcc_map_n_cfg_req_msg {}
const _: [(); 4] = [(); core::mem::size_of::<wlan_qmi_wfds_ipcc_map_n_cfg_req_msg>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_qmi_wfds_ipcc_map_n_cfg_req_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_qmi_wfds_ipcc_map_n_cfg_req_msg, status)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_qmi_wfds_mem_arena_info {
    pub entry_size: u16, // offset=0
    pub num_entries: u16, // offset=2
}
unsafe impl Sync for wlan_qmi_wfds_mem_arena_info {}
const _: [(); 4] = [(); core::mem::size_of::<wlan_qmi_wfds_mem_arena_info>()];
const _: [(); 2] = [(); core::mem::align_of::<wlan_qmi_wfds_mem_arena_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_qmi_wfds_mem_arena_info, entry_size)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_qmi_wfds_mem_arena_info, num_entries)];

// kernel-abi | clang sizeof=2048 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_qmi_wfds_mem_arena_page_info {
    pub num_entries_per_page: u16, // offset=0
    _pad_0: [u8; 2],
    pub page_dma_addr_len: u32, // offset=4
    pub page_dma_addr: [u64; 255], // offset=8
}
unsafe impl Sync for wlan_qmi_wfds_mem_arena_page_info {}
const _: [(); 2048] = [(); core::mem::size_of::<wlan_qmi_wfds_mem_arena_page_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_qmi_wfds_mem_arena_page_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_qmi_wfds_mem_arena_page_info, num_entries_per_page)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_qmi_wfds_mem_arena_page_info, page_dma_addr_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_qmi_wfds_mem_arena_page_info, page_dma_addr)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_qmi_wfds_mem_ind_msg {
    pub mem_arena_info_len: u32, // offset=0
    pub mem_arena_info: [wlan_qmi_wfds_mem_arena_info; 8], // offset=4
}
unsafe impl Sync for wlan_qmi_wfds_mem_ind_msg {}
const _: [(); 36] = [(); core::mem::size_of::<wlan_qmi_wfds_mem_ind_msg>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_qmi_wfds_mem_ind_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_qmi_wfds_mem_ind_msg, mem_arena_info_len)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_qmi_wfds_mem_ind_msg, mem_arena_info)];

// kernel-abi | clang sizeof=16392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_qmi_wfds_mem_req_msg {
    pub mem_arena_page_info_len: u32, // offset=0
    _pad_0: [u8; 4],
    pub mem_arena_page_info: [wlan_qmi_wfds_mem_arena_page_info; 8], // offset=8
}
unsafe impl Sync for wlan_qmi_wfds_mem_req_msg {}
const _: [(); 16392] = [(); core::mem::size_of::<wlan_qmi_wfds_mem_req_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_qmi_wfds_mem_req_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_qmi_wfds_mem_req_msg, mem_arena_page_info_len)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_qmi_wfds_mem_req_msg, mem_arena_page_info)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_qmi_wfds_srng_info {
    pub ring_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub dir: u32, // offset=4
    pub num_entries: u32, // offset=8
    pub entry_size: u32, // offset=12
    pub ring_base_paddr: u64, // offset=16
    pub hp_paddr: u64, // offset=24
    pub tp_paddr: u64, // offset=32
}
unsafe impl Sync for wlan_qmi_wfds_srng_info {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_qmi_wfds_srng_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_qmi_wfds_srng_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_qmi_wfds_srng_info, ring_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_qmi_wfds_srng_info, dir)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_qmi_wfds_srng_info, num_entries)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_qmi_wfds_srng_info, entry_size)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_qmi_wfds_srng_info, ring_base_paddr)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_qmi_wfds_srng_info, hp_paddr)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_qmi_wfds_srng_info, tp_paddr)];

// kernel-abi | clang sizeof=30 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_rps_data {
    pub ifname: [u8; 16], // offset=0
    pub num_queues: u16, // offset=16
    pub cpu_map_list: [u16; 6], // offset=18
}
unsafe impl Sync for wlan_rps_data {}
const _: [(); 30] = [(); core::mem::size_of::<wlan_rps_data>()];
const _: [(); 2] = [(); core::mem::align_of::<wlan_rps_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_rps_data, ifname)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_rps_data, num_queues)];
const _: [(); 18] = [(); core::mem::offset_of!(wlan_rps_data, cpu_map_list)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_rx_tp_data {
    pub level: u32, // offset=0
    pub rx_tp_flags: u16, // offset=4
    _pad_0: [u8; 2],
}
unsafe impl Sync for wlan_rx_tp_data {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_rx_tp_data>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_rx_tp_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_rx_tp_data, level)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_rx_tp_data, rx_tp_flags)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_serialization_command {
    pub cmd_type: u32, // offset=0
    pub cmd_id: u32, // offset=4
    pub cmd_cb: Option<unsafe extern "C" fn(*mut wlan_serialization_command, u32) -> u32>, // offset=8
    pub source: u32, // offset=16
    _pad_0: [u8; 4],
    pub cmd_timeout_duration: u32, // offset=24
    _pad_1: [u8; 4],
    pub vdev: *mut wlan_objmgr_vdev, // offset=32
    pub umac_cmd: *mut core::ffi::c_void, // offset=40
}
unsafe impl Sync for wlan_serialization_command {}
impl wlan_serialization_command {
    #[inline(always)]
    pub const unsafe fn __bf_get_is_blocking(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(20);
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
    pub const unsafe fn __bf_set_is_blocking(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(20);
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
    pub const unsafe fn __bf_get_is_high_priority(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(20);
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
    pub const unsafe fn __bf_set_is_high_priority(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(20);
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
const _: [(); 48] = [(); core::mem::size_of::<wlan_serialization_command>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_serialization_command>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_serialization_command, cmd_type)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_serialization_command, cmd_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_serialization_command, cmd_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_serialization_command, source)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_serialization_command, cmd_timeout_duration)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_serialization_command, vdev)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_serialization_command, umac_cmd)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_serialization_queued_cmd_info {
    pub requestor: u32, // offset=0
    pub cmd_type: u32, // offset=4
    pub cmd_id: u32, // offset=8
    pub req_type: u32, // offset=12
    pub vdev: *mut wlan_objmgr_vdev, // offset=16
    pub queue_type: u8, // offset=24
    _pad_0: [u8; 7],
}
unsafe impl Sync for wlan_serialization_queued_cmd_info {}
const _: [(); 32] = [(); core::mem::size_of::<wlan_serialization_queued_cmd_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_serialization_queued_cmd_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_serialization_queued_cmd_info, requestor)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_serialization_queued_cmd_info, cmd_type)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_serialization_queued_cmd_info, cmd_id)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_serialization_queued_cmd_info, req_type)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_serialization_queued_cmd_info, vdev)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_serialization_queued_cmd_info, queue_type)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_target_if_dcs_rx_ops {
    pub process_dcs_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_host_dcs_event) -> u32>, // offset=0
}
unsafe impl Sync for wlan_target_if_dcs_rx_ops {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_target_if_dcs_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_target_if_dcs_rx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_target_if_dcs_rx_ops, process_dcs_event)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_target_if_dcs_tx_ops {
    pub dcs_attach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=0
    pub dcs_detach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=8
    pub dcs_cmd_send: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, bool, u32) -> u32>, // offset=16
    pub dcs_cmd_send_for_vdev: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, u32) -> u32>, // offset=24
    pub dcs_vdev_support: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> bool>, // offset=32
}
unsafe impl Sync for wlan_target_if_dcs_tx_ops {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_target_if_dcs_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_target_if_dcs_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_target_if_dcs_tx_ops, dcs_attach)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_target_if_dcs_tx_ops, dcs_detach)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_target_if_dcs_tx_ops, dcs_cmd_send)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_target_if_dcs_tx_ops, dcs_cmd_send_for_vdev)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_target_if_dcs_tx_ops, dcs_vdev_support)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union wlan_tp_data {
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for wlan_tp_data {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_tp_data>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_tp_data>()];

// kernel-abi | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_twt_features {
    pub enable_twt: bool, // offset=0
    pub enable_twt_requester: bool, // offset=1
    pub enable_twt_broadcast: bool, // offset=2
    pub enable_twt_flexible: bool, // offset=3
}
unsafe impl Sync for wlan_twt_features {}
const _: [(); 4] = [(); core::mem::size_of::<wlan_twt_features>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_twt_features>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_twt_features, enable_twt)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_twt_features, enable_twt_requester)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_twt_features, enable_twt_broadcast)];
const _: [(); 3] = [(); core::mem::offset_of!(wlan_twt_features, enable_twt_flexible)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_tx_tp_data {
    pub level: u32, // offset=0
    pub tcp_limit_output: bool, // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for wlan_tx_tp_data {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_tx_tp_data>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_tx_tp_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_tx_tp_data, level)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_tx_tp_data, tcp_limit_output)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct wmi_bcn_his_info {
    _pad_0: [u8; 8],
}
unsafe impl Sync for wmi_bcn_his_info {}
const _: [(); 8] = [(); core::mem::size_of::<wmi_bcn_his_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_bcn_his_info>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_coap_tuple {
    _pad_0: [u8; 8],
    pub tsf: u64, // offset=8
    _pad_1: [u8; 4],
    pub src_ip: WMI_IP_ADDR, // offset=20
    pub payload_len: u32, // offset=36
}
unsafe impl Sync for wmi_coap_tuple {}
const _: [(); 40] = [(); core::mem::size_of::<wmi_coap_tuple>()];
const _: [(); 8] = [(); core::mem::align_of::<wmi_coap_tuple>()];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_coap_tuple, tsf)];
const _: [(); 20] = [(); core::mem::offset_of!(wmi_coap_tuple, src_ip)];
const _: [(); 36] = [(); core::mem::offset_of!(wmi_coap_tuple, payload_len)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_congestion_stats {
    pub vdev_id: u32, // offset=0
    pub congestion: u32, // offset=4
}
unsafe impl Sync for wmi_host_congestion_stats {}
const _: [(); 8] = [(); core::mem::size_of::<wmi_host_congestion_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_congestion_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_congestion_stats, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_host_congestion_stats, congestion)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_mac_addr {
    pub mac_addr31to0: u32, // offset=0
    pub mac_addr47to32: u32, // offset=4
}
unsafe impl Sync for wmi_host_mac_addr {}
const _: [(); 8] = [(); core::mem::size_of::<wmi_host_mac_addr>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_mac_addr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_mac_addr, mac_addr31to0)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_host_mac_addr, mac_addr47to32)];

// kernel-abi | clang sizeof=120 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_pdev_ext_stats {
    _pad_0: [u8; 104],
    pub my_rx_count: u32, // offset=104
    pub rx_matched_11ax_msdu_cnt: u32, // offset=108
    pub rx_other_11ax_msdu_cnt: u32, // offset=112
    pub pdev_id: u32, // offset=116
}
unsafe impl Sync for wmi_host_pdev_ext_stats {}
const _: [(); 120] = [(); core::mem::size_of::<wmi_host_pdev_ext_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_pdev_ext_stats>()];
const _: [(); 104] = [(); core::mem::offset_of!(wmi_host_pdev_ext_stats, my_rx_count)];
const _: [(); 108] = [(); core::mem::offset_of!(wmi_host_pdev_ext_stats, rx_matched_11ax_msdu_cnt)];
const _: [(); 112] = [(); core::mem::offset_of!(wmi_host_pdev_ext_stats, rx_other_11ax_msdu_cnt)];
const _: [(); 116] = [(); core::mem::offset_of!(wmi_host_pdev_ext_stats, pdev_id)];

// kernel-abi | clang sizeof=280 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_pdev_stats {
    pub chan_nf: i32, // offset=0
    pub tx_frame_count: u32, // offset=4
    _pad_0: [u8; 4],
    pub rx_clear_count: u32, // offset=12
    pub cycle_count: u32, // offset=16
    _pad_1: [u8; 4],
    pub chan_tx_pwr: u32, // offset=24
    _pad_2: [u8; 248],
    pub pdev_id: u32, // offset=276
}
unsafe impl Sync for wmi_host_pdev_stats {}
const _: [(); 280] = [(); core::mem::size_of::<wmi_host_pdev_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_pdev_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_pdev_stats, chan_nf)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_host_pdev_stats, tx_frame_count)];
const _: [(); 12] = [(); core::mem::offset_of!(wmi_host_pdev_stats, rx_clear_count)];
const _: [(); 16] = [(); core::mem::offset_of!(wmi_host_pdev_stats, cycle_count)];
const _: [(); 24] = [(); core::mem::offset_of!(wmi_host_pdev_stats, chan_tx_pwr)];
const _: [(); 276] = [(); core::mem::offset_of!(wmi_host_pdev_stats, pdev_id)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_peer_adv_stats {
    pub peer_macaddr: [u8; 6], // offset=0
    _pad_0: [u8; 2],
    pub fcs_count: u32, // offset=8
    pub rx_count: u32, // offset=12
    pub rx_bytes: u64, // offset=16
}
unsafe impl Sync for wmi_host_peer_adv_stats {}
const _: [(); 24] = [(); core::mem::size_of::<wmi_host_peer_adv_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<wmi_host_peer_adv_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_peer_adv_stats, peer_macaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_host_peer_adv_stats, fcs_count)];
const _: [(); 12] = [(); core::mem::offset_of!(wmi_host_peer_adv_stats, rx_count)];
const _: [(); 16] = [(); core::mem::offset_of!(wmi_host_peer_adv_stats, rx_bytes)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_peer_extd_stats {
    pub peer_macaddr: wmi_host_mac_addr, // offset=0
    _pad_0: [u8; 40],
    pub rx_mc_bc_cnt: u32, // offset=48
    _pad_1: [u8; 4],
}
unsafe impl Sync for wmi_host_peer_extd_stats {}
const _: [(); 56] = [(); core::mem::size_of::<wmi_host_peer_extd_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_peer_extd_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_peer_extd_stats, peer_macaddr)];
const _: [(); 48] = [(); core::mem::offset_of!(wmi_host_peer_extd_stats, rx_mc_bc_cnt)];

// kernel-abi | clang sizeof=84 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_peer_stats {
    pub peer_macaddr: wmi_host_mac_addr, // offset=0
    pub peer_rssi: i8, // offset=8
    _pad_0: [u8; 7],
    pub peer_tx_rate: u32, // offset=16
    pub peer_rx_rate: u32, // offset=20
    _pad_1: [u8; 60],
}
unsafe impl Sync for wmi_host_peer_stats {}
const _: [(); 84] = [(); core::mem::size_of::<wmi_host_peer_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_peer_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_peer_stats, peer_macaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_host_peer_stats, peer_rssi)];
const _: [(); 16] = [(); core::mem::offset_of!(wmi_host_peer_stats, peer_tx_rate)];
const _: [(); 20] = [(); core::mem::offset_of!(wmi_host_peer_stats, peer_rx_rate)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_peer_stats_info {
    pub peer_macaddr: qdf_mac_addr, // offset=0
    _pad_0: [u8; 2],
    pub tx_bytes: u64, // offset=8
    pub tx_packets: u32, // offset=16
    _pad_1: [u8; 4],
    pub rx_bytes: u64, // offset=24
    pub rx_packets: u32, // offset=32
    pub tx_retries: u32, // offset=36
    pub tx_failed: u32, // offset=40
    pub last_tx_rate_code: u32, // offset=44
    pub last_rx_rate_code: u32, // offset=48
    pub last_tx_bitrate_kbps: u32, // offset=52
    pub last_rx_bitrate_kbps: u32, // offset=56
    pub peer_rssi: i32, // offset=60
    pub tx_succeed: u32, // offset=64
    pub peer_rssi_per_chain: [i32; 8], // offset=68
    pub num_tx_rate_counts: u32, // offset=100
    pub num_rx_rate_counts: u32, // offset=104
    _pad_2: [u8; 4],
    pub tx_pkt_per_mcs: *mut u32, // offset=112
    pub rx_pkt_per_mcs: *mut u32, // offset=120
}
unsafe impl Sync for wmi_host_peer_stats_info {}
const _: [(); 128] = [(); core::mem::size_of::<wmi_host_peer_stats_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wmi_host_peer_stats_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, peer_macaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, tx_bytes)];
const _: [(); 16] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, tx_packets)];
const _: [(); 24] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, rx_bytes)];
const _: [(); 32] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, rx_packets)];
const _: [(); 36] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, tx_retries)];
const _: [(); 40] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, tx_failed)];
const _: [(); 44] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, last_tx_rate_code)];
const _: [(); 48] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, last_rx_rate_code)];
const _: [(); 52] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, last_tx_bitrate_kbps)];
const _: [(); 56] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, last_rx_bitrate_kbps)];
const _: [(); 60] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, peer_rssi)];
const _: [(); 64] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, tx_succeed)];
const _: [(); 68] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, peer_rssi_per_chain)];
const _: [(); 100] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, num_tx_rate_counts)];
const _: [(); 104] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, num_rx_rate_counts)];
const _: [(); 112] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, tx_pkt_per_mcs)];
const _: [(); 120] = [(); core::mem::offset_of!(wmi_host_peer_stats_info, rx_pkt_per_mcs)];

// kernel-abi | clang sizeof=76 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_per_chain_rssi_stats {
    pub vdev_id: u32, // offset=0
    pub rssi_avg_beacon: [i32; 8], // offset=4
    pub rssi_avg_data: [i32; 8], // offset=36
    _pad_0: [u8; 8],
}
unsafe impl Sync for wmi_host_per_chain_rssi_stats {}
const _: [(); 76] = [(); core::mem::size_of::<wmi_host_per_chain_rssi_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_per_chain_rssi_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_per_chain_rssi_stats, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_host_per_chain_rssi_stats, rssi_avg_beacon)];
const _: [(); 36] = [(); core::mem::offset_of!(wmi_host_per_chain_rssi_stats, rssi_avg_data)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_pmf_bcn_protect_stats {
    pub igtk_mic_fail_cnt: u32, // offset=0
    pub igtk_replay_cnt: u32, // offset=4
    pub bcn_mic_fail_cnt: u32, // offset=8
    pub bcn_replay_cnt: u32, // offset=12
}
unsafe impl Sync for wmi_host_pmf_bcn_protect_stats {}
const _: [(); 16] = [(); core::mem::size_of::<wmi_host_pmf_bcn_protect_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_pmf_bcn_protect_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_pmf_bcn_protect_stats, igtk_mic_fail_cnt)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_host_pmf_bcn_protect_stats, igtk_replay_cnt)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_host_pmf_bcn_protect_stats, bcn_mic_fail_cnt)];
const _: [(); 12] = [(); core::mem::offset_of!(wmi_host_pmf_bcn_protect_stats, bcn_replay_cnt)];

// kernel-abi | clang sizeof=84 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_recv_bcn_stats {
    pub vdev_id: u32, // offset=0
    pub bcn_history: [wmi_bcn_his_info; 10], // offset=4
}
unsafe impl Sync for wmi_host_recv_bcn_stats {}
const _: [(); 84] = [(); core::mem::size_of::<wmi_host_recv_bcn_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_recv_bcn_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_recv_bcn_stats, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_host_recv_bcn_stats, bcn_history)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_snr_info {
    pub bcn_snr: i32, // offset=0
    pub dat_snr: i32, // offset=4
}
unsafe impl Sync for wmi_host_snr_info {}
const _: [(); 8] = [(); core::mem::size_of::<wmi_host_snr_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_snr_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_snr_info, bcn_snr)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_host_snr_info, dat_snr)];

// kernel-abi | clang sizeof=72 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_stats_event {
    pub stats_id: u32, // offset=0
    pub num_pdev_stats: u32, // offset=4
    pub num_pdev_ext_stats: u32, // offset=8
    pub num_vdev_stats: u32, // offset=12
    pub num_peer_stats: u32, // offset=16
    pub num_peer_extd_stats: u32, // offset=20
    pub num_bcnflt_stats: u32, // offset=24
    pub num_chan_stats: u32, // offset=28
    _pad_0: [u8; 4],
    pub num_bcn_stats: u32, // offset=36
    pub num_rssi_stats: u32, // offset=40
    pub num_peer_adv_stats: u32, // offset=44
    pub num_mib_stats: u32, // offset=48
    pub num_mib_extd_stats: u32, // offset=52
    pub num_peer_stats_info_ext: u32, // offset=56
    pub num_vdev_extd_stats: u32, // offset=60
    pub num_recv_bcn_stats: u32, // offset=64
    pub last_event: u32, // offset=68
}
unsafe impl Sync for wmi_host_stats_event {}
const _: [(); 72] = [(); core::mem::size_of::<wmi_host_stats_event>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_stats_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_stats_event, stats_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_host_stats_event, num_pdev_stats)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_host_stats_event, num_pdev_ext_stats)];
const _: [(); 12] = [(); core::mem::offset_of!(wmi_host_stats_event, num_vdev_stats)];
const _: [(); 16] = [(); core::mem::offset_of!(wmi_host_stats_event, num_peer_stats)];
const _: [(); 20] = [(); core::mem::offset_of!(wmi_host_stats_event, num_peer_extd_stats)];
const _: [(); 24] = [(); core::mem::offset_of!(wmi_host_stats_event, num_bcnflt_stats)];
const _: [(); 28] = [(); core::mem::offset_of!(wmi_host_stats_event, num_chan_stats)];
const _: [(); 36] = [(); core::mem::offset_of!(wmi_host_stats_event, num_bcn_stats)];
const _: [(); 40] = [(); core::mem::offset_of!(wmi_host_stats_event, num_rssi_stats)];
const _: [(); 44] = [(); core::mem::offset_of!(wmi_host_stats_event, num_peer_adv_stats)];
const _: [(); 48] = [(); core::mem::offset_of!(wmi_host_stats_event, num_mib_stats)];
const _: [(); 52] = [(); core::mem::offset_of!(wmi_host_stats_event, num_mib_extd_stats)];
const _: [(); 56] = [(); core::mem::offset_of!(wmi_host_stats_event, num_peer_stats_info_ext)];
const _: [(); 60] = [(); core::mem::offset_of!(wmi_host_stats_event, num_vdev_extd_stats)];
const _: [(); 64] = [(); core::mem::offset_of!(wmi_host_stats_event, num_recv_bcn_stats)];
const _: [(); 68] = [(); core::mem::offset_of!(wmi_host_stats_event, last_event)];

// kernel-abi | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_twt_session_stats_info {
    pub vdev_id: u32, // offset=0
    pub peer_mac: [u8; 6], // offset=4
    _pad_0: [u8; 2],
    pub event_type: u32, // offset=12
    _pad_1: [u8; 4],
    pub dialog_id: u32, // offset=20
    _pad_2: [u8; 28],
}
unsafe impl Sync for wmi_host_twt_session_stats_info {}
const _: [(); 52] = [(); core::mem::size_of::<wmi_host_twt_session_stats_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_twt_session_stats_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_twt_session_stats_info, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_host_twt_session_stats_info, peer_mac)];
const _: [(); 12] = [(); core::mem::offset_of!(wmi_host_twt_session_stats_info, event_type)];
const _: [(); 20] = [(); core::mem::offset_of!(wmi_host_twt_session_stats_info, dialog_id)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_vdev_prb_fils_stats {
    pub vdev_id: u32, // offset=0
    _pad_0: [u8; 16],
    pub is_mlo_vdev_active: bool, // offset=20
    _pad_1: [u8; 3],
    pub vdev_tx_power: u32, // offset=24
}
unsafe impl Sync for wmi_host_vdev_prb_fils_stats {}
const _: [(); 28] = [(); core::mem::size_of::<wmi_host_vdev_prb_fils_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_vdev_prb_fils_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_vdev_prb_fils_stats, vdev_id)];
const _: [(); 20] = [(); core::mem::offset_of!(wmi_host_vdev_prb_fils_stats, is_mlo_vdev_active)];
const _: [(); 24] = [(); core::mem::offset_of!(wmi_host_vdev_prb_fils_stats, vdev_tx_power)];

// kernel-abi | clang sizeof=164 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_vdev_stats {
    pub vdev_id: u32, // offset=0
    pub vdev_snr: wmi_host_snr_info, // offset=4
    pub tx_frm_cnt: [u32; 4], // offset=12
    pub rx_frm_cnt: u32, // offset=28
    pub multiple_retry_cnt: [u32; 4], // offset=32
    pub fail_cnt: [u32; 4], // offset=48
    pub rts_fail_cnt: u32, // offset=64
    pub rts_succ_cnt: u32, // offset=68
    pub rx_err_cnt: u32, // offset=72
    pub rx_discard_cnt: u32, // offset=76
    pub ack_fail_cnt: u32, // offset=80
    _pad_0: [u8; 80],
}
unsafe impl Sync for wmi_host_vdev_stats {}
const _: [(); 164] = [(); core::mem::size_of::<wmi_host_vdev_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_vdev_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_vdev_stats, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_host_vdev_stats, vdev_snr)];
const _: [(); 12] = [(); core::mem::offset_of!(wmi_host_vdev_stats, tx_frm_cnt)];
const _: [(); 28] = [(); core::mem::offset_of!(wmi_host_vdev_stats, rx_frm_cnt)];
const _: [(); 32] = [(); core::mem::offset_of!(wmi_host_vdev_stats, multiple_retry_cnt)];
const _: [(); 48] = [(); core::mem::offset_of!(wmi_host_vdev_stats, fail_cnt)];
const _: [(); 64] = [(); core::mem::offset_of!(wmi_host_vdev_stats, rts_fail_cnt)];
const _: [(); 68] = [(); core::mem::offset_of!(wmi_host_vdev_stats, rts_succ_cnt)];
const _: [(); 72] = [(); core::mem::offset_of!(wmi_host_vdev_stats, rx_err_cnt)];
const _: [(); 76] = [(); core::mem::offset_of!(wmi_host_vdev_stats, rx_discard_cnt)];
const _: [(); 80] = [(); core::mem::offset_of!(wmi_host_vdev_stats, ack_fail_cnt)];

// kernel-abi | clang sizeof=76 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_lro_config_cmd_t {
    pub lro_enable: u32, // offset=0
    _pad_0: [u8; 4],
    pub toeplitz_hash_ipv4: [u32; 5], // offset=8
    pub toeplitz_hash_ipv6: [u32; 11], // offset=28
    _pad_1: [u8; 4],
}
unsafe impl Sync for wmi_lro_config_cmd_t {}
impl wmi_lro_config_cmd_t {
    #[inline(always)]
    pub const unsafe fn __bf_get_tcp_flag(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_tcp_flag(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_tcp_flag_mask(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 9) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tcp_flag_mask(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 9) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 9) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 76] = [(); core::mem::size_of::<wmi_lro_config_cmd_t>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_lro_config_cmd_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_lro_config_cmd_t, lro_enable)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_lro_config_cmd_t, toeplitz_hash_ipv4)];
const _: [(); 28] = [(); core::mem::offset_of!(wmi_lro_config_cmd_t, toeplitz_hash_ipv6)];

// kernel-abi | clang sizeof=5056 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_ops {
    _pad_0: [u8; 4872],
    pub send_coap_add_pattern_cmd: Option<unsafe extern "C" fn(*mut wmi_unified, *mut coap_offload_reply_param) -> u32>, // offset=4872
    pub send_coap_del_pattern_cmd: Option<unsafe extern "C" fn(*mut wmi_unified, u8, u32) -> u32>, // offset=4880
    pub send_coap_add_keepalive_pattern_cmd: Option<unsafe extern "C" fn(*mut wmi_unified, *mut coap_offload_periodic_tx_param) -> u32>, // offset=4888
    pub send_coap_del_keepalive_pattern_cmd: Option<unsafe extern "C" fn(*mut wmi_unified, u8, u32) -> u32>, // offset=4896
    pub send_coap_cache_get_cmd: Option<unsafe extern "C" fn(*mut wmi_unified, u8, u32) -> u32>, // offset=4904
    pub extract_coap_buf_info: Option<unsafe extern "C" fn(*mut wmi_unified, *mut core::ffi::c_void, *mut coap_buf_info) -> u32>, // offset=4912
    _pad_1: [u8; 136],
}
unsafe impl Sync for wmi_ops {}
const _: [(); 5056] = [(); core::mem::size_of::<wmi_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wmi_ops>()];
const _: [(); 4872] = [(); core::mem::offset_of!(wmi_ops, send_coap_add_pattern_cmd)];
const _: [(); 4880] = [(); core::mem::offset_of!(wmi_ops, send_coap_del_pattern_cmd)];
const _: [(); 4888] = [(); core::mem::offset_of!(wmi_ops, send_coap_add_keepalive_pattern_cmd)];
const _: [(); 4896] = [(); core::mem::offset_of!(wmi_ops, send_coap_del_keepalive_pattern_cmd)];
const _: [(); 4904] = [(); core::mem::offset_of!(wmi_ops, send_coap_cache_get_cmd)];
const _: [(); 4912] = [(); core::mem::offset_of!(wmi_ops, extract_coap_buf_info)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_peer_set_param_cmd_fixed_param {
    pub tlv_header: u32, // offset=0
    pub vdev_id: u32, // offset=4
    pub peer_macaddr: _wmi_mac_addr, // offset=8
    pub param_id: u32, // offset=16
    pub param_value: u32, // offset=20
}
unsafe impl Sync for wmi_peer_set_param_cmd_fixed_param {}
const _: [(); 24] = [(); core::mem::size_of::<wmi_peer_set_param_cmd_fixed_param>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_peer_set_param_cmd_fixed_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_peer_set_param_cmd_fixed_param, tlv_header)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_peer_set_param_cmd_fixed_param, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_peer_set_param_cmd_fixed_param, peer_macaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(wmi_peer_set_param_cmd_fixed_param, param_id)];
const _: [(); 20] = [(); core::mem::offset_of!(wmi_peer_set_param_cmd_fixed_param, param_value)];

// kernel-abi | clang sizeof=7808 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_soc {
    pub wmi_psoc: *mut wlan_objmgr_psoc, // offset=0
    _pad_0: [u8; 7800],
}
unsafe impl Sync for wmi_soc {}
const _: [(); 7808] = [(); core::mem::size_of::<wmi_soc>()];
const _: [(); 8] = [(); core::mem::align_of::<wmi_soc>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_soc, wmi_psoc)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_unified {
    _pad_0: [u8; 728],
    pub ops: *mut wmi_ops, // offset=728
    _pad_1: [u8; 24],
    pub soc: *mut wmi_soc, // offset=760
    _pad_2: [u8; 128],
}
unsafe impl Sync for wmi_unified {}
const _: [(); 896] = [(); core::mem::size_of::<wmi_unified>()];
const _: [(); 8] = [(); core::mem::align_of::<wmi_unified>()];
const _: [(); 728] = [(); core::mem::offset_of!(wmi_unified, ops)];
const _: [(); 760] = [(); core::mem::offset_of!(wmi_unified, soc)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_vdev_get_arp_stats_event_fixed_param {
    _pad_0: [u8; 4],
    pub vdev_id: u32, // offset=4
    pub arp_req_enqueue: u32, // offset=8
    pub arp_req_tx_success: u32, // offset=12
    pub arp_req_tx_failure: u32, // offset=16
    pub arp_rsp_recvd: u32, // offset=20
    pub out_of_order_arp_rsp_drop_cnt: u32, // offset=24
    pub dad_detected: u32, // offset=28
    pub connect_status: u32, // offset=32
    pub ba_session_establishment_status: u32, // offset=36
}
unsafe impl Sync for wmi_vdev_get_arp_stats_event_fixed_param {}
const _: [(); 40] = [(); core::mem::size_of::<wmi_vdev_get_arp_stats_event_fixed_param>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_vdev_get_arp_stats_event_fixed_param>()];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_vdev_get_arp_stats_event_fixed_param, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_vdev_get_arp_stats_event_fixed_param, arp_req_enqueue)];
const _: [(); 12] = [(); core::mem::offset_of!(wmi_vdev_get_arp_stats_event_fixed_param, arp_req_tx_success)];
const _: [(); 16] = [(); core::mem::offset_of!(wmi_vdev_get_arp_stats_event_fixed_param, arp_req_tx_failure)];
const _: [(); 20] = [(); core::mem::offset_of!(wmi_vdev_get_arp_stats_event_fixed_param, arp_rsp_recvd)];
const _: [(); 24] = [(); core::mem::offset_of!(wmi_vdev_get_arp_stats_event_fixed_param, out_of_order_arp_rsp_drop_cnt)];
const _: [(); 28] = [(); core::mem::offset_of!(wmi_vdev_get_arp_stats_event_fixed_param, dad_detected)];
const _: [(); 32] = [(); core::mem::offset_of!(wmi_vdev_get_arp_stats_event_fixed_param, connect_status)];
const _: [(); 36] = [(); core::mem::offset_of!(wmi_vdev_get_arp_stats_event_fixed_param, ba_session_establishment_status)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_vdev_get_connectivity_check_stats {
    pub tlv_header: u32, // offset=0
    pub tcp_ack_recvd: u32, // offset=4
    pub icmpv4_rsp_recvd: u32, // offset=8
}
unsafe impl Sync for wmi_vdev_get_connectivity_check_stats {}
const _: [(); 12] = [(); core::mem::size_of::<wmi_vdev_get_connectivity_check_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_vdev_get_connectivity_check_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_vdev_get_connectivity_check_stats, tlv_header)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_vdev_get_connectivity_check_stats, tcp_ack_recvd)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_vdev_get_connectivity_check_stats, icmpv4_rsp_recvd)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct workqueue_struct { _opaque: [u8; 0] }
unsafe impl Sync for workqueue_struct {}

