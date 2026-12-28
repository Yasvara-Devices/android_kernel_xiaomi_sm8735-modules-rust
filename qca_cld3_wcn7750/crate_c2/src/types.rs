// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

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

// enum QDF_TIMER_STATE
pub const QDF_TIMER_STATE_UNUSED: u32 = 18 as u32;
pub const QDF_TIMER_STATE_STOPPED: u32 = 19 as u32;
pub const QDF_TIMER_STATE_STARTING: u32 = 20 as u32;
pub const QDF_TIMER_STATE_RUNNING: u32 = 21 as u32;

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

// enum WDI_EVENT
pub const WDI_EVENT_TX_STATUS: u32 = 256 as u32;
pub const WDI_EVENT_OFFLOAD_ALL: u32 = 257 as u32;
pub const WDI_EVENT_RX_DESC_REMOTE: u32 = 258 as u32;
pub const WDI_EVENT_RX_PEER_INVALID: u32 = 259 as u32;
pub const WDI_EVENT_DBG_PRINT: u32 = 260 as u32;
pub const WDI_EVENT_RX_CBF_REMOTE: u32 = 261 as u32;
pub const WDI_EVENT_RATE_FIND: u32 = 262 as u32;
pub const WDI_EVENT_RATE_UPDATE: u32 = 263 as u32;
pub const WDI_EVENT_SW_EVENT: u32 = 264 as u32;
pub const WDI_EVENT_RX_DESC: u32 = 265 as u32;
pub const WDI_EVENT_LITE_T2H: u32 = 266 as u32;
pub const WDI_EVENT_LITE_RX: u32 = 267 as u32;
pub const WDI_EVENT_RX_PPDU_DESC: u32 = 268 as u32;
pub const WDI_EVENT_TX_PPDU_DESC: u32 = 269 as u32;
pub const WDI_EVENT_TX_MSDU_DESC: u32 = 270 as u32;
pub const WDI_EVENT_TX_DATA: u32 = 271 as u32;
pub const WDI_EVENT_RX_DATA: u32 = 272 as u32;
pub const WDI_EVENT_TX_MGMT_CTRL: u32 = 273 as u32;
pub const WDI_EVENT_TX_PKT_CAPTURE: u32 = 274 as u32;
pub const WDI_EVENT_HTT_STATS: u32 = 275 as u32;
pub const WDI_EVENT_TX_BEACON: u32 = 276 as u32;
pub const WDI_EVENT_PEER_STATS: u32 = 277 as u32;
pub const WDI_EVENT_TX_SOJOURN_STAT: u32 = 278 as u32;
pub const WDI_EVENT_UPDATE_DP_STATS: u32 = 279 as u32;
pub const WDI_EVENT_RX_MGMT_CTRL: u32 = 280 as u32;
pub const WDI_EVENT_PEER_CREATE: u32 = 281 as u32;
pub const WDI_EVENT_PEER_DESTROY: u32 = 282 as u32;
pub const WDI_EVENT_PEER_FLUSH_RATE_STATS: u32 = 283 as u32;
pub const WDI_EVENT_FLUSH_RATE_STATS_REQ: u32 = 284 as u32;
pub const WDI_EVENT_RX_MPDU: u32 = 285 as u32;
pub const WDI_EVENT_HMWDS_AST_ADD_STATUS: u32 = 286 as u32;
pub const WDI_EVENT_PEER_QOS_STATS: u32 = 287 as u32;
pub const WDI_EVENT_PKT_CAPTURE_TX_DATA: u32 = 288 as u32;
pub const WDI_EVENT_PKT_CAPTURE_RX_DATA: u32 = 289 as u32;
pub const WDI_EVENT_PKT_CAPTURE_RX_DATA_NO_PEER: u32 = 290 as u32;
pub const WDI_EVENT_PKT_CAPTURE_OFFLOAD_TX_DATA: u32 = 291 as u32;
pub const WDI_EVENT_RX_CBF: u32 = 292 as u32;
pub const WDI_EVENT_PKT_CAPTURE_PPDU_STATS: u32 = 293 as u32;
pub const WDI_EVENT_HOST_SW_EVENT: u32 = 294 as u32;
pub const WDI_EVENT_HYBRID_TX: u32 = 295 as u32;
pub const WDI_EVENT_MLO_TSTMP: u32 = 296 as u32;
pub const WDI_EVENT_LITE_MON_RX: u32 = 297 as u32;
pub const WDI_EVENT_LITE_MON_TX: u32 = 298 as u32;
pub const WDI_EVENT_TXRX_PEER_CREATE: u32 = 299 as u32;
pub const WDI_EVENT_PEER_UNMAP: u32 = 300 as u32;
pub const WDI_EVENT_PEER_DELETE: u32 = 301 as u32;
pub const WDI_EVENT_PEER_PRIMARY_UMAC_UPDATE: u32 = 302 as u32;
pub const WDI_EVENT_MCAST_PRIMARY_UPDATE: u32 = 303 as u32;
pub const WDI_EVENT_STA_PRIMARY_UMAC_UPDATE: u32 = 304 as u32;
pub const WDI_EVENT_FSE_UPDATE: u32 = 305 as u32;
pub const WDI_EVENT_PEER_MSDUQ_EVENT: u32 = 306 as u32;
pub const WDI_EVENT_LAST: u32 = 307 as u32;

// enum WLAN_DEV_TYPE
pub const WLAN_DEV_DA: u32 = 0 as u32;
pub const WLAN_DEV_OL: u32 = 1 as u32;
pub const WLAN_DEV_INVALID: u32 = 3 as u32;

// enum WLAN_OBJ_STATE
pub const WLAN_OBJ_STATE_ALLOCATED: u32 = 0 as u32;
pub const WLAN_OBJ_STATE_CREATED: u32 = 1 as u32;
pub const WLAN_OBJ_STATE_DELETED: u32 = 2 as u32;
pub const WLAN_OBJ_STATE_PARTIALLY_CREATED: u32 = 3 as u32;
pub const WLAN_OBJ_STATE_PARTIALLY_DELETED: u32 = 4 as u32;
pub const WLAN_OBJ_STATE_COMP_DEL_PROGRESS: u32 = 5 as u32;
pub const WLAN_OBJ_STATE_LOGICALLY_DELETED: u32 = 6 as u32;
pub const WLAN_OBJ_STATE_CREATION_FAILED: u32 = 7 as u32;
pub const WLAN_OBJ_STATE_DELETION_FAILED: u32 = 8 as u32;

// enum active_apf_mode
pub const ACTIVE_APF_DISABLED: u32 = 0 as u32;
pub const ACTIVE_APF_ENABLED: u32 = 1 as u32;
pub const ACTIVE_APF_ADAPTIVE: u32 = 2 as u32;
pub const ACTIVE_APF_MODE_COUNT: u32 = 3 as u32;

// enum beacon_update_op
pub const BEACON_INIT: u32 = 0 as u32;
pub const BEACON_REINIT: u32 = 1 as u32;
pub const BEACON_UPDATE: u32 = 2 as u32;
pub const BEACON_CSA: u32 = 3 as u32;
pub const BEACON_FREE: u32 = 4 as u32;

// enum capture_type
pub const RCC_DIRECTED_FTM_FILTER: u32 = 0 as u32;
pub const RCC_ALL_FTM_ACK_FILTER: u32 = 1 as u32;
pub const RCC_DIRECTED_NDPA_NDP_FILTER: u32 = 2 as u32;
pub const RCC_NDPA_NDP_ALL_FILTER: u32 = 3 as u32;
pub const RCC_TA_RA_FILTER: u32 = 4 as u32;
pub const RCC_ALL_PACKET_FILTER: u32 = 5 as u32;
pub const RCC_DIS_ALL_MODE: u32 = 6 as u32;

// enum cdp_delba_rcode
pub const CDP_DELBA_REASON_NONE: u32 = 0 as u32;
pub const CDP_DELBA_2K_JUMP: u32 = 1 as u32;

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

// enum cdp_fisa_stats_id
pub const CDP_FISA_STATS_ID_ERR_STATS: u32 = 0 as u32;
pub const CDP_FISA_STATS_ID_DUMP_HW_FST: u32 = 1 as u32;
pub const CDP_FISA_STATS_ID_DUMP_SW_FST: u32 = 2 as u32;

// enum cdp_mon_reap_source
pub const CDP_MON_REAP_SOURCE_PKTLOG: u32 = 0 as u32;
pub const CDP_MON_REAP_SOURCE_CFR: u32 = 1 as u32;
pub const CDP_MON_REAP_SOURCE_EMESH: u32 = 2 as u32;
pub const CDP_MON_REAP_SOURCE_NUM: u32 = 3 as u32;
pub const CDP_MON_REAP_SOURCE_ANY: u32 = 4 as u32;

// enum cdp_peer_event
pub const CDP_PEER_EVENT_MAP: u32 = 0 as u32;
pub const CDP_PEER_EVENT_UNMAP: u32 = 1 as u32;

// enum cds_band_type
pub const CDS_BAND_ALL: u32 = 0 as u32;
pub const CDS_BAND_2GHZ: u32 = 1 as u32;
pub const CDS_BAND_5GHZ: u32 = 2 as u32;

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

// enum cfg_sub_20_channel_width
pub const WLAN_SUB_20_CH_WIDTH_NONE: u32 = 0 as u32;
pub const WLAN_SUB_20_CH_WIDTH_5: u32 = 1 as u32;
pub const WLAN_SUB_20_CH_WIDTH_10: u32 = 2 as u32;

// enum cfr_capt_status
pub const PEER_CFR_CAPTURE_DISABLE: u32 = 0 as u32;
pub const PEER_CFR_CAPTURE_ENABLE: u32 = 1 as u32;

// enum chan_capture_status
pub const CAPTURE_IDLE: u32 = 0 as u32;
pub const CAPTURE_BUSY: u32 = 1 as u32;
pub const CAPTURE_ACTIVE: u32 = 2 as u32;
pub const CAPTURE_NO_BUFFER: u32 = 3 as u32;
pub const CAPTURE_MAX: u32 = 4 as u32;

// enum channel_enum
pub const CHAN_ENUM_2412: u32 = 0 as u32;
pub const CHAN_ENUM_2417: u32 = 1 as u32;
pub const CHAN_ENUM_2422: u32 = 2 as u32;
pub const CHAN_ENUM_2427: u32 = 3 as u32;
pub const CHAN_ENUM_2432: u32 = 4 as u32;
pub const CHAN_ENUM_2437: u32 = 5 as u32;
pub const CHAN_ENUM_2442: u32 = 6 as u32;
pub const CHAN_ENUM_2447: u32 = 7 as u32;
pub const CHAN_ENUM_2452: u32 = 8 as u32;
pub const CHAN_ENUM_2457: u32 = 9 as u32;
pub const CHAN_ENUM_2462: u32 = 10 as u32;
pub const CHAN_ENUM_2467: u32 = 11 as u32;
pub const CHAN_ENUM_2472: u32 = 12 as u32;
pub const CHAN_ENUM_2484: u32 = 13 as u32;
pub const CHAN_ENUM_5180: u32 = 14 as u32;
pub const CHAN_ENUM_5200: u32 = 15 as u32;
pub const CHAN_ENUM_5220: u32 = 16 as u32;
pub const CHAN_ENUM_5240: u32 = 17 as u32;
pub const CHAN_ENUM_5260: u32 = 18 as u32;
pub const CHAN_ENUM_5280: u32 = 19 as u32;
pub const CHAN_ENUM_5300: u32 = 20 as u32;
pub const CHAN_ENUM_5320: u32 = 21 as u32;
pub const CHAN_ENUM_5500: u32 = 22 as u32;
pub const CHAN_ENUM_5520: u32 = 23 as u32;
pub const CHAN_ENUM_5540: u32 = 24 as u32;
pub const CHAN_ENUM_5560: u32 = 25 as u32;
pub const CHAN_ENUM_5580: u32 = 26 as u32;
pub const CHAN_ENUM_5600: u32 = 27 as u32;
pub const CHAN_ENUM_5620: u32 = 28 as u32;
pub const CHAN_ENUM_5640: u32 = 29 as u32;
pub const CHAN_ENUM_5660: u32 = 30 as u32;
pub const CHAN_ENUM_5680: u32 = 31 as u32;
pub const CHAN_ENUM_5700: u32 = 32 as u32;
pub const CHAN_ENUM_5720: u32 = 33 as u32;
pub const CHAN_ENUM_5745: u32 = 34 as u32;
pub const CHAN_ENUM_5765: u32 = 35 as u32;
pub const CHAN_ENUM_5785: u32 = 36 as u32;
pub const CHAN_ENUM_5805: u32 = 37 as u32;
pub const CHAN_ENUM_5825: u32 = 38 as u32;
pub const CHAN_ENUM_5845: u32 = 39 as u32;
pub const CHAN_ENUM_5865: u32 = 40 as u32;
pub const CHAN_ENUM_5885: u32 = 41 as u32;
pub const CHAN_ENUM_5935: u32 = 42 as u32;
pub const CHAN_ENUM_5955: u32 = 43 as u32;
pub const CHAN_ENUM_5975: u32 = 44 as u32;
pub const CHAN_ENUM_5995: u32 = 45 as u32;
pub const CHAN_ENUM_6015: u32 = 46 as u32;
pub const CHAN_ENUM_6035: u32 = 47 as u32;
pub const CHAN_ENUM_6055: u32 = 48 as u32;
pub const CHAN_ENUM_6075: u32 = 49 as u32;
pub const CHAN_ENUM_6095: u32 = 50 as u32;
pub const CHAN_ENUM_6115: u32 = 51 as u32;
pub const CHAN_ENUM_6135: u32 = 52 as u32;
pub const CHAN_ENUM_6155: u32 = 53 as u32;
pub const CHAN_ENUM_6175: u32 = 54 as u32;
pub const CHAN_ENUM_6195: u32 = 55 as u32;
pub const CHAN_ENUM_6215: u32 = 56 as u32;
pub const CHAN_ENUM_6235: u32 = 57 as u32;
pub const CHAN_ENUM_6255: u32 = 58 as u32;
pub const CHAN_ENUM_6275: u32 = 59 as u32;
pub const CHAN_ENUM_6295: u32 = 60 as u32;
pub const CHAN_ENUM_6315: u32 = 61 as u32;
pub const CHAN_ENUM_6335: u32 = 62 as u32;
pub const CHAN_ENUM_6355: u32 = 63 as u32;
pub const CHAN_ENUM_6375: u32 = 64 as u32;
pub const CHAN_ENUM_6395: u32 = 65 as u32;
pub const CHAN_ENUM_6415: u32 = 66 as u32;
pub const CHAN_ENUM_6435: u32 = 67 as u32;
pub const CHAN_ENUM_6455: u32 = 68 as u32;
pub const CHAN_ENUM_6475: u32 = 69 as u32;
pub const CHAN_ENUM_6495: u32 = 70 as u32;
pub const CHAN_ENUM_6515: u32 = 71 as u32;
pub const CHAN_ENUM_6535: u32 = 72 as u32;
pub const CHAN_ENUM_6555: u32 = 73 as u32;
pub const CHAN_ENUM_6575: u32 = 74 as u32;
pub const CHAN_ENUM_6595: u32 = 75 as u32;
pub const CHAN_ENUM_6615: u32 = 76 as u32;
pub const CHAN_ENUM_6635: u32 = 77 as u32;
pub const CHAN_ENUM_6655: u32 = 78 as u32;
pub const CHAN_ENUM_6675: u32 = 79 as u32;
pub const CHAN_ENUM_6695: u32 = 80 as u32;
pub const CHAN_ENUM_6715: u32 = 81 as u32;
pub const CHAN_ENUM_6735: u32 = 82 as u32;
pub const CHAN_ENUM_6755: u32 = 83 as u32;
pub const CHAN_ENUM_6775: u32 = 84 as u32;
pub const CHAN_ENUM_6795: u32 = 85 as u32;
pub const CHAN_ENUM_6815: u32 = 86 as u32;
pub const CHAN_ENUM_6835: u32 = 87 as u32;
pub const CHAN_ENUM_6855: u32 = 88 as u32;
pub const CHAN_ENUM_6875: u32 = 89 as u32;
pub const CHAN_ENUM_6895: u32 = 90 as u32;
pub const CHAN_ENUM_6915: u32 = 91 as u32;
pub const CHAN_ENUM_6935: u32 = 92 as u32;
pub const CHAN_ENUM_6955: u32 = 93 as u32;
pub const CHAN_ENUM_6975: u32 = 94 as u32;
pub const CHAN_ENUM_6995: u32 = 95 as u32;
pub const CHAN_ENUM_7015: u32 = 96 as u32;
pub const CHAN_ENUM_7035: u32 = 97 as u32;
pub const CHAN_ENUM_7055: u32 = 98 as u32;
pub const CHAN_ENUM_7075: u32 = 99 as u32;
pub const CHAN_ENUM_7095: u32 = 100 as u32;
pub const CHAN_ENUM_7115: u32 = 101 as u32;
pub const NUM_CHANNELS: u32 = 102 as u32;
pub const MIN_CHANNEL: u32 = 0 as u32;
pub const MAX_CHANNEL: u32 = 101 as u32;
pub const MIN_24GHZ_CHANNEL: u32 = 0 as u32;
pub const MAX_24GHZ_CHANNEL: u32 = 13 as u32;
pub const NUM_24GHZ_CHANNELS: u32 = 14 as u32;
pub const INVALID_CHANNEL: u32 = 102 as u32;
pub const MIN_49GHZ_CHANNEL: u32 = 102 as u32;
pub const MAX_49GHZ_CHANNEL: u32 = 102 as u32;
pub const NUM_49GHZ_CHANNELS: u32 = 0 as u32;
pub const MIN_5GHZ_CHANNEL: u32 = 14 as u32;
pub const MAX_5GHZ_CHANNEL: u32 = 41 as u32;
pub const NUM_5GHZ_CHANNELS: u32 = 28 as u32;
pub const MIN_5DOT9_CHANNEL: u32 = 39 as u32;
pub const MAX_5DOT9_CHANNEL: u32 = 41 as u32;
pub const NUM_5DOT9_CHANNELS: u32 = 3 as u32;
pub const MIN_6GHZ_CHANNEL: u32 = 42 as u32;
pub const MAX_6GHZ_CHANNEL: u32 = 101 as u32;
pub const NUM_6GHZ_CHANNELS: u32 = 60 as u32;
pub const MIN_6GHZ_NON_ORPHAN_CHANNEL: u32 = 43 as u32;

// enum channel_state
pub const CHANNEL_STATE_DISABLE: u32 = 0 as u32;
pub const CHANNEL_STATE_PASSIVE: u32 = 1 as u32;
pub const CHANNEL_STATE_DFS: u32 = 2 as u32;
pub const CHANNEL_STATE_ENABLE: u32 = 3 as u32;
pub const CHANNEL_STATE_INVALID: u32 = 4 as u32;

// enum dcs_int_type
pub const SPECTRAL_DCS_INT_NONE: u32 = 0 as u32;
pub const SPECTRAL_DCS_INT_CW: u32 = 1 as u32;
pub const SPECTRAL_DCS_INT_WIFI: u32 = 2 as u32;

// enum disallow_mlo_mode
pub const NO_RESTRICTION: u32 = 0 as u32;
pub const EMLSR_5GL_5GH: u32 = 1 as u32;
pub const EMLSR_5GH_5GH: u32 = 2 as u32;
pub const EMLSR_5GL_5GL: u32 = 4 as u32;
pub const MLMR_5GL_5GH: u32 = 8 as u32;
pub const MLMR_5GH_5GH: u32 = 16 as u32;
pub const MLMR_5GL_5GL: u32 = 32 as u32;
pub const MLMR_2G_5GL: u32 = 64 as u32;
pub const MLMR_2G_5GH: u32 = 128 as u32;

// enum dlm_reject_ap_reason
pub const REASON_UNKNOWN: u32 = 0 as u32;
pub const REASON_NUD_FAILURE: u32 = 1 as u32;
pub const REASON_STA_KICKOUT: u32 = 2 as u32;
pub const REASON_ROAM_HO_FAILURE: u32 = 3 as u32;
pub const REASON_ASSOC_REJECT_POOR_RSSI: u32 = 4 as u32;
pub const REASON_ASSOC_REJECT_OCE: u32 = 5 as u32;
pub const REASON_USERSPACE_BL: u32 = 6 as u32;
pub const REASON_USERSPACE_AVOID_LIST: u32 = 7 as u32;
pub const REASON_BTM_DISASSOC_IMMINENT: u32 = 8 as u32;
pub const REASON_BTM_BSS_TERMINATION: u32 = 9 as u32;
pub const REASON_BTM_MBO_RETRY: u32 = 10 as u32;
pub const REASON_REASSOC_RSSI_REJECT: u32 = 11 as u32;
pub const REASON_REASSOC_NO_MORE_STAS: u32 = 12 as u32;
pub const REASON_BASIC_RATES_MISMATCH: u32 = 13 as u32;
pub const REASON_OTHER: u32 = 14 as u32;
pub const REASON_STA_AFFILIATED_WITH_MLD_WITH_EXISTING_MLD_ASSOCIATION: u32 = 15 as u32;
pub const REASON_EHT_NOT_SUPPORTED: u32 = 16 as u32;
pub const REASON_TX_LINK_NOT_ACCEPTED: u32 = 17 as u32;
pub const REASON_LINK_REJECTED: u32 = 18 as u32;
pub const REASON_EAPOL_TIMEOUT: u32 = 19 as u32;

// enum dlm_reject_ap_source
pub const ADDED_BY_DRIVER: u32 = 1 as u32;
pub const ADDED_BY_TARGET: u32 = 2 as u32;

// enum dlm_reject_ap_type
pub const USERSPACE_AVOID_TYPE: u32 = 0 as u32;
pub const USERSPACE_DENYLIST_TYPE: u32 = 1 as u32;
pub const DRIVER_AVOID_TYPE: u32 = 2 as u32;
pub const DRIVER_DENYLIST_TYPE: u32 = 3 as u32;
pub const DRIVER_RSSI_REJECT_TYPE: u32 = 4 as u32;
pub const DRIVER_MONITOR_TYPE: u32 = 5 as u32;
pub const REJECT_REASON_UNKNOWN: u32 = 6 as u32;

// enum dot11_mode_filter
pub const ALLOW_ALL: u32 = 0 as u32;
pub const ALLOW_11N_ONLY: u32 = 1 as u32;
pub const ALLOW_11AC_ONLY: u32 = 2 as u32;
pub const ALLOW_11AX_ONLY: u32 = 3 as u32;
pub const ALLOW_11BE_ONLY: u32 = 4 as u32;

// enum element_ie
pub const WLAN_ELEMID_SSID: u32 = 0 as u32;
pub const WLAN_ELEMID_RATES: u32 = 1 as u32;
pub const WLAN_ELEMID_FHPARMS: u32 = 2 as u32;
pub const WLAN_ELEMID_DSPARMS: u32 = 3 as u32;
pub const WLAN_ELEMID_CFPARMS: u32 = 4 as u32;
pub const WLAN_ELEMID_TIM: u32 = 5 as u32;
pub const WLAN_ELEMID_IBSSPARMS: u32 = 6 as u32;
pub const WLAN_ELEMID_COUNTRY: u32 = 7 as u32;
pub const WLAN_ELEMID_REQINFO: u32 = 10 as u32;
pub const WLAN_ELEMID_QBSS_LOAD: u32 = 11 as u32;
pub const WLAN_ELEMID_EDCAPARMS: u32 = 12 as u32;
pub const WLAN_ELEMID_TCLAS: u32 = 14 as u32;
pub const WLAN_ELEMID_CHALLENGE: u32 = 16 as u32;
pub const WLAN_ELEMID_PWRCNSTR: u32 = 32 as u32;
pub const WLAN_ELEMID_PWRCAP: u32 = 33 as u32;
pub const WLAN_ELEMID_TPCREQ: u32 = 34 as u32;
pub const WLAN_ELEMID_TPCREP: u32 = 35 as u32;
pub const WLAN_ELEMID_SUPPCHAN: u32 = 36 as u32;
pub const WLAN_ELEMID_CHANSWITCHANN: u32 = 37 as u32;
pub const WLAN_ELEMID_MEASREQ: u32 = 38 as u32;
pub const WLAN_ELEMID_MEASREP: u32 = 39 as u32;
pub const WLAN_ELEMID_QUIET: u32 = 40 as u32;
pub const WLAN_ELEMID_IBSSDFS: u32 = 41 as u32;
pub const WLAN_ELEMID_ERP: u32 = 42 as u32;
pub const WLAN_ELEMID_TCLAS_PROCESS: u32 = 44 as u32;
pub const WLAN_ELEMID_HTCAP_ANA: u32 = 45 as u32;
pub const WLAN_ELEMID_QOS_CAPABILITY: u32 = 46 as u32;
pub const WLAN_ELEMID_RSN: u32 = 48 as u32;
pub const WLAN_ELEMID_XRATES: u32 = 50 as u32;
pub const WLAN_ELEMID_HTCAP_VENDOR: u32 = 51 as u32;
pub const WLAN_ELEMID_HTINFO_VENDOR: u32 = 52 as u32;
pub const WLAN_ELEMID_MOBILITY_DOMAIN: u32 = 54 as u32;
pub const WLAN_ELEMID_FT: u32 = 55 as u32;
pub const WLAN_ELEMID_TIMEOUT_INTERVAL: u32 = 56 as u32;
pub const WLAN_ELEMID_SUPP_OP_CLASS: u32 = 59 as u32;
pub const WLAN_ELEMID_EXTCHANSWITCHANN: u32 = 60 as u32;
pub const WLAN_ELEMID_HTINFO_ANA: u32 = 61 as u32;
pub const WLAN_ELEMID_SECCHANOFFSET: u32 = 62 as u32;
pub const WLAN_ELEMID_WAPI: u32 = 68 as u32;
pub const WLAN_ELEMID_TIME_ADVERTISEMENT: u32 = 69 as u32;
pub const WLAN_ELEMID_RRM: u32 = 70 as u32;
pub const WLAN_ELEMID_MULTIPLE_BSSID: u32 = 71 as u32;
pub const WLAN_ELEMID_2040_COEXT: u32 = 72 as u32;
pub const WLAN_ELEMID_2040_INTOL: u32 = 73 as u32;
pub const WLAN_ELEMID_OBSS_SCAN: u32 = 74 as u32;
pub const WLAN_ELEMID_MMIE: u32 = 76 as u32;
pub const WLAN_ELEMID_NONTX_BSSID_CAP: u32 = 83 as u32;
pub const WLAN_ELEMID_MULTI_BSSID_IDX: u32 = 85 as u32;
pub const WLAN_ELEMID_FMS_DESCRIPTOR: u32 = 86 as u32;
pub const WLAN_ELEMID_FMS_REQUEST: u32 = 87 as u32;
pub const WLAN_ELEMID_FMS_RESPONSE: u32 = 88 as u32;
pub const WLAN_ELEMID_BSSMAX_IDLE_PERIOD: u32 = 90 as u32;
pub const WLAN_ELEMID_TFS_REQUEST: u32 = 91 as u32;
pub const WLAN_ELEMID_TFS_RESPONSE: u32 = 92 as u32;
pub const WLAN_ELEMID_TIM_BCAST_REQUEST: u32 = 94 as u32;
pub const WLAN_ELEMID_TIM_BCAST_RESPONSE: u32 = 95 as u32;
pub const WLAN_ELEMID_LINK_IDENTIFIER: u32 = 101 as u32;
pub const WLAN_ELEMID_INTERWORKING: u32 = 107 as u32;
pub const WLAN_ELEMID_QOS_MAP: u32 = 110 as u32;
pub const WLAN_ELEMID_XCAPS: u32 = 127 as u32;
pub const WLAN_ELEMID_TPC: u32 = 150 as u32;
pub const WLAN_ELEMID_CCKM: u32 = 156 as u32;
pub const WLAN_ELEMID_VHTCAP: u32 = 191 as u32;
pub const WLAN_ELEMID_VHTOP: u32 = 192 as u32;
pub const WLAN_ELEMID_EXT_BSS_LOAD: u32 = 193 as u32;
pub const WLAN_ELEMID_WIDE_BAND_CHAN_SWITCH: u32 = 194 as u32;
pub const WLAN_ELEMID_VHT_TX_PWR_ENVLP: u32 = 195 as u32;
pub const WLAN_ELEMID_CHAN_SWITCH_WRAP: u32 = 196 as u32;
pub const WLAN_ELEMID_AID: u32 = 197 as u32;
pub const WLAN_ELEMID_QUIET_CHANNEL: u32 = 198 as u32;
pub const WLAN_ELEMID_OP_MODE_NOTIFY: u32 = 199 as u32;
pub const WLAN_ELEMID_REDUCED_NEIGHBOR_REPORT: u32 = 201 as u32;
pub const WLAN_ELEMID_TWT: u32 = 216 as u32;
pub const WLAN_ELEMID_VENDOR: u32 = 221 as u32;
pub const WLAN_ELEMID_FILS_INDICATION: u32 = 240 as u32;
pub const WLAN_ELEMID_FRAGMENT: u32 = 242 as u32;
pub const WLAN_ELEMID_RSNXE: u32 = 244 as u32;
pub const WLAN_ELEMID_EXTN_ELEM: u32 = 255 as u32;

// enum event_type_e
pub const WOW_BMISS_EVENT: u32 = 0 as u32;
pub const WOW_BETTER_AP_EVENT: u32 = 1 as u32;
pub const WOW_DEAUTH_RECVD_EVENT: u32 = 2 as u32;
pub const WOW_MAGIC_PKT_RECVD_EVENT: u32 = 3 as u32;
pub const WOW_GTK_ERR_EVENT: u32 = 4 as u32;
pub const WOW_FOURWAY_HSHAKE_EVENT: u32 = 5 as u32;
pub const WOW_EAPOL_RECVD_EVENT: u32 = 6 as u32;
pub const WOW_NLO_DETECTED_EVENT: u32 = 7 as u32;
pub const WOW_DISASSOC_RECVD_EVENT: u32 = 8 as u32;
pub const WOW_PATTERN_MATCH_EVENT: u32 = 9 as u32;
pub const WOW_CSA_IE_EVENT: u32 = 10 as u32;
pub const WOW_PROBE_REQ_WPS_IE_EVENT: u32 = 11 as u32;
pub const WOW_AUTH_REQ_EVENT: u32 = 12 as u32;
pub const WOW_ASSOC_REQ_EVENT: u32 = 13 as u32;
pub const WOW_HTT_EVENT: u32 = 14 as u32;
pub const WOW_RA_MATCH_EVENT: u32 = 15 as u32;
pub const WOW_HOST_AUTO_SHUTDOWN_EVENT: u32 = 16 as u32;
pub const WOW_IOAC_MAGIC_EVENT: u32 = 17 as u32;
pub const WOW_IOAC_SHORT_EVENT: u32 = 18 as u32;
pub const WOW_IOAC_EXTEND_EVENT: u32 = 19 as u32;
pub const WOW_IOAC_TIMER_EVENT: u32 = 20 as u32;
pub const WOW_DFS_PHYERR_RADAR_EVENT: u32 = 21 as u32;
pub const WOW_BEACON_EVENT: u32 = 22 as u32;
pub const WOW_CLIENT_KICKOUT_EVENT: u32 = 23 as u32;
pub const WOW_NAN_EVENT: u32 = 24 as u32;
pub const WOW_EXTSCAN_EVENT: u32 = 25 as u32;
pub const WOW_IOAC_REV_KA_FAIL_EVENT: u32 = 26 as u32;
pub const WOW_IOAC_SOCK_EVENT: u32 = 27 as u32;
pub const WOW_NLO_SCAN_COMPLETE_EVENT: u32 = 28 as u32;
pub const WOW_NAN_DATA_EVENT: u32 = 29 as u32;
pub const WOW_NAN_RTT_EVENT: u32 = 30 as u32;
pub const WOW_OEM_RESPONSE_EVENT: u32 = 30 as u32;
pub const WOW_TDLS_CONN_TRACKER_EVENT: u32 = 31 as u32;
pub const WOW_CRITICAL_LOG_EVENT: u32 = 32 as u32;
pub const WOW_CHIP_POWER_FAILURE_DETECT_EVENT: u32 = 33 as u32;
pub const WOW_11D_SCAN_EVENT: u32 = 34 as u32;
pub const WOW_SAP_OBSS_DETECTION_EVENT: u32 = 35 as u32;
pub const WOW_BSS_COLOR_COLLISION_DETECT_EVENT: u32 = 36 as u32;
pub const WOW_TKIP_MIC_ERR_FRAME_RECVD_EVENT: u32 = 37 as u32;
pub const WOW_ROAM_PREAUTH_START_EVENT: u32 = 38 as u32;
pub const WOW_ROAM_PMKID_REQUEST_EVENT: u32 = 39 as u32;
pub const WOW_DFS_CAC_COMPLETE_EVENT: u32 = 40 as u32;
pub const WOW_VDEV_DISCONNECT_EVENT: u32 = 41 as u32;
pub const WOW_TWT_EVENT: u32 = 42 as u32;
pub const WOW_DCS_INTERFERENCE_DET: u32 = 43 as u32;
pub const WOW_ROAM_STATS_EVENT: u32 = 44 as u32;
pub const WOW_RTT_11AZ_EVENT: u32 = 45 as u32;
pub const WOW_P2P_NOA_EVENT: u32 = 46 as u32;
pub const WOW_XGAP_EVENT: u32 = 47 as u32;
pub const WOW_PAGE_FAULT_EVENT: u32 = 48 as u32;
pub const WOW_ACTION_FRAME_RECV_EVENT: u32 = 49 as u32;

// enum fwol_extlna_mode
pub const EXTLNA_MODE_DISABLE_ELNA_BYPASS: u32 = 0 as u32;
pub const EXTLNA_MODE_ENABLE_ELNA_BYPASS: u32 = 1 as u32;
pub const EXTLNA_MODE_FIRMWARE_DEFAULT: u32 = 2 as u32;

// enum gpio_direction
pub const WMI_HOST_GPIO_INPUT: u32 = 0 as u32;
pub const WMI_HOST_GPIO_OUTPUT: u32 = 1 as u32;
pub const WMI_HOST_GPIO_DIR_MAX: u32 = 2 as u32;

// enum gpio_drive
pub const WMI_HOST_GPIO_DRIVE_2MA: u32 = 0 as u32;
pub const WMI_HOST_GPIO_DRIVE_4MA: u32 = 1 as u32;
pub const WMI_HOST_GPIO_DRIVE_6MA: u32 = 2 as u32;
pub const WMI_HOST_GPIO_DRIVE_8MA: u32 = 3 as u32;
pub const WMI_HOST_GPIO_DRIVE_10MA: u32 = 4 as u32;
pub const WMI_HOST_GPIO_DRIVE_12MA: u32 = 5 as u32;
pub const WMI_HOST_GPIO_DRIVE_14MA: u32 = 6 as u32;
pub const WMI_HOST_GPIO_DRIVE_16MA: u32 = 7 as u32;
pub const WMI_HOST_GPIO_DRIVE_MAX: u32 = 8 as u32;

// enum gpio_init_enable
pub const WMI_HOST_GPIO_INIT_DISABLE: u32 = 0 as u32;
pub const WMI_HOST_GPIO_INIT_ENABLE: u32 = 1 as u32;
pub const WMI_HOST_GPIO_INIT_MAX: u32 = 2 as u32;

// enum gpio_interrupt_mode
pub const WMI_HOST_GPIO_INTMODE_DISABLE: u32 = 0 as u32;
pub const WMI_HOST_GPIO_INTMODE_RISING_EDGE: u32 = 1 as u32;
pub const WMI_HOST_GPIO_INTMODE_FALLING_EDGE: u32 = 2 as u32;
pub const WMI_HOST_GPIO_INTMODE_BOTH_EDGE: u32 = 3 as u32;
pub const WMI_HOST_GPIO_INTMODE_LEVEL_LOW: u32 = 4 as u32;
pub const WMI_HOST_GPIO_INTMODE_LEVEL_HIGH: u32 = 5 as u32;
pub const WMI_HOST_GPIO_INTMODE_MAX: u32 = 6 as u32;

// enum gpio_mux_config
pub const WMI_HOST_GPIO_MUX_DEFAULT: u32 = 0 as u32;
pub const WMI_HOST_GPIO_MUX_MAX: u32 = 15 as u32;

// enum gpio_pull_type
pub const WMI_HOST_GPIO_PULL_NONE: u32 = 0 as u32;
pub const WMI_HOST_GPIO_PULL_UP: u32 = 1 as u32;
pub const WMI_HOST_GPIO_PULL_DOWN: u32 = 2 as u32;
pub const WMI_HOST_GPIO_PULL_MAX: u32 = 3 as u32;

// enum gpio_value
pub const WMI_HOST_GPIO_LEVEL_LOW: u32 = 0 as u32;
pub const WMI_HOST_GPIO_LEVEL_HIGH: u32 = 1 as u32;
pub const WMI_HOST_GPIO_LEVEL_MAX: u32 = 2 as u32;

// enum hif_pm_wake_irq_type
pub const HIF_PM_INVALID_WAKE: u32 = 0 as u32;
pub const HIF_PM_MSI_WAKE: u32 = 1 as u32;
pub const HIF_PM_CE_WAKE: u32 = 2 as u32;

// enum home_channel_map_id
pub const HC_NONE: u32 = 0 as u32;
pub const HC_2G: u32 = 1 as u32;
pub const HC_5GL: u32 = 2 as u32;
pub const HC_5GH: u32 = 3 as u32;
pub const HC_BAND_MAX: u32 = 4 as u32;
pub const HC_5GL_5GH: u32 = 4 as u32;
pub const HC_5GH_5GH: u32 = 5 as u32;
pub const HC_5GL_5GL: u32 = 6 as u32;
pub const HC_2G_5GL: u32 = 7 as u32;
pub const HC_2G_5GH: u32 = 8 as u32;
pub const HC_2G_2G: u32 = 9 as u32;
pub const HC_LEGACY_MAX: u32 = 10 as u32;
pub const HC_2G_5GL_5GH: u32 = 10 as u32;
pub const HC_2G_5GL_5GL: u32 = 11 as u32;
pub const HC_2G_5GH_5GH: u32 = 12 as u32;
pub const HC_5GL_5GL_5GH: u32 = 13 as u32;
pub const HC_5GL_5GH_5GH: u32 = 14 as u32;
pub const HC_5GL_5GL_5GL: u32 = 15 as u32;
pub const HC_5GH_5GH_5GH: u32 = 16 as u32;
pub const HC_MAX_MAP_ID: u32 = 17 as u32;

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

// enum link_control_modes
pub const LINK_CONTROL_MODE_DEFAULT: u32 = 0 as u32;
pub const LINK_CONTROL_MODE_USER: u32 = 1 as u32;
pub const LINK_CONTROL_MODE_MIXED: u32 = 2 as u32;

// enum ll_lt_sap_event
pub const LL_LT_SAP_EVENT_STARTING: u32 = 1 as u32;
pub const LL_LT_SAP_EVENT_STARTED: u32 = 2 as u32;
pub const LL_LT_SAP_EVENT_STOPPED: u32 = 3 as u32;
pub const LL_LT_SAP_EVENT_MAX: u32 = 4 as u32;

// enum mac_freeze_capture_reason
pub const FREEZE_REASON_TM: u32 = 0 as u32;
pub const FREEZE_REASON_FTM: u32 = 1 as u32;
pub const FREEZE_REASON_ACK_RESP_TO_TM_FTM: u32 = 2 as u32;
pub const FREEZE_REASON_TA_RA_TYPE_FILTER: u32 = 3 as u32;
pub const FREEZE_REASON_NDPA_NDP: u32 = 4 as u32;
pub const FREEZE_REASON_ALL_PACKET: u32 = 5 as u32;
pub const FREEZE_REASON_MAX: u32 = 6 as u32;

// enum mgmt_frame_type
pub const MGMT_FRM_UNSPECIFIED: i32 = -1 as i32;
pub const MGMT_ASSOC_REQ: i32 = 0 as i32;
pub const MGMT_ASSOC_RESP: i32 = 1 as i32;
pub const MGMT_REASSOC_REQ: i32 = 2 as i32;
pub const MGMT_REASSOC_RESP: i32 = 3 as i32;
pub const MGMT_PROBE_REQ: i32 = 4 as i32;
pub const MGMT_PROBE_RESP: i32 = 5 as i32;
pub const MGMT_BEACON: i32 = 6 as i32;
pub const MGMT_ATIM: i32 = 7 as i32;
pub const MGMT_DISASSOC: i32 = 8 as i32;
pub const MGMT_AUTH: i32 = 9 as i32;
pub const MGMT_DEAUTH: i32 = 10 as i32;
pub const MGMT_ACTION_MEAS_REQUEST: i32 = 11 as i32;
pub const MGMT_ACTION_MEAS_REPORT: i32 = 12 as i32;
pub const MGMT_ACTION_TPC_REQUEST: i32 = 13 as i32;
pub const MGMT_ACTION_TPC_REPORT: i32 = 14 as i32;
pub const MGMT_ACTION_CHAN_SWITCH: i32 = 15 as i32;
pub const MGMT_ACTION_QOS_ADD_TS_REQ: i32 = 16 as i32;
pub const MGMT_ACTION_QOS_ADD_TS_RSP: i32 = 17 as i32;
pub const MGMT_ACTION_QOS_DEL_TS_REQ: i32 = 18 as i32;
pub const MGMT_ACTION_QOS_SCHEDULE: i32 = 19 as i32;
pub const MGMT_ACTION_QOS_MAP_CONFIGURE: i32 = 20 as i32;
pub const MGMT_ACTION_DLS_REQUEST: i32 = 21 as i32;
pub const MGMT_ACTION_DLS_RESPONSE: i32 = 22 as i32;
pub const MGMT_ACTION_DLS_TEARDOWN: i32 = 23 as i32;
pub const MGMT_ACTION_BA_ADDBA_REQUEST: i32 = 24 as i32;
pub const MGMT_ACTION_BA_ADDBA_RESPONSE: i32 = 25 as i32;
pub const MGMT_ACTION_BA_DELBA: i32 = 26 as i32;
pub const MGMT_ACTION_2040_BSS_COEXISTENCE: i32 = 27 as i32;
pub const MGMT_ACTION_CATEGORY_VENDOR_SPECIFIC: i32 = 28 as i32;
pub const MGMT_ACTION_CATEGORY_VENDOR_SPECIFIC_PROTECTED: i32 = 29 as i32;
pub const MGMT_ACTION_EXT_CHANNEL_SWITCH_ID: i32 = 30 as i32;
pub const MGMT_ACTION_VENDOR_SPECIFIC: i32 = 31 as i32;
pub const MGMT_ACTION_TDLS_DISCRESP: i32 = 32 as i32;
pub const MGMT_ACTION_RRM_RADIO_MEASURE_REQ: i32 = 33 as i32;
pub const MGMT_ACTION_RRM_RADIO_MEASURE_RPT: i32 = 34 as i32;
pub const MGMT_ACTION_RRM_LINK_MEASUREMENT_REQ: i32 = 35 as i32;
pub const MGMT_ACTION_RRM_LINK_MEASUREMENT_RPT: i32 = 36 as i32;
pub const MGMT_ACTION_RRM_NEIGHBOR_REQ: i32 = 37 as i32;
pub const MGMT_ACTION_RRM_NEIGHBOR_RPT: i32 = 38 as i32;
pub const MGMT_ACTION_FT_REQUEST: i32 = 39 as i32;
pub const MGMT_ACTION_FT_RESPONSE: i32 = 40 as i32;
pub const MGMT_ACTION_FT_CONFIRM: i32 = 41 as i32;
pub const MGMT_ACTION_FT_ACK: i32 = 42 as i32;
pub const MGMT_ACTION_HT_NOTIFY_CHANWIDTH: i32 = 43 as i32;
pub const MGMT_ACTION_HT_SMPS: i32 = 44 as i32;
pub const MGMT_ACTION_HT_PSMP: i32 = 45 as i32;
pub const MGMT_ACTION_HT_PCO_PHASE: i32 = 46 as i32;
pub const MGMT_ACTION_HT_CSI: i32 = 47 as i32;
pub const MGMT_ACTION_HT_NONCOMPRESSED_BF: i32 = 48 as i32;
pub const MGMT_ACTION_HT_COMPRESSED_BF: i32 = 49 as i32;
pub const MGMT_ACTION_HT_ASEL_IDX_FEEDBACK: i32 = 50 as i32;
pub const MGMT_ACTION_SA_QUERY_REQUEST: i32 = 51 as i32;
pub const MGMT_ACTION_SA_QUERY_RESPONSE: i32 = 52 as i32;
pub const MGMT_ACTION_PDPA_GAS_INIT_REQ: i32 = 53 as i32;
pub const MGMT_ACTION_PDPA_GAS_INIT_RSP: i32 = 54 as i32;
pub const MGMT_ACTION_PDPA_GAS_COMEBACK_REQ: i32 = 55 as i32;
pub const MGMT_ACTION_PDPA_GAS_COMEBACK_RSP: i32 = 56 as i32;
pub const MGMT_ACTION_WNM_BSS_TM_QUERY: i32 = 57 as i32;
pub const MGMT_ACTION_WNM_BSS_TM_REQUEST: i32 = 58 as i32;
pub const MGMT_ACTION_WNM_BSS_TM_RESPONSE: i32 = 59 as i32;
pub const MGMT_ACTION_WNM_NOTIF_REQUEST: i32 = 60 as i32;
pub const MGMT_ACTION_WNM_NOTIF_RESPONSE: i32 = 61 as i32;
pub const MGMT_ACTION_WNM_FMS_REQ: i32 = 62 as i32;
pub const MGMT_ACTION_WNM_FMS_RESP: i32 = 63 as i32;
pub const MGMT_ACTION_WNM_TFS_REQ: i32 = 64 as i32;
pub const MGMT_ACTION_WNM_TFS_RESP: i32 = 65 as i32;
pub const MGMT_ACTION_WNM_TFS_NOTIFY: i32 = 66 as i32;
pub const MGMT_ACTION_WNM_SLEEP_REQ: i32 = 67 as i32;
pub const MGMT_ACTION_WNM_SLEEP_RESP: i32 = 68 as i32;
pub const MGMT_ACTION_WNM_TIM_REQ: i32 = 69 as i32;
pub const MGMT_ACTION_WNM_TIM_RESP: i32 = 70 as i32;
pub const MGMT_ACTION_WNM_CHAN_USAGE_REQ: i32 = 71 as i32;
pub const MGMT_ACTION_WNM_CHAN_USAGE_RESP: i32 = 72 as i32;
pub const MGMT_ACTION_TDLS_SETUP_REQ: i32 = 73 as i32;
pub const MGMT_ACTION_TDLS_SETUP_RSP: i32 = 74 as i32;
pub const MGMT_ACTION_TDLS_SETUP_CNF: i32 = 75 as i32;
pub const MGMT_ACTION_TDLS_TEARDOWN: i32 = 76 as i32;
pub const MGMT_ACTION_TDLS_PEER_TRAFFIC_IND: i32 = 77 as i32;
pub const MGMT_ACTION_TDLS_CH_SWITCH_REQ: i32 = 78 as i32;
pub const MGMT_ACTION_TDLS_CH_SWITCH_RSP: i32 = 79 as i32;
pub const MGMT_ACTION_TDLS_PEER_PSM_REQUEST: i32 = 80 as i32;
pub const MGMT_ACTION_TDLS_PEER_PSM_RESPONSE: i32 = 81 as i32;
pub const MGMT_ACTION_TDLS_PEER_TRAFFIC_RSP: i32 = 82 as i32;
pub const MGMT_ACTION_TDLS_DIS_REQ: i32 = 83 as i32;
pub const MGMT_ACTION_MESH_LINK_METRIC_REPORT: i32 = 84 as i32;
pub const MGMT_ACTION_MESH_HWMP_PATH_SELECTION: i32 = 85 as i32;
pub const MGMT_ACTION_MESH_GATE_ANNOUNCEMENT: i32 = 86 as i32;
pub const MGMT_ACTION_MESH_CONGESTION_CONTROL_NOTIFICATION: i32 = 87 as i32;
pub const MGMT_ACTION_MESH_MCCA_SETUP_REQUEST: i32 = 88 as i32;
pub const MGMT_ACTION_MESH_MCCA_SETUP_REPLY: i32 = 89 as i32;
pub const MGMT_ACTION_MESH_MCCA_ADVERTISEMENT_REQUEST: i32 = 90 as i32;
pub const MGMT_ACTION_MESH_MCCA_ADVERTISEMENT: i32 = 91 as i32;
pub const MGMT_ACTION_MESH_MCCA_TEARDOWN: i32 = 92 as i32;
pub const MGMT_ACTION_MESH_TBTT_ADJUSTMENT_REQUEST: i32 = 93 as i32;
pub const MGMT_ACTION_MESH_TBTT_ADJUSTMENT_RESPONSE: i32 = 94 as i32;
pub const MGMT_ACTION_SP_MESH_PEERING_OPEN: i32 = 95 as i32;
pub const MGMT_ACTION_SP_MESH_PEERING_CONFIRM: i32 = 96 as i32;
pub const MGMT_ACTION_SP_MESH_PEERING_CLOSE: i32 = 97 as i32;
pub const MGMT_ACTION_SP_MGK_INFORM: i32 = 98 as i32;
pub const MGMT_ACTION_SP_MGK_ACK: i32 = 99 as i32;
pub const MGMT_ACTION_WMM_QOS_SETUP_REQ: i32 = 100 as i32;
pub const MGMT_ACTION_WMM_QOS_SETUP_RESP: i32 = 101 as i32;
pub const MGMT_ACTION_WMM_QOS_TEARDOWN: i32 = 102 as i32;
pub const MGMT_ACTION_VHT_COMPRESSED_BF: i32 = 103 as i32;
pub const MGMT_ACTION_VHT_GID_NOTIF: i32 = 104 as i32;
pub const MGMT_ACTION_VHT_OPMODE_NOTIF: i32 = 105 as i32;
pub const MGMT_ACTION_GAS_INITIAL_REQUEST: i32 = 106 as i32;
pub const MGMT_ACTION_GAS_INITIAL_RESPONSE: i32 = 107 as i32;
pub const MGMT_ACTION_GAS_COMEBACK_REQUEST: i32 = 108 as i32;
pub const MGMT_ACTION_GAS_COMEBACK_RESPONSE: i32 = 109 as i32;
pub const MGMT_ACTION_FST_SETUP_REQ: i32 = 110 as i32;
pub const MGMT_ACTION_FST_SETUP_RSP: i32 = 111 as i32;
pub const MGMT_ACTION_FST_TEAR_DOWN: i32 = 112 as i32;
pub const MGMT_ACTION_FST_ACK_REQ: i32 = 113 as i32;
pub const MGMT_ACTION_FST_ACK_RSP: i32 = 114 as i32;
pub const MGMT_ACTION_FST_ON_CHANNEL_TUNNEL: i32 = 115 as i32;
pub const MGMT_ACTION_SCS_REQ: i32 = 116 as i32;
pub const MGMT_ACTION_SCS_RSP: i32 = 117 as i32;
pub const MGMT_ACTION_GROUP_MEMBERSHIP_REQ: i32 = 118 as i32;
pub const MGMT_ACTION_GROUP_MEMBERSHIP_RSP: i32 = 119 as i32;
pub const MGMT_ACTION_MCSC_REQ: i32 = 120 as i32;
pub const MGMT_ACTION_MCSC_RSP: i32 = 121 as i32;
pub const MGMT_FRAME_TYPE_ALL: i32 = 122 as i32;
pub const MGMT_CTRL_FRAME: i32 = 123 as i32;
pub const MGMT_ACTION_TWT_SETUP: i32 = 124 as i32;
pub const MGMT_ACTION_TWT_TEARDOWN: i32 = 125 as i32;
pub const MGMT_ACTION_TWT_INFORMATION: i32 = 126 as i32;
pub const MGMT_ACTION_EHT_T2LM_REQUEST: i32 = 127 as i32;
pub const MGMT_ACTION_EHT_T2LM_RESPONSE: i32 = 128 as i32;
pub const MGMT_ACTION_EHT_T2LM_TEARDOWN: i32 = 129 as i32;
pub const MGMT_ACTION_EHT_EPCS_REQUEST: i32 = 130 as i32;
pub const MGMT_ACTION_EHT_EPCS_RESPONSE: i32 = 131 as i32;
pub const MGMT_ACTION_EHT_EPCS_TEARDOWN: i32 = 132 as i32;
pub const MGMT_ACTION_FTM_REQUEST: i32 = 133 as i32;
pub const MGMT_ACTION_FTM_RESPONSE: i32 = 134 as i32;
pub const MGMT_ACTION_FILS_DISCOVERY: i32 = 135 as i32;
pub const MGMT_MAX_FRAME_TYPE: i32 = 136 as i32;

// enum ml_emlsr_disable_request
pub const ML_EMLSR_DISALLOW_BY_CONCURENCY: u32 = 1 as u32;
pub const ML_EMLSR_DISALLOW_BY_AP_CSA: u32 = 2 as u32;
pub const ML_EMLSR_DOWNGRADE_BY_AP_CSA: u32 = 4 as u32;
pub const ML_EMLSR_DOWNGRADE_BY_AP_START: u32 = 8 as u32;
pub const ML_EMLSR_DOWNGRADE_BY_STA_START: u32 = 16 as u32;
pub const ML_EMLSR_DISALLOW_BY_OPP_TIMER: u32 = 32 as u32;
pub const ML_EMLSR_DOWNGRADE_BY_OPP_TIMER: u32 = 64 as u32;
pub const ML_EMLSR_DISALLOW_BY_NAN_DISC: u32 = 128 as u32;
pub const ML_EMLSR_DOWNGRADE_BY_ACS_START: u32 = 256 as u32;

// enum ml_nlink_change_event_type
pub const ml_nlink_link_switch_start_evt: u32 = 0 as u32;
pub const ml_nlink_link_switch_pre_completion_evt: u32 = 1 as u32;
pub const ml_nlink_roam_sync_start_evt: u32 = 2 as u32;
pub const ml_nlink_roam_sync_completion_evt: u32 = 3 as u32;
pub const ml_nlink_connect_pre_start_evt: u32 = 4 as u32;
pub const ml_nlink_connect_start_evt: u32 = 5 as u32;
pub const ml_nlink_connect_completion_evt: u32 = 6 as u32;
pub const ml_nlink_connect_failed_evt: u32 = 7 as u32;
pub const ml_nlink_disconnect_start_evt: u32 = 8 as u32;
pub const ml_nlink_disconnect_completion_evt: u32 = 9 as u32;
pub const ml_nlink_ap_start_evt: u32 = 10 as u32;
pub const ml_nlink_ap_start_failed_evt: u32 = 11 as u32;
pub const ml_nlink_ap_started_evt: u32 = 12 as u32;
pub const ml_nlink_ap_stopped_evt: u32 = 13 as u32;
pub const ml_nlink_ap_csa_start_evt: u32 = 14 as u32;
pub const ml_nlink_ap_csa_end_evt: u32 = 15 as u32;
pub const ml_nlink_connection_updated_evt: u32 = 16 as u32;
pub const ml_nlink_tdls_request_evt: u32 = 17 as u32;
pub const ml_nlink_vendor_cmd_request_evt: u32 = 18 as u32;
pub const ml_nlink_post_set_link_evt: u32 = 19 as u32;
pub const ml_nlink_emlsr_timeout_evt: u32 = 20 as u32;
pub const ml_nlink_nan_pre_enable_evt: u32 = 21 as u32;
pub const ml_nlink_nan_post_enable_evt: u32 = 22 as u32;
pub const ml_nlink_nan_post_disable_evt: u32 = 23 as u32;
pub const ml_nlink_acs_start_evt: u32 = 24 as u32;
pub const ml_nlink_acs_completed_evt: u32 = 25 as u32;

// enum mlo_disallowed_mode
pub const MLO_DISALLOWED_MODE_NO_RESTRICTION: u32 = 0 as u32;
pub const MLO_DISALLOWED_MODE_NO_MLMR: u32 = 1 as u32;
pub const MLO_DISALLOWED_MODE_NO_EMLSR: u32 = 2 as u32;
pub const MLO_DISALLOWED_MODE_NO_MLMR_EMLSR: u32 = 3 as u32;

// enum mlo_link_force_mode
pub const MLO_LINK_FORCE_MODE_ACTIVE: u32 = 1 as u32;
pub const MLO_LINK_FORCE_MODE_INACTIVE: u32 = 2 as u32;
pub const MLO_LINK_FORCE_MODE_ACTIVE_NUM: u32 = 3 as u32;
pub const MLO_LINK_FORCE_MODE_INACTIVE_NUM: u32 = 4 as u32;
pub const MLO_LINK_FORCE_MODE_NO_FORCE: u32 = 5 as u32;
pub const MLO_LINK_FORCE_MODE_ACTIVE_INACTIVE: u32 = 6 as u32;
pub const MLO_LINK_FORCE_MODE_NON_FORCE_UPDATE: u32 = 7 as u32;

// enum mlo_link_force_reason
pub const MLO_LINK_FORCE_REASON_CONNECT: u32 = 1 as u32;
pub const MLO_LINK_FORCE_REASON_DISCONNECT: u32 = 2 as u32;
pub const MLO_LINK_FORCE_REASON_LINK_REMOVAL: u32 = 3 as u32;
pub const MLO_LINK_FORCE_REASON_TDLS: u32 = 4 as u32;

// enum mlo_link_rej_cfg
pub const MLO_LINK_REJ_DISABLED: u32 = 0 as u32;
pub const MLO_LINK_REJ_RANGE: u32 = 1 as u32;
pub const MLO_LINK_REJ_THROUGHPUT: u32 = 2 as u32;
pub const MLO_LINK_REJ_CFG_MAX: u32 = 3 as u32;

// enum mlo_link_switch_req_state
pub const MLO_LINK_SWITCH_STATE_IDLE: u32 = 0 as u32;
pub const MLO_LINK_SWITCH_STATE_INIT: u32 = 1 as u32;
pub const MLO_LINK_SWITCH_STATE_DISCONNECT_CURR_LINK: u32 = 2 as u32;
pub const MLO_LINK_SWITCH_STATE_SET_MAC_ADDR: u32 = 3 as u32;
pub const MLO_LINK_SWITCH_STATE_CONNECT_NEW_LINK: u32 = 4 as u32;
pub const MLO_LINK_SWITCH_STATE_COMPLETE_SUCCESS: u32 = 5 as u32;
pub const MLO_LINK_SWITCH_STATE_ABORT_TRANS: u32 = 6 as u32;

// enum mlo_msg_type
pub const MLO_PEER_CREATE: u32 = 0 as u32;
pub const MLO_PEER_ASSOC: u32 = 1 as u32;
pub const MLO_PEER_ASSOC_FAIL: u32 = 2 as u32;
pub const MLO_PEER_DISCONNECT: u32 = 3 as u32;
pub const MLO_PEER_DEAUTH: u32 = 4 as u32;
pub const MLO_PEER_PENDING_AUTH: u32 = 5 as u32;
pub const MLO_BRIDGE_PEER_CREATE: u32 = 6 as u32;
pub const MLO_PEER_REASSOC: u32 = 7 as u32;

// enum mlo_peer_state
pub const ML_PEER_CREATED: u32 = 0 as u32;
pub const ML_PEER_ASSOC_DONE: u32 = 1 as u32;
pub const ML_PEER_DISCONN_INITIATED: u32 = 2 as u32;

// enum nl80211_chan_width
pub const NL80211_CHAN_WIDTH_20_NOHT: u32 = 0 as u32;
pub const NL80211_CHAN_WIDTH_20: u32 = 1 as u32;
pub const NL80211_CHAN_WIDTH_40: u32 = 2 as u32;
pub const NL80211_CHAN_WIDTH_80: u32 = 3 as u32;
pub const NL80211_CHAN_WIDTH_80P80: u32 = 4 as u32;
pub const NL80211_CHAN_WIDTH_160: u32 = 5 as u32;
pub const NL80211_CHAN_WIDTH_5: u32 = 6 as u32;
pub const NL80211_CHAN_WIDTH_10: u32 = 7 as u32;
pub const NL80211_CHAN_WIDTH_1: u32 = 8 as u32;
pub const NL80211_CHAN_WIDTH_2: u32 = 9 as u32;
pub const NL80211_CHAN_WIDTH_4: u32 = 10 as u32;
pub const NL80211_CHAN_WIDTH_8: u32 = 11 as u32;
pub const NL80211_CHAN_WIDTH_16: u32 = 12 as u32;
pub const NL80211_CHAN_WIDTH_320: u32 = 13 as u32;

// enum notifier_state
pub const NOTIFIER_STATE_NONE: u32 = 0 as u32;
pub const NOTIFIER_STATE_NOTIFYING: u32 = 1 as u32;

// enum peer_epcs_state
pub const EPCS_DOWN: u32 = 0 as u32;
pub const EPCS_ENABLE: u32 = 1 as u32;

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

// enum pld_recovery_reason
pub const PLD_REASON_DEFAULT: u32 = 0 as u32;
pub const PLD_REASON_LINK_DOWN: u32 = 1 as u32;

// enum pm_rd_type
pub const pm_rd_none: u32 = 0 as u32;
pub const pm_rd_dbs: u32 = 1 as u32;
pub const pm_rd_sbs_low_share: u32 = 2 as u32;
pub const pm_rd_sbs_upper_share: u32 = 3 as u32;
pub const pm_rd_sbs_switchable: u32 = 4 as u32;

// enum pmo_auto_pwr_detect_failure_mode
pub const PMO_FW_TO_CRASH_ON_PWR_FAILURE: u32 = 0 as u32;
pub const PMO_FW_TO_SEND_WOW_IND_ON_PWR_FAILURE: u32 = 1 as u32;
pub const PMO_FW_TO_REJUVENATE_ON_PWR_FAILURE: u32 = 2 as u32;
pub const PMO_AUTO_PWR_FAILURE_DETECT_DISABLE: u32 = 3 as u32;

// enum pmo_hw_filter_mode
pub const PMO_HW_FILTER_DISABLED: u32 = 0 as u32;
pub const PMO_HW_FILTER_NON_ARP_BC: u32 = 1 as u32;
pub const PMO_HW_FILTER_NON_ICMPV6_MC: u32 = 2 as u32;

// enum pmo_ns_addr_scope
pub const PMO_NS_ADDR_SCOPE_INVALID: u32 = 0 as u32;
pub const PMO_NS_ADDR_SCOPE_NODELOCAL: u32 = 1 as u32;
pub const PMO_NS_ADDR_SCOPE_LINKLOCAL: u32 = 2 as u32;
pub const PMO_NS_ADDR_SCOPE_SITELOCAL: u32 = 3 as u32;
pub const PMO_NS_ADDR_SCOPE_ORGLOCAL: u32 = 4 as u32;
pub const PMO_NS_ADDR_SCOPE_GLOBAL: u32 = 5 as u32;

// enum pmo_offload_trigger
pub const pmo_apps_suspend: u32 = 0 as u32;
pub const pmo_apps_resume: u32 = 1 as u32;
pub const pmo_runtime_suspend: u32 = 2 as u32;
pub const pmo_runtime_resume: u32 = 3 as u32;
pub const pmo_ipv4_change_notify: u32 = 4 as u32;
pub const pmo_ipv6_change_notify: u32 = 5 as u32;
pub const pmo_mc_list_change_notify: u32 = 6 as u32;
pub const pmo_ns_offload_dynamic_update: u32 = 7 as u32;
pub const pmo_peer_disconnect: u32 = 8 as u32;
pub const pmo_mcbc_setting_dynamic_update: u32 = 9 as u32;
pub const pmo_arp_ns_offload_dynamic_update: u32 = 10 as u32;
pub const pmo_offload_trigger_max: u32 = 11 as u32;

// enum pmo_page_fault_action
pub const PMO_PF_HOST_ACTION_NO_OP: u32 = 0 as u32;
pub const PMO_PF_HOST_ACTION_TRIGGER_SSR: u32 = 1 as u32;
pub const PMO_PF_HOST_ACTION_NOTIFY_APPS: u32 = 2 as u32;
pub const PMO_PF_HOST_ACTION_MAX: u32 = 3 as u32;

// enum pmo_rcv_pkt_fltr_type
pub const PMO_RCV_FILTER_TYPE_INVALID: u32 = 0 as u32;
pub const PMO_RCV_FILTER_TYPE_FILTER_PKT: u32 = 1 as u32;
pub const PMO_RCV_FILTER_TYPE_BUFFER_PKT: u32 = 2 as u32;
pub const PMO_RCV_FILTER_TYPE_MAX_ENUM_SIZE: u32 = 3 as u32;

// enum pmo_sta_powersave_param
pub const pmo_sta_ps_param_rx_wake_policy: u32 = 0 as u32;
pub const pmo_sta_ps_param_tx_wake_threshold: u32 = 1 as u32;
pub const pmo_sta_ps_param_pspoll_count: u32 = 2 as u32;
pub const pmo_sta_ps_param_inactivity_time: u32 = 3 as u32;
pub const pmo_sta_ps_param_uapsd: u32 = 4 as u32;
pub const pmo_sta_ps_param_advanced_power_pspoll_count: u32 = 5 as u32;
pub const pmo_sta_ps_enable_advanced_power: u32 = 6 as u32;
pub const pmo_sta_ps_param_advanced_power_max_tx_before_wake: u32 = 7 as u32;
pub const pmo_sta_ps_param_ito_repeat_count: u32 = 8 as u32;
pub const pmo_sta_ps_param_spec_wake_interval: u32 = 9 as u32;
pub const pmo_sta_ps_param_opm_level: u32 = 10 as u32;

// enum pmo_suspend_mode
pub const PMO_SUSPEND_NONE: u32 = 0 as u32;
pub const PMO_SUSPEND_LEGENCY: u32 = 1 as u32;
pub const PMO_SUSPEND_WOW: u32 = 2 as u32;
pub const PMO_SUSPEND_SHUTDOWN: u32 = 3 as u32;

// enum pmo_vdev_param_id
pub const pmo_vdev_param_listen_interval: u32 = 0 as u32;
pub const pmo_vdev_param_dtim_policy: u32 = 1 as u32;
pub const pmo_vdev_param_forced_dtim_count: u32 = 2 as u32;
pub const pmo_vdev_param_moddtim: u32 = 3 as u32;
pub const pmo_vdev_max_param: u32 = 4 as u32;

// enum pmo_wow_enable_type
pub const PMO_WOW_DISABLE_BOTH: u32 = 0 as u32;
pub const PMO_WOW_ENABLE_MAGIC_PATTERN: u32 = 1 as u32;
pub const PMO_WOW_ENABLE_PATTERN_BYTE: u32 = 2 as u32;
pub const PMO_WOW_ENABLE_BOTH: u32 = 3 as u32;

// enum pmo_wow_interface_pause
pub const PMO_WOW_INTERFACE_PAUSE_DEFAULT: u32 = 0 as u32;
pub const PMO_WOW_INTERFACE_PAUSE_ENABLE: u32 = 1 as u32;
pub const PMO_WOW_INTERFACE_PAUSE_DISABLE: u32 = 2 as u32;
pub const PMO_WOW_INTERFACE_PAUSE_COUNT: u32 = 3 as u32;

// enum pmo_wow_resume_trigger
pub const PMO_WOW_RESUME_TRIGGER_DEFAULT: u32 = 0 as u32;
pub const PMO_WOW_RESUME_TRIGGER_HTC_WAKEUP: u32 = 1 as u32;
pub const PMO_WOW_RESUME_TRIGGER_GPIO: u32 = 2 as u32;
pub const PMO_WOW_RESUME_TRIGGER_COUNT: u32 = 3 as u32;

// enum pmo_wow_state
pub const pmo_wow_state_none: u32 = 0 as u32;
pub const pmo_wow_state_legacy_d0: u32 = 1 as u32;
pub const pmo_wow_state_unified_d0: u32 = 2 as u32;
pub const pmo_wow_state_unified_d3: u32 = 3 as u32;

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

// enum policy_mgr_hw_mode_change
pub const POLICY_MGR_HW_MODE_NOT_IN_PROGRESS: u32 = 0 as u32;
pub const POLICY_MGR_SMM_IN_PROGRESS: u32 = 1 as u32;
pub const POLICY_MGR_DBS_IN_PROGRESS: u32 = 2 as u32;
pub const POLICY_MGR_SBS_IN_PROGRESS: u32 = 3 as u32;

// enum powersave_mode
pub const PMO_PS_ADVANCED_POWER_SAVE_DISABLE: u32 = 0 as u32;
pub const PMO_PS_ADVANCED_POWER_SAVE_ENABLE: u32 = 1 as u32;
pub const PMO_PS_ADVANCED_POWER_SAVE_USER_DEFINED: u32 = 2 as u32;
pub const PMO_PS_ADVANCED_POWER_SAVE_LATENCY_BASED: u32 = 3 as u32;

// enum qca_gpio_direction
pub const QCA_WLAN_GPIO_INPUT: u32 = 0 as u32;
pub const QCA_WLAN_GPIO_OUTPUT: u32 = 1 as u32;
pub const QCA_WLAN_GPIO_DIR_MAX: u32 = 2 as u32;

// enum qca_gpio_drive
pub const QCA_WLAN_GPIO_DRIVE_2MA: u32 = 0 as u32;
pub const QCA_WLAN_GPIO_DRIVE_4MA: u32 = 1 as u32;
pub const QCA_WLAN_GPIO_DRIVE_6MA: u32 = 2 as u32;
pub const QCA_WLAN_GPIO_DRIVE_8MA: u32 = 3 as u32;
pub const QCA_WLAN_GPIO_DRIVE_10MA: u32 = 4 as u32;
pub const QCA_WLAN_GPIO_DRIVE_12MA: u32 = 5 as u32;
pub const QCA_WLAN_GPIO_DRIVE_14MA: u32 = 6 as u32;
pub const QCA_WLAN_GPIO_DRIVE_16MA: u32 = 7 as u32;
pub const QCA_WLAN_GPIO_DRIVE_MAX: u32 = 8 as u32;

// enum qca_gpio_interrupt_mode
pub const QCA_WLAN_GPIO_INTMODE_DISABLE: u32 = 0 as u32;
pub const QCA_WLAN_GPIO_INTMODE_RISING_EDGE: u32 = 1 as u32;
pub const QCA_WLAN_GPIO_INTMODE_FALLING_EDGE: u32 = 2 as u32;
pub const QCA_WLAN_GPIO_INTMODE_BOTH_EDGE: u32 = 3 as u32;
pub const QCA_WLAN_GPIO_INTMODE_LEVEL_LOW: u32 = 4 as u32;
pub const QCA_WLAN_GPIO_INTMODE_LEVEL_HIGH: u32 = 5 as u32;
pub const QCA_WLAN_GPIO_INTMODE_MAX: u32 = 6 as u32;

// enum qca_gpio_pull_type
pub const QCA_WLAN_GPIO_PULL_NONE: u32 = 0 as u32;
pub const QCA_WLAN_GPIO_PULL_UP: u32 = 1 as u32;
pub const QCA_WLAN_GPIO_PULL_DOWN: u32 = 2 as u32;
pub const QCA_WLAN_GPIO_PULL_MAX: u32 = 3 as u32;

// enum qca_gpio_value
pub const QCA_WLAN_GPIO_LEVEL_LOW: u32 = 0 as u32;
pub const QCA_WLAN_GPIO_LEVEL_HIGH: u32 = 1 as u32;
pub const QCA_WLAN_GPIO_LEVEL_MAX: u32 = 2 as u32;

// enum qca_wlan_vendor_spectral_data_transport_mode
pub const QCA_WLAN_VENDOR_SPECTRAL_DATA_TRANSPORT_NETLINK: u32 = 0 as u32;
pub const QCA_WLAN_VENDOR_SPECTRAL_DATA_TRANSPORT_RELAY: u32 = 1 as u32;

// enum qca_wlan_vendor_spectral_scan_complete_status
pub const QCA_WLAN_VENDOR_SPECTRAL_SCAN_COMPLETE_STATUS_SUCCESSFUL: u32 = 0 as u32;
pub const QCA_WLAN_VENDOR_SPECTRAL_SCAN_COMPLETE_STATUS_TIMEOUT: u32 = 1 as u32;

// enum qca_wlan_vendor_spectral_scan_error_code
pub const QCA_WLAN_VENDOR_SPECTRAL_SCAN_ERR_PARAM_UNSUPPORTED: u32 = 0 as u32;
pub const QCA_WLAN_VENDOR_SPECTRAL_SCAN_ERR_MODE_UNSUPPORTED: u32 = 1 as u32;
pub const QCA_WLAN_VENDOR_SPECTRAL_SCAN_ERR_PARAM_INVALID_VALUE: u32 = 2 as u32;
pub const QCA_WLAN_VENDOR_SPECTRAL_SCAN_ERR_PARAM_NOT_INITIALIZED: u32 = 3 as u32;

// enum qca_wlan_vendor_spectral_scan_mode
pub const QCA_WLAN_VENDOR_SPECTRAL_SCAN_MODE_NORMAL: u32 = 0 as u32;
pub const QCA_WLAN_VENDOR_SPECTRAL_SCAN_MODE_AGILE: u32 = 1 as u32;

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

// enum qdf_driver_type
pub const QDF_DRIVER_TYPE_PRODUCTION: u32 = 0 as u32;
pub const QDF_DRIVER_TYPE_MFG: u32 = 1 as u32;
pub const QDF_DRIVER_TYPE_INVALID: u32 = 2147483647 as u32;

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

// enum qdf_iommu_attr
pub const QDF_DOMAIN_ATTR_GEOMETRY: u32 = 0 as u32;
pub const QDF_DOMAIN_ATTR_PAGING: u32 = 1 as u32;
pub const QDF_DOMAIN_ATTR_WINDOWS: u32 = 2 as u32;
pub const QDF_DOMAIN_ATTR_FSL_PAMU_STASH: u32 = 3 as u32;
pub const QDF_DOMAIN_ATTR_FSL_PAMU_ENABLE: u32 = 4 as u32;
pub const QDF_DOMAIN_ATTR_FSL_PAMUV1: u32 = 5 as u32;
pub const QDF_DOMAIN_ATTR_NESTING: u32 = 6 as u32;
pub const QDF_DOMAIN_ATTR_DMA_USE_FLUSH_QUEUE: u32 = 7 as u32;
pub const QDF_DOMAIN_ATTR_CONTEXT_BANK: u32 = 8 as u32;
pub const QDF_DOMAIN_ATTR_NON_FATAL_FAULTS: u32 = 9 as u32;
pub const QDF_DOMAIN_ATTR_S1_BYPASS: u32 = 10 as u32;
pub const QDF_DOMAIN_ATTR_ATOMIC: u32 = 11 as u32;
pub const QDF_DOMAIN_ATTR_SECURE_VMID: u32 = 12 as u32;
pub const QDF_DOMAIN_ATTR_FAST: u32 = 13 as u32;
pub const QDF_DOMAIN_ATTR_PGTBL_INFO: u32 = 14 as u32;
pub const QDF_DOMAIN_ATTR_USE_UPSTREAM_HINT: u32 = 15 as u32;
pub const QDF_DOMAIN_ATTR_EARLY_MAP: u32 = 16 as u32;
pub const QDF_DOMAIN_ATTR_PAGE_TABLE_IS_COHERENT: u32 = 17 as u32;
pub const QDF_DOMAIN_ATTR_PAGE_TABLE_FORCE_COHERENT: u32 = 18 as u32;
pub const QDF_DOMAIN_ATTR_USE_LLC_NWA: u32 = 19 as u32;
pub const QDF_DOMAIN_ATTR_SPLIT_TABLES: u32 = 20 as u32;
pub const QDF_DOMAIN_ATTR_FAULT_MODEL_NO_CFRE: u32 = 21 as u32;
pub const QDF_DOMAIN_ATTR_FAULT_MODEL_NO_STALL: u32 = 22 as u32;
pub const QDF_DOMAIN_ATTR_FAULT_MODEL_HUPCF: u32 = 23 as u32;
pub const QDF_DOMAIN_ATTR_MAX: u32 = 24 as u32;

// enum qdf_suspend_type
pub const QDF_SYSTEM_SUSPEND: u32 = 0 as u32;
pub const QDF_RUNTIME_SUSPEND: u32 = 1 as u32;
pub const QDF_UNIT_TEST_WOW_SUSPEND: u32 = 2 as u32;
pub const QDF_WOW_UNSUPPORTED_TYPE: u32 = 3 as u32;

// enum reg_wifi_band
pub const REG_BAND_2G: u32 = 0 as u32;
pub const REG_BAND_5G: u32 = 1 as u32;
pub const REG_BAND_6G: u32 = 2 as u32;
pub const REG_BAND_UNKNOWN: u32 = 3 as u32;

// enum roam_cfg_param
pub const RSSI_CHANGE_THRESHOLD: u32 = 0 as u32;
pub const BEACON_RSSI_WEIGHT: u32 = 1 as u32;
pub const HI_RSSI_DELAY_BTW_SCANS: u32 = 2 as u32;
pub const EMPTY_SCAN_REFRESH_PERIOD: u32 = 3 as u32;
pub const FULL_ROAM_SCAN_PERIOD: u32 = 4 as u32;
pub const ENABLE_SCORING_FOR_ROAM: u32 = 5 as u32;
pub const SCAN_MIN_CHAN_TIME: u32 = 6 as u32;
pub const SCAN_MAX_CHAN_TIME: u32 = 7 as u32;
pub const NEIGHBOR_SCAN_PERIOD: u32 = 8 as u32;
pub const ROAM_CONFIG_ENABLE: u32 = 9 as u32;
pub const ROAM_PREFERRED_CHAN: u32 = 10 as u32;
pub const ROAM_SPECIFIC_CHAN: u32 = 11 as u32;
pub const ROAM_RSSI_DIFF: u32 = 12 as u32;
pub const NEIGHBOUR_LOOKUP_THRESHOLD: u32 = 13 as u32;
pub const NEXT_RSSI_THRESHOLD: u32 = 14 as u32;
pub const SCAN_N_PROBE: u32 = 15 as u32;
pub const SCAN_HOME_AWAY: u32 = 16 as u32;
pub const NEIGHBOUR_SCAN_REFRESH_PERIOD: u32 = 17 as u32;
pub const ROAM_CONTROL_ENABLE: u32 = 18 as u32;
pub const UAPSD_MASK: u32 = 19 as u32;
pub const MOBILITY_DOMAIN: u32 = 20 as u32;
pub const IS_11R_CONNECTION: u32 = 21 as u32;
pub const ADAPTIVE_11R_CONNECTION: u32 = 22 as u32;
pub const HS_20_AP: u32 = 23 as u32;
pub const MBO_OCE_ENABLED_AP: u32 = 24 as u32;
pub const IS_SINGLE_PMK: u32 = 25 as u32;
pub const LOST_LINK_RSSI: u32 = 26 as u32;
pub const ROAM_BAND: u32 = 27 as u32;
pub const HI_RSSI_SCAN_RSSI_DELTA: u32 = 28 as u32;
pub const ROAM_RSSI_DIFF_6GHZ: u32 = 29 as u32;
pub const ROAM_RSSI_DELTA_6GHZ_TO_NON_6GHZ: u32 = 30 as u32;
pub const IS_DISABLE_BTM: u32 = 31 as u32;
pub const IS_ROAM_AGGRESSIVE: u32 = 32 as u32;
pub const ROAM_COMMON_AGGRESSIVE_MIN_ROAM_DELTA: u32 = 33 as u32;
pub const ROAM_AGGRESSIVE_SCORE_DELTA: u32 = 34 as u32;
pub const ROAM_AGGRESSIVE_SCAN_STEP_RSSI: u32 = 35 as u32;
pub const ROAM_AGGRESSIVE_NEIGHBOR_LOOKUP_RSSI_THRESHOLD: u32 = 36 as u32;

// enum roam_offload_state
pub const WLAN_ROAM_DEINIT: u32 = 0 as u32;
pub const WLAN_ROAM_INIT: u32 = 1 as u32;
pub const WLAN_ROAM_RSO_ENABLED: u32 = 2 as u32;
pub const WLAN_ROAM_RSO_STOPPED: u32 = 3 as u32;
pub const WLAN_ROAMING_IN_PROG: u32 = 4 as u32;
pub const WLAN_ROAM_SYNCH_IN_PROG: u32 = 5 as u32;
pub const WLAN_MLO_ROAM_SYNCH_IN_PROG: u32 = 6 as u32;

// enum sap_csa_reason_code
pub const CSA_REASON_UNKNOWN: u32 = 0 as u32;
pub const CSA_REASON_STA_CONNECT_DFS_TO_NON_DFS: u32 = 1 as u32;
pub const CSA_REASON_USER_INITIATED: u32 = 2 as u32;
pub const CSA_REASON_PEER_ACTION_FRAME: u32 = 3 as u32;
pub const CSA_REASON_PRE_CAC_SUCCESS: u32 = 4 as u32;
pub const CSA_REASON_CONCURRENT_STA_CHANGED_CHANNEL: u32 = 5 as u32;
pub const CSA_REASON_UNSAFE_CHANNEL: u32 = 6 as u32;
pub const CSA_REASON_LTE_COEX: u32 = 7 as u32;
pub const CSA_REASON_CONCURRENT_NAN_EVENT: u32 = 8 as u32;
pub const CSA_REASON_BAND_RESTRICTED: u32 = 9 as u32;
pub const CSA_REASON_DCS: u32 = 10 as u32;
pub const CSA_REASON_CHAN_DISABLED: u32 = 11 as u32;
pub const CSA_REASON_CHAN_PASSIVE: u32 = 12 as u32;
pub const CSA_REASON_GO_BSS_STARTED: u32 = 13 as u32;
pub const CSA_REASON_SAP_ACS: u32 = 14 as u32;
pub const CSA_REASON_SAP_FIX_CH_CONC_WITH_GO: u32 = 15 as u32;
pub const CSA_REASON_LL_LT_SAP_EVENT: u32 = 16 as u32;

// enum scan_flags
pub const FLAG_SCAN_ONLY_IF_RNR_FOUND: u32 = 1 as u32;

// enum scan_mode_6ghz
pub const SCAN_MODE_6G_NO_CHANNEL: u32 = 0 as u32;
pub const SCAN_MODE_6G_PSC_CHANNEL: u32 = 1 as u32;
pub const SCAN_MODE_6G_ALL_CHANNEL: u32 = 2 as u32;
pub const SCAN_MODE_6G_RNR_ONLY: u32 = 3 as u32;
pub const SCAN_MODE_6G_PSC_DUTY_CYCLE: u32 = 4 as u32;
pub const SCAN_MODE_6G_ALL_DUTY_CYCLE: u32 = 5 as u32;
pub const SCAN_MODE_6G_MAX: u32 = 5 as u32;

// enum scan_phy_mode
pub const SCAN_PHY_MODE_11A: u32 = 0 as u32;
pub const SCAN_PHY_MODE_11G: u32 = 1 as u32;
pub const SCAN_PHY_MODE_11B: u32 = 2 as u32;
pub const SCAN_PHY_MODE_11GONLY: u32 = 3 as u32;
pub const SCAN_PHY_MODE_11NA_HT20: u32 = 4 as u32;
pub const SCAN_PHY_MODE_11NG_HT20: u32 = 5 as u32;
pub const SCAN_PHY_MODE_11NA_HT40: u32 = 6 as u32;
pub const SCAN_PHY_MODE_11NG_HT40: u32 = 7 as u32;
pub const SCAN_PHY_MODE_11AC_VHT20: u32 = 8 as u32;
pub const SCAN_PHY_MODE_11AC_VHT40: u32 = 9 as u32;
pub const SCAN_PHY_MODE_11AC_VHT80: u32 = 10 as u32;
pub const SCAN_PHY_MODE_11AC_VHT20_2G: u32 = 11 as u32;
pub const SCAN_PHY_MODE_11AC_VHT40_2G: u32 = 12 as u32;
pub const SCAN_PHY_MODE_11AC_VHT80_2G: u32 = 13 as u32;
pub const SCAN_PHY_MODE_11AC_VHT80_80: u32 = 14 as u32;
pub const SCAN_PHY_MODE_11AC_VHT160: u32 = 15 as u32;
pub const SCAN_PHY_MODE_11AX_HE20: u32 = 16 as u32;
pub const SCAN_PHY_MODE_11AX_HE40: u32 = 17 as u32;
pub const SCAN_PHY_MODE_11AX_HE80: u32 = 18 as u32;
pub const SCAN_PHY_MODE_11AX_HE80_80: u32 = 19 as u32;
pub const SCAN_PHY_MODE_11AX_HE160: u32 = 20 as u32;
pub const SCAN_PHY_MODE_11AX_HE20_2G: u32 = 21 as u32;
pub const SCAN_PHY_MODE_11AX_HE40_2G: u32 = 22 as u32;
pub const SCAN_PHY_MODE_11AX_HE80_2G: u32 = 23 as u32;
pub const SCAN_PHY_MODE_11BE_EHT20: u32 = 24 as u32;
pub const SCAN_PHY_MODE_11BE_EHT40: u32 = 25 as u32;
pub const SCAN_PHY_MODE_11BE_EHT80: u32 = 26 as u32;
pub const SCAN_PHY_MODE_11BE_EHT80_80: u32 = 27 as u32;
pub const SCAN_PHY_MODE_11BE_EHT160: u32 = 28 as u32;
pub const SCAN_PHY_MODE_11BE_EHT160_160: u32 = 29 as u32;
pub const SCAN_PHY_MODE_11BE_EHT320: u32 = 30 as u32;
pub const SCAN_PHY_MODE_11BE_EHT20_2G: u32 = 31 as u32;
pub const SCAN_PHY_MODE_11BE_EHT40_2G: u32 = 32 as u32;
pub const SCAN_PHY_MODE_11BE_EHT80_2G: u32 = 33 as u32;
pub const SCAN_PHY_MODE_UNKNOWN: u32 = 34 as u32;
pub const SCAN_PHY_MODE_MAX: u32 = 34 as u32;

// enum scan_request_type
pub const SCAN_TYPE_DEFAULT: u32 = 0 as u32;
pub const SCAN_TYPE_P2P_SEARCH: u32 = 1 as u32;
pub const SCAN_TYPE_P2P_LISTEN: u32 = 2 as u32;
pub const SCAN_TYPE_RRM: u32 = 3 as u32;
pub const SCAN_TYPE_SCAN_FOR_CONNECT: u32 = 4 as u32;

// enum set_curr_control
pub const LINK_OVERWRITE: u32 = 0 as u32;
pub const LINK_CLR: u32 = 1 as u32;
pub const LINK_ADD: u32 = 2 as u32;

// enum set_link_source
pub const SET_LINK_FROM_CONCURRENCY: u32 = 0 as u32;
pub const SET_LINK_FROM_EMLSR_DOWNGRADE: u32 = 1 as u32;
pub const SET_LINK_FROM_VENDOR_CMD: u32 = 2 as u32;
pub const SET_LINK_FROM_TDLS: u32 = 3 as u32;
pub const SET_LINK_SOURCE_MAX: u32 = 4 as u32;

// enum spectral_160mhz_report_delivery_state
pub const SPECTRAL_REPORT_WAIT_PRIMARY80: u32 = 0 as u32;
pub const SPECTRAL_REPORT_RX_PRIMARY80: u32 = 1 as u32;
pub const SPECTRAL_REPORT_WAIT_SECONDARY80: u32 = 2 as u32;
pub const SPECTRAL_REPORT_RX_SECONDARY80: u32 = 3 as u32;

// enum spectral_capability_type
pub const SPECTRAL_CAP_PHYDIAG: u32 = 0 as u32;
pub const SPECTRAL_CAP_RADAR: u32 = 1 as u32;
pub const SPECTRAL_CAP_SPECTRAL_SCAN: u32 = 2 as u32;
pub const SPECTRAL_CAP_ADVNCD_SPECTRAL_SCAN: u32 = 3 as u32;

// enum spectral_cp_error_code
pub const SPECTRAL_SCAN_ERR_INVALID: u32 = 0 as u32;
pub const SPECTRAL_SCAN_ERR_PARAM_UNSUPPORTED: u32 = 1 as u32;
pub const SPECTRAL_SCAN_ERR_MODE_UNSUPPORTED: u32 = 2 as u32;
pub const SPECTRAL_SCAN_ERR_PARAM_INVALID_VALUE: u32 = 3 as u32;
pub const SPECTRAL_SCAN_ERR_PARAM_NOT_INITIALIZED: u32 = 4 as u32;

// enum spectral_data_transport_mode
pub const SPECTRAL_DATA_TRANSPORT_NETLINK: u32 = 0 as u32;
pub const SPECTRAL_DATA_TRANSPORT_RELAY: u32 = 1 as u32;
pub const SPECTRAL_DATA_TRANSPORT_MAX: u32 = 2 as u32;
pub const SPECTRAL_DATA_TRANSPORT_INVALID: u32 = 255 as u32;

// enum spectral_detector_id
pub const SPECTRAL_DETECTOR_ID_0: u32 = 0 as u32;
pub const SPECTRAL_DETECTOR_ID_1: u32 = 1 as u32;
pub const SPECTRAL_DETECTOR_ID_2: u32 = 2 as u32;
pub const SPECTRAL_DETECTOR_ID_MAX: u32 = 3 as u32;
pub const SPECTRAL_DETECTOR_ID_INVALID: u32 = 255 as u32;

// enum spectral_dma_debug
pub const SPECTRAL_DMA_RING_DEBUG: u32 = 0 as u32;
pub const SPECTRAL_DMA_BUFFER_DEBUG: u32 = 1 as u32;

// enum spectral_fftbin_size_war
pub const SPECTRAL_FFTBIN_SIZE_NO_WAR: u32 = 0 as u32;
pub const SPECTRAL_FFTBIN_SIZE_WAR_2BYTE_TO_1BYTE: u32 = 1 as u32;
pub const SPECTRAL_FFTBIN_SIZE_WAR_4BYTE_TO_1BYTE: u32 = 2 as u32;

// enum spectral_gen
pub const SPECTRAL_GEN1: u32 = 0 as u32;
pub const SPECTRAL_GEN2: u32 = 1 as u32;
pub const SPECTRAL_GEN3: u32 = 2 as u32;

// enum spectral_msg_buf_type
pub const SPECTRAL_MSG_BUF_NEW: u32 = 0 as u32;
pub const SPECTRAL_MSG_BUF_SAVED: u32 = 1 as u32;
pub const SPECTRAL_MSG_BUF_TYPE_MAX: u32 = 2 as u32;

// enum spectral_msg_type
pub const SPECTRAL_MSG_NORMAL_MODE: u32 = 0 as u32;
pub const SPECTRAL_MSG_AGILE_MODE: u32 = 1 as u32;
pub const SPECTRAL_MSG_INTERFERENCE_NOTIFICATION: u32 = 2 as u32;
pub const SPECTRAL_MSG_TYPE_MAX: u32 = 3 as u32;

// enum spectral_report_format_version
pub const SPECTRAL_REPORT_FORMAT_VERSION_1: u32 = 0 as u32;
pub const SPECTRAL_REPORT_FORMAT_VERSION_2: u32 = 1 as u32;

// enum spectral_report_mode
pub const SPECTRAL_REPORT_MODE_0: u32 = 0 as u32;
pub const SPECTRAL_REPORT_MODE_1: u32 = 1 as u32;
pub const SPECTRAL_REPORT_MODE_2: u32 = 2 as u32;
pub const SPECTRAL_REPORT_MODE_3: u32 = 3 as u32;
pub const SPECTRAL_REPORT_MODE_MAX: u32 = 4 as u32;

// enum spectral_scan_complete_status
pub const SPECTRAL_SCAN_COMPLETE_SUCCESS: u32 = 0 as u32;
pub const SPECTRAL_SCAN_COMPLETE_TIMEOUT: u32 = 1 as u32;
pub const SPECTRAL_SCAN_COMPLETE_MAX: u32 = 2 as u32;
pub const SPECTRAL_SCAN_COMPLETE_INVALID: u32 = 255 as u32;

// enum spectral_scan_mode
pub const SPECTRAL_SCAN_MODE_NORMAL: u32 = 0 as u32;
pub const SPECTRAL_SCAN_MODE_AGILE: u32 = 1 as u32;
pub const SPECTRAL_SCAN_MODE_MAX: u32 = 2 as u32;
pub const SPECTRAL_SCAN_MODE_INVALID: u32 = 255 as u32;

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

// enum t2lm_negotiation_support
pub const T2LM_NEGOTIATION_DISABLED: u32 = 0 as u32;
pub const T2LM_NEGOTIATION_ALL_TIDS_TO_SUBSET_OF_LINKS: u32 = 1 as u32;
pub const T2LM_NEGOTIATION_RESERVED: u32 = 2 as u32;
pub const T2LM_NEGOTIATION_DISJOINT_MAPPING: u32 = 3 as u32;
pub const T2LM_NEGOTIATION_LAST: u32 = 4 as u32;
pub const T2LM_NEGOTIATION_MAX: u32 = 3 as u32;

// enum target_if_spectral_info
pub const TARGET_IF_SPECTRAL_INFO_ACTIVE: u32 = 0 as u32;
pub const TARGET_IF_SPECTRAL_INFO_ENABLED: u32 = 1 as u32;
pub const TARGET_IF_SPECTRAL_INFO_PARAMS: u32 = 2 as u32;

// enum thermal_mgmt_action_code
pub const THERMAL_MGMT_ACTION_DEFAULT: u32 = 0 as u32;
pub const THERMAL_MGMT_ACTION_HALT_TRAFFIC: u32 = 1 as u32;
pub const THERMAL_MGMT_ACTION_NOTIFY_HOST: u32 = 2 as u32;
pub const THERMAL_MGMT_ACTION_CHAINSCALING: u32 = 3 as u32;

// enum thermal_stats_request_type
pub const thermal_stats_none: u32 = 0 as u32;
pub const thermal_stats_init: u32 = 1 as u32;
pub const thermal_stats_req: u32 = 2 as u32;
pub const thermal_stats_clear: u32 = 3 as u32;
pub const thermal_stats_current_all_sensors_temp: u32 = 4 as u32;

// enum thermal_throttle_level
pub const THERMAL_FULLPERF: u32 = 0 as u32;
pub const THERMAL_MITIGATION: u32 = 1 as u32;
pub const THERMAL_SHUTOFF: u32 = 2 as u32;
pub const THERMAL_SHUTDOWN_TARGET: u32 = 3 as u32;
pub const THERMAL_UNKNOWN: u32 = 4 as u32;

// enum wifi_driver_log_level
pub const WLAN_LOG_LEVEL_OFF: u32 = 0 as u32;
pub const WLAN_LOG_LEVEL_NORMAL: u32 = 1 as u32;
pub const WLAN_LOG_LEVEL_REPRO: u32 = 2 as u32;
pub const WLAN_LOG_LEVEL_ACTIVE: u32 = 3 as u32;

// enum wifi_ftm_pdev_cmd_type
pub const WIFI_FTM_CMD_IOCTL: u32 = 1 as u32;
pub const WIFI_FTM_CMD_NL80211: u32 = 2 as u32;
pub const WIFI_FTM_CMD_UNKNOWN: u32 = 3 as u32;

// enum wlan_cm_connect_fail_reason
pub const CM_NO_CANDIDATE_FOUND: u32 = 1 as u32;
pub const CM_ABORT_DUE_TO_NEW_REQ_RECVD: u32 = 2 as u32;
pub const CM_BSS_SELECT_IND_FAILED: u32 = 3 as u32;
pub const CM_PEER_CREATE_FAILED: u32 = 4 as u32;
pub const CM_JOIN_FAILED: u32 = 5 as u32;
pub const CM_JOIN_TIMEOUT: u32 = 6 as u32;
pub const CM_AUTH_FAILED: u32 = 7 as u32;
pub const CM_AUTH_TIMEOUT: u32 = 8 as u32;
pub const CM_ASSOC_FAILED: u32 = 9 as u32;
pub const CM_ASSOC_TIMEOUT: u32 = 10 as u32;
pub const CM_HW_MODE_FAILURE: u32 = 11 as u32;
pub const CM_SER_FAILURE: u32 = 12 as u32;
pub const CM_SER_TIMEOUT: u32 = 13 as u32;
pub const CM_GENERIC_FAILURE: u32 = 14 as u32;
pub const CM_VALID_CANDIDATE_CHECK_FAIL: u32 = 15 as u32;

// enum wlan_cm_rso_control_requestor
pub const RSO_INVALID_REQUESTOR: u32 = 0 as u32;
pub const RSO_START_BSS: u32 = 1 as u32;
pub const RSO_CHANNEL_SWITCH: u32 = 2 as u32;
pub const RSO_CONNECT_START: u32 = 4 as u32;
pub const RSO_SAP_CHANNEL_CHANGE: u32 = 8 as u32;
pub const RSO_NDP_CON_ON_NDI: u32 = 16 as u32;
pub const RSO_SET_PCL: u32 = 32 as u32;
pub const RSO_SET_LINK: u32 = 64 as u32;
pub const RSO_PASSTHRU_SET_CHANNEL: u32 = 128 as u32;

// enum wlan_cm_source
pub const CM_OSIF_CONNECT: u32 = 0 as u32;
pub const CM_ROAMING_HOST: u32 = 1 as u32;
pub const CM_ROAMING_NUD_FAILURE: u32 = 2 as u32;
pub const CM_ROAMING_FW: u32 = 3 as u32;
pub const CM_ROAMING_LINK_REMOVAL: u32 = 4 as u32;
pub const CM_OSIF_DISCONNECT: u32 = 5 as u32;
pub const CM_PEER_DISCONNECT: u32 = 6 as u32;
pub const CM_SB_DISCONNECT: u32 = 7 as u32;
pub const CM_MLME_DISCONNECT: u32 = 8 as u32;
pub const CM_INTERNAL_DISCONNECT: u32 = 9 as u32;
pub const CM_ROAM_DISCONNECT: u32 = 10 as u32;
pub const CM_OSIF_CFG_CONNECT: u32 = 11 as u32;
pub const CM_OSIF_CFG_DISCONNECT: u32 = 12 as u32;
pub const CM_MLO_LINK_VDEV_DISCONNECT: u32 = 13 as u32;
pub const CM_MLO_LINK_VDEV_CONNECT: u32 = 14 as u32;
pub const CM_MLO_ROAM_INTERNAL_DISCONNECT: u32 = 15 as u32;
pub const CM_MLO_LINK_SWITCH_CONNECT: u32 = 16 as u32;
pub const CM_MLO_LINK_SWITCH_DISCONNECT: u32 = 17 as u32;
pub const CM_ROAMING_USER: u32 = 18 as u32;
pub const CM_ROAMING_STA_SAP_MCC: u32 = 19 as u32;
pub const CM_SOURCE_MAX: u32 = 20 as u32;
pub const CM_SOURCE_INVALID: u32 = 20 as u32;

// enum wlan_crypto_auth_mode
pub const WLAN_CRYPTO_AUTH_NONE: u32 = 0 as u32;
pub const WLAN_CRYPTO_AUTH_OPEN: u32 = 1 as u32;
pub const WLAN_CRYPTO_AUTH_SHARED: u32 = 2 as u32;
pub const WLAN_CRYPTO_AUTH_8021X: u32 = 3 as u32;
pub const WLAN_CRYPTO_AUTH_AUTO: u32 = 4 as u32;
pub const WLAN_CRYPTO_AUTH_WPA: u32 = 5 as u32;
pub const WLAN_CRYPTO_AUTH_RSNA: u32 = 6 as u32;
pub const WLAN_CRYPTO_AUTH_CCKM: u32 = 7 as u32;
pub const WLAN_CRYPTO_AUTH_WAPI: u32 = 8 as u32;
pub const WLAN_CRYPTO_AUTH_SAE: u32 = 9 as u32;
pub const WLAN_CRYPTO_AUTH_FILS_SK: u32 = 10 as u32;
pub const WLAN_CRYPTO_AUTH_MAX: u32 = 11 as u32;

// enum wlan_crypto_cipher_type
pub const WLAN_CRYPTO_CIPHER_WEP: u32 = 0 as u32;
pub const WLAN_CRYPTO_CIPHER_TKIP: u32 = 1 as u32;
pub const WLAN_CRYPTO_CIPHER_AES_OCB: u32 = 2 as u32;
pub const WLAN_CRYPTO_CIPHER_AES_CCM: u32 = 3 as u32;
pub const WLAN_CRYPTO_CIPHER_WAPI_SMS4: u32 = 4 as u32;
pub const WLAN_CRYPTO_CIPHER_CKIP: u32 = 5 as u32;
pub const WLAN_CRYPTO_CIPHER_AES_CMAC: u32 = 6 as u32;
pub const WLAN_CRYPTO_CIPHER_AES_CCM_256: u32 = 7 as u32;
pub const WLAN_CRYPTO_CIPHER_AES_CMAC_256: u32 = 8 as u32;
pub const WLAN_CRYPTO_CIPHER_AES_GCM: u32 = 9 as u32;
pub const WLAN_CRYPTO_CIPHER_AES_GCM_256: u32 = 10 as u32;
pub const WLAN_CRYPTO_CIPHER_AES_GMAC: u32 = 11 as u32;
pub const WLAN_CRYPTO_CIPHER_AES_GMAC_256: u32 = 12 as u32;
pub const WLAN_CRYPTO_CIPHER_WAPI_GCM4: u32 = 13 as u32;
pub const WLAN_CRYPTO_CIPHER_FILS_AEAD: u32 = 14 as u32;
pub const WLAN_CRYPTO_CIPHER_WEP_40: u32 = 15 as u32;
pub const WLAN_CRYPTO_CIPHER_WEP_104: u32 = 16 as u32;
pub const WLAN_CRYPTO_CIPHER_NONE: u32 = 17 as u32;
pub const WLAN_CRYPTO_CIPHER_MAX: u32 = 18 as u32;
pub const WLAN_CRYPTO_CIPHER_INVALID: u32 = 19 as u32;

// enum wlan_crypto_key_mgmt
pub const WLAN_CRYPTO_KEY_MGMT_IEEE8021X: u32 = 0 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_PSK: u32 = 1 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_NONE: u32 = 2 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_IEEE8021X_NO_WPA: u32 = 3 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_WPA_NONE: u32 = 4 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_FT_IEEE8021X: u32 = 5 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_FT_PSK: u32 = 6 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_IEEE8021X_SHA256: u32 = 7 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_PSK_SHA256: u32 = 8 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_WPS: u32 = 9 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_SAE: u32 = 10 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_FT_SAE: u32 = 11 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_WAPI_PSK: u32 = 12 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_WAPI_CERT: u32 = 13 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_CCKM: u32 = 14 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_OSEN: u32 = 15 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_IEEE8021X_SUITE_B: u32 = 16 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_IEEE8021X_SUITE_B_192: u32 = 17 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_FILS_SHA256: u32 = 18 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_FILS_SHA384: u32 = 19 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_FT_FILS_SHA256: u32 = 20 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_FT_FILS_SHA384: u32 = 21 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_OWE: u32 = 22 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_DPP: u32 = 23 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_FT_IEEE8021X_SHA384: u32 = 24 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_FT_PSK_SHA384: u32 = 25 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_PSK_SHA384: u32 = 26 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_SAE_EXT_KEY: u32 = 27 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_FT_SAE_EXT_KEY: u32 = 28 as u32;
pub const WLAN_CRYPTO_KEY_MGMT_MAX: u32 = 29 as u32;

// enum wlan_crypto_key_type
pub const WLAN_CRYPTO_KEY_TYPE_UNICAST: u32 = 0 as u32;
pub const WLAN_CRYPTO_KEY_TYPE_GROUP: u32 = 1 as u32;

// enum wlan_crypto_param_type
pub const WLAN_CRYPTO_PARAM_AUTH_MODE: u32 = 0 as u32;
pub const WLAN_CRYPTO_PARAM_UCAST_CIPHER: u32 = 1 as u32;
pub const WLAN_CRYPTO_PARAM_MCAST_CIPHER: u32 = 2 as u32;
pub const WLAN_CRYPTO_PARAM_MGMT_CIPHER: u32 = 3 as u32;
pub const WLAN_CRYPTO_PARAM_CIPHER_CAP: u32 = 4 as u32;
pub const WLAN_CRYPTO_PARAM_RSN_CAP: u32 = 5 as u32;
pub const WLAN_CRYPTO_PARAM_RSNX_CAP: u32 = 6 as u32;
pub const WLAN_CRYPTO_PARAM_KEY_MGMT: u32 = 7 as u32;
pub const WLAN_CRYPTO_PARAM_PMKSA: u32 = 8 as u32;
pub const WLAN_CRYPTO_PARAM_RANDOM_PMKID: u32 = 9 as u32;

// enum wlan_emlsr_action_mode
pub const WLAN_EMLSR_MODE_DISABLED: u32 = 0 as u32;
pub const WLAN_EMLSR_MODE_ENTER: u32 = 1 as u32;
pub const WLAN_EMLSR_MODE_EXIT: u32 = 2 as u32;
pub const WLAN_EMLSR_MODE_LAST: u32 = 3 as u32;
pub const WLAN_EMLSR_MODE_MAX: u32 = 2 as u32;

// enum wlan_epcs_category
pub const WLAN_EPCS_CATEGORY_NONE: u32 = 0 as u32;
pub const WLAN_EPCS_CATEGORY_REQUEST: u32 = 3 as u32;
pub const WLAN_EPCS_CATEGORY_RESPONSE: u32 = 4 as u32;
pub const WLAN_EPCS_CATEGORY_TEARDOWN: u32 = 5 as u32;
pub const WLAN_EPCS_CATEGORY_INVALID: u32 = 6 as u32;

// enum wlan_epcs_evt
pub const WLAN_EPCS_EV_ACTION_FRAME_RX_REQ: u32 = 0 as u32;
pub const WLAN_EPCS_EV_ACTION_FRAME_TX_RESP: u32 = 1 as u32;
pub const WLAN_EPCS_EV_ACTION_FRAME_TX_REQ: u32 = 2 as u32;
pub const WLAN_EPCS_EV_ACTION_FRAME_RX_RESP: u32 = 3 as u32;
pub const WLAN_EPCS_EV_ACTION_FRAME_RX_TEARDOWN: u32 = 4 as u32;
pub const WLAN_EPCS_EV_ACTION_FRAME_TX_TEARDOWN: u32 = 5 as u32;
pub const WLAN_EPCS_EV_ACTION_FRAME_MAX: u32 = 6 as u32;

// enum wlan_fwol_southbound_event
pub const WLAN_FWOL_EVT_INVALID: u32 = 0 as u32;
pub const WLAN_FWOL_EVT_GET_ELNA_BYPASS_RESPONSE: u32 = 1 as u32;
pub const WLAN_FWOL_EVT_GET_THERMAL_STATS_RESPONSE: u32 = 2 as u32;
pub const WLAN_FWOL_EVT_LAST: u32 = 3 as u32;
pub const WLAN_FWOL_EVT_MAX: u32 = 2 as u32;

// enum wlan_green_ap_ll_ps_state
pub const WLAN_GREEN_AP_LL_PS_DISABLE: u32 = 0 as u32;
pub const WLAN_GREEN_AP_LL_PS_ENABLE: u32 = 1 as u32;

// enum wlan_green_ap_ps_event
pub const WLAN_GREEN_AP_PS_START_EVENT: u32 = 1 as u32;
pub const WLAN_GREEN_AP_PS_STOP_EVENT: u32 = 2 as u32;
pub const WLAN_GREEN_AP_ADD_STA_EVENT: u32 = 3 as u32;
pub const WLAN_GREEN_AP_DEL_STA_EVENT: u32 = 4 as u32;
pub const WLAN_GREEN_AP_ADD_MULTISTREAM_STA_EVENT: u32 = 5 as u32;
pub const WLAN_GREEN_AP_DEL_MULTISTREAM_STA_EVENT: u32 = 6 as u32;
pub const WLAN_GREEN_AP_PS_ON_EVENT: u32 = 7 as u32;
pub const WLAN_GREEN_AP_PS_WAIT_EVENT: u32 = 8 as u32;

// enum wlan_green_ap_ps_state
pub const WLAN_GREEN_AP_PS_IDLE_STATE: u32 = 1 as u32;
pub const WLAN_GREEN_AP_PS_OFF_STATE: u32 = 2 as u32;
pub const WLAN_GREEN_AP_PS_WAIT_STATE: u32 = 3 as u32;
pub const WLAN_GREEN_AP_PS_ON_STATE: u32 = 4 as u32;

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

// enum wlan_minidump_host_data
pub const WLAN_MD_CP_EXT_PDEV: u32 = 0 as u32;
pub const WLAN_MD_CP_EXT_PSOC: u32 = 1 as u32;
pub const WLAN_MD_CP_EXT_VDEV: u32 = 2 as u32;
pub const WLAN_MD_CP_EXT_PEER: u32 = 3 as u32;
pub const WLAN_MD_CP_MLO_DEV_CTX: u32 = 4 as u32;
pub const WLAN_MD_CP_MLO_AP: u32 = 5 as u32;
pub const WLAN_MD_CP_MLO_STA: u32 = 6 as u32;
pub const WLAN_MD_CP_MLO_BRG_STA: u32 = 7 as u32;
pub const WLAN_MD_CP_MLO_MGR_CTX: u32 = 8 as u32;
pub const WLAN_MD_CP_MLO_PEER_CTX: u32 = 9 as u32;
pub const WLAN_MD_CP_MGMT_TXRX_PDEV_CTX: u32 = 10 as u32;
pub const WLAN_MD_CP_MGMT_TXRX_STATS: u32 = 11 as u32;
pub const WLAN_MD_CP_MGMT_RX_REO_PDEV: u32 = 12 as u32;
pub const WLAN_MD_DP_MON_SOC: u32 = 13 as u32;
pub const WLAN_MD_DP_MON_PDEV: u32 = 14 as u32;
pub const WLAN_MD_DP_MON_VDEV: u32 = 15 as u32;
pub const WLAN_MD_DP_MON_PEER: u32 = 16 as u32;
pub const WLAN_MD_DP_TXRX_PEER: u32 = 17 as u32;
pub const WLAN_MD_DP_MLO_DEV_CTX: u32 = 18 as u32;
pub const WLAN_MD_DP_MLO_CTX: u32 = 19 as u32;
pub const WLAN_MD_DP_SOC: u32 = 20 as u32;
pub const WLAN_MD_DP_PDEV: u32 = 21 as u32;
pub const WLAN_MD_DP_VDEV: u32 = 22 as u32;
pub const WLAN_MD_DP_PEER: u32 = 23 as u32;
pub const WLAN_MD_DP_CFG_PDEV_CTXT: u32 = 24 as u32;
pub const WLAN_MD_DP_CFG_SOC_CTXT: u32 = 25 as u32;
pub const WLAN_MD_DP_SRNG_REO_DEST: u32 = 26 as u32;
pub const WLAN_MD_DP_SRNG_REO_EXCEPTION: u32 = 27 as u32;
pub const WLAN_MD_DP_SRNG_REO_CMD: u32 = 28 as u32;
pub const WLAN_MD_DP_SRNG_RX_REL: u32 = 29 as u32;
pub const WLAN_MD_DP_SRNG_REO_REINJECT: u32 = 30 as u32;
pub const WLAN_MD_DP_SRNG_REO_STATUS: u32 = 31 as u32;
pub const WLAN_MD_DP_SRNG_TCL_DATA: u32 = 32 as u32;
pub const WLAN_MD_DP_SRNG_TCL_CMD: u32 = 33 as u32;
pub const WLAN_MD_DP_SRNG_TCL_STATUS: u32 = 34 as u32;
pub const WLAN_MD_DP_SRNG_TX_COMP: u32 = 35 as u32;
pub const WLAN_MD_DP_SRNG_WBM_DESC_REL: u32 = 36 as u32;
pub const WLAN_MD_DP_SRNG_WBM_IDLE_LINK: u32 = 37 as u32;
pub const WLAN_MD_DP_LINK_DESC_BANK: u32 = 38 as u32;
pub const WLAN_MD_DP_SRNG_RXDMA_MON_STATUS: u32 = 39 as u32;
pub const WLAN_MD_DP_SRNG_RXDMA_MON_BUF: u32 = 40 as u32;
pub const WLAN_MD_DP_SRNG_RXDMA_MON_DST: u32 = 41 as u32;
pub const WLAN_MD_DP_SRNG_RXDMA_MON_DESC: u32 = 42 as u32;
pub const WLAN_MD_DP_SRNG_RXDMA_ERR_DST: u32 = 43 as u32;
pub const WLAN_MD_DP_HAL_SOC: u32 = 44 as u32;
pub const WLAN_MD_OBJMGR_GLOBAL: u32 = 45 as u32;
pub const WLAN_MD_DP_GLOBAL_CTX: u32 = 46 as u32;
pub const WLAN_MD_OBJMGR_PSOC: u32 = 47 as u32;
pub const WLAN_MD_OBJMGR_PSOC_TGT_INFO: u32 = 48 as u32;
pub const WLAN_MD_OBJMGR_PSOC_MLME: u32 = 49 as u32;
pub const WLAN_MD_OBJMGR_PSOC_SER: u32 = 50 as u32;
pub const WLAN_MD_OBJMGR_PDEV: u32 = 51 as u32;
pub const WLAN_MD_OBJMGR_PDEV_MLME: u32 = 52 as u32;
pub const WLAN_MD_OBJMGR_PDEV_AFC_REG: u32 = 53 as u32;
pub const WLAN_MD_OBJMGR_PDEV_TGT_INFO: u32 = 54 as u32;
pub const WLAN_MD_OBJMGR_PDEV_SER: u32 = 55 as u32;
pub const WLAN_MD_OBJMGR_VDEV: u32 = 56 as u32;
pub const WLAN_MD_OBJMGR_VDEV_MLME: u32 = 57 as u32;
pub const WLAN_MD_OBJMGR_VDEV_SM: u32 = 58 as u32;
pub const WLAN_MD_OBJMGR_VDEV_SER: u32 = 59 as u32;
pub const WLAN_MD_OBJMGR_PEER: u32 = 60 as u32;
pub const WLAN_MD_DP_SRNG_REO2PPE: u32 = 61 as u32;
pub const WLAN_MD_DP_SRNG_PPE2TCL: u32 = 62 as u32;
pub const WLAN_MD_DP_SRNG_PPE_RELEASE: u32 = 63 as u32;
pub const WLAN_MD_DP_SRNG_PPE_WBM2SW_RELEASE: u32 = 64 as u32;
pub const WLAN_MD_DP_SRNG_SW2RXDMA_LINK_RING: u32 = 65 as u32;
pub const WLAN_MD_MAX: u32 = 66 as u32;

// enum wlan_ml_bv_linfo_perstaprof_stactrl_nstrbmsz
pub const WLAN_ML_BV_LINFO_PERSTAPROF_STACTRL_NSTRBMSZ_1_OCTET: u32 = 0 as u32;
pub const WLAN_ML_BV_LINFO_PERSTAPROF_STACTRL_NSTRBMSZ_2_OCTETS: u32 = 1 as u32;
pub const WLAN_ML_BV_LINFO_PERSTAPROF_STACTRL_NSTRBMSZ_INVALIDSTART: u32 = 2 as u32;

// enum wlan_ml_variant
pub const WLAN_ML_VARIANT_BASIC: u32 = 0 as u32;
pub const WLAN_ML_VARIANT_PROBEREQ: u32 = 1 as u32;
pub const WLAN_ML_VARIANT_RECONFIG: u32 = 2 as u32;
pub const WLAN_ML_VARIANT_TDLS: u32 = 3 as u32;
pub const WLAN_ML_VARIANT_PRIORITYACCESS: u32 = 4 as u32;
pub const WLAN_ML_VARIANT_INVALIDSTART: u32 = 5 as u32;

// enum wlan_mlme_cfg_id
pub const WLAN_MLME_CFG_DTIM_PERIOD: u32 = 0 as u32;
pub const WLAN_MLME_CFG_SLOT_TIME: u32 = 1 as u32;
pub const WLAN_MLME_CFG_PROTECTION_MODE: u32 = 2 as u32;
pub const WLAN_MLME_CFG_BEACON_INTERVAL: u32 = 3 as u32;
pub const WLAN_MLME_CFG_LDPC: u32 = 4 as u32;
pub const WLAN_MLME_CFG_NSS: u32 = 5 as u32;
pub const WLAN_MLME_CFG_TSF_ADJUST: u32 = 6 as u32;
pub const WLAN_MLME_CFG_ASSOC_ID: u32 = 7 as u32;
pub const WLAN_MLME_CFG_VHT_CAPS: u32 = 8 as u32;
pub const WLAN_MLME_CFG_SUBFER: u32 = 9 as u32;
pub const WLAN_MLME_CFG_MUBFER: u32 = 10 as u32;
pub const WLAN_MLME_CFG_SUBFEE: u32 = 11 as u32;
pub const WLAN_MLME_CFG_MUBFEE: u32 = 12 as u32;
pub const WLAN_MLME_CFG_IMLICIT_BF: u32 = 13 as u32;
pub const WLAN_MLME_CFG_SOUNDING_DIM: u32 = 14 as u32;
pub const WLAN_MLME_CFG_BFEE_STS_CAP: u32 = 15 as u32;
pub const WLAN_MLME_CFG_TXBF_CAPS: u32 = 16 as u32;
pub const WLAN_MLME_CFG_HT_CAPS: u32 = 17 as u32;
pub const WLAN_MLME_CFG_HE_OPS: u32 = 18 as u32;
pub const WLAN_MLME_CFG_RTS_THRESHOLD: u32 = 19 as u32;
pub const WLAN_MLME_CFG_FRAG_THRESHOLD: u32 = 20 as u32;
pub const WLAN_MLME_CFG_PROBE_DELAY: u32 = 21 as u32;
pub const WLAN_MLME_CFG_REPEAT_PROBE_TIME: u32 = 22 as u32;
pub const WLAN_MLME_CFG_DROP_UNENCRY: u32 = 23 as u32;
pub const WLAN_MLME_CFG_TX_PWR_LIMIT: u32 = 24 as u32;
pub const WLAN_MLME_CFG_TX_POWER: u32 = 25 as u32;
pub const WLAN_MLME_CFG_AMPDU: u32 = 26 as u32;
pub const WLAN_MLME_CFG_AMPDU_SIZE: u32 = 27 as u32;
pub const WLAN_MLME_CFG_AMSDU: u32 = 28 as u32;
pub const WLAN_MLME_CFG_AMSDU_SIZE: u32 = 29 as u32;
pub const WLAN_MLME_CFG_SSID: u32 = 30 as u32;
pub const WLAN_MLME_CFG_SSID_LEN: u32 = 31 as u32;
pub const WLAN_MLME_CFG_OP_MODE: u32 = 32 as u32;
pub const WLAN_MLME_CFG_BMISS_FIRST_BCNT: u32 = 33 as u32;
pub const WLAN_MLME_CFG_BMISS_FINAL_BCNT: u32 = 34 as u32;
pub const WLAN_MLME_CFG_MIN_IDLE_INACTIVE_TIME: u32 = 35 as u32;
pub const WLAN_MLME_CFG_MAX_IDLE_INACTIVE_TIME: u32 = 36 as u32;
pub const WLAN_MLME_CFG_MAX_UNRESPONSIVE_INACTIVE_TIME: u32 = 37 as u32;
pub const WLAN_MLME_CFG_RATE_FLAGS: u32 = 38 as u32;
pub const WLAN_MLME_CFG_PER_BAND_TX_MGMT_RATE: u32 = 39 as u32;
pub const WLAN_MLME_CFG_MAX_RATE: u32 = 40 as u32;
pub const WLAN_MLME_CFG_TX_MGMT_RATE: u32 = 41 as u32;
pub const WLAN_MLME_CFG_TX_MGMT_RATE_CODE: u32 = 42 as u32;
pub const WLAN_MLME_CFG_TX_RTSCTS_RATE: u32 = 43 as u32;
pub const WLAN_MLME_CFG_TX_CHAINMASK: u32 = 44 as u32;
pub const WLAN_MLME_CFG_RX_CHAINMASK: u32 = 45 as u32;
pub const WLAN_MLME_CFG_PKT_POWERSAVE: u32 = 46 as u32;
pub const WLAN_MLME_CFG_MAX_LI_OF_MODDTIM: u32 = 47 as u32;
pub const WLAN_MLME_CFG_DYNDTIM_CNT: u32 = 48 as u32;
pub const WLAN_MLME_CFG_LISTEN_INTERVAL: u32 = 49 as u32;
pub const WLAN_MLME_CFG_MODDTIM_CNT: u32 = 50 as u32;
pub const WLAN_MLME_CFG_BEACON_BUFFER: u32 = 51 as u32;
pub const WLAN_MLME_CFG_BEACON_OFFSETS: u32 = 52 as u32;
pub const WLAN_MLME_CFG_PROFILE_IDX: u32 = 53 as u32;
pub const WLAN_MLME_CFG_PROFILE_NUM: u32 = 54 as u32;
pub const WLAN_MLME_CFG_MBSSID_FLAGS: u32 = 55 as u32;
pub const WLAN_MLME_CFG_VDEVID_TRANS: u32 = 56 as u32;
pub const WLAN_MLME_CFG_TRANS_BSSID: u32 = 57 as u32;
pub const WLAN_MLME_CFG_TYPE: u32 = 58 as u32;
pub const WLAN_MLME_CFG_SUBTYPE: u32 = 59 as u32;
pub const WLAN_MLME_CFG_UAPSD: u32 = 60 as u32;
pub const WLAN_MLME_CFG_TX_ENCAP_TYPE: u32 = 61 as u32;
pub const WLAN_MLME_CFG_RX_DECAP_TYPE: u32 = 62 as u32;
pub const WLAN_MLME_CFG_RATEMASK_TYPE: u32 = 63 as u32;
pub const WLAN_MLME_CFG_RATEMASK_LOWER32: u32 = 64 as u32;
pub const WLAN_MLME_CFG_RATEMASK_HIGHER32: u32 = 65 as u32;
pub const WLAN_MLME_CFG_RATEMASK_LOWER32_2: u32 = 66 as u32;
pub const WLAN_MLME_CFG_BCN_TX_RATE: u32 = 67 as u32;
pub const WLAN_MLME_CFG_BCN_TX_RATE_CODE: u32 = 68 as u32;
pub const WLAN_MLME_CFG_RATEMASK_CAPS: u32 = 69 as u32;
pub const WLAN_MLME_CFG_ENABLE_MULTI_GROUP_KEY: u32 = 70 as u32;
pub const WLAN_MLME_CFG_MAX_GROUP_KEYS: u32 = 71 as u32;
pub const WLAN_MLME_CFG_TX_STREAMS: u32 = 72 as u32;
pub const WLAN_MLME_CFG_RX_STREAMS: u32 = 73 as u32;
pub const WLAN_MLME_CFG_ENABLE_DISABLE_RTT_RESPONDER_ROLE: u32 = 74 as u32;
pub const WLAN_MLME_CFG_ENABLE_DISABLE_RTT_INITIATOR_ROLE: u32 = 75 as u32;
pub const WLAN_MLME_CFG_EHT_OPS: u32 = 76 as u32;
pub const WLAN_MLME_CFG_MAX: u32 = 77 as u32;

// enum wlan_mlo_link_switch_cnf_reason
pub const MLO_LINK_SWITCH_CNF_REASON_BSS_PARAMS_CHANGED: u32 = 1 as u32;
pub const MLO_LINK_SWITCH_CNF_REASON_CONCURRECNY_CONFLICT: u32 = 2 as u32;
pub const MLO_LINK_SWITCH_CNF_REASON_HOST_INTERNAL_ERROR: u32 = 3 as u32;
pub const MLO_LINK_SWITCH_CNF_REASON_MAX: u32 = 4 as u32;

// enum wlan_mlo_link_switch_cnf_status
pub const MLO_LINK_SWITCH_CNF_STATUS_ACCEPT: u32 = 0 as u32;
pub const MLO_LINK_SWITCH_CNF_STATUS_REJECT: u32 = 1 as u32;
pub const MLO_LINK_SWITCH_CNF_STATUS_MAX: u32 = 2 as u32;

// enum wlan_mlo_link_switch_notify_reason
pub const MLO_LINK_SWITCH_NOTIFY_REASON_PRE_START_PRE_SER: u32 = 0 as u32;
pub const MLO_LINK_SWITCH_NOTIFY_REASON_PRE_START_POST_SER: u32 = 1 as u32;
pub const MLO_LINK_SWITCH_NOTIFY_REASON_STOP_FAILURE: u32 = 2 as u32;
pub const MLO_LINK_SWITCH_NOTIFY_REASON_STOP_SUCCESS: u32 = 3 as u32;

// enum wlan_mlo_link_switch_reason
pub const MLO_LINK_SWITCH_REASON_RSSI_CHANGE: u32 = 1 as u32;
pub const MLO_LINK_SWITCH_REASON_LOW_QUALITY: u32 = 2 as u32;
pub const MLO_LINK_SWITCH_REASON_C2_CHANGE: u32 = 3 as u32;
pub const MLO_LINK_SWITCH_REASON_HOST_FORCE: u32 = 4 as u32;
pub const MLO_LINK_SWITCH_REASON_T2LM: u32 = 5 as u32;
pub const MLO_LINK_SWITCH_REASON_MAX: u32 = 6 as u32;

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

// enum wlan_peer_state
pub const WLAN_INIT_STATE: u32 = 1 as u32;
pub const WLAN_JOIN_STATE: u32 = 2 as u32;
pub const WLAN_AUTH_STATE: u32 = 3 as u32;
pub const WLAN_ASSOC_STATE: u32 = 4 as u32;
pub const WLAN_WAITKEY_STATE: u32 = 5 as u32;
pub const WLAN_CONNECTED_STATE: u32 = 6 as u32;
pub const WLAN_PREAUTH_STATE: u32 = 7 as u32;
pub const WLAN_DISCONNECT_STATE: u32 = 8 as u32;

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

// enum wlan_reason_code
pub const REASON_UNSPEC_FAILURE: u32 = 1 as u32;
pub const REASON_PREV_AUTH_NOT_VALID: u32 = 2 as u32;
pub const REASON_DEAUTH_NETWORK_LEAVING: u32 = 3 as u32;
pub const REASON_DISASSOC_DUE_TO_INACTIVITY: u32 = 4 as u32;
pub const REASON_DISASSOC_AP_BUSY: u32 = 5 as u32;
pub const REASON_CLASS2_FRAME_FROM_NON_AUTH_STA: u32 = 6 as u32;
pub const REASON_CLASS3_FRAME_FROM_NON_ASSOC_STA: u32 = 7 as u32;
pub const REASON_DISASSOC_NETWORK_LEAVING: u32 = 8 as u32;
pub const REASON_STA_NOT_AUTHENTICATED: u32 = 9 as u32;
pub const REASON_BAD_PWR_CAPABILITY: u32 = 10 as u32;
pub const REASON_BAD_SUPPORTED_CHANNELS: u32 = 11 as u32;
pub const REASON_DISASSOC_BSS_TRANSITION: u32 = 12 as u32;
pub const REASON_INVALID_IE: u32 = 13 as u32;
pub const REASON_MIC_FAILURE: u32 = 14 as u32;
pub const REASON_4WAY_HANDSHAKE_TIMEOUT: u32 = 15 as u32;
pub const REASON_GROUP_KEY_UPDATE_TIMEOUT: u32 = 16 as u32;
pub const REASON_IN_4WAY_DIFFERS: u32 = 17 as u32;
pub const REASON_INVALID_GROUP_CIPHER: u32 = 18 as u32;
pub const REASON_INVALID_PAIRWISE_CIPHER: u32 = 19 as u32;
pub const REASON_INVALID_AKMP: u32 = 20 as u32;
pub const REASON_UNSUPPORTED_RSNE_VER: u32 = 21 as u32;
pub const REASON_INVALID_RSNE_CAPABILITIES: u32 = 22 as u32;
pub const REASON_1X_AUTH_FAILURE: u32 = 23 as u32;
pub const REASON_CIPHER_SUITE_REJECTED: u32 = 24 as u32;
pub const REASON_TDLS_PEER_UNREACHABLE: u32 = 25 as u32;
pub const REASON_TDLS_UNSPEC: u32 = 26 as u32;
pub const REASON_DISASSOC_SSP_REQUESTED: u32 = 27 as u32;
pub const REASON_NO_SSP_ROAMING_AGREEMENT: u32 = 28 as u32;
pub const REASON_BAD_CIPHER_OR_AKM: u32 = 29 as u32;
pub const REASON_LOCATION_NOT_AUTHORIZED: u32 = 30 as u32;
pub const REASON_SERVICE_CHANGE_PRECLUDES_TS: u32 = 31 as u32;
pub const REASON_QOS_UNSPECIFIED: u32 = 32 as u32;
pub const REASON_NO_BANDWIDTH: u32 = 33 as u32;
pub const REASON_XS_UNACKED_FRAMES: u32 = 34 as u32;
pub const REASON_EXCEEDED_TXOP: u32 = 35 as u32;
pub const REASON_STA_LEAVING: u32 = 36 as u32;
pub const REASON_END_TS_BA_DLS: u32 = 37 as u32;
pub const REASON_UNKNOWN_TS_BA: u32 = 38 as u32;
pub const REASON_TIMEDOUT: u32 = 39 as u32;
pub const REASON_PEERKEY_MISMATCH: u32 = 45 as u32;
pub const REASON_AUTHORIZED_ACCESS_LIMIT_REACHED: u32 = 46 as u32;
pub const REASON_EXTERNAL_SERVICE_REQUIREMENTS: u32 = 47 as u32;
pub const REASON_INVALID_FT_ACTION_FRAME_COUNT: u32 = 48 as u32;
pub const REASON_INVALID_PMKID: u32 = 49 as u32;
pub const REASON_INVALID_MDE: u32 = 50 as u32;
pub const REASON_INVALID_FTE: u32 = 51 as u32;
pub const REASON_MESH_PEERING_CANCELLED: u32 = 52 as u32;
pub const REASON_MESH_MAX_PEERS: u32 = 53 as u32;
pub const REASON_MESH_CONFIG_POLICY_VIOLATION: u32 = 54 as u32;
pub const REASON_MESH_CLOSE_RCVD: u32 = 55 as u32;
pub const REASON_MESH_MAX_RETRIES: u32 = 56 as u32;
pub const REASON_MESH_CONFIRM_TIMEOUT: u32 = 57 as u32;
pub const REASON_MESH_INVALID_GTK: u32 = 58 as u32;
pub const REASON_MESH_INCONSISTENT_PARAMS: u32 = 59 as u32;
pub const REASON_MESH_INVALID_SECURITY_CAP: u32 = 60 as u32;
pub const REASON_MESH_PATH_ERROR_NO_PROXY_INFO: u32 = 61 as u32;
pub const REASON_MESH_PATH_ERROR_NO_FORWARDING_INFO: u32 = 62 as u32;
pub const REASON_MESH_PATH_ERROR_DEST_UNREACHABLE: u32 = 63 as u32;
pub const REASON_MAC_ADDRESS_ALREADY_EXISTS_IN_MBSS: u32 = 64 as u32;
pub const REASON_MESH_CHANNEL_SWITCH_REGULATORY_REQ: u32 = 65 as u32;
pub const REASON_MESH_CHANNEL_SWITCH_UNSPECIFIED: u32 = 66 as u32;
pub const REASON_POOR_RSSI_CONDITIONS: u32 = 71 as u32;
pub const REASON_KEY_FAIL_TO_INSTALL: u32 = 65514 as u32;
pub const REASON_PROP_START: u32 = 65515 as u32;
pub const REASON_FW_TRIGGERED_LINK_SWITCH: u32 = 65516 as u32;
pub const REASON_HOST_TRIGGERED_LINK_DELETE: u32 = 65517 as u32;
pub const REASON_OCI_MISMATCH: u32 = 65518 as u32;
pub const REASON_HOST_TRIGGERED_ROAM_FAILURE: u32 = 65519 as u32;
pub const REASON_FW_TRIGGERED_ROAM_FAILURE: u32 = 65520 as u32;
pub const REASON_GATEWAY_REACHABILITY_FAILURE: u32 = 65521 as u32;
pub const REASON_UNSUPPORTED_CHANNEL_CSA: u32 = 65522 as u32;
pub const REASON_OPER_CHANNEL_DISABLED_INDOOR: u32 = 65523 as u32;
pub const REASON_OPER_CHANNEL_USER_DISABLED: u32 = 65524 as u32;
pub const REASON_DEVICE_RECOVERY: u32 = 65525 as u32;
pub const REASON_KEY_TIMEOUT: u32 = 65526 as u32;
pub const REASON_OPER_CHANNEL_BAND_CHANGE: u32 = 65527 as u32;
pub const REASON_IFACE_DOWN: u32 = 65528 as u32;
pub const REASON_PEER_XRETRY_FAIL: u32 = 65529 as u32;
pub const REASON_PEER_INACTIVITY: u32 = 65530 as u32;
pub const REASON_SA_QUERY_TIMEOUT: u32 = 65531 as u32;
pub const REASON_CHANNEL_SWITCH_FAILED: u32 = 65532 as u32;
pub const REASON_BEACON_MISSED: u32 = 65533 as u32;
pub const REASON_USER_TRIGGERED_ROAM_FAILURE: u32 = 65534 as u32;
pub const REASON_HOST_TRIGGERED_SILENT_DEAUTH: u32 = 65535 as u32;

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

// enum wlan_sm_trace_type
pub const SM_EVENT_STATE_TRANSITION: u32 = 1 as u32;
pub const SM_EVENT_MSG_PROCESSING: u32 = 2 as u32;

// enum wlan_status_code
pub const STATUS_SUCCESS: u32 = 0 as u32;
pub const STATUS_UNSPECIFIED_FAILURE: u32 = 1 as u32;
pub const STATUS_TDLS_WAKEUP_REJECT: u32 = 3 as u32;
pub const STATUS_SECURITY_DISABLED: u32 = 5 as u32;
pub const STATUS_UNACCEPTABLE_LIFETIME: u32 = 6 as u32;
pub const STATUS_NOT_IN_SAME_BSS: u32 = 7 as u32;
pub const STATUS_CAPS_UNSUPPORTED: u32 = 10 as u32;
pub const STATUS_REASSOC_NO_ASSOC: u32 = 11 as u32;
pub const STATUS_ASSOC_DENIED_UNSPEC: u32 = 12 as u32;
pub const STATUS_NOT_SUPPORTED_AUTH_ALG: u32 = 13 as u32;
pub const STATUS_UNKNOWN_AUTH_TRANSACTION: u32 = 14 as u32;
pub const STATUS_CHALLENGE_FAIL: u32 = 15 as u32;
pub const STATUS_AUTH_TIMEOUT: u32 = 16 as u32;
pub const STATUS_AP_UNABLE_TO_HANDLE_NEW_STA: u32 = 17 as u32;
pub const STATUS_ASSOC_DENIED_RATES: u32 = 18 as u32;
pub const STATUS_ASSOC_DENIED_NOSHORT: u32 = 19 as u32;
pub const STATUS_SPEC_MGMT_REQUIRED: u32 = 22 as u32;
pub const STATUS_PWR_CAPABILITY_NOT_VALID: u32 = 23 as u32;
pub const STATUS_SUPPORTED_CHANNEL_NOT_VALID: u32 = 24 as u32;
pub const STATUS_ASSOC_DENIED_NO_SHORT_SLOT_TIME: u32 = 25 as u32;
pub const STATUS_ASSOC_DENIED_NO_HT: u32 = 27 as u32;
pub const STATUS_R0KH_UNREACHABLE: u32 = 28 as u32;
pub const STATUS_ASSOC_DENIED_NO_PCO: u32 = 29 as u32;
pub const STATUS_ASSOC_REJECTED_TEMPORARILY: u32 = 30 as u32;
pub const STATUS_ROBUST_MGMT_FRAME_POLICY_VIOLATION: u32 = 31 as u32;
pub const STATUS_UNSPECIFIED_QOS_FAILURE: u32 = 32 as u32;
pub const STATUS_DENIED_INSUFFICIENT_BANDWIDTH: u32 = 33 as u32;
pub const STATUS_DENIED_POOR_CHANNEL_CONDITIONS: u32 = 34 as u32;
pub const STATUS_DENIED_QOS_NOT_SUPPORTED: u32 = 35 as u32;
pub const STATUS_REQUEST_DECLINED: u32 = 37 as u32;
pub const STATUS_INVALID_PARAMETERS: u32 = 38 as u32;
pub const STATUS_REJECTED_WITH_SUGGESTED_CHANGES: u32 = 39 as u32;
pub const STATUS_INVALID_IE: u32 = 40 as u32;
pub const STATUS_GROUP_CIPHER_NOT_VALID: u32 = 41 as u32;
pub const STATUS_PAIRWISE_CIPHER_NOT_VALID: u32 = 42 as u32;
pub const STATUS_AKMP_NOT_VALID: u32 = 43 as u32;
pub const STATUS_UNSUPPORTED_RSN_IE_VERSION: u32 = 44 as u32;
pub const STATUS_INVALID_RSN_IE_CAPAB: u32 = 45 as u32;
pub const STATUS_CIPHER_REJECTED_PER_POLICY: u32 = 46 as u32;
pub const STATUS_TS_NOT_CREATED: u32 = 47 as u32;
pub const STATUS_DIRECT_LINK_NOT_ALLOWED: u32 = 48 as u32;
pub const STATUS_DEST_STA_NOT_PRESENT: u32 = 49 as u32;
pub const STATUS_DEST_STA_NOT_QOS_STA: u32 = 50 as u32;
pub const STATUS_ASSOC_DENIED_LISTEN_INT_TOO_LARGE: u32 = 51 as u32;
pub const STATUS_INVALID_FT_ACTION_FRAME_COUNT: u32 = 52 as u32;
pub const STATUS_INVALID_PMKID: u32 = 53 as u32;
pub const STATUS_DENIED_STA_AFFILIATED_WITH_MLD_WITH_EXISTING_MLD_ASSOC: u32 = 130 as u32;
pub const STATUS_EPCS_DENIED_UNAUTHORIZED: u32 = 131 as u32;
pub const STATUS_EPCS_DENIED_OTHER_REASON: u32 = 132 as u32;
pub const STATUS_DENIED_TID_TO_LINK_MAPPING: u32 = 133 as u32;
pub const STATUS_PREFERRED_TID_TO_LINK_MAPPING_SUGGESTED: u32 = 134 as u32;
pub const STATUS_DENIED_EHT_NOT_SUPPORTED: u32 = 135 as u32;
pub const STATUS_DENIED_LINK_ON_WHICH_THE_ASSOC_FRAME_IS_TXED_NOT_ACCEPTED: u32 = 139 as u32;
pub const STATUS_EPCS_DENIED_VERIFICATION_FAILURE: u32 = 140 as u32;
pub const STATUS_DENIED_OPERATION_PARAMETER_UPDATE: u32 = 141 as u32;
pub const STATUS_PROP_START: u32 = 65528 as u32;
pub const STATUS_NO_NETWORK_FOUND: u32 = 65528 as u32;
pub const STATUS_AUTH_TX_FAIL: u32 = 65529 as u32;
pub const STATUS_AUTH_NO_ACK_RECEIVED: u32 = 65530 as u32;
pub const STATUS_AUTH_NO_RESP_RECEIVED: u32 = 65531 as u32;
pub const STATUS_ASSOC_TX_FAIL: u32 = 65532 as u32;
pub const STATUS_ASSOC_NO_ACK_RECEIVED: u32 = 65533 as u32;
pub const STATUS_ASSOC_NO_RESP_RECEIVED: u32 = 65534 as u32;

// enum wlan_t2lm_category
pub const WLAN_T2LM_CATEGORY_NONE: u32 = 0 as u32;
pub const WLAN_T2LM_CATEGORY_REQUEST: u32 = 1 as u32;
pub const WLAN_T2LM_CATEGORY_RESPONSE: u32 = 2 as u32;
pub const WLAN_T2LM_CATEGORY_TEARDOWN: u32 = 3 as u32;
pub const WLAN_T2LM_CATEGORY_INVALID: u32 = 4 as u32;

// enum wlan_t2lm_direction
pub const WLAN_T2LM_DL_DIRECTION: u32 = 0 as u32;
pub const WLAN_T2LM_UL_DIRECTION: u32 = 1 as u32;
pub const WLAN_T2LM_BIDI_DIRECTION: u32 = 2 as u32;
pub const WLAN_T2LM_MAX_DIRECTION: u32 = 3 as u32;
pub const WLAN_T2LM_INVALID_DIRECTION: u32 = 4 as u32;

// enum wlan_t2lm_enable
pub const WLAN_T2LM_NOT_SUPPORTED: u32 = 0 as u32;
pub const WLAN_T2LM_MAP_ALL_TIDS_TO_SAME_LINK_SET: u32 = 1 as u32;
pub const WLAN_T2LM_MAP_RESERVED: u32 = 2 as u32;
pub const WLAN_T2LM_MAP_EACH_TID_TO_SAME_OR_DIFFERENET_LINK_SET: u32 = 3 as u32;
pub const WLAN_T2LM_ENABLE_INVALID: u32 = 4 as u32;

// enum wlan_t2lm_evt
pub const WLAN_T2LM_EV_ACTION_FRAME_RX_REQ: u32 = 0 as u32;
pub const WLAN_T2LM_EV_ACTION_FRAME_TX_RESP: u32 = 1 as u32;
pub const WLAN_T2LM_EV_ACTION_FRAME_TX_REQ: u32 = 2 as u32;
pub const WLAN_T2LM_EV_ACTION_FRAME_RX_RESP: u32 = 3 as u32;
pub const WLAN_T2LM_EV_ACTION_FRAME_RX_TEARDOWN: u32 = 4 as u32;
pub const WLAN_T2LM_EV_ACTION_FRAME_TX_TEARDOWN: u32 = 5 as u32;
pub const WLAN_T2LM_EV_ACTION_FRAME_MAX: u32 = 6 as u32;

// enum wlan_t2lm_resp_frm_type
pub const WLAN_T2LM_RESP_TYPE_SUCCESS: u32 = 0 as u32;
pub const WLAN_T2LM_RESP_TYPE_DENIED_TID_TO_LINK_MAPPING: u32 = 133 as u32;
pub const WLAN_T2LM_RESP_TYPE_PREFERRED_TID_TO_LINK_MAPPING: u32 = 134 as u32;
pub const WLAN_T2LM_RESP_TYPE_INVALID: u32 = 135 as u32;

// enum wlan_t2lm_status
pub const WLAN_MAP_SWITCH_TIMER_TSF: u32 = 0 as u32;
pub const WLAN_MAP_SWITCH_TIMER_EXPIRED: u32 = 1 as u32;
pub const WLAN_EXPECTED_DUR_EXPIRED: u32 = 2 as u32;

// enum wlan_t2lm_tx_status
pub const WLAN_T2LM_TX_STATUS_NONE: u32 = 0 as u32;
pub const WLAN_T2LM_TX_STATUS_SUCCESS: u32 = 1 as u32;
pub const WLAN_T2LM_TX_STATUS_FAILURE: u32 = 2 as u32;
pub const WLAN_T2LM_TX_STATUS_RX_TIMEOUT: u32 = 3 as u32;
pub const WLAN_T2LM_TX_STATUS_INVALID: u32 = 4 as u32;

// enum wlan_tdls_peer_delete_reason
pub const TDLS_PEER_DEL_REASON_NONE: u32 = 0 as u32;
pub const TDLS_PEER_DEL_REASON_ROAMING: u32 = 1 as u32;
pub const TDLS_PEER_DEL_REASON_VDEV_REPURPOSE: u32 = 2 as u32;
pub const TDLS_PEER_DEL_REASON_LINK_STATE_SWITCH: u32 = 3 as u32;

// enum wlan_ttlm_sm_evt
pub const WLAN_TTLM_SM_EV_TX_ACTION_REQ: u32 = 0 as u32;
pub const WLAN_TTLM_SM_EV_TX_ACTION_REQ_START: u32 = 1 as u32;
pub const WLAN_TTLM_SM_EV_TX_ACTION_REQ_ACTIVE: u32 = 2 as u32;
pub const WLAN_TTLM_SM_EV_TX_ACTION_RSP: u32 = 3 as u32;
pub const WLAN_TTLM_SM_EV_RX_ACTION_REQ: u32 = 4 as u32;
pub const WLAN_TTLM_SM_EV_RX_ACTION_RSP: u32 = 5 as u32;
pub const WLAN_TTLM_SM_EV_BEACON: u32 = 6 as u32;
pub const WLAN_TTLM_SM_EV_BTM_LINK_DISABLE: u32 = 7 as u32;
pub const WLAN_TTLM_SM_EV_TX_TEARDOWN: u32 = 8 as u32;
pub const WLAN_TTLM_SM_EV_RX_TEARDOWN: u32 = 9 as u32;
pub const WLAN_TTLM_SM_EV_TIMEOUT: u32 = 10 as u32;
pub const WLAN_TTLM_SM_EV_TTLM_REQ_TIMEOUT: u32 = 11 as u32;
pub const WLAN_TTLM_SM_EV_MAX: u32 = 12 as u32;

// enum wlan_ttlm_sm_state
pub const WLAN_TTLM_S_INIT: u32 = 0 as u32;
pub const WLAN_TTLM_S_INPROGRESS: u32 = 1 as u32;
pub const WLAN_TTLM_S_NEGOTIATED: u32 = 2 as u32;
pub const WLAN_TTLM_S_MAX: u32 = 3 as u32;
pub const WLAN_TTLM_SS_STA_INPROGRESS: u32 = 4 as u32;
pub const WLAN_TTLM_SS_AP_ACTION_INPROGRESS: u32 = 5 as u32;
pub const WLAN_TTLM_SS_AP_BEACON_INPROGRESS: u32 = 6 as u32;
pub const WLAN_TTLM_SS_AP_BTM_INPROGRESS: u32 = 7 as u32;
pub const WLAN_TTLM_SS_TEARDOWN_INPROGRESS: u32 = 8 as u32;
pub const WLAN_TTLM_SS_MAX: u32 = 9 as u32;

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

// enum wlan_vdev_sm_evt
pub const WLAN_VDEV_SM_EV_START: u32 = 0 as u32;
pub const WLAN_VDEV_SM_EV_START_REQ: u32 = 1 as u32;
pub const WLAN_VDEV_SM_EV_RESTART_REQ: u32 = 2 as u32;
pub const WLAN_VDEV_SM_EV_START_RESP: u32 = 3 as u32;
pub const WLAN_VDEV_SM_EV_RESTART_RESP: u32 = 4 as u32;
pub const WLAN_VDEV_SM_EV_START_REQ_FAIL: u32 = 5 as u32;
pub const WLAN_VDEV_SM_EV_RESTART_REQ_FAIL: u32 = 6 as u32;
pub const WLAN_VDEV_SM_EV_START_SUCCESS: u32 = 7 as u32;
pub const WLAN_VDEV_SM_EV_CONN_PROGRESS: u32 = 8 as u32;
pub const WLAN_VDEV_SM_EV_STA_CONN_START: u32 = 9 as u32;
pub const WLAN_VDEV_SM_EV_DFS_CAC_WAIT: u32 = 10 as u32;
pub const WLAN_VDEV_SM_EV_DFS_CAC_COMPLETED: u32 = 11 as u32;
pub const WLAN_VDEV_SM_EV_DOWN: u32 = 12 as u32;
pub const WLAN_VDEV_SM_EV_CONNECTION_FAIL: u32 = 13 as u32;
pub const WLAN_VDEV_SM_EV_STOP_RESP: u32 = 14 as u32;
pub const WLAN_VDEV_SM_EV_STOP_FAIL: u32 = 15 as u32;
pub const WLAN_VDEV_SM_EV_DOWN_FAIL: u32 = 16 as u32;
pub const WLAN_VDEV_SM_EV_DISCONNECT_COMPLETE: u32 = 17 as u32;
pub const WLAN_VDEV_SM_EV_SUSPEND_RESTART: u32 = 18 as u32;
pub const WLAN_VDEV_SM_EV_HOST_RESTART: u32 = 19 as u32;
pub const WLAN_VDEV_SM_EV_UP_HOST_RESTART: u32 = 20 as u32;
pub const WLAN_VDEV_SM_EV_FW_VDEV_RESTART: u32 = 21 as u32;
pub const WLAN_VDEV_SM_EV_UP_FAIL: u32 = 22 as u32;
pub const WLAN_VDEV_SM_EV_RADAR_DETECTED: u32 = 23 as u32;
pub const WLAN_VDEV_SM_EV_CSA_RESTART: u32 = 24 as u32;
pub const WLAN_VDEV_SM_EV_CSA_COMPLETE: u32 = 25 as u32;
pub const WLAN_VDEV_SM_EV_MLME_DOWN_REQ: u32 = 26 as u32;
pub const WLAN_VDEV_SM_EV_DOWN_COMPLETE: u32 = 27 as u32;
pub const WLAN_VDEV_SM_EV_ROAM: u32 = 28 as u32;
pub const WLAN_VDEV_SM_EV_STOP_REQ: u32 = 29 as u32;
pub const WLAN_VDEV_SM_EV_CHAN_SWITCH_DISABLED: u32 = 30 as u32;
pub const WLAN_VDEV_SM_EV_MLO_SYNC_COMPLETE: u32 = 31 as u32;
pub const WLAN_VDEV_SM_EV_SUSPEND_CSA_RESTART: u32 = 32 as u32;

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

// enum wmi_host_hw_mode_config_type
pub const WMI_HOST_HW_MODE_SINGLE: u32 = 0 as u32;
pub const WMI_HOST_HW_MODE_DBS: u32 = 1 as u32;
pub const WMI_HOST_HW_MODE_SBS_PASSIVE: u32 = 2 as u32;
pub const WMI_HOST_HW_MODE_SBS: u32 = 3 as u32;
pub const WMI_HOST_HW_MODE_DBS_SBS: u32 = 4 as u32;
pub const WMI_HOST_HW_MODE_DBS_OR_SBS: u32 = 5 as u32;
pub const WMI_HOST_HW_MODE_DBS_2G_5G: u32 = 6 as u32;
pub const WMI_HOST_HW_MODE_2G_PHYB: u32 = 7 as u32;
pub const WMI_HOST_HW_MODE_EMLSR: u32 = 8 as u32;
pub const WMI_HOST_HW_MODE_AUX_EMLSR_SINGLE: u32 = 9 as u32;
pub const WMI_HOST_HW_MODE_AUX_EMLSR_SPLIT: u32 = 10 as u32;
pub const WMI_HOST_HW_MODE_MAX: u32 = 11 as u32;
pub const WMI_HOST_HW_MODE_DETECT: u32 = 12 as u32;

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union __anon_rec_137a4a6a6640 {
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_137a4a6a6640 {}
impl __anon_rec_137a4a6a6640 {
    #[inline(always)]
    pub const unsafe fn __bf_get_dcm(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_dcm(this: *mut Self, __val: u32) {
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
    #[inline(always)]
    pub const unsafe fn __bf_get_gi(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_gi(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_ldpc(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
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
    pub const unsafe fn __bf_set_ldpc(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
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
    pub const unsafe fn __bf_get_ltf_size(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_ltf_size(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_ppdu_type(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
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
    pub const unsafe fn __bf_set_ppdu_type(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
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
    pub const unsafe fn __bf_get_stbc(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_stbc(this: *mut Self, __val: u32) {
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
}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_137a4a6a6640>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_137a4a6a6640>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub union __anon_rec_1cbcc8365f22 {
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_1cbcc8365f22 {}
impl __anon_rec_1cbcc8365f22 {
    #[inline(always)]
    pub const unsafe fn __bf_get_scan_policy_colocated_6ghz(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_scan_policy_colocated_6ghz(this: *mut Self, __val: u32) {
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
}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_1cbcc8365f22>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_1cbcc8365f22>()];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_25e8a465b986 {
    pub post_set_link: __anon_rec_76afe7585ff3,
    pub csa_start: __anon_rec_f914a3c001e9,
    pub tdls: __anon_rec_fa6d3543a625,
    pub vendor: __anon_rec_a0b07746a041,
    pub csa_end: __anon_rec_8c7850df0aa3,
    pub link_switch: __anon_rec_9fc45d1e3d9d,
    pub _kforge_size_pad: [u8; 24],
}
unsafe impl Sync for __anon_rec_25e8a465b986 {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_25e8a465b986>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_25e8a465b986>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5bb719b52d2b {
    pub tqh_first: *mut wlan_crypto_key_entry, // offset=0
    pub tqh_last: *mut *mut wlan_crypto_key_entry, // offset=8
}
unsafe impl Sync for __anon_rec_5bb719b52d2b {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_5bb719b52d2b>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_5bb719b52d2b>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_5bb719b52d2b, tqh_first)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_5bb719b52d2b, tqh_last)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5f6fd92b1111 {
    pub tqh_first: *mut wlan_crypto_key_entry, // offset=0
    pub tqh_last: *mut *mut wlan_crypto_key_entry, // offset=8
}
unsafe impl Sync for __anon_rec_5f6fd92b1111 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_5f6fd92b1111>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_5f6fd92b1111>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_5f6fd92b1111, tqh_first)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_5f6fd92b1111, tqh_last)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6ffefa12042e {
    pub mask: u32, // offset=0
    pub idx_bits: u32, // offset=4
    pub bins: *mut __anon_rec_5f6fd92b1111, // offset=8
}
unsafe impl Sync for __anon_rec_6ffefa12042e {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_6ffefa12042e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_6ffefa12042e>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_6ffefa12042e, mask)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_6ffefa12042e, idx_bits)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_6ffefa12042e, bins)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_76afe7585ff3 {
    pub post_re_evaluate_loops: u8, // offset=0
}
unsafe impl Sync for __anon_rec_76afe7585ff3 {}
const _: [(); 1] = [(); core::mem::size_of::<__anon_rec_76afe7585ff3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_76afe7585ff3>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_76afe7585ff3, post_re_evaluate_loops)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8c7850df0aa3 {
    pub csa_failed: bool, // offset=0
    _pad_0: [u8; 1],
}
unsafe impl Sync for __anon_rec_8c7850df0aa3 {}
const _: [(); 2] = [(); core::mem::size_of::<__anon_rec_8c7850df0aa3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8c7850df0aa3>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_8c7850df0aa3, csa_failed)];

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9023579a0cfe {
    pub bytes_abcd: u32, // offset=0
    pub bytes_ef: u16, // offset=4
    _pad_0: [u8; 2],
}
unsafe impl Sync for __anon_rec_9023579a0cfe {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_9023579a0cfe>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_9023579a0cfe>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_9023579a0cfe, bytes_abcd)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_9023579a0cfe, bytes_ef)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9fc45d1e3d9d {
    _pad_0: [u8; 1],
    pub new_ieee_link_id: u8, // offset=1
    _pad_1: [u8; 6],
    pub reason: u32, // offset=8
}
unsafe impl Sync for __anon_rec_9fc45d1e3d9d {}
const _: [(); 12] = [(); core::mem::size_of::<__anon_rec_9fc45d1e3d9d>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_9fc45d1e3d9d>()];
const _: [(); 1] = [(); core::mem::offset_of!(__anon_rec_9fc45d1e3d9d, new_ieee_link_id)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_9fc45d1e3d9d, reason)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a0b07746a041 {
    pub link_ctrl_mode: u32, // offset=0
    pub link_num: u8, // offset=4
    _pad_0: [u8; 3],
    pub link_bitmap: u32, // offset=8
    pub link_bitmap2: u32, // offset=12
    pub mode: u32, // offset=16
    pub reason: u32, // offset=20
}
unsafe impl Sync for __anon_rec_a0b07746a041 {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_a0b07746a041>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_a0b07746a041>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_a0b07746a041, link_ctrl_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_a0b07746a041, link_num)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_a0b07746a041, link_bitmap)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_a0b07746a041, link_bitmap2)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_a0b07746a041, mode)];
const _: [(); 20] = [(); core::mem::offset_of!(__anon_rec_a0b07746a041, reason)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a519904540ab {
    pub status_code: [u8; 2], // offset=0
}
unsafe impl Sync for __anon_rec_a519904540ab {}
const _: [(); 2] = [(); core::mem::size_of::<__anon_rec_a519904540ab>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a519904540ab>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_a519904540ab, status_code)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a8c007ba0ce6 {
    pub tqh_first: *mut wlan_crypto_key_entry, // offset=0
    pub tqh_last: *mut *mut wlan_crypto_key_entry, // offset=8
}
unsafe impl Sync for __anon_rec_a8c007ba0ce6 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_a8c007ba0ce6>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_a8c007ba0ce6>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_a8c007ba0ce6, tqh_first)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_a8c007ba0ce6, tqh_last)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aa37061ea1db {
    pub tqe_next: *mut wlan_crypto_key_entry, // offset=0
    pub tqe_prev: *mut *mut wlan_crypto_key_entry, // offset=8
}
unsafe impl Sync for __anon_rec_aa37061ea1db {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_aa37061ea1db>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_aa37061ea1db>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_aa37061ea1db, tqe_next)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_aa37061ea1db, tqe_prev)];

// kernel-abi | clang sizeof=24 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_aa7e56d723aa {
    pub mu_peer_addr: [[u8; 6]; 4],
    pub su_peer_addr: [u8; 6],
    pub _kforge_size_pad: [u8; 24],
}
unsafe impl Sync for __anon_rec_aa7e56d723aa {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_aa7e56d723aa>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aa7e56d723aa>()];

// kernel-abi | clang sizeof=68 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_aac76fedf9e6 {
    pub lphb_enable_req: pmo_lphb_enable_req,
    pub lphb_tcp_params: pmo_lphb_tcp_params,
    pub lphb_tcp_filter_req: pmo_lphb_tcp_filter_req,
    pub lphb_udp_params: pmo_lphb_udp_params,
    pub lphb_udp_filter_req: pmo_lphb_udp_filter_req,
    pub _kforge_size_pad: [u8; 68],
}
unsafe impl Sync for __anon_rec_aac76fedf9e6 {}
const _: [(); 68] = [(); core::mem::size_of::<__anon_rec_aac76fedf9e6>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_aac76fedf9e6>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_adb72439cebe {
    pub tqh_first: *mut wlan_crypto_key_entry, // offset=0
    pub tqh_last: *mut *mut wlan_crypto_key_entry, // offset=8
}
unsafe impl Sync for __anon_rec_adb72439cebe {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_adb72439cebe>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_adb72439cebe>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_adb72439cebe, tqh_first)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_adb72439cebe, tqh_last)];

// kernel-abi | clang sizeof=6 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ade4c477dcfe {
    pub bytes_ab: u16, // offset=0
    pub bytes_cd: u16, // offset=2
    pub bytes_ef: u16, // offset=4
}
unsafe impl Sync for __anon_rec_ade4c477dcfe {}
const _: [(); 6] = [(); core::mem::size_of::<__anon_rec_ade4c477dcfe>()];
const _: [(); 2] = [(); core::mem::align_of::<__anon_rec_ade4c477dcfe>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_ade4c477dcfe, bytes_ab)];
const _: [(); 2] = [(); core::mem::offset_of!(__anon_rec_ade4c477dcfe, bytes_cd)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_ade4c477dcfe, bytes_ef)];

// kernel-abi | clang sizeof=18 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_b1d974a8fc0a {
    pub i_addr1: [u8; 6],
    pub i_addr2: [u8; 6],
    pub i_addr3: [u8; 6],
    pub _kforge_size_pad: [u8; 18],
}
unsafe impl Sync for __anon_rec_b1d974a8fc0a {}
const _: [(); 18] = [(); core::mem::size_of::<__anon_rec_b1d974a8fc0a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b1d974a8fc0a>()];

// kernel-abi | clang sizeof=18 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_cfd98b16eb40 {
    pub i_addr2: [u8; 6],
    pub i_addr3: [u8; 6],
    pub i_addr1: [u8; 6],
    pub _kforge_size_pad: [u8; 18],
}
unsafe impl Sync for __anon_rec_cfd98b16eb40 {}
const _: [(); 18] = [(); core::mem::size_of::<__anon_rec_cfd98b16eb40>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cfd98b16eb40>()];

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

// kernel-abi | clang sizeof=136 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_f8b2135168ce {
    pub meta_enh: enh_cfr_metadata,
    pub _kforge_size_pad: [u8; 136],
}
unsafe impl Sync for __anon_rec_f8b2135168ce {}
const _: [(); 136] = [(); core::mem::size_of::<__anon_rec_f8b2135168ce>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8b2135168ce>()];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f914a3c001e9 {
    pub curr_ch_freq: u32, // offset=0
    pub tgt_ch_freq: u32, // offset=4
    pub wait_set_link: bool, // offset=8
    _pad_0: [u8; 3],
}
unsafe impl Sync for __anon_rec_f914a3c001e9 {}
const _: [(); 12] = [(); core::mem::size_of::<__anon_rec_f914a3c001e9>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_f914a3c001e9>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_f914a3c001e9, curr_ch_freq)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_f914a3c001e9, tgt_ch_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_f914a3c001e9, wait_set_link)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fa6d3543a625 {
    pub link_bitmap: u32, // offset=0
    pub vdev_count: u8, // offset=4
    pub mlo_vdev_lst: [u8; 2], // offset=5
    _pad_0: [u8; 1],
    pub mode: u32, // offset=8
    pub reason: u32, // offset=12
}
unsafe impl Sync for __anon_rec_fa6d3543a625 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_fa6d3543a625>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_fa6d3543a625>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_fa6d3543a625, link_bitmap)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_fa6d3543a625, vdev_count)];
const _: [(); 5] = [(); core::mem::offset_of!(__anon_rec_fa6d3543a625, mlo_vdev_lst)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_fa6d3543a625, mode)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_fa6d3543a625, reason)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ffe0e68315d8 {
    pub tqh_first: *mut wlan_crypto_key_entry, // offset=0
    pub tqh_last: *mut *mut wlan_crypto_key_entry, // offset=8
}
unsafe impl Sync for __anon_rec_ffe0e68315d8 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_ffe0e68315d8>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_ffe0e68315d8>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_ffe0e68315d8, tqh_first)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_ffe0e68315d8, tqh_last)];

// kernel-abi | clang sizeof=632 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __qdf_device {
    _pad_0: [u8; 40],
    pub dev: *mut device, // offset=40
    _pad_1: [u8; 544],
    pub bus_type: i32, // offset=592
    _pad_2: [u8; 12],
    pub smmu_s1_enabled: bool, // offset=608
    _pad_3: [u8; 7],
    pub domain: *mut iommu_domain, // offset=616
    _pad_4: [u8; 8],
}
unsafe impl Sync for __qdf_device {}
const _: [(); 632] = [(); core::mem::size_of::<__qdf_device>()];
const _: [(); 8] = [(); core::mem::align_of::<__qdf_device>()];
const _: [(); 40] = [(); core::mem::offset_of!(__qdf_device, dev)];
const _: [(); 592] = [(); core::mem::offset_of!(__qdf_device, bus_type)];
const _: [(); 608] = [(); core::mem::offset_of!(__qdf_device, smmu_s1_enabled)];
const _: [(); 616] = [(); core::mem::offset_of!(__qdf_device, domain)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __qdf_hrtimer_data_internal_t {
    _pad_0: [u8; 104],
}
unsafe impl Sync for __qdf_hrtimer_data_internal_t {}
const _: [(); 104] = [(); core::mem::size_of::<__qdf_hrtimer_data_internal_t>()];
const _: [(); 8] = [(); core::mem::align_of::<__qdf_hrtimer_data_internal_t>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __qdf_shared_mem_info {
    _pad_0: [u8; 32],
}
unsafe impl Sync for __qdf_shared_mem_info {}
const _: [(); 32] = [(); core::mem::size_of::<__qdf_shared_mem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<__qdf_shared_mem_info>()];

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

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct _cds_sched_context {
    _empty: [u8; 0],
}
unsafe impl Sync for _cds_sched_context {}
const _: [(); 0] = [(); core::mem::size_of::<_cds_sched_context>()];
const _: [(); 1] = [(); core::mem::align_of::<_cds_sched_context>()];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct ac_param_record {
    pub aci_aifsn: u8, // offset=0
    pub ecw_min_max: u8, // offset=1
    pub txop_limit: u16, // offset=2
}
unsafe impl Sync for ac_param_record {}
const _: [(); 4] = [(); core::mem::size_of::<ac_param_record>()];
const _: [(); 1] = [(); core::mem::align_of::<ac_param_record>()];
const _: [(); 0] = [(); core::mem::offset_of!(ac_param_record, aci_aifsn)];
const _: [(); 1] = [(); core::mem::offset_of!(ac_param_record, ecw_min_max)];
const _: [(); 2] = [(); core::mem::offset_of!(ac_param_record, txop_limit)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct action_frm_hdr {
    pub action_category: u8, // offset=0
    pub action_code: u8, // offset=1
}
unsafe impl Sync for action_frm_hdr {}
const _: [(); 2] = [(); core::mem::size_of::<action_frm_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<action_frm_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(action_frm_hdr, action_category)];
const _: [(); 1] = [(); core::mem::offset_of!(action_frm_hdr, action_code)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct action_oui_search_attr {
    pub ie_data: *mut u8, // offset=0
    pub ie_length: u32, // offset=8
    _pad_0: [u8; 20],
}
unsafe impl Sync for action_oui_search_attr {}
const _: [(); 32] = [(); core::mem::size_of::<action_oui_search_attr>()];
const _: [(); 8] = [(); core::mem::align_of::<action_oui_search_attr>()];
const _: [(); 0] = [(); core::mem::offset_of!(action_oui_search_attr, ie_data)];
const _: [(); 8] = [(); core::mem::offset_of!(action_oui_search_attr, ie_length)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct adaptive_dwelltime_params {
    _pad_0: [u8; 4],
    pub is_enabled: bool, // offset=4
    pub dwelltime_mode: u8, // offset=5
    pub lpf_weight: u8, // offset=6
    pub passive_mon_intval: u8, // offset=7
    pub wifi_act_threshold: u8, // offset=8
    _pad_1: [u8; 3],
}
unsafe impl Sync for adaptive_dwelltime_params {}
const _: [(); 12] = [(); core::mem::size_of::<adaptive_dwelltime_params>()];
const _: [(); 4] = [(); core::mem::align_of::<adaptive_dwelltime_params>()];
const _: [(); 4] = [(); core::mem::offset_of!(adaptive_dwelltime_params, is_enabled)];
const _: [(); 5] = [(); core::mem::offset_of!(adaptive_dwelltime_params, dwelltime_mode)];
const _: [(); 6] = [(); core::mem::offset_of!(adaptive_dwelltime_params, lpf_weight)];
const _: [(); 7] = [(); core::mem::offset_of!(adaptive_dwelltime_params, passive_mon_intval)];
const _: [(); 8] = [(); core::mem::offset_of!(adaptive_dwelltime_params, wifi_act_threshold)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aid_search {
    pub ml_peer: *mut wlan_mlo_peer_context, // offset=0
    pub aid: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for aid_search {}
const _: [(); 16] = [(); core::mem::size_of::<aid_search>()];
const _: [(); 8] = [(); core::mem::align_of::<aid_search>()];
const _: [(); 0] = [(); core::mem::offset_of!(aid_search, ml_peer)];
const _: [(); 8] = [(); core::mem::offset_of!(aid_search, aid)];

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

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct beacon_interval_arg {
    pub curr_vdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub curr_bss_opmode: u32, // offset=4
    pub ch_freq: u32, // offset=8
    pub bss_beacon_interval: u16, // offset=12
    _pad_1: [u8; 2],
    pub status: u32, // offset=16
    pub is_done: bool, // offset=20
    pub update_beacon_interval: bool, // offset=21
    _pad_2: [u8; 2],
}
unsafe impl Sync for beacon_interval_arg {}
const _: [(); 24] = [(); core::mem::size_of::<beacon_interval_arg>()];
const _: [(); 4] = [(); core::mem::align_of::<beacon_interval_arg>()];
const _: [(); 0] = [(); core::mem::offset_of!(beacon_interval_arg, curr_vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(beacon_interval_arg, curr_bss_opmode)];
const _: [(); 8] = [(); core::mem::offset_of!(beacon_interval_arg, ch_freq)];
const _: [(); 12] = [(); core::mem::offset_of!(beacon_interval_arg, bss_beacon_interval)];
const _: [(); 16] = [(); core::mem::offset_of!(beacon_interval_arg, status)];
const _: [(); 20] = [(); core::mem::offset_of!(beacon_interval_arg, is_done)];
const _: [(); 21] = [(); core::mem::offset_of!(beacon_interval_arg, update_beacon_interval)];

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

// kernel-abi | clang sizeof=7 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bssid_search_arg {
    pub peer_addr: qdf_mac_addr, // offset=0
    pub vdev_id: u8, // offset=6
}
unsafe impl Sync for bssid_search_arg {}
const _: [(); 7] = [(); core::mem::size_of::<bssid_search_arg>()];
const _: [(); 1] = [(); core::mem::align_of::<bssid_search_arg>()];
const _: [(); 0] = [(); core::mem::offset_of!(bssid_search_arg, peer_addr)];
const _: [(); 6] = [(); core::mem::offset_of!(bssid_search_arg, vdev_id)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_cfg { _opaque: [u8; 0] }
unsafe impl Sync for cdp_cfg {}

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_cfr_rcc_stats {
    pub bb_captured_channel_cnt: u64, // offset=0
    pub bb_captured_timeout_cnt: u64, // offset=8
    pub rx_loc_info_valid_cnt: u64, // offset=16
    pub chan_capture_status: [u64; 4], // offset=24
    pub reason_cnt: [u64; 6], // offset=56
}
unsafe impl Sync for cdp_cfr_rcc_stats {}
const _: [(); 104] = [(); core::mem::size_of::<cdp_cfr_rcc_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_cfr_rcc_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdp_cfr_rcc_stats, bb_captured_channel_cnt)];
const _: [(); 8] = [(); core::mem::offset_of!(cdp_cfr_rcc_stats, bb_captured_timeout_cnt)];
const _: [(); 16] = [(); core::mem::offset_of!(cdp_cfr_rcc_stats, rx_loc_info_valid_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(cdp_cfr_rcc_stats, chan_capture_status)];
const _: [(); 56] = [(); core::mem::offset_of!(cdp_cfr_rcc_stats, reason_cnt)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_ctrl_objmgr_psoc { _opaque: [u8; 0] }
unsafe impl Sync for cdp_ctrl_objmgr_psoc {}

// kernel-abi | clang sizeof=72 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct cdp_lro_hash_config {
    _pad_0: [u8; 72],
}
unsafe impl Sync for cdp_lro_hash_config {}
const _: [(); 72] = [(); core::mem::size_of::<cdp_lro_hash_config>()];
const _: [(); 4] = [(); core::mem::align_of::<cdp_lro_hash_config>()];

// kernel-abi | clang sizeof=20 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_monitor_filter {
    pub mode: u16, // offset=0
    pub fp_mgmt: u16, // offset=2
    pub fp_ctrl: u16, // offset=4
    pub fp_data: u16, // offset=6
    pub mo_mgmt: u16, // offset=8
    pub mo_ctrl: u16, // offset=10
    pub mo_data: u16, // offset=12
    _pad_0: [u8; 6],
}
unsafe impl Sync for cdp_monitor_filter {}
const _: [(); 20] = [(); core::mem::size_of::<cdp_monitor_filter>()];
const _: [(); 2] = [(); core::mem::align_of::<cdp_monitor_filter>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdp_monitor_filter, mode)];
const _: [(); 2] = [(); core::mem::offset_of!(cdp_monitor_filter, fp_mgmt)];
const _: [(); 4] = [(); core::mem::offset_of!(cdp_monitor_filter, fp_ctrl)];
const _: [(); 6] = [(); core::mem::offset_of!(cdp_monitor_filter, fp_data)];
const _: [(); 8] = [(); core::mem::offset_of!(cdp_monitor_filter, mo_mgmt)];
const _: [(); 10] = [(); core::mem::offset_of!(cdp_monitor_filter, mo_ctrl)];
const _: [(); 12] = [(); core::mem::offset_of!(cdp_monitor_filter, mo_data)];

// kernel-abi | clang sizeof=368 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_rx_indication_ppdu {
    pub ppdu_id: u32, // offset=0
    _pad_0: [u8; 32],
    pub u: __anon_rec_137a4a6a6640, // offset=36
    _pad_1: [u8; 16],
    pub timestamp: u64, // offset=56
    _pad_2: [u8; 5],
    pub beamformed: u8, // offset=69
    _pad_3: [u8; 226],
    pub num_users: u8, // offset=296
    _pad_4: [u8; 7],
    pub per_chain_rssi: [u8; 8], // offset=304
    _pad_5: [u8; 4],
    pub cfr_info: cdp_rx_ppdu_cfr_info, // offset=316
    _pad_6: [u8; 8],
    pub user: [cdp_rx_stats_ppdu_user; 0], // offset=368
}
unsafe impl Sync for cdp_rx_indication_ppdu {}
const _: [(); 368] = [(); core::mem::size_of::<cdp_rx_indication_ppdu>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_rx_indication_ppdu>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdp_rx_indication_ppdu, ppdu_id)];
const _: [(); 36] = [(); core::mem::offset_of!(cdp_rx_indication_ppdu, u)];
const _: [(); 56] = [(); core::mem::offset_of!(cdp_rx_indication_ppdu, timestamp)];
const _: [(); 69] = [(); core::mem::offset_of!(cdp_rx_indication_ppdu, beamformed)];
const _: [(); 296] = [(); core::mem::offset_of!(cdp_rx_indication_ppdu, num_users)];
const _: [(); 304] = [(); core::mem::offset_of!(cdp_rx_indication_ppdu, per_chain_rssi)];
const _: [(); 316] = [(); core::mem::offset_of!(cdp_rx_indication_ppdu, cfr_info)];
const _: [(); 368] = [(); core::mem::offset_of!(cdp_rx_indication_ppdu, user)];

// kernel-abi | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_rx_ppdu_cfr_info {
    pub bb_captured_channel: bool, // offset=0
    _pad_0: [u8; 2],
    pub rx_location_info_valid: bool, // offset=3
    pub chan_capture_status: u8, // offset=4
    pub rtt_che_buffer_pointer_high8: u8, // offset=5
    _pad_1: [u8; 2],
    pub rtt_che_buffer_pointer_low32: u32, // offset=8
    pub rtt_cfo_measurement: i16, // offset=12
    _pad_2: [u8; 2],
    pub agc_gain_info0: u32, // offset=16
    pub agc_gain_info1: u32, // offset=20
    pub agc_gain_info2: u32, // offset=24
    pub agc_gain_info3: u32, // offset=28
    pub rx_start_ts: u32, // offset=32
    pub mcs_rate: u32, // offset=36
    pub gi_type: u32, // offset=40
}
unsafe impl Sync for cdp_rx_ppdu_cfr_info {}
const _: [(); 44] = [(); core::mem::size_of::<cdp_rx_ppdu_cfr_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cdp_rx_ppdu_cfr_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, bb_captured_channel)];
const _: [(); 3] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, rx_location_info_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, chan_capture_status)];
const _: [(); 5] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, rtt_che_buffer_pointer_high8)];
const _: [(); 8] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, rtt_che_buffer_pointer_low32)];
const _: [(); 12] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, rtt_cfo_measurement)];
const _: [(); 16] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, agc_gain_info0)];
const _: [(); 20] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, agc_gain_info1)];
const _: [(); 24] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, agc_gain_info2)];
const _: [(); 28] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, agc_gain_info3)];
const _: [(); 32] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, rx_start_ts)];
const _: [(); 36] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, mcs_rate)];
const _: [(); 40] = [(); core::mem::offset_of!(cdp_rx_ppdu_cfr_info, gi_type)];

// kernel-abi | clang sizeof=128 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct cdp_rx_stats_ppdu_user {
    _pad_0: [u8; 54],
    pub mac_addr: [u8; 6], // offset=54
    _pad_1: [u8; 68],
}
unsafe impl Sync for cdp_rx_stats_ppdu_user {}
const _: [(); 128] = [(); core::mem::size_of::<cdp_rx_stats_ppdu_user>()];
const _: [(); 4] = [(); core::mem::align_of::<cdp_rx_stats_ppdu_user>()];
const _: [(); 54] = [(); core::mem::offset_of!(cdp_rx_stats_ppdu_user, mac_addr)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cdp_soc_t {
    _pad_0: [u8; 16],
}
unsafe impl Sync for cdp_soc_t {}
const _: [(); 16] = [(); core::mem::size_of::<cdp_soc_t>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_soc_t>()];

// kernel-abi | clang sizeof=2232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cdp_tx_stats {
    _pad_0: [u8; 116],
    pub retries: u32, // offset=116
    pub retries_mpdu: u32, // offset=120
    _pad_1: [u8; 1704],
    pub mpdu_success_with_retries: u32, // offset=1828
    _pad_2: [u8; 400],
}
unsafe impl Sync for cdp_tx_stats {}
const _: [(); 2232] = [(); core::mem::size_of::<cdp_tx_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_tx_stats>()];
const _: [(); 116] = [(); core::mem::offset_of!(cdp_tx_stats, retries)];
const _: [(); 120] = [(); core::mem::offset_of!(cdp_tx_stats, retries_mpdu)];
const _: [(); 1828] = [(); core::mem::offset_of!(cdp_tx_stats, mpdu_success_with_retries)];

// kernel-abi | clang sizeof=4616 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdp_vdev_stats {
    _pad_0: [u8; 528],
    pub tx: cdp_tx_stats, // offset=528
    _pad_1: [u8; 1856],
}
unsafe impl Sync for cdp_vdev_stats {}
const _: [(); 4616] = [(); core::mem::size_of::<cdp_vdev_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<cdp_vdev_stats>()];
const _: [(); 528] = [(); core::mem::offset_of!(cdp_vdev_stats, tx)];

// kernel-abi | clang sizeof=148 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cds_config_info {
    pub max_station: u16, // offset=0
    _pad_0: [u8; 6],
    pub driver_type: u32, // offset=8
    _pad_1: [u8; 16],
    pub enable_dp_rx_threads: u8, // offset=28
    _pad_2: [u8; 1],
    pub sub_20_support: bool, // offset=30
    _pad_3: [u8; 1],
    pub sub_20_channel_width: u32, // offset=32
    _pad_4: [u8; 1],
    pub self_recovery_enabled: bool, // offset=37
    _pad_5: [u8; 2],
    pub ac_specs: [ol_tx_sched_wrr_ac_specs_t; 4], // offset=40
    _pad_6: [u8; 25],
    pub exclude_selftx_from_cca_busy: bool, // offset=145
    pub is_pm_fw_debug_enable: bool, // offset=146
    _pad_7: [u8; 1],
}
unsafe impl Sync for cds_config_info {}
const _: [(); 148] = [(); core::mem::size_of::<cds_config_info>()];
const _: [(); 4] = [(); core::mem::align_of::<cds_config_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cds_config_info, max_station)];
const _: [(); 8] = [(); core::mem::offset_of!(cds_config_info, driver_type)];
const _: [(); 28] = [(); core::mem::offset_of!(cds_config_info, enable_dp_rx_threads)];
const _: [(); 30] = [(); core::mem::offset_of!(cds_config_info, sub_20_support)];
const _: [(); 32] = [(); core::mem::offset_of!(cds_config_info, sub_20_channel_width)];
const _: [(); 37] = [(); core::mem::offset_of!(cds_config_info, self_recovery_enabled)];
const _: [(); 40] = [(); core::mem::offset_of!(cds_config_info, ac_specs)];
const _: [(); 145] = [(); core::mem::offset_of!(cds_config_info, exclude_selftx_from_cca_busy)];
const _: [(); 146] = [(); core::mem::offset_of!(cds_config_info, is_pm_fw_debug_enable)];

// kernel-abi | clang sizeof=304 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cds_context {
    pub hdd_context: *mut core::ffi::c_void, // offset=0
    pub mac_context: *mut core::ffi::c_void, // offset=8
    pub driver_state: u32, // offset=16
    _pad_0: [u8; 4],
    pub wma_context: *mut core::ffi::c_void, // offset=24
    pub hif_context: *mut core::ffi::c_void, // offset=32
    pub htc_ctx: *mut core::ffi::c_void, // offset=40
    pub g_ol_context: *mut core::ffi::c_void, // offset=48
    pub qdf_ctx: *mut __qdf_device, // offset=56
    pub dp_soc: *mut core::ffi::c_void, // offset=64
    pub cfg_ctx: *mut cdp_cfg, // offset=72
    pub radio_index: i32, // offset=80
    pub is_wakelock_log_enabled: bool, // offset=84
    _pad_1: [u8; 3],
    pub wakelock_log_level: u32, // offset=88
    pub connectivity_log_level: u32, // offset=92
    pub packet_stats_log_level: u32, // offset=96
    pub driver_debug_log_level: u32, // offset=100
    pub fw_debug_log_level: u32, // offset=104
    pub log_complete: cds_log_complete, // offset=108
    _pad_2: [u8; 4],
    pub bug_report_lock: qdf_spinlock, // offset=128
    pub enable_fatal_event: bool, // offset=144
    _pad_3: [u8; 7],
    pub cds_cfg: *mut cds_config_info, // offset=152
    pub ac_specs: [ol_tx_sched_wrr_ac_specs_t; 4], // offset=160
    pub cds_recovery_work: __qdf_work_t, // offset=240
    pub cds_recovery_wq: *mut workqueue_struct, // offset=288
    pub recovery_reason: u32, // offset=296
    _pad_4: [u8; 4],
}
unsafe impl Sync for cds_context {}
impl cds_context {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_qdf_sched(this: *mut Self) -> *mut _cds_sched_context {
        (this as *mut u8).add(0) as *mut _cds_sched_context
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_qdf_sched(this: *const Self) -> _cds_sched_context {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const _cds_sched_context)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_qdf_sched(this: *mut Self, __val: _cds_sched_context) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut _cds_sched_context, __val);
    }
}
const _: [(); 304] = [(); core::mem::size_of::<cds_context>()];
const _: [(); 8] = [(); core::mem::align_of::<cds_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(cds_context, hdd_context)];
const _: [(); 8] = [(); core::mem::offset_of!(cds_context, mac_context)];
const _: [(); 16] = [(); core::mem::offset_of!(cds_context, driver_state)];
const _: [(); 24] = [(); core::mem::offset_of!(cds_context, wma_context)];
const _: [(); 32] = [(); core::mem::offset_of!(cds_context, hif_context)];
const _: [(); 40] = [(); core::mem::offset_of!(cds_context, htc_ctx)];
const _: [(); 48] = [(); core::mem::offset_of!(cds_context, g_ol_context)];
const _: [(); 56] = [(); core::mem::offset_of!(cds_context, qdf_ctx)];
const _: [(); 64] = [(); core::mem::offset_of!(cds_context, dp_soc)];
const _: [(); 72] = [(); core::mem::offset_of!(cds_context, cfg_ctx)];
const _: [(); 80] = [(); core::mem::offset_of!(cds_context, radio_index)];
const _: [(); 84] = [(); core::mem::offset_of!(cds_context, is_wakelock_log_enabled)];
const _: [(); 88] = [(); core::mem::offset_of!(cds_context, wakelock_log_level)];
const _: [(); 92] = [(); core::mem::offset_of!(cds_context, connectivity_log_level)];
const _: [(); 96] = [(); core::mem::offset_of!(cds_context, packet_stats_log_level)];
const _: [(); 100] = [(); core::mem::offset_of!(cds_context, driver_debug_log_level)];
const _: [(); 104] = [(); core::mem::offset_of!(cds_context, fw_debug_log_level)];
const _: [(); 108] = [(); core::mem::offset_of!(cds_context, log_complete)];
const _: [(); 128] = [(); core::mem::offset_of!(cds_context, bug_report_lock)];
const _: [(); 144] = [(); core::mem::offset_of!(cds_context, enable_fatal_event)];
const _: [(); 152] = [(); core::mem::offset_of!(cds_context, cds_cfg)];
const _: [(); 160] = [(); core::mem::offset_of!(cds_context, ac_specs)];
const _: [(); 240] = [(); core::mem::offset_of!(cds_context, cds_recovery_work)];
const _: [(); 288] = [(); core::mem::offset_of!(cds_context, cds_recovery_wq)];
const _: [(); 296] = [(); core::mem::offset_of!(cds_context, recovery_reason)];

// module-local | clang sizeof=15 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cds_hang_event_fixed_param {
    pub tlv_header: u16, // offset=0
    pub recovery_reason: u8, // offset=2
    pub driver_version: [u8; 11], // offset=3
    pub hang_event_version: [u8; 1], // offset=14
}
unsafe impl Sync for cds_hang_event_fixed_param {}
const _: [(); 15] = [(); core::mem::size_of::<cds_hang_event_fixed_param>()];
const _: [(); 1] = [(); core::mem::align_of::<cds_hang_event_fixed_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(cds_hang_event_fixed_param, tlv_header)];
const _: [(); 2] = [(); core::mem::offset_of!(cds_hang_event_fixed_param, recovery_reason)];
const _: [(); 3] = [(); core::mem::offset_of!(cds_hang_event_fixed_param, driver_version)];
const _: [(); 14] = [(); core::mem::offset_of!(cds_hang_event_fixed_param, hang_event_version)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cds_log_complete {
    pub is_fatal: u32, // offset=0
    pub indicator: u32, // offset=4
    pub reason_code: u32, // offset=8
    pub is_report_in_progress: bool, // offset=12
    pub recovery_needed: bool, // offset=13
    _pad_0: [u8; 2],
}
unsafe impl Sync for cds_log_complete {}
const _: [(); 16] = [(); core::mem::size_of::<cds_log_complete>()];
const _: [(); 4] = [(); core::mem::align_of::<cds_log_complete>()];
const _: [(); 0] = [(); core::mem::offset_of!(cds_log_complete, is_fatal)];
const _: [(); 4] = [(); core::mem::offset_of!(cds_log_complete, indicator)];
const _: [(); 8] = [(); core::mem::offset_of!(cds_log_complete, reason_code)];
const _: [(); 12] = [(); core::mem::offset_of!(cds_log_complete, is_report_in_progress)];
const _: [(); 13] = [(); core::mem::offset_of!(cds_log_complete, recovery_needed)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cds_pkt_t {
    pub pkt_meta: packetmeta, // offset=0
    pub pkt_buf: *mut core::ffi::c_void, // offset=64
}
unsafe impl Sync for cds_pkt_t {}
const _: [(); 72] = [(); core::mem::size_of::<cds_pkt_t>()];
const _: [(); 8] = [(); core::mem::align_of::<cds_pkt_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(cds_pkt_t, pkt_meta)];
const _: [(); 64] = [(); core::mem::offset_of!(cds_pkt_t, pkt_buf)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cds_recovery_call_info {
    pub func: *const u8, // offset=0
    pub line: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for cds_recovery_call_info {}
const _: [(); 16] = [(); core::mem::size_of::<cds_recovery_call_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cds_recovery_call_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cds_recovery_call_info, func)];
const _: [(); 8] = [(); core::mem::offset_of!(cds_recovery_call_info, line)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cds_vdev_dp_stats {
    pub tx_retries: u32, // offset=0
    pub tx_retries_mpdu: u32, // offset=4
    pub tx_mpdu_success_with_retries: u32, // offset=8
}
unsafe impl Sync for cds_vdev_dp_stats {}
const _: [(); 12] = [(); core::mem::size_of::<cds_vdev_dp_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<cds_vdev_dp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(cds_vdev_dp_stats, tx_retries)];
const _: [(); 4] = [(); core::mem::offset_of!(cds_vdev_dp_stats, tx_retries_mpdu)];
const _: [(); 8] = [(); core::mem::offset_of!(cds_vdev_dp_stats, tx_mpdu_success_with_retries)];

// kernel-abi | clang sizeof=30812 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cfg_values {
    _pad_0: [u8; 410],
    pub __CFG_DP_TSO_internal: bool, // offset=410
    pub __CFG_DP_LRO_internal: bool, // offset=411
    pub __CFG_DP_SG_internal: bool, // offset=412
    _pad_1: [u8; 3],
    pub __CFG_DP_GRO_internal: u32, // offset=416
    _pad_2: [u8; 9],
    pub __CFG_DP_TCP_UDP_CKSUM_OFFLOAD_internal: bool, // offset=429
    pub __CFG_DP_NAN_TCP_UDP_CKSUM_OFFLOAD_internal: bool, // offset=430
    pub __CFG_DP_P2P_TCP_UDP_CKSUM_OFFLOAD_internal: bool, // offset=431
    _pad_3: [u8; 128],
    pub __CFG_DP_TX_FLOW_START_QUEUE_OFFSET_internal: u32, // offset=560
    pub __CFG_DP_TX_FLOW_STOP_QUEUE_TH_internal: u32, // offset=564
    pub __CFG_DP_IPA_UC_TX_BUF_SIZE_internal: u32, // offset=568
    pub __CFG_DP_IPA_UC_TX_PARTITION_BASE_internal: u32, // offset=572
    pub __CFG_DP_IPA_UC_RX_IND_RING_COUNT_internal: u32, // offset=576
    pub __CFG_DP_AP_STA_SECURITY_SEPERATION_internal: bool, // offset=580
    _pad_4: [u8; 3],
    pub __CFG_DP_ENABLE_DATA_STALL_DETECTION_internal: u32, // offset=584
    _pad_5: [u8; 20],
    pub __CFG_DP_PKTLOG_BUFFER_SIZE_internal: u32, // offset=608
    _pad_6: [u8; 24],
    pub __CFG_DP_LEGACY_MODE_CSUM_DISABLE_internal: bool, // offset=636
    _pad_7: [u8; 109],
    pub __CFG_ENABLE_GREEN_AP_FEATURE_internal: bool, // offset=746
    pub __CFG_ENABLE_EGAP_FEATURE_internal: bool, // offset=747
    pub __CFG_EGAP_INACT_TIME_FEATURE_internal: u32, // offset=748
    pub __CFG_EGAP_WAIT_TIME_FEATURE_internal: u32, // offset=752
    pub __CFG_EGAP_FLAGS_FEATURE_internal: u32, // offset=756
    pub __CFG_GAP_LL_PS_LOW_BEACON_MULT_internal: u32, // offset=760
    pub __CFG_SPECTRAL_DISABLE_internal: bool, // offset=764
    pub __CFG_SPECTRAL_POISON_BUFS_internal: bool, // offset=765
    _pad_8: [u8; 82],
    pub __CFG_CFR_DISABLE_internal: u32, // offset=848
    _pad_9: [u8; 264],
    pub __CFG_DP_IPA_UC_TX_BUF_COUNT_internal: u32, // offset=1116
    _pad_10: [u8; 5],
    pub __CFG_ADAPTIVE_DWELL_MODE_ENABLED_internal: bool, // offset=1125
    _pad_11: [u8; 2],
    pub __CFG_GLOBAL_ADAPTIVE_DWELL_MODE_internal: u32, // offset=1128
    pub __CFG_ADAPT_DWELL_LPF_WEIGHT_internal: u32, // offset=1132
    pub __CFG_ADAPT_DWELL_PASMON_INTVAL_internal: u32, // offset=1136
    pub __CFG_ADAPT_DWELL_WIFI_THRESH_internal: u32, // offset=1140
    pub __CFG_OFFLOAD_11K_ENABLE_BITMASK_internal: bool, // offset=1144
    _pad_12: [u8; 3],
    pub __CFG_OFFLOAD_NEIGHBOR_REPORT_PARAMS_BITMASK_internal: u32, // offset=1148
    pub __CFG_OFFLOAD_NEIGHBOR_REPORT_TIME_OFFSET_internal: u32, // offset=1152
    pub __CFG_OFFLOAD_NEIGHBOR_REPORT_LOW_RSSI_OFFSET_internal: u32, // offset=1156
    pub __CFG_OFFLOAD_NEIGHBOR_REPORT_BMISS_COUNT_TRIGGER_internal: u32, // offset=1160
    pub __CFG_OFFLOAD_NEIGHBOR_REPORT_PER_THRESHOLD_OFFSET_internal: u32, // offset=1164
    pub __CFG_OFFLOAD_NEIGHBOR_REPORT_CACHE_TIMEOUT_internal: u32, // offset=1168
    pub __CFG_OFFLOAD_NEIGHBOR_REPORT_MAX_REQ_CAP_internal: u32, // offset=1172
    pub __CFG_BTC_MODE_internal: u32, // offset=1176
    pub __CFG_ANTENNA_ISOLATION_internal: u32, // offset=1180
    pub __CFG_MAX_TX_POWER_FOR_BTC_internal: u32, // offset=1184
    pub __CFG_WLAN_LOW_RSSI_THRESHOLD_internal: i32, // offset=1188
    pub __CFG_BT_LOW_RSSI_THRESHOLD_internal: i32, // offset=1192
    pub __CFG_BT_INTERFERENCE_LOW_LL_internal: i32, // offset=1196
    pub __CFG_BT_INTERFERENCE_LOW_UL_internal: i32, // offset=1200
    pub __CFG_BT_INTERFERENCE_MEDIUM_LL_internal: i32, // offset=1204
    pub __CFG_BT_INTERFERENCE_MEDIUM_UL_internal: i32, // offset=1208
    pub __CFG_BT_INTERFERENCE_HIGH_LL_internal: i32, // offset=1212
    pub __CFG_BT_INTERFERENCE_HIGH_UL_internal: i32, // offset=1216
    pub __CFG_BT_SCO_ALLOW_WLAN_2G_SCAN_internal: bool, // offset=1220
    pub __CFG_BLE_SCAN_COEX_POLICY_internal: bool, // offset=1221
    pub __CFG_ENABLE_ANI_internal: bool, // offset=1222
    pub __CFG_SET_RTS_FOR_SIFS_BURSTING_internal: bool, // offset=1223
    pub __CFG_SET_SIFS_BURST_internal: u32, // offset=1224
    pub __CFG_MAX_MPDUS_IN_AMPDU_internal: i32, // offset=1228
    pub __CFG_ENABLE_PHY_REG_internal: u32, // offset=1232
    pub __CFG_UPPER_BRSSI_THRESH_internal: u32, // offset=1236
    pub __CFG_LOWER_BRSSI_THRESH_internal: u32, // offset=1240
    pub __CFG_DTIM_1CHRX_ENABLE_internal: bool, // offset=1244
    pub __CFG_DYNAMIC_BW_SWITCH_internal: bool, // offset=1245
    pub __CFG_ENABLE_COEX_ALT_CHAINMASK_internal: bool, // offset=1246
    pub __CFG_ENABLE_SMART_CHAINMASK_internal: bool, // offset=1247
    pub __CFG_ENABLE_FW_RTS_PROFILE_internal: i32, // offset=1248
    pub __CFG_ENABLE_FW_DEBUG_LOG_LEVEL_internal: i32, // offset=1252
    pub __CFG_ENABLE_FW_LOG_TYPE_internal: i32, // offset=1256
    pub __CFG_ENABLE_FW_MODULE_LOG_LEVEL_internal: [u8; 513], // offset=1260
    pub __CFG_RA_FILTER_ENABLE_internal: bool, // offset=1773
    pub __CFG_RA_PRIORITY_internal: bool, // offset=1774
    _pad_13: [u8; 1],
    pub __CFG_SET_TSF_GPIO_PIN_internal: i32, // offset=1776
    pub __CFG_SET_TSF_PTP_OPT_internal: u32, // offset=1780
    pub __CFG_TSF_SYNC_ENABLE_internal: bool, // offset=1784
    pub __CFG_IS_SAE_ENABLED_internal: bool, // offset=1785
    pub __CFG_ENABLE_GCMP_internal: bool, // offset=1786
    _pad_14: [u8; 1],
    pub __CFG_TX_SCH_DELAY_internal: u32, // offset=1788
    pub __CFG_ENABLE_SECONDARY_RATE_internal: u32, // offset=1792
    pub __CFG_SET_SAP_XLNA_BYPASS_internal: bool, // offset=1796
    _pad_15: [u8; 3],
    pub __CFG_SET_ENABLE_ILP_internal: u32, // offset=1800
    pub __CFG_ENABLE_FW_WOW_MODULE_LOG_LEVEL_internal: [u8; 513], // offset=1804
    _pad_16: [u8; 3],
    pub __CFG_SAP_SHO_CONFIG_internal: u32, // offset=2320
    pub __CFG_DISABLE_HW_ASSIST_internal: bool, // offset=2324
    _pad_17: [u8; 3],
    pub __CFG_PCIE_CONFIG_internal: u32, // offset=2328
    pub __CFG_ENABLE_OFDM_SCRAMBLER_SEED_internal: bool, // offset=2332
    pub __CFG_PROBE_REQ_IE_ALLOWLIST_internal: bool, // offset=2333
    _pad_18: [u8; 2],
    pub __CFG_PROBE_REQ_IE_BIT_MAP0_internal: u32, // offset=2336
    pub __CFG_PROBE_REQ_IE_BIT_MAP1_internal: u32, // offset=2340
    pub __CFG_PROBE_REQ_IE_BIT_MAP2_internal: u32, // offset=2344
    pub __CFG_PROBE_REQ_IE_BIT_MAP3_internal: u32, // offset=2348
    pub __CFG_PROBE_REQ_IE_BIT_MAP4_internal: u32, // offset=2352
    pub __CFG_PROBE_REQ_IE_BIT_MAP5_internal: u32, // offset=2356
    pub __CFG_PROBE_REQ_IE_BIT_MAP6_internal: u32, // offset=2360
    pub __CFG_PROBE_REQ_IE_BIT_MAP7_internal: u32, // offset=2364
    pub __CFG_PROBE_REQ_OUI_internal: [u8; 161], // offset=2368
    _pad_19: [u8; 3],
    pub __CFG_THERMAL_TEMP_MIN_LEVEL0_internal: u32, // offset=2532
    pub __CFG_THERMAL_TEMP_MAX_LEVEL0_internal: u32, // offset=2536
    pub __CFG_THERMAL_TEMP_MIN_LEVEL1_internal: u32, // offset=2540
    pub __CFG_THERMAL_TEMP_MAX_LEVEL1_internal: u32, // offset=2544
    pub __CFG_THERMAL_TEMP_MIN_LEVEL2_internal: u32, // offset=2548
    pub __CFG_THERMAL_TEMP_MAX_LEVEL2_internal: u32, // offset=2552
    pub __CFG_THERMAL_TEMP_MIN_LEVEL3_internal: u32, // offset=2556
    pub __CFG_THERMAL_TEMP_MAX_LEVEL3_internal: u32, // offset=2560
    pub __CFG_THERMAL_TEMP_MIN_LEVEL4_internal: u32, // offset=2564
    pub __CFG_THERMAL_TEMP_MAX_LEVEL4_internal: u32, // offset=2568
    pub __CFG_THERMAL_TEMP_MIN_LEVEL5_internal: u32, // offset=2572
    pub __CFG_THERMAL_TEMP_MAX_LEVEL5_internal: u32, // offset=2576
    pub __CFG_THERMAL_MITIGATION_ENABLE_internal: bool, // offset=2580
    _pad_20: [u8; 3],
    pub __CFG_THROTTLE_PERIOD_internal: u32, // offset=2584
    pub __CFG_THROTTLE_DUTY_CYCLE_LEVEL0_internal: u32, // offset=2588
    pub __CFG_THROTTLE_DUTY_CYCLE_LEVEL1_internal: u32, // offset=2592
    pub __CFG_THROTTLE_DUTY_CYCLE_LEVEL2_internal: u32, // offset=2596
    pub __CFG_THROTTLE_DUTY_CYCLE_LEVEL3_internal: u32, // offset=2600
    pub __CFG_THROTTLE_DUTY_CYCLE_LEVEL4_internal: u32, // offset=2604
    pub __CFG_THROTTLE_DUTY_CYCLE_LEVEL5_internal: u32, // offset=2608
    pub __CFG_THERMAL_SAMPLING_TIME_internal: u32, // offset=2612
    pub __CFG_THERMAL_APPS_PRIORITY_internal: u32, // offset=2616
    pub __CFG_THERMAL_WPPS_PRIOITY_internal: u32, // offset=2620
    pub __CFG_THERMAL_MGMT_ACTION_internal: u32, // offset=2624
    pub __CFG_THERMAL_STATS_TEMP_OFFSET_internal: u32, // offset=2628
    pub __CFG_DDR_BWM_SAMPLING_TIME_internal: u32, // offset=2632
    pub __CFG_DDR_BW_MITIGATION_ENABLE_internal: bool, // offset=2636
    _pad_21: [u8; 3],
    pub __CFG_DDR_BWM_PRIORITY_internal: u32, // offset=2640
    pub __CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL0_internal: u32, // offset=2644
    pub __CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL1_internal: u32, // offset=2648
    pub __CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL2_internal: u32, // offset=2652
    pub __CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL3_internal: u32, // offset=2656
    pub __CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL4_internal: u32, // offset=2660
    pub __CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL5_internal: u32, // offset=2664
    _pad_22: [u8; 1516],
    pub __CFG_DP_FLOW_STEERING_ENABLED_internal: bool, // offset=4184
    pub __CFG_DP_CE_CLASSIFY_ENABLE_internal: bool, // offset=4185
    _pad_23: [u8; 3234],
    pub __CFG_ITO_REPEAT_COUNT_internal: u32, // offset=7420
    _pad_24: [u8; 2972],
    pub __CFG_PMO_PKT_FILTER_internal: u32, // offset=10396
    pub __CFG_PMO_DISABLE_PKT_FILTER_internal: bool, // offset=10400
    pub __CFG_PMO_APF_ENABLE_internal: bool, // offset=10401
    _pad_25: [u8; 2],
    pub __CFG_ACTIVE_UC_APF_MODE_internal: u32, // offset=10404
    pub __CFG_ACTIVE_MC_BC_APF_MODE_internal: u32, // offset=10408
    pub __CFG_CONFIGURE_APF_PER_SCREEN_STATE_internal: bool, // offset=10412
    pub __CFG_ENABLE_SAP_SUSPEND_internal: bool, // offset=10413
    pub __CFG_PMO_ENABLE_HOST_ARPOFFLOAD_internal: bool, // offset=10414
    _pad_26: [u8; 1],
    pub __CFG_PMO_HW_FILTER_MODE_internal: u32, // offset=10416
    pub __CFG_PMO_ENABLE_HOST_SSDP_internal: bool, // offset=10420
    pub __CFG_PMO_ENABLE_HOST_NSOFFLOAD_internal: bool, // offset=10421
    pub __CFG_PMO_ENABLE_IGMP_OFFLOAD_internal: bool, // offset=10422
    _pad_27: [u8; 1],
    pub __CFG_PMO_ENABLE_DYNAMIC_DTIM_internal: u32, // offset=10424
    pub __CFG_PMO_ENABLE_TELESCOPIC_DTIM_internal: u32, // offset=10428
    pub __CFG_PMO_MIN_TELESDTIM_LVL_internal: u32, // offset=10432
    pub __CFG_PMO_ENABLE_MODULATED_DTIM_internal: u32, // offset=10436
    pub __CFG_PMO_ENABLE_FORCED_DTIM_internal: bool, // offset=10440
    pub __CFG_PMO_MC_ADDR_LIST_ENABLE_internal: bool, // offset=10441
    _pad_28: [u8; 2],
    pub __CFG_PMO_POWERSAVE_MODE_internal: u32, // offset=10444
    pub __CFG_PMO_MAX_PS_POLL_internal: u32, // offset=10448
    pub __CFG_PMO_WOW_ENABLE_internal: u32, // offset=10452
    pub __CFG_PMO_SUSPEND_MODE_internal: u32, // offset=10456
    pub __CFG_PMO_ACTIVE_MODE_internal: bool, // offset=10460
    _pad_29: [u8; 3],
    pub __CFG_PMO_PWR_FAILURE_internal: u32, // offset=10464
    pub __CFG_PMO_WOW_DATA_INACTIVITY_TIMEOUT_internal: u32, // offset=10468
    pub __CFG_PMO_WOW_SPEC_WAKE_INTERVAL_internal: u32, // offset=10472
    pub __CFG_RA_RATE_LIMIT_INTERVAL_internal: u32, // offset=10476
    pub __CFG_PMO_TELES_DTIM_ONLY_ON_SYS_SUSPEND_internal: bool, // offset=10480
    pub __CFG_PMO_MOD_DTIM_ON_SYS_SUSPEND_internal: bool, // offset=10481
    pub __CFG_ENABLE_BUS_SUSPEND_IN_SAP_MODE_internal: bool, // offset=10482
    pub __CFG_ENABLE_BUS_SUSPEND_IN_GO_MODE_internal: bool, // offset=10483
    pub __CFG_DISCONNECT_SAP_TDLS_IN_WOW_internal: bool, // offset=10484
    _pad_30: [u8; 3],
    pub __CFG_IGMP_VERSION_SUPPORT_internal: u32, // offset=10488
    pub __CFG_ENABLE_ICMP_OFFLOAD_internal: bool, // offset=10492
    _pad_31: [u8; 3],
    pub __CFG_HOST_ACTION_ON_PAGEFAULT_internal: u32, // offset=10496
    pub __CFG_MIN_PAGEFAULT_WAKEUPS_FOR_ACTION_internal: u32, // offset=10500
    pub __CFG_INTERVAL_FOR_PAGEFAULT_WAKEUP_COUNT_internal: u32, // offset=10504
    pub __CFG_SSR_FREQUENCY_ON_PAGEFAULT_internal: u32, // offset=10508
    pub __CFG_PMO_RUNTIME_PM_DELAY_internal: u32, // offset=10512
    pub __CFG_PMO_FW_DEBUG_ENABLE_internal: u32, // offset=10516
    _pad_32: [u8; 20292],
}
unsafe impl Sync for cfg_values {}
const _: [(); 30812] = [(); core::mem::size_of::<cfg_values>()];
const _: [(); 4] = [(); core::mem::align_of::<cfg_values>()];
const _: [(); 410] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TSO_internal)];
const _: [(); 411] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_LRO_internal)];
const _: [(); 412] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_SG_internal)];
const _: [(); 416] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_GRO_internal)];
const _: [(); 429] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TCP_UDP_CKSUM_OFFLOAD_internal)];
const _: [(); 430] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_NAN_TCP_UDP_CKSUM_OFFLOAD_internal)];
const _: [(); 431] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_P2P_TCP_UDP_CKSUM_OFFLOAD_internal)];
const _: [(); 560] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TX_FLOW_START_QUEUE_OFFSET_internal)];
const _: [(); 564] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_TX_FLOW_STOP_QUEUE_TH_internal)];
const _: [(); 568] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_IPA_UC_TX_BUF_SIZE_internal)];
const _: [(); 572] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_IPA_UC_TX_PARTITION_BASE_internal)];
const _: [(); 576] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_IPA_UC_RX_IND_RING_COUNT_internal)];
const _: [(); 580] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_AP_STA_SECURITY_SEPERATION_internal)];
const _: [(); 584] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_ENABLE_DATA_STALL_DETECTION_internal)];
const _: [(); 608] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_PKTLOG_BUFFER_SIZE_internal)];
const _: [(); 636] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_LEGACY_MODE_CSUM_DISABLE_internal)];
const _: [(); 746] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_GREEN_AP_FEATURE_internal)];
const _: [(); 747] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_EGAP_FEATURE_internal)];
const _: [(); 748] = [(); core::mem::offset_of!(cfg_values, __CFG_EGAP_INACT_TIME_FEATURE_internal)];
const _: [(); 752] = [(); core::mem::offset_of!(cfg_values, __CFG_EGAP_WAIT_TIME_FEATURE_internal)];
const _: [(); 756] = [(); core::mem::offset_of!(cfg_values, __CFG_EGAP_FLAGS_FEATURE_internal)];
const _: [(); 760] = [(); core::mem::offset_of!(cfg_values, __CFG_GAP_LL_PS_LOW_BEACON_MULT_internal)];
const _: [(); 764] = [(); core::mem::offset_of!(cfg_values, __CFG_SPECTRAL_DISABLE_internal)];
const _: [(); 765] = [(); core::mem::offset_of!(cfg_values, __CFG_SPECTRAL_POISON_BUFS_internal)];
const _: [(); 848] = [(); core::mem::offset_of!(cfg_values, __CFG_CFR_DISABLE_internal)];
const _: [(); 1116] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_IPA_UC_TX_BUF_COUNT_internal)];
const _: [(); 1125] = [(); core::mem::offset_of!(cfg_values, __CFG_ADAPTIVE_DWELL_MODE_ENABLED_internal)];
const _: [(); 1128] = [(); core::mem::offset_of!(cfg_values, __CFG_GLOBAL_ADAPTIVE_DWELL_MODE_internal)];
const _: [(); 1132] = [(); core::mem::offset_of!(cfg_values, __CFG_ADAPT_DWELL_LPF_WEIGHT_internal)];
const _: [(); 1136] = [(); core::mem::offset_of!(cfg_values, __CFG_ADAPT_DWELL_PASMON_INTVAL_internal)];
const _: [(); 1140] = [(); core::mem::offset_of!(cfg_values, __CFG_ADAPT_DWELL_WIFI_THRESH_internal)];
const _: [(); 1144] = [(); core::mem::offset_of!(cfg_values, __CFG_OFFLOAD_11K_ENABLE_BITMASK_internal)];
const _: [(); 1148] = [(); core::mem::offset_of!(cfg_values, __CFG_OFFLOAD_NEIGHBOR_REPORT_PARAMS_BITMASK_internal)];
const _: [(); 1152] = [(); core::mem::offset_of!(cfg_values, __CFG_OFFLOAD_NEIGHBOR_REPORT_TIME_OFFSET_internal)];
const _: [(); 1156] = [(); core::mem::offset_of!(cfg_values, __CFG_OFFLOAD_NEIGHBOR_REPORT_LOW_RSSI_OFFSET_internal)];
const _: [(); 1160] = [(); core::mem::offset_of!(cfg_values, __CFG_OFFLOAD_NEIGHBOR_REPORT_BMISS_COUNT_TRIGGER_internal)];
const _: [(); 1164] = [(); core::mem::offset_of!(cfg_values, __CFG_OFFLOAD_NEIGHBOR_REPORT_PER_THRESHOLD_OFFSET_internal)];
const _: [(); 1168] = [(); core::mem::offset_of!(cfg_values, __CFG_OFFLOAD_NEIGHBOR_REPORT_CACHE_TIMEOUT_internal)];
const _: [(); 1172] = [(); core::mem::offset_of!(cfg_values, __CFG_OFFLOAD_NEIGHBOR_REPORT_MAX_REQ_CAP_internal)];
const _: [(); 1176] = [(); core::mem::offset_of!(cfg_values, __CFG_BTC_MODE_internal)];
const _: [(); 1180] = [(); core::mem::offset_of!(cfg_values, __CFG_ANTENNA_ISOLATION_internal)];
const _: [(); 1184] = [(); core::mem::offset_of!(cfg_values, __CFG_MAX_TX_POWER_FOR_BTC_internal)];
const _: [(); 1188] = [(); core::mem::offset_of!(cfg_values, __CFG_WLAN_LOW_RSSI_THRESHOLD_internal)];
const _: [(); 1192] = [(); core::mem::offset_of!(cfg_values, __CFG_BT_LOW_RSSI_THRESHOLD_internal)];
const _: [(); 1196] = [(); core::mem::offset_of!(cfg_values, __CFG_BT_INTERFERENCE_LOW_LL_internal)];
const _: [(); 1200] = [(); core::mem::offset_of!(cfg_values, __CFG_BT_INTERFERENCE_LOW_UL_internal)];
const _: [(); 1204] = [(); core::mem::offset_of!(cfg_values, __CFG_BT_INTERFERENCE_MEDIUM_LL_internal)];
const _: [(); 1208] = [(); core::mem::offset_of!(cfg_values, __CFG_BT_INTERFERENCE_MEDIUM_UL_internal)];
const _: [(); 1212] = [(); core::mem::offset_of!(cfg_values, __CFG_BT_INTERFERENCE_HIGH_LL_internal)];
const _: [(); 1216] = [(); core::mem::offset_of!(cfg_values, __CFG_BT_INTERFERENCE_HIGH_UL_internal)];
const _: [(); 1220] = [(); core::mem::offset_of!(cfg_values, __CFG_BT_SCO_ALLOW_WLAN_2G_SCAN_internal)];
const _: [(); 1221] = [(); core::mem::offset_of!(cfg_values, __CFG_BLE_SCAN_COEX_POLICY_internal)];
const _: [(); 1222] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_ANI_internal)];
const _: [(); 1223] = [(); core::mem::offset_of!(cfg_values, __CFG_SET_RTS_FOR_SIFS_BURSTING_internal)];
const _: [(); 1224] = [(); core::mem::offset_of!(cfg_values, __CFG_SET_SIFS_BURST_internal)];
const _: [(); 1228] = [(); core::mem::offset_of!(cfg_values, __CFG_MAX_MPDUS_IN_AMPDU_internal)];
const _: [(); 1232] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_PHY_REG_internal)];
const _: [(); 1236] = [(); core::mem::offset_of!(cfg_values, __CFG_UPPER_BRSSI_THRESH_internal)];
const _: [(); 1240] = [(); core::mem::offset_of!(cfg_values, __CFG_LOWER_BRSSI_THRESH_internal)];
const _: [(); 1244] = [(); core::mem::offset_of!(cfg_values, __CFG_DTIM_1CHRX_ENABLE_internal)];
const _: [(); 1245] = [(); core::mem::offset_of!(cfg_values, __CFG_DYNAMIC_BW_SWITCH_internal)];
const _: [(); 1246] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_COEX_ALT_CHAINMASK_internal)];
const _: [(); 1247] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_SMART_CHAINMASK_internal)];
const _: [(); 1248] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_FW_RTS_PROFILE_internal)];
const _: [(); 1252] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_FW_DEBUG_LOG_LEVEL_internal)];
const _: [(); 1256] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_FW_LOG_TYPE_internal)];
const _: [(); 1260] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_FW_MODULE_LOG_LEVEL_internal)];
const _: [(); 1773] = [(); core::mem::offset_of!(cfg_values, __CFG_RA_FILTER_ENABLE_internal)];
const _: [(); 1774] = [(); core::mem::offset_of!(cfg_values, __CFG_RA_PRIORITY_internal)];
const _: [(); 1776] = [(); core::mem::offset_of!(cfg_values, __CFG_SET_TSF_GPIO_PIN_internal)];
const _: [(); 1780] = [(); core::mem::offset_of!(cfg_values, __CFG_SET_TSF_PTP_OPT_internal)];
const _: [(); 1784] = [(); core::mem::offset_of!(cfg_values, __CFG_TSF_SYNC_ENABLE_internal)];
const _: [(); 1785] = [(); core::mem::offset_of!(cfg_values, __CFG_IS_SAE_ENABLED_internal)];
const _: [(); 1786] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_GCMP_internal)];
const _: [(); 1788] = [(); core::mem::offset_of!(cfg_values, __CFG_TX_SCH_DELAY_internal)];
const _: [(); 1792] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_SECONDARY_RATE_internal)];
const _: [(); 1796] = [(); core::mem::offset_of!(cfg_values, __CFG_SET_SAP_XLNA_BYPASS_internal)];
const _: [(); 1800] = [(); core::mem::offset_of!(cfg_values, __CFG_SET_ENABLE_ILP_internal)];
const _: [(); 1804] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_FW_WOW_MODULE_LOG_LEVEL_internal)];
const _: [(); 2320] = [(); core::mem::offset_of!(cfg_values, __CFG_SAP_SHO_CONFIG_internal)];
const _: [(); 2324] = [(); core::mem::offset_of!(cfg_values, __CFG_DISABLE_HW_ASSIST_internal)];
const _: [(); 2328] = [(); core::mem::offset_of!(cfg_values, __CFG_PCIE_CONFIG_internal)];
const _: [(); 2332] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_OFDM_SCRAMBLER_SEED_internal)];
const _: [(); 2333] = [(); core::mem::offset_of!(cfg_values, __CFG_PROBE_REQ_IE_ALLOWLIST_internal)];
const _: [(); 2336] = [(); core::mem::offset_of!(cfg_values, __CFG_PROBE_REQ_IE_BIT_MAP0_internal)];
const _: [(); 2340] = [(); core::mem::offset_of!(cfg_values, __CFG_PROBE_REQ_IE_BIT_MAP1_internal)];
const _: [(); 2344] = [(); core::mem::offset_of!(cfg_values, __CFG_PROBE_REQ_IE_BIT_MAP2_internal)];
const _: [(); 2348] = [(); core::mem::offset_of!(cfg_values, __CFG_PROBE_REQ_IE_BIT_MAP3_internal)];
const _: [(); 2352] = [(); core::mem::offset_of!(cfg_values, __CFG_PROBE_REQ_IE_BIT_MAP4_internal)];
const _: [(); 2356] = [(); core::mem::offset_of!(cfg_values, __CFG_PROBE_REQ_IE_BIT_MAP5_internal)];
const _: [(); 2360] = [(); core::mem::offset_of!(cfg_values, __CFG_PROBE_REQ_IE_BIT_MAP6_internal)];
const _: [(); 2364] = [(); core::mem::offset_of!(cfg_values, __CFG_PROBE_REQ_IE_BIT_MAP7_internal)];
const _: [(); 2368] = [(); core::mem::offset_of!(cfg_values, __CFG_PROBE_REQ_OUI_internal)];
const _: [(); 2532] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_TEMP_MIN_LEVEL0_internal)];
const _: [(); 2536] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_TEMP_MAX_LEVEL0_internal)];
const _: [(); 2540] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_TEMP_MIN_LEVEL1_internal)];
const _: [(); 2544] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_TEMP_MAX_LEVEL1_internal)];
const _: [(); 2548] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_TEMP_MIN_LEVEL2_internal)];
const _: [(); 2552] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_TEMP_MAX_LEVEL2_internal)];
const _: [(); 2556] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_TEMP_MIN_LEVEL3_internal)];
const _: [(); 2560] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_TEMP_MAX_LEVEL3_internal)];
const _: [(); 2564] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_TEMP_MIN_LEVEL4_internal)];
const _: [(); 2568] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_TEMP_MAX_LEVEL4_internal)];
const _: [(); 2572] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_TEMP_MIN_LEVEL5_internal)];
const _: [(); 2576] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_TEMP_MAX_LEVEL5_internal)];
const _: [(); 2580] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_MITIGATION_ENABLE_internal)];
const _: [(); 2584] = [(); core::mem::offset_of!(cfg_values, __CFG_THROTTLE_PERIOD_internal)];
const _: [(); 2588] = [(); core::mem::offset_of!(cfg_values, __CFG_THROTTLE_DUTY_CYCLE_LEVEL0_internal)];
const _: [(); 2592] = [(); core::mem::offset_of!(cfg_values, __CFG_THROTTLE_DUTY_CYCLE_LEVEL1_internal)];
const _: [(); 2596] = [(); core::mem::offset_of!(cfg_values, __CFG_THROTTLE_DUTY_CYCLE_LEVEL2_internal)];
const _: [(); 2600] = [(); core::mem::offset_of!(cfg_values, __CFG_THROTTLE_DUTY_CYCLE_LEVEL3_internal)];
const _: [(); 2604] = [(); core::mem::offset_of!(cfg_values, __CFG_THROTTLE_DUTY_CYCLE_LEVEL4_internal)];
const _: [(); 2608] = [(); core::mem::offset_of!(cfg_values, __CFG_THROTTLE_DUTY_CYCLE_LEVEL5_internal)];
const _: [(); 2612] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_SAMPLING_TIME_internal)];
const _: [(); 2616] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_APPS_PRIORITY_internal)];
const _: [(); 2620] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_WPPS_PRIOITY_internal)];
const _: [(); 2624] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_MGMT_ACTION_internal)];
const _: [(); 2628] = [(); core::mem::offset_of!(cfg_values, __CFG_THERMAL_STATS_TEMP_OFFSET_internal)];
const _: [(); 2632] = [(); core::mem::offset_of!(cfg_values, __CFG_DDR_BWM_SAMPLING_TIME_internal)];
const _: [(); 2636] = [(); core::mem::offset_of!(cfg_values, __CFG_DDR_BW_MITIGATION_ENABLE_internal)];
const _: [(); 2640] = [(); core::mem::offset_of!(cfg_values, __CFG_DDR_BWM_PRIORITY_internal)];
const _: [(); 2644] = [(); core::mem::offset_of!(cfg_values, __CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL0_internal)];
const _: [(); 2648] = [(); core::mem::offset_of!(cfg_values, __CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL1_internal)];
const _: [(); 2652] = [(); core::mem::offset_of!(cfg_values, __CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL2_internal)];
const _: [(); 2656] = [(); core::mem::offset_of!(cfg_values, __CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL3_internal)];
const _: [(); 2660] = [(); core::mem::offset_of!(cfg_values, __CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL4_internal)];
const _: [(); 2664] = [(); core::mem::offset_of!(cfg_values, __CFG_DDR_BWM_THROTTLE_DUTY_CYCLE_LEVEL5_internal)];
const _: [(); 4184] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_FLOW_STEERING_ENABLED_internal)];
const _: [(); 4185] = [(); core::mem::offset_of!(cfg_values, __CFG_DP_CE_CLASSIFY_ENABLE_internal)];
const _: [(); 7420] = [(); core::mem::offset_of!(cfg_values, __CFG_ITO_REPEAT_COUNT_internal)];
const _: [(); 10396] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_PKT_FILTER_internal)];
const _: [(); 10400] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_DISABLE_PKT_FILTER_internal)];
const _: [(); 10401] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_APF_ENABLE_internal)];
const _: [(); 10404] = [(); core::mem::offset_of!(cfg_values, __CFG_ACTIVE_UC_APF_MODE_internal)];
const _: [(); 10408] = [(); core::mem::offset_of!(cfg_values, __CFG_ACTIVE_MC_BC_APF_MODE_internal)];
const _: [(); 10412] = [(); core::mem::offset_of!(cfg_values, __CFG_CONFIGURE_APF_PER_SCREEN_STATE_internal)];
const _: [(); 10413] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_SAP_SUSPEND_internal)];
const _: [(); 10414] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_ENABLE_HOST_ARPOFFLOAD_internal)];
const _: [(); 10416] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_HW_FILTER_MODE_internal)];
const _: [(); 10420] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_ENABLE_HOST_SSDP_internal)];
const _: [(); 10421] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_ENABLE_HOST_NSOFFLOAD_internal)];
const _: [(); 10422] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_ENABLE_IGMP_OFFLOAD_internal)];
const _: [(); 10424] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_ENABLE_DYNAMIC_DTIM_internal)];
const _: [(); 10428] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_ENABLE_TELESCOPIC_DTIM_internal)];
const _: [(); 10432] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_MIN_TELESDTIM_LVL_internal)];
const _: [(); 10436] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_ENABLE_MODULATED_DTIM_internal)];
const _: [(); 10440] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_ENABLE_FORCED_DTIM_internal)];
const _: [(); 10441] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_MC_ADDR_LIST_ENABLE_internal)];
const _: [(); 10444] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_POWERSAVE_MODE_internal)];
const _: [(); 10448] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_MAX_PS_POLL_internal)];
const _: [(); 10452] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_WOW_ENABLE_internal)];
const _: [(); 10456] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_SUSPEND_MODE_internal)];
const _: [(); 10460] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_ACTIVE_MODE_internal)];
const _: [(); 10464] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_PWR_FAILURE_internal)];
const _: [(); 10468] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_WOW_DATA_INACTIVITY_TIMEOUT_internal)];
const _: [(); 10472] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_WOW_SPEC_WAKE_INTERVAL_internal)];
const _: [(); 10476] = [(); core::mem::offset_of!(cfg_values, __CFG_RA_RATE_LIMIT_INTERVAL_internal)];
const _: [(); 10480] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_TELES_DTIM_ONLY_ON_SYS_SUSPEND_internal)];
const _: [(); 10481] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_MOD_DTIM_ON_SYS_SUSPEND_internal)];
const _: [(); 10482] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_BUS_SUSPEND_IN_SAP_MODE_internal)];
const _: [(); 10483] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_BUS_SUSPEND_IN_GO_MODE_internal)];
const _: [(); 10484] = [(); core::mem::offset_of!(cfg_values, __CFG_DISCONNECT_SAP_TDLS_IN_WOW_internal)];
const _: [(); 10488] = [(); core::mem::offset_of!(cfg_values, __CFG_IGMP_VERSION_SUPPORT_internal)];
const _: [(); 10492] = [(); core::mem::offset_of!(cfg_values, __CFG_ENABLE_ICMP_OFFLOAD_internal)];
const _: [(); 10496] = [(); core::mem::offset_of!(cfg_values, __CFG_HOST_ACTION_ON_PAGEFAULT_internal)];
const _: [(); 10500] = [(); core::mem::offset_of!(cfg_values, __CFG_MIN_PAGEFAULT_WAKEUPS_FOR_ACTION_internal)];
const _: [(); 10504] = [(); core::mem::offset_of!(cfg_values, __CFG_INTERVAL_FOR_PAGEFAULT_WAKEUP_COUNT_internal)];
const _: [(); 10508] = [(); core::mem::offset_of!(cfg_values, __CFG_SSR_FREQUENCY_ON_PAGEFAULT_internal)];
const _: [(); 10512] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_RUNTIME_PM_DELAY_internal)];
const _: [(); 10516] = [(); core::mem::offset_of!(cfg_values, __CFG_PMO_FW_DEBUG_ENABLE_internal)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cfr_capture_params {
    pub bandwidth: u8, // offset=0
    _pad_0: [u8; 3],
    pub period: u32, // offset=4
    pub method: u8, // offset=8
    _pad_1: [u8; 3],
}
unsafe impl Sync for cfr_capture_params {}
const _: [(); 12] = [(); core::mem::size_of::<cfr_capture_params>()];
const _: [(); 4] = [(); core::mem::align_of::<cfr_capture_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cfr_capture_params, bandwidth)];
const _: [(); 4] = [(); core::mem::offset_of!(cfr_capture_params, period)];
const _: [(); 8] = [(); core::mem::offset_of!(cfr_capture_params, method)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cfr_header_cmn {
    pub start_magic_num: u32, // offset=0
    pub vendorid: u32, // offset=4
    pub cfr_metadata_version: u8, // offset=8
    pub cfr_data_version: u8, // offset=9
    pub chip_type: u8, // offset=10
    pub pltform_type: u8, // offset=11
    pub cfr_metadata_len: u32, // offset=12
    pub host_real_ts: u64, // offset=16
}
unsafe impl Sync for cfr_header_cmn {}
const _: [(); 24] = [(); core::mem::size_of::<cfr_header_cmn>()];
const _: [(); 1] = [(); core::mem::align_of::<cfr_header_cmn>()];
const _: [(); 0] = [(); core::mem::offset_of!(cfr_header_cmn, start_magic_num)];
const _: [(); 4] = [(); core::mem::offset_of!(cfr_header_cmn, vendorid)];
const _: [(); 8] = [(); core::mem::offset_of!(cfr_header_cmn, cfr_metadata_version)];
const _: [(); 9] = [(); core::mem::offset_of!(cfr_header_cmn, cfr_data_version)];
const _: [(); 10] = [(); core::mem::offset_of!(cfr_header_cmn, chip_type)];
const _: [(); 11] = [(); core::mem::offset_of!(cfr_header_cmn, pltform_type)];
const _: [(); 12] = [(); core::mem::offset_of!(cfr_header_cmn, cfr_metadata_len)];
const _: [(); 16] = [(); core::mem::offset_of!(cfr_header_cmn, host_real_ts)];

// kernel-abi | clang sizeof=608 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cfr_rcc_param {
    pub pdev_id: u8, // offset=0
    pub vdev_id: u8, // offset=1
    pub srng_id: u8, // offset=2
    _pad_0: [u8; 1],
    pub capture_duration: u32, // offset=4
    pub capture_interval: u32, // offset=8
    pub ul_mu_user_mask_lower: u32, // offset=12
    pub ul_mu_user_mask_upper: u32, // offset=16
    _pad_1: [u8; 2],
    pub filter_group_bitmap: u16, // offset=22
    _pad_2: [u8; 1],
    pub num_grp_tlvs: u8, // offset=25
    pub curr: [ta_ra_cfr_cfg; 16], // offset=26
    _pad_3: [u8; 6],
    pub modified_in_curr_session: [u64; 1], // offset=592
    _pad_4: [u8; 8],
}
unsafe impl Sync for cfr_rcc_param {}
impl cfr_rcc_param {
    #[inline(always)]
    pub const unsafe fn __bf_get_capture_count(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(600);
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
    pub const unsafe fn __bf_set_capture_count(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(600);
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
    pub const unsafe fn __bf_get_capture_intval_mode_sel(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(602);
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
    pub const unsafe fn __bf_set_capture_intval_mode_sel(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(602);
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
    pub const unsafe fn __bf_get_en_ta_ra_filter_in_as_fp(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(24);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_en_ta_ra_filter_in_as_fp(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(24);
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
    pub const unsafe fn __bf_get_freeze_tlv_delay_cnt_en(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(20);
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
    pub const unsafe fn __bf_set_freeze_tlv_delay_cnt_en(this: *mut Self, __val: u16) {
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
    #[inline(always)]
    pub const unsafe fn __bf_get_freeze_tlv_delay_cnt_thr(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(20);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 8) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_freeze_tlv_delay_cnt_thr(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(20);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_m_all_ftm_ack(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(24);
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
    pub const unsafe fn __bf_set_m_all_ftm_ack(this: *mut Self, __val: u8) {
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
    pub const unsafe fn __bf_get_m_all_packet(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(24);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_m_all_packet(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(24);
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
    pub const unsafe fn __bf_get_m_directed_ftm(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(24);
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
    pub const unsafe fn __bf_set_m_directed_ftm(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(24);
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
    pub const unsafe fn __bf_get_m_ndpa_ndp_all(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(24);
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
    pub const unsafe fn __bf_set_m_ndpa_ndp_all(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(24);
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
    pub const unsafe fn __bf_get_m_ndpa_ndp_directed(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(24);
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
    pub const unsafe fn __bf_set_m_ndpa_ndp_directed(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(24);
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
    pub const unsafe fn __bf_get_m_ta_ra_filter(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(24);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_m_ta_ra_filter(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(24);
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
const _: [(); 608] = [(); core::mem::size_of::<cfr_rcc_param>()];
const _: [(); 8] = [(); core::mem::align_of::<cfr_rcc_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(cfr_rcc_param, pdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(cfr_rcc_param, vdev_id)];
const _: [(); 2] = [(); core::mem::offset_of!(cfr_rcc_param, srng_id)];
const _: [(); 4] = [(); core::mem::offset_of!(cfr_rcc_param, capture_duration)];
const _: [(); 8] = [(); core::mem::offset_of!(cfr_rcc_param, capture_interval)];
const _: [(); 12] = [(); core::mem::offset_of!(cfr_rcc_param, ul_mu_user_mask_lower)];
const _: [(); 16] = [(); core::mem::offset_of!(cfr_rcc_param, ul_mu_user_mask_upper)];
const _: [(); 22] = [(); core::mem::offset_of!(cfr_rcc_param, filter_group_bitmap)];
const _: [(); 25] = [(); core::mem::offset_of!(cfr_rcc_param, num_grp_tlvs)];
const _: [(); 26] = [(); core::mem::offset_of!(cfr_rcc_param, curr)];
const _: [(); 592] = [(); core::mem::offset_of!(cfr_rcc_param, modified_in_curr_session)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cfr_su_sig_info {
    pub coding: u8, // offset=0
    pub stbc: u8, // offset=1
    pub beamformed: u8, // offset=2
    pub dcm: u8, // offset=3
    pub ltf_size: u8, // offset=4
    pub sgi: u8, // offset=5
    _pad_0: [u8; 2],
}
unsafe impl Sync for cfr_su_sig_info {}
const _: [(); 8] = [(); core::mem::size_of::<cfr_su_sig_info>()];
const _: [(); 1] = [(); core::mem::align_of::<cfr_su_sig_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cfr_su_sig_info, coding)];
const _: [(); 1] = [(); core::mem::offset_of!(cfr_su_sig_info, stbc)];
const _: [(); 2] = [(); core::mem::offset_of!(cfr_su_sig_info, beamformed)];
const _: [(); 3] = [(); core::mem::offset_of!(cfr_su_sig_info, dcm)];
const _: [(); 4] = [(); core::mem::offset_of!(cfr_su_sig_info, ltf_size)];
const _: [(); 5] = [(); core::mem::offset_of!(cfr_su_sig_info, sgi)];

// kernel-abi | clang sizeof=84 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cfr_wlanconfig_param {
    _pad_0: [u8; 18],
    pub ta: [u8; 6], // offset=18
    pub ra: [u8; 6], // offset=24
    pub ta_mask: [u8; 6], // offset=30
    pub ra_mask: [u8; 6], // offset=36
    _pad_1: [u8; 26],
    pub ul_mu_user_mask_lower: u32, // offset=68
    pub ul_mu_user_mask_upper: u32, // offset=72
    _pad_2: [u8; 8],
}
unsafe impl Sync for cfr_wlanconfig_param {}
impl cfr_wlanconfig_param {
    #[inline(always)]
    pub const unsafe fn __bf_get_bw(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(52);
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
    pub const unsafe fn __bf_set_bw(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(52);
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
    pub const unsafe fn __bf_get_cap_count(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(80);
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
    pub const unsafe fn __bf_set_cap_count(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(80);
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
    pub const unsafe fn __bf_get_cap_dur(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(44);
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
    pub const unsafe fn __bf_set_cap_dur(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(44);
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
    pub const unsafe fn __bf_get_cap_intval_mode_sel(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(82);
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
    pub const unsafe fn __bf_set_cap_intval_mode_sel(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(82);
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
    pub const unsafe fn __bf_get_cap_intvl(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(48);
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
    pub const unsafe fn __bf_set_cap_intvl(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(48);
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
    pub const unsafe fn __bf_get_en_cfg(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(64);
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
    pub const unsafe fn __bf_set_en_cfg(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(64);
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
    pub const unsafe fn __bf_get_en_ta_ra_filter_in_as_fp(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(43);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_en_ta_ra_filter_in_as_fp(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(43);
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
    pub const unsafe fn __bf_get_expected_ctrl_subtype(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(58);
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
    pub const unsafe fn __bf_set_expected_ctrl_subtype(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(58);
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
    pub const unsafe fn __bf_get_expected_data_subtype(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(60);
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
    pub const unsafe fn __bf_set_expected_data_subtype(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(60);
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
    pub const unsafe fn __bf_get_expected_mgmt_subtype(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(56);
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
    pub const unsafe fn __bf_set_expected_mgmt_subtype(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(56);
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
    pub const unsafe fn __bf_get_freeze_tlv_delay_cnt_en(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(76);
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
    pub const unsafe fn __bf_set_freeze_tlv_delay_cnt_en(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(76);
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
    pub const unsafe fn __bf_get_freeze_tlv_delay_cnt_thr(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(76);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_freeze_tlv_delay_cnt_thr(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(76);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_grp_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(53);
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
    pub const unsafe fn __bf_set_grp_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(53);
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
    pub const unsafe fn __bf_get_nss(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(52);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_nss(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(52);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reset_cfg(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(66);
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
    pub const unsafe fn __bf_set_reset_cfg(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(66);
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
const _: [(); 84] = [(); core::mem::size_of::<cfr_wlanconfig_param>()];
const _: [(); 4] = [(); core::mem::align_of::<cfr_wlanconfig_param>()];
const _: [(); 18] = [(); core::mem::offset_of!(cfr_wlanconfig_param, ta)];
const _: [(); 24] = [(); core::mem::offset_of!(cfr_wlanconfig_param, ra)];
const _: [(); 30] = [(); core::mem::offset_of!(cfr_wlanconfig_param, ta_mask)];
const _: [(); 36] = [(); core::mem::offset_of!(cfr_wlanconfig_param, ra_mask)];
const _: [(); 68] = [(); core::mem::offset_of!(cfr_wlanconfig_param, ul_mu_user_mask_lower)];
const _: [(); 72] = [(); core::mem::offset_of!(cfr_wlanconfig_param, ul_mu_user_mask_upper)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ch_params {
    pub ch_width: u32, // offset=0
    pub sec_ch_offset: u8, // offset=4
    _pad_0: [u8; 1],
    pub center_freq_seg1: u8, // offset=6
    _pad_1: [u8; 1],
    pub mhz_freq_seg0: u32, // offset=8
    pub mhz_freq_seg1: u32, // offset=12
    _pad_2: [u8; 8],
}
unsafe impl Sync for ch_params {}
const _: [(); 24] = [(); core::mem::size_of::<ch_params>()];
const _: [(); 4] = [(); core::mem::align_of::<ch_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(ch_params, ch_width)];
const _: [(); 4] = [(); core::mem::offset_of!(ch_params, sec_ch_offset)];
const _: [(); 6] = [(); core::mem::offset_of!(ch_params, center_freq_seg1)];
const _: [(); 8] = [(); core::mem::offset_of!(ch_params, mhz_freq_seg0)];
const _: [(); 12] = [(); core::mem::offset_of!(ch_params, mhz_freq_seg1)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct chan_info {
    pub freq: u32, // offset=0
    pub phymode: u32, // offset=4
    pub flags: u32, // offset=8
}
unsafe impl Sync for chan_info {}
const _: [(); 12] = [(); core::mem::size_of::<chan_info>()];
const _: [(); 4] = [(); core::mem::align_of::<chan_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(chan_info, freq)];
const _: [(); 4] = [(); core::mem::offset_of!(chan_info, phymode)];
const _: [(); 8] = [(); core::mem::offset_of!(chan_info, flags)];

// kernel-abi | clang sizeof=1228 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct chan_list {
    pub num_chan: u8, // offset=0
    _pad_0: [u8; 3],
    pub chan: [chan_info; 102], // offset=4
}
unsafe impl Sync for chan_list {}
const _: [(); 1228] = [(); core::mem::size_of::<chan_list>()];
const _: [(); 4] = [(); core::mem::align_of::<chan_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(chan_list, num_chan)];
const _: [(); 4] = [(); core::mem::offset_of!(chan_list, chan)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct change_roam_state_arg {
    pub requestor: u32, // offset=0
    pub curr_vdev_id: u8, // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for change_roam_state_arg {}
const _: [(); 8] = [(); core::mem::size_of::<change_roam_state_arg>()];
const _: [(); 4] = [(); core::mem::align_of::<change_roam_state_arg>()];
const _: [(); 0] = [(); core::mem::offset_of!(change_roam_state_arg, requestor)];
const _: [(); 4] = [(); core::mem::offset_of!(change_roam_state_arg, curr_vdev_id)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct channel_info {
    pub chan_freq: u32, // offset=0
    _pad_0: [u8; 20],
}
unsafe impl Sync for channel_info {}
const _: [(); 24] = [(); core::mem::size_of::<channel_info>()];
const _: [(); 8] = [(); core::mem::align_of::<channel_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(channel_info, chan_freq)];

// kernel-abi | clang sizeof=2928 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct channel_list_db {
    _pad_0: [u8; 2880],
    pub scan_count: u8, // offset=2880
    _pad_1: [u8; 7],
    pub rnr_db_lock: qdf_lock_s, // offset=2888
}
unsafe impl Sync for channel_list_db {}
const _: [(); 2928] = [(); core::mem::size_of::<channel_list_db>()];
const _: [(); 8] = [(); core::mem::align_of::<channel_list_db>()];
const _: [(); 2880] = [(); core::mem::offset_of!(channel_list_db, scan_count)];
const _: [(); 2888] = [(); core::mem::offset_of!(channel_list_db, rnr_db_lock)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cm_roam_neighbor_report_offload_params {
    pub offload_11k_enable_bitmask: u32, // offset=0
    pub params_bitmask: u8, // offset=4
    _pad_0: [u8; 3],
    pub time_offset: u32, // offset=8
    pub low_rssi_offset: u32, // offset=12
    pub bmiss_count_trigger: u32, // offset=16
    pub per_threshold_offset: u32, // offset=20
    pub neighbor_report_cache_timeout: u32, // offset=24
    pub max_neighbor_report_req_cap: u32, // offset=28
}
unsafe impl Sync for cm_roam_neighbor_report_offload_params {}
const _: [(); 32] = [(); core::mem::size_of::<cm_roam_neighbor_report_offload_params>()];
const _: [(); 4] = [(); core::mem::align_of::<cm_roam_neighbor_report_offload_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(cm_roam_neighbor_report_offload_params, offload_11k_enable_bitmask)];
const _: [(); 4] = [(); core::mem::offset_of!(cm_roam_neighbor_report_offload_params, params_bitmask)];
const _: [(); 8] = [(); core::mem::offset_of!(cm_roam_neighbor_report_offload_params, time_offset)];
const _: [(); 12] = [(); core::mem::offset_of!(cm_roam_neighbor_report_offload_params, low_rssi_offset)];
const _: [(); 16] = [(); core::mem::offset_of!(cm_roam_neighbor_report_offload_params, bmiss_count_trigger)];
const _: [(); 20] = [(); core::mem::offset_of!(cm_roam_neighbor_report_offload_params, per_threshold_offset)];
const _: [(); 24] = [(); core::mem::offset_of!(cm_roam_neighbor_report_offload_params, neighbor_report_cache_timeout)];
const _: [(); 28] = [(); core::mem::offset_of!(cm_roam_neighbor_report_offload_params, max_neighbor_report_req_cap)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cm_roam_values_copy {
    pub uint_value: u32, // offset=0
    _pad_0: [u8; 4],
    pub bool_value: bool, // offset=8
    _pad_1: [u8; 23],
}
unsafe impl Sync for cm_roam_values_copy {}
const _: [(); 32] = [(); core::mem::size_of::<cm_roam_values_copy>()];
const _: [(); 8] = [(); core::mem::align_of::<cm_roam_values_copy>()];
const _: [(); 0] = [(); core::mem::offset_of!(cm_roam_values_copy, uint_value)];
const _: [(); 8] = [(); core::mem::offset_of!(cm_roam_values_copy, bool_value)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnx_mgr {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    _pad_0: [u8; 200],
}
unsafe impl Sync for cnx_mgr {}
const _: [(); 208] = [(); core::mem::size_of::<cnx_mgr>()];
const _: [(); 8] = [(); core::mem::align_of::<cnx_mgr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnx_mgr, vdev)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct country_code_to_reg_dmn {
    pub country_code: u16, // offset=0
    pub reg_dmn_pair: u16, // offset=2
    _pad_0: [u8; 4],
    pub alpha2: *const u8, // offset=8
    pub name: *const u8, // offset=16
}
unsafe impl Sync for country_code_to_reg_dmn {}
const _: [(); 24] = [(); core::mem::size_of::<country_code_to_reg_dmn>()];
const _: [(); 8] = [(); core::mem::align_of::<country_code_to_reg_dmn>()];
const _: [(); 0] = [(); core::mem::offset_of!(country_code_to_reg_dmn, country_code)];
const _: [(); 2] = [(); core::mem::offset_of!(country_code_to_reg_dmn, reg_dmn_pair)];
const _: [(); 8] = [(); core::mem::offset_of!(country_code_to_reg_dmn, alpha2)];
const _: [(); 16] = [(); core::mem::offset_of!(country_code_to_reg_dmn, name)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crash_inject {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
}
unsafe impl Sync for crash_inject {}
const _: [(); 8] = [(); core::mem::size_of::<crash_inject>()];
const _: [(); 4] = [(); core::mem::align_of::<crash_inject>()];
const _: [(); 0] = [(); core::mem::offset_of!(crash_inject, r#type)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union crypto_align_mac_addr {
    pub align2: __anon_rec_ade4c477dcfe,
    pub align4: __anon_rec_9023579a0cfe,
    pub raw: [u8; 6],
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for crypto_align_mac_addr {}
const _: [(); 8] = [(); core::mem::size_of::<crypto_align_mac_addr>()];
const _: [(); 4] = [(); core::mem::align_of::<crypto_align_mac_addr>()];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crypto_psoc_priv_obj {
    pub crypto_key_lock: qdf_lock_s, // offset=0
    pub crypto_key_cnt: atomic_t, // offset=40
    _pad_0: [u8; 4],
    pub crypto_key_holder: __anon_rec_6ffefa12042e, // offset=48
}
unsafe impl Sync for crypto_psoc_priv_obj {}
const _: [(); 64] = [(); core::mem::size_of::<crypto_psoc_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_psoc_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(crypto_psoc_priv_obj, crypto_key_lock)];
const _: [(); 40] = [(); core::mem::offset_of!(crypto_psoc_priv_obj, crypto_key_cnt)];
const _: [(); 48] = [(); core::mem::offset_of!(crypto_psoc_priv_obj, crypto_key_holder)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct csa_offload_params {
    _pad_0: [u8; 4],
    pub csa_chan_freq: u32, // offset=4
    _pad_1: [u8; 4],
    pub new_ch_width: u32, // offset=12
    _pad_2: [u8; 3],
    pub new_ch_freq_seg1: u8, // offset=19
    pub new_ch_freq_seg2: u8, // offset=20
    _pad_3: [u8; 15],
}
unsafe impl Sync for csa_offload_params {}
const _: [(); 36] = [(); core::mem::size_of::<csa_offload_params>()];
const _: [(); 4] = [(); core::mem::align_of::<csa_offload_params>()];
const _: [(); 4] = [(); core::mem::offset_of!(csa_offload_params, csa_chan_freq)];
const _: [(); 12] = [(); core::mem::offset_of!(csa_offload_params, new_ch_width)];
const _: [(); 19] = [(); core::mem::offset_of!(csa_offload_params, new_ch_freq_seg1)];
const _: [(); 20] = [(); core::mem::offset_of!(csa_offload_params, new_ch_freq_seg2)];

// kernel-abi | clang sizeof=160 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct csi_cfr_header {
    pub cmn: cfr_header_cmn, // offset=0
    pub u: __anon_rec_f8b2135168ce, // offset=24
}
unsafe impl Sync for csi_cfr_header {}
const _: [(); 160] = [(); core::mem::size_of::<csi_cfr_header>()];
const _: [(); 1] = [(); core::mem::align_of::<csi_cfr_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(csi_cfr_header, cmn)];
const _: [(); 24] = [(); core::mem::offset_of!(csi_cfr_header, u)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dbr_module_config {
    pub num_resp_per_event: u32, // offset=0
    pub event_timeout_in_ms: u32, // offset=4
}
unsafe impl Sync for dbr_module_config {}
const _: [(); 8] = [(); core::mem::size_of::<dbr_module_config>()];
const _: [(); 4] = [(); core::mem::align_of::<dbr_module_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(dbr_module_config, num_resp_per_event)];
const _: [(); 4] = [(); core::mem::offset_of!(dbr_module_config, event_timeout_in_ms)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct delayed_work {
    _pad_0: [u8; 88],
}
unsafe impl Sync for delayed_work {}
const _: [(); 88] = [(); core::mem::size_of::<delayed_work>()];
const _: [(); 8] = [(); core::mem::align_of::<delayed_work>()];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 824],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct direct_buf_rx_data {
    pub dbr_len: u64, // offset=0
    pub vaddr: *mut core::ffi::c_void, // offset=8
    pub cookie: u32, // offset=16
    _pad_0: [u8; 4],
    pub paddr: u64, // offset=24
    pub meta_data_valid: bool, // offset=32
    _pad_1: [u8; 3],
    pub meta_data: direct_buf_rx_metadata, // offset=36
    _pad_2: [u8; 20],
}
unsafe impl Sync for direct_buf_rx_data {}
const _: [(); 104] = [(); core::mem::size_of::<direct_buf_rx_data>()];
const _: [(); 8] = [(); core::mem::align_of::<direct_buf_rx_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(direct_buf_rx_data, dbr_len)];
const _: [(); 8] = [(); core::mem::offset_of!(direct_buf_rx_data, vaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(direct_buf_rx_data, cookie)];
const _: [(); 24] = [(); core::mem::offset_of!(direct_buf_rx_data, paddr)];
const _: [(); 32] = [(); core::mem::offset_of!(direct_buf_rx_data, meta_data_valid)];
const _: [(); 36] = [(); core::mem::offset_of!(direct_buf_rx_data, meta_data)];

// kernel-abi | clang sizeof=48 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct direct_buf_rx_metadata {
    pub noisefloor: [i32; 8], // offset=0
    pub reset_delay: u32, // offset=32
    pub cfreq1: u32, // offset=36
    pub cfreq2: u32, // offset=40
    pub ch_width: u32, // offset=44
}
unsafe impl Sync for direct_buf_rx_metadata {}
const _: [(); 48] = [(); core::mem::size_of::<direct_buf_rx_metadata>()];
const _: [(); 4] = [(); core::mem::align_of::<direct_buf_rx_metadata>()];
const _: [(); 0] = [(); core::mem::offset_of!(direct_buf_rx_metadata, noisefloor)];
const _: [(); 32] = [(); core::mem::offset_of!(direct_buf_rx_metadata, reset_delay)];
const _: [(); 36] = [(); core::mem::offset_of!(direct_buf_rx_metadata, cfreq1)];
const _: [(); 40] = [(); core::mem::offset_of!(direct_buf_rx_metadata, cfreq2)];
const _: [(); 44] = [(); core::mem::offset_of!(direct_buf_rx_metadata, ch_width)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct disa_encrypt_decrypt_req_params {
    _pad_0: [u8; 112],
}
unsafe impl Sync for disa_encrypt_decrypt_req_params {}
const _: [(); 112] = [(); core::mem::size_of::<disa_encrypt_decrypt_req_params>()];
const _: [(); 8] = [(); core::mem::align_of::<disa_encrypt_decrypt_req_params>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct disa_encrypt_decrypt_resp_params {
    _pad_0: [u8; 24],
}
unsafe impl Sync for disa_encrypt_decrypt_resp_params {}
const _: [(); 24] = [(); core::mem::size_of::<disa_encrypt_decrypt_resp_params>()];
const _: [(); 8] = [(); core::mem::align_of::<disa_encrypt_decrypt_resp_params>()];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disa_psoc_priv_obj {
    _pad_0: [u8; 8],
    pub disa_tx_ops: wlan_disa_tx_ops, // offset=8
    pub lock: qdf_spinlock, // offset=32
}
unsafe impl Sync for disa_psoc_priv_obj {}
const _: [(); 48] = [(); core::mem::size_of::<disa_psoc_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<disa_psoc_priv_obj>()];
const _: [(); 8] = [(); core::mem::offset_of!(disa_psoc_priv_obj, disa_tx_ops)];
const _: [(); 32] = [(); core::mem::offset_of!(disa_psoc_priv_obj, lock)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct disallow_mlo_modes {
    pub allow_mcc: u32, // offset=0
    pub disallow_mcc: u32, // offset=4
}
unsafe impl Sync for disallow_mlo_modes {}
const _: [(); 8] = [(); core::mem::size_of::<disallow_mlo_modes>()];
const _: [(); 4] = [(); core::mem::align_of::<disallow_mlo_modes>()];
const _: [(); 0] = [(); core::mem::offset_of!(disallow_mlo_modes, allow_mcc)];
const _: [(); 4] = [(); core::mem::offset_of!(disallow_mlo_modes, disallow_mcc)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dp_page_pool_t { _opaque: [u8; 0] }
unsafe impl Sync for dp_page_pool_t {}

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

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct edca_ie {
    pub ie: u8, // offset=0
    pub len: u8, // offset=1
    _pad_0: [u8; 2],
    pub ac_record: [ac_param_record; 4], // offset=4
}
unsafe impl Sync for edca_ie {}
const _: [(); 20] = [(); core::mem::size_of::<edca_ie>()];
const _: [(); 1] = [(); core::mem::align_of::<edca_ie>()];
const _: [(); 0] = [(); core::mem::offset_of!(edca_ie, ie)];
const _: [(); 1] = [(); core::mem::offset_of!(edca_ie, len)];
const _: [(); 4] = [(); core::mem::offset_of!(edca_ie, ac_record)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct element_info {
    pub len: u32, // offset=0
    _pad_0: [u8; 4],
    pub ptr: *mut u8, // offset=8
}
unsafe impl Sync for element_info {}
const _: [(); 16] = [(); core::mem::size_of::<element_info>()];
const _: [(); 8] = [(); core::mem::align_of::<element_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(element_info, len)];
const _: [(); 8] = [(); core::mem::offset_of!(element_info, ptr)];

// kernel-abi | clang sizeof=136 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct enh_cfr_metadata {
    pub status: u8, // offset=0
    pub capture_bw: u8, // offset=1
    pub channel_bw: u8, // offset=2
    pub phy_mode: u8, // offset=3
    pub prim20_chan: u16, // offset=4
    pub center_freq1: u16, // offset=6
    pub center_freq2: u16, // offset=8
    pub capture_mode: u8, // offset=10
    pub capture_type: u8, // offset=11
    pub sts_count: u8, // offset=12
    pub num_rx_chain: u8, // offset=13
    pub timestamp: u64, // offset=14
    pub length: u32, // offset=22
    pub is_mu_ppdu: u8, // offset=26
    pub num_mu_users: u8, // offset=27
    pub peer_addr: __anon_rec_aa7e56d723aa, // offset=28
    pub chain_rssi: [u32; 8], // offset=52
    pub chain_phase: [u16; 8], // offset=84
    pub rtt_cfo_measurement: u32, // offset=100
    pub agc_gain: [u8; 8], // offset=104
    pub rx_start_ts: u32, // offset=112
    pub mcs_rate: u16, // offset=116
    pub gi_type: u16, // offset=118
    pub sig_info: cfr_su_sig_info, // offset=120
    pub agc_gain_tbl_index: [u8; 8], // offset=128
}
unsafe impl Sync for enh_cfr_metadata {}
const _: [(); 136] = [(); core::mem::size_of::<enh_cfr_metadata>()];
const _: [(); 1] = [(); core::mem::align_of::<enh_cfr_metadata>()];
const _: [(); 0] = [(); core::mem::offset_of!(enh_cfr_metadata, status)];
const _: [(); 1] = [(); core::mem::offset_of!(enh_cfr_metadata, capture_bw)];
const _: [(); 2] = [(); core::mem::offset_of!(enh_cfr_metadata, channel_bw)];
const _: [(); 3] = [(); core::mem::offset_of!(enh_cfr_metadata, phy_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(enh_cfr_metadata, prim20_chan)];
const _: [(); 6] = [(); core::mem::offset_of!(enh_cfr_metadata, center_freq1)];
const _: [(); 8] = [(); core::mem::offset_of!(enh_cfr_metadata, center_freq2)];
const _: [(); 10] = [(); core::mem::offset_of!(enh_cfr_metadata, capture_mode)];
const _: [(); 11] = [(); core::mem::offset_of!(enh_cfr_metadata, capture_type)];
const _: [(); 12] = [(); core::mem::offset_of!(enh_cfr_metadata, sts_count)];
const _: [(); 13] = [(); core::mem::offset_of!(enh_cfr_metadata, num_rx_chain)];
const _: [(); 14] = [(); core::mem::offset_of!(enh_cfr_metadata, timestamp)];
const _: [(); 22] = [(); core::mem::offset_of!(enh_cfr_metadata, length)];
const _: [(); 26] = [(); core::mem::offset_of!(enh_cfr_metadata, is_mu_ppdu)];
const _: [(); 27] = [(); core::mem::offset_of!(enh_cfr_metadata, num_mu_users)];
const _: [(); 28] = [(); core::mem::offset_of!(enh_cfr_metadata, peer_addr)];
const _: [(); 52] = [(); core::mem::offset_of!(enh_cfr_metadata, chain_rssi)];
const _: [(); 84] = [(); core::mem::offset_of!(enh_cfr_metadata, chain_phase)];
const _: [(); 100] = [(); core::mem::offset_of!(enh_cfr_metadata, rtt_cfo_measurement)];
const _: [(); 104] = [(); core::mem::offset_of!(enh_cfr_metadata, agc_gain)];
const _: [(); 112] = [(); core::mem::offset_of!(enh_cfr_metadata, rx_start_ts)];
const _: [(); 116] = [(); core::mem::offset_of!(enh_cfr_metadata, mcs_rate)];
const _: [(); 118] = [(); core::mem::offset_of!(enh_cfr_metadata, gi_type)];
const _: [(); 120] = [(); core::mem::offset_of!(enh_cfr_metadata, sig_info)];
const _: [(); 128] = [(); core::mem::offset_of!(enh_cfr_metadata, agc_gain_tbl_index)];

// kernel-abi | clang sizeof=5 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct epcs_frm {
    pub category: u8, // offset=0
    pub protected_eht_action: u8, // offset=1
    pub dialog_token: u8, // offset=2
    pub resp: __anon_rec_a519904540ab, // offset=3
}
unsafe impl Sync for epcs_frm {}
const _: [(); 5] = [(); core::mem::size_of::<epcs_frm>()];
const _: [(); 1] = [(); core::mem::align_of::<epcs_frm>()];
const _: [(); 0] = [(); core::mem::offset_of!(epcs_frm, category)];
const _: [(); 1] = [(); core::mem::offset_of!(epcs_frm, protected_eht_action)];
const _: [(); 2] = [(); core::mem::offset_of!(epcs_frm, dialog_token)];
const _: [(); 3] = [(); core::mem::offset_of!(epcs_frm, resp)];

// kernel-abi | clang sizeof=7 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct epcs_peer_authorize_info {
    pub valid: bool, // offset=0
    pub peer_mld_mac: [u8; 6], // offset=1
}
unsafe impl Sync for epcs_peer_authorize_info {}
const _: [(); 7] = [(); core::mem::size_of::<epcs_peer_authorize_info>()];
const _: [(); 1] = [(); core::mem::align_of::<epcs_peer_authorize_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(epcs_peer_authorize_info, valid)];
const _: [(); 1] = [(); core::mem::offset_of!(epcs_peer_authorize_info, peer_mld_mac)];

// kernel-abi | clang sizeof=3 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct extn_ie_header {
    pub ie_id: u8, // offset=0
    pub ie_len: u8, // offset=1
    pub ie_extn_id: u8, // offset=2
}
unsafe impl Sync for extn_ie_header {}
const _: [(); 3] = [(); core::mem::size_of::<extn_ie_header>()];
const _: [(); 1] = [(); core::mem::align_of::<extn_ie_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(extn_ie_header, ie_id)];
const _: [(); 1] = [(); core::mem::offset_of!(extn_ie_header, ie_len)];
const _: [(); 2] = [(); core::mem::offset_of!(extn_ie_header, ie_extn_id)];

// kernel-abi | clang sizeof=2448 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct fils_connect_rsp_params {
    _pad_0: [u8; 2448],
}
unsafe impl Sync for fils_connect_rsp_params {}
const _: [(); 2448] = [(); core::mem::size_of::<fils_connect_rsp_params>()];
const _: [(); 8] = [(); core::mem::align_of::<fils_connect_rsp_params>()];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct force_inactive_modes {
    pub force_inactive_hc_id: u32, // offset=0
    pub force_inactive_num_hc_id: u32, // offset=4
}
unsafe impl Sync for force_inactive_modes {}
const _: [(); 8] = [(); core::mem::size_of::<force_inactive_modes>()];
const _: [(); 4] = [(); core::mem::align_of::<force_inactive_modes>()];
const _: [(); 0] = [(); core::mem::offset_of!(force_inactive_modes, force_inactive_hc_id)];
const _: [(); 4] = [(); core::mem::offset_of!(force_inactive_modes, force_inactive_num_hc_id)];

// kernel-abi | clang sizeof=16 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct frame_pn_params {
    pub curr_pn: [u8; 8], // offset=0
    pub prev_pn: [u8; 8], // offset=8
}
unsafe impl Sync for frame_pn_params {}
const _: [(); 16] = [(); core::mem::size_of::<frame_pn_params>()];
const _: [(); 1] = [(); core::mem::align_of::<frame_pn_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(frame_pn_params, curr_pn)];
const _: [(); 8] = [(); core::mem::offset_of!(frame_pn_params, prev_pn)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct frm_conn_ap {
    _pad_0: [u8; 1],
    pub is_conn_ap_frm: u8, // offset=1
}
unsafe impl Sync for frm_conn_ap {}
const _: [(); 2] = [(); core::mem::size_of::<frm_conn_ap>()];
const _: [(); 1] = [(); core::mem::align_of::<frm_conn_ap>()];
const _: [(); 1] = [(); core::mem::offset_of!(frm_conn_ap, is_conn_ap_frm)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ftm_seg_hdr_info {
    pub len: u32, // offset=0
    _pad_0: [u8; 4],
    pub segment_info: u32, // offset=8
    _pad_1: [u8; 4],
}
unsafe impl Sync for ftm_seg_hdr_info {}
const _: [(); 16] = [(); core::mem::size_of::<ftm_seg_hdr_info>()];
const _: [(); 4] = [(); core::mem::align_of::<ftm_seg_hdr_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ftm_seg_hdr_info, len)];
const _: [(); 8] = [(); core::mem::offset_of!(ftm_seg_hdr_info, segment_info)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fwol_thermal_callbacks {
    pub notify_thermal_throttle_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut thermal_throttle_info) -> u32>, // offset=0
}
unsafe impl Sync for fwol_thermal_callbacks {}
const _: [(); 8] = [(); core::mem::size_of::<fwol_thermal_callbacks>()];
const _: [(); 8] = [(); core::mem::align_of::<fwol_thermal_callbacks>()];
const _: [(); 0] = [(); core::mem::offset_of!(fwol_thermal_callbacks, notify_thermal_throttle_handler)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct get_elna_bypass_request {
    pub vdev_id: u8, // offset=0
}
unsafe impl Sync for get_elna_bypass_request {}
const _: [(); 1] = [(); core::mem::size_of::<get_elna_bypass_request>()];
const _: [(); 1] = [(); core::mem::align_of::<get_elna_bypass_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(get_elna_bypass_request, vdev_id)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct get_elna_bypass_response {
    _pad_0: [u8; 4],
    pub elna_mode: u32, // offset=4
}
unsafe impl Sync for get_elna_bypass_response {}
const _: [(); 8] = [(); core::mem::size_of::<get_elna_bypass_response>()];
const _: [(); 4] = [(); core::mem::align_of::<get_elna_bypass_response>()];
const _: [(); 4] = [(); core::mem::offset_of!(get_elna_bypass_response, elna_mode)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpio_config_params {
    pub pin_num: u32, // offset=0
    pub pin_dir: u32, // offset=4
    pub pin_pull_type: u32, // offset=8
    pub pin_intr_mode: u32, // offset=12
    pub mux_config_val: u32, // offset=16
    pub drive: u32, // offset=20
    pub init_enable: u32, // offset=24
}
unsafe impl Sync for gpio_config_params {}
const _: [(); 28] = [(); core::mem::size_of::<gpio_config_params>()];
const _: [(); 4] = [(); core::mem::align_of::<gpio_config_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpio_config_params, pin_num)];
const _: [(); 4] = [(); core::mem::offset_of!(gpio_config_params, pin_dir)];
const _: [(); 8] = [(); core::mem::offset_of!(gpio_config_params, pin_pull_type)];
const _: [(); 12] = [(); core::mem::offset_of!(gpio_config_params, pin_intr_mode)];
const _: [(); 16] = [(); core::mem::offset_of!(gpio_config_params, mux_config_val)];
const _: [(); 20] = [(); core::mem::offset_of!(gpio_config_params, drive)];
const _: [(); 24] = [(); core::mem::offset_of!(gpio_config_params, init_enable)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpio_output_params {
    pub pin_num: u32, // offset=0
    pub pin_set: u32, // offset=4
}
unsafe impl Sync for gpio_output_params {}
const _: [(); 8] = [(); core::mem::size_of::<gpio_output_params>()];
const _: [(); 4] = [(); core::mem::align_of::<gpio_output_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpio_output_params, pin_num)];
const _: [(); 4] = [(); core::mem::offset_of!(gpio_output_params, pin_set)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpio_psoc_priv_obj {
    pub lock: qdf_spinlock, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for gpio_psoc_priv_obj {}
const _: [(); 24] = [(); core::mem::size_of::<gpio_psoc_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<gpio_psoc_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpio_psoc_priv_obj, lock)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct green_ap_hdd_callback {
    pub send_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_green_ap_ll_ps_event_param) -> u32>, // offset=0
}
unsafe impl Sync for green_ap_hdd_callback {}
const _: [(); 8] = [(); core::mem::size_of::<green_ap_hdd_callback>()];
const _: [(); 8] = [(); core::mem::align_of::<green_ap_hdd_callback>()];
const _: [(); 0] = [(); core::mem::offset_of!(green_ap_hdd_callback, send_event)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct green_ap_ll_ps_cmd_param {
    pub state: u8, // offset=0
    _pad_0: [u8; 1],
    pub bcn_interval: u16, // offset=2
    pub cookie: u32, // offset=4
}
unsafe impl Sync for green_ap_ll_ps_cmd_param {}
const _: [(); 8] = [(); core::mem::size_of::<green_ap_ll_ps_cmd_param>()];
const _: [(); 4] = [(); core::mem::align_of::<green_ap_ll_ps_cmd_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(green_ap_ll_ps_cmd_param, state)];
const _: [(); 2] = [(); core::mem::offset_of!(green_ap_ll_ps_cmd_param, bcn_interval)];
const _: [(); 4] = [(); core::mem::offset_of!(green_ap_ll_ps_cmd_param, cookie)];

// kernel-abi | clang sizeof=216 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct hdd_config {
    _pad_0: [u8; 132],
    pub cfg_wmi_credit_cnt: u32, // offset=132
    _pad_1: [u8; 56],
    pub exclude_selftx_from_cca_busy: bool, // offset=192
    _pad_2: [u8; 23],
}
unsafe impl Sync for hdd_config {}
const _: [(); 216] = [(); core::mem::size_of::<hdd_config>()];
const _: [(); 8] = [(); core::mem::align_of::<hdd_config>()];
const _: [(); 132] = [(); core::mem::offset_of!(hdd_config, cfg_wmi_credit_cnt)];
const _: [(); 192] = [(); core::mem::offset_of!(hdd_config, exclude_selftx_from_cca_busy)];

// kernel-abi | clang sizeof=7936 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdd_context {
    _pad_0: [u8; 104],
    pub config: *mut hdd_config, // offset=104
    _pad_1: [u8; 392],
    pub target_type: u32, // offset=504
    _pad_2: [u8; 6124],
    pub is_wifi3_0_target: bool, // offset=6632
    _pad_3: [u8; 1303],
}
unsafe impl Sync for hdd_context {}
const _: [(); 7936] = [(); core::mem::size_of::<hdd_context>()];
const _: [(); 8] = [(); core::mem::align_of::<hdd_context>()];
const _: [(); 104] = [(); core::mem::offset_of!(hdd_context, config)];
const _: [(); 504] = [(); core::mem::offset_of!(hdd_context, target_type)];
const _: [(); 6632] = [(); core::mem::offset_of!(hdd_context, is_wifi3_0_target)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hif_opaque_softc {
    _empty: [u8; 0],
}
unsafe impl Sync for hif_opaque_softc {}
const _: [(); 0] = [(); core::mem::size_of::<hif_opaque_softc>()];
const _: [(); 1] = [(); core::mem::align_of::<hif_opaque_softc>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct hif_target_info {
    _pad_0: [u8; 4],
    pub target_type: u32, // offset=4
    _pad_1: [u8; 16],
}
unsafe impl Sync for hif_target_info {}
const _: [(); 24] = [(); core::mem::size_of::<hif_target_info>()];
const _: [(); 8] = [(); core::mem::align_of::<hif_target_info>()];
const _: [(); 4] = [(); core::mem::offset_of!(hif_target_info, target_type)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hint_bssid {
    pub freq_flags: u32, // offset=0
    pub bssid: qdf_mac_addr, // offset=4
    _pad_0: [u8; 2],
}
unsafe impl Sync for hint_bssid {}
const _: [(); 12] = [(); core::mem::size_of::<hint_bssid>()];
const _: [(); 4] = [(); core::mem::align_of::<hint_bssid>()];
const _: [(); 0] = [(); core::mem::offset_of!(hint_bssid, freq_flags)];
const _: [(); 4] = [(); core::mem::offset_of!(hint_bssid, bssid)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hint_short_ssid {
    pub freq_flags: u32, // offset=0
    pub short_ssid: u32, // offset=4
}
unsafe impl Sync for hint_short_ssid {}
const _: [(); 8] = [(); core::mem::size_of::<hint_short_ssid>()];
const _: [(); 4] = [(); core::mem::align_of::<hint_short_ssid>()];
const _: [(); 0] = [(); core::mem::offset_of!(hint_short_ssid, freq_flags)];
const _: [(); 4] = [(); core::mem::offset_of!(hint_short_ssid, short_ssid)];

// kernel-abi | clang sizeof=10 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct host_event_tdls_tx_rx_mgmt {
    pub event_id: u8, // offset=0
    pub tx_rx: u8, // offset=1
    pub r#type: u8, // offset=2
    pub action_sub_type: u8, // offset=3
    pub peer_mac: [u8; 6], // offset=4
}
unsafe impl Sync for host_event_tdls_tx_rx_mgmt {}
const _: [(); 10] = [(); core::mem::size_of::<host_event_tdls_tx_rx_mgmt>()];
const _: [(); 1] = [(); core::mem::align_of::<host_event_tdls_tx_rx_mgmt>()];
const _: [(); 0] = [(); core::mem::offset_of!(host_event_tdls_tx_rx_mgmt, event_id)];
const _: [(); 1] = [(); core::mem::offset_of!(host_event_tdls_tx_rx_mgmt, tx_rx)];
const _: [(); 2] = [(); core::mem::offset_of!(host_event_tdls_tx_rx_mgmt, r#type)];
const _: [(); 3] = [(); core::mem::offset_of!(host_event_tdls_tx_rx_mgmt, action_sub_type)];
const _: [(); 4] = [(); core::mem::offset_of!(host_event_tdls_tx_rx_mgmt, peer_mac)];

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
    _pad_0: [u8; 4],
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

// kernel-abi | clang sizeof=2 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct ie_header {
    pub ie_id: u8, // offset=0
    pub ie_len: u8, // offset=1
}
unsafe impl Sync for ie_header {}
const _: [(); 2] = [(); core::mem::size_of::<ie_header>()];
const _: [(); 1] = [(); core::mem::align_of::<ie_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(ie_header, ie_id)];
const _: [(); 1] = [(); core::mem::offset_of!(ie_header, ie_len)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ie_list {
    _pad_0: [u8; 472],
    pub ehtcap: *mut u8, // offset=472
    pub ehtop: *mut u8, // offset=480
    _pad_1: [u8; 8],
    pub multi_link_bv: *mut u8, // offset=496
    _pad_2: [u8; 8],
    pub t2lm: [*mut u8; 2], // offset=512
    _pad_3: [u8; 32],
}
unsafe impl Sync for ie_list {}
const _: [(); 560] = [(); core::mem::size_of::<ie_list>()];
const _: [(); 8] = [(); core::mem::align_of::<ie_list>()];
const _: [(); 472] = [(); core::mem::offset_of!(ie_list, ehtcap)];
const _: [(); 480] = [(); core::mem::offset_of!(ie_list, ehtop)];
const _: [(); 496] = [(); core::mem::offset_of!(ie_list, multi_link_bv)];
const _: [(); 512] = [(); core::mem::offset_of!(ie_list, t2lm)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct ieee80211_frame {
    pub i_fc: [u8; 2], // offset=0
    _pad_0: [u8; 2],
    pub i_addr1: [u8; 6], // offset=4
    pub i_addr2: [u8; 6], // offset=10
    pub i_addr3: [u8; 6], // offset=16
    pub i_seq: [u8; 2], // offset=22
}
unsafe impl Sync for ieee80211_frame {}
const _: [(); 24] = [(); core::mem::size_of::<ieee80211_frame>()];
const _: [(); 1] = [(); core::mem::align_of::<ieee80211_frame>()];
const _: [(); 0] = [(); core::mem::offset_of!(ieee80211_frame, i_fc)];
const _: [(); 4] = [(); core::mem::offset_of!(ieee80211_frame, i_addr1)];
const _: [(); 10] = [(); core::mem::offset_of!(ieee80211_frame, i_addr2)];
const _: [(); 16] = [(); core::mem::offset_of!(ieee80211_frame, i_addr3)];
const _: [(); 22] = [(); core::mem::offset_of!(ieee80211_frame, i_seq)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct if_mgr_ap_info {
    pub ap_freq: u32, // offset=0
}
unsafe impl Sync for if_mgr_ap_info {}
const _: [(); 4] = [(); core::mem::size_of::<if_mgr_ap_info>()];
const _: [(); 4] = [(); core::mem::align_of::<if_mgr_ap_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(if_mgr_ap_info, ap_freq)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct if_mgr_event_data {
    pub status: u32, // offset=0
    _pad_0: [u8; 4],
    pub validate_bss_info: validate_bss_data, // offset=8
    pub ap_info: if_mgr_ap_info, // offset=40
    _pad_1: [u8; 4],
    pub data: *mut core::ffi::c_void, // offset=48
}
unsafe impl Sync for if_mgr_event_data {}
const _: [(); 56] = [(); core::mem::size_of::<if_mgr_event_data>()];
const _: [(); 8] = [(); core::mem::align_of::<if_mgr_event_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(if_mgr_event_data, status)];
const _: [(); 8] = [(); core::mem::offset_of!(if_mgr_event_data, validate_bss_info)];
const _: [(); 40] = [(); core::mem::offset_of!(if_mgr_event_data, ap_info)];
const _: [(); 48] = [(); core::mem::offset_of!(if_mgr_event_data, data)];

// kernel-abi | clang sizeof=5 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct interf_rsp {
    pub interf_type: u8, // offset=0
    pub interf_min_freq: u16, // offset=1
    pub interf_max_freq: u16, // offset=3
}
unsafe impl Sync for interf_rsp {}
const _: [(); 5] = [(); core::mem::size_of::<interf_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<interf_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(interf_rsp, interf_type)];
const _: [(); 1] = [(); core::mem::offset_of!(interf_rsp, interf_min_freq)];
const _: [(); 3] = [(); core::mem::offset_of!(interf_rsp, interf_max_freq)];

// kernel-abi | clang sizeof=52 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct interf_src_rsp {
    pub count: u16, // offset=0
    pub interf: [interf_rsp; 10], // offset=2
}
unsafe impl Sync for interf_src_rsp {}
const _: [(); 52] = [(); core::mem::size_of::<interf_src_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<interf_src_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(interf_src_rsp, count)];
const _: [(); 2] = [(); core::mem::offset_of!(interf_src_rsp, interf)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct iommu_domain {
    _pad_0: [u8; 112],
}
unsafe impl Sync for iommu_domain {}
const _: [(); 112] = [(); core::mem::size_of::<iommu_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<iommu_domain>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct key_mgmt_list {
    pub key_mgmt: u32, // offset=0
}
unsafe impl Sync for key_mgmt_list {}
const _: [(); 4] = [(); core::mem::size_of::<key_mgmt_list>()];
const _: [(); 4] = [(); core::mem::align_of::<key_mgmt_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(key_mgmt_list, key_mgmt)];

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

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct look_up_table {
    pub dbr_recv: bool, // offset=0
    pub tx_recv: bool, // offset=1
    _pad_0: [u8; 6],
    pub data: *mut u8, // offset=8
    pub data_len: u32, // offset=16
    pub dbr_ppdu_id: u16, // offset=20
    pub tx_ppdu_id: u16, // offset=22
    pub dbr_address: u64, // offset=24
    pub tx_address1: u32, // offset=32
    pub tx_address2: u32, // offset=36
    pub header: csi_cfr_header, // offset=40
    pub dma_hdr: whal_cfir_dma_hdr, // offset=200
    pub txrx_tstamp: u64, // offset=208
    pub dbr_tstamp: u64, // offset=216
    pub header_length: u32, // offset=224
    pub payload_length: u32, // offset=228
}
unsafe impl Sync for look_up_table {}
const _: [(); 232] = [(); core::mem::size_of::<look_up_table>()];
const _: [(); 8] = [(); core::mem::align_of::<look_up_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(look_up_table, dbr_recv)];
const _: [(); 1] = [(); core::mem::offset_of!(look_up_table, tx_recv)];
const _: [(); 8] = [(); core::mem::offset_of!(look_up_table, data)];
const _: [(); 16] = [(); core::mem::offset_of!(look_up_table, data_len)];
const _: [(); 20] = [(); core::mem::offset_of!(look_up_table, dbr_ppdu_id)];
const _: [(); 22] = [(); core::mem::offset_of!(look_up_table, tx_ppdu_id)];
const _: [(); 24] = [(); core::mem::offset_of!(look_up_table, dbr_address)];
const _: [(); 32] = [(); core::mem::offset_of!(look_up_table, tx_address1)];
const _: [(); 36] = [(); core::mem::offset_of!(look_up_table, tx_address2)];
const _: [(); 40] = [(); core::mem::offset_of!(look_up_table, header)];
const _: [(); 200] = [(); core::mem::offset_of!(look_up_table, dma_hdr)];
const _: [(); 208] = [(); core::mem::offset_of!(look_up_table, txrx_tstamp)];
const _: [(); 216] = [(); core::mem::offset_of!(look_up_table, dbr_tstamp)];
const _: [(); 224] = [(); core::mem::offset_of!(look_up_table, header_length)];
const _: [(); 228] = [(); core::mem::offset_of!(look_up_table, payload_length)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mac_addr_search {
    pub ml_peer: *mut wlan_mlo_peer_context, // offset=0
    pub mac_addr: qdf_mac_addr, // offset=8
    _pad_0: [u8; 2],
}
unsafe impl Sync for mac_addr_search {}
const _: [(); 16] = [(); core::mem::size_of::<mac_addr_search>()];
const _: [(); 8] = [(); core::mem::align_of::<mac_addr_search>()];
const _: [(); 0] = [(); core::mem::offset_of!(mac_addr_search, ml_peer)];
const _: [(); 8] = [(); core::mem::offset_of!(mac_addr_search, mac_addr)];

// kernel-abi | clang sizeof=21576 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mac_context {
    _pad_0: [u8; 20833],
    pub no_ack_policy_cfg: [u8; 4], // offset=20833
    _pad_1: [u8; 739],
}
unsafe impl Sync for mac_context {}
const _: [(); 21576] = [(); core::mem::size_of::<mac_context>()];
const _: [(); 8] = [(); core::mem::align_of::<mac_context>()];
const _: [(); 20833] = [(); core::mem::offset_of!(mac_context, no_ack_policy_cfg)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mac_start_params {
    pub driver_type: u32, // offset=0
}
unsafe impl Sync for mac_start_params {}
const _: [(); 4] = [(); core::mem::size_of::<mac_start_params>()];
const _: [(); 4] = [(); core::mem::align_of::<mac_start_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(mac_start_params, driver_type)];

// kernel-abi | clang sizeof=28 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct macrx_freeze_capture_channel {
    _pad_0: [u8; 28],
}
unsafe impl Sync for macrx_freeze_capture_channel {}
impl macrx_freeze_capture_channel {
    #[inline(always)]
    pub const unsafe fn __bf_get_capture_reason(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 3) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_capture_reason(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_directed(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(26);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_directed(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(26);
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
    pub const unsafe fn __bf_get_freeze(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_freeze(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ra_lower_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ra_lower_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ra_mid_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ra_mid_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ra_upper_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(16);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ra_upper_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_sub_type(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 4) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_sub_type(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_packet_ta_lower_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ta_lower_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ta_mid_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ta_mid_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ta_upper_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ta_upper_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_type(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 2) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_type(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_phy_ppdu_id(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_phy_ppdu_id(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_sw_peer_id(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sw_peer_id(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_sw_peer_id_valid(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sw_peer_id_valid(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_tsf_timestamp_15_0(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tsf_timestamp_15_0(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(18);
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
    pub const unsafe fn __bf_get_tsf_timestamp_31_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(20);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tsf_timestamp_31_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_tsf_timestamp_47_32(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(22);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tsf_timestamp_47_32(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_tsf_timestamp_63_48(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(24);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tsf_timestamp_63_48(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(24);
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
    pub const unsafe fn __bf_get_user_index_or_user_mask_5_0(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(26);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 6) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_user_index_or_user_mask_5_0(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(26);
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
}
const _: [(); 28] = [(); core::mem::size_of::<macrx_freeze_capture_channel>()];
const _: [(); 2] = [(); core::mem::align_of::<macrx_freeze_capture_channel>()];

// kernel-abi | clang sizeof=30 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct macrx_freeze_capture_channel_v3 {
    _pad_0: [u8; 30],
}
unsafe impl Sync for macrx_freeze_capture_channel_v3 {}
impl macrx_freeze_capture_channel_v3 {
    #[inline(always)]
    pub const unsafe fn __bf_get_capture_reason(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 3) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_capture_reason(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_directed(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_directed(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_freeze(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_freeze(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ra_lower_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ra_lower_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ra_mid_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ra_mid_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ra_upper_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(16);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ra_upper_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_sub_type(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 4) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_sub_type(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_packet_ta_lower_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ta_lower_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ta_mid_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ta_mid_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ta_upper_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ta_upper_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_type(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 2) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_type(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_phy_ppdu_id(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_phy_ppdu_id(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_sw_peer_id(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sw_peer_id(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_sw_peer_id_valid(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sw_peer_id_valid(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_tsf_63_48_or_user_mask_36_32(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(24);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tsf_63_48_or_user_mask_36_32(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(24);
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
    pub const unsafe fn __bf_get_tsf_timestamp_15_0(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tsf_timestamp_15_0(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(18);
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
    pub const unsafe fn __bf_get_tsf_timestamp_31_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(20);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tsf_timestamp_31_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_tsf_timestamp_47_32(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(22);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tsf_timestamp_47_32(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_user_index_or_user_mask_15_0(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(26);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_user_index_or_user_mask_15_0(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(26);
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
    pub const unsafe fn __bf_get_user_mask_31_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(28);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_user_mask_31_16(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(28);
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
const _: [(); 30] = [(); core::mem::size_of::<macrx_freeze_capture_channel_v3>()];
const _: [(); 2] = [(); core::mem::align_of::<macrx_freeze_capture_channel_v3>()];

// kernel-abi | clang sizeof=32 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct macrx_freeze_capture_channel_v5 {
    _pad_0: [u8; 32],
}
unsafe impl Sync for macrx_freeze_capture_channel_v5 {}
impl macrx_freeze_capture_channel_v5 {
    #[inline(always)]
    pub const unsafe fn __bf_get_capture_reason(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 3) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_capture_reason(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_directed(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(26);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_directed(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(26);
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
    pub const unsafe fn __bf_get_freeze(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_freeze(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ra_lower_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ra_lower_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ra_mid_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ra_mid_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ra_upper_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(16);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ra_upper_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_sub_type(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 4) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_sub_type(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_packet_ta_lower_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ta_lower_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ta_mid_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ta_mid_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_ta_upper_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_ta_upper_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_packet_type(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 2) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_packet_type(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_phy_ppdu_id(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_phy_ppdu_id(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_sw_peer_id(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sw_peer_id(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_sw_peer_id_valid(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sw_peer_id_valid(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_tsf_timestamp_15_0(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tsf_timestamp_15_0(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(18);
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
    pub const unsafe fn __bf_get_tsf_timestamp_31_16(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(20);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tsf_timestamp_31_16(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_tsf_timestamp_47_32(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(22);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tsf_timestamp_47_32(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_tsf_timestamp_63_48(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(24);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_tsf_timestamp_63_48(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(24);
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
    pub const unsafe fn __bf_get_user_index_or_user_mask_5_0(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(26);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 6) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_user_index_or_user_mask_5_0(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(26);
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
    pub const unsafe fn __bf_get_user_mask_21_6(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(28);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_user_mask_21_6(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(28);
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
    pub const unsafe fn __bf_get_user_mask_36_22(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(30);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 15) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_user_mask_36_22(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(30);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 15) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 15) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 32] = [(); core::mem::size_of::<macrx_freeze_capture_channel_v5>()];
const _: [(); 2] = [(); core::mem::align_of::<macrx_freeze_capture_channel_v5>()];

// kernel-abi | clang sizeof=600 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct mdns_config_info {
    _pad_0: [u8; 4],
    pub enable: bool, // offset=4
    _pad_1: [u8; 595],
}
unsafe impl Sync for mdns_config_info {}
const _: [(); 600] = [(); core::mem::size_of::<mdns_config_info>()];
const _: [(); 4] = [(); core::mem::align_of::<mdns_config_info>()];
const _: [(); 4] = [(); core::mem::offset_of!(mdns_config_info, enable)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct meta_rnr_channel {
    _pad_0: [u8; 4],
    pub bss_beacon_probe_count: u32, // offset=4
    pub saved_profile_count: u32, // offset=8
    _pad_1: [u8; 12],
    pub rnr_list: qdf_list_s, // offset=24
}
unsafe impl Sync for meta_rnr_channel {}
const _: [(); 48] = [(); core::mem::size_of::<meta_rnr_channel>()];
const _: [(); 8] = [(); core::mem::align_of::<meta_rnr_channel>()];
const _: [(); 4] = [(); core::mem::offset_of!(meta_rnr_channel, bss_beacon_probe_count)];
const _: [(); 8] = [(); core::mem::offset_of!(meta_rnr_channel, saved_profile_count)];
const _: [(); 24] = [(); core::mem::offset_of!(meta_rnr_channel, rnr_list)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mgmt_desc_pool_t {
    pub free_list: qdf_list_s, // offset=0
    pub pool: *mut mgmt_txrx_desc_elem_t, // offset=24
    pub desc_pool_lock: qdf_spinlock, // offset=32
}
unsafe impl Sync for mgmt_desc_pool_t {}
const _: [(); 48] = [(); core::mem::size_of::<mgmt_desc_pool_t>()];
const _: [(); 8] = [(); core::mem::align_of::<mgmt_desc_pool_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(mgmt_desc_pool_t, free_list)];
const _: [(); 24] = [(); core::mem::offset_of!(mgmt_desc_pool_t, pool)];
const _: [(); 32] = [(); core::mem::offset_of!(mgmt_desc_pool_t, desc_pool_lock)];

// kernel-abi | clang sizeof=296 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mgmt_rx_event_params {
    _pad_0: [u8; 28],
    pub status: u8, // offset=28
    _pad_1: [u8; 7],
    pub rssi: i32, // offset=36
    pub tsf_delta: u32, // offset=40
    _pad_2: [u8; 4],
    pub pdev_id: u8, // offset=48
    _pad_3: [u8; 15],
    pub pn_params: frame_pn_params, // offset=64
    _pad_4: [u8; 8],
    pub is_conn_ap: frm_conn_ap, // offset=88
    _pad_5: [u8; 110],
    pub link_removal_info: *mut mgmt_rx_mlo_link_removal_info, // offset=200
    pub num_link_removal_info: i32, // offset=208
    _pad_6: [u8; 84],
}
unsafe impl Sync for mgmt_rx_event_params {}
const _: [(); 296] = [(); core::mem::size_of::<mgmt_rx_event_params>()];
const _: [(); 8] = [(); core::mem::align_of::<mgmt_rx_event_params>()];
const _: [(); 28] = [(); core::mem::offset_of!(mgmt_rx_event_params, status)];
const _: [(); 36] = [(); core::mem::offset_of!(mgmt_rx_event_params, rssi)];
const _: [(); 40] = [(); core::mem::offset_of!(mgmt_rx_event_params, tsf_delta)];
const _: [(); 48] = [(); core::mem::offset_of!(mgmt_rx_event_params, pdev_id)];
const _: [(); 64] = [(); core::mem::offset_of!(mgmt_rx_event_params, pn_params)];
const _: [(); 88] = [(); core::mem::offset_of!(mgmt_rx_event_params, is_conn_ap)];
const _: [(); 200] = [(); core::mem::offset_of!(mgmt_rx_event_params, link_removal_info)];
const _: [(); 208] = [(); core::mem::offset_of!(mgmt_rx_event_params, num_link_removal_info)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mgmt_rx_handler {
    pub comp_id: u32, // offset=0
    _pad_0: [u8; 4],
    pub rx_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_peer, *mut sk_buff, *mut mgmt_rx_event_params, i32) -> u32>, // offset=8
    pub next: *mut mgmt_rx_handler, // offset=16
}
unsafe impl Sync for mgmt_rx_handler {}
const _: [(); 24] = [(); core::mem::size_of::<mgmt_rx_handler>()];
const _: [(); 8] = [(); core::mem::align_of::<mgmt_rx_handler>()];
const _: [(); 0] = [(); core::mem::offset_of!(mgmt_rx_handler, comp_id)];
const _: [(); 8] = [(); core::mem::offset_of!(mgmt_rx_handler, rx_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(mgmt_rx_handler, next)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct mgmt_rx_mlo_link_removal_info {
    _pad_0: [u8; 4],
}
unsafe impl Sync for mgmt_rx_mlo_link_removal_info {}
const _: [(); 4] = [(); core::mem::size_of::<mgmt_rx_mlo_link_removal_info>()];
const _: [(); 2] = [(); core::mem::align_of::<mgmt_rx_mlo_link_removal_info>()];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mgmt_txrx_desc_elem_t {
    pub entry: list_head, // offset=0
    pub tx_dwnld_cmpl_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>, // offset=16
    pub tx_ota_cmpl_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>, // offset=24
    pub nbuf: *mut sk_buff, // offset=32
    pub desc_id: u32, // offset=40
    _pad_0: [u8; 4],
    pub peer: *mut wlan_objmgr_peer, // offset=48
    pub context: *mut core::ffi::c_void, // offset=56
    pub vdev_id: u8, // offset=64
    pub in_use: bool, // offset=65
    _pad_1: [u8; 6],
}
unsafe impl Sync for mgmt_txrx_desc_elem_t {}
const _: [(); 72] = [(); core::mem::size_of::<mgmt_txrx_desc_elem_t>()];
const _: [(); 8] = [(); core::mem::align_of::<mgmt_txrx_desc_elem_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(mgmt_txrx_desc_elem_t, entry)];
const _: [(); 16] = [(); core::mem::offset_of!(mgmt_txrx_desc_elem_t, tx_dwnld_cmpl_cb)];
const _: [(); 24] = [(); core::mem::offset_of!(mgmt_txrx_desc_elem_t, tx_ota_cmpl_cb)];
const _: [(); 32] = [(); core::mem::offset_of!(mgmt_txrx_desc_elem_t, nbuf)];
const _: [(); 40] = [(); core::mem::offset_of!(mgmt_txrx_desc_elem_t, desc_id)];
const _: [(); 48] = [(); core::mem::offset_of!(mgmt_txrx_desc_elem_t, peer)];
const _: [(); 56] = [(); core::mem::offset_of!(mgmt_txrx_desc_elem_t, context)];
const _: [(); 64] = [(); core::mem::offset_of!(mgmt_txrx_desc_elem_t, vdev_id)];
const _: [(); 65] = [(); core::mem::offset_of!(mgmt_txrx_desc_elem_t, in_use)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mgmt_txrx_mgmt_frame_cb_info {
    pub frm_type: i32, // offset=0
    _pad_0: [u8; 4],
    pub mgmt_rx_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_peer, *mut sk_buff, *mut mgmt_rx_event_params, i32) -> u32>, // offset=8
}
unsafe impl Sync for mgmt_txrx_mgmt_frame_cb_info {}
const _: [(); 16] = [(); core::mem::size_of::<mgmt_txrx_mgmt_frame_cb_info>()];
const _: [(); 8] = [(); core::mem::align_of::<mgmt_txrx_mgmt_frame_cb_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mgmt_txrx_mgmt_frame_cb_info, frm_type)];
const _: [(); 8] = [(); core::mem::offset_of!(mgmt_txrx_mgmt_frame_cb_info, mgmt_rx_cb)];

// kernel-abi | clang sizeof=272 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mgmt_txrx_priv_pdev_context {
    pub pdev: *mut wlan_objmgr_pdev, // offset=0
    pub mgmt_desc_pool: mgmt_desc_pool_t, // offset=8
    pub mgmt_txrx_stats: *mut mgmt_txrx_stats_t, // offset=56
    pub wakelock_tx_cmp: qdf_wake_lock, // offset=64
    pub wakelock_tx_runtime_cmp: qdf_runtime_lock, // offset=264
}
unsafe impl Sync for mgmt_txrx_priv_pdev_context {}
const _: [(); 272] = [(); core::mem::size_of::<mgmt_txrx_priv_pdev_context>()];
const _: [(); 8] = [(); core::mem::align_of::<mgmt_txrx_priv_pdev_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(mgmt_txrx_priv_pdev_context, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(mgmt_txrx_priv_pdev_context, mgmt_desc_pool)];
const _: [(); 56] = [(); core::mem::offset_of!(mgmt_txrx_priv_pdev_context, mgmt_txrx_stats)];
const _: [(); 64] = [(); core::mem::offset_of!(mgmt_txrx_priv_pdev_context, wakelock_tx_cmp)];
const _: [(); 264] = [(); core::mem::offset_of!(mgmt_txrx_priv_pdev_context, wakelock_tx_runtime_cmp)];

// kernel-abi | clang sizeof=1112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mgmt_txrx_priv_psoc_context {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub mgmt_rx_comp_cb: [*mut mgmt_rx_handler; 136], // offset=8
    pub mgmt_txrx_psoc_ctx_lock: qdf_spinlock, // offset=1096
}
unsafe impl Sync for mgmt_txrx_priv_psoc_context {}
const _: [(); 1112] = [(); core::mem::size_of::<mgmt_txrx_priv_psoc_context>()];
const _: [(); 8] = [(); core::mem::align_of::<mgmt_txrx_priv_psoc_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(mgmt_txrx_priv_psoc_context, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(mgmt_txrx_priv_psoc_context, mgmt_rx_comp_cb)];
const _: [(); 1096] = [(); core::mem::offset_of!(mgmt_txrx_priv_psoc_context, mgmt_txrx_psoc_ctx_lock)];

// kernel-abi | clang sizeof=288 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mgmt_txrx_stats_t {
    _pad_0: [u8; 288],
}
unsafe impl Sync for mgmt_txrx_stats_t {}
const _: [(); 288] = [(); core::mem::size_of::<mgmt_txrx_stats_t>()];
const _: [(); 8] = [(); core::mem::align_of::<mgmt_txrx_stats_t>()];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ml_info {
    _pad_0: [u8; 7],
    pub self_link_id: u8, // offset=7
    _pad_1: [u8; 152],
}
unsafe impl Sync for ml_info {}
const _: [(); 160] = [(); core::mem::size_of::<ml_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ml_info>()];
const _: [(); 7] = [(); core::mem::offset_of!(ml_info, self_link_id)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ml_link_disallow_mode_bitmap {
    pub disallowed_mode: u32, // offset=0
    pub ieee_link_id: [u8; 4], // offset=4
}
unsafe impl Sync for ml_link_disallow_mode_bitmap {}
impl ml_link_disallow_mode_bitmap {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_ieee_link_id_comb(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(4) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_ieee_link_id_comb(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_ieee_link_id_comb(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut u32, __val);
    }
}
const _: [(); 8] = [(); core::mem::size_of::<ml_link_disallow_mode_bitmap>()];
const _: [(); 4] = [(); core::mem::align_of::<ml_link_disallow_mode_bitmap>()];
const _: [(); 0] = [(); core::mem::offset_of!(ml_link_disallow_mode_bitmap, disallowed_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(ml_link_disallow_mode_bitmap, ieee_link_id)];

// kernel-abi | clang sizeof=12 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ml_link_force_cmd {
    _pad_0: [u8; 6],
    pub ieee_link_id_bitmap: u16, // offset=6
    _pad_1: [u8; 4],
}
unsafe impl Sync for ml_link_force_cmd {}
const _: [(); 12] = [(); core::mem::size_of::<ml_link_force_cmd>()];
const _: [(); 2] = [(); core::mem::align_of::<ml_link_force_cmd>()];
const _: [(); 6] = [(); core::mem::offset_of!(ml_link_force_cmd, ieee_link_id_bitmap)];

// kernel-abi | clang sizeof=18 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ml_link_force_state {
    pub force_active_bitmap: u16, // offset=0
    pub force_inactive_bitmap: u16, // offset=2
    pub force_active_num: u8, // offset=4
    _pad_0: [u8; 1],
    pub force_active_num_bitmap: u16, // offset=6
    pub force_inactive_num: u8, // offset=8
    _pad_1: [u8; 1],
    pub force_inactive_num_bitmap: u16, // offset=10
    pub curr_dynamic_inactive_bitmap: u16, // offset=12
    pub curr_active_bitmap: u16, // offset=14
    pub curr_inactive_bitmap: u16, // offset=16
}
unsafe impl Sync for ml_link_force_state {}
const _: [(); 18] = [(); core::mem::size_of::<ml_link_force_state>()];
const _: [(); 2] = [(); core::mem::align_of::<ml_link_force_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(ml_link_force_state, force_active_bitmap)];
const _: [(); 2] = [(); core::mem::offset_of!(ml_link_force_state, force_inactive_bitmap)];
const _: [(); 4] = [(); core::mem::offset_of!(ml_link_force_state, force_active_num)];
const _: [(); 6] = [(); core::mem::offset_of!(ml_link_force_state, force_active_num_bitmap)];
const _: [(); 8] = [(); core::mem::offset_of!(ml_link_force_state, force_inactive_num)];
const _: [(); 10] = [(); core::mem::offset_of!(ml_link_force_state, force_inactive_num_bitmap)];
const _: [(); 12] = [(); core::mem::offset_of!(ml_link_force_state, curr_dynamic_inactive_bitmap)];
const _: [(); 14] = [(); core::mem::offset_of!(ml_link_force_state, curr_active_bitmap)];
const _: [(); 16] = [(); core::mem::offset_of!(ml_link_force_state, curr_inactive_bitmap)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct ml_link_info {
    _pad_0: [u8; 8],
}
unsafe impl Sync for ml_link_info {}
const _: [(); 8] = [(); core::mem::size_of::<ml_link_info>()];
const _: [(); 4] = [(); core::mem::align_of::<ml_link_info>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ml_link_state_cmd_info {
    pub request_cookie: *mut core::ffi::c_void, // offset=0
    pub ml_link_state_resp_cb: Option<unsafe extern "C" fn(*mut ml_link_state_info_event, *mut core::ffi::c_void)>, // offset=8
    pub ml_link_state_req_context: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for ml_link_state_cmd_info {}
const _: [(); 24] = [(); core::mem::size_of::<ml_link_state_cmd_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ml_link_state_cmd_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ml_link_state_cmd_info, request_cookie)];
const _: [(); 8] = [(); core::mem::offset_of!(ml_link_state_cmd_info, ml_link_state_resp_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(ml_link_state_cmd_info, ml_link_state_req_context)];

// kernel-abi | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ml_link_state_info_event {
    pub status: u32, // offset=0
    _pad_0: [u8; 30],
    pub vdev_id: u8, // offset=34
    _pad_1: [u8; 9],
}
unsafe impl Sync for ml_link_state_info_event {}
const _: [(); 44] = [(); core::mem::size_of::<ml_link_state_info_event>()];
const _: [(); 4] = [(); core::mem::align_of::<ml_link_state_info_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(ml_link_state_info_event, status)];
const _: [(); 34] = [(); core::mem::offset_of!(ml_link_state_info_event, vdev_id)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ml_nlink_change_event {
    pub evt: __anon_rec_25e8a465b986, // offset=0
}
unsafe impl Sync for ml_nlink_change_event {}
const _: [(); 24] = [(); core::mem::size_of::<ml_nlink_change_event>()];
const _: [(); 4] = [(); core::mem::align_of::<ml_nlink_change_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(ml_nlink_change_event, evt)];

// kernel-abi | clang sizeof=95 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ml_pa_info {
    pub mld_mac_addr: qdf_mac_addr, // offset=0
    pub num_links: u8, // offset=6
    pub link_info: [ml_pa_partner_link_info; 2], // offset=7
}
unsafe impl Sync for ml_pa_info {}
const _: [(); 95] = [(); core::mem::size_of::<ml_pa_info>()];
const _: [(); 1] = [(); core::mem::align_of::<ml_pa_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ml_pa_info, mld_mac_addr)];
const _: [(); 6] = [(); core::mem::offset_of!(ml_pa_info, num_links)];
const _: [(); 7] = [(); core::mem::offset_of!(ml_pa_info, link_info)];

// kernel-abi | clang sizeof=44 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ml_pa_partner_link_info {
    pub link_id: u8, // offset=0
    _pad_0: [u8; 1],
    pub edca: edca_ie, // offset=2
    _pad_1: [u8; 6],
    pub muedca: muedca_ie, // offset=28
}
unsafe impl Sync for ml_pa_partner_link_info {}
impl ml_pa_partner_link_info {
    #[inline(always)]
    pub const unsafe fn __bf_get_edca_ie_present(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_edca_ie_present(this: *mut Self, __val: u8) {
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
    pub const unsafe fn __bf_get_muedca_ie_present(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_muedca_ie_present(this: *mut Self, __val: u8) {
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
    pub const unsafe fn __fld_ptr_ven_wme_ie_bytes(this: *mut Self) -> *mut [u8; 26] {
        (this as *mut u8).add(2) as *mut [u8; 26]
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_ven_wme_ie_bytes(this: *const Self) -> [u8; 26] {
        core::ptr::read_unaligned((this as *const u8).add(2) as *const [u8; 26])
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_ven_wme_ie_bytes(this: *mut Self, __val: [u8; 26]) {
        core::ptr::write_unaligned((this as *mut u8).add(2) as *mut [u8; 26], __val);
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_ven_wme_ie_present(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_ven_wme_ie_present(this: *mut Self, __val: u8) {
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
const _: [(); 44] = [(); core::mem::size_of::<ml_pa_partner_link_info>()];
const _: [(); 1] = [(); core::mem::align_of::<ml_pa_partner_link_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ml_pa_partner_link_info, link_id)];
const _: [(); 2] = [(); core::mem::offset_of!(ml_pa_partner_link_info, edca)];
const _: [(); 28] = [(); core::mem::offset_of!(ml_pa_partner_link_info, muedca)];

// kernel-abi | clang sizeof=28 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ml_rv_info {
    pub mld_mac_addr: qdf_mac_addr, // offset=0
    pub num_links: u8, // offset=6
    _pad_0: [u8; 1],
    pub link_info: [ml_rv_partner_link_info; 2], // offset=8
}
unsafe impl Sync for ml_rv_info {}
const _: [(); 28] = [(); core::mem::size_of::<ml_rv_info>()];
const _: [(); 2] = [(); core::mem::align_of::<ml_rv_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ml_rv_info, mld_mac_addr)];
const _: [(); 6] = [(); core::mem::offset_of!(ml_rv_info, num_links)];
const _: [(); 8] = [(); core::mem::offset_of!(ml_rv_info, link_info)];

// kernel-abi | clang sizeof=10 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ml_rv_partner_link_info {
    pub link_id: u8, // offset=0
    pub link_mac_addr: qdf_mac_addr, // offset=1
    pub is_ap_removal_timer_p: u8, // offset=7
    pub ap_removal_timer: u16, // offset=8
}
unsafe impl Sync for ml_rv_partner_link_info {}
const _: [(); 10] = [(); core::mem::size_of::<ml_rv_partner_link_info>()];
const _: [(); 2] = [(); core::mem::align_of::<ml_rv_partner_link_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ml_rv_partner_link_info, link_id)];
const _: [(); 1] = [(); core::mem::offset_of!(ml_rv_partner_link_info, link_mac_addr)];
const _: [(); 7] = [(); core::mem::offset_of!(ml_rv_partner_link_info, is_ap_removal_timer_p)];
const _: [(); 8] = [(); core::mem::offset_of!(ml_rv_partner_link_info, ap_removal_timer)];

// kernel-abi | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ml_setup_link_param {
    pub vdev_id: u32, // offset=0
    pub link_id: u32, // offset=4
    pub channel: wmi_channel, // offset=8
    _pad_0: [u8; 4],
    pub link_addr: qdf_mac_addr, // offset=40
    pub self_link_addr: qdf_mac_addr, // offset=46
}
unsafe impl Sync for ml_setup_link_param {}
const _: [(); 52] = [(); core::mem::size_of::<ml_setup_link_param>()];
const _: [(); 4] = [(); core::mem::align_of::<ml_setup_link_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(ml_setup_link_param, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(ml_setup_link_param, link_id)];
const _: [(); 8] = [(); core::mem::offset_of!(ml_setup_link_param, channel)];
const _: [(); 40] = [(); core::mem::offset_of!(ml_setup_link_param, link_addr)];
const _: [(); 46] = [(); core::mem::offset_of!(ml_setup_link_param, self_link_addr)];

// kernel-abi | clang sizeof=24992 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlme_legacy_priv {
    _pad_0: [u8; 24752],
    pub disconnect_runtime_lock: qdf_runtime_lock, // offset=24752
    _pad_1: [u8; 232],
}
unsafe impl Sync for mlme_legacy_priv {}
const _: [(); 24992] = [(); core::mem::size_of::<mlme_legacy_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<mlme_legacy_priv>()];
const _: [(); 24752] = [(); core::mem::offset_of!(mlme_legacy_priv, disconnect_runtime_lock)];

// module-local | clang sizeof=64 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_all_link_rssi {
    pub psoc_tqm_parms: [mlpeer_data; 5], // offset=0
    pub num_psocs: u8, // offset=60
    pub current_psoc_id: u8, // offset=61
    _pad_0: [u8; 2],
}
unsafe impl Sync for mlo_all_link_rssi {}
const _: [(); 64] = [(); core::mem::size_of::<mlo_all_link_rssi>()];
const _: [(); 4] = [(); core::mem::align_of::<mlo_all_link_rssi>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_all_link_rssi, psoc_tqm_parms)];
const _: [(); 60] = [(); core::mem::offset_of!(mlo_all_link_rssi, num_psocs)];
const _: [(); 61] = [(); core::mem::offset_of!(mlo_all_link_rssi, current_psoc_id)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_link_bss_params {
    pub link_id: i8, // offset=0
    pub ap_mld_mac: [i8; 6], // offset=1
    _pad_0: [u8; 1],
    pub chan: *mut wlan_channel, // offset=8
}
unsafe impl Sync for mlo_link_bss_params {}
const _: [(); 16] = [(); core::mem::size_of::<mlo_link_bss_params>()];
const _: [(); 8] = [(); core::mem::align_of::<mlo_link_bss_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_link_bss_params, link_id)];
const _: [(); 1] = [(); core::mem::offset_of!(mlo_link_bss_params, ap_mld_mac)];
const _: [(); 8] = [(); core::mem::offset_of!(mlo_link_bss_params, chan)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_link_disable_request_evt_params {
    pub mld_addr: qdf_mac_addr, // offset=0
    _pad_0: [u8; 2],
    pub link_id_bitmap: u32, // offset=8
}
unsafe impl Sync for mlo_link_disable_request_evt_params {}
const _: [(); 12] = [(); core::mem::size_of::<mlo_link_disable_request_evt_params>()];
const _: [(); 4] = [(); core::mem::align_of::<mlo_link_disable_request_evt_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_link_disable_request_evt_params, mld_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(mlo_link_disable_request_evt_params, link_id_bitmap)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_link_info {
    pub link_addr: qdf_mac_addr, // offset=0
    pub link_id: u8, // offset=6
    pub bpcc: u8, // offset=7
    pub is_bridge: bool, // offset=8
    _pad_0: [u8; 1],
    pub chan_freq: u16, // offset=10
    pub vdev_id: u8, // offset=12
    _pad_1: [u8; 3],
    pub link_status_flags: u64, // offset=16
    pub ap_link_addr: qdf_mac_addr, // offset=24
    _pad_2: [u8; 2],
    pub link_chan_info: *mut wlan_channel, // offset=32
    pub is_link_active: bool, // offset=40
    _pad_3: [u8; 3],
    pub link_status_code: u32, // offset=44
}
unsafe impl Sync for mlo_link_info {}
const _: [(); 48] = [(); core::mem::size_of::<mlo_link_info>()];
const _: [(); 8] = [(); core::mem::align_of::<mlo_link_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_link_info, link_addr)];
const _: [(); 6] = [(); core::mem::offset_of!(mlo_link_info, link_id)];
const _: [(); 7] = [(); core::mem::offset_of!(mlo_link_info, bpcc)];
const _: [(); 8] = [(); core::mem::offset_of!(mlo_link_info, is_bridge)];
const _: [(); 10] = [(); core::mem::offset_of!(mlo_link_info, chan_freq)];
const _: [(); 12] = [(); core::mem::offset_of!(mlo_link_info, vdev_id)];
const _: [(); 16] = [(); core::mem::offset_of!(mlo_link_info, link_status_flags)];
const _: [(); 24] = [(); core::mem::offset_of!(mlo_link_info, ap_link_addr)];
const _: [(); 32] = [(); core::mem::offset_of!(mlo_link_info, link_chan_info)];
const _: [(); 40] = [(); core::mem::offset_of!(mlo_link_info, is_link_active)];
const _: [(); 44] = [(); core::mem::offset_of!(mlo_link_info, link_status_code)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mlo_link_removal_cmd_params {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mlo_link_removal_cmd_params {}
const _: [(); 24] = [(); core::mem::size_of::<mlo_link_removal_cmd_params>()];
const _: [(); 8] = [(); core::mem::align_of::<mlo_link_removal_cmd_params>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_link_removal_evt_params {
    _pad_0: [u8; 8],
    pub tbtt_info: mlo_link_removal_tbtt_info, // offset=8
}
unsafe impl Sync for mlo_link_removal_evt_params {}
const _: [(); 32] = [(); core::mem::size_of::<mlo_link_removal_evt_params>()];
const _: [(); 8] = [(); core::mem::align_of::<mlo_link_removal_evt_params>()];
const _: [(); 8] = [(); core::mem::offset_of!(mlo_link_removal_evt_params, tbtt_info)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mlo_link_removal_tbtt_info {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mlo_link_removal_tbtt_info {}
const _: [(); 24] = [(); core::mem::size_of::<mlo_link_removal_tbtt_info>()];
const _: [(); 8] = [(); core::mem::align_of::<mlo_link_removal_tbtt_info>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_link_set_active_ctx {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub set_mlo_link_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, *mut mlo_link_set_active_resp)>, // offset=8
    pub validate_set_mlo_link_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mlo_link_set_active_param) -> u32>, // offset=16
    pub cb_arg: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for mlo_link_set_active_ctx {}
const _: [(); 32] = [(); core::mem::size_of::<mlo_link_set_active_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<mlo_link_set_active_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_link_set_active_ctx, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(mlo_link_set_active_ctx, set_mlo_link_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(mlo_link_set_active_ctx, validate_set_mlo_link_cb)];
const _: [(); 24] = [(); core::mem::offset_of!(mlo_link_set_active_ctx, cb_arg)];

// kernel-abi | clang sizeof=124 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_link_set_active_param {
    pub force_mode: u32, // offset=0
    _pad_0: [u8; 72],
    pub force_cmd: ml_link_force_cmd, // offset=76
    pub num_disallow_mode_comb: u32, // offset=88
    pub disallow_mode_link_bmap: [ml_link_disallow_mode_bitmap; 4], // offset=92
}
unsafe impl Sync for mlo_link_set_active_param {}
const _: [(); 124] = [(); core::mem::size_of::<mlo_link_set_active_param>()];
const _: [(); 4] = [(); core::mem::align_of::<mlo_link_set_active_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_link_set_active_param, force_mode)];
const _: [(); 76] = [(); core::mem::offset_of!(mlo_link_set_active_param, force_cmd)];
const _: [(); 88] = [(); core::mem::offset_of!(mlo_link_set_active_param, num_disallow_mode_comb)];
const _: [(); 92] = [(); core::mem::offset_of!(mlo_link_set_active_param, disallow_mode_link_bmap)];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_link_set_active_req {
    pub ctx: mlo_link_set_active_ctx, // offset=0
    pub param: mlo_link_set_active_param, // offset=32
    _pad_0: [u8; 4],
}
unsafe impl Sync for mlo_link_set_active_req {}
const _: [(); 160] = [(); core::mem::size_of::<mlo_link_set_active_req>()];
const _: [(); 8] = [(); core::mem::align_of::<mlo_link_set_active_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_link_set_active_req, ctx)];
const _: [(); 32] = [(); core::mem::offset_of!(mlo_link_set_active_req, param)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_link_set_active_resp {
    pub status: u32, // offset=0
    pub evt_handled: bool, // offset=4
    _pad_0: [u8; 51],
}
unsafe impl Sync for mlo_link_set_active_resp {}
const _: [(); 56] = [(); core::mem::size_of::<mlo_link_set_active_resp>()];
const _: [(); 4] = [(); core::mem::align_of::<mlo_link_set_active_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_link_set_active_resp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(mlo_link_set_active_resp, evt_handled)];

// kernel-abi | clang sizeof=7 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_link_state_cmd_params {
    pub vdev_id: u8, // offset=0
    pub mld_mac: [u8; 6], // offset=1
}
unsafe impl Sync for mlo_link_state_cmd_params {}
const _: [(); 7] = [(); core::mem::size_of::<mlo_link_state_cmd_params>()];
const _: [(); 1] = [(); core::mem::align_of::<mlo_link_state_cmd_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_link_state_cmd_params, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(mlo_link_state_cmd_params, mld_mac)];

// kernel-abi | clang sizeof=376 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_link_switch_context {
    pub links_info: [mlo_link_info; 3], // offset=0
    pub last_req: wlan_mlo_link_switch_req, // offset=144
    _pad_0: [u8; 176],
    pub link_rej_req: wlan_mlo_link_reject_req, // offset=360
}
unsafe impl Sync for mlo_link_switch_context {}
const _: [(); 376] = [(); core::mem::size_of::<mlo_link_switch_context>()];
const _: [(); 8] = [(); core::mem::align_of::<mlo_link_switch_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_link_switch_context, links_info)];
const _: [(); 144] = [(); core::mem::offset_of!(mlo_link_switch_context, last_req)];
const _: [(); 360] = [(); core::mem::offset_of!(mlo_link_switch_context, link_rej_req)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_link_switch_params {
    pub mld_addr: qdf_mac_addr, // offset=0
    _pad_0: [u8; 2],
    pub active_link_bitmap: u32, // offset=8
    _pad_1: [u8; 12],
}
unsafe impl Sync for mlo_link_switch_params {}
const _: [(); 24] = [(); core::mem::size_of::<mlo_link_switch_params>()];
const _: [(); 4] = [(); core::mem::align_of::<mlo_link_switch_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_link_switch_params, mld_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(mlo_link_switch_params, active_link_bitmap)];

// kernel-abi | clang sizeof=124 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_link_switch_state_info {
    pub num_params: u8, // offset=0
    _pad_0: [u8; 3],
    pub link_switch_param: [mlo_link_switch_params; 5], // offset=4
}
unsafe impl Sync for mlo_link_switch_state_info {}
const _: [(); 124] = [(); core::mem::size_of::<mlo_link_switch_state_info>()];
const _: [(); 4] = [(); core::mem::align_of::<mlo_link_switch_state_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_link_switch_state_info, num_params)];
const _: [(); 4] = [(); core::mem::offset_of!(mlo_link_switch_state_info, link_switch_param)];

// kernel-abi | clang sizeof=1192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_mgr_context {
    _pad_0: [u8; 120],
    pub ml_dev_list: qdf_list_s, // offset=120
    pub mlo_peer_id_bmap: [u64; 16], // offset=144
    pub max_mlo_peer_id: u16, // offset=272
    pub last_mlo_peer_id: u16, // offset=274
    pub tsf_sync_enabled: bool, // offset=276
    _pad_1: [u8; 3],
    pub mlme_ops: *mut mlo_mlme_ext_ops, // offset=280
    pub osif_ops: *mut mlo_osif_ext_ops, // offset=288
    _pad_2: [u8; 8],
    pub mlo_is_force_primary_umac: bool, // offset=304
    pub mlo_forced_primary_umac_id: u8, // offset=305
    pub force_non_assoc_prim_umac: bool, // offset=306
    _pad_3: [u8; 5],
    pub lswitch_notifier: [wlan_mlo_link_switch_notifier; 54], // offset=312
    _pad_4: [u8; 16],
}
unsafe impl Sync for mlo_mgr_context {}
const _: [(); 1192] = [(); core::mem::size_of::<mlo_mgr_context>()];
const _: [(); 8] = [(); core::mem::align_of::<mlo_mgr_context>()];
const _: [(); 120] = [(); core::mem::offset_of!(mlo_mgr_context, ml_dev_list)];
const _: [(); 144] = [(); core::mem::offset_of!(mlo_mgr_context, mlo_peer_id_bmap)];
const _: [(); 272] = [(); core::mem::offset_of!(mlo_mgr_context, max_mlo_peer_id)];
const _: [(); 274] = [(); core::mem::offset_of!(mlo_mgr_context, last_mlo_peer_id)];
const _: [(); 276] = [(); core::mem::offset_of!(mlo_mgr_context, tsf_sync_enabled)];
const _: [(); 280] = [(); core::mem::offset_of!(mlo_mgr_context, mlme_ops)];
const _: [(); 288] = [(); core::mem::offset_of!(mlo_mgr_context, osif_ops)];
const _: [(); 304] = [(); core::mem::offset_of!(mlo_mgr_context, mlo_is_force_primary_umac)];
const _: [(); 305] = [(); core::mem::offset_of!(mlo_mgr_context, mlo_forced_primary_umac_id)];
const _: [(); 306] = [(); core::mem::offset_of!(mlo_mgr_context, force_non_assoc_prim_umac)];
const _: [(); 312] = [(); core::mem::offset_of!(mlo_mgr_context, lswitch_notifier)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_mlme_ext_ops {
    pub mlo_mlme_ext_validate_conn_req: Option<unsafe extern "C" fn(*mut vdev_mlme_obj, *mut core::ffi::c_void) -> u32>, // offset=0
    pub mlo_mlme_ext_create_link_vdev: Option<unsafe extern "C" fn(*mut vdev_mlme_obj, *mut core::ffi::c_void) -> u32>, // offset=8
    pub mlo_mlme_ext_peer_create: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_mlo_peer_context, *mut qdf_mac_addr, *mut sk_buff) -> u32>, // offset=16
    pub mlo_mlme_ext_bridge_peer_create: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_mlo_peer_context, *mut qdf_mac_addr, *mut sk_buff) -> u32>, // offset=24
    pub mlo_mlme_ext_peer_assoc: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer)>, // offset=32
    pub mlo_mlme_ext_peer_assoc_fail: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer)>, // offset=40
    pub mlo_mlme_ext_peer_delete: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer)>, // offset=48
    pub mlo_mlme_ext_assoc_resp: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer)>, // offset=56
    pub mlo_mlme_get_link_assoc_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, u8) -> *mut sk_buff>, // offset=64
    pub mlo_mlme_ext_deauth: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, u8)>, // offset=72
    pub mlo_mlme_ext_clone_security_param: Option<unsafe extern "C" fn(*mut vdev_mlme_obj, *mut wlan_cm_connect_req) -> u32>, // offset=80
    pub mlo_mlme_ext_handle_sta_csa_param: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut csa_offload_params)>, // offset=88
    pub mlo_mlme_ext_sta_op_class: Option<unsafe extern "C" fn(*mut vdev_mlme_obj, *mut u8) -> u32>, // offset=96
    pub mlo_mlme_ext_peer_reassoc: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_mlo_peer_context, *mut qdf_mac_addr, *mut sk_buff) -> u32>, // offset=104
    pub mlo_mlme_ext_teardown_tdls: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8) -> u32>, // offset=112
}
unsafe impl Sync for mlo_mlme_ext_ops {}
const _: [(); 120] = [(); core::mem::size_of::<mlo_mlme_ext_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<mlo_mlme_ext_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_validate_conn_req)];
const _: [(); 8] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_create_link_vdev)];
const _: [(); 16] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_peer_create)];
const _: [(); 24] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_bridge_peer_create)];
const _: [(); 32] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_peer_assoc)];
const _: [(); 40] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_peer_assoc_fail)];
const _: [(); 48] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_peer_delete)];
const _: [(); 56] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_assoc_resp)];
const _: [(); 64] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_get_link_assoc_req)];
const _: [(); 72] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_deauth)];
const _: [(); 80] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_clone_security_param)];
const _: [(); 88] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_handle_sta_csa_param)];
const _: [(); 96] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_sta_op_class)];
const _: [(); 104] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_peer_reassoc)];
const _: [(); 112] = [(); core::mem::offset_of!(mlo_mlme_ext_ops, mlo_mlme_ext_teardown_tdls)];

// kernel-abi | clang sizeof=6 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_nstr_info {
    pub link_id: u8, // offset=0
    pub nstr_lp_present: bool, // offset=1
    pub nstr_bmp_size: u8, // offset=2
    _pad_0: [u8; 1],
    pub nstr_lp_bitmap: u16, // offset=4
}
unsafe impl Sync for mlo_nstr_info {}
const _: [(); 6] = [(); core::mem::size_of::<mlo_nstr_info>()];
const _: [(); 2] = [(); core::mem::align_of::<mlo_nstr_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_nstr_info, link_id)];
const _: [(); 1] = [(); core::mem::offset_of!(mlo_nstr_info, nstr_lp_present)];
const _: [(); 2] = [(); core::mem::offset_of!(mlo_nstr_info, nstr_bmp_size)];
const _: [(); 4] = [(); core::mem::offset_of!(mlo_nstr_info, nstr_lp_bitmap)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_osif_ext_ops {
    pub mlo_mgr_osif_update_bss_info: Option<unsafe extern "C" fn(*mut qdf_mac_addr, *mut qdf_mac_addr, i32) -> u32>, // offset=0
    pub mlo_mgr_osif_update_mac_addr: Option<unsafe extern "C" fn(i32, i32, u8) -> u32>, // offset=8
    pub mlo_roam_osif_update_mac_addr: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut qdf_mac_addr, *mut qdf_mac_addr) -> u32>, // offset=16
    pub mlo_mgr_osif_link_rej_update_mac_addr: Option<unsafe extern "C" fn(u8, u8, u8) -> u32>, // offset=24
    pub mlo_mgr_osif_link_switch_notification: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u8, bool) -> u32>, // offset=32
}
unsafe impl Sync for mlo_osif_ext_ops {}
const _: [(); 40] = [(); core::mem::size_of::<mlo_osif_ext_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<mlo_osif_ext_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_osif_ext_ops, mlo_mgr_osif_update_bss_info)];
const _: [(); 8] = [(); core::mem::offset_of!(mlo_osif_ext_ops, mlo_mgr_osif_update_mac_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(mlo_osif_ext_ops, mlo_roam_osif_update_mac_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(mlo_osif_ext_ops, mlo_mgr_osif_link_rej_update_mac_addr)];
const _: [(); 32] = [(); core::mem::offset_of!(mlo_osif_ext_ops, mlo_mgr_osif_link_switch_notification)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_partner_info {
    pub num_partner_links: u8, // offset=0
    _pad_0: [u8; 7],
    pub partner_link_info: [mlo_link_info; 3], // offset=8
    pub t2lm_enable_val: u32, // offset=152
    pub nstr_info: [mlo_nstr_info; 2], // offset=156
    pub num_nstr_info_links: u8, // offset=168
    _pad_1: [u8; 7],
}
unsafe impl Sync for mlo_partner_info {}
const _: [(); 176] = [(); core::mem::size_of::<mlo_partner_info>()];
const _: [(); 8] = [(); core::mem::align_of::<mlo_partner_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_partner_info, num_partner_links)];
const _: [(); 8] = [(); core::mem::offset_of!(mlo_partner_info, partner_link_info)];
const _: [(); 152] = [(); core::mem::offset_of!(mlo_partner_info, t2lm_enable_val)];
const _: [(); 156] = [(); core::mem::offset_of!(mlo_partner_info, nstr_info)];
const _: [(); 168] = [(); core::mem::offset_of!(mlo_partner_info, num_nstr_info_links)];

// kernel-abi | clang sizeof=6 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_probereq_info {
    _pad_0: [u8; 1],
    pub num_links: u8, // offset=1
    pub link_id: [u8; 2], // offset=2
    _pad_1: [u8; 2],
}
unsafe impl Sync for mlo_probereq_info {}
const _: [(); 6] = [(); core::mem::size_of::<mlo_probereq_info>()];
const _: [(); 1] = [(); core::mem::align_of::<mlo_probereq_info>()];
const _: [(); 1] = [(); core::mem::offset_of!(mlo_probereq_info, num_links)];
const _: [(); 2] = [(); core::mem::offset_of!(mlo_probereq_info, link_id)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_sta_csa_params {
    pub csa_param: csa_offload_params, // offset=0
    pub link_id: u8, // offset=36
    pub mlo_csa_synced: bool, // offset=37
    pub csa_offload_event_recvd: bool, // offset=38
    pub valid_csa_param: bool, // offset=39
}
unsafe impl Sync for mlo_sta_csa_params {}
const _: [(); 40] = [(); core::mem::size_of::<mlo_sta_csa_params>()];
const _: [(); 4] = [(); core::mem::align_of::<mlo_sta_csa_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_sta_csa_params, csa_param)];
const _: [(); 36] = [(); core::mem::offset_of!(mlo_sta_csa_params, link_id)];
const _: [(); 37] = [(); core::mem::offset_of!(mlo_sta_csa_params, mlo_csa_synced)];
const _: [(); 38] = [(); core::mem::offset_of!(mlo_sta_csa_params, csa_offload_event_recvd)];
const _: [(); 39] = [(); core::mem::offset_of!(mlo_sta_csa_params, valid_csa_param)];

// kernel-abi | clang sizeof=3 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_sta_quiet_status {
    pub link_id: u8, // offset=0
    pub quiet_status: bool, // offset=1
    pub valid_status: bool, // offset=2
}
unsafe impl Sync for mlo_sta_quiet_status {}
const _: [(); 3] = [(); core::mem::size_of::<mlo_sta_quiet_status>()];
const _: [(); 1] = [(); core::mem::align_of::<mlo_sta_quiet_status>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_sta_quiet_status, link_id)];
const _: [(); 1] = [(); core::mem::offset_of!(mlo_sta_quiet_status, quiet_status)];
const _: [(); 2] = [(); core::mem::offset_of!(mlo_sta_quiet_status, valid_status)];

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

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_tgt_link_info {
    pub vdev_id: u8, // offset=0
    pub hw_mld_link_id: u8, // offset=1
    _pad_0: [u8; 6],
    pub logical_link_index: u32, // offset=8
}
unsafe impl Sync for mlo_tgt_link_info {}
impl mlo_tgt_link_info {
    #[inline(always)]
    pub const unsafe fn __bf_get_emlsr_support(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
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
    pub const unsafe fn __bf_set_emlsr_support(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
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
    pub const unsafe fn __bf_get_ieee_link_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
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
    pub const unsafe fn __bf_set_ieee_link_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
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
    pub const unsafe fn __bf_get_mlo_assoc_link(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_mlo_assoc_link(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_mlo_bridge_peer(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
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
    pub const unsafe fn __bf_set_mlo_bridge_peer(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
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
    pub const unsafe fn __bf_get_mlo_enabled(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_mlo_enabled(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_mlo_logical_link_index_valid(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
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
    pub const unsafe fn __bf_set_mlo_logical_link_index_valid(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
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
    pub const unsafe fn __bf_get_mlo_primary_umac(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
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
    pub const unsafe fn __bf_set_mlo_primary_umac(this: *mut Self, __val: u32) {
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
const _: [(); 12] = [(); core::mem::size_of::<mlo_tgt_link_info>()];
const _: [(); 4] = [(); core::mem::align_of::<mlo_tgt_link_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_tgt_link_info, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(mlo_tgt_link_info, hw_mld_link_id)];
const _: [(); 8] = [(); core::mem::offset_of!(mlo_tgt_link_info, logical_link_index)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_tgt_partner_info {
    pub num_partner_links: u8, // offset=0
    _pad_0: [u8; 3],
    pub link_info: [mlo_tgt_link_info; 2], // offset=4
}
unsafe impl Sync for mlo_tgt_partner_info {}
const _: [(); 28] = [(); core::mem::size_of::<mlo_tgt_partner_info>()];
const _: [(); 4] = [(); core::mem::align_of::<mlo_tgt_partner_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_tgt_partner_info, num_partner_links)];
const _: [(); 4] = [(); core::mem::offset_of!(mlo_tgt_partner_info, link_info)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_vdev_host_tid_to_link_map_resp {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub status: u32, // offset=4
    pub mapping_switch_tsf: u32, // offset=8
}
unsafe impl Sync for mlo_vdev_host_tid_to_link_map_resp {}
const _: [(); 12] = [(); core::mem::size_of::<mlo_vdev_host_tid_to_link_map_resp>()];
const _: [(); 4] = [(); core::mem::align_of::<mlo_vdev_host_tid_to_link_map_resp>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_vdev_host_tid_to_link_map_resp, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(mlo_vdev_host_tid_to_link_map_resp, status)];
const _: [(); 8] = [(); core::mem::offset_of!(mlo_vdev_host_tid_to_link_map_resp, mapping_switch_tsf)];

// kernel-abi | clang sizeof=7 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_vdev_link_mac_info {
    pub vdev_id: u8, // offset=0
    pub link_mac_addr: qdf_mac_addr, // offset=1
}
unsafe impl Sync for mlo_vdev_link_mac_info {}
const _: [(); 7] = [(); core::mem::size_of::<mlo_vdev_link_mac_info>()];
const _: [(); 1] = [(); core::mem::align_of::<mlo_vdev_link_mac_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_vdev_link_mac_info, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(mlo_vdev_link_mac_info, link_mac_addr)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlo_vdev_pause {
    pub vdev_id: u16, // offset=0
    _pad_0: [u8; 2],
    pub vdev_pause_duration: u32, // offset=4
}
unsafe impl Sync for mlo_vdev_pause {}
const _: [(); 8] = [(); core::mem::size_of::<mlo_vdev_pause>()];
const _: [(); 4] = [(); core::mem::align_of::<mlo_vdev_pause>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlo_vdev_pause, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(mlo_vdev_pause, vdev_pause_duration)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct mlo_wsi_link_stats {
    _pad_0: [u8; 12],
}
unsafe impl Sync for mlo_wsi_link_stats {}
const _: [(); 12] = [(); core::mem::size_of::<mlo_wsi_link_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<mlo_wsi_link_stats>()];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mlpeer_auth_params {
    _pad_0: [u8; 56],
}
unsafe impl Sync for mlpeer_auth_params {}
const _: [(); 56] = [(); core::mem::size_of::<mlpeer_auth_params>()];
const _: [(); 8] = [(); core::mem::align_of::<mlpeer_auth_params>()];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlpeer_data {
    pub total_rssi: i32, // offset=0
    pub num_ml_peers: u16, // offset=4
    pub max_ml_peers: u16, // offset=6
    pub num_non_ml_peers: u16, // offset=8
    _pad_0: [u8; 2],
}
unsafe impl Sync for mlpeer_data {}
const _: [(); 12] = [(); core::mem::size_of::<mlpeer_data>()];
const _: [(); 4] = [(); core::mem::align_of::<mlpeer_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlpeer_data, total_rssi)];
const _: [(); 4] = [(); core::mem::offset_of!(mlpeer_data, num_ml_peers)];
const _: [(); 6] = [(); core::mem::offset_of!(mlpeer_data, max_ml_peers)];
const _: [(); 8] = [(); core::mem::offset_of!(mlpeer_data, num_non_ml_peers)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mlpeerid_search {
    pub ml_peer: *mut wlan_mlo_peer_context, // offset=0
    pub ml_peerid: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for mlpeerid_search {}
const _: [(); 16] = [(); core::mem::size_of::<mlpeerid_search>()];
const _: [(); 8] = [(); core::mem::align_of::<mlpeerid_search>()];
const _: [(); 0] = [(); core::mem::offset_of!(mlpeerid_search, ml_peer)];
const _: [(); 8] = [(); core::mem::offset_of!(mlpeerid_search, ml_peerid)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mobility_domain_params {
    pub mdie_present: u8, // offset=0
    _pad_0: [u8; 1],
    pub mobility_domain: u16, // offset=2
}
unsafe impl Sync for mobility_domain_params {}
const _: [(); 4] = [(); core::mem::size_of::<mobility_domain_params>()];
const _: [(); 2] = [(); core::mem::align_of::<mobility_domain_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(mobility_domain_params, mdie_present)];
const _: [(); 2] = [(); core::mem::offset_of!(mobility_domain_params, mobility_domain)];

// kernel-abi | clang sizeof=3 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct muac_param_record {
    pub aci_aifsn: u8, // offset=0
    pub ecw_min_max: u8, // offset=1
    pub mu_edca_timer: u8, // offset=2
}
unsafe impl Sync for muac_param_record {}
const _: [(); 3] = [(); core::mem::size_of::<muac_param_record>()];
const _: [(); 1] = [(); core::mem::align_of::<muac_param_record>()];
const _: [(); 0] = [(); core::mem::offset_of!(muac_param_record, aci_aifsn)];
const _: [(); 1] = [(); core::mem::offset_of!(muac_param_record, ecw_min_max)];
const _: [(); 2] = [(); core::mem::offset_of!(muac_param_record, mu_edca_timer)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct muedca_ie {
    pub elem_id: u8, // offset=0
    pub elem_len: u8, // offset=1
    _pad_0: [u8; 2],
    pub mu_record: [muac_param_record; 4], // offset=4
}
unsafe impl Sync for muedca_ie {}
const _: [(); 16] = [(); core::mem::size_of::<muedca_ie>()];
const _: [(); 1] = [(); core::mem::align_of::<muedca_ie>()];
const _: [(); 0] = [(); core::mem::offset_of!(muedca_ie, elem_id)];
const _: [(); 1] = [(); core::mem::offset_of!(muedca_ie, elem_len)];
const _: [(); 4] = [(); core::mem::offset_of!(muedca_ie, mu_record)];

// kernel-abi | clang sizeof=288 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct multi_rx_reorder_queue_setup_params {
    _pad_0: [u8; 288],
}
unsafe impl Sync for multi_rx_reorder_queue_setup_params {}
const _: [(); 288] = [(); core::mem::size_of::<multi_rx_reorder_queue_setup_params>()];
const _: [(); 8] = [(); core::mem::align_of::<multi_rx_reorder_queue_setup_params>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct netlink_skb_parms {
    _pad_0: [u8; 12],
    pub portid: u32, // offset=12
    _pad_1: [u8; 24],
}
unsafe impl Sync for netlink_skb_parms {}
const _: [(); 40] = [(); core::mem::size_of::<netlink_skb_parms>()];
const _: [(); 8] = [(); core::mem::align_of::<netlink_skb_parms>()];
const _: [(); 12] = [(); core::mem::offset_of!(netlink_skb_parms, portid)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nl_event_cb {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub pid: u32, // offset=4
    pub cfr_nl_cb: Option<unsafe extern "C" fn(u8, u32, *const core::ffi::c_void, u32)>, // offset=8
}
unsafe impl Sync for nl_event_cb {}
const _: [(); 16] = [(); core::mem::size_of::<nl_event_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<nl_event_cb>()];
const _: [(); 0] = [(); core::mem::offset_of!(nl_event_cb, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(nl_event_cb, pid)];
const _: [(); 8] = [(); core::mem::offset_of!(nl_event_cb, cfr_nl_cb)];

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

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nlmsghdr {
    pub nlmsg_len: u32, // offset=0
    pub nlmsg_type: u16, // offset=4
    pub nlmsg_flags: u16, // offset=6
    _pad_0: [u8; 4],
    pub nlmsg_pid: u32, // offset=12
}
unsafe impl Sync for nlmsghdr {}
const _: [(); 16] = [(); core::mem::size_of::<nlmsghdr>()];
const _: [(); 4] = [(); core::mem::align_of::<nlmsghdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(nlmsghdr, nlmsg_len)];
const _: [(); 4] = [(); core::mem::offset_of!(nlmsghdr, nlmsg_type)];
const _: [(); 6] = [(); core::mem::offset_of!(nlmsghdr, nlmsg_flags)];
const _: [(); 12] = [(); core::mem::offset_of!(nlmsghdr, nlmsg_pid)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct nlo_mawc_params {
    _pad_0: [u8; 1],
    pub enable: bool, // offset=1
    _pad_1: [u8; 14],
}
unsafe impl Sync for nlo_mawc_params {}
const _: [(); 16] = [(); core::mem::size_of::<nlo_mawc_params>()];
const _: [(); 4] = [(); core::mem::align_of::<nlo_mawc_params>()];
const _: [(); 1] = [(); core::mem::offset_of!(nlo_mawc_params, enable)];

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
pub struct ol_context { _opaque: [u8; 0] }
unsafe impl Sync for ol_context {}

// kernel-abi | clang sizeof=368 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ol_if_ops {
    pub peer_set_default_routing: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, u8, *mut u8, u8, bool, u8, u8)>, // offset=0
    pub peer_rx_reorder_queue_setup: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, u8, u8, *mut u8, u64, i32, u16, u8, u16) -> u32>, // offset=8
    pub peer_multi_rx_reorder_queue_setup: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, u8, *mut multi_rx_reorder_queue_setup_params) -> u32>, // offset=16
    pub peer_rx_reorder_queue_remove: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, u8, u8, *mut u8, u32) -> u32>, // offset=24
    _pad_0: [u8; 8],
    pub is_hw_dbs_capable: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> bool>, // offset=40
    _pad_1: [u8; 24],
    pub lro_hash_config: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, u8, *mut cdp_lro_hash_config) -> u32>, // offset=72
    _pad_2: [u8; 8],
    pub rx_invalid_peer: Option<unsafe extern "C" fn(u8, *mut core::ffi::c_void) -> u8>, // offset=88
    _pad_3: [u8; 72],
    pub send_delba: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc, u8, *mut u8, u8, u8, u8) -> i32>, // offset=168
    _pad_4: [u8; 16],
    pub is_roam_inprogress: Option<unsafe extern "C" fn(u32) -> bool>, // offset=192
    pub get_con_mode: Option<unsafe extern "C" fn() -> u32>, // offset=200
    pub dp_trigger_recovery: Option<unsafe extern "C" fn(u32)>, // offset=208
    pub dp_prealloc_get_context: Option<unsafe extern "C" fn(u32, u64) -> *mut core::ffi::c_void>, // offset=216
    pub dp_prealloc_put_context: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void) -> u32>, // offset=224
    pub dp_prealloc_get_consistent: Option<unsafe extern "C" fn(*mut u32, *mut *mut core::ffi::c_void, *mut u64, *mut u64, u32, u32) -> *mut core::ffi::c_void>, // offset=232
    pub dp_prealloc_put_consistent: Option<unsafe extern "C" fn(u64, *mut core::ffi::c_void, u64)>, // offset=240
    pub dp_get_multi_pages: Option<unsafe extern "C" fn(u32, u64, u16, *mut qdf_mem_multi_page_t, bool)>, // offset=248
    pub dp_put_multi_pages: Option<unsafe extern "C" fn(u32, *mut qdf_mem_multi_page_t)>, // offset=256
    pub dp_get_page_pool: Option<unsafe extern "C" fn(u32, u32) -> *mut dp_page_pool_t>, // offset=264
    pub dp_put_page_pool: Option<unsafe extern "C" fn(*mut page_pool, u32)>, // offset=272
    pub dp_page_pool_init: Option<unsafe extern "C" fn(*mut cdp_ctrl_objmgr_psoc)>, // offset=280
    _pad_5: [u8; 24],
    pub dp_rx_get_pending: Option<unsafe extern "C" fn(*mut cdp_soc_t) -> i32>, // offset=312
    _pad_6: [u8; 16],
    pub dp_get_tx_inqueue: Option<unsafe extern "C" fn(*mut cdp_soc_t) -> u32>, // offset=336
    pub dp_send_unit_test_cmd: Option<unsafe extern "C" fn(u32, u32, u32, *mut u32) -> u32>, // offset=344
    pub dp_print_fisa_stats: Option<unsafe extern "C" fn(u32)>, // offset=352
    pub dp_peer_event_notify: Option<unsafe extern "C" fn(*mut cdp_soc_t, u32, u16, u8, *mut u8) -> u32>, // offset=360
}
unsafe impl Sync for ol_if_ops {}
const _: [(); 368] = [(); core::mem::size_of::<ol_if_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<ol_if_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(ol_if_ops, peer_set_default_routing)];
const _: [(); 8] = [(); core::mem::offset_of!(ol_if_ops, peer_rx_reorder_queue_setup)];
const _: [(); 16] = [(); core::mem::offset_of!(ol_if_ops, peer_multi_rx_reorder_queue_setup)];
const _: [(); 24] = [(); core::mem::offset_of!(ol_if_ops, peer_rx_reorder_queue_remove)];
const _: [(); 40] = [(); core::mem::offset_of!(ol_if_ops, is_hw_dbs_capable)];
const _: [(); 72] = [(); core::mem::offset_of!(ol_if_ops, lro_hash_config)];
const _: [(); 88] = [(); core::mem::offset_of!(ol_if_ops, rx_invalid_peer)];
const _: [(); 168] = [(); core::mem::offset_of!(ol_if_ops, send_delba)];
const _: [(); 192] = [(); core::mem::offset_of!(ol_if_ops, is_roam_inprogress)];
const _: [(); 200] = [(); core::mem::offset_of!(ol_if_ops, get_con_mode)];
const _: [(); 208] = [(); core::mem::offset_of!(ol_if_ops, dp_trigger_recovery)];
const _: [(); 216] = [(); core::mem::offset_of!(ol_if_ops, dp_prealloc_get_context)];
const _: [(); 224] = [(); core::mem::offset_of!(ol_if_ops, dp_prealloc_put_context)];
const _: [(); 232] = [(); core::mem::offset_of!(ol_if_ops, dp_prealloc_get_consistent)];
const _: [(); 240] = [(); core::mem::offset_of!(ol_if_ops, dp_prealloc_put_consistent)];
const _: [(); 248] = [(); core::mem::offset_of!(ol_if_ops, dp_get_multi_pages)];
const _: [(); 256] = [(); core::mem::offset_of!(ol_if_ops, dp_put_multi_pages)];
const _: [(); 264] = [(); core::mem::offset_of!(ol_if_ops, dp_get_page_pool)];
const _: [(); 272] = [(); core::mem::offset_of!(ol_if_ops, dp_put_page_pool)];
const _: [(); 280] = [(); core::mem::offset_of!(ol_if_ops, dp_page_pool_init)];
const _: [(); 312] = [(); core::mem::offset_of!(ol_if_ops, dp_rx_get_pending)];
const _: [(); 336] = [(); core::mem::offset_of!(ol_if_ops, dp_get_tx_inqueue)];
const _: [(); 344] = [(); core::mem::offset_of!(ol_if_ops, dp_send_unit_test_cmd)];
const _: [(); 352] = [(); core::mem::offset_of!(ol_if_ops, dp_print_fisa_stats)];
const _: [(); 360] = [(); core::mem::offset_of!(ol_if_ops, dp_peer_event_notify)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ol_tx_sched_wrr_ac_specs_t {
    pub wrr_skip_weight: i32, // offset=0
    pub credit_threshold: u32, // offset=4
    pub send_limit: u16, // offset=8
    _pad_0: [u8; 2],
    pub credit_reserve: i32, // offset=12
    pub discard_weight: i32, // offset=16
}
unsafe impl Sync for ol_tx_sched_wrr_ac_specs_t {}
const _: [(); 20] = [(); core::mem::size_of::<ol_tx_sched_wrr_ac_specs_t>()];
const _: [(); 4] = [(); core::mem::align_of::<ol_tx_sched_wrr_ac_specs_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(ol_tx_sched_wrr_ac_specs_t, wrr_skip_weight)];
const _: [(); 4] = [(); core::mem::offset_of!(ol_tx_sched_wrr_ac_specs_t, credit_threshold)];
const _: [(); 8] = [(); core::mem::offset_of!(ol_tx_sched_wrr_ac_specs_t, send_limit)];
const _: [(); 12] = [(); core::mem::offset_of!(ol_tx_sched_wrr_ac_specs_t, credit_reserve)];
const _: [(); 16] = [(); core::mem::offset_of!(ol_tx_sched_wrr_ac_specs_t, discard_weight)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct opaque_hdd_handle { _opaque: [u8; 0] }
unsafe impl Sync for opaque_hdd_handle {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct opaque_htc_handle { _opaque: [u8; 0] }
unsafe impl Sync for opaque_htc_handle {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct opaque_mac_handle { _opaque: [u8; 0] }
unsafe impl Sync for opaque_mac_handle {}

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct osif_get_elna_bypass_priv {
    pub elna_mode: u32, // offset=0
}
unsafe impl Sync for osif_get_elna_bypass_priv {}
const _: [(); 4] = [(); core::mem::size_of::<osif_get_elna_bypass_priv>()];
const _: [(); 4] = [(); core::mem::align_of::<osif_get_elna_bypass_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(osif_get_elna_bypass_priv, elna_mode)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct osif_request { _opaque: [u8; 0] }
unsafe impl Sync for osif_request {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct osif_request_params {
    pub priv_size: u32, // offset=0
    pub timeout_ms: u32, // offset=4
    _pad_0: [u8; 8],
}
unsafe impl Sync for osif_request_params {}
const _: [(); 16] = [(); core::mem::size_of::<osif_request_params>()];
const _: [(); 8] = [(); core::mem::align_of::<osif_request_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(osif_request_params, priv_size)];
const _: [(); 4] = [(); core::mem::offset_of!(osif_request_params, timeout_ms)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct packetmeta {
    pub frequency: u32, // offset=0
    pub snr: u8, // offset=4
    _pad_0: [u8; 3],
    pub rssi: u32, // offset=8
    pub timestamp: u32, // offset=12
    pub mpdu_hdr_ptr: *mut u8, // offset=16
    pub mpdu_data_ptr: *mut u8, // offset=24
    pub mpdu_len: u32, // offset=32
    pub mpdu_hdr_len: u32, // offset=36
    pub mpdu_data_len: u32, // offset=40
    _pad_1: [u8; 1],
    pub scan_src: u8, // offset=45
    pub dpuFeedback: u8, // offset=46
    pub session_id: u8, // offset=47
    pub tsf_delta: u32, // offset=48
    pub rssi_raw: u32, // offset=52
    pub pkt_qdf_buf: *mut core::ffi::c_void, // offset=56
}
unsafe impl Sync for packetmeta {}
impl packetmeta {
    #[inline(always)]
    pub const unsafe fn __bf_get_offloadScanLearn(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(44);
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
    pub const unsafe fn __bf_set_offloadScanLearn(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(44);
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
    pub const unsafe fn __bf_get_roamCandidateInd(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(44);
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
    pub const unsafe fn __bf_set_roamCandidateInd(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(44);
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
const _: [(); 64] = [(); core::mem::size_of::<packetmeta>()];
const _: [(); 8] = [(); core::mem::align_of::<packetmeta>()];
const _: [(); 0] = [(); core::mem::offset_of!(packetmeta, frequency)];
const _: [(); 4] = [(); core::mem::offset_of!(packetmeta, snr)];
const _: [(); 8] = [(); core::mem::offset_of!(packetmeta, rssi)];
const _: [(); 12] = [(); core::mem::offset_of!(packetmeta, timestamp)];
const _: [(); 16] = [(); core::mem::offset_of!(packetmeta, mpdu_hdr_ptr)];
const _: [(); 24] = [(); core::mem::offset_of!(packetmeta, mpdu_data_ptr)];
const _: [(); 32] = [(); core::mem::offset_of!(packetmeta, mpdu_len)];
const _: [(); 36] = [(); core::mem::offset_of!(packetmeta, mpdu_hdr_len)];
const _: [(); 40] = [(); core::mem::offset_of!(packetmeta, mpdu_data_len)];
const _: [(); 45] = [(); core::mem::offset_of!(packetmeta, scan_src)];
const _: [(); 46] = [(); core::mem::offset_of!(packetmeta, dpuFeedback)];
const _: [(); 47] = [(); core::mem::offset_of!(packetmeta, session_id)];
const _: [(); 48] = [(); core::mem::offset_of!(packetmeta, tsf_delta)];
const _: [(); 52] = [(); core::mem::offset_of!(packetmeta, rssi_raw)];
const _: [(); 56] = [(); core::mem::offset_of!(packetmeta, pkt_qdf_buf)];

// kernel-abi | clang sizeof=1664 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct page_pool {
    _pad_0: [u8; 1664],
}
unsafe impl Sync for page_pool {}
const _: [(); 1664] = [(); core::mem::size_of::<page_pool>()];
const _: [(); 64] = [(); core::mem::align_of::<page_pool>()];

// kernel-abi | clang sizeof=2968 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_cfr {
    pub pdev_obj: *mut wlan_objmgr_pdev, // offset=0
    pub is_cfr_capable: u8, // offset=8
    pub cfr_timer_enable: u8, // offset=9
    pub chip_type: u8, // offset=10
    _pad_0: [u8; 29],
    pub cfr_max_sta_count: u16, // offset=40
    pub cfr_current_sta_count: u16, // offset=42
    pub num_subbufs: u32, // offset=44
    pub subbuf_size: u32, // offset=48
    _pad_1: [u8; 4],
    pub chan_ptr: *mut rchan, // offset=56
    pub dir_ptr: *mut dentry, // offset=64
    pub lut: *mut *mut look_up_table, // offset=72
    pub lut_num: u32, // offset=80
    _pad_2: [u8; 8],
    pub max_mu_users: u32, // offset=92
    pub tx_evt_cnt: u64, // offset=96
    pub total_tx_evt_cnt: u64, // offset=104
    pub dbr_evt_cnt: u64, // offset=112
    pub release_cnt: u64, // offset=120
    pub tx_peer_status_cfr_fail: u64, // offset=128
    pub tx_evt_status_cfr_fail: u64, // offset=136
    pub tx_dbr_cookie_lookup_fail: u64, // offset=144
    pub rcc_param: cfr_rcc_param, // offset=152
    pub global: [ta_ra_cfr_cfg; 16], // offset=760
    pub rx_tlv_evt_cnt: u64, // offset=1320
    pub lut_age_timer: __qdf_timer_t, // offset=1328
    pub lut_timer_init: u8, // offset=1384
    pub is_cfr_rcc_capable: u8, // offset=1385
    _pad_3: [u8; 6],
    pub flush_dbr_cnt: u64, // offset=1392
    pub invalid_dma_length_cnt: u64, // offset=1400
    pub flush_timeout_dbr_cnt: u64, // offset=1408
    pub clear_txrx_event: u64, // offset=1416
    pub last_success_tstamp: u64, // offset=1424
    pub cfr_dma_aborts: u64, // offset=1432
    pub is_cap_interval_mode_sel_support: u8, // offset=1440
    pub is_mo_marking_support: u8, // offset=1441
    pub is_aoa_for_rcc_support: u8, // offset=1442
    _pad_4: [u8; 1],
    pub unassoc_pool: [unassoc_pool_entry; 10], // offset=1444
    _pad_5: [u8; 4],
    pub nl_cb: nl_event_cb, // offset=1688
    pub lut_lock: qdf_spinlock, // offset=1704
    pub lut_lock_initialised: bool, // offset=1720
    pub is_prevent_suspend: bool, // offset=1721
    _pad_6: [u8; 6],
    pub wake_lock: qdf_wake_lock, // offset=1728
    pub runtime_lock: qdf_runtime_lock, // offset=1928
    pub freq: u32, // offset=1936
    pub max_aoa_chains: u32, // offset=1940
    pub phase_delta: [[u16; 62]; 8], // offset=1944
    pub ibf_cal_val: [u32; 8], // offset=2936
}
unsafe impl Sync for pdev_cfr {}
const _: [(); 2968] = [(); core::mem::size_of::<pdev_cfr>()];
const _: [(); 8] = [(); core::mem::align_of::<pdev_cfr>()];
const _: [(); 0] = [(); core::mem::offset_of!(pdev_cfr, pdev_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(pdev_cfr, is_cfr_capable)];
const _: [(); 9] = [(); core::mem::offset_of!(pdev_cfr, cfr_timer_enable)];
const _: [(); 10] = [(); core::mem::offset_of!(pdev_cfr, chip_type)];
const _: [(); 40] = [(); core::mem::offset_of!(pdev_cfr, cfr_max_sta_count)];
const _: [(); 42] = [(); core::mem::offset_of!(pdev_cfr, cfr_current_sta_count)];
const _: [(); 44] = [(); core::mem::offset_of!(pdev_cfr, num_subbufs)];
const _: [(); 48] = [(); core::mem::offset_of!(pdev_cfr, subbuf_size)];
const _: [(); 56] = [(); core::mem::offset_of!(pdev_cfr, chan_ptr)];
const _: [(); 64] = [(); core::mem::offset_of!(pdev_cfr, dir_ptr)];
const _: [(); 72] = [(); core::mem::offset_of!(pdev_cfr, lut)];
const _: [(); 80] = [(); core::mem::offset_of!(pdev_cfr, lut_num)];
const _: [(); 92] = [(); core::mem::offset_of!(pdev_cfr, max_mu_users)];
const _: [(); 96] = [(); core::mem::offset_of!(pdev_cfr, tx_evt_cnt)];
const _: [(); 104] = [(); core::mem::offset_of!(pdev_cfr, total_tx_evt_cnt)];
const _: [(); 112] = [(); core::mem::offset_of!(pdev_cfr, dbr_evt_cnt)];
const _: [(); 120] = [(); core::mem::offset_of!(pdev_cfr, release_cnt)];
const _: [(); 128] = [(); core::mem::offset_of!(pdev_cfr, tx_peer_status_cfr_fail)];
const _: [(); 136] = [(); core::mem::offset_of!(pdev_cfr, tx_evt_status_cfr_fail)];
const _: [(); 144] = [(); core::mem::offset_of!(pdev_cfr, tx_dbr_cookie_lookup_fail)];
const _: [(); 152] = [(); core::mem::offset_of!(pdev_cfr, rcc_param)];
const _: [(); 760] = [(); core::mem::offset_of!(pdev_cfr, global)];
const _: [(); 1320] = [(); core::mem::offset_of!(pdev_cfr, rx_tlv_evt_cnt)];
const _: [(); 1328] = [(); core::mem::offset_of!(pdev_cfr, lut_age_timer)];
const _: [(); 1384] = [(); core::mem::offset_of!(pdev_cfr, lut_timer_init)];
const _: [(); 1385] = [(); core::mem::offset_of!(pdev_cfr, is_cfr_rcc_capable)];
const _: [(); 1392] = [(); core::mem::offset_of!(pdev_cfr, flush_dbr_cnt)];
const _: [(); 1400] = [(); core::mem::offset_of!(pdev_cfr, invalid_dma_length_cnt)];
const _: [(); 1408] = [(); core::mem::offset_of!(pdev_cfr, flush_timeout_dbr_cnt)];
const _: [(); 1416] = [(); core::mem::offset_of!(pdev_cfr, clear_txrx_event)];
const _: [(); 1424] = [(); core::mem::offset_of!(pdev_cfr, last_success_tstamp)];
const _: [(); 1432] = [(); core::mem::offset_of!(pdev_cfr, cfr_dma_aborts)];
const _: [(); 1440] = [(); core::mem::offset_of!(pdev_cfr, is_cap_interval_mode_sel_support)];
const _: [(); 1441] = [(); core::mem::offset_of!(pdev_cfr, is_mo_marking_support)];
const _: [(); 1442] = [(); core::mem::offset_of!(pdev_cfr, is_aoa_for_rcc_support)];
const _: [(); 1444] = [(); core::mem::offset_of!(pdev_cfr, unassoc_pool)];
const _: [(); 1688] = [(); core::mem::offset_of!(pdev_cfr, nl_cb)];
const _: [(); 1704] = [(); core::mem::offset_of!(pdev_cfr, lut_lock)];
const _: [(); 1720] = [(); core::mem::offset_of!(pdev_cfr, lut_lock_initialised)];
const _: [(); 1721] = [(); core::mem::offset_of!(pdev_cfr, is_prevent_suspend)];
const _: [(); 1728] = [(); core::mem::offset_of!(pdev_cfr, wake_lock)];
const _: [(); 1928] = [(); core::mem::offset_of!(pdev_cfr, runtime_lock)];
const _: [(); 1936] = [(); core::mem::offset_of!(pdev_cfr, freq)];
const _: [(); 1940] = [(); core::mem::offset_of!(pdev_cfr, max_aoa_chains)];
const _: [(); 1944] = [(); core::mem::offset_of!(pdev_cfr, phase_delta)];
const _: [(); 2936] = [(); core::mem::offset_of!(pdev_cfr, ibf_cal_val)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_mlme_obj {
    _pad_0: [u8; 16],
    pub mlme_register_ops: Option<unsafe extern "C" fn(*mut vdev_mlme_obj) -> u32>, // offset=16
    _pad_1: [u8; 120],
}
unsafe impl Sync for pdev_mlme_obj {}
const _: [(); 144] = [(); core::mem::size_of::<pdev_mlme_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<pdev_mlme_obj>()];
const _: [(); 16] = [(); core::mem::offset_of!(pdev_mlme_obj, mlme_register_ops)];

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

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_spectral {
    pub psptrl_pdev: *mut wlan_objmgr_pdev, // offset=0
    pub spectral_sock: *mut sock, // offset=8
    pub psptrl_target_handle: *mut core::ffi::c_void, // offset=16
    pub skb: [*mut sk_buff; 3], // offset=24
    pub spectral_pid: u32, // offset=48
    pub transport_mode: u32, // offset=52
}
unsafe impl Sync for pdev_spectral {}
const _: [(); 56] = [(); core::mem::size_of::<pdev_spectral>()];
const _: [(); 8] = [(); core::mem::align_of::<pdev_spectral>()];
const _: [(); 0] = [(); core::mem::offset_of!(pdev_spectral, psptrl_pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(pdev_spectral, spectral_sock)];
const _: [(); 16] = [(); core::mem::offset_of!(pdev_spectral, psptrl_target_handle)];
const _: [(); 24] = [(); core::mem::offset_of!(pdev_spectral, skb)];
const _: [(); 48] = [(); core::mem::offset_of!(pdev_spectral, spectral_pid)];
const _: [(); 52] = [(); core::mem::offset_of!(pdev_spectral, transport_mode)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pdev_utf_params {
    pub utf_payload: *mut u8, // offset=0
    pub len: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for pdev_utf_params {}
const _: [(); 16] = [(); core::mem::size_of::<pdev_utf_params>()];
const _: [(); 8] = [(); core::mem::align_of::<pdev_utf_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pdev_utf_params, utf_payload)];
const _: [(); 8] = [(); core::mem::offset_of!(pdev_utf_params, len)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_assoc_fail_notify_s {
    pub peer: *mut wlan_objmgr_peer, // offset=0
}
unsafe impl Sync for peer_assoc_fail_notify_s {}
const _: [(); 8] = [(); core::mem::size_of::<peer_assoc_fail_notify_s>()];
const _: [(); 8] = [(); core::mem::align_of::<peer_assoc_fail_notify_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_assoc_fail_notify_s, peer)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_assoc_notify_s {
    pub peer: *mut wlan_objmgr_peer, // offset=0
}
unsafe impl Sync for peer_assoc_notify_s {}
const _: [(); 8] = [(); core::mem::size_of::<peer_assoc_notify_s>()];
const _: [(); 8] = [(); core::mem::align_of::<peer_assoc_notify_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_assoc_notify_s, peer)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_auth_process_notif_s {
    pub auth_params: *mut mlpeer_auth_params, // offset=0
}
unsafe impl Sync for peer_auth_process_notif_s {}
const _: [(); 8] = [(); core::mem::size_of::<peer_auth_process_notif_s>()];
const _: [(); 8] = [(); core::mem::align_of::<peer_auth_process_notif_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_auth_process_notif_s, auth_params)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_cfr {
    pub peer_obj: *mut wlan_objmgr_peer, // offset=0
    pub request: u8, // offset=8
    pub bandwidth: u8, // offset=9
    _pad_0: [u8; 2],
    pub period: u32, // offset=12
    pub capture_method: u8, // offset=16
    _pad_1: [u8; 7],
}
unsafe impl Sync for peer_cfr {}
const _: [(); 24] = [(); core::mem::size_of::<peer_cfr>()];
const _: [(); 8] = [(); core::mem::align_of::<peer_cfr>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_cfr, peer_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(peer_cfr, request)];
const _: [(); 9] = [(); core::mem::offset_of!(peer_cfr, bandwidth)];
const _: [(); 12] = [(); core::mem::offset_of!(peer_cfr, period)];
const _: [(); 16] = [(); core::mem::offset_of!(peer_cfr, capture_method)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_cfr_params {
    pub request: u32, // offset=0
    _pad_0: [u8; 4],
    pub macaddr: *mut u8, // offset=8
    pub vdev_id: u32, // offset=16
    pub periodicity: u32, // offset=20
    pub bandwidth: u32, // offset=24
    pub capture_method: u32, // offset=28
}
unsafe impl Sync for peer_cfr_params {}
const _: [(); 32] = [(); core::mem::size_of::<peer_cfr_params>()];
const _: [(); 8] = [(); core::mem::align_of::<peer_cfr_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_cfr_params, request)];
const _: [(); 8] = [(); core::mem::offset_of!(peer_cfr_params, macaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(peer_cfr_params, vdev_id)];
const _: [(); 20] = [(); core::mem::offset_of!(peer_cfr_params, periodicity)];
const _: [(); 24] = [(); core::mem::offset_of!(peer_cfr_params, bandwidth)];
const _: [(); 28] = [(); core::mem::offset_of!(peer_cfr_params, capture_method)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_create_notif_s {
    pub vdev_link: *mut wlan_objmgr_vdev, // offset=0
    pub ml_peer: *mut wlan_mlo_peer_context, // offset=8
    pub addr: qdf_mac_addr, // offset=16
    _pad_0: [u8; 2],
    pub frm_buf: *mut sk_buff, // offset=24
}
unsafe impl Sync for peer_create_notif_s {}
const _: [(); 32] = [(); core::mem::size_of::<peer_create_notif_s>()];
const _: [(); 8] = [(); core::mem::align_of::<peer_create_notif_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_create_notif_s, vdev_link)];
const _: [(); 8] = [(); core::mem::offset_of!(peer_create_notif_s, ml_peer)];
const _: [(); 16] = [(); core::mem::offset_of!(peer_create_notif_s, addr)];
const _: [(); 24] = [(); core::mem::offset_of!(peer_create_notif_s, frm_buf)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_deauth_notify_s {
    pub peer: *mut wlan_objmgr_peer, // offset=0
    pub is_disassoc: u8, // offset=8
    _pad_0: [u8; 7],
}
unsafe impl Sync for peer_deauth_notify_s {}
const _: [(); 16] = [(); core::mem::size_of::<peer_deauth_notify_s>()];
const _: [(); 8] = [(); core::mem::align_of::<peer_deauth_notify_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_deauth_notify_s, peer)];
const _: [(); 8] = [(); core::mem::offset_of!(peer_deauth_notify_s, is_disassoc)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct peer_discon_notify_s {
    pub peer: *mut wlan_objmgr_peer, // offset=0
}
unsafe impl Sync for peer_discon_notify_s {}
const _: [(); 8] = [(); core::mem::size_of::<peer_discon_notify_s>()];
const _: [(); 8] = [(); core::mem::align_of::<peer_discon_notify_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(peer_discon_notify_s, peer)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct per_session_dest_det_info {
    _pad_0: [u8; 16],
    pub start_freq: u32, // offset=16
    pub end_freq: u32, // offset=20
    _pad_1: [u8; 4],
}
unsafe impl Sync for per_session_dest_det_info {}
const _: [(); 28] = [(); core::mem::size_of::<per_session_dest_det_info>()];
const _: [(); 4] = [(); core::mem::align_of::<per_session_dest_det_info>()];
const _: [(); 16] = [(); core::mem::offset_of!(per_session_dest_det_info, start_freq)];
const _: [(); 20] = [(); core::mem::offset_of!(per_session_dest_det_info, end_freq)];

// kernel-abi | clang sizeof=96 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct per_session_det_map {
    pub dest_det_info: [per_session_dest_det_info; 3], // offset=0
    _pad_0: [u8; 9],
    pub det_map_valid: [bool; 2], // offset=93
    _pad_1: [u8; 1],
}
unsafe impl Sync for per_session_det_map {}
const _: [(); 96] = [(); core::mem::size_of::<per_session_det_map>()];
const _: [(); 4] = [(); core::mem::align_of::<per_session_det_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(per_session_det_map, dest_det_info)];
const _: [(); 93] = [(); core::mem::offset_of!(per_session_det_map, det_map_valid)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct per_session_report_info {
    pub pri20_freq: u32, // offset=0
    pub cfreq1: u32, // offset=4
    pub cfreq2: u32, // offset=8
    pub operating_bw: u32, // offset=12
    pub sscan_cfreq1: u32, // offset=16
    pub sscan_cfreq2: u32, // offset=20
    pub sscan_bw: u32, // offset=24
    pub num_spans: i8, // offset=28
    pub valid: bool, // offset=29
    _pad_0: [u8; 2],
}
unsafe impl Sync for per_session_report_info {}
const _: [(); 32] = [(); core::mem::size_of::<per_session_report_info>()];
const _: [(); 4] = [(); core::mem::align_of::<per_session_report_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(per_session_report_info, pri20_freq)];
const _: [(); 4] = [(); core::mem::offset_of!(per_session_report_info, cfreq1)];
const _: [(); 8] = [(); core::mem::offset_of!(per_session_report_info, cfreq2)];
const _: [(); 12] = [(); core::mem::offset_of!(per_session_report_info, operating_bw)];
const _: [(); 16] = [(); core::mem::offset_of!(per_session_report_info, sscan_cfreq1)];
const _: [(); 20] = [(); core::mem::offset_of!(per_session_report_info, sscan_cfreq2)];
const _: [(); 24] = [(); core::mem::offset_of!(per_session_report_info, sscan_bw)];
const _: [(); 28] = [(); core::mem::offset_of!(per_session_report_info, num_spans)];
const _: [(); 29] = [(); core::mem::offset_of!(per_session_report_info, valid)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pld_platform_cap {
    pub cap_flag: u32, // offset=0
}
unsafe impl Sync for pld_platform_cap {}
const _: [(); 4] = [(); core::mem::size_of::<pld_platform_cap>()];
const _: [(); 4] = [(); core::mem::align_of::<pld_platform_cap>()];
const _: [(); 0] = [(); core::mem::offset_of!(pld_platform_cap, cap_flag)];

// kernel-abi | clang sizeof=1064 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_action_wakeup_set_params {
    pub vdev_id: u32, // offset=0
    pub operation: u32, // offset=4
    pub action_category_map: [u32; 8], // offset=8
    pub action_per_category: [u32; 256], // offset=40
}
unsafe impl Sync for pmo_action_wakeup_set_params {}
const _: [(); 1064] = [(); core::mem::size_of::<pmo_action_wakeup_set_params>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_action_wakeup_set_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_action_wakeup_set_params, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_action_wakeup_set_params, operation)];
const _: [(); 8] = [(); core::mem::offset_of!(pmo_action_wakeup_set_params, action_category_map)];
const _: [(); 40] = [(); core::mem::offset_of!(pmo_action_wakeup_set_params, action_per_category)];

// kernel-abi | clang sizeof=12 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_arp_offload_params {
    pub enable: u8, // offset=0
    pub host_ipv4_addr: [u8; 4], // offset=1
    pub bssid: qdf_mac_addr, // offset=5
    pub is_offload_applied: bool, // offset=11
}
unsafe impl Sync for pmo_arp_offload_params {}
const _: [(); 12] = [(); core::mem::size_of::<pmo_arp_offload_params>()];
const _: [(); 1] = [(); core::mem::align_of::<pmo_arp_offload_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_arp_offload_params, enable)];
const _: [(); 1] = [(); core::mem::offset_of!(pmo_arp_offload_params, host_ipv4_addr)];
const _: [(); 5] = [(); core::mem::offset_of!(pmo_arp_offload_params, bssid)];
const _: [(); 11] = [(); core::mem::offset_of!(pmo_arp_offload_params, is_offload_applied)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_arp_req {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub vdev_id: u8, // offset=8
    _pad_0: [u8; 3],
    pub ipv4_addr: u32, // offset=12
    _pad_1: [u8; 8],
}
unsafe impl Sync for pmo_arp_req {}
const _: [(); 24] = [(); core::mem::size_of::<pmo_arp_req>()];
const _: [(); 8] = [(); core::mem::align_of::<pmo_arp_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_arp_req, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(pmo_arp_req, vdev_id)];
const _: [(); 12] = [(); core::mem::offset_of!(pmo_arp_req, ipv4_addr)];

// kernel-abi | clang sizeof=5 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_device_caps {
    _pad_0: [u8; 3],
    pub unified_wow: bool, // offset=3
    pub li_offload: bool, // offset=4
}
unsafe impl Sync for pmo_device_caps {}
const _: [(); 5] = [(); core::mem::size_of::<pmo_device_caps>()];
const _: [(); 1] = [(); core::mem::align_of::<pmo_device_caps>()];
const _: [(); 3] = [(); core::mem::offset_of!(pmo_device_caps, unified_wow)];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_device_caps, li_offload)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_gtk_req {
    pub flags: u32, // offset=0
    pub kck: [u8; 32], // offset=4
    pub kck_len: u8, // offset=36
    pub kek: [u8; 64], // offset=37
    _pad_0: [u8; 3],
    pub kek_len: u32, // offset=104
    _pad_1: [u8; 4],
    pub replay_counter: u64, // offset=112
    pub bssid: qdf_mac_addr, // offset=120
    _pad_2: [u8; 2],
}
unsafe impl Sync for pmo_gtk_req {}
const _: [(); 128] = [(); core::mem::size_of::<pmo_gtk_req>()];
const _: [(); 8] = [(); core::mem::align_of::<pmo_gtk_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_gtk_req, flags)];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_gtk_req, kck)];
const _: [(); 36] = [(); core::mem::offset_of!(pmo_gtk_req, kck_len)];
const _: [(); 37] = [(); core::mem::offset_of!(pmo_gtk_req, kek)];
const _: [(); 104] = [(); core::mem::offset_of!(pmo_gtk_req, kek_len)];
const _: [(); 112] = [(); core::mem::offset_of!(pmo_gtk_req, replay_counter)];
const _: [(); 120] = [(); core::mem::offset_of!(pmo_gtk_req, bssid)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_gtk_rsp_params {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 15],
    pub replay_counter: u64, // offset=16
    _pad_1: [u8; 40],
    pub bssid: qdf_mac_addr, // offset=64
    _pad_2: [u8; 2],
}
unsafe impl Sync for pmo_gtk_rsp_params {}
const _: [(); 72] = [(); core::mem::size_of::<pmo_gtk_rsp_params>()];
const _: [(); 8] = [(); core::mem::align_of::<pmo_gtk_rsp_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_gtk_rsp_params, vdev_id)];
const _: [(); 16] = [(); core::mem::offset_of!(pmo_gtk_rsp_params, replay_counter)];
const _: [(); 64] = [(); core::mem::offset_of!(pmo_gtk_rsp_params, bssid)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_gtk_rsp_req {
    pub callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut pmo_gtk_rsp_params)>, // offset=0
    pub callback_context: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for pmo_gtk_rsp_req {}
const _: [(); 16] = [(); core::mem::size_of::<pmo_gtk_rsp_req>()];
const _: [(); 8] = [(); core::mem::align_of::<pmo_gtk_rsp_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_gtk_rsp_req, callback)];
const _: [(); 8] = [(); core::mem::offset_of!(pmo_gtk_rsp_req, callback_context)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_hw_filter_params {
    pub vdev_id: u8, // offset=0
    pub enable: bool, // offset=1
    _pad_0: [u8; 2],
    pub mode_bitmap: u32, // offset=4
}
unsafe impl Sync for pmo_hw_filter_params {}
const _: [(); 8] = [(); core::mem::size_of::<pmo_hw_filter_params>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_hw_filter_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_hw_filter_params, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(pmo_hw_filter_params, enable)];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_hw_filter_params, mode_bitmap)];

// kernel-abi | clang sizeof=272 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct pmo_icmp_offload {
    pub vdev_id: u8, // offset=0
    pub enable: bool, // offset=1
    _pad_0: [u8; 270],
}
unsafe impl Sync for pmo_icmp_offload {}
const _: [(); 272] = [(); core::mem::size_of::<pmo_icmp_offload>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_icmp_offload>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_icmp_offload, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(pmo_icmp_offload, enable)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_igmp_offload_req {
    pub vdev_id: u32, // offset=0
    _pad_0: [u8; 4],
    pub version_support: u32, // offset=8
    _pad_1: [u8; 44],
}
unsafe impl Sync for pmo_igmp_offload_req {}
const _: [(); 56] = [(); core::mem::size_of::<pmo_igmp_offload_req>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_igmp_offload_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_igmp_offload_req, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(pmo_igmp_offload_req, version_support)];

// kernel-abi | clang sizeof=3 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_lphb_enable_req {
    pub enable: u8, // offset=0
    pub item: u8, // offset=1
    pub session: u8, // offset=2
}
unsafe impl Sync for pmo_lphb_enable_req {}
const _: [(); 3] = [(); core::mem::size_of::<pmo_lphb_enable_req>()];
const _: [(); 1] = [(); core::mem::align_of::<pmo_lphb_enable_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_lphb_enable_req, enable)];
const _: [(); 1] = [(); core::mem::offset_of!(pmo_lphb_enable_req, item)];
const _: [(); 2] = [(); core::mem::offset_of!(pmo_lphb_enable_req, session)];

// kernel-abi | clang sizeof=72 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_lphb_req {
    pub cmd: u16, // offset=0
    _pad_0: [u8; 2],
    pub params: __anon_rec_aac76fedf9e6, // offset=4
}
unsafe impl Sync for pmo_lphb_req {}
const _: [(); 72] = [(); core::mem::size_of::<pmo_lphb_req>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_lphb_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_lphb_req, cmd)];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_lphb_req, params)];

// kernel-abi | clang sizeof=3 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_lphb_rsp {
    _pad_0: [u8; 3],
}
unsafe impl Sync for pmo_lphb_rsp {}
const _: [(); 3] = [(); core::mem::size_of::<pmo_lphb_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<pmo_lphb_rsp>()];

// kernel-abi | clang sizeof=68 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct pmo_lphb_tcp_filter_req {
    _pad_0: [u8; 68],
}
unsafe impl Sync for pmo_lphb_tcp_filter_req {}
const _: [(); 68] = [(); core::mem::size_of::<pmo_lphb_tcp_filter_req>()];
const _: [(); 2] = [(); core::mem::align_of::<pmo_lphb_tcp_filter_req>()];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct pmo_lphb_tcp_params {
    _pad_0: [u8; 28],
}
unsafe impl Sync for pmo_lphb_tcp_params {}
const _: [(); 28] = [(); core::mem::size_of::<pmo_lphb_tcp_params>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_lphb_tcp_params>()];

// kernel-abi | clang sizeof=68 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct pmo_lphb_udp_filter_req {
    _pad_0: [u8; 68],
}
unsafe impl Sync for pmo_lphb_udp_filter_req {}
const _: [(); 68] = [(); core::mem::size_of::<pmo_lphb_udp_filter_req>()];
const _: [(); 2] = [(); core::mem::align_of::<pmo_lphb_udp_filter_req>()];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct pmo_lphb_udp_params {
    _pad_0: [u8; 24],
}
unsafe impl Sync for pmo_lphb_udp_params {}
const _: [(); 24] = [(); core::mem::size_of::<pmo_lphb_udp_params>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_lphb_udp_params>()];

// kernel-abi | clang sizeof=194 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_mc_addr_list {
    pub is_filter_applied: u8, // offset=0
    pub mc_cnt: u8, // offset=1
    pub mc_addr: [qdf_mac_addr; 32], // offset=2
}
unsafe impl Sync for pmo_mc_addr_list {}
const _: [(); 194] = [(); core::mem::size_of::<pmo_mc_addr_list>()];
const _: [(); 1] = [(); core::mem::align_of::<pmo_mc_addr_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_mc_addr_list, is_filter_applied)];
const _: [(); 1] = [(); core::mem::offset_of!(pmo_mc_addr_list, mc_cnt)];
const _: [(); 2] = [(); core::mem::offset_of!(pmo_mc_addr_list, mc_addr)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_mc_addr_list_params {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub vdev_id: u8, // offset=8
    _pad_0: [u8; 3],
    pub count: i32, // offset=12
    pub mc_addr: [qdf_mac_addr; 32], // offset=16
}
unsafe impl Sync for pmo_mc_addr_list_params {}
const _: [(); 208] = [(); core::mem::size_of::<pmo_mc_addr_list_params>()];
const _: [(); 8] = [(); core::mem::align_of::<pmo_mc_addr_list_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_mc_addr_list_params, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(pmo_mc_addr_list_params, vdev_id)];
const _: [(); 12] = [(); core::mem::offset_of!(pmo_mc_addr_list_params, count)];
const _: [(); 16] = [(); core::mem::offset_of!(pmo_mc_addr_list_params, mc_addr)];

// kernel-abi | clang sizeof=652 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_ns_offload_params {
    pub enable: u8, // offset=0
    _pad_0: [u8; 3],
    pub num_ns_offload_count: u32, // offset=4
    _pad_1: [u8; 16],
    pub self_ipv6_addr: [[u8; 16]; 16], // offset=24
    pub target_ipv6_addr: [[u8; 16]; 16], // offset=280
    pub self_macaddr: qdf_mac_addr, // offset=536
    _pad_2: [u8; 1],
    pub target_ipv6_addr_valid: [u8; 16], // offset=543
    pub target_ipv6_addr_ac_type: [u8; 16], // offset=559
    pub slot_idx: u8, // offset=575
    pub bssid: qdf_mac_addr, // offset=576
    _pad_3: [u8; 2],
    pub scope: [u32; 16], // offset=584
    pub is_offload_applied: bool, // offset=648
    _pad_4: [u8; 3],
}
unsafe impl Sync for pmo_ns_offload_params {}
const _: [(); 652] = [(); core::mem::size_of::<pmo_ns_offload_params>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_ns_offload_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_ns_offload_params, enable)];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_ns_offload_params, num_ns_offload_count)];
const _: [(); 24] = [(); core::mem::offset_of!(pmo_ns_offload_params, self_ipv6_addr)];
const _: [(); 280] = [(); core::mem::offset_of!(pmo_ns_offload_params, target_ipv6_addr)];
const _: [(); 536] = [(); core::mem::offset_of!(pmo_ns_offload_params, self_macaddr)];
const _: [(); 543] = [(); core::mem::offset_of!(pmo_ns_offload_params, target_ipv6_addr_valid)];
const _: [(); 559] = [(); core::mem::offset_of!(pmo_ns_offload_params, target_ipv6_addr_ac_type)];
const _: [(); 575] = [(); core::mem::offset_of!(pmo_ns_offload_params, slot_idx)];
const _: [(); 576] = [(); core::mem::offset_of!(pmo_ns_offload_params, bssid)];
const _: [(); 584] = [(); core::mem::offset_of!(pmo_ns_offload_params, scope)];
const _: [(); 648] = [(); core::mem::offset_of!(pmo_ns_offload_params, is_offload_applied)];

// kernel-abi | clang sizeof=360 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_ns_req {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub vdev_id: u8, // offset=8
    _pad_0: [u8; 7],
    pub count: u32, // offset=16
    pub ipv6_addr: [[u8; 16]; 16], // offset=20
    pub ipv6_addr_type: [u8; 16], // offset=276
    pub scope: [u32; 16], // offset=292
    _pad_1: [u8; 4],
}
unsafe impl Sync for pmo_ns_req {}
const _: [(); 360] = [(); core::mem::size_of::<pmo_ns_req>()];
const _: [(); 8] = [(); core::mem::align_of::<pmo_ns_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_ns_req, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(pmo_ns_req, vdev_id)];
const _: [(); 16] = [(); core::mem::offset_of!(pmo_ns_req, count)];
const _: [(); 20] = [(); core::mem::offset_of!(pmo_ns_req, ipv6_addr)];
const _: [(); 276] = [(); core::mem::offset_of!(pmo_ns_req, ipv6_addr_type)];
const _: [(); 292] = [(); core::mem::offset_of!(pmo_ns_req, scope)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_ps_params {
    pub opm_mode: u32, // offset=0
    pub ps_opm_level: u8, // offset=4
    _pad_0: [u8; 1],
    pub ps_ito: u16, // offset=6
    pub spec_wake: u16, // offset=8
    _pad_1: [u8; 2],
}
unsafe impl Sync for pmo_ps_params {}
const _: [(); 12] = [(); core::mem::size_of::<pmo_ps_params>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_ps_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_ps_params, opm_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_ps_params, ps_opm_level)];
const _: [(); 6] = [(); core::mem::offset_of!(pmo_ps_params, ps_ito)];
const _: [(); 8] = [(); core::mem::offset_of!(pmo_ps_params, spec_wake)];

// kernel-abi | clang sizeof=108 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_psoc_cfg {
    pub ptrn_match_enable_all_vdev: bool, // offset=0
    pub apf_enable: bool, // offset=1
    pub arp_offload_enable: bool, // offset=2
    _pad_0: [u8; 1],
    pub hw_filter_mode_bitmap: u32, // offset=4
    pub ns_offload_enable_static: bool, // offset=8
    pub ns_offload_enable_dynamic: bool, // offset=9
    pub packet_filter_enabled: bool, // offset=10
    pub ssdp: bool, // offset=11
    pub enable_mc_list: bool, // offset=12
    pub active_mode_offload: bool, // offset=13
    pub ap_arpns_support: bool, // offset=14
    pub d0_wow_supported: bool, // offset=15
    pub ra_ratelimit_enable: bool, // offset=16
    pub ra_priority_enable: bool, // offset=17
    pub ra_ratelimit_interval: u16, // offset=18
    pub magic_ptrn_enable: bool, // offset=20
    _pad_1: [u8; 3],
    pub max_ps_poll: u8, // offset=24
    pub sta_dynamic_dtim: u8, // offset=25
    pub sta_teles_dtim: u8, // offset=26
    pub min_teles_dtim: u8, // offset=27
    pub sta_mod_dtim: u8, // offset=28
    pub sta_max_li_mod_dtim: u8, // offset=29
    pub sta_forced_dtim: bool, // offset=30
    _pad_2: [u8; 1],
    pub wow_enable: u32, // offset=32
    pub power_save_mode: u32, // offset=36
    pub default_power_save_mode: u32, // offset=40
    pub suspend_mode: u32, // offset=44
    pub runtime_pm_delay: u32, // offset=48
    pub auto_power_save_fail_mode: u32, // offset=52
    pub packet_filters_bitmap: u8, // offset=56
    pub enable_sap_suspend: bool, // offset=57
    pub wow_data_inactivity_timeout: u8, // offset=58
    pub wow_spec_wake_interval: u8, // offset=59
    pub active_uc_apf_mode: u32, // offset=60
    pub active_mc_bc_apf_mode: u32, // offset=64
    pub ito_repeat_count: u8, // offset=68
    pub is_mod_dtim_on_sys_suspend_enabled: bool, // offset=69
    pub is_teles_dtim_only_on_sys_suspend_enabled: bool, // offset=70
    pub is_bus_suspend_enabled_in_sap_mode: bool, // offset=71
    pub is_bus_suspend_enabled_in_go_mode: bool, // offset=72
    _pad_3: [u8; 3],
    pub wow_suspend_type: u32, // offset=76
    pub igmp_version_support: u32, // offset=80
    pub igmp_offload_enable: bool, // offset=84
    pub disconnect_sap_tdls_in_wow: bool, // offset=85
    pub is_icmp_offload_enable: bool, // offset=86
    _pad_4: [u8; 1],
    pub host_pf_action: u32, // offset=88
    pub min_pagefault_wakeups_for_action: u8, // offset=92
    _pad_5: [u8; 3],
    pub interval_for_pagefault_wakeup_counts: u32, // offset=96
    pub ssr_frequency_on_pagefault: u32, // offset=100
    pub is_apf_configure_per_screen_state: bool, // offset=104
    _pad_6: [u8; 3],
}
unsafe impl Sync for pmo_psoc_cfg {}
const _: [(); 108] = [(); core::mem::size_of::<pmo_psoc_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_psoc_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_psoc_cfg, ptrn_match_enable_all_vdev)];
const _: [(); 1] = [(); core::mem::offset_of!(pmo_psoc_cfg, apf_enable)];
const _: [(); 2] = [(); core::mem::offset_of!(pmo_psoc_cfg, arp_offload_enable)];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_psoc_cfg, hw_filter_mode_bitmap)];
const _: [(); 8] = [(); core::mem::offset_of!(pmo_psoc_cfg, ns_offload_enable_static)];
const _: [(); 9] = [(); core::mem::offset_of!(pmo_psoc_cfg, ns_offload_enable_dynamic)];
const _: [(); 10] = [(); core::mem::offset_of!(pmo_psoc_cfg, packet_filter_enabled)];
const _: [(); 11] = [(); core::mem::offset_of!(pmo_psoc_cfg, ssdp)];
const _: [(); 12] = [(); core::mem::offset_of!(pmo_psoc_cfg, enable_mc_list)];
const _: [(); 13] = [(); core::mem::offset_of!(pmo_psoc_cfg, active_mode_offload)];
const _: [(); 14] = [(); core::mem::offset_of!(pmo_psoc_cfg, ap_arpns_support)];
const _: [(); 15] = [(); core::mem::offset_of!(pmo_psoc_cfg, d0_wow_supported)];
const _: [(); 16] = [(); core::mem::offset_of!(pmo_psoc_cfg, ra_ratelimit_enable)];
const _: [(); 17] = [(); core::mem::offset_of!(pmo_psoc_cfg, ra_priority_enable)];
const _: [(); 18] = [(); core::mem::offset_of!(pmo_psoc_cfg, ra_ratelimit_interval)];
const _: [(); 20] = [(); core::mem::offset_of!(pmo_psoc_cfg, magic_ptrn_enable)];
const _: [(); 24] = [(); core::mem::offset_of!(pmo_psoc_cfg, max_ps_poll)];
const _: [(); 25] = [(); core::mem::offset_of!(pmo_psoc_cfg, sta_dynamic_dtim)];
const _: [(); 26] = [(); core::mem::offset_of!(pmo_psoc_cfg, sta_teles_dtim)];
const _: [(); 27] = [(); core::mem::offset_of!(pmo_psoc_cfg, min_teles_dtim)];
const _: [(); 28] = [(); core::mem::offset_of!(pmo_psoc_cfg, sta_mod_dtim)];
const _: [(); 29] = [(); core::mem::offset_of!(pmo_psoc_cfg, sta_max_li_mod_dtim)];
const _: [(); 30] = [(); core::mem::offset_of!(pmo_psoc_cfg, sta_forced_dtim)];
const _: [(); 32] = [(); core::mem::offset_of!(pmo_psoc_cfg, wow_enable)];
const _: [(); 36] = [(); core::mem::offset_of!(pmo_psoc_cfg, power_save_mode)];
const _: [(); 40] = [(); core::mem::offset_of!(pmo_psoc_cfg, default_power_save_mode)];
const _: [(); 44] = [(); core::mem::offset_of!(pmo_psoc_cfg, suspend_mode)];
const _: [(); 48] = [(); core::mem::offset_of!(pmo_psoc_cfg, runtime_pm_delay)];
const _: [(); 52] = [(); core::mem::offset_of!(pmo_psoc_cfg, auto_power_save_fail_mode)];
const _: [(); 56] = [(); core::mem::offset_of!(pmo_psoc_cfg, packet_filters_bitmap)];
const _: [(); 57] = [(); core::mem::offset_of!(pmo_psoc_cfg, enable_sap_suspend)];
const _: [(); 58] = [(); core::mem::offset_of!(pmo_psoc_cfg, wow_data_inactivity_timeout)];
const _: [(); 59] = [(); core::mem::offset_of!(pmo_psoc_cfg, wow_spec_wake_interval)];
const _: [(); 60] = [(); core::mem::offset_of!(pmo_psoc_cfg, active_uc_apf_mode)];
const _: [(); 64] = [(); core::mem::offset_of!(pmo_psoc_cfg, active_mc_bc_apf_mode)];
const _: [(); 68] = [(); core::mem::offset_of!(pmo_psoc_cfg, ito_repeat_count)];
const _: [(); 69] = [(); core::mem::offset_of!(pmo_psoc_cfg, is_mod_dtim_on_sys_suspend_enabled)];
const _: [(); 70] = [(); core::mem::offset_of!(pmo_psoc_cfg, is_teles_dtim_only_on_sys_suspend_enabled)];
const _: [(); 71] = [(); core::mem::offset_of!(pmo_psoc_cfg, is_bus_suspend_enabled_in_sap_mode)];
const _: [(); 72] = [(); core::mem::offset_of!(pmo_psoc_cfg, is_bus_suspend_enabled_in_go_mode)];
const _: [(); 76] = [(); core::mem::offset_of!(pmo_psoc_cfg, wow_suspend_type)];
const _: [(); 80] = [(); core::mem::offset_of!(pmo_psoc_cfg, igmp_version_support)];
const _: [(); 84] = [(); core::mem::offset_of!(pmo_psoc_cfg, igmp_offload_enable)];
const _: [(); 85] = [(); core::mem::offset_of!(pmo_psoc_cfg, disconnect_sap_tdls_in_wow)];
const _: [(); 86] = [(); core::mem::offset_of!(pmo_psoc_cfg, is_icmp_offload_enable)];
const _: [(); 88] = [(); core::mem::offset_of!(pmo_psoc_cfg, host_pf_action)];
const _: [(); 92] = [(); core::mem::offset_of!(pmo_psoc_cfg, min_pagefault_wakeups_for_action)];
const _: [(); 96] = [(); core::mem::offset_of!(pmo_psoc_cfg, interval_for_pagefault_wakeup_counts)];
const _: [(); 100] = [(); core::mem::offset_of!(pmo_psoc_cfg, ssr_frequency_on_pagefault)];
const _: [(); 104] = [(); core::mem::offset_of!(pmo_psoc_cfg, is_apf_configure_per_screen_state)];

// kernel-abi | clang sizeof=1032 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_psoc_priv_obj {
    pub psoc_cfg: pmo_psoc_cfg, // offset=0
    _pad_0: [u8; 4],
    pub pmo_tx_ops: wlan_pmo_tx_ops, // offset=112
    pub wow: pmo_wow, // offset=464
    pub caps: pmo_device_caps, // offset=928
    _pad_1: [u8; 11],
    pub htc_hdl: *mut core::ffi::c_void, // offset=944
    pub hif_hdl: *mut core::ffi::c_void, // offset=952
    pub txrx_pdev_id: u8, // offset=960
    _pad_2: [u8; 7],
    pub pause_bitmap_notifier: Option<unsafe extern "C" fn(u8, u16)>, // offset=968
    pub get_pause_bitmap: Option<unsafe extern "C" fn(u8) -> u16>, // offset=976
    _pad_3: [u8; 8],
    pub is_device_in_low_pwr_mode: Option<unsafe extern "C" fn(u8) -> bool>, // offset=992
    pub get_dtim_period: Option<unsafe extern "C" fn(u8, *mut u8) -> u32>, // offset=1000
    pub get_beacon_interval: Option<unsafe extern "C" fn(u8, *mut u16) -> u32>, // offset=1008
    pub lock: qdf_spinlock, // offset=1016
}
unsafe impl Sync for pmo_psoc_priv_obj {}
const _: [(); 1032] = [(); core::mem::size_of::<pmo_psoc_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<pmo_psoc_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, psoc_cfg)];
const _: [(); 112] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, pmo_tx_ops)];
const _: [(); 464] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, wow)];
const _: [(); 928] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, caps)];
const _: [(); 944] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, htc_hdl)];
const _: [(); 952] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, hif_hdl)];
const _: [(); 960] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, txrx_pdev_id)];
const _: [(); 968] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, pause_bitmap_notifier)];
const _: [(); 976] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, get_pause_bitmap)];
const _: [(); 992] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, is_device_in_low_pwr_mode)];
const _: [(); 1000] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, get_dtim_period)];
const _: [(); 1008] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, get_beacon_interval)];
const _: [(); 1016] = [(); core::mem::offset_of!(pmo_psoc_priv_obj, lock)];

// kernel-abi | clang sizeof=308 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_rcv_pkt_fltr_cfg {
    pub filter_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub filter_type: u32, // offset=4
    _pad_1: [u8; 8],
    pub self_macaddr: qdf_mac_addr, // offset=16
    pub bssid: qdf_mac_addr, // offset=22
    _pad_2: [u8; 280],
}
unsafe impl Sync for pmo_rcv_pkt_fltr_cfg {}
const _: [(); 308] = [(); core::mem::size_of::<pmo_rcv_pkt_fltr_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_rcv_pkt_fltr_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_rcv_pkt_fltr_cfg, filter_id)];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_rcv_pkt_fltr_cfg, filter_type)];
const _: [(); 16] = [(); core::mem::offset_of!(pmo_rcv_pkt_fltr_cfg, self_macaddr)];
const _: [(); 22] = [(); core::mem::offset_of!(pmo_rcv_pkt_fltr_cfg, bssid)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct pmo_rcv_pkt_fltr_clear_param {
    _pad_0: [u8; 4],
    pub filter_id: u8, // offset=4
    pub self_macaddr: qdf_mac_addr, // offset=5
    pub bssid: qdf_mac_addr, // offset=11
    _pad_1: [u8; 3],
}
unsafe impl Sync for pmo_rcv_pkt_fltr_clear_param {}
const _: [(); 20] = [(); core::mem::size_of::<pmo_rcv_pkt_fltr_clear_param>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_rcv_pkt_fltr_clear_param>()];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_rcv_pkt_fltr_clear_param, filter_id)];
const _: [(); 5] = [(); core::mem::offset_of!(pmo_rcv_pkt_fltr_clear_param, self_macaddr)];
const _: [(); 11] = [(); core::mem::offset_of!(pmo_rcv_pkt_fltr_clear_param, bssid)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_suspend_params {
    pub disable_target_intr: u8, // offset=0
}
unsafe impl Sync for pmo_suspend_params {}
const _: [(); 1] = [(); core::mem::size_of::<pmo_suspend_params>()];
const _: [(); 1] = [(); core::mem::align_of::<pmo_suspend_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_suspend_params, disable_target_intr)];

// kernel-abi | clang sizeof=1080 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_vdev_priv_obj {
    pub pmo_psoc_ctx: *mut pmo_psoc_priv_obj, // offset=0
    pub vdev_arp_req: pmo_arp_offload_params, // offset=8
    pub vdev_ns_req: pmo_ns_offload_params, // offset=20
    pub vdev_mc_list_req: pmo_mc_addr_list, // offset=672
    pub addr_filter_pattern: u8, // offset=866
    _pad_0: [u8; 5],
    pub vdev_gtk_req: pmo_gtk_req, // offset=872
    pub vdev_gtk_rsp_req: pmo_gtk_rsp_req, // offset=1000
    pub ps_params: pmo_ps_params, // offset=1016
    pub gtk_err_enable: atomic_t, // offset=1028
    pub magic_ptrn_enable: bool, // offset=1032
    pub ptrn_match_enable: bool, // offset=1033
    _pad_1: [u8; 6],
    pub dyn_modulated_dtim: u32, // offset=1040
    pub dyn_modulated_dtim_enabled: bool, // offset=1044
    _pad_2: [u8; 3],
    pub dyn_listen_interval: u32, // offset=1048
    _pad_3: [u8; 4],
    pub pmo_vdev_lock: qdf_spinlock, // offset=1056
    pub bridgeaddr: [u8; 6], // offset=1072
    _pad_4: [u8; 2],
}
unsafe impl Sync for pmo_vdev_priv_obj {}
const _: [(); 1080] = [(); core::mem::size_of::<pmo_vdev_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<pmo_vdev_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, pmo_psoc_ctx)];
const _: [(); 8] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, vdev_arp_req)];
const _: [(); 20] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, vdev_ns_req)];
const _: [(); 672] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, vdev_mc_list_req)];
const _: [(); 866] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, addr_filter_pattern)];
const _: [(); 872] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, vdev_gtk_req)];
const _: [(); 1000] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, vdev_gtk_rsp_req)];
const _: [(); 1016] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, ps_params)];
const _: [(); 1028] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, gtk_err_enable)];
const _: [(); 1032] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, magic_ptrn_enable)];
const _: [(); 1033] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, ptrn_match_enable)];
const _: [(); 1040] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, dyn_modulated_dtim)];
const _: [(); 1044] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, dyn_modulated_dtim_enabled)];
const _: [(); 1048] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, dyn_listen_interval)];
const _: [(); 1056] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, pmo_vdev_lock)];
const _: [(); 1072] = [(); core::mem::offset_of!(pmo_vdev_priv_obj, bridgeaddr)];

// kernel-abi | clang sizeof=464 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_wow {
    _pad_0: [u8; 2],
    pub is_wow_bus_suspended: bool, // offset=2
    _pad_1: [u8; 1],
    pub wow_state: u32, // offset=4
    pub target_suspend: qdf_evt, // offset=8
    pub target_resume: qdf_evt, // offset=48
    _pad_2: [u8; 4],
    pub wow_initial_wake_up: atomic_t, // offset=92
    pub wow_wake_lock: qdf_wake_lock, // offset=96
    pub lphb_cache: [pmo_lphb_req; 2], // offset=296
    pub lphb_cb_ctx: *mut core::ffi::c_void, // offset=440
    pub lphb_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut pmo_lphb_rsp)>, // offset=448
    _pad_3: [u8; 2],
    pub txrx_suspended: bool, // offset=458
    _pad_4: [u8; 5],
}
unsafe impl Sync for pmo_wow {}
const _: [(); 464] = [(); core::mem::size_of::<pmo_wow>()];
const _: [(); 8] = [(); core::mem::align_of::<pmo_wow>()];
const _: [(); 2] = [(); core::mem::offset_of!(pmo_wow, is_wow_bus_suspended)];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_wow, wow_state)];
const _: [(); 8] = [(); core::mem::offset_of!(pmo_wow, target_suspend)];
const _: [(); 48] = [(); core::mem::offset_of!(pmo_wow, target_resume)];
const _: [(); 92] = [(); core::mem::offset_of!(pmo_wow, wow_initial_wake_up)];
const _: [(); 96] = [(); core::mem::offset_of!(pmo_wow, wow_wake_lock)];
const _: [(); 296] = [(); core::mem::offset_of!(pmo_wow, lphb_cache)];
const _: [(); 440] = [(); core::mem::offset_of!(pmo_wow, lphb_cb_ctx)];
const _: [(); 448] = [(); core::mem::offset_of!(pmo_wow, lphb_cb)];
const _: [(); 458] = [(); core::mem::offset_of!(pmo_wow, txrx_suspended)];

// kernel-abi | clang sizeof=296 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_wow_add_pattern {
    pub pattern_id: u8, // offset=0
    pub pattern_byte_offset: u8, // offset=1
    pub pattern_size: u8, // offset=2
    pub pattern: [u8; 146], // offset=3
    _pad_0: [u8; 1],
    pub pattern_mask: [u8; 146], // offset=150
}
unsafe impl Sync for pmo_wow_add_pattern {}
const _: [(); 296] = [(); core::mem::size_of::<pmo_wow_add_pattern>()];
const _: [(); 1] = [(); core::mem::align_of::<pmo_wow_add_pattern>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_wow_add_pattern, pattern_id)];
const _: [(); 1] = [(); core::mem::offset_of!(pmo_wow_add_pattern, pattern_byte_offset)];
const _: [(); 2] = [(); core::mem::offset_of!(pmo_wow_add_pattern, pattern_size)];
const _: [(); 3] = [(); core::mem::offset_of!(pmo_wow_add_pattern, pattern)];
const _: [(); 150] = [(); core::mem::offset_of!(pmo_wow_add_pattern, pattern_mask)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_wow_cmd_params {
    pub enable: bool, // offset=0
    pub can_suspend_link: bool, // offset=1
    _pad_0: [u8; 2],
    pub flags: u32, // offset=4
}
unsafe impl Sync for pmo_wow_cmd_params {}
const _: [(); 8] = [(); core::mem::size_of::<pmo_wow_cmd_params>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_wow_cmd_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_wow_cmd_params, enable)];
const _: [(); 1] = [(); core::mem::offset_of!(pmo_wow_cmd_params, can_suspend_link)];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_wow_cmd_params, flags)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pmo_wow_enable_params {
    pub is_unit_test: bool, // offset=0
    _pad_0: [u8; 3],
    pub interface_pause: u32, // offset=4
    pub resume_trigger: u32, // offset=8
}
unsafe impl Sync for pmo_wow_enable_params {}
const _: [(); 12] = [(); core::mem::size_of::<pmo_wow_enable_params>()];
const _: [(); 4] = [(); core::mem::align_of::<pmo_wow_enable_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(pmo_wow_enable_params, is_unit_test)];
const _: [(); 4] = [(); core::mem::offset_of!(pmo_wow_enable_params, interface_pause)];
const _: [(); 8] = [(); core::mem::offset_of!(pmo_wow_enable_params, resume_trigger)];

// kernel-abi | clang sizeof=20696 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct pno_scan_req_params {
    _pad_0: [u8; 20672],
    pub mawc_params: nlo_mawc_params, // offset=20672
    _pad_1: [u8; 8],
}
unsafe impl Sync for pno_scan_req_params {}
const _: [(); 20696] = [(); core::mem::size_of::<pno_scan_req_params>()];
const _: [(); 8] = [(); core::mem::align_of::<pno_scan_req_params>()];
const _: [(); 20672] = [(); core::mem::offset_of!(pno_scan_req_params, mawc_params)];

// kernel-abi | clang sizeof=516 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct policy_mgr_pcl_list {
    _pad_0: [u8; 516],
}
unsafe impl Sync for policy_mgr_pcl_list {}
const _: [(); 516] = [(); core::mem::size_of::<policy_mgr_pcl_list>()];
const _: [(); 4] = [(); core::mem::align_of::<policy_mgr_pcl_list>()];

// kernel-abi | clang sizeof=2816 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct policy_mgr_psoc_priv_obj {
    _pad_0: [u8; 8],
    pub pdev: *mut wlan_objmgr_pdev, // offset=8
    _pad_1: [u8; 2800],
}
unsafe impl Sync for policy_mgr_psoc_priv_obj {}
const _: [(); 2816] = [(); core::mem::size_of::<policy_mgr_psoc_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<policy_mgr_psoc_priv_obj>()];
const _: [(); 8] = [(); core::mem::offset_of!(policy_mgr_psoc_priv_obj, pdev)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct psoc_cfr {
    pub psoc_obj: *mut wlan_objmgr_psoc, // offset=0
    pub is_cfr_capable: u8, // offset=8
    pub is_cfr_pdev_id_soc: u8, // offset=9
    pub is_cap_interval_mode_sel_support: u8, // offset=10
    pub is_mo_marking_support: u8, // offset=11
    pub is_aoa_for_rcc_support: u8, // offset=12
    _pad_0: [u8; 3],
}
unsafe impl Sync for psoc_cfr {}
const _: [(); 16] = [(); core::mem::size_of::<psoc_cfr>()];
const _: [(); 8] = [(); core::mem::align_of::<psoc_cfr>()];
const _: [(); 0] = [(); core::mem::offset_of!(psoc_cfr, psoc_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(psoc_cfr, is_cfr_capable)];
const _: [(); 9] = [(); core::mem::offset_of!(psoc_cfr, is_cfr_pdev_id_soc)];
const _: [(); 10] = [(); core::mem::offset_of!(psoc_cfr, is_cap_interval_mode_sel_support)];
const _: [(); 11] = [(); core::mem::offset_of!(psoc_cfr, is_mo_marking_support)];
const _: [(); 12] = [(); core::mem::offset_of!(psoc_cfr, is_aoa_for_rcc_support)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_evt {
    _pad_0: [u8; 37],
    pub force_set: bool, // offset=37
    _pad_1: [u8; 2],
}
unsafe impl Sync for qdf_evt {}
const _: [(); 40] = [(); core::mem::size_of::<qdf_evt>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_evt>()];
const _: [(); 37] = [(); core::mem::offset_of!(qdf_evt, force_set)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_list_s {
    pub anchor: list_head, // offset=0
    pub count: u32, // offset=16
    pub max_size: u32, // offset=20
}
unsafe impl Sync for qdf_list_s {}
const _: [(); 24] = [(); core::mem::size_of::<qdf_list_s>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_list_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(qdf_list_s, anchor)];
const _: [(); 16] = [(); core::mem::offset_of!(qdf_list_s, count)];
const _: [(); 20] = [(); core::mem::offset_of!(qdf_list_s, max_size)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_lock_s {
    _pad_0: [u8; 40],
}
unsafe impl Sync for qdf_lock_s {}
const _: [(); 40] = [(); core::mem::size_of::<qdf_lock_s>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_lock_s>()];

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

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_mc_timer_s {
    _pad_0: [u8; 144],
}
unsafe impl Sync for qdf_mc_timer_s {}
const _: [(); 144] = [(); core::mem::size_of::<qdf_mc_timer_s>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_mc_timer_s>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_mem_multi_page_t {
    _pad_0: [u8; 40],
}
unsafe impl Sync for qdf_mem_multi_page_t {}
const _: [(); 40] = [(); core::mem::size_of::<qdf_mem_multi_page_t>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_mem_multi_page_t>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qdf_notif_block {
    pub notif_block: notifier_block, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for qdf_notif_block {}
const _: [(); 32] = [(); core::mem::size_of::<qdf_notif_block>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_notif_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(qdf_notif_block, notif_block)];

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

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_runtime_lock {
    _pad_0: [u8; 8],
}
unsafe impl Sync for qdf_runtime_lock {}
const _: [(); 8] = [(); core::mem::size_of::<qdf_runtime_lock>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_runtime_lock>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_spinlock {
    _pad_0: [u8; 16],
}
unsafe impl Sync for qdf_spinlock {}
const _: [(); 16] = [(); core::mem::size_of::<qdf_spinlock>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_spinlock>()];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qdf_wake_lock {
    _pad_0: [u8; 200],
}
unsafe impl Sync for qdf_wake_lock {}
const _: [(); 200] = [(); core::mem::size_of::<qdf_wake_lock>()];
const _: [(); 8] = [(); core::mem::align_of::<qdf_wake_lock>()];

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

// kernel-abi | clang sizeof=360 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rchan {
    _pad_0: [u8; 360],
}
unsafe impl Sync for rchan {}
const _: [(); 360] = [(); core::mem::size_of::<rchan>()];
const _: [(); 8] = [(); core::mem::align_of::<rchan>()];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reg_dmn {
    pub reg_dmn: u16, // offset=0
    pub conformance_test_limit: u8, // offset=2
    _pad_0: [u8; 1],
}
unsafe impl Sync for reg_dmn {}
const _: [(); 4] = [(); core::mem::size_of::<reg_dmn>()];
const _: [(); 2] = [(); core::mem::align_of::<reg_dmn>()];
const _: [(); 0] = [(); core::mem::offset_of!(reg_dmn, reg_dmn)];
const _: [(); 2] = [(); core::mem::offset_of!(reg_dmn, conformance_test_limit)];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reg_dmn_pair {
    pub reg_dmn_pair: u16, // offset=0
    pub reg_dmn_5ghz: u16, // offset=2
    pub reg_dmn_2ghz: u16, // offset=4
    pub single_cc: u16, // offset=6
}
unsafe impl Sync for reg_dmn_pair {}
const _: [(); 8] = [(); core::mem::size_of::<reg_dmn_pair>()];
const _: [(); 2] = [(); core::mem::align_of::<reg_dmn_pair>()];
const _: [(); 0] = [(); core::mem::offset_of!(reg_dmn_pair, reg_dmn_pair)];
const _: [(); 2] = [(); core::mem::offset_of!(reg_dmn_pair, reg_dmn_5ghz)];
const _: [(); 4] = [(); core::mem::offset_of!(reg_dmn_pair, reg_dmn_2ghz)];
const _: [(); 6] = [(); core::mem::offset_of!(reg_dmn_pair, single_cc)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reg_dmn_tables {
    pub reg_dmn_pairs: *const reg_dmn_pair, // offset=0
    pub all_countries: *const country_code_to_reg_dmn, // offset=8
    pub reg_dmns: *const reg_dmn, // offset=16
    pub reg_dmn_pairs_cnt: u16, // offset=24
    pub all_countries_cnt: u16, // offset=26
    pub reg_dmns_cnt: u16, // offset=28
    _pad_0: [u8; 2],
}
unsafe impl Sync for reg_dmn_tables {}
const _: [(); 32] = [(); core::mem::size_of::<reg_dmn_tables>()];
const _: [(); 8] = [(); core::mem::align_of::<reg_dmn_tables>()];
const _: [(); 0] = [(); core::mem::offset_of!(reg_dmn_tables, reg_dmn_pairs)];
const _: [(); 8] = [(); core::mem::offset_of!(reg_dmn_tables, all_countries)];
const _: [(); 16] = [(); core::mem::offset_of!(reg_dmn_tables, reg_dmns)];
const _: [(); 24] = [(); core::mem::offset_of!(reg_dmn_tables, reg_dmn_pairs_cnt)];
const _: [(); 26] = [(); core::mem::offset_of!(reg_dmn_tables, all_countries_cnt)];
const _: [(); 28] = [(); core::mem::offset_of!(reg_dmn_tables, reg_dmns_cnt)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulatory {
    pub reg_domain: u32, // offset=0
    _pad_0: [u8; 4],
    pub country_code: u16, // offset=8
    pub alpha2: [u8; 3], // offset=10
    pub ctl_2g: u8, // offset=13
    pub ctl_5g: u8, // offset=14
    _pad_1: [u8; 1],
    pub regpair: *const core::ffi::c_void, // offset=16
    _pad_2: [u8; 8],
}
unsafe impl Sync for regulatory {}
const _: [(); 32] = [(); core::mem::size_of::<regulatory>()];
const _: [(); 8] = [(); core::mem::align_of::<regulatory>()];
const _: [(); 0] = [(); core::mem::offset_of!(regulatory, reg_domain)];
const _: [(); 8] = [(); core::mem::offset_of!(regulatory, country_code)];
const _: [(); 10] = [(); core::mem::offset_of!(regulatory, alpha2)];
const _: [(); 13] = [(); core::mem::offset_of!(regulatory, ctl_2g)];
const _: [(); 14] = [(); core::mem::offset_of!(regulatory, ctl_5g)];
const _: [(); 16] = [(); core::mem::offset_of!(regulatory, regpair)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulatory_channel {
    pub center_freq: u32, // offset=0
    _pad_0: [u8; 4],
    pub state: u32, // offset=8
    pub chan_flags: u32, // offset=12
    _pad_1: [u8; 20],
}
unsafe impl Sync for regulatory_channel {}
const _: [(); 36] = [(); core::mem::size_of::<regulatory_channel>()];
const _: [(); 4] = [(); core::mem::align_of::<regulatory_channel>()];
const _: [(); 0] = [(); core::mem::offset_of!(regulatory_channel, center_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(regulatory_channel, state)];
const _: [(); 12] = [(); core::mem::offset_of!(regulatory_channel, chan_flags)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct reject_ap_info {
    pub bssid: qdf_mac_addr, // offset=0
    _pad_0: [u8; 82],
    pub reject_ap_type: u32, // offset=88
    pub reject_reason: u32, // offset=92
    pub source: u32, // offset=96
    _pad_1: [u8; 4],
}
unsafe impl Sync for reject_ap_info {}
const _: [(); 104] = [(); core::mem::size_of::<reject_ap_info>()];
const _: [(); 8] = [(); core::mem::align_of::<reject_ap_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(reject_ap_info, bssid)];
const _: [(); 88] = [(); core::mem::offset_of!(reject_ap_info, reject_ap_type)];
const _: [(); 92] = [(); core::mem::offset_of!(reject_ap_info, reject_reason)];
const _: [(); 96] = [(); core::mem::offset_of!(reject_ap_info, source)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rnr_chan_weight {
    pub chan_freq: u32, // offset=0
    pub weight: u32, // offset=4
    pub phymode: u32, // offset=8
    pub flags: u32, // offset=12
}
unsafe impl Sync for rnr_chan_weight {}
const _: [(); 16] = [(); core::mem::size_of::<rnr_chan_weight>()];
const _: [(); 4] = [(); core::mem::align_of::<rnr_chan_weight>()];
const _: [(); 0] = [(); core::mem::offset_of!(rnr_chan_weight, chan_freq)];
const _: [(); 4] = [(); core::mem::offset_of!(rnr_chan_weight, weight)];
const _: [(); 8] = [(); core::mem::offset_of!(rnr_chan_weight, phymode)];
const _: [(); 12] = [(); core::mem::offset_of!(rnr_chan_weight, flags)];

// kernel-abi | clang sizeof=2816 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct roam_offload_synch_ind {
    _pad_0: [u8; 13],
    pub roamed_vdev_id: u8, // offset=13
    _pad_1: [u8; 42],
    pub auth_status: u32, // offset=56
    _pad_2: [u8; 4],
    pub chan_freq: u32, // offset=64
    _pad_3: [u8; 2429],
    pub num_setup_links: u8, // offset=2497
    _pad_4: [u8; 2],
    pub ml_link: [ml_setup_link_param; 3], // offset=2500
    _pad_5: [u8; 160],
}
unsafe impl Sync for roam_offload_synch_ind {}
const _: [(); 2816] = [(); core::mem::size_of::<roam_offload_synch_ind>()];
const _: [(); 8] = [(); core::mem::align_of::<roam_offload_synch_ind>()];
const _: [(); 13] = [(); core::mem::offset_of!(roam_offload_synch_ind, roamed_vdev_id)];
const _: [(); 56] = [(); core::mem::offset_of!(roam_offload_synch_ind, auth_status)];
const _: [(); 64] = [(); core::mem::offset_of!(roam_offload_synch_ind, chan_freq)];
const _: [(); 2497] = [(); core::mem::offset_of!(roam_offload_synch_ind, num_setup_links)];
const _: [(); 2500] = [(); core::mem::offset_of!(roam_offload_synch_ind, ml_link)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct roam_scan_candidate_frame {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub frame_length: u32, // offset=4
    pub frame: *mut u8, // offset=8
    pub rssi: i32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for roam_scan_candidate_frame {}
const _: [(); 24] = [(); core::mem::size_of::<roam_scan_candidate_frame>()];
const _: [(); 8] = [(); core::mem::align_of::<roam_scan_candidate_frame>()];
const _: [(); 0] = [(); core::mem::offset_of!(roam_scan_candidate_frame, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(roam_scan_candidate_frame, frame_length)];
const _: [(); 8] = [(); core::mem::offset_of!(roam_scan_candidate_frame, frame)];
const _: [(); 16] = [(); core::mem::offset_of!(roam_scan_candidate_frame, rssi)];

// kernel-abi | clang sizeof=1328 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rso_config {
    _pad_0: [u8; 40],
    pub orig_sec_info: security_info, // offset=40
    _pad_1: [u8; 120],
    pub assoc_ie: element_info, // offset=184
    _pad_2: [u8; 1128],
}
unsafe impl Sync for rso_config {}
const _: [(); 1328] = [(); core::mem::size_of::<rso_config>()];
const _: [(); 8] = [(); core::mem::align_of::<rso_config>()];
const _: [(); 40] = [(); core::mem::offset_of!(rso_config, orig_sec_info)];
const _: [(); 184] = [(); core::mem::offset_of!(rso_config, assoc_ie)];

// kernel-abi | clang sizeof=188 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rso_config_params {
    _pad_0: [u8; 156],
    pub neighbor_report_offload: cm_roam_neighbor_report_offload_params, // offset=156
}
unsafe impl Sync for rso_config_params {}
const _: [(); 188] = [(); core::mem::size_of::<rso_config_params>()];
const _: [(); 4] = [(); core::mem::align_of::<rso_config_params>()];
const _: [(); 156] = [(); core::mem::offset_of!(rso_config_params, neighbor_report_offload)];

// kernel-abi | clang sizeof=20 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sDot11fIEWMMParams {
    pub present: u8, // offset=0
    _pad_0: [u8; 5],
    pub acbe_txoplimit: u16, // offset=6
    _pad_1: [u8; 2],
    pub acbk_txoplimit: u16, // offset=10
    _pad_2: [u8; 2],
    pub acvi_txoplimit: u16, // offset=14
    _pad_3: [u8; 2],
    pub acvo_txoplimit: u16, // offset=18
}
unsafe impl Sync for sDot11fIEWMMParams {}
impl sDot11fIEWMMParams {
    #[inline(always)]
    pub const unsafe fn __bf_get_acbe_aci(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acbe_aci(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(4);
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
    #[inline(always)]
    pub const unsafe fn __bf_get_acbe_acm(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acbe_acm(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(4);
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
    pub const unsafe fn __bf_get_acbe_acwmax(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acbe_acwmax(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(5);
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
    pub const unsafe fn __bf_get_acbe_acwmin(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(5);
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
    pub const unsafe fn __bf_set_acbe_acwmin(this: *mut Self, __val: u8) {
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
    pub const unsafe fn __bf_get_acbe_aifsn(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(4);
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
    pub const unsafe fn __bf_set_acbe_aifsn(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(4);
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
    pub const unsafe fn __bf_get_acbk_aci(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acbk_aci(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(8);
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
    #[inline(always)]
    pub const unsafe fn __bf_get_acbk_acm(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acbk_acm(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(8);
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
    pub const unsafe fn __bf_get_acbk_acwmax(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acbk_acwmax(this: *mut Self, __val: u8) {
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
    pub const unsafe fn __bf_get_acbk_acwmin(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(9);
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
    pub const unsafe fn __bf_set_acbk_acwmin(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(9);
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
    pub const unsafe fn __bf_get_acbk_aifsn(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(8);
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
    pub const unsafe fn __bf_set_acbk_aifsn(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(8);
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
    pub const unsafe fn __bf_get_acvi_aci(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acvi_aci(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(12);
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
    #[inline(always)]
    pub const unsafe fn __bf_get_acvi_acm(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acvi_acm(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(12);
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
    pub const unsafe fn __bf_get_acvi_acwmax(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acvi_acwmax(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(13);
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
    pub const unsafe fn __bf_get_acvi_acwmin(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(13);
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
    pub const unsafe fn __bf_set_acvi_acwmin(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(13);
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
    pub const unsafe fn __bf_get_acvi_aifsn(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(12);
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
    pub const unsafe fn __bf_set_acvi_aifsn(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(12);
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
    pub const unsafe fn __bf_get_acvo_aci(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(16);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acvo_aci(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(16);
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
    #[inline(always)]
    pub const unsafe fn __bf_get_acvo_acm(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(16);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acvo_acm(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(16);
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
    pub const unsafe fn __bf_get_acvo_acwmax(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(17);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acvo_acwmax(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(17);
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
    pub const unsafe fn __bf_get_acvo_acwmin(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(17);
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
    pub const unsafe fn __bf_set_acvo_acwmin(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(17);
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
    pub const unsafe fn __bf_get_acvo_aifsn(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(16);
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
    pub const unsafe fn __bf_set_acvo_aifsn(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(16);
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
    pub const unsafe fn __bf_get_unused1(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(4);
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
    pub const unsafe fn __bf_set_unused1(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(4);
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
    pub const unsafe fn __bf_get_unused2(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(8);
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
    pub const unsafe fn __bf_set_unused2(this: *mut Self, __val: u8) {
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
    pub const unsafe fn __bf_get_unused3(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(12);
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
    pub const unsafe fn __bf_set_unused3(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(12);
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
    pub const unsafe fn __bf_get_unused4(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(16);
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
    pub const unsafe fn __bf_set_unused4(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(16);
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
const _: [(); 20] = [(); core::mem::size_of::<sDot11fIEWMMParams>()];
const _: [(); 2] = [(); core::mem::align_of::<sDot11fIEWMMParams>()];
const _: [(); 0] = [(); core::mem::offset_of!(sDot11fIEWMMParams, present)];
const _: [(); 6] = [(); core::mem::offset_of!(sDot11fIEWMMParams, acbe_txoplimit)];
const _: [(); 10] = [(); core::mem::offset_of!(sDot11fIEWMMParams, acbk_txoplimit)];
const _: [(); 14] = [(); core::mem::offset_of!(sDot11fIEWMMParams, acvi_txoplimit)];
const _: [(); 18] = [(); core::mem::offset_of!(sDot11fIEWMMParams, acvo_txoplimit)];

// kernel-abi | clang sizeof=1 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct sSirMacAciAifsn {
    _pad_0: [u8; 1],
}
unsafe impl Sync for sSirMacAciAifsn {}
impl sSirMacAciAifsn {
    #[inline(always)]
    pub const unsafe fn __bf_get_aci(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 2) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_aci(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(0);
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
    #[inline(always)]
    pub const unsafe fn __bf_get_acm(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_acm(this: *mut Self, __val: u8) {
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
    pub const unsafe fn __bf_get_aifsn(this: *const Self) -> u8 {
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
    pub const unsafe fn __bf_set_aifsn(this: *mut Self, __val: u8) {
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
    pub const unsafe fn __bf_get_rsvd(this: *const Self) -> u8 {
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
    pub const unsafe fn __bf_set_rsvd(this: *mut Self, __val: u8) {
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
const _: [(); 1] = [(); core::mem::size_of::<sSirMacAciAifsn>()];
const _: [(); 1] = [(); core::mem::align_of::<sSirMacAciAifsn>()];

// kernel-abi | clang sizeof=1 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct sSirMacCW {
    _pad_0: [u8; 1],
}
unsafe impl Sync for sSirMacCW {}
impl sSirMacCW {
    #[inline(always)]
    pub const unsafe fn __bf_get_max(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_max(this: *mut Self, __val: u8) {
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
    pub const unsafe fn __bf_get_min(this: *const Self) -> u8 {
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
    pub const unsafe fn __bf_set_min(this: *mut Self, __val: u8) {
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
const _: [(); 1] = [(); core::mem::size_of::<sSirMacCW>()];
const _: [(); 1] = [(); core::mem::align_of::<sSirMacCW>()];

// kernel-abi | clang sizeof=5 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct sSirMacEdcaParamRecord {
    pub aci: sSirMacAciAifsn, // offset=0
    pub cw: sSirMacCW, // offset=1
    pub txoplimit: u16, // offset=2
    pub no_ack: u8, // offset=4
}
unsafe impl Sync for sSirMacEdcaParamRecord {}
const _: [(); 5] = [(); core::mem::size_of::<sSirMacEdcaParamRecord>()];
const _: [(); 1] = [(); core::mem::align_of::<sSirMacEdcaParamRecord>()];
const _: [(); 0] = [(); core::mem::offset_of!(sSirMacEdcaParamRecord, aci)];
const _: [(); 1] = [(); core::mem::offset_of!(sSirMacEdcaParamRecord, cw)];
const _: [(); 2] = [(); core::mem::offset_of!(sSirMacEdcaParamRecord, txoplimit)];
const _: [(); 4] = [(); core::mem::offset_of!(sSirMacEdcaParamRecord, no_ack)];

// kernel-abi | clang sizeof=2080 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scan_cache_entry {
    _pad_0: [u8; 68],
    pub bcn_int: u16, // offset=68
    _pad_1: [u8; 1122],
    pub channel: channel_info, // offset=1192
    _pad_2: [u8; 112],
    pub ie_list: ie_list, // offset=1328
    _pad_3: [u8; 24],
    pub ml_info: ml_info, // offset=1912
    _pad_4: [u8; 8],
}
unsafe impl Sync for scan_cache_entry {}
const _: [(); 2080] = [(); core::mem::size_of::<scan_cache_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<scan_cache_entry>()];
const _: [(); 68] = [(); core::mem::offset_of!(scan_cache_entry, bcn_int)];
const _: [(); 1192] = [(); core::mem::offset_of!(scan_cache_entry, channel)];
const _: [(); 1328] = [(); core::mem::offset_of!(scan_cache_entry, ie_list)];
const _: [(); 1912] = [(); core::mem::offset_of!(scan_cache_entry, ml_info)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scan_cache_node {
    _pad_0: [u8; 24],
    pub entry: *mut scan_cache_entry, // offset=24
}
unsafe impl Sync for scan_cache_node {}
const _: [(); 32] = [(); core::mem::size_of::<scan_cache_node>()];
const _: [(); 8] = [(); core::mem::align_of::<scan_cache_node>()];
const _: [(); 24] = [(); core::mem::offset_of!(scan_cache_node, entry)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct scan_cancel_param {
    _pad_0: [u8; 20],
}
unsafe impl Sync for scan_cancel_param {}
const _: [(); 20] = [(); core::mem::size_of::<scan_cancel_param>()];
const _: [(); 4] = [(); core::mem::align_of::<scan_cancel_param>()];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct scan_default_params {
    _pad_0: [u8; 140],
    pub scan_mode_6g: u32, // offset=140
    pub duty_cycle_6ghz: u8, // offset=144
    _pad_1: [u8; 47],
}
unsafe impl Sync for scan_default_params {}
const _: [(); 192] = [(); core::mem::size_of::<scan_default_params>()];
const _: [(); 8] = [(); core::mem::align_of::<scan_default_params>()];
const _: [(); 140] = [(); core::mem::offset_of!(scan_default_params, scan_mode_6g)];
const _: [(); 144] = [(); core::mem::offset_of!(scan_default_params, duty_cycle_6ghz)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct scan_event {
    pub vdev_id: u32, // offset=0
    _pad_0: [u8; 44],
}
unsafe impl Sync for scan_event {}
const _: [(); 48] = [(); core::mem::size_of::<scan_event>()];
const _: [(); 8] = [(); core::mem::align_of::<scan_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(scan_event, vdev_id)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scan_event_info {
    _pad_0: [u8; 8],
    pub event: scan_event, // offset=8
}
unsafe impl Sync for scan_event_info {}
const _: [(); 56] = [(); core::mem::size_of::<scan_event_info>()];
const _: [(); 8] = [(); core::mem::align_of::<scan_event_info>()];
const _: [(); 8] = [(); core::mem::offset_of!(scan_event_info, event)];

// kernel-abi | clang sizeof=728 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct scan_filter {
    _pad_0: [u8; 16],
    pub num_of_bssid: u8, // offset=16
    _pad_1: [u8; 53],
    pub bssid_list: [qdf_mac_addr; 5], // offset=70
    _pad_2: [u8; 628],
}
unsafe impl Sync for scan_filter {}
const _: [(); 728] = [(); core::mem::size_of::<scan_filter>()];
const _: [(); 8] = [(); core::mem::align_of::<scan_filter>()];
const _: [(); 16] = [(); core::mem::offset_of!(scan_filter, num_of_bssid)];
const _: [(); 70] = [(); core::mem::offset_of!(scan_filter, bssid_list)];

// kernel-abi | clang sizeof=2280 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct scan_req_params {
    _pad_0: [u8; 20],
    pub scan_type: u32, // offset=20
    _pad_1: [u8; 88],
    pub chan_list: chan_list, // offset=112
    _pad_2: [u8; 728],
    pub num_hint_s_ssid: u32, // offset=2068
    pub num_hint_bssid: u32, // offset=2072
    pub hint_s_ssid: [hint_short_ssid; 10], // offset=2076
    pub hint_bssid: [hint_bssid; 10], // offset=2156
    _pad_3: [u8; 4],
}
unsafe impl Sync for scan_req_params {}
impl scan_req_params {
    #[inline(always)]
    pub const unsafe fn __bf_get_scan_policy_colocated_6ghz(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(88);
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
    pub const unsafe fn __bf_set_scan_policy_colocated_6ghz(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(88);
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
const _: [(); 2280] = [(); core::mem::size_of::<scan_req_params>()];
const _: [(); 8] = [(); core::mem::align_of::<scan_req_params>()];
const _: [(); 20] = [(); core::mem::offset_of!(scan_req_params, scan_type)];
const _: [(); 112] = [(); core::mem::offset_of!(scan_req_params, chan_list)];
const _: [(); 2068] = [(); core::mem::offset_of!(scan_req_params, num_hint_s_ssid)];
const _: [(); 2072] = [(); core::mem::offset_of!(scan_req_params, num_hint_bssid)];
const _: [(); 2076] = [(); core::mem::offset_of!(scan_req_params, hint_s_ssid)];
const _: [(); 2156] = [(); core::mem::offset_of!(scan_req_params, hint_bssid)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct scan_rnr_info {
    _pad_0: [u8; 8],
    pub short_ssid: u32, // offset=8
    pub bssid: qdf_mac_addr, // offset=12
    _pad_1: [u8; 6],
}
unsafe impl Sync for scan_rnr_info {}
const _: [(); 24] = [(); core::mem::size_of::<scan_rnr_info>()];
const _: [(); 8] = [(); core::mem::align_of::<scan_rnr_info>()];
const _: [(); 8] = [(); core::mem::offset_of!(scan_rnr_info, short_ssid)];
const _: [(); 12] = [(); core::mem::offset_of!(scan_rnr_info, bssid)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scan_rnr_node {
    _pad_0: [u8; 16],
    pub entry: scan_rnr_info, // offset=16
}
unsafe impl Sync for scan_rnr_node {}
const _: [(); 40] = [(); core::mem::size_of::<scan_rnr_node>()];
const _: [(); 8] = [(); core::mem::align_of::<scan_rnr_node>()];
const _: [(); 16] = [(); core::mem::offset_of!(scan_rnr_node, entry)];

// kernel-abi | clang sizeof=2288 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scan_start_request {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub scan_req: scan_req_params, // offset=8
}
unsafe impl Sync for scan_start_request {}
const _: [(); 2288] = [(); core::mem::size_of::<scan_start_request>()];
const _: [(); 8] = [(); core::mem::align_of::<scan_start_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(scan_start_request, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(scan_start_request, scan_req)];

// kernel-abi | clang sizeof=784 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct scheduler_ctx {
    _pad_0: [u8; 784],
}
unsafe impl Sync for scheduler_ctx {}
const _: [(); 784] = [(); core::mem::size_of::<scheduler_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<scheduler_ctx>()];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scheduler_msg {
    pub r#type: u16, // offset=0
    _pad_0: [u8; 2],
    pub bodyval: u32, // offset=4
    pub bodyptr: *mut core::ffi::c_void, // offset=8
    pub callback: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>, // offset=16
    pub flush_callback: Option<unsafe extern "C" fn(*mut scheduler_msg) -> u32>, // offset=24
    _pad_1: [u8; 16],
}
unsafe impl Sync for scheduler_msg {}
const _: [(); 48] = [(); core::mem::size_of::<scheduler_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<scheduler_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(scheduler_msg, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(scheduler_msg, bodyval)];
const _: [(); 8] = [(); core::mem::offset_of!(scheduler_msg, bodyptr)];
const _: [(); 16] = [(); core::mem::offset_of!(scheduler_msg, callback)];
const _: [(); 24] = [(); core::mem::offset_of!(scheduler_msg, flush_callback)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct security_info {
    pub authmodeset: u32, // offset=0
    pub key_mgmt: u32, // offset=4
    pub ucastcipherset: u32, // offset=8
    pub mcastcipherset: u32, // offset=12
    pub mgmtcipherset: u32, // offset=16
    pub rsn_caps: u16, // offset=20
    _pad_0: [u8; 2],
}
unsafe impl Sync for security_info {}
const _: [(); 24] = [(); core::mem::size_of::<security_info>()];
const _: [(); 4] = [(); core::mem::align_of::<security_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(security_info, authmodeset)];
const _: [(); 4] = [(); core::mem::offset_of!(security_info, key_mgmt)];
const _: [(); 8] = [(); core::mem::offset_of!(security_info, ucastcipherset)];
const _: [(); 12] = [(); core::mem::offset_of!(security_info, mcastcipherset)];
const _: [(); 16] = [(); core::mem::offset_of!(security_info, mgmtcipherset)];
const _: [(); 20] = [(); core::mem::offset_of!(security_info, rsn_caps)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct set_elna_bypass_request {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub elna_mode: u32, // offset=4
}
unsafe impl Sync for set_elna_bypass_request {}
const _: [(); 8] = [(); core::mem::size_of::<set_elna_bypass_request>()];
const _: [(); 4] = [(); core::mem::align_of::<set_elna_bypass_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(set_elna_bypass_request, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(set_elna_bypass_request, elna_mode)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct set_link_req {
    pub mode: u32, // offset=0
    pub reason: u32, // offset=4
    pub force_active_bitmap: u16, // offset=8
    pub force_inactive_bitmap: u16, // offset=10
    pub force_active_num: u8, // offset=12
    _pad_0: [u8; 1],
    pub force_active_num_bitmap: u16, // offset=14
    pub force_inactive_num: u8, // offset=16
    _pad_1: [u8; 1],
    pub force_inactive_num_bitmap: u16, // offset=18
}
unsafe impl Sync for set_link_req {}
const _: [(); 20] = [(); core::mem::size_of::<set_link_req>()];
const _: [(); 4] = [(); core::mem::align_of::<set_link_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(set_link_req, mode)];
const _: [(); 4] = [(); core::mem::offset_of!(set_link_req, reason)];
const _: [(); 8] = [(); core::mem::offset_of!(set_link_req, force_active_bitmap)];
const _: [(); 10] = [(); core::mem::offset_of!(set_link_req, force_inactive_bitmap)];
const _: [(); 12] = [(); core::mem::offset_of!(set_link_req, force_active_num)];
const _: [(); 14] = [(); core::mem::offset_of!(set_link_req, force_active_num_bitmap)];
const _: [(); 16] = [(); core::mem::offset_of!(set_link_req, force_inactive_num)];
const _: [(); 18] = [(); core::mem::offset_of!(set_link_req, force_inactive_num_bitmap)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct shutdown_notifier {
    pub list: list_head, // offset=0
    pub cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=16
    pub r#priv: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for shutdown_notifier {}
const _: [(); 32] = [(); core::mem::size_of::<shutdown_notifier>()];
const _: [(); 8] = [(); core::mem::align_of::<shutdown_notifier>()];
const _: [(); 0] = [(); core::mem::offset_of!(shutdown_notifier, list)];
const _: [(); 16] = [(); core::mem::offset_of!(shutdown_notifier, cb)];
const _: [(); 24] = [(); core::mem::offset_of!(shutdown_notifier, r#priv)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 40],
    pub cb: [u8; 48], // offset=40
    _pad_1: [u8; 120],
    pub data: *mut u8, // offset=208
    _pad_2: [u8; 16],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];
const _: [(); 40] = [(); core::mem::offset_of!(sk_buff, cb)];
const _: [(); 208] = [(); core::mem::offset_of!(sk_buff, data)];

// kernel-abi | clang sizeof=800 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sock {
    _pad_0: [u8; 800],
}
unsafe impl Sync for sock {}
const _: [(); 800] = [(); core::mem::size_of::<sock>()];
const _: [(); 8] = [(); core::mem::align_of::<sock>()];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_buffer_cb {
    pub get_sbuff: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32, u32) -> *mut core::ffi::c_void>, // offset=0
    pub send_bcast: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> i32>, // offset=8
    pub send_unicast: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> i32>, // offset=16
    pub free_sbuff: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32)>, // offset=24
    pub convert_to_nl_ch_width: Option<unsafe extern "C" fn(u32) -> u32>, // offset=32
    pub convert_to_phy_ch_width: Option<unsafe extern "C" fn(u32) -> u32>, // offset=40
    pub reset_transport_channel: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>, // offset=48
    pub get_buff_size: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut u32) -> u32>, // offset=56
}
unsafe impl Sync for spectral_buffer_cb {}
const _: [(); 64] = [(); core::mem::size_of::<spectral_buffer_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<spectral_buffer_cb>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_buffer_cb, get_sbuff)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_buffer_cb, send_bcast)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_buffer_cb, send_unicast)];
const _: [(); 24] = [(); core::mem::offset_of!(spectral_buffer_cb, free_sbuff)];
const _: [(); 32] = [(); core::mem::offset_of!(spectral_buffer_cb, convert_to_nl_ch_width)];
const _: [(); 40] = [(); core::mem::offset_of!(spectral_buffer_cb, convert_to_phy_ch_width)];
const _: [(); 48] = [(); core::mem::offset_of!(spectral_buffer_cb, reset_transport_channel)];
const _: [(); 56] = [(); core::mem::offset_of!(spectral_buffer_cb, get_buff_size)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_capabilities_event_params {
    pub num_sscan_bw_caps: u8, // offset=0
    pub num_fft_size_caps: u8, // offset=1
}
unsafe impl Sync for spectral_capabilities_event_params {}
const _: [(); 2] = [(); core::mem::size_of::<spectral_capabilities_event_params>()];
const _: [(); 1] = [(); core::mem::align_of::<spectral_capabilities_event_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_capabilities_event_params, num_sscan_bw_caps)];
const _: [(); 1] = [(); core::mem::offset_of!(spectral_capabilities_event_params, num_fft_size_caps)];

// kernel-abi | clang sizeof=48 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_caps {
    pub phydiag_cap: u8, // offset=0
    pub radar_cap: u8, // offset=1
    pub spectral_cap: u8, // offset=2
    pub advncd_spectral_cap: u8, // offset=3
    pub hw_gen: u32, // offset=4
    pub is_scaling_params_populated: bool, // offset=8
    _pad_0: [u8; 1],
    pub formula_id: u16, // offset=10
    pub low_level_offset: i16, // offset=12
    pub high_level_offset: i16, // offset=14
    pub rssi_thr: i16, // offset=16
    pub default_agc_max_gain: u8, // offset=18
    pub agile_spectral_cap: bool, // offset=19
    pub agile_spectral_cap_160: bool, // offset=20
    pub agile_spectral_cap_80p80: bool, // offset=21
    pub agile_spectral_cap_320: bool, // offset=22
    _pad_1: [u8; 1],
    pub num_detectors_20mhz: u32, // offset=24
    pub num_detectors_40mhz: u32, // offset=28
    pub num_detectors_80mhz: u32, // offset=32
    pub num_detectors_160mhz: u32, // offset=36
    pub num_detectors_80p80mhz: u32, // offset=40
    pub num_detectors_320mhz: u32, // offset=44
}
unsafe impl Sync for spectral_caps {}
const _: [(); 48] = [(); core::mem::size_of::<spectral_caps>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_caps>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_caps, phydiag_cap)];
const _: [(); 1] = [(); core::mem::offset_of!(spectral_caps, radar_cap)];
const _: [(); 2] = [(); core::mem::offset_of!(spectral_caps, spectral_cap)];
const _: [(); 3] = [(); core::mem::offset_of!(spectral_caps, advncd_spectral_cap)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_caps, hw_gen)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_caps, is_scaling_params_populated)];
const _: [(); 10] = [(); core::mem::offset_of!(spectral_caps, formula_id)];
const _: [(); 12] = [(); core::mem::offset_of!(spectral_caps, low_level_offset)];
const _: [(); 14] = [(); core::mem::offset_of!(spectral_caps, high_level_offset)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_caps, rssi_thr)];
const _: [(); 18] = [(); core::mem::offset_of!(spectral_caps, default_agc_max_gain)];
const _: [(); 19] = [(); core::mem::offset_of!(spectral_caps, agile_spectral_cap)];
const _: [(); 20] = [(); core::mem::offset_of!(spectral_caps, agile_spectral_cap_160)];
const _: [(); 21] = [(); core::mem::offset_of!(spectral_caps, agile_spectral_cap_80p80)];
const _: [(); 22] = [(); core::mem::offset_of!(spectral_caps, agile_spectral_cap_320)];
const _: [(); 24] = [(); core::mem::offset_of!(spectral_caps, num_detectors_20mhz)];
const _: [(); 28] = [(); core::mem::offset_of!(spectral_caps, num_detectors_40mhz)];
const _: [(); 32] = [(); core::mem::offset_of!(spectral_caps, num_detectors_80mhz)];
const _: [(); 36] = [(); core::mem::offset_of!(spectral_caps, num_detectors_160mhz)];
const _: [(); 40] = [(); core::mem::offset_of!(spectral_caps, num_detectors_80p80mhz)];
const _: [(); 44] = [(); core::mem::offset_of!(spectral_caps, num_detectors_320mhz)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spectral_classifier_params {
    pub spectral_20_40_mode: i32, // offset=0
    pub spectral_dc_index: i32, // offset=4
    pub spectral_dc_in_mhz: i32, // offset=8
    pub upper_chan_in_mhz: i32, // offset=12
    pub lower_chan_in_mhz: i32, // offset=16
}
unsafe impl Sync for spectral_classifier_params {}
const _: [(); 20] = [(); core::mem::size_of::<spectral_classifier_params>()];
const _: [(); 1] = [(); core::mem::align_of::<spectral_classifier_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_classifier_params, spectral_20_40_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_classifier_params, spectral_dc_index)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_classifier_params, spectral_dc_in_mhz)];
const _: [(); 12] = [(); core::mem::offset_of!(spectral_classifier_params, upper_chan_in_mhz)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_classifier_params, lower_chan_in_mhz)];

// kernel-abi | clang sizeof=80 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_config {
    pub ss_fft_period: u16, // offset=0
    pub ss_period: u16, // offset=2
    pub ss_recapture: u16, // offset=4
    pub ss_count: u16, // offset=6
    pub ss_short_report: u16, // offset=8
    _pad_0: [u8; 2],
    pub ss_spectral_pri: u16, // offset=12
    pub ss_fft_size: u16, // offset=14
    pub ss_gc_ena: u16, // offset=16
    pub ss_restart_ena: u16, // offset=18
    pub ss_noise_floor_ref: u16, // offset=20
    pub ss_init_delay: u16, // offset=22
    pub ss_nb_tone_thr: u16, // offset=24
    pub ss_str_bin_thr: u16, // offset=26
    pub ss_wb_rpt_mode: u16, // offset=28
    pub ss_rssi_rpt_mode: u16, // offset=30
    pub ss_rssi_thr: u16, // offset=32
    pub ss_pwr_format: u16, // offset=34
    pub ss_rpt_mode: u16, // offset=36
    pub ss_bin_scale: u16, // offset=38
    pub ss_dbm_adj: u16, // offset=40
    pub ss_chn_mask: u16, // offset=42
    _pad_1: [u8; 16],
    pub ss_frequency: spectral_config_frequency, // offset=60
    pub ss_bandwidth: u16, // offset=68
    _pad_2: [u8; 6],
    pub ss_completion_timeout: u32, // offset=76
}
unsafe impl Sync for spectral_config {}
const _: [(); 80] = [(); core::mem::size_of::<spectral_config>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_config, ss_fft_period)];
const _: [(); 2] = [(); core::mem::offset_of!(spectral_config, ss_period)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_config, ss_recapture)];
const _: [(); 6] = [(); core::mem::offset_of!(spectral_config, ss_count)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_config, ss_short_report)];
const _: [(); 12] = [(); core::mem::offset_of!(spectral_config, ss_spectral_pri)];
const _: [(); 14] = [(); core::mem::offset_of!(spectral_config, ss_fft_size)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_config, ss_gc_ena)];
const _: [(); 18] = [(); core::mem::offset_of!(spectral_config, ss_restart_ena)];
const _: [(); 20] = [(); core::mem::offset_of!(spectral_config, ss_noise_floor_ref)];
const _: [(); 22] = [(); core::mem::offset_of!(spectral_config, ss_init_delay)];
const _: [(); 24] = [(); core::mem::offset_of!(spectral_config, ss_nb_tone_thr)];
const _: [(); 26] = [(); core::mem::offset_of!(spectral_config, ss_str_bin_thr)];
const _: [(); 28] = [(); core::mem::offset_of!(spectral_config, ss_wb_rpt_mode)];
const _: [(); 30] = [(); core::mem::offset_of!(spectral_config, ss_rssi_rpt_mode)];
const _: [(); 32] = [(); core::mem::offset_of!(spectral_config, ss_rssi_thr)];
const _: [(); 34] = [(); core::mem::offset_of!(spectral_config, ss_pwr_format)];
const _: [(); 36] = [(); core::mem::offset_of!(spectral_config, ss_rpt_mode)];
const _: [(); 38] = [(); core::mem::offset_of!(spectral_config, ss_bin_scale)];
const _: [(); 40] = [(); core::mem::offset_of!(spectral_config, ss_dbm_adj)];
const _: [(); 42] = [(); core::mem::offset_of!(spectral_config, ss_chn_mask)];
const _: [(); 60] = [(); core::mem::offset_of!(spectral_config, ss_frequency)];
const _: [(); 68] = [(); core::mem::offset_of!(spectral_config, ss_bandwidth)];
const _: [(); 76] = [(); core::mem::offset_of!(spectral_config, ss_completion_timeout)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_config_frequency {
    pub cfreq1: u32, // offset=0
    pub cfreq2: u32, // offset=4
}
unsafe impl Sync for spectral_config_frequency {}
const _: [(); 8] = [(); core::mem::size_of::<spectral_config_frequency>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_config_frequency>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_config_frequency, cfreq1)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_config_frequency, cfreq2)];

// kernel-abi | clang sizeof=240 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_context {
    pub psoc_obj: *mut wlan_objmgr_psoc, // offset=0
    pub psoc_target_handle: *mut core::ffi::c_void, // offset=8
    pub legacy_cbacks: spectral_legacy_cbacks, // offset=16
    pub sptrlc_spectral_control: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_cp_request) -> u32>, // offset=48
    pub sptrlc_ucfg_phyerr_config: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> i32>, // offset=56
    pub sptrlc_pdev_spectral_init: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> *mut core::ffi::c_void>, // offset=64
    pub sptrlc_pdev_spectral_deinit: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev)>, // offset=72
    pub sptrlc_psoc_spectral_init: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> *mut core::ffi::c_void>, // offset=80
    pub sptrlc_psoc_spectral_deinit: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc)>, // offset=88
    pub sptrlc_set_spectral_config: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *const spectral_cp_param, u32, *mut u32) -> u32>, // offset=96
    pub sptrlc_get_spectral_config: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_config, u32) -> u32>, // offset=104
    pub sptrlc_start_spectral_scan: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u8, u32, *mut u32) -> u32>, // offset=112
    pub sptrlc_stop_spectral_scan: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32, *mut u32) -> u32>, // offset=120
    pub sptrlc_is_spectral_active: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> bool>, // offset=128
    pub sptrlc_is_spectral_enabled: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> bool>, // offset=136
    pub sptrlc_set_debug_level: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> u32>, // offset=144
    pub sptrlc_get_debug_level: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>, // offset=152
    pub sptrlc_get_spectral_capinfo: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_caps) -> u32>, // offset=160
    pub sptrlc_get_spectral_diagstats: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_diag_stats) -> u32>, // offset=168
    pub sptrlc_register_spectral_wmi_ops: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut spectral_wmi_ops) -> u32>, // offset=176
    pub sptrlc_register_spectral_tgt_ops: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut spectral_tgt_ops) -> u32>, // offset=184
    pub sptrlc_register_buffer_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_buffer_cb)>, // offset=192
    pub sptrlc_use_broadcast: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, bool) -> u32>, // offset=200
    pub sptrlc_deregister_buffer_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev)>, // offset=208
    pub sptrlc_process_spectral_report: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> i32>, // offset=216
    pub sptrlc_set_dma_debug: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32, bool) -> u32>, // offset=224
    pub sptrlc_scan_complete_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_scan_event) -> u32>, // offset=232
}
unsafe impl Sync for spectral_context {}
const _: [(); 240] = [(); core::mem::size_of::<spectral_context>()];
const _: [(); 8] = [(); core::mem::align_of::<spectral_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_context, psoc_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_context, psoc_target_handle)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_context, legacy_cbacks)];
const _: [(); 48] = [(); core::mem::offset_of!(spectral_context, sptrlc_spectral_control)];
const _: [(); 56] = [(); core::mem::offset_of!(spectral_context, sptrlc_ucfg_phyerr_config)];
const _: [(); 64] = [(); core::mem::offset_of!(spectral_context, sptrlc_pdev_spectral_init)];
const _: [(); 72] = [(); core::mem::offset_of!(spectral_context, sptrlc_pdev_spectral_deinit)];
const _: [(); 80] = [(); core::mem::offset_of!(spectral_context, sptrlc_psoc_spectral_init)];
const _: [(); 88] = [(); core::mem::offset_of!(spectral_context, sptrlc_psoc_spectral_deinit)];
const _: [(); 96] = [(); core::mem::offset_of!(spectral_context, sptrlc_set_spectral_config)];
const _: [(); 104] = [(); core::mem::offset_of!(spectral_context, sptrlc_get_spectral_config)];
const _: [(); 112] = [(); core::mem::offset_of!(spectral_context, sptrlc_start_spectral_scan)];
const _: [(); 120] = [(); core::mem::offset_of!(spectral_context, sptrlc_stop_spectral_scan)];
const _: [(); 128] = [(); core::mem::offset_of!(spectral_context, sptrlc_is_spectral_active)];
const _: [(); 136] = [(); core::mem::offset_of!(spectral_context, sptrlc_is_spectral_enabled)];
const _: [(); 144] = [(); core::mem::offset_of!(spectral_context, sptrlc_set_debug_level)];
const _: [(); 152] = [(); core::mem::offset_of!(spectral_context, sptrlc_get_debug_level)];
const _: [(); 160] = [(); core::mem::offset_of!(spectral_context, sptrlc_get_spectral_capinfo)];
const _: [(); 168] = [(); core::mem::offset_of!(spectral_context, sptrlc_get_spectral_diagstats)];
const _: [(); 176] = [(); core::mem::offset_of!(spectral_context, sptrlc_register_spectral_wmi_ops)];
const _: [(); 184] = [(); core::mem::offset_of!(spectral_context, sptrlc_register_spectral_tgt_ops)];
const _: [(); 192] = [(); core::mem::offset_of!(spectral_context, sptrlc_register_buffer_cb)];
const _: [(); 200] = [(); core::mem::offset_of!(spectral_context, sptrlc_use_broadcast)];
const _: [(); 208] = [(); core::mem::offset_of!(spectral_context, sptrlc_deregister_buffer_cb)];
const _: [(); 216] = [(); core::mem::offset_of!(spectral_context, sptrlc_process_spectral_report)];
const _: [(); 224] = [(); core::mem::offset_of!(spectral_context, sptrlc_set_dma_debug)];
const _: [(); 232] = [(); core::mem::offset_of!(spectral_context, sptrlc_scan_complete_event)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_cp_param {
    pub id: u32, // offset=0
    pub value: u32, // offset=4
    _pad_0: [u8; 4],
}
unsafe impl Sync for spectral_cp_param {}
impl spectral_cp_param {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_freq(this: *mut Self) -> *mut spectral_config_frequency {
        (this as *mut u8).add(4) as *mut spectral_config_frequency
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_freq(this: *const Self) -> spectral_config_frequency {
        core::ptr::read_unaligned((this as *const u8).add(4) as *const spectral_config_frequency)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_freq(this: *mut Self, __val: spectral_config_frequency) {
        core::ptr::write_unaligned((this as *mut u8).add(4) as *mut spectral_config_frequency, __val);
    }
}
const _: [(); 12] = [(); core::mem::size_of::<spectral_cp_param>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_cp_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_cp_param, id)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_cp_param, value)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct spectral_cp_request {
    pub ss_mode: u32, // offset=0
    pub req_id: u8, // offset=4
    pub vdev_id: u8, // offset=5
    _pad_0: [u8; 2],
    pub config_req: spectral_scan_config_request, // offset=8
    _pad_1: [u8; 4],
}
unsafe impl Sync for spectral_cp_request {}
impl spectral_cp_request {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_action_req(this: *mut Self) -> *mut spectral_scan_action_request {
        (this as *mut u8).add(8) as *mut spectral_scan_action_request
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_action_req(this: *const Self) -> spectral_scan_action_request {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const spectral_scan_action_request)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_action_req(this: *mut Self, __val: spectral_scan_action_request) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut spectral_scan_action_request, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_caps_req(this: *mut Self) -> *mut spectral_scan_get_caps_request {
        (this as *mut u8).add(8) as *mut spectral_scan_get_caps_request
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_caps_req(this: *const Self) -> spectral_scan_get_caps_request {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const spectral_scan_get_caps_request)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_caps_req(this: *mut Self, __val: spectral_scan_get_caps_request) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut spectral_scan_get_caps_request, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_chan_width_req(this: *mut Self) -> *mut spectral_scan_get_chan_width_request {
        (this as *mut u8).add(8) as *mut spectral_scan_get_chan_width_request
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_chan_width_req(this: *const Self) -> spectral_scan_get_chan_width_request {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const spectral_scan_get_chan_width_request)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_chan_width_req(this: *mut Self, __val: spectral_scan_get_chan_width_request) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut spectral_scan_get_chan_width_request, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_debug_req(this: *mut Self) -> *mut spectral_scan_debug_request {
        (this as *mut u8).add(8) as *mut spectral_scan_debug_request
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_debug_req(this: *const Self) -> spectral_scan_debug_request {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const spectral_scan_debug_request)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_debug_req(this: *mut Self, __val: spectral_scan_debug_request) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut spectral_scan_debug_request, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_diag_req(this: *mut Self) -> *mut spectral_scan_get_diag_request {
        (this as *mut u8).add(8) as *mut spectral_scan_get_diag_request
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_diag_req(this: *const Self) -> spectral_scan_get_diag_request {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const spectral_scan_get_diag_request)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_diag_req(this: *mut Self, __val: spectral_scan_get_diag_request) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut spectral_scan_get_diag_request, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_dma_debug_req(this: *mut Self) -> *mut spectral_scan_dma_debug_request {
        (this as *mut u8).add(8) as *mut spectral_scan_dma_debug_request
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_dma_debug_req(this: *const Self) -> spectral_scan_dma_debug_request {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const spectral_scan_dma_debug_request)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_dma_debug_req(this: *mut Self, __val: spectral_scan_dma_debug_request) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut spectral_scan_dma_debug_request, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_status_req(this: *mut Self) -> *mut spectral_scan_get_status_request {
        (this as *mut u8).add(8) as *mut spectral_scan_get_status_request
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_status_req(this: *const Self) -> spectral_scan_get_status_request {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const spectral_scan_get_status_request)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_status_req(this: *mut Self, __val: spectral_scan_get_status_request) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut spectral_scan_get_status_request, __val);
    }
}
const _: [(); 96] = [(); core::mem::size_of::<spectral_cp_request>()];
const _: [(); 8] = [(); core::mem::align_of::<spectral_cp_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_cp_request, ss_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_cp_request, req_id)];
const _: [(); 5] = [(); core::mem::offset_of!(spectral_cp_request, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_cp_request, config_req)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_data_stats {
    pub spectral_rx_events: u32, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for spectral_data_stats {}
const _: [(); 20] = [(); core::mem::size_of::<spectral_data_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_data_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_data_stats, spectral_rx_events)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_diag_stats {
    pub spectral_mismatch: u64, // offset=0
    pub spectral_sec80_sfft_insufflen: u64, // offset=8
    pub spectral_no_sec80_sfft: u64, // offset=16
    pub spectral_vhtseg1id_mismatch: u64, // offset=24
    pub spectral_vhtseg2id_mismatch: u64, // offset=32
    pub spectral_invalid_detector_id: u64, // offset=40
}
unsafe impl Sync for spectral_diag_stats {}
const _: [(); 48] = [(); core::mem::size_of::<spectral_diag_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<spectral_diag_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_diag_stats, spectral_mismatch)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_diag_stats, spectral_sec80_sfft_insufflen)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_diag_stats, spectral_no_sec80_sfft)];
const _: [(); 24] = [(); core::mem::offset_of!(spectral_diag_stats, spectral_vhtseg1id_mismatch)];
const _: [(); 32] = [(); core::mem::offset_of!(spectral_diag_stats, spectral_vhtseg2id_mismatch)];
const _: [(); 40] = [(); core::mem::offset_of!(spectral_diag_stats, spectral_invalid_detector_id)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_fft_bin_len_adj_swar {
    pub inband_fftbin_size_adj: u8, // offset=0
    pub null_fftbin_adj: u8, // offset=1
    pub packmode_fftbin_size_adj: u8, // offset=2
    _pad_0: [u8; 1],
    pub fftbin_size_war: u32, // offset=4
}
unsafe impl Sync for spectral_fft_bin_len_adj_swar {}
const _: [(); 8] = [(); core::mem::size_of::<spectral_fft_bin_len_adj_swar>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_fft_bin_len_adj_swar>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_fft_bin_len_adj_swar, inband_fftbin_size_adj)];
const _: [(); 1] = [(); core::mem::offset_of!(spectral_fft_bin_len_adj_swar, null_fftbin_adj)];
const _: [(); 2] = [(); core::mem::offset_of!(spectral_fft_bin_len_adj_swar, packmode_fftbin_size_adj)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_fft_bin_len_adj_swar, fftbin_size_war)];

// kernel-abi | clang sizeof=14 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_fft_bin_markers_160_165mhz {
    pub is_valid: bool, // offset=0
    _pad_0: [u8; 1],
    pub start_pri80: u16, // offset=2
    pub num_pri80: u16, // offset=4
    pub start_5mhz: u16, // offset=6
    pub num_5mhz: u16, // offset=8
    pub start_sec80: u16, // offset=10
    pub num_sec80: u16, // offset=12
}
unsafe impl Sync for spectral_fft_bin_markers_160_165mhz {}
const _: [(); 14] = [(); core::mem::size_of::<spectral_fft_bin_markers_160_165mhz>()];
const _: [(); 2] = [(); core::mem::align_of::<spectral_fft_bin_markers_160_165mhz>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_fft_bin_markers_160_165mhz, is_valid)];
const _: [(); 2] = [(); core::mem::offset_of!(spectral_fft_bin_markers_160_165mhz, start_pri80)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_fft_bin_markers_160_165mhz, num_pri80)];
const _: [(); 6] = [(); core::mem::offset_of!(spectral_fft_bin_markers_160_165mhz, start_5mhz)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_fft_bin_markers_160_165mhz, num_5mhz)];
const _: [(); 10] = [(); core::mem::offset_of!(spectral_fft_bin_markers_160_165mhz, start_sec80)];
const _: [(); 12] = [(); core::mem::offset_of!(spectral_fft_bin_markers_160_165mhz, num_sec80)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct spectral_fft_size_capabilities {
    _pad_0: [u8; 12],
}
unsafe impl Sync for spectral_fft_size_capabilities {}
const _: [(); 12] = [(); core::mem::size_of::<spectral_fft_size_capabilities>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_fft_size_capabilities>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_legacy_cbacks {
    pub vdev_get_chan_freq: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> i16>, // offset=0
    pub vdev_get_chan_freq_seg2: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> i16>, // offset=8
    pub vdev_get_ch_width: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> u32>, // offset=16
    pub vdev_get_sec20chan_freq_mhz: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut u16) -> i32>, // offset=24
}
unsafe impl Sync for spectral_legacy_cbacks {}
const _: [(); 32] = [(); core::mem::size_of::<spectral_legacy_cbacks>()];
const _: [(); 8] = [(); core::mem::align_of::<spectral_legacy_cbacks>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_legacy_cbacks, vdev_get_chan_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_legacy_cbacks, vdev_get_chan_freq_seg2)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_legacy_cbacks, vdev_get_ch_width)];
const _: [(); 24] = [(); core::mem::offset_of!(spectral_legacy_cbacks, vdev_get_sec20chan_freq_mhz)];

// kernel-abi | clang sizeof=22 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_param_min_max {
    pub fft_size_min: u16, // offset=0
    pub fft_size_max: [u16; 9], // offset=2
    pub scan_count_max: u16, // offset=20
}
unsafe impl Sync for spectral_param_min_max {}
const _: [(); 22] = [(); core::mem::size_of::<spectral_param_min_max>()];
const _: [(); 2] = [(); core::mem::align_of::<spectral_param_min_max>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_param_min_max, fft_size_min)];
const _: [(); 2] = [(); core::mem::offset_of!(spectral_param_min_max, fft_size_max)];
const _: [(); 20] = [(); core::mem::offset_of!(spectral_param_min_max, scan_count_max)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_param_properties {
    pub supported: bool, // offset=0
    pub common_all_modes: bool, // offset=1
}
unsafe impl Sync for spectral_param_properties {}
const _: [(); 2] = [(); core::mem::size_of::<spectral_param_properties>()];
const _: [(); 1] = [(); core::mem::align_of::<spectral_param_properties>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_param_properties, supported)];
const _: [(); 1] = [(); core::mem::offset_of!(spectral_param_properties, common_all_modes)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_phyerr_fft_gen2 {
    _empty: [u8; 0],
}
unsafe impl Sync for spectral_phyerr_fft_gen2 {}
const _: [(); 0] = [(); core::mem::size_of::<spectral_phyerr_fft_gen2>()];
const _: [(); 1] = [(); core::mem::align_of::<spectral_phyerr_fft_gen2>()];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spectral_phyerr_fft_report_gen3 {
    pub fft_timestamp: u32, // offset=0
    pub fft_hdr_lts: u32, // offset=4
    pub hdr_a: u32, // offset=8
    pub hdr_b: u32, // offset=12
    pub hdr_c: u32, // offset=16
    _pad_0: [u8; 4],
    pub buf: [u8; 0], // offset=24
}
unsafe impl Sync for spectral_phyerr_fft_report_gen3 {}
const _: [(); 24] = [(); core::mem::size_of::<spectral_phyerr_fft_report_gen3>()];
const _: [(); 1] = [(); core::mem::align_of::<spectral_phyerr_fft_report_gen3>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_phyerr_fft_report_gen3, fft_timestamp)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_phyerr_fft_report_gen3, fft_hdr_lts)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_phyerr_fft_report_gen3, hdr_a)];
const _: [(); 12] = [(); core::mem::offset_of!(spectral_phyerr_fft_report_gen3, hdr_b)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_phyerr_fft_report_gen3, hdr_c)];
const _: [(); 24] = [(); core::mem::offset_of!(spectral_phyerr_fft_report_gen3, buf)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_phyerr_hdr_gen2 {
    pub hdr_a: u32, // offset=0
    pub hdr_b: u32, // offset=4
}
unsafe impl Sync for spectral_phyerr_hdr_gen2 {}
const _: [(); 8] = [(); core::mem::size_of::<spectral_phyerr_hdr_gen2>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_phyerr_hdr_gen2>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_phyerr_hdr_gen2, hdr_a)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_phyerr_hdr_gen2, hdr_b)];

// kernel-abi | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spectral_phyerr_tlv_gen2 {
    pub length: u16, // offset=0
    pub tag: u8, // offset=2
    pub signature: u8, // offset=3
}
unsafe impl Sync for spectral_phyerr_tlv_gen2 {}
const _: [(); 4] = [(); core::mem::size_of::<spectral_phyerr_tlv_gen2>()];
const _: [(); 1] = [(); core::mem::align_of::<spectral_phyerr_tlv_gen2>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_phyerr_tlv_gen2, length)];
const _: [(); 2] = [(); core::mem::offset_of!(spectral_phyerr_tlv_gen2, tag)];
const _: [(); 3] = [(); core::mem::offset_of!(spectral_phyerr_tlv_gen2, signature)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_report {
    pub data: *mut u8, // offset=0
    pub noisefloor: [i32; 8], // offset=8
    pub reset_delay: u32, // offset=40
    pub cfreq1: u32, // offset=44
    pub cfreq2: u32, // offset=48
    pub ch_width: u32, // offset=52
}
unsafe impl Sync for spectral_report {}
const _: [(); 56] = [(); core::mem::size_of::<spectral_report>()];
const _: [(); 8] = [(); core::mem::align_of::<spectral_report>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_report, data)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_report, noisefloor)];
const _: [(); 40] = [(); core::mem::offset_of!(spectral_report, reset_delay)];
const _: [(); 44] = [(); core::mem::offset_of!(spectral_report, cfreq1)];
const _: [(); 48] = [(); core::mem::offset_of!(spectral_report, cfreq2)];
const _: [(); 52] = [(); core::mem::offset_of!(spectral_report, ch_width)];

// kernel-abi | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_report_params {
    pub version: u32, // offset=0
    pub ssummary_padding_bytes: u8, // offset=4
    pub fft_report_hdr_len: u8, // offset=5
    pub fragmentation_160: [bool; 2], // offset=6
    pub detid_mode_table: [u32; 3], // offset=8
    pub num_spectral_detectors: u8, // offset=20
    _pad_0: [u8; 1],
    pub marker: [spectral_fft_bin_markers_160_165mhz; 2], // offset=22
    pub hw_fft_bin_width: u8, // offset=50
    _pad_1: [u8; 1],
}
unsafe impl Sync for spectral_report_params {}
const _: [(); 52] = [(); core::mem::size_of::<spectral_report_params>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_report_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_report_params, version)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_report_params, ssummary_padding_bytes)];
const _: [(); 5] = [(); core::mem::offset_of!(spectral_report_params, fft_report_hdr_len)];
const _: [(); 6] = [(); core::mem::offset_of!(spectral_report_params, fragmentation_160)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_report_params, detid_mode_table)];
const _: [(); 20] = [(); core::mem::offset_of!(spectral_report_params, num_spectral_detectors)];
const _: [(); 22] = [(); core::mem::offset_of!(spectral_report_params, marker)];
const _: [(); 50] = [(); core::mem::offset_of!(spectral_report_params, hw_fft_bin_width)];

// kernel-abi | clang sizeof=1745 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spectral_samp_data {
    pub spectral_data_len: i16, // offset=0
    pub spectral_data_len_sec80: i16, // offset=2
    pub spectral_rssi: i16, // offset=4
    pub spectral_rssi_sec80: i16, // offset=6
    pub spectral_combined_rssi: i8, // offset=8
    pub spectral_upper_rssi: i8, // offset=9
    pub spectral_lower_rssi: i8, // offset=10
    pub spectral_chain_ctl_rssi: [i8; 3], // offset=11
    pub spectral_chain_ext_rssi: [i8; 3], // offset=14
    pub spectral_max_scale: u8, // offset=17
    pub spectral_bwinfo: i16, // offset=18
    pub spectral_tstamp: i32, // offset=20
    pub spectral_max_index: i16, // offset=24
    pub spectral_max_index_sec80: i16, // offset=26
    pub spectral_max_mag: i16, // offset=28
    pub spectral_max_mag_sec80: i16, // offset=30
    pub spectral_max_exp: u8, // offset=32
    pub spectral_last_tstamp: i32, // offset=33
    pub spectral_upper_max_index: i16, // offset=37
    pub spectral_lower_max_index: i16, // offset=39
    pub spectral_nb_upper: u8, // offset=41
    pub spectral_nb_lower: u8, // offset=42
    pub classifier_params: spectral_classifier_params, // offset=43
    pub bin_pwr_count: u16, // offset=63
    pub lb_edge_extrabins: u8, // offset=65
    pub rb_edge_extrabins: u8, // offset=66
    pub bin_pwr_count_sec80: u16, // offset=67
    pub bin_pwr: [u8; 1024], // offset=69
    pub bin_pwr_sec80: [u8; 520], // offset=1093
    pub interf_list: interf_src_rsp, // offset=1613
    pub noise_floor: i16, // offset=1665
    pub noise_floor_sec80: i16, // offset=1667
    pub ch_width: u32, // offset=1669
    pub spectral_agc_total_gain: u8, // offset=1673
    pub spectral_agc_total_gain_sec80: u8, // offset=1674
    pub spectral_gainchange: u8, // offset=1675
    pub spectral_gainchange_sec80: u8, // offset=1676
    pub spectral_mode: u32, // offset=1677
    pub spectral_pri80ind: u8, // offset=1681
    pub spectral_pri80ind_sec80: u8, // offset=1682
    pub last_raw_timestamp: u32, // offset=1683
    pub timestamp_war_offset: u32, // offset=1687
    pub raw_timestamp: u32, // offset=1691
    pub raw_timestamp_sec80: u32, // offset=1695
    pub reset_delay: u32, // offset=1699
    pub target_reset_count: u32, // offset=1703
    pub agile_ch_width: u32, // offset=1707
    pub bin_pwr_count_5mhz: u16, // offset=1711
    pub bin_pwr_5mhz: [u8; 32], // offset=1713
}
unsafe impl Sync for spectral_samp_data {}
const _: [(); 1745] = [(); core::mem::size_of::<spectral_samp_data>()];
const _: [(); 1] = [(); core::mem::align_of::<spectral_samp_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_samp_data, spectral_data_len)];
const _: [(); 2] = [(); core::mem::offset_of!(spectral_samp_data, spectral_data_len_sec80)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_samp_data, spectral_rssi)];
const _: [(); 6] = [(); core::mem::offset_of!(spectral_samp_data, spectral_rssi_sec80)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_samp_data, spectral_combined_rssi)];
const _: [(); 9] = [(); core::mem::offset_of!(spectral_samp_data, spectral_upper_rssi)];
const _: [(); 10] = [(); core::mem::offset_of!(spectral_samp_data, spectral_lower_rssi)];
const _: [(); 11] = [(); core::mem::offset_of!(spectral_samp_data, spectral_chain_ctl_rssi)];
const _: [(); 14] = [(); core::mem::offset_of!(spectral_samp_data, spectral_chain_ext_rssi)];
const _: [(); 17] = [(); core::mem::offset_of!(spectral_samp_data, spectral_max_scale)];
const _: [(); 18] = [(); core::mem::offset_of!(spectral_samp_data, spectral_bwinfo)];
const _: [(); 20] = [(); core::mem::offset_of!(spectral_samp_data, spectral_tstamp)];
const _: [(); 24] = [(); core::mem::offset_of!(spectral_samp_data, spectral_max_index)];
const _: [(); 26] = [(); core::mem::offset_of!(spectral_samp_data, spectral_max_index_sec80)];
const _: [(); 28] = [(); core::mem::offset_of!(spectral_samp_data, spectral_max_mag)];
const _: [(); 30] = [(); core::mem::offset_of!(spectral_samp_data, spectral_max_mag_sec80)];
const _: [(); 32] = [(); core::mem::offset_of!(spectral_samp_data, spectral_max_exp)];
const _: [(); 33] = [(); core::mem::offset_of!(spectral_samp_data, spectral_last_tstamp)];
const _: [(); 37] = [(); core::mem::offset_of!(spectral_samp_data, spectral_upper_max_index)];
const _: [(); 39] = [(); core::mem::offset_of!(spectral_samp_data, spectral_lower_max_index)];
const _: [(); 41] = [(); core::mem::offset_of!(spectral_samp_data, spectral_nb_upper)];
const _: [(); 42] = [(); core::mem::offset_of!(spectral_samp_data, spectral_nb_lower)];
const _: [(); 43] = [(); core::mem::offset_of!(spectral_samp_data, classifier_params)];
const _: [(); 63] = [(); core::mem::offset_of!(spectral_samp_data, bin_pwr_count)];
const _: [(); 65] = [(); core::mem::offset_of!(spectral_samp_data, lb_edge_extrabins)];
const _: [(); 66] = [(); core::mem::offset_of!(spectral_samp_data, rb_edge_extrabins)];
const _: [(); 67] = [(); core::mem::offset_of!(spectral_samp_data, bin_pwr_count_sec80)];
const _: [(); 69] = [(); core::mem::offset_of!(spectral_samp_data, bin_pwr)];
const _: [(); 1093] = [(); core::mem::offset_of!(spectral_samp_data, bin_pwr_sec80)];
const _: [(); 1613] = [(); core::mem::offset_of!(spectral_samp_data, interf_list)];
const _: [(); 1665] = [(); core::mem::offset_of!(spectral_samp_data, noise_floor)];
const _: [(); 1667] = [(); core::mem::offset_of!(spectral_samp_data, noise_floor_sec80)];
const _: [(); 1669] = [(); core::mem::offset_of!(spectral_samp_data, ch_width)];
const _: [(); 1673] = [(); core::mem::offset_of!(spectral_samp_data, spectral_agc_total_gain)];
const _: [(); 1674] = [(); core::mem::offset_of!(spectral_samp_data, spectral_agc_total_gain_sec80)];
const _: [(); 1675] = [(); core::mem::offset_of!(spectral_samp_data, spectral_gainchange)];
const _: [(); 1676] = [(); core::mem::offset_of!(spectral_samp_data, spectral_gainchange_sec80)];
const _: [(); 1677] = [(); core::mem::offset_of!(spectral_samp_data, spectral_mode)];
const _: [(); 1681] = [(); core::mem::offset_of!(spectral_samp_data, spectral_pri80ind)];
const _: [(); 1682] = [(); core::mem::offset_of!(spectral_samp_data, spectral_pri80ind_sec80)];
const _: [(); 1683] = [(); core::mem::offset_of!(spectral_samp_data, last_raw_timestamp)];
const _: [(); 1687] = [(); core::mem::offset_of!(spectral_samp_data, timestamp_war_offset)];
const _: [(); 1691] = [(); core::mem::offset_of!(spectral_samp_data, raw_timestamp)];
const _: [(); 1695] = [(); core::mem::offset_of!(spectral_samp_data, raw_timestamp_sec80)];
const _: [(); 1699] = [(); core::mem::offset_of!(spectral_samp_data, reset_delay)];
const _: [(); 1703] = [(); core::mem::offset_of!(spectral_samp_data, target_reset_count)];
const _: [(); 1707] = [(); core::mem::offset_of!(spectral_samp_data, agile_ch_width)];
const _: [(); 1711] = [(); core::mem::offset_of!(spectral_samp_data, bin_pwr_count_5mhz)];
const _: [(); 1713] = [(); core::mem::offset_of!(spectral_samp_data, bin_pwr_5mhz)];

// kernel-abi | clang sizeof=1773 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spectral_samp_msg {
    pub signature: u32, // offset=0
    pub freq: u16, // offset=4
    pub vhtop_ch_freq_seg1: u16, // offset=6
    pub vhtop_ch_freq_seg2: u16, // offset=8
    pub agile_freq1: u16, // offset=10
    pub agile_freq2: u16, // offset=12
    pub freq_loading: u16, // offset=14
    pub dcs_enabled: u16, // offset=16
    pub int_type: u32, // offset=18
    pub macaddr: [u8; 6], // offset=22
    pub samp_data: spectral_samp_data, // offset=28
}
unsafe impl Sync for spectral_samp_msg {}
const _: [(); 1773] = [(); core::mem::size_of::<spectral_samp_msg>()];
const _: [(); 1] = [(); core::mem::align_of::<spectral_samp_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_samp_msg, signature)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_samp_msg, freq)];
const _: [(); 6] = [(); core::mem::offset_of!(spectral_samp_msg, vhtop_ch_freq_seg1)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_samp_msg, vhtop_ch_freq_seg2)];
const _: [(); 10] = [(); core::mem::offset_of!(spectral_samp_msg, agile_freq1)];
const _: [(); 12] = [(); core::mem::offset_of!(spectral_samp_msg, agile_freq2)];
const _: [(); 14] = [(); core::mem::offset_of!(spectral_samp_msg, freq_loading)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_samp_msg, dcs_enabled)];
const _: [(); 18] = [(); core::mem::offset_of!(spectral_samp_msg, int_type)];
const _: [(); 22] = [(); core::mem::offset_of!(spectral_samp_msg, macaddr)];
const _: [(); 28] = [(); core::mem::offset_of!(spectral_samp_msg, samp_data)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_scan_action_request {
    pub sscan_err_code: u32, // offset=0
}
unsafe impl Sync for spectral_scan_action_request {}
const _: [(); 4] = [(); core::mem::size_of::<spectral_scan_action_request>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_scan_action_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_scan_action_request, sscan_err_code)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct spectral_scan_bw_capabilities {
    _pad_0: [u8; 16],
}
unsafe impl Sync for spectral_scan_bw_capabilities {}
const _: [(); 16] = [(); core::mem::size_of::<spectral_scan_bw_capabilities>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_scan_bw_capabilities>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_scan_complete_event {
    pub completion_status: u32, // offset=0
    pub num_received_samples: u32, // offset=4
}
unsafe impl Sync for spectral_scan_complete_event {}
const _: [(); 8] = [(); core::mem::size_of::<spectral_scan_complete_event>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_scan_complete_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_scan_complete_event, completion_status)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_scan_complete_event, num_received_samples)];

// kernel-abi | clang sizeof=84 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_scan_config_request {
    pub sscan_config: spectral_config, // offset=0
    pub sscan_err_code: u32, // offset=80
}
unsafe impl Sync for spectral_scan_config_request {}
const _: [(); 84] = [(); core::mem::size_of::<spectral_scan_config_request>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_scan_config_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_scan_config_request, sscan_config)];
const _: [(); 80] = [(); core::mem::offset_of!(spectral_scan_config_request, sscan_err_code)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_scan_debug_request {
    pub spectral_dbg_level: u32, // offset=0
    _pad_0: [u8; 4],
}
unsafe impl Sync for spectral_scan_debug_request {}
const _: [(); 8] = [(); core::mem::size_of::<spectral_scan_debug_request>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_scan_debug_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_scan_debug_request, spectral_dbg_level)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_scan_dma_debug_request {
    pub dma_debug_enable: bool, // offset=0
    _pad_0: [u8; 3],
    pub dma_debug_type: u32, // offset=4
    _pad_1: [u8; 4],
}
unsafe impl Sync for spectral_scan_dma_debug_request {}
const _: [(); 12] = [(); core::mem::size_of::<spectral_scan_dma_debug_request>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_scan_dma_debug_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_scan_dma_debug_request, dma_debug_enable)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_scan_dma_debug_request, dma_debug_type)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_scan_event {
    pub event_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub complete_event: spectral_scan_complete_event, // offset=4
}
unsafe impl Sync for spectral_scan_event {}
const _: [(); 12] = [(); core::mem::size_of::<spectral_scan_event>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_scan_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_scan_event, event_id)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_scan_event, complete_event)];

// kernel-abi | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_scan_get_caps_request {
    pub sscan_caps: spectral_caps, // offset=0
    _pad_0: [u8; 4],
}
unsafe impl Sync for spectral_scan_get_caps_request {}
const _: [(); 52] = [(); core::mem::size_of::<spectral_scan_get_caps_request>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_scan_get_caps_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_scan_get_caps_request, sscan_caps)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_scan_get_chan_width_request {
    pub chan_width: u32, // offset=0
    _pad_0: [u8; 4],
}
unsafe impl Sync for spectral_scan_get_chan_width_request {}
const _: [(); 8] = [(); core::mem::size_of::<spectral_scan_get_chan_width_request>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_scan_get_chan_width_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_scan_get_chan_width_request, chan_width)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_scan_get_diag_request {
    pub sscan_diag: spectral_diag_stats, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for spectral_scan_get_diag_request {}
const _: [(); 56] = [(); core::mem::size_of::<spectral_scan_get_diag_request>()];
const _: [(); 8] = [(); core::mem::align_of::<spectral_scan_get_diag_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_scan_get_diag_request, sscan_diag)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct spectral_scan_get_status_request {
    pub is_active: bool, // offset=0
    pub is_enabled: bool, // offset=1
    _pad_0: [u8; 6],
}
unsafe impl Sync for spectral_scan_get_status_request {}
const _: [(); 8] = [(); core::mem::size_of::<spectral_scan_get_status_request>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_scan_get_status_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_scan_get_status_request, is_active)];
const _: [(); 1] = [(); core::mem::offset_of!(spectral_scan_get_status_request, is_enabled)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_scan_state {
    pub is_active: u8, // offset=0
    pub is_enabled: u8, // offset=1
}
unsafe impl Sync for spectral_scan_state {}
const _: [(); 2] = [(); core::mem::size_of::<spectral_scan_state>()];
const _: [(); 1] = [(); core::mem::align_of::<spectral_scan_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_scan_state, is_active)];
const _: [(); 1] = [(); core::mem::offset_of!(spectral_scan_state, is_enabled)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_search_fft_info_gen2 {
    pub relpwr_db: u32, // offset=0
    pub num_str_bins_ib: u32, // offset=4
    pub base_pwr: u32, // offset=8
    pub total_gain_info: u32, // offset=12
    pub fft_chn_idx: u32, // offset=16
    pub avgpwr_db: u32, // offset=20
    pub peak_mag: u32, // offset=24
    pub peak_inx: i16, // offset=28
    _pad_0: [u8; 2],
}
unsafe impl Sync for spectral_search_fft_info_gen2 {}
const _: [(); 32] = [(); core::mem::size_of::<spectral_search_fft_info_gen2>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_search_fft_info_gen2>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_search_fft_info_gen2, relpwr_db)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_search_fft_info_gen2, num_str_bins_ib)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_search_fft_info_gen2, base_pwr)];
const _: [(); 12] = [(); core::mem::offset_of!(spectral_search_fft_info_gen2, total_gain_info)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_search_fft_info_gen2, fft_chn_idx)];
const _: [(); 20] = [(); core::mem::offset_of!(spectral_search_fft_info_gen2, avgpwr_db)];
const _: [(); 24] = [(); core::mem::offset_of!(spectral_search_fft_info_gen2, peak_mag)];
const _: [(); 28] = [(); core::mem::offset_of!(spectral_search_fft_info_gen2, peak_inx)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct spectral_search_fft_info_gen3 {
    pub timestamp: u32, // offset=0
    _pad_0: [u8; 8],
    pub fft_detector_id: u32, // offset=12
    pub fft_num: u32, // offset=16
    pub fft_radar_check: u32, // offset=20
    pub fft_peak_sidx: i32, // offset=24
    pub fft_chn_idx: u32, // offset=28
    pub fft_base_pwr_db: u32, // offset=32
    pub fft_total_gain_db: u32, // offset=36
    pub fft_num_str_bins_ib: u32, // offset=40
    pub fft_peak_mag: i32, // offset=44
    pub fft_avgpwr_db: u32, // offset=48
    pub fft_relpwr_db: u32, // offset=52
    _pad_1: [u8; 16],
}
unsafe impl Sync for spectral_search_fft_info_gen3 {}
const _: [(); 72] = [(); core::mem::size_of::<spectral_search_fft_info_gen3>()];
const _: [(); 8] = [(); core::mem::align_of::<spectral_search_fft_info_gen3>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_search_fft_info_gen3, timestamp)];
const _: [(); 12] = [(); core::mem::offset_of!(spectral_search_fft_info_gen3, fft_detector_id)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_search_fft_info_gen3, fft_num)];
const _: [(); 20] = [(); core::mem::offset_of!(spectral_search_fft_info_gen3, fft_radar_check)];
const _: [(); 24] = [(); core::mem::offset_of!(spectral_search_fft_info_gen3, fft_peak_sidx)];
const _: [(); 28] = [(); core::mem::offset_of!(spectral_search_fft_info_gen3, fft_chn_idx)];
const _: [(); 32] = [(); core::mem::offset_of!(spectral_search_fft_info_gen3, fft_base_pwr_db)];
const _: [(); 36] = [(); core::mem::offset_of!(spectral_search_fft_info_gen3, fft_total_gain_db)];
const _: [(); 40] = [(); core::mem::offset_of!(spectral_search_fft_info_gen3, fft_num_str_bins_ib)];
const _: [(); 44] = [(); core::mem::offset_of!(spectral_search_fft_info_gen3, fft_peak_mag)];
const _: [(); 48] = [(); core::mem::offset_of!(spectral_search_fft_info_gen3, fft_avgpwr_db)];
const _: [(); 52] = [(); core::mem::offset_of!(spectral_search_fft_info_gen3, fft_relpwr_db)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_session_chan_info {
    pub operating_pri20_freq: u32, // offset=0
    pub operating_cfreq1: u32, // offset=4
    pub operating_cfreq2: u32, // offset=8
    pub operating_bw: u32, // offset=12
    _pad_0: [u8; 4],
    pub sscan_cfreq1: u32, // offset=20
    pub sscan_cfreq2: u32, // offset=24
    pub sscan_bw: u32, // offset=28
    _pad_1: [u8; 4],
}
unsafe impl Sync for spectral_session_chan_info {}
const _: [(); 36] = [(); core::mem::size_of::<spectral_session_chan_info>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_session_chan_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_session_chan_info, operating_pri20_freq)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_session_chan_info, operating_cfreq1)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_session_chan_info, operating_cfreq2)];
const _: [(); 12] = [(); core::mem::offset_of!(spectral_session_chan_info, operating_bw)];
const _: [(); 20] = [(); core::mem::offset_of!(spectral_session_chan_info, sscan_cfreq1)];
const _: [(); 24] = [(); core::mem::offset_of!(spectral_session_chan_info, sscan_cfreq2)];
const _: [(); 28] = [(); core::mem::offset_of!(spectral_session_chan_info, sscan_bw)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_session_det_info {
    pub det_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub start_freq: u32, // offset=4
    pub end_freq: u32, // offset=8
}
unsafe impl Sync for spectral_session_det_info {}
const _: [(); 12] = [(); core::mem::size_of::<spectral_session_det_info>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_session_det_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_session_det_info, det_id)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_session_det_info, start_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_session_det_info, end_freq)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct spectral_sscan_summary_report_gen3 {
    _pad_0: [u8; 8],
    pub hdr_a: u32, // offset=8
    _pad_1: [u8; 4],
    pub hdr_b: u32, // offset=16
    pub hdr_c: u32, // offset=20
}
unsafe impl Sync for spectral_sscan_summary_report_gen3 {}
const _: [(); 24] = [(); core::mem::size_of::<spectral_sscan_summary_report_gen3>()];
const _: [(); 1] = [(); core::mem::align_of::<spectral_sscan_summary_report_gen3>()];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_sscan_summary_report_gen3, hdr_a)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_sscan_summary_report_gen3, hdr_b)];
const _: [(); 20] = [(); core::mem::offset_of!(spectral_sscan_summary_report_gen3, hdr_c)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_startscan_resp_params {
    pub pdev_id: u32, // offset=0
    pub smode: u32, // offset=4
    pub num_fft_bin_index: u8, // offset=8
    pub num_det_info: u8, // offset=9
    _pad_0: [u8; 2],
}
unsafe impl Sync for spectral_startscan_resp_params {}
const _: [(); 12] = [(); core::mem::size_of::<spectral_startscan_resp_params>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_startscan_resp_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_startscan_resp_params, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(spectral_startscan_resp_params, smode)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_startscan_resp_params, num_fft_bin_index)];
const _: [(); 9] = [(); core::mem::offset_of!(spectral_startscan_resp_params, num_det_info)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_supported_bws {
    pub bandwidths: u32, // offset=0
}
unsafe impl Sync for spectral_supported_bws {}
const _: [(); 4] = [(); core::mem::size_of::<spectral_supported_bws>()];
const _: [(); 4] = [(); core::mem::align_of::<spectral_supported_bws>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_supported_bws, bandwidths)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct spectral_tgt_ops {
    _pad_0: [u8; 8],
}
unsafe impl Sync for spectral_tgt_ops {}
const _: [(); 8] = [(); core::mem::size_of::<spectral_tgt_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<spectral_tgt_ops>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_timestamp_war {
    pub timestamp_war_offset: [u32; 2], // offset=0
    pub target_reset_count: u64, // offset=8
    pub last_fft_timestamp: [u32; 2], // offset=16
}
unsafe impl Sync for spectral_timestamp_war {}
const _: [(); 24] = [(); core::mem::size_of::<spectral_timestamp_war>()];
const _: [(); 8] = [(); core::mem::align_of::<spectral_timestamp_war>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_timestamp_war, timestamp_war_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_timestamp_war, target_reset_count)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_timestamp_war, last_fft_timestamp)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spectral_wmi_ops {
    pub wmi_spectral_configure_cmd_send: Option<unsafe extern "C" fn(*mut wmi_unified, *mut vdev_spectral_configure_params) -> u32>, // offset=0
    pub wmi_spectral_enable_cmd_send: Option<unsafe extern "C" fn(*mut wmi_unified, *mut vdev_spectral_enable_params) -> u32>, // offset=8
    pub wmi_spectral_crash_inject: Option<unsafe extern "C" fn(*mut wmi_unified, *mut crash_inject) -> u32>, // offset=16
    _pad_0: [u8; 80],
}
unsafe impl Sync for spectral_wmi_ops {}
const _: [(); 104] = [(); core::mem::size_of::<spectral_wmi_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<spectral_wmi_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(spectral_wmi_ops, wmi_spectral_configure_cmd_send)];
const _: [(); 8] = [(); core::mem::offset_of!(spectral_wmi_ops, wmi_spectral_enable_cmd_send)];
const _: [(); 16] = [(); core::mem::offset_of!(spectral_wmi_ops, wmi_spectral_crash_inject)];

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

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sscan_report_fields_gen3 {
    pub sscan_agc_total_gain: u8, // offset=0
    _pad_0: [u8; 1],
    pub inband_pwr_db: i16, // offset=2
    pub sscan_gainchange: u8, // offset=4
    pub sscan_pri80: u8, // offset=5
    _pad_1: [u8; 2],
}
unsafe impl Sync for sscan_report_fields_gen3 {}
const _: [(); 8] = [(); core::mem::size_of::<sscan_report_fields_gen3>()];
const _: [(); 2] = [(); core::mem::align_of::<sscan_report_fields_gen3>()];
const _: [(); 0] = [(); core::mem::offset_of!(sscan_report_fields_gen3, sscan_agc_total_gain)];
const _: [(); 2] = [(); core::mem::offset_of!(sscan_report_fields_gen3, inband_pwr_db)];
const _: [(); 4] = [(); core::mem::offset_of!(sscan_report_fields_gen3, sscan_gainchange)];
const _: [(); 5] = [(); core::mem::offset_of!(sscan_report_fields_gen3, sscan_pri80)];

// kernel-abi | clang sizeof=5152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct t_wma_handle {
    _pad_0: [u8; 24],
    pub psoc: *mut wlan_objmgr_psoc, // offset=24
    _pad_1: [u8; 88],
    pub recovery_event: qdf_evt, // offset=120
    _pad_2: [u8; 4992],
}
unsafe impl Sync for t_wma_handle {}
const _: [(); 5152] = [(); core::mem::size_of::<t_wma_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<t_wma_handle>()];
const _: [(); 24] = [(); core::mem::offset_of!(t_wma_handle, psoc)];
const _: [(); 120] = [(); core::mem::offset_of!(t_wma_handle, recovery_event)];

// kernel-abi | clang sizeof=35 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct ta_ra_cfr_cfg {
    _pad_0: [u8; 5],
    pub mgmt_subtype_filter: u16, // offset=5
    pub ctrl_subtype_filter: u16, // offset=7
    pub data_subtype_filter: u16, // offset=9
    pub tx_addr: [u8; 6], // offset=11
    pub rx_addr: [u8; 6], // offset=17
    pub tx_addr_mask: [u8; 6], // offset=23
    pub rx_addr_mask: [u8; 6], // offset=29
}
unsafe impl Sync for ta_ra_cfr_cfg {}
impl ta_ra_cfr_cfg {
    #[inline(always)]
    pub const unsafe fn __bf_get_bw(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 6) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_bw(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_nss(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 8) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_nss(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_valid_bw_mask(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_valid_bw_mask(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(3);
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
    pub const unsafe fn __bf_get_valid_ctrl_subtype(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_valid_ctrl_subtype(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_valid_data_subtype(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(4);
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
    pub const unsafe fn __bf_set_valid_data_subtype(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(4);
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
    pub const unsafe fn __bf_get_valid_mgmt_subtype(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_valid_mgmt_subtype(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(3);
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
    pub const unsafe fn __bf_get_valid_nss_mask(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_valid_nss_mask(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(3);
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
    pub const unsafe fn __bf_get_valid_ra(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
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
    pub const unsafe fn __bf_set_valid_ra(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(3);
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
    pub const unsafe fn __bf_get_valid_ra_mask(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_valid_ra_mask(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(3);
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
    pub const unsafe fn __bf_get_valid_ta(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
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
    pub const unsafe fn __bf_set_valid_ta(this: *mut Self, __val: u16) {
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
    #[inline(always)]
    pub const unsafe fn __bf_get_valid_ta_mask(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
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
    pub const unsafe fn __bf_set_valid_ta_mask(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(3);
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
const _: [(); 35] = [(); core::mem::size_of::<ta_ra_cfr_cfg>()];
const _: [(); 1] = [(); core::mem::align_of::<ta_ra_cfr_cfg>()];
const _: [(); 5] = [(); core::mem::offset_of!(ta_ra_cfr_cfg, mgmt_subtype_filter)];
const _: [(); 7] = [(); core::mem::offset_of!(ta_ra_cfr_cfg, ctrl_subtype_filter)];
const _: [(); 9] = [(); core::mem::offset_of!(ta_ra_cfr_cfg, data_subtype_filter)];
const _: [(); 11] = [(); core::mem::offset_of!(ta_ra_cfr_cfg, tx_addr)];
const _: [(); 17] = [(); core::mem::offset_of!(ta_ra_cfr_cfg, rx_addr)];
const _: [(); 23] = [(); core::mem::offset_of!(ta_ra_cfr_cfg, tx_addr_mask)];
const _: [(); 29] = [(); core::mem::offset_of!(ta_ra_cfr_cfg, rx_addr_mask)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_finite_spectral_scan_params {
    pub finite_spectral_scan: bool, // offset=0
    _pad_0: [u8; 3],
    pub num_reports_expected: u32, // offset=4
    pub num_reports_requested: u32, // offset=8
    pub is_scan_complete: bool, // offset=12
    _pad_1: [u8; 3],
}
unsafe impl Sync for target_if_finite_spectral_scan_params {}
const _: [(); 16] = [(); core::mem::size_of::<target_if_finite_spectral_scan_params>()];
const _: [(); 4] = [(); core::mem::align_of::<target_if_finite_spectral_scan_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_finite_spectral_scan_params, finite_spectral_scan)];
const _: [(); 4] = [(); core::mem::offset_of!(target_if_finite_spectral_scan_params, num_reports_expected)];
const _: [(); 8] = [(); core::mem::offset_of!(target_if_finite_spectral_scan_params, num_reports_requested)];
const _: [(); 12] = [(); core::mem::offset_of!(target_if_finite_spectral_scan_params, is_scan_complete)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_psoc_spectral {
    pub psoc_obj: *mut wlan_objmgr_psoc, // offset=0
    pub wmi_ops: spectral_wmi_ops, // offset=8
}
unsafe impl Sync for target_if_psoc_spectral {}
const _: [(); 112] = [(); core::mem::size_of::<target_if_psoc_spectral>()];
const _: [(); 8] = [(); core::mem::align_of::<target_if_psoc_spectral>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_psoc_spectral, psoc_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(target_if_psoc_spectral, wmi_ops)];

// kernel-abi | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_samp_msg_params {
    pub rssi: i8, // offset=0
    pub rssi_sec80: i8, // offset=1
    pub lower_rssi: i8, // offset=2
    pub upper_rssi: i8, // offset=3
    pub chain_ctl_rssi: [i8; 3], // offset=4
    pub chain_ext_rssi: [i8; 3], // offset=7
    pub bwinfo: u16, // offset=10
    pub datalen: u16, // offset=12
    pub datalen_sec80: u16, // offset=14
    pub tstamp: u32, // offset=16
    pub last_tstamp: u32, // offset=20
    pub max_mag: u16, // offset=24
    pub max_mag_sec80: u16, // offset=26
    pub max_index: u16, // offset=28
    pub max_index_sec80: u16, // offset=30
    pub max_exp: u8, // offset=32
    _pad_0: [u8; 3],
    pub peak: i32, // offset=36
    pub pwr_count: i32, // offset=40
    pub pwr_count_5mhz: i32, // offset=44
    pub pwr_count_sec80: i32, // offset=48
    pub nb_lower: i8, // offset=52
    pub nb_upper: i8, // offset=53
    pub max_lower_index: u16, // offset=54
    pub max_upper_index: u16, // offset=56
    _pad_1: [u8; 6],
    pub bin_pwr_data: *mut u8, // offset=64
    pub bin_pwr_data_5mhz: *mut u8, // offset=72
    pub bin_pwr_data_sec80: *mut u8, // offset=80
    pub freq: u16, // offset=88
    pub vhtop_ch_freq_seg1: u16, // offset=90
    pub vhtop_ch_freq_seg2: u16, // offset=92
    pub agile_freq1: u16, // offset=94
    pub agile_freq2: u16, // offset=96
    pub freq_loading: u16, // offset=98
    pub noise_floor: i16, // offset=100
    pub noise_floor_sec80: i16, // offset=102
    pub interf_list: interf_src_rsp, // offset=104
    pub classifier_params: spectral_classifier_params, // offset=156
    _pad_2: [u8; 8],
    pub agc_total_gain: u8, // offset=184
    pub agc_total_gain_sec80: u8, // offset=185
    pub gainchange: u8, // offset=186
    pub gainchange_sec80: u8, // offset=187
    pub smode: u32, // offset=188
    pub pri80ind: u8, // offset=192
    pub pri80ind_sec80: u8, // offset=193
    _pad_3: [u8; 2],
    pub last_raw_timestamp: u32, // offset=196
    pub timestamp_war_offset: u32, // offset=200
    pub raw_timestamp: u32, // offset=204
    pub raw_timestamp_sec80: u32, // offset=208
    pub reset_delay: u32, // offset=212
    pub target_reset_count: u32, // offset=216
    _pad_4: [u8; 4],
}
unsafe impl Sync for target_if_samp_msg_params {}
const _: [(); 224] = [(); core::mem::size_of::<target_if_samp_msg_params>()];
const _: [(); 8] = [(); core::mem::align_of::<target_if_samp_msg_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_samp_msg_params, rssi)];
const _: [(); 1] = [(); core::mem::offset_of!(target_if_samp_msg_params, rssi_sec80)];
const _: [(); 2] = [(); core::mem::offset_of!(target_if_samp_msg_params, lower_rssi)];
const _: [(); 3] = [(); core::mem::offset_of!(target_if_samp_msg_params, upper_rssi)];
const _: [(); 4] = [(); core::mem::offset_of!(target_if_samp_msg_params, chain_ctl_rssi)];
const _: [(); 7] = [(); core::mem::offset_of!(target_if_samp_msg_params, chain_ext_rssi)];
const _: [(); 10] = [(); core::mem::offset_of!(target_if_samp_msg_params, bwinfo)];
const _: [(); 12] = [(); core::mem::offset_of!(target_if_samp_msg_params, datalen)];
const _: [(); 14] = [(); core::mem::offset_of!(target_if_samp_msg_params, datalen_sec80)];
const _: [(); 16] = [(); core::mem::offset_of!(target_if_samp_msg_params, tstamp)];
const _: [(); 20] = [(); core::mem::offset_of!(target_if_samp_msg_params, last_tstamp)];
const _: [(); 24] = [(); core::mem::offset_of!(target_if_samp_msg_params, max_mag)];
const _: [(); 26] = [(); core::mem::offset_of!(target_if_samp_msg_params, max_mag_sec80)];
const _: [(); 28] = [(); core::mem::offset_of!(target_if_samp_msg_params, max_index)];
const _: [(); 30] = [(); core::mem::offset_of!(target_if_samp_msg_params, max_index_sec80)];
const _: [(); 32] = [(); core::mem::offset_of!(target_if_samp_msg_params, max_exp)];
const _: [(); 36] = [(); core::mem::offset_of!(target_if_samp_msg_params, peak)];
const _: [(); 40] = [(); core::mem::offset_of!(target_if_samp_msg_params, pwr_count)];
const _: [(); 44] = [(); core::mem::offset_of!(target_if_samp_msg_params, pwr_count_5mhz)];
const _: [(); 48] = [(); core::mem::offset_of!(target_if_samp_msg_params, pwr_count_sec80)];
const _: [(); 52] = [(); core::mem::offset_of!(target_if_samp_msg_params, nb_lower)];
const _: [(); 53] = [(); core::mem::offset_of!(target_if_samp_msg_params, nb_upper)];
const _: [(); 54] = [(); core::mem::offset_of!(target_if_samp_msg_params, max_lower_index)];
const _: [(); 56] = [(); core::mem::offset_of!(target_if_samp_msg_params, max_upper_index)];
const _: [(); 64] = [(); core::mem::offset_of!(target_if_samp_msg_params, bin_pwr_data)];
const _: [(); 72] = [(); core::mem::offset_of!(target_if_samp_msg_params, bin_pwr_data_5mhz)];
const _: [(); 80] = [(); core::mem::offset_of!(target_if_samp_msg_params, bin_pwr_data_sec80)];
const _: [(); 88] = [(); core::mem::offset_of!(target_if_samp_msg_params, freq)];
const _: [(); 90] = [(); core::mem::offset_of!(target_if_samp_msg_params, vhtop_ch_freq_seg1)];
const _: [(); 92] = [(); core::mem::offset_of!(target_if_samp_msg_params, vhtop_ch_freq_seg2)];
const _: [(); 94] = [(); core::mem::offset_of!(target_if_samp_msg_params, agile_freq1)];
const _: [(); 96] = [(); core::mem::offset_of!(target_if_samp_msg_params, agile_freq2)];
const _: [(); 98] = [(); core::mem::offset_of!(target_if_samp_msg_params, freq_loading)];
const _: [(); 100] = [(); core::mem::offset_of!(target_if_samp_msg_params, noise_floor)];
const _: [(); 102] = [(); core::mem::offset_of!(target_if_samp_msg_params, noise_floor_sec80)];
const _: [(); 104] = [(); core::mem::offset_of!(target_if_samp_msg_params, interf_list)];
const _: [(); 156] = [(); core::mem::offset_of!(target_if_samp_msg_params, classifier_params)];
const _: [(); 184] = [(); core::mem::offset_of!(target_if_samp_msg_params, agc_total_gain)];
const _: [(); 185] = [(); core::mem::offset_of!(target_if_samp_msg_params, agc_total_gain_sec80)];
const _: [(); 186] = [(); core::mem::offset_of!(target_if_samp_msg_params, gainchange)];
const _: [(); 187] = [(); core::mem::offset_of!(target_if_samp_msg_params, gainchange_sec80)];
const _: [(); 188] = [(); core::mem::offset_of!(target_if_samp_msg_params, smode)];
const _: [(); 192] = [(); core::mem::offset_of!(target_if_samp_msg_params, pri80ind)];
const _: [(); 193] = [(); core::mem::offset_of!(target_if_samp_msg_params, pri80ind_sec80)];
const _: [(); 196] = [(); core::mem::offset_of!(target_if_samp_msg_params, last_raw_timestamp)];
const _: [(); 200] = [(); core::mem::offset_of!(target_if_samp_msg_params, timestamp_war_offset)];
const _: [(); 204] = [(); core::mem::offset_of!(target_if_samp_msg_params, raw_timestamp)];
const _: [(); 208] = [(); core::mem::offset_of!(target_if_samp_msg_params, raw_timestamp_sec80)];
const _: [(); 212] = [(); core::mem::offset_of!(target_if_samp_msg_params, reset_delay)];
const _: [(); 216] = [(); core::mem::offset_of!(target_if_samp_msg_params, target_reset_count)];

// kernel-abi | clang sizeof=2312 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_spectral {
    pub pdev_obj: *mut wlan_objmgr_pdev, // offset=0
    pub spectral_ops: target_if_spectral_ops, // offset=8
    pub capability: spectral_caps, // offset=184
    pub properties: [[spectral_param_properties; 28]; 2], // offset=232
    pub spectral_lock: qdf_spinlock, // offset=344
    pub vdev_id: [u8; 2], // offset=360
    _pad_0: [u8; 94],
    pub spectral_stats: target_if_spectral_stats, // offset=456
    _pad_1: [u8; 12],
    pub upper_is_control: i32, // offset=516
    pub upper_is_extension: i32, // offset=520
    pub lower_is_control: i32, // offset=524
    pub lower_is_extension: i32, // offset=528
    _pad_2: [u8; 4],
    pub spectral_numbins: i32, // offset=536
    pub spectral_fft_len: i32, // offset=540
    pub spectral_data_len: i32, // offset=544
    pub lb_edge_extrabins: i32, // offset=548
    pub rb_edge_extrabins: i32, // offset=552
    pub spectral_max_index_offset: i32, // offset=556
    pub spectral_upper_max_index_offset: i32, // offset=560
    pub spectral_lower_max_index_offset: i32, // offset=564
    pub spectral_dc_index: i32, // offset=568
    pub send_single_packet: i32, // offset=572
    pub spectral_sent_msg: i32, // offset=576
    pub classify_scan: i32, // offset=580
    _pad_3: [u8; 56],
    pub params: [spectral_config; 2], // offset=640
    pub params_valid: [bool; 2], // offset=800
    pub classifier_params: spectral_classifier_params, // offset=802
    _pad_4: [u8; 6],
    pub num_spectral_data: i32, // offset=828
    _pad_5: [u8; 8],
    pub detects_control_channel: i32, // offset=840
    pub detects_extension_channel: i32, // offset=844
    pub detects_below_dc: i32, // offset=848
    pub detects_above_dc: i32, // offset=852
    _pad_6: [u8; 4],
    pub sc_spectral_scan: i32, // offset=860
    _pad_7: [u8; 40],
    pub noise_pwr_reports_lock: qdf_spinlock, // offset=904
    _pad_8: [u8; 48],
    pub tsf64: u64, // offset=968
    pub param_info: [target_if_spectral_param_state_info; 2], // offset=976
    pub ch_width: [u32; 2], // offset=1184
    pub sscan_width_configured: [bool; 2], // offset=1192
    _pad_9: [u8; 6],
    pub diag_stats: spectral_diag_stats, // offset=1200
    pub is_160_format: bool, // offset=1248
    pub is_lb_edge_extrabins_format: bool, // offset=1249
    pub is_rb_edge_extrabins_format: bool, // offset=1250
    pub is_sec80_rssi_war_required: bool, // offset=1251
    pub spectral_gen: u32, // offset=1252
    pub hdr_sig_exp: u8, // offset=1256
    pub tag_sscan_summary_exp: u8, // offset=1257
    pub tag_sscan_fft_exp: u8, // offset=1258
    pub tlvhdr_size: u8, // offset=1259
    _pad_10: [u8; 4],
    pub spectral_buf_cb: spectral_buffer_cb, // offset=1264
    pub use_bcast: bool, // offset=1328
    _pad_11: [u8; 7],
    pub send_phy_data: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> i32>, // offset=1336
    pub len_adj_swar: spectral_fft_bin_len_adj_swar, // offset=1344
    pub timestamp_war: spectral_timestamp_war, // offset=1352
    pub state_160mhz_delivery: [u32; 2], // offset=1376
    _pad_12: [u8; 2],
    pub direct_dma_support: bool, // offset=1386
    _pad_13: [u8; 5],
    pub rparams: spectral_report_params, // offset=1392
    pub param_min_max: spectral_param_min_max, // offset=1444
    _pad_14: [u8; 2],
    pub finite_scan: [target_if_finite_spectral_scan_params; 2], // offset=1468
    _pad_15: [u8; 76],
    pub detector_list_lock: qdf_spinlock, // offset=1576
    pub det_map: [per_session_det_map; 3], // offset=1592
    pub session_det_map_lock: qdf_spinlock, // offset=1880
    pub report_info: [per_session_report_info; 2], // offset=1896
    pub session_report_info_lock: qdf_spinlock, // offset=1960
    pub supported_bws: [[spectral_supported_bws; 9]; 2], // offset=1976
    pub supported_sscan_bw_list: [[bool; 9]; 2], // offset=2048
    _pad_16: [u8; 2],
    pub data_stats: spectral_data_stats, // offset=2068
    pub spectral_timer: [target_if_spectral_scan_timer; 2], // offset=2088
}
unsafe impl Sync for target_if_spectral {}
impl target_if_spectral {
    #[inline(always)]
    pub const unsafe fn __bf_get_sc_spectral_20_40_mode(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(512);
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
    pub const unsafe fn __bf_set_sc_spectral_20_40_mode(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(512);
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
    pub const unsafe fn __bf_get_sc_spectral_noise_pwr_cal(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(512);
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
    pub const unsafe fn __bf_set_sc_spectral_noise_pwr_cal(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(512);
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
const _: [(); 2312] = [(); core::mem::size_of::<target_if_spectral>()];
const _: [(); 8] = [(); core::mem::align_of::<target_if_spectral>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_spectral, pdev_obj)];
const _: [(); 8] = [(); core::mem::offset_of!(target_if_spectral, spectral_ops)];
const _: [(); 184] = [(); core::mem::offset_of!(target_if_spectral, capability)];
const _: [(); 232] = [(); core::mem::offset_of!(target_if_spectral, properties)];
const _: [(); 344] = [(); core::mem::offset_of!(target_if_spectral, spectral_lock)];
const _: [(); 360] = [(); core::mem::offset_of!(target_if_spectral, vdev_id)];
const _: [(); 456] = [(); core::mem::offset_of!(target_if_spectral, spectral_stats)];
const _: [(); 516] = [(); core::mem::offset_of!(target_if_spectral, upper_is_control)];
const _: [(); 520] = [(); core::mem::offset_of!(target_if_spectral, upper_is_extension)];
const _: [(); 524] = [(); core::mem::offset_of!(target_if_spectral, lower_is_control)];
const _: [(); 528] = [(); core::mem::offset_of!(target_if_spectral, lower_is_extension)];
const _: [(); 536] = [(); core::mem::offset_of!(target_if_spectral, spectral_numbins)];
const _: [(); 540] = [(); core::mem::offset_of!(target_if_spectral, spectral_fft_len)];
const _: [(); 544] = [(); core::mem::offset_of!(target_if_spectral, spectral_data_len)];
const _: [(); 548] = [(); core::mem::offset_of!(target_if_spectral, lb_edge_extrabins)];
const _: [(); 552] = [(); core::mem::offset_of!(target_if_spectral, rb_edge_extrabins)];
const _: [(); 556] = [(); core::mem::offset_of!(target_if_spectral, spectral_max_index_offset)];
const _: [(); 560] = [(); core::mem::offset_of!(target_if_spectral, spectral_upper_max_index_offset)];
const _: [(); 564] = [(); core::mem::offset_of!(target_if_spectral, spectral_lower_max_index_offset)];
const _: [(); 568] = [(); core::mem::offset_of!(target_if_spectral, spectral_dc_index)];
const _: [(); 572] = [(); core::mem::offset_of!(target_if_spectral, send_single_packet)];
const _: [(); 576] = [(); core::mem::offset_of!(target_if_spectral, spectral_sent_msg)];
const _: [(); 580] = [(); core::mem::offset_of!(target_if_spectral, classify_scan)];
const _: [(); 640] = [(); core::mem::offset_of!(target_if_spectral, params)];
const _: [(); 800] = [(); core::mem::offset_of!(target_if_spectral, params_valid)];
const _: [(); 802] = [(); core::mem::offset_of!(target_if_spectral, classifier_params)];
const _: [(); 828] = [(); core::mem::offset_of!(target_if_spectral, num_spectral_data)];
const _: [(); 840] = [(); core::mem::offset_of!(target_if_spectral, detects_control_channel)];
const _: [(); 844] = [(); core::mem::offset_of!(target_if_spectral, detects_extension_channel)];
const _: [(); 848] = [(); core::mem::offset_of!(target_if_spectral, detects_below_dc)];
const _: [(); 852] = [(); core::mem::offset_of!(target_if_spectral, detects_above_dc)];
const _: [(); 860] = [(); core::mem::offset_of!(target_if_spectral, sc_spectral_scan)];
const _: [(); 904] = [(); core::mem::offset_of!(target_if_spectral, noise_pwr_reports_lock)];
const _: [(); 968] = [(); core::mem::offset_of!(target_if_spectral, tsf64)];
const _: [(); 976] = [(); core::mem::offset_of!(target_if_spectral, param_info)];
const _: [(); 1184] = [(); core::mem::offset_of!(target_if_spectral, ch_width)];
const _: [(); 1192] = [(); core::mem::offset_of!(target_if_spectral, sscan_width_configured)];
const _: [(); 1200] = [(); core::mem::offset_of!(target_if_spectral, diag_stats)];
const _: [(); 1248] = [(); core::mem::offset_of!(target_if_spectral, is_160_format)];
const _: [(); 1249] = [(); core::mem::offset_of!(target_if_spectral, is_lb_edge_extrabins_format)];
const _: [(); 1250] = [(); core::mem::offset_of!(target_if_spectral, is_rb_edge_extrabins_format)];
const _: [(); 1251] = [(); core::mem::offset_of!(target_if_spectral, is_sec80_rssi_war_required)];
const _: [(); 1252] = [(); core::mem::offset_of!(target_if_spectral, spectral_gen)];
const _: [(); 1256] = [(); core::mem::offset_of!(target_if_spectral, hdr_sig_exp)];
const _: [(); 1257] = [(); core::mem::offset_of!(target_if_spectral, tag_sscan_summary_exp)];
const _: [(); 1258] = [(); core::mem::offset_of!(target_if_spectral, tag_sscan_fft_exp)];
const _: [(); 1259] = [(); core::mem::offset_of!(target_if_spectral, tlvhdr_size)];
const _: [(); 1264] = [(); core::mem::offset_of!(target_if_spectral, spectral_buf_cb)];
const _: [(); 1328] = [(); core::mem::offset_of!(target_if_spectral, use_bcast)];
const _: [(); 1336] = [(); core::mem::offset_of!(target_if_spectral, send_phy_data)];
const _: [(); 1344] = [(); core::mem::offset_of!(target_if_spectral, len_adj_swar)];
const _: [(); 1352] = [(); core::mem::offset_of!(target_if_spectral, timestamp_war)];
const _: [(); 1376] = [(); core::mem::offset_of!(target_if_spectral, state_160mhz_delivery)];
const _: [(); 1386] = [(); core::mem::offset_of!(target_if_spectral, direct_dma_support)];
const _: [(); 1392] = [(); core::mem::offset_of!(target_if_spectral, rparams)];
const _: [(); 1444] = [(); core::mem::offset_of!(target_if_spectral, param_min_max)];
const _: [(); 1468] = [(); core::mem::offset_of!(target_if_spectral, finite_scan)];
const _: [(); 1576] = [(); core::mem::offset_of!(target_if_spectral, detector_list_lock)];
const _: [(); 1592] = [(); core::mem::offset_of!(target_if_spectral, det_map)];
const _: [(); 1880] = [(); core::mem::offset_of!(target_if_spectral, session_det_map_lock)];
const _: [(); 1896] = [(); core::mem::offset_of!(target_if_spectral, report_info)];
const _: [(); 1960] = [(); core::mem::offset_of!(target_if_spectral, session_report_info_lock)];
const _: [(); 1976] = [(); core::mem::offset_of!(target_if_spectral, supported_bws)];
const _: [(); 2048] = [(); core::mem::offset_of!(target_if_spectral, supported_sscan_bw_list)];
const _: [(); 2068] = [(); core::mem::offset_of!(target_if_spectral, data_stats)];
const _: [(); 2088] = [(); core::mem::offset_of!(target_if_spectral, spectral_timer)];

// kernel-abi | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_spectral_acs_stats {
    pub nfc_ctl_rssi: i8, // offset=0
    pub nfc_ext_rssi: i8, // offset=1
    pub ctrl_nf: i8, // offset=2
    pub ext_nf: i8, // offset=3
}
unsafe impl Sync for target_if_spectral_acs_stats {}
const _: [(); 4] = [(); core::mem::size_of::<target_if_spectral_acs_stats>()];
const _: [(); 1] = [(); core::mem::align_of::<target_if_spectral_acs_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_spectral_acs_stats, nfc_ctl_rssi)];
const _: [(); 1] = [(); core::mem::offset_of!(target_if_spectral_acs_stats, nfc_ext_rssi)];
const _: [(); 2] = [(); core::mem::offset_of!(target_if_spectral_acs_stats, ctrl_nf)];
const _: [(); 3] = [(); core::mem::offset_of!(target_if_spectral_acs_stats, ext_nf)];

// kernel-abi | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_spectral_agile_mode_cap {
    pub agile_spectral_cap: bool, // offset=0
    pub agile_spectral_cap_160: bool, // offset=1
    pub agile_spectral_cap_80p80: bool, // offset=2
    pub agile_spectral_cap_320: bool, // offset=3
}
unsafe impl Sync for target_if_spectral_agile_mode_cap {}
const _: [(); 4] = [(); core::mem::size_of::<target_if_spectral_agile_mode_cap>()];
const _: [(); 1] = [(); core::mem::align_of::<target_if_spectral_agile_mode_cap>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_spectral_agile_mode_cap, agile_spectral_cap)];
const _: [(); 1] = [(); core::mem::offset_of!(target_if_spectral_agile_mode_cap, agile_spectral_cap_160)];
const _: [(); 2] = [(); core::mem::offset_of!(target_if_spectral_agile_mode_cap, agile_spectral_cap_80p80)];
const _: [(); 3] = [(); core::mem::offset_of!(target_if_spectral_agile_mode_cap, agile_spectral_cap_320)];

// kernel-abi | clang sizeof=88 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_spectral_cache {
    pub osc_spectral_enabled: u8, // offset=0
    pub osc_spectral_active: u8, // offset=1
    _pad_0: [u8; 2],
    pub osc_params: spectral_config, // offset=4
    pub osc_is_valid: u8, // offset=84
    _pad_1: [u8; 3],
}
unsafe impl Sync for target_if_spectral_cache {}
const _: [(); 88] = [(); core::mem::size_of::<target_if_spectral_cache>()];
const _: [(); 4] = [(); core::mem::align_of::<target_if_spectral_cache>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_spectral_cache, osc_spectral_enabled)];
const _: [(); 1] = [(); core::mem::offset_of!(target_if_spectral_cache, osc_spectral_active)];
const _: [(); 4] = [(); core::mem::offset_of!(target_if_spectral_cache, osc_params)];
const _: [(); 84] = [(); core::mem::offset_of!(target_if_spectral_cache, osc_is_valid)];

// kernel-abi | clang sizeof=6 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_spectral_chan_info {
    pub center_freq1: u16, // offset=0
    pub center_freq2: u16, // offset=2
    _pad_0: [u8; 2],
}
unsafe impl Sync for target_if_spectral_chan_info {}
const _: [(); 6] = [(); core::mem::size_of::<target_if_spectral_chan_info>()];
const _: [(); 2] = [(); core::mem::align_of::<target_if_spectral_chan_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_spectral_chan_info, center_freq1)];
const _: [(); 2] = [(); core::mem::offset_of!(target_if_spectral_chan_info, center_freq2)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_spectral_ops {
    pub get_tsf64: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> u64>, // offset=0
    pub get_capability: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> u32>, // offset=8
    pub set_rxfilter: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> u32>, // offset=16
    pub get_rxfilter: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> u32>, // offset=24
    pub is_spectral_active: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> u32>, // offset=32
    pub is_spectral_enabled: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> u32>, // offset=40
    pub start_spectral_scan: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut u32) -> u32>, // offset=48
    pub stop_spectral_scan: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> u32>, // offset=56
    pub get_extension_channel: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> u32>, // offset=64
    pub get_ctl_noisefloor: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i8>, // offset=72
    pub get_ext_noisefloor: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i8>, // offset=80
    pub configure_spectral: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut spectral_config, u32) -> u32>, // offset=88
    pub get_spectral_config: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut spectral_config, u32) -> u32>, // offset=96
    pub get_ent_spectral_mask: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> u32>, // offset=104
    pub get_mac_address: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8) -> u32>, // offset=112
    pub get_current_channel: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> u32>, // offset=120
    pub reset_hw: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> u32>, // offset=128
    pub get_chain_noise_floor: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut i16) -> u32>, // offset=136
    pub spectral_process_phyerr: Option<unsafe extern "C" fn(*mut target_if_spectral, *mut u8, u32, *mut target_if_spectral_rfqual_info, *mut target_if_spectral_chan_info, u64, *mut target_if_spectral_acs_stats) -> i32>, // offset=144
    pub process_spectral_report: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> i32>, // offset=152
    pub byte_swap_headers: Option<unsafe extern "C" fn(*mut target_if_spectral, *mut core::ffi::c_void) -> u32>, // offset=160
    pub byte_swap_fft_bins: Option<unsafe extern "C" fn(*const spectral_report_params, *mut core::ffi::c_void, u64) -> u32>, // offset=168
}
unsafe impl Sync for target_if_spectral_ops {}
const _: [(); 176] = [(); core::mem::size_of::<target_if_spectral_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<target_if_spectral_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_spectral_ops, get_tsf64)];
const _: [(); 8] = [(); core::mem::offset_of!(target_if_spectral_ops, get_capability)];
const _: [(); 16] = [(); core::mem::offset_of!(target_if_spectral_ops, set_rxfilter)];
const _: [(); 24] = [(); core::mem::offset_of!(target_if_spectral_ops, get_rxfilter)];
const _: [(); 32] = [(); core::mem::offset_of!(target_if_spectral_ops, is_spectral_active)];
const _: [(); 40] = [(); core::mem::offset_of!(target_if_spectral_ops, is_spectral_enabled)];
const _: [(); 48] = [(); core::mem::offset_of!(target_if_spectral_ops, start_spectral_scan)];
const _: [(); 56] = [(); core::mem::offset_of!(target_if_spectral_ops, stop_spectral_scan)];
const _: [(); 64] = [(); core::mem::offset_of!(target_if_spectral_ops, get_extension_channel)];
const _: [(); 72] = [(); core::mem::offset_of!(target_if_spectral_ops, get_ctl_noisefloor)];
const _: [(); 80] = [(); core::mem::offset_of!(target_if_spectral_ops, get_ext_noisefloor)];
const _: [(); 88] = [(); core::mem::offset_of!(target_if_spectral_ops, configure_spectral)];
const _: [(); 96] = [(); core::mem::offset_of!(target_if_spectral_ops, get_spectral_config)];
const _: [(); 104] = [(); core::mem::offset_of!(target_if_spectral_ops, get_ent_spectral_mask)];
const _: [(); 112] = [(); core::mem::offset_of!(target_if_spectral_ops, get_mac_address)];
const _: [(); 120] = [(); core::mem::offset_of!(target_if_spectral_ops, get_current_channel)];
const _: [(); 128] = [(); core::mem::offset_of!(target_if_spectral_ops, reset_hw)];
const _: [(); 136] = [(); core::mem::offset_of!(target_if_spectral_ops, get_chain_noise_floor)];
const _: [(); 144] = [(); core::mem::offset_of!(target_if_spectral_ops, spectral_process_phyerr)];
const _: [(); 152] = [(); core::mem::offset_of!(target_if_spectral_ops, process_spectral_report)];
const _: [(); 160] = [(); core::mem::offset_of!(target_if_spectral_ops, byte_swap_headers)];
const _: [(); 168] = [(); core::mem::offset_of!(target_if_spectral_ops, byte_swap_fft_bins)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_spectral_param_state_info {
    pub osps_lock: qdf_spinlock, // offset=0
    pub osps_cache: target_if_spectral_cache, // offset=16
}
unsafe impl Sync for target_if_spectral_param_state_info {}
const _: [(); 104] = [(); core::mem::size_of::<target_if_spectral_param_state_info>()];
const _: [(); 8] = [(); core::mem::align_of::<target_if_spectral_param_state_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_spectral_param_state_info, osps_lock)];
const _: [(); 16] = [(); core::mem::offset_of!(target_if_spectral_param_state_info, osps_cache)];

// kernel-abi | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_spectral_perchain_rssi_info {
    pub rssi_pri20: i8, // offset=0
    pub rssi_sec20: i8, // offset=1
    _pad_0: [u8; 2],
}
unsafe impl Sync for target_if_spectral_perchain_rssi_info {}
const _: [(); 4] = [(); core::mem::size_of::<target_if_spectral_perchain_rssi_info>()];
const _: [(); 1] = [(); core::mem::align_of::<target_if_spectral_perchain_rssi_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_spectral_perchain_rssi_info, rssi_pri20)];
const _: [(); 1] = [(); core::mem::offset_of!(target_if_spectral_perchain_rssi_info, rssi_sec20)];

// kernel-abi | clang sizeof=26 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_spectral_rfqual_info {
    pub rssi_comb: i8, // offset=0
    pub pc_rssi_info: [target_if_spectral_perchain_rssi_info; 4], // offset=1
    _pad_0: [u8; 1],
    pub noise_floor: [i16; 4], // offset=18
}
unsafe impl Sync for target_if_spectral_rfqual_info {}
const _: [(); 26] = [(); core::mem::size_of::<target_if_spectral_rfqual_info>()];
const _: [(); 2] = [(); core::mem::align_of::<target_if_spectral_rfqual_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_spectral_rfqual_info, rssi_comb)];
const _: [(); 1] = [(); core::mem::offset_of!(target_if_spectral_rfqual_info, pc_rssi_info)];
const _: [(); 18] = [(); core::mem::offset_of!(target_if_spectral_rfqual_info, noise_floor)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_spectral_scan_timer {
    pub smode: u32, // offset=0
    _pad_0: [u8; 4],
    pub scan_completion_timer: __qdf_hrtimer_data_internal_t, // offset=8
}
unsafe impl Sync for target_if_spectral_scan_timer {}
const _: [(); 112] = [(); core::mem::size_of::<target_if_spectral_scan_timer>()];
const _: [(); 8] = [(); core::mem::align_of::<target_if_spectral_scan_timer>()];
const _: [(); 0] = [(); core::mem::offset_of!(target_if_spectral_scan_timer, smode)];
const _: [(); 8] = [(); core::mem::offset_of!(target_if_spectral_scan_timer, scan_completion_timer)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct target_if_spectral_stats {
    _pad_0: [u8; 40],
    pub last_reset_tstamp: u64, // offset=40
}
unsafe impl Sync for target_if_spectral_stats {}
const _: [(); 48] = [(); core::mem::size_of::<target_if_spectral_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<target_if_spectral_stats>()];
const _: [(); 40] = [(); core::mem::offset_of!(target_if_spectral_stats, last_reset_tstamp)];

// kernel-abi | clang sizeof=5792 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct target_psoc_info {
    _pad_0: [u8; 5792],
}
unsafe impl Sync for target_psoc_info {}
const _: [(); 5792] = [(); core::mem::size_of::<target_psoc_info>()];
const _: [(); 8] = [(); core::mem::align_of::<target_psoc_info>()];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct thermal_throt_level_stats {
    _pad_0: [u8; 20],
}
unsafe impl Sync for thermal_throt_level_stats {}
const _: [(); 20] = [(); core::mem::size_of::<thermal_throt_level_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<thermal_throt_level_stats>()];

// kernel-abi | clang sizeof=116 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct thermal_throttle_info {
    pub temperature: u32, // offset=0
    pub level: u32, // offset=4
    pub pdev_id: u32, // offset=8
    pub therm_throt_levels: u32, // offset=12
    pub level_info: [thermal_throt_level_stats; 5], // offset=16
}
unsafe impl Sync for thermal_throttle_info {}
const _: [(); 116] = [(); core::mem::size_of::<thermal_throttle_info>()];
const _: [(); 4] = [(); core::mem::align_of::<thermal_throttle_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(thermal_throttle_info, temperature)];
const _: [(); 4] = [(); core::mem::offset_of!(thermal_throttle_info, level)];
const _: [(); 8] = [(); core::mem::offset_of!(thermal_throttle_info, pdev_id)];
const _: [(); 12] = [(); core::mem::offset_of!(thermal_throttle_info, therm_throt_levels)];
const _: [(); 16] = [(); core::mem::offset_of!(thermal_throttle_info, level_info)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ttlm_comp_priv {
    pub ml_peer: *mut wlan_mlo_peer_context, // offset=0
    pub dialog_token: u8, // offset=8
    _pad_0: [u8; 3],
    pub status: u32, // offset=12
}
unsafe impl Sync for ttlm_comp_priv {}
const _: [(); 16] = [(); core::mem::size_of::<ttlm_comp_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<ttlm_comp_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(ttlm_comp_priv, ml_peer)];
const _: [(); 8] = [(); core::mem::offset_of!(ttlm_comp_priv, dialog_token)];
const _: [(); 12] = [(); core::mem::offset_of!(ttlm_comp_priv, status)];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ttlm_req_params {
    pub ml_peer: *mut wlan_mlo_peer_context, // offset=0
    pub t2lm_info: [wlan_t2lm_info; 3], // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for ttlm_req_params {}
const _: [(); 168] = [(); core::mem::size_of::<ttlm_req_params>()];
const _: [(); 8] = [(); core::mem::align_of::<ttlm_req_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(ttlm_req_params, ml_peer)];
const _: [(); 8] = [(); core::mem::offset_of!(ttlm_req_params, t2lm_info)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ttlm_rsp_info {
    pub t2lm_info: *mut wlan_t2lm_info, // offset=0
    pub t2lm_resp_type: u32, // offset=8
    pub token: u8, // offset=12
    pub dest_addr: qdf_mac_addr, // offset=13
    _pad_0: [u8; 5],
}
unsafe impl Sync for ttlm_rsp_info {}
const _: [(); 24] = [(); core::mem::size_of::<ttlm_rsp_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ttlm_rsp_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ttlm_rsp_info, t2lm_info)];
const _: [(); 8] = [(); core::mem::offset_of!(ttlm_rsp_info, t2lm_resp_type)];
const _: [(); 12] = [(); core::mem::offset_of!(ttlm_rsp_info, token)];
const _: [(); 13] = [(); core::mem::offset_of!(ttlm_rsp_info, dest_addr)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ttlm_send_cmd_info {
    pub cookie: *mut core::ffi::c_void, // offset=0
    pub ttlm_send_cmd_resp_cb: Option<unsafe extern "C" fn(*mut ttlm_comp_priv, *mut core::ffi::c_void)>, // offset=8
    pub context: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for ttlm_send_cmd_info {}
const _: [(); 24] = [(); core::mem::size_of::<ttlm_send_cmd_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ttlm_send_cmd_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ttlm_send_cmd_info, cookie)];
const _: [(); 8] = [(); core::mem::offset_of!(ttlm_send_cmd_info, ttlm_send_cmd_resp_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(ttlm_send_cmd_info, context)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ttlm_state_sm {
    pub ttlm_sm_lock: qdf_lock_s, // offset=0
    pub sm_hdl: *mut wlan_sm, // offset=40
    pub ttlm_state: u32, // offset=48
    pub ttlm_substate: u32, // offset=52
}
unsafe impl Sync for ttlm_state_sm {}
const _: [(); 56] = [(); core::mem::size_of::<ttlm_state_sm>()];
const _: [(); 8] = [(); core::mem::align_of::<ttlm_state_sm>()];
const _: [(); 0] = [(); core::mem::offset_of!(ttlm_state_sm, ttlm_sm_lock)];
const _: [(); 40] = [(); core::mem::offset_of!(ttlm_state_sm, sm_hdl)];
const _: [(); 48] = [(); core::mem::offset_of!(ttlm_state_sm, ttlm_state)];
const _: [(); 52] = [(); core::mem::offset_of!(ttlm_state_sm, ttlm_substate)];

// kernel-abi | clang sizeof=128 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct txrx_pdev_cfg_param_t {
    pub is_full_reorder_offload: u8, // offset=0
    pub is_uc_offload_enabled: u8, // offset=1
    _pad_0: [u8; 2],
    pub uc_tx_buffer_count: u32, // offset=4
    pub uc_tx_buffer_size: u32, // offset=8
    pub uc_rx_indication_ring_count: u32, // offset=12
    pub uc_tx_partition_base: u32, // offset=16
    pub ip_tcp_udp_checksum_offload: bool, // offset=20
    pub nan_ip_tcp_udp_checksum_offload: bool, // offset=21
    pub p2p_ip_tcp_udp_checksum_offload: bool, // offset=22
    pub legacy_mode_csum_disable: bool, // offset=23
    pub enable_rxthread: bool, // offset=24
    pub ce_classify_enabled: bool, // offset=25
    _pad_1: [u8; 2],
    pub tx_flow_stop_queue_th: u32, // offset=28
    pub tx_flow_start_queue_offset: u32, // offset=32
    pub ac_specs: [ol_tx_sched_wrr_ac_specs_t; 4], // offset=36
    pub gro_enable: bool, // offset=116
    pub tso_enable: bool, // offset=117
    pub lro_enable: bool, // offset=118
    pub sg_enable: bool, // offset=119
    pub enable_data_stall_detection: u32, // offset=120
    pub enable_flow_steering: bool, // offset=124
    pub disable_intra_bss_fwd: bool, // offset=125
    pub pktlog_buffer_size: u8, // offset=126
    _pad_2: [u8; 1],
}
unsafe impl Sync for txrx_pdev_cfg_param_t {}
const _: [(); 128] = [(); core::mem::size_of::<txrx_pdev_cfg_param_t>()];
const _: [(); 4] = [(); core::mem::align_of::<txrx_pdev_cfg_param_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, is_full_reorder_offload)];
const _: [(); 1] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, is_uc_offload_enabled)];
const _: [(); 4] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, uc_tx_buffer_count)];
const _: [(); 8] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, uc_tx_buffer_size)];
const _: [(); 12] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, uc_rx_indication_ring_count)];
const _: [(); 16] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, uc_tx_partition_base)];
const _: [(); 20] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, ip_tcp_udp_checksum_offload)];
const _: [(); 21] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, nan_ip_tcp_udp_checksum_offload)];
const _: [(); 22] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, p2p_ip_tcp_udp_checksum_offload)];
const _: [(); 23] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, legacy_mode_csum_disable)];
const _: [(); 24] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, enable_rxthread)];
const _: [(); 25] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, ce_classify_enabled)];
const _: [(); 28] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, tx_flow_stop_queue_th)];
const _: [(); 32] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, tx_flow_start_queue_offset)];
const _: [(); 36] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, ac_specs)];
const _: [(); 116] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, gro_enable)];
const _: [(); 117] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, tso_enable)];
const _: [(); 118] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, lro_enable)];
const _: [(); 119] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, sg_enable)];
const _: [(); 120] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, enable_data_stall_detection)];
const _: [(); 124] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, enable_flow_steering)];
const _: [(); 125] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, disable_intra_bss_fwd)];
const _: [(); 126] = [(); core::mem::offset_of!(txrx_pdev_cfg_param_t, pktlog_buffer_size)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct unassoc_pool_entry {
    pub mac: qdf_mac_addr, // offset=0
    _pad_0: [u8; 2],
    pub cfr_params: cfr_capture_params, // offset=8
    pub is_valid: bool, // offset=20
    _pad_1: [u8; 3],
}
unsafe impl Sync for unassoc_pool_entry {}
const _: [(); 24] = [(); core::mem::size_of::<unassoc_pool_entry>()];
const _: [(); 4] = [(); core::mem::align_of::<unassoc_pool_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(unassoc_pool_entry, mac)];
const _: [(); 8] = [(); core::mem::offset_of!(unassoc_pool_entry, cfr_params)];
const _: [(); 20] = [(); core::mem::offset_of!(unassoc_pool_entry, is_valid)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct uplink_user_setup_info {
    _pad_0: [u8; 4],
}
unsafe impl Sync for uplink_user_setup_info {}
impl uplink_user_setup_info {
    #[inline(always)]
    pub const unsafe fn __bf_get_bw_info_valid(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_bw_info_valid(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_nss(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_nss(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_ru_start_index(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 7) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ru_start_index(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_ru_width(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 7) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ru_width(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_sta_coding(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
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
    pub const unsafe fn __bf_set_sta_coding(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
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
    pub const unsafe fn __bf_get_sta_dcm(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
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
    pub const unsafe fn __bf_set_sta_dcm(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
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
    pub const unsafe fn __bf_get_stream_offset(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_stream_offset(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_uplink_11ax_mcs(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_uplink_11ax_mcs(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_uplink_receive_type(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 2) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_uplink_receive_type(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<uplink_user_setup_info>()];
const _: [(); 4] = [(); core::mem::align_of::<uplink_user_setup_info>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct uplink_user_setup_info_v2 {
    _pad_0: [u8; 8],
}
unsafe impl Sync for uplink_user_setup_info_v2 {}
impl uplink_user_setup_info_v2 {
    #[inline(always)]
    pub const unsafe fn __bf_get_bw_info_valid(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_bw_info_valid(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_nss(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_nss(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_ru_start_index_80_0(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(4);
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
    pub const unsafe fn __bf_set_ru_start_index_80_0(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(4);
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
    pub const unsafe fn __bf_get_ru_start_index_80_1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(5);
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
    pub const unsafe fn __bf_set_ru_start_index_80_1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(5);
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
    pub const unsafe fn __bf_get_ru_start_index_80_2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(6);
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
    pub const unsafe fn __bf_set_ru_start_index_80_2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(6);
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
    pub const unsafe fn __bf_get_ru_start_index_80_3(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(7);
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
    pub const unsafe fn __bf_set_ru_start_index_80_3(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(7);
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
    pub const unsafe fn __bf_get_ru_type_80_0(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_ru_type_80_0(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_ru_type_80_1(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_ru_type_80_1(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_ru_type_80_2(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_ru_type_80_2(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_ru_type_80_3(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_ru_type_80_3(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_sta_coding(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_sta_coding(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_sta_dcm(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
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
    pub const unsafe fn __bf_set_sta_dcm(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_stream_offset(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_stream_offset(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_uplink_11ax_mcs(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_uplink_11ax_mcs(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_uplink_receive_type(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 2) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_uplink_receive_type(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 8] = [(); core::mem::size_of::<uplink_user_setup_info_v2>()];
const _: [(); 4] = [(); core::mem::align_of::<uplink_user_setup_info_v2>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct validate_bss_data {
    pub peer_addr: qdf_mac_addr, // offset=0
    _pad_0: [u8; 2],
    pub chan_freq: u32, // offset=8
    pub beacon_interval: u16, // offset=12
    _pad_1: [u8; 2],
    pub scan_entry: *mut scan_cache_entry, // offset=16
    pub is_mlo: bool, // offset=24
    _pad_2: [u8; 7],
}
unsafe impl Sync for validate_bss_data {}
const _: [(); 32] = [(); core::mem::size_of::<validate_bss_data>()];
const _: [(); 8] = [(); core::mem::align_of::<validate_bss_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(validate_bss_data, peer_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(validate_bss_data, chan_freq)];
const _: [(); 12] = [(); core::mem::offset_of!(validate_bss_data, beacon_interval)];
const _: [(); 16] = [(); core::mem::offset_of!(validate_bss_data, scan_entry)];
const _: [(); 24] = [(); core::mem::offset_of!(validate_bss_data, is_mlo)];

// kernel-abi | clang sizeof=392 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct vdev_mlme_mgmt {
    _pad_0: [u8; 192],
    pub rate_info: vdev_mlme_rate_info, // offset=192
    _pad_1: [u8; 92],
}
unsafe impl Sync for vdev_mlme_mgmt {}
const _: [(); 392] = [(); core::mem::size_of::<vdev_mlme_mgmt>()];
const _: [(); 8] = [(); core::mem::align_of::<vdev_mlme_mgmt>()];
const _: [(); 192] = [(); core::mem::offset_of!(vdev_mlme_mgmt, rate_info)];

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_mlme_obj {
    pub proto: vdev_mlme_proto, // offset=0
    pub mgmt: vdev_mlme_mgmt, // offset=112
    pub sm_hdl: *mut wlan_sm, // offset=504
    _pad_0: [u8; 8],
    pub vdev: *mut wlan_objmgr_vdev, // offset=520
    pub ops: *mut vdev_mlme_ops, // offset=528
    _pad_1: [u8; 416],
    pub ml_reconfig_timer: __qdf_timer_t, // offset=952
    pub ml_reconfig_started: bool, // offset=1008
    _pad_2: [u8; 15],
}
unsafe impl Sync for vdev_mlme_obj {}
const _: [(); 1024] = [(); core::mem::size_of::<vdev_mlme_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<vdev_mlme_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(vdev_mlme_obj, proto)];
const _: [(); 112] = [(); core::mem::offset_of!(vdev_mlme_obj, mgmt)];
const _: [(); 504] = [(); core::mem::offset_of!(vdev_mlme_obj, sm_hdl)];
const _: [(); 520] = [(); core::mem::offset_of!(vdev_mlme_obj, vdev)];
const _: [(); 528] = [(); core::mem::offset_of!(vdev_mlme_obj, ops)];
const _: [(); 952] = [(); core::mem::offset_of!(vdev_mlme_obj, ml_reconfig_timer)];
const _: [(); 1008] = [(); core::mem::offset_of!(vdev_mlme_obj, ml_reconfig_started)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_mlme_ops {
    _pad_0: [u8; 208],
    pub mlme_vdev_reconfig_notify: Option<unsafe extern "C" fn(*mut vdev_mlme_obj, *mut u16, u16) -> u32>, // offset=208
    _pad_1: [u8; 8],
    pub mlme_vdev_reconfig_notify_standby: Option<unsafe extern "C" fn(*mut vdev_mlme_obj, *mut ml_rv_info) -> u32>, // offset=224
    _pad_2: [u8; 8],
    pub mlme_vdev_notify_link_update_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>, // offset=240
    _pad_3: [u8; 8],
}
unsafe impl Sync for vdev_mlme_ops {}
const _: [(); 256] = [(); core::mem::size_of::<vdev_mlme_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<vdev_mlme_ops>()];
const _: [(); 208] = [(); core::mem::offset_of!(vdev_mlme_ops, mlme_vdev_reconfig_notify)];
const _: [(); 224] = [(); core::mem::offset_of!(vdev_mlme_ops, mlme_vdev_reconfig_notify_standby)];
const _: [(); 240] = [(); core::mem::offset_of!(vdev_mlme_ops, mlme_vdev_notify_link_update_event)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct vdev_mlme_proto {
    _pad_0: [u8; 40],
    pub ap: vdev_mlme_proto_ap, // offset=40
    _pad_1: [u8; 70],
}
unsafe impl Sync for vdev_mlme_proto {}
const _: [(); 112] = [(); core::mem::size_of::<vdev_mlme_proto>()];
const _: [(); 8] = [(); core::mem::align_of::<vdev_mlme_proto>()];
const _: [(); 40] = [(); core::mem::offset_of!(vdev_mlme_proto, ap)];

// kernel-abi | clang sizeof=2 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_mlme_proto_ap {
    pub mapping_switch_time: u16, // offset=0
}
unsafe impl Sync for vdev_mlme_proto_ap {}
const _: [(); 2] = [(); core::mem::size_of::<vdev_mlme_proto_ap>()];
const _: [(); 2] = [(); core::mem::align_of::<vdev_mlme_proto_ap>()];
const _: [(); 0] = [(); core::mem::offset_of!(vdev_mlme_proto_ap, mapping_switch_time)];

// kernel-abi | clang sizeof=108 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_mlme_rate_info {
    _pad_0: [u8; 24],
    pub ratemask_params: [vdev_ratemask_params; 5], // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for vdev_mlme_rate_info {}
const _: [(); 108] = [(); core::mem::size_of::<vdev_mlme_rate_info>()];
const _: [(); 4] = [(); core::mem::align_of::<vdev_mlme_rate_info>()];
const _: [(); 24] = [(); core::mem::offset_of!(vdev_mlme_rate_info, ratemask_params)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_osif_priv {
    _pad_0: [u8; 8],
    pub legacy_osif_priv: *mut core::ffi::c_void, // offset=8
    _pad_1: [u8; 40],
}
unsafe impl Sync for vdev_osif_priv {}
const _: [(); 56] = [(); core::mem::size_of::<vdev_osif_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<vdev_osif_priv>()];
const _: [(); 8] = [(); core::mem::offset_of!(vdev_osif_priv, legacy_osif_priv)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct vdev_ratemask_params {
    _pad_0: [u8; 16],
}
unsafe impl Sync for vdev_ratemask_params {}
const _: [(); 16] = [(); core::mem::size_of::<vdev_ratemask_params>()];
const _: [(); 4] = [(); core::mem::align_of::<vdev_ratemask_params>()];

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

// kernel-abi | clang sizeof=50 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_spectral_configure_params {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 1],
    pub count: u16, // offset=2
    pub period: u16, // offset=4
    pub fft_recap: u16, // offset=6
    pub spectral_pri: u16, // offset=8
    pub fft_size: u16, // offset=10
    pub gc_enable: u16, // offset=12
    pub restart_enable: u16, // offset=14
    pub noise_floor_ref: u16, // offset=16
    pub init_delay: u16, // offset=18
    pub nb_tone_thr: u16, // offset=20
    pub str_bin_thr: u16, // offset=22
    pub wb_rpt_mode: u16, // offset=24
    pub rssi_rpt_mode: u16, // offset=26
    pub rssi_thr: u16, // offset=28
    pub pwr_format: u16, // offset=30
    pub rpt_mode: u16, // offset=32
    pub bin_scale: u16, // offset=34
    pub dbm_adj: u16, // offset=36
    pub chn_mask: u16, // offset=38
    pub mode: u16, // offset=40
    pub center_freq1: u16, // offset=42
    pub center_freq2: u16, // offset=44
    _pad_1: [u8; 2],
    pub chan_width: u16, // offset=48
}
unsafe impl Sync for vdev_spectral_configure_params {}
const _: [(); 50] = [(); core::mem::size_of::<vdev_spectral_configure_params>()];
const _: [(); 2] = [(); core::mem::align_of::<vdev_spectral_configure_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(vdev_spectral_configure_params, vdev_id)];
const _: [(); 2] = [(); core::mem::offset_of!(vdev_spectral_configure_params, count)];
const _: [(); 4] = [(); core::mem::offset_of!(vdev_spectral_configure_params, period)];
const _: [(); 6] = [(); core::mem::offset_of!(vdev_spectral_configure_params, fft_recap)];
const _: [(); 8] = [(); core::mem::offset_of!(vdev_spectral_configure_params, spectral_pri)];
const _: [(); 10] = [(); core::mem::offset_of!(vdev_spectral_configure_params, fft_size)];
const _: [(); 12] = [(); core::mem::offset_of!(vdev_spectral_configure_params, gc_enable)];
const _: [(); 14] = [(); core::mem::offset_of!(vdev_spectral_configure_params, restart_enable)];
const _: [(); 16] = [(); core::mem::offset_of!(vdev_spectral_configure_params, noise_floor_ref)];
const _: [(); 18] = [(); core::mem::offset_of!(vdev_spectral_configure_params, init_delay)];
const _: [(); 20] = [(); core::mem::offset_of!(vdev_spectral_configure_params, nb_tone_thr)];
const _: [(); 22] = [(); core::mem::offset_of!(vdev_spectral_configure_params, str_bin_thr)];
const _: [(); 24] = [(); core::mem::offset_of!(vdev_spectral_configure_params, wb_rpt_mode)];
const _: [(); 26] = [(); core::mem::offset_of!(vdev_spectral_configure_params, rssi_rpt_mode)];
const _: [(); 28] = [(); core::mem::offset_of!(vdev_spectral_configure_params, rssi_thr)];
const _: [(); 30] = [(); core::mem::offset_of!(vdev_spectral_configure_params, pwr_format)];
const _: [(); 32] = [(); core::mem::offset_of!(vdev_spectral_configure_params, rpt_mode)];
const _: [(); 34] = [(); core::mem::offset_of!(vdev_spectral_configure_params, bin_scale)];
const _: [(); 36] = [(); core::mem::offset_of!(vdev_spectral_configure_params, dbm_adj)];
const _: [(); 38] = [(); core::mem::offset_of!(vdev_spectral_configure_params, chn_mask)];
const _: [(); 40] = [(); core::mem::offset_of!(vdev_spectral_configure_params, mode)];
const _: [(); 42] = [(); core::mem::offset_of!(vdev_spectral_configure_params, center_freq1)];
const _: [(); 44] = [(); core::mem::offset_of!(vdev_spectral_configure_params, center_freq2)];
const _: [(); 48] = [(); core::mem::offset_of!(vdev_spectral_configure_params, chan_width)];

// kernel-abi | clang sizeof=6 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vdev_spectral_enable_params {
    pub vdev_id: u8, // offset=0
    pub active_valid: u8, // offset=1
    pub active: u8, // offset=2
    pub enabled_valid: u8, // offset=3
    pub enabled: u8, // offset=4
    pub mode: u8, // offset=5
}
unsafe impl Sync for vdev_spectral_enable_params {}
const _: [(); 6] = [(); core::mem::size_of::<vdev_spectral_enable_params>()];
const _: [(); 1] = [(); core::mem::align_of::<vdev_spectral_enable_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(vdev_spectral_enable_params, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(vdev_spectral_enable_params, active_valid)];
const _: [(); 2] = [(); core::mem::offset_of!(vdev_spectral_enable_params, active)];
const _: [(); 3] = [(); core::mem::offset_of!(vdev_spectral_enable_params, enabled_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(vdev_spectral_enable_params, enabled)];
const _: [(); 5] = [(); core::mem::offset_of!(vdev_spectral_enable_params, mode)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wdi_event_subscribe_t {
    pub callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void, u16, u32)>, // offset=0
    pub context: *mut core::ffi::c_void, // offset=8
    _pad_0: [u8; 16],
}
unsafe impl Sync for wdi_event_subscribe_t {}
const _: [(); 32] = [(); core::mem::size_of::<wdi_event_subscribe_t>()];
const _: [(); 8] = [(); core::mem::align_of::<wdi_event_subscribe_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(wdi_event_subscribe_t, callback)];
const _: [(); 8] = [(); core::mem::offset_of!(wdi_event_subscribe_t, context)];

// kernel-abi | clang sizeof=8 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct whal_cfir_dma_hdr {
    _pad_0: [u8; 8],
}
unsafe impl Sync for whal_cfir_dma_hdr {}
const _: [(); 8] = [(); core::mem::size_of::<whal_cfir_dma_hdr>()];
const _: [(); 2] = [(); core::mem::align_of::<whal_cfir_dma_hdr>()];

// kernel-abi | clang sizeof=16 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct whal_cfir_enhanced_hdr {
    _pad_0: [u8; 8],
    pub total_bytes: u16, // offset=8
    _pad_1: [u8; 4],
    pub rsvd4: u16, // offset=14
}
unsafe impl Sync for whal_cfir_enhanced_hdr {}
impl whal_cfir_enhanced_hdr {
    #[inline(always)]
    pub const unsafe fn __bf_get_capture_type(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 3) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_capture_type(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_cfr_fmt(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(11);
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
    pub const unsafe fn __bf_set_cfr_fmt(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(11);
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
    pub const unsafe fn __bf_get_decimation_factor(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_decimation_factor(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(13);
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
    pub const unsafe fn __bf_get_freeze_data_incl(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(11);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_freeze_data_incl(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(11);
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
    pub const unsafe fn __bf_get_freeze_tlv_version(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(11);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_freeze_tlv_version(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(11);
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
    pub const unsafe fn __bf_get_header_version(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_header_version(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(10);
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
    pub const unsafe fn __bf_get_length(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 6) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_length(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(1);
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
    pub const unsafe fn __bf_get_mu_rx_data_incl(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(11);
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
    pub const unsafe fn __bf_set_mu_rx_data_incl(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(11);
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
    pub const unsafe fn __bf_get_mu_rx_num_users(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(12);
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
    pub const unsafe fn __bf_set_mu_rx_num_users(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_nss(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 3) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_nss(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_num_chains(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 3) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_num_chains(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_phy_ppdu_id(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_phy_ppdu_id(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_preamble_type(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 2) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_preamble_type(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rsvd3(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rsvd3(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(13);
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
    pub const unsafe fn __bf_get_sw_peer_id(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sw_peer_id(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_sw_peer_id_valid(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_sw_peer_id_valid(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_tag(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_tag(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_target_id(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_target_id(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(10);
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
    pub const unsafe fn __bf_get_upload_done(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(2);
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
    pub const unsafe fn __bf_set_upload_done(this: *mut Self, __val: u16) {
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
    pub const unsafe fn __bf_get_upload_pkt_bw(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 3) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_upload_pkt_bw(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(3);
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
}
const _: [(); 16] = [(); core::mem::size_of::<whal_cfir_enhanced_hdr>()];
const _: [(); 2] = [(); core::mem::align_of::<whal_cfir_enhanced_hdr>()];
const _: [(); 8] = [(); core::mem::offset_of!(whal_cfir_enhanced_hdr, total_bytes)];
const _: [(); 14] = [(); core::mem::offset_of!(whal_cfir_enhanced_hdr, rsvd4)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wifi_ftm_pdev_priv_obj {
    pub pdev: *mut wlan_objmgr_pdev, // offset=0
    pub data: *mut u8, // offset=8
    pub current_seq: u8, // offset=16
    pub expected_seq: u8, // offset=17
    _pad_0: [u8; 6],
    pub length: u64, // offset=24
    pub offset: u64, // offset=32
    pub cmd_type: u32, // offset=40
    _pad_1: [u8; 4],
}
unsafe impl Sync for wifi_ftm_pdev_priv_obj {}
const _: [(); 48] = [(); core::mem::size_of::<wifi_ftm_pdev_priv_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<wifi_ftm_pdev_priv_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(wifi_ftm_pdev_priv_obj, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(wifi_ftm_pdev_priv_obj, data)];
const _: [(); 16] = [(); core::mem::offset_of!(wifi_ftm_pdev_priv_obj, current_seq)];
const _: [(); 17] = [(); core::mem::offset_of!(wifi_ftm_pdev_priv_obj, expected_seq)];
const _: [(); 24] = [(); core::mem::offset_of!(wifi_ftm_pdev_priv_obj, length)];
const _: [(); 32] = [(); core::mem::offset_of!(wifi_ftm_pdev_priv_obj, offset)];
const _: [(); 40] = [(); core::mem::offset_of!(wifi_ftm_pdev_priv_obj, cmd_type)];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wireless_dev {
    _pad_0: [u8; 1856],
}
unsafe impl Sync for wireless_dev {}
const _: [(); 1856] = [(); core::mem::size_of::<wireless_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<wireless_dev>()];

// kernel-abi | clang sizeof=2 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct wlan_action_frame {
    _pad_0: [u8; 1],
    pub action: u8, // offset=1
}
unsafe impl Sync for wlan_action_frame {}
const _: [(); 2] = [(); core::mem::size_of::<wlan_action_frame>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_action_frame>()];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_action_frame, action)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlan_action_frame_args {
    pub category: u8, // offset=0
    pub action: u8, // offset=1
    _pad_0: [u8; 2],
    pub arg1: u32, // offset=4
    pub arg2: u32, // offset=8
    _pad_1: [u8; 12],
}
unsafe impl Sync for wlan_action_frame_args {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_action_frame_args>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_action_frame_args>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_action_frame_args, category)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_action_frame_args, action)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_action_frame_args, arg1)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_action_frame_args, arg2)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlan_beacon_process {
    pub bcn_rate_limit: bool, // offset=0
    _pad_0: [u8; 39],
}
unsafe impl Sync for wlan_beacon_process {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_beacon_process>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_beacon_process>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_beacon_process, bcn_rate_limit)];

// kernel-abi | clang sizeof=14 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_change_bi {
    pub message_type: u16, // offset=0
    pub length: u16, // offset=2
    pub beacon_interval: u16, // offset=4
    pub bssid: qdf_mac_addr, // offset=6
    pub session_id: u8, // offset=12
    _pad_0: [u8; 1],
}
unsafe impl Sync for wlan_change_bi {}
const _: [(); 14] = [(); core::mem::size_of::<wlan_change_bi>()];
const _: [(); 2] = [(); core::mem::align_of::<wlan_change_bi>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_change_bi, message_type)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_change_bi, length)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_change_bi, beacon_interval)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_change_bi, bssid)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_change_bi, session_id)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_channel {
    pub ch_freq: u16, // offset=0
    pub ch_ieee: u8, // offset=2
    pub ch_freq_seg1: u8, // offset=3
    pub ch_freq_seg2: u8, // offset=4
    _pad_0: [u8; 1],
    pub ch_flagext: u16, // offset=6
    pub ch_flags: u64, // offset=8
    pub ch_cfreq1: u32, // offset=16
    pub ch_cfreq2: u32, // offset=20
    pub ch_width: u32, // offset=24
    pub ch_phymode: u32, // offset=28
    pub puncture_bitmap: u16, // offset=32
    _pad_1: [u8; 6],
}
unsafe impl Sync for wlan_channel {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_channel>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_channel>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_channel, ch_freq)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_channel, ch_ieee)];
const _: [(); 3] = [(); core::mem::offset_of!(wlan_channel, ch_freq_seg1)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_channel, ch_freq_seg2)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_channel, ch_flagext)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_channel, ch_flags)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_channel, ch_cfreq1)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_channel, ch_cfreq2)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_channel, ch_width)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_channel, ch_phymode)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_channel, puncture_bitmap)];

// module-local | clang sizeof=8 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_check_bssid_context {
    pub bssid: qdf_mac_addr, // offset=0
    pub connected: bool, // offset=6
    pub vdev_id: u8, // offset=7
}
unsafe impl Sync for wlan_check_bssid_context {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_check_bssid_context>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_check_bssid_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_check_bssid_context, bssid)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_check_bssid_context, connected)];
const _: [(); 7] = [(); core::mem::offset_of!(wlan_check_bssid_context, vdev_id)];

// module-local | clang sizeof=8 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_check_mld_addr_context {
    pub mld_addr: qdf_mac_addr, // offset=0
    pub connected: bool, // offset=6
    pub vdev_id: u8, // offset=7
}
unsafe impl Sync for wlan_check_mld_addr_context {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_check_mld_addr_context>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_check_mld_addr_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_check_mld_addr_context, mld_addr)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_check_mld_addr_context, connected)];
const _: [(); 7] = [(); core::mem::offset_of!(wlan_check_mld_addr_context, vdev_id)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_cm_connect_crypto_info {
    _pad_0: [u8; 4],
    pub auth_type: u32, // offset=4
    pub group_cipher: u32, // offset=8
    pub ciphers_pairwise: u32, // offset=12
    pub akm_suites: u32, // offset=16
    _pad_1: [u8; 4],
    pub wep_keys: wlan_cm_wep_key_params, // offset=24
    pub rsn_caps: u16, // offset=48
    _pad_2: [u8; 2],
    pub mgmt_ciphers: u32, // offset=52
    _pad_3: [u8; 24],
}
unsafe impl Sync for wlan_cm_connect_crypto_info {}
const _: [(); 80] = [(); core::mem::size_of::<wlan_cm_connect_crypto_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_cm_connect_crypto_info>()];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_cm_connect_crypto_info, auth_type)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_cm_connect_crypto_info, group_cipher)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_cm_connect_crypto_info, ciphers_pairwise)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_cm_connect_crypto_info, akm_suites)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_cm_connect_crypto_info, wep_keys)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_cm_connect_crypto_info, rsn_caps)];
const _: [(); 52] = [(); core::mem::offset_of!(wlan_cm_connect_crypto_info, mgmt_ciphers)];

// kernel-abi | clang sizeof=992 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_cm_connect_req {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub source: u32, // offset=4
    pub bssid: qdf_mac_addr, // offset=8
    _pad_1: [u8; 6],
    pub ssid: wlan_ssid, // offset=20
    pub bssid_hint: qdf_mac_addr, // offset=53
    _pad_2: [u8; 1],
    pub chan_freq: u32, // offset=60
    pub chan_freq_hint: u32, // offset=64
    _pad_3: [u8; 4],
    pub crypto: wlan_cm_connect_crypto_info, // offset=72
    pub assoc_ie: element_info, // offset=152
    pub scan_ie: element_info, // offset=168
    _pad_4: [u8; 4],
    pub dot11mode_filter: u32, // offset=188
    _pad_5: [u8; 617],
    pub link_id: u8, // offset=809
    pub mld_addr: qdf_mac_addr, // offset=810
    pub ml_parnter_info: mlo_partner_info, // offset=816
}
unsafe impl Sync for wlan_cm_connect_req {}
impl wlan_cm_connect_req {
    #[inline(always)]
    pub const unsafe fn __bf_get_force_rsne_override(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(184);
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
    pub const unsafe fn __bf_set_force_rsne_override(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(184);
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
    pub const unsafe fn __bf_get_is_wps_connection(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(184);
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
    pub const unsafe fn __bf_set_is_wps_connection(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(184);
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
const _: [(); 992] = [(); core::mem::size_of::<wlan_cm_connect_req>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_cm_connect_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_cm_connect_req, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_cm_connect_req, source)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_cm_connect_req, bssid)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_cm_connect_req, ssid)];
const _: [(); 53] = [(); core::mem::offset_of!(wlan_cm_connect_req, bssid_hint)];
const _: [(); 60] = [(); core::mem::offset_of!(wlan_cm_connect_req, chan_freq)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_cm_connect_req, chan_freq_hint)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_cm_connect_req, crypto)];
const _: [(); 152] = [(); core::mem::offset_of!(wlan_cm_connect_req, assoc_ie)];
const _: [(); 168] = [(); core::mem::offset_of!(wlan_cm_connect_req, scan_ie)];
const _: [(); 188] = [(); core::mem::offset_of!(wlan_cm_connect_req, dot11mode_filter)];
const _: [(); 809] = [(); core::mem::offset_of!(wlan_cm_connect_req, link_id)];
const _: [(); 810] = [(); core::mem::offset_of!(wlan_cm_connect_req, mld_addr)];
const _: [(); 816] = [(); core::mem::offset_of!(wlan_cm_connect_req, ml_parnter_info)];

// kernel-abi | clang sizeof=336 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_cm_connect_resp {
    _pad_0: [u8; 52],
    pub connect_status: u32, // offset=52
    pub reason: u32, // offset=56
    _pad_1: [u8; 12],
    pub connect_ies: wlan_connect_rsp_ies, // offset=72
    pub roaming_info: *mut wlan_roam_sync_info, // offset=144
    _pad_2: [u8; 1],
    pub mld_addr: qdf_mac_addr, // offset=153
    _pad_3: [u8; 1],
    pub ml_parnter_info: mlo_partner_info, // offset=160
}
unsafe impl Sync for wlan_cm_connect_resp {}
const _: [(); 336] = [(); core::mem::size_of::<wlan_cm_connect_resp>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_cm_connect_resp>()];
const _: [(); 52] = [(); core::mem::offset_of!(wlan_cm_connect_resp, connect_status)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_cm_connect_resp, reason)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_cm_connect_resp, connect_ies)];
const _: [(); 144] = [(); core::mem::offset_of!(wlan_cm_connect_resp, roaming_info)];
const _: [(); 153] = [(); core::mem::offset_of!(wlan_cm_connect_resp, mld_addr)];
const _: [(); 160] = [(); core::mem::offset_of!(wlan_cm_connect_resp, ml_parnter_info)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlan_cm_discon_rsp {
    pub req: wlan_cm_vdev_discon_req, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for wlan_cm_discon_rsp {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_cm_discon_rsp>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_cm_discon_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_cm_discon_rsp, req)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_cm_disconnect_req {
    pub vdev_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub source: u32, // offset=4
    pub reason_code: u32, // offset=8
    pub bssid: qdf_mac_addr, // offset=12
    _pad_1: [u8; 2],
}
unsafe impl Sync for wlan_cm_disconnect_req {}
const _: [(); 20] = [(); core::mem::size_of::<wlan_cm_disconnect_req>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_cm_disconnect_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_cm_disconnect_req, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_cm_disconnect_req, source)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_cm_disconnect_req, reason_code)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_cm_disconnect_req, bssid)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_cm_vdev_discon_req {
    _pad_0: [u8; 4],
    pub req: wlan_cm_disconnect_req, // offset=4
}
unsafe impl Sync for wlan_cm_vdev_discon_req {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_cm_vdev_discon_req>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_cm_vdev_discon_req>()];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_cm_vdev_discon_req, req)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_cm_wep_key_params {
    pub key: *mut u8, // offset=0
    pub seq: *mut u8, // offset=8
    pub key_len: u8, // offset=16
    pub seq_len: u8, // offset=17
    _pad_0: [u8; 6],
}
unsafe impl Sync for wlan_cm_wep_key_params {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_cm_wep_key_params>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_cm_wep_key_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_cm_wep_key_params, key)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_cm_wep_key_params, seq)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_cm_wep_key_params, key_len)];
const _: [(); 17] = [(); core::mem::offset_of!(wlan_cm_wep_key_params, seq_len)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_connect_rsp_ies {
    pub bcn_probe_rsp: element_info, // offset=0
    pub link_bcn_probe_rsp: element_info, // offset=16
    pub assoc_req: element_info, // offset=32
    pub assoc_rsp: element_info, // offset=48
    pub fils_ie: *mut fils_connect_rsp_params, // offset=64
}
unsafe impl Sync for wlan_connect_rsp_ies {}
const _: [(); 72] = [(); core::mem::size_of::<wlan_connect_rsp_ies>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_connect_rsp_ies>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_connect_rsp_ies, bcn_probe_rsp)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_connect_rsp_ies, link_bcn_probe_rsp)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_connect_rsp_ies, assoc_req)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_connect_rsp_ies, assoc_rsp)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_connect_rsp_ies, fils_ie)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_crypto_cipher {
    _pad_0: [u8; 8],
    pub cipher: u32, // offset=8
    pub header: u8, // offset=12
    pub trailer: u8, // offset=13
    pub miclen: u8, // offset=14
    _pad_1: [u8; 1],
    pub keylen: u32, // offset=16
    _pad_2: [u8; 4],
    pub setkey: Option<unsafe extern "C" fn(*mut wlan_crypto_key) -> u32>, // offset=24
    pub encap: Option<unsafe extern "C" fn(*mut wlan_crypto_key, *mut sk_buff, u8, u8) -> u32>, // offset=32
    pub decap: Option<unsafe extern "C" fn(*mut wlan_crypto_key, *mut sk_buff, u8, u8) -> u32>, // offset=40
    pub enmic: Option<unsafe extern "C" fn(*mut wlan_crypto_key, *mut sk_buff, u8, u8) -> u32>, // offset=48
    pub demic: Option<unsafe extern "C" fn(*mut wlan_crypto_key, *mut sk_buff, u8, u8) -> u32>, // offset=56
}
unsafe impl Sync for wlan_crypto_cipher {}
const _: [(); 64] = [(); core::mem::size_of::<wlan_crypto_cipher>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_crypto_cipher>()];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_crypto_cipher, cipher)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_crypto_cipher, header)];
const _: [(); 13] = [(); core::mem::offset_of!(wlan_crypto_cipher, trailer)];
const _: [(); 14] = [(); core::mem::offset_of!(wlan_crypto_cipher, miclen)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_crypto_cipher, keylen)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_crypto_cipher, setkey)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_crypto_cipher, encap)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_crypto_cipher, decap)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_crypto_cipher, enmic)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_crypto_cipher, demic)];

// kernel-abi | clang sizeof=440 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_crypto_comp_priv {
    pub crypto_params: wlan_crypto_params, // offset=0
    pub crypto_key: wlan_crypto_keys, // offset=280
    pub fils_aead_set: u8, // offset=416
    _pad_0: [u8; 23],
}
unsafe impl Sync for wlan_crypto_comp_priv {}
const _: [(); 440] = [(); core::mem::size_of::<wlan_crypto_comp_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_crypto_comp_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_crypto_comp_priv, crypto_params)];
const _: [(); 280] = [(); core::mem::offset_of!(wlan_crypto_comp_priv, crypto_key)];
const _: [(); 416] = [(); core::mem::offset_of!(wlan_crypto_comp_priv, fils_aead_set)];

// kernel-abi | clang sizeof=432 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_crypto_key {
    pub keylen: u8, // offset=0
    pub valid: bool, // offset=1
    pub flags: u16, // offset=2
    pub keyix: u16, // offset=4
    _pad_0: [u8; 2],
    pub cipher_type: u32, // offset=8
    _pad_1: [u8; 4],
    pub macaddr: [u8; 6], // offset=16
    _pad_2: [u8; 10],
    pub cipher_table: *mut core::ffi::c_void, // offset=32
    pub private: *mut core::ffi::c_void, // offset=40
    _pad_3: [u8; 16],
    pub recviv: [u8; 16], // offset=64
    pub txiv: [u8; 16], // offset=80
    pub keytsc: u64, // offset=96
    pub keyrsc: [u64; 17], // offset=104
    _pad_4: [u8; 144],
    pub keyval: [u8; 48], // offset=384
}
unsafe impl Sync for wlan_crypto_key {}
const _: [(); 432] = [(); core::mem::size_of::<wlan_crypto_key>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_crypto_key>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_crypto_key, keylen)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_crypto_key, valid)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_crypto_key, flags)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_crypto_key, keyix)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_crypto_key, cipher_type)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_crypto_key, macaddr)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_crypto_key, cipher_table)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_crypto_key, private)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_crypto_key, recviv)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_crypto_key, txiv)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_crypto_key, keytsc)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_crypto_key, keyrsc)];
const _: [(); 384] = [(); core::mem::offset_of!(wlan_crypto_key, keyval)];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_crypto_key_entry {
    pub mac_addr: crypto_align_mac_addr, // offset=0
    pub is_active: bool, // offset=8
    pub link_id: u8, // offset=9
    _pad_0: [u8; 6],
    pub keys: wlan_crypto_keys, // offset=16
    pub hash_list_elem: __anon_rec_aa37061ea1db, // offset=152
}
unsafe impl Sync for wlan_crypto_key_entry {}
const _: [(); 168] = [(); core::mem::size_of::<wlan_crypto_key_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_crypto_key_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_crypto_key_entry, mac_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_crypto_key_entry, is_active)];
const _: [(); 9] = [(); core::mem::offset_of!(wlan_crypto_key_entry, link_id)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_crypto_key_entry, keys)];
const _: [(); 152] = [(); core::mem::offset_of!(wlan_crypto_key_entry, hash_list_elem)];

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_crypto_keys {
    pub key: [*mut wlan_crypto_key; 4], // offset=0
    pub igtk_key: [*mut wlan_crypto_key; 2], // offset=32
    pub bigtk_key: [*mut wlan_crypto_key; 2], // offset=48
    _pad_0: [u8; 64],
    pub igtk_key_type: u32, // offset=128
    pub def_tx_keyid: u8, // offset=132
    pub def_igtk_tx_keyid: u8, // offset=133
    pub def_bigtk_tx_keyid: u8, // offset=134
    _pad_1: [u8; 1],
}
unsafe impl Sync for wlan_crypto_keys {}
const _: [(); 136] = [(); core::mem::size_of::<wlan_crypto_keys>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_crypto_keys>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_crypto_keys, key)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_crypto_keys, igtk_key)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_crypto_keys, bigtk_key)];
const _: [(); 128] = [(); core::mem::offset_of!(wlan_crypto_keys, igtk_key_type)];
const _: [(); 132] = [(); core::mem::offset_of!(wlan_crypto_keys, def_tx_keyid)];
const _: [(); 133] = [(); core::mem::offset_of!(wlan_crypto_keys, def_igtk_tx_keyid)];
const _: [(); 134] = [(); core::mem::offset_of!(wlan_crypto_keys, def_bigtk_tx_keyid)];

// kernel-abi | clang sizeof=64 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct wlan_crypto_ltf_keyseed_data {
    _pad_0: [u8; 64],
}
unsafe impl Sync for wlan_crypto_ltf_keyseed_data {}
const _: [(); 64] = [(); core::mem::size_of::<wlan_crypto_ltf_keyseed_data>()];
const _: [(); 2] = [(); core::mem::align_of::<wlan_crypto_ltf_keyseed_data>()];

// kernel-abi | clang sizeof=26 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct wlan_crypto_mmie {
    pub element_id: u8, // offset=0
    pub length: u8, // offset=1
    pub key_id: u16, // offset=2
    pub sequence_number: [u8; 6], // offset=4
    pub mic: [u8; 16], // offset=10
}
unsafe impl Sync for wlan_crypto_mmie {}
const _: [(); 26] = [(); core::mem::size_of::<wlan_crypto_mmie>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_crypto_mmie>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_crypto_mmie, element_id)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_crypto_mmie, length)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_crypto_mmie, key_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_crypto_mmie, sequence_number)];
const _: [(); 10] = [(); core::mem::offset_of!(wlan_crypto_mmie, mic)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_crypto_params {
    pub authmodeset: u32, // offset=0
    pub ucastcipherset: u32, // offset=4
    pub mcastcipherset: u32, // offset=8
    pub mgmtcipherset: u32, // offset=12
    pub cipher_caps: u32, // offset=16
    pub key_mgmt: u32, // offset=20
    pub pmksa: [*mut wlan_crypto_pmksa; 16], // offset=24
    pub rsn_caps: u16, // offset=152
    _pad_0: [u8; 2],
    pub rsnx_caps: u32, // offset=156
    pub akm_list: [key_mgmt_list; 29], // offset=160
    pub random_pmkid_cnt: u8, // offset=276
    _pad_1: [u8; 3],
}
unsafe impl Sync for wlan_crypto_params {}
const _: [(); 280] = [(); core::mem::size_of::<wlan_crypto_params>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_crypto_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_crypto_params, authmodeset)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_crypto_params, ucastcipherset)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_crypto_params, mcastcipherset)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_crypto_params, mgmtcipherset)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_crypto_params, cipher_caps)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_crypto_params, key_mgmt)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_crypto_params, pmksa)];
const _: [(); 152] = [(); core::mem::offset_of!(wlan_crypto_params, rsn_caps)];
const _: [(); 156] = [(); core::mem::offset_of!(wlan_crypto_params, rsnx_caps)];
const _: [(); 160] = [(); core::mem::offset_of!(wlan_crypto_params, akm_list)];
const _: [(); 276] = [(); core::mem::offset_of!(wlan_crypto_params, random_pmkid_cnt)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlan_crypto_pmksa {
    pub bssid: qdf_mac_addr, // offset=0
    pub pmkid: [u8; 16], // offset=6
    pub pmk: [u8; 64], // offset=22
    pub pmk_len: u8, // offset=86
    pub ssid_len: u8, // offset=87
    pub ssid: [u8; 32], // offset=88
    pub cache_id: [u8; 2], // offset=120
    _pad_0: [u8; 22],
    pub single_pmk_supported: bool, // offset=144
    _pad_1: [u8; 1],
    pub mdid: mobility_domain_params, // offset=146
    _pad_2: [u8; 2],
}
unsafe impl Sync for wlan_crypto_pmksa {}
const _: [(); 152] = [(); core::mem::size_of::<wlan_crypto_pmksa>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_crypto_pmksa>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_crypto_pmksa, bssid)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_crypto_pmksa, pmkid)];
const _: [(); 22] = [(); core::mem::offset_of!(wlan_crypto_pmksa, pmk)];
const _: [(); 86] = [(); core::mem::offset_of!(wlan_crypto_pmksa, pmk_len)];
const _: [(); 87] = [(); core::mem::offset_of!(wlan_crypto_pmksa, ssid_len)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_crypto_pmksa, ssid)];
const _: [(); 120] = [(); core::mem::offset_of!(wlan_crypto_pmksa, cache_id)];
const _: [(); 144] = [(); core::mem::offset_of!(wlan_crypto_pmksa, single_pmk_supported)];
const _: [(); 146] = [(); core::mem::offset_of!(wlan_crypto_pmksa, mdid)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_crypto_req_key {
    pub r#type: u8, // offset=0
    _pad_0: [u8; 1],
    pub keyix: u16, // offset=2
    pub keylen: u8, // offset=4
    _pad_1: [u8; 1],
    pub flags: u16, // offset=6
    pub macaddr: [u8; 6], // offset=8
    _pad_2: [u8; 2],
    pub keyrsc: u64, // offset=16
    pub keytsc: u64, // offset=24
    pub keydata: [u8; 48], // offset=32
    pub txiv: [u8; 16], // offset=80
    pub recviv: [u8; 16], // offset=96
}
unsafe impl Sync for wlan_crypto_req_key {}
const _: [(); 112] = [(); core::mem::size_of::<wlan_crypto_req_key>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_crypto_req_key>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_crypto_req_key, r#type)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_crypto_req_key, keyix)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_crypto_req_key, keylen)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_crypto_req_key, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_crypto_req_key, macaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_crypto_req_key, keyrsc)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_crypto_req_key, keytsc)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_crypto_req_key, keydata)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_crypto_req_key, txiv)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_crypto_req_key, recviv)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_disa_ctx {
    pub callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut disa_encrypt_decrypt_resp_params)>, // offset=0
    pub callback_context: *mut core::ffi::c_void, // offset=8
    pub request_active: bool, // offset=16
    _pad_0: [u8; 7],
    pub lock: qdf_spinlock, // offset=24
}
unsafe impl Sync for wlan_disa_ctx {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_disa_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_disa_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_disa_ctx, callback)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_disa_ctx, callback_context)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_disa_ctx, request_active)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_disa_ctx, lock)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_disa_tx_ops {
    pub disa_encrypt_decrypt_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut disa_encrypt_decrypt_req_params) -> u32>, // offset=0
    pub disa_register_ev_handlers: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=8
    pub disa_unregister_ev_handlers: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=16
}
unsafe impl Sync for wlan_disa_tx_ops {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_disa_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_disa_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_disa_tx_ops, disa_encrypt_decrypt_req)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_disa_tx_ops, disa_register_ev_handlers)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_disa_tx_ops, disa_unregister_ev_handlers)];

// kernel-abi | clang sizeof=264 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlan_epcs_context {
    _pad_0: [u8; 40],
    pub authorize_info: [epcs_peer_authorize_info; 32], // offset=40
}
unsafe impl Sync for wlan_epcs_context {}
const _: [(); 264] = [(); core::mem::size_of::<wlan_epcs_context>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_epcs_context>()];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_epcs_context, authorize_info)];

// kernel-abi | clang sizeof=104 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_epcs_info {
    pub cat: u32, // offset=0
    pub dialog_token: u8, // offset=4
    _pad_0: [u8; 1],
    pub status: u16, // offset=6
    pub pa_info: ml_pa_info, // offset=8
    _pad_1: [u8; 1],
}
unsafe impl Sync for wlan_epcs_info {}
const _: [(); 104] = [(); core::mem::size_of::<wlan_epcs_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_epcs_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_epcs_info, cat)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_epcs_info, dialog_token)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_epcs_info, status)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_epcs_info, pa_info)];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct wlan_frame_hdr {
    pub i_fc: [u8; 2], // offset=0
    _pad_0: [u8; 2],
    pub i_addr1: [u8; 6], // offset=4
    pub i_addr2: [u8; 6], // offset=10
    pub i_addr3: [u8; 6], // offset=16
    _pad_1: [u8; 2],
}
unsafe impl Sync for wlan_frame_hdr {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_frame_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_frame_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_frame_hdr, i_fc)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_frame_hdr, i_addr1)];
const _: [(); 10] = [(); core::mem::offset_of!(wlan_frame_hdr, i_addr2)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_frame_hdr, i_addr3)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_bwm_params {
    pub bw_mitigation_enable: bool, // offset=0
    _pad_0: [u8; 3],
    pub throttle_dutycycle_level: [u32; 6], // offset=4
    pub bw_sampling_time: u16, // offset=28
    pub priority_bwm: u8, // offset=30
    _pad_1: [u8; 1],
}
unsafe impl Sync for wlan_fwol_bwm_params {}
const _: [(); 32] = [(); core::mem::size_of::<wlan_fwol_bwm_params>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_fwol_bwm_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_bwm_params, bw_mitigation_enable)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_fwol_bwm_params, throttle_dutycycle_level)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_fwol_bwm_params, bw_sampling_time)];
const _: [(); 30] = [(); core::mem::offset_of!(wlan_fwol_bwm_params, priority_bwm)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_callbacks {
    pub get_elna_bypass_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut get_elna_bypass_response)>, // offset=0
    pub get_elna_bypass_context: *mut core::ffi::c_void, // offset=8
    pub get_thermal_stats_callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut thermal_throttle_info)>, // offset=16
    pub get_thermal_stats_context: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for wlan_fwol_callbacks {}
const _: [(); 32] = [(); core::mem::size_of::<wlan_fwol_callbacks>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_fwol_callbacks>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_callbacks, get_elna_bypass_callback)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_fwol_callbacks, get_elna_bypass_context)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_fwol_callbacks, get_thermal_stats_callback)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_fwol_callbacks, get_thermal_stats_context)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_capability_info {
    pub fw_thermal_stats_cap: bool, // offset=0
}
unsafe impl Sync for wlan_fwol_capability_info {}
const _: [(); 1] = [(); core::mem::size_of::<wlan_fwol_capability_info>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_fwol_capability_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_capability_info, fw_thermal_stats_cap)];

// kernel-abi | clang sizeof=1352 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_cfg {
    pub coex_config: wlan_fwol_coex_config, // offset=0
    _pad_0: [u8; 2],
    pub thermal_temp_cfg: wlan_fwol_thermal_temp, // offset=24
    pub bwm_params_cfg: wlan_fwol_bwm_params, // offset=96
    pub ie_allowlist_cfg: wlan_fwol_ie_allowlist, // offset=128
    pub neighbor_report_cfg: wlan_fwol_neighbor_report_cfg, // offset=232
    pub ani_enabled: bool, // offset=264
    pub pcie_config: u8, // offset=265
    pub enable_rts_sifsbursting: bool, // offset=266
    pub enable_sifs_burst: u8, // offset=267
    pub max_mpdus_inampdu: u8, // offset=268
    pub enable_phy_reg_retention: u8, // offset=269
    pub upper_brssi_thresh: u16, // offset=270
    pub lower_brssi_thresh: u16, // offset=272
    pub enable_dtim_1chrx: bool, // offset=274
    pub dynamic_bw_switch: bool, // offset=275
    pub alternative_chainmask_enabled: bool, // offset=276
    pub smart_chainmask_enabled: bool, // offset=277
    pub get_rts_profile: u16, // offset=278
    pub enable_fw_log_level: u16, // offset=280
    pub enable_fw_log_type: u16, // offset=282
    pub enable_fw_module_log_level: [u8; 512], // offset=284
    pub enable_fw_module_log_level_num: u8, // offset=796
    pub enable_fw_mod_wow_log_level: [u8; 512], // offset=797
    pub enable_fw_mod_wow_log_level_num: u8, // offset=1309
    pub sap_xlna_bypass: bool, // offset=1310
    pub is_rate_limit_enabled: bool, // offset=1311
    pub tsf_gpio_pin: u32, // offset=1312
    pub tsf_ptp_options: u32, // offset=1316
    pub tsf_sync_enable: bool, // offset=1320
    pub sae_enable: bool, // offset=1321
    pub gcmp_enable: bool, // offset=1322
    pub enable_tx_sch_delay: u8, // offset=1323
    pub enable_secondary_rate: u32, // offset=1324
    pub dwelltime_params: adaptive_dwelltime_params, // offset=1328
    pub enable_ilp: u32, // offset=1340
    pub sap_sho: u32, // offset=1344
    pub disable_hw_assist: bool, // offset=1348
    pub enable_ofdm_scrambler_seed: bool, // offset=1349
    _pad_1: [u8; 2],
}
unsafe impl Sync for wlan_fwol_cfg {}
const _: [(); 1352] = [(); core::mem::size_of::<wlan_fwol_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_fwol_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_cfg, coex_config)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_fwol_cfg, thermal_temp_cfg)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_fwol_cfg, bwm_params_cfg)];
const _: [(); 128] = [(); core::mem::offset_of!(wlan_fwol_cfg, ie_allowlist_cfg)];
const _: [(); 232] = [(); core::mem::offset_of!(wlan_fwol_cfg, neighbor_report_cfg)];
const _: [(); 264] = [(); core::mem::offset_of!(wlan_fwol_cfg, ani_enabled)];
const _: [(); 265] = [(); core::mem::offset_of!(wlan_fwol_cfg, pcie_config)];
const _: [(); 266] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_rts_sifsbursting)];
const _: [(); 267] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_sifs_burst)];
const _: [(); 268] = [(); core::mem::offset_of!(wlan_fwol_cfg, max_mpdus_inampdu)];
const _: [(); 269] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_phy_reg_retention)];
const _: [(); 270] = [(); core::mem::offset_of!(wlan_fwol_cfg, upper_brssi_thresh)];
const _: [(); 272] = [(); core::mem::offset_of!(wlan_fwol_cfg, lower_brssi_thresh)];
const _: [(); 274] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_dtim_1chrx)];
const _: [(); 275] = [(); core::mem::offset_of!(wlan_fwol_cfg, dynamic_bw_switch)];
const _: [(); 276] = [(); core::mem::offset_of!(wlan_fwol_cfg, alternative_chainmask_enabled)];
const _: [(); 277] = [(); core::mem::offset_of!(wlan_fwol_cfg, smart_chainmask_enabled)];
const _: [(); 278] = [(); core::mem::offset_of!(wlan_fwol_cfg, get_rts_profile)];
const _: [(); 280] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_fw_log_level)];
const _: [(); 282] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_fw_log_type)];
const _: [(); 284] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_fw_module_log_level)];
const _: [(); 796] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_fw_module_log_level_num)];
const _: [(); 797] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_fw_mod_wow_log_level)];
const _: [(); 1309] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_fw_mod_wow_log_level_num)];
const _: [(); 1310] = [(); core::mem::offset_of!(wlan_fwol_cfg, sap_xlna_bypass)];
const _: [(); 1311] = [(); core::mem::offset_of!(wlan_fwol_cfg, is_rate_limit_enabled)];
const _: [(); 1312] = [(); core::mem::offset_of!(wlan_fwol_cfg, tsf_gpio_pin)];
const _: [(); 1316] = [(); core::mem::offset_of!(wlan_fwol_cfg, tsf_ptp_options)];
const _: [(); 1320] = [(); core::mem::offset_of!(wlan_fwol_cfg, tsf_sync_enable)];
const _: [(); 1321] = [(); core::mem::offset_of!(wlan_fwol_cfg, sae_enable)];
const _: [(); 1322] = [(); core::mem::offset_of!(wlan_fwol_cfg, gcmp_enable)];
const _: [(); 1323] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_tx_sch_delay)];
const _: [(); 1324] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_secondary_rate)];
const _: [(); 1328] = [(); core::mem::offset_of!(wlan_fwol_cfg, dwelltime_params)];
const _: [(); 1340] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_ilp)];
const _: [(); 1344] = [(); core::mem::offset_of!(wlan_fwol_cfg, sap_sho)];
const _: [(); 1348] = [(); core::mem::offset_of!(wlan_fwol_cfg, disable_hw_assist)];
const _: [(); 1349] = [(); core::mem::offset_of!(wlan_fwol_cfg, enable_ofdm_scrambler_seed)];

// kernel-abi | clang sizeof=22 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_coex_config {
    pub btc_mode: u8, // offset=0
    pub antenna_isolation: u8, // offset=1
    pub max_tx_power_for_btc: u8, // offset=2
    _pad_0: [u8; 1],
    pub wlan_low_rssi_threshold: i16, // offset=4
    pub bt_low_rssi_threshold: i16, // offset=6
    pub bt_interference_low_ll: i16, // offset=8
    pub bt_interference_low_ul: i16, // offset=10
    pub bt_interference_medium_ll: i16, // offset=12
    pub bt_interference_medium_ul: i16, // offset=14
    pub bt_interference_high_ll: i16, // offset=16
    pub bt_interference_high_ul: i16, // offset=18
    pub bt_sco_allow_wlan_2g_scan: bool, // offset=20
    pub ble_scan_coex_policy: bool, // offset=21
}
unsafe impl Sync for wlan_fwol_coex_config {}
const _: [(); 22] = [(); core::mem::size_of::<wlan_fwol_coex_config>()];
const _: [(); 2] = [(); core::mem::align_of::<wlan_fwol_coex_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_coex_config, btc_mode)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_fwol_coex_config, antenna_isolation)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_fwol_coex_config, max_tx_power_for_btc)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_fwol_coex_config, wlan_low_rssi_threshold)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_fwol_coex_config, bt_low_rssi_threshold)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_fwol_coex_config, bt_interference_low_ll)];
const _: [(); 10] = [(); core::mem::offset_of!(wlan_fwol_coex_config, bt_interference_low_ul)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_fwol_coex_config, bt_interference_medium_ll)];
const _: [(); 14] = [(); core::mem::offset_of!(wlan_fwol_coex_config, bt_interference_medium_ul)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_fwol_coex_config, bt_interference_high_ll)];
const _: [(); 18] = [(); core::mem::offset_of!(wlan_fwol_coex_config, bt_interference_high_ul)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_fwol_coex_config, bt_sco_allow_wlan_2g_scan)];
const _: [(); 21] = [(); core::mem::offset_of!(wlan_fwol_coex_config, ble_scan_coex_policy)];

// kernel-abi | clang sizeof=104 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_ie_allowlist {
    pub ie_allowlist: bool, // offset=0
    _pad_0: [u8; 3],
    pub ie_bitmap_0: u32, // offset=4
    pub ie_bitmap_1: u32, // offset=8
    pub ie_bitmap_2: u32, // offset=12
    pub ie_bitmap_3: u32, // offset=16
    pub ie_bitmap_4: u32, // offset=20
    pub ie_bitmap_5: u32, // offset=24
    pub ie_bitmap_6: u32, // offset=28
    pub ie_bitmap_7: u32, // offset=32
    pub no_of_probe_req_ouis: u32, // offset=36
    pub probe_req_voui: [u32; 16], // offset=40
}
unsafe impl Sync for wlan_fwol_ie_allowlist {}
const _: [(); 104] = [(); core::mem::size_of::<wlan_fwol_ie_allowlist>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_fwol_ie_allowlist>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_ie_allowlist, ie_allowlist)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_fwol_ie_allowlist, ie_bitmap_0)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_fwol_ie_allowlist, ie_bitmap_1)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_fwol_ie_allowlist, ie_bitmap_2)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_fwol_ie_allowlist, ie_bitmap_3)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_fwol_ie_allowlist, ie_bitmap_4)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_fwol_ie_allowlist, ie_bitmap_5)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_fwol_ie_allowlist, ie_bitmap_6)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_fwol_ie_allowlist, ie_bitmap_7)];
const _: [(); 36] = [(); core::mem::offset_of!(wlan_fwol_ie_allowlist, no_of_probe_req_ouis)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_fwol_ie_allowlist, probe_req_voui)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_neighbor_report_cfg {
    pub enable_bitmask: u32, // offset=0
    pub params_bitmask: u32, // offset=4
    pub time_offset: u32, // offset=8
    pub low_rssi_offset: u32, // offset=12
    pub bmiss_count_trigger: u32, // offset=16
    pub per_threshold_offset: u32, // offset=20
    pub cache_timeout: u32, // offset=24
    pub max_req_cap: u32, // offset=28
}
unsafe impl Sync for wlan_fwol_neighbor_report_cfg {}
const _: [(); 32] = [(); core::mem::size_of::<wlan_fwol_neighbor_report_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_fwol_neighbor_report_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_neighbor_report_cfg, enable_bitmask)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_fwol_neighbor_report_cfg, params_bitmask)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_fwol_neighbor_report_cfg, time_offset)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_fwol_neighbor_report_cfg, low_rssi_offset)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_fwol_neighbor_report_cfg, bmiss_count_trigger)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_fwol_neighbor_report_cfg, per_threshold_offset)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_fwol_neighbor_report_cfg, cache_timeout)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_fwol_neighbor_report_cfg, max_req_cap)];

// kernel-abi | clang sizeof=1480 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_psoc_obj {
    pub cfg: wlan_fwol_cfg, // offset=0
    pub cbs: wlan_fwol_callbacks, // offset=1352
    pub tx_ops: wlan_fwol_tx_ops, // offset=1384
    pub rx_ops: wlan_fwol_rx_ops, // offset=1432
    pub thermal_throttle: wlan_fwol_thermal_throttle_info, // offset=1456
    pub thermal_cbs: fwol_thermal_callbacks, // offset=1464
    pub capability_info: wlan_fwol_capability_info, // offset=1472
    _pad_0: [u8; 7],
}
unsafe impl Sync for wlan_fwol_psoc_obj {}
const _: [(); 1480] = [(); core::mem::size_of::<wlan_fwol_psoc_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_fwol_psoc_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_psoc_obj, cfg)];
const _: [(); 1352] = [(); core::mem::offset_of!(wlan_fwol_psoc_obj, cbs)];
const _: [(); 1384] = [(); core::mem::offset_of!(wlan_fwol_psoc_obj, tx_ops)];
const _: [(); 1432] = [(); core::mem::offset_of!(wlan_fwol_psoc_obj, rx_ops)];
const _: [(); 1456] = [(); core::mem::offset_of!(wlan_fwol_psoc_obj, thermal_throttle)];
const _: [(); 1464] = [(); core::mem::offset_of!(wlan_fwol_psoc_obj, thermal_cbs)];
const _: [(); 1472] = [(); core::mem::offset_of!(wlan_fwol_psoc_obj, capability_info)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_rx_event {
    pub psoc: *mut wlan_objmgr_psoc, // offset=0
    pub event_id: u32, // offset=8
    pub get_elna_bypass_response: get_elna_bypass_response, // offset=12
    _pad_0: [u8; 108],
}
unsafe impl Sync for wlan_fwol_rx_event {}
impl wlan_fwol_rx_event {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_get_thermal_stats_response(this: *mut Self) -> *mut thermal_throttle_info {
        (this as *mut u8).add(12) as *mut thermal_throttle_info
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_get_thermal_stats_response(this: *const Self) -> thermal_throttle_info {
        core::ptr::read_unaligned((this as *const u8).add(12) as *const thermal_throttle_info)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_get_thermal_stats_response(this: *mut Self, __val: thermal_throttle_info) {
        core::ptr::write_unaligned((this as *mut u8).add(12) as *mut thermal_throttle_info, __val);
    }
}
const _: [(); 128] = [(); core::mem::size_of::<wlan_fwol_rx_event>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_fwol_rx_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_rx_event, psoc)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_fwol_rx_event, event_id)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_fwol_rx_event, get_elna_bypass_response)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_rx_ops {
    pub get_elna_bypass_resp: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut get_elna_bypass_response) -> u32>, // offset=0
    pub notify_thermal_throttle_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut thermal_throttle_info) -> u32>, // offset=8
    pub get_thermal_stats_resp: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut thermal_throttle_info) -> u32>, // offset=16
}
unsafe impl Sync for wlan_fwol_rx_ops {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_fwol_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_fwol_rx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_rx_ops, get_elna_bypass_resp)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_fwol_rx_ops, notify_thermal_throttle_handler)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_fwol_rx_ops, get_thermal_stats_resp)];

// kernel-abi | clang sizeof=72 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_thermal_temp {
    pub thermal_mitigation_enable: bool, // offset=0
    _pad_0: [u8; 3],
    pub throttle_period: u32, // offset=4
    pub thermal_temp_min_level: [u16; 6], // offset=8
    pub thermal_temp_max_level: [u16; 6], // offset=20
    pub throttle_dutycycle_level: [u32; 6], // offset=32
    pub thermal_sampling_time: u16, // offset=56
    _pad_1: [u8; 1],
    pub priority_apps: u8, // offset=59
    pub priority_wpps: u8, // offset=60
    _pad_2: [u8; 3],
    pub thermal_action: u32, // offset=64
    pub therm_stats_offset: u8, // offset=68
    _pad_3: [u8; 3],
}
unsafe impl Sync for wlan_fwol_thermal_temp {}
const _: [(); 72] = [(); core::mem::size_of::<wlan_fwol_thermal_temp>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_fwol_thermal_temp>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_thermal_temp, thermal_mitigation_enable)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_fwol_thermal_temp, throttle_period)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_fwol_thermal_temp, thermal_temp_min_level)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_fwol_thermal_temp, thermal_temp_max_level)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_fwol_thermal_temp, throttle_dutycycle_level)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_fwol_thermal_temp, thermal_sampling_time)];
const _: [(); 59] = [(); core::mem::offset_of!(wlan_fwol_thermal_temp, priority_apps)];
const _: [(); 60] = [(); core::mem::offset_of!(wlan_fwol_thermal_temp, priority_wpps)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_fwol_thermal_temp, thermal_action)];
const _: [(); 68] = [(); core::mem::offset_of!(wlan_fwol_thermal_temp, therm_stats_offset)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_thermal_throttle_info {
    pub level: u32, // offset=0
    pub pdev_id: u32, // offset=4
}
unsafe impl Sync for wlan_fwol_thermal_throttle_info {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_fwol_thermal_throttle_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_fwol_thermal_throttle_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_thermal_throttle_info, level)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_fwol_thermal_throttle_info, pdev_id)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_fwol_tx_ops {
    pub set_elna_bypass: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut set_elna_bypass_request) -> u32>, // offset=0
    pub get_elna_bypass: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut get_elna_bypass_request) -> u32>, // offset=8
    pub reg_evt_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, // offset=16
    pub unreg_evt_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, // offset=24
    pub set_mdns_config: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mdns_config_info) -> u32>, // offset=32
    pub get_thermal_stats: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u8) -> u32>, // offset=40
}
unsafe impl Sync for wlan_fwol_tx_ops {}
const _: [(); 48] = [(); core::mem::size_of::<wlan_fwol_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_fwol_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_fwol_tx_ops, set_elna_bypass)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_fwol_tx_ops, get_elna_bypass)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_fwol_tx_ops, reg_evt_handler)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_fwol_tx_ops, unreg_evt_handler)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_fwol_tx_ops, set_mdns_config)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_fwol_tx_ops, get_thermal_stats)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_green_ap_egap_params {
    pub fw_egap_support: bool, // offset=0
    pub host_enable_egap: bool, // offset=1
    _pad_0: [u8; 2],
    pub egap_inactivity_time: u32, // offset=4
    pub egap_wait_time: u32, // offset=8
    pub egap_feature_flags: u32, // offset=12
}
unsafe impl Sync for wlan_green_ap_egap_params {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_green_ap_egap_params>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_green_ap_egap_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_green_ap_egap_params, fw_egap_support)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_green_ap_egap_params, host_enable_egap)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_green_ap_egap_params, egap_inactivity_time)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_green_ap_egap_params, egap_wait_time)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_green_ap_egap_params, egap_feature_flags)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_green_ap_egap_status_info {
    pub status: u32, // offset=0
    pub mac_id: u32, // offset=4
    pub tx_chainmask: u32, // offset=8
    pub rx_chainmask: u32, // offset=12
}
unsafe impl Sync for wlan_green_ap_egap_status_info {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_green_ap_egap_status_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_green_ap_egap_status_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_green_ap_egap_status_info, status)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_green_ap_egap_status_info, mac_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_green_ap_egap_status_info, tx_chainmask)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_green_ap_egap_status_info, rx_chainmask)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_green_ap_ll_ps_event_param {
    pub bcn_mult: u16, // offset=0
    _pad_0: [u8; 2],
    pub dialog_token: u32, // offset=4
    pub next_tsf: u64, // offset=8
}
unsafe impl Sync for wlan_green_ap_ll_ps_event_param {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_green_ap_ll_ps_event_param>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_green_ap_ll_ps_event_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_green_ap_ll_ps_event_param, bcn_mult)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_green_ap_ll_ps_event_param, dialog_token)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_green_ap_ll_ps_event_param, next_tsf)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_host_t2lm_of_tids {
    pub direction: u32, // offset=0
    pub default_link_mapping: bool, // offset=4
    _pad_0: [u8; 1],
    pub t2lm_provisioned_links: [u16; 8], // offset=6
    _pad_1: [u8; 2],
}
unsafe impl Sync for wlan_host_t2lm_of_tids {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_host_t2lm_of_tids>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_host_t2lm_of_tids>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_host_t2lm_of_tids, direction)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_host_t2lm_of_tids, default_link_mapping)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_host_t2lm_of_tids, t2lm_provisioned_links)];

// kernel-abi | clang sizeof=9 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct wlan_ie_bw_ind {
    pub elem_id: u8, // offset=0
    pub elem_len: u8, // offset=1
    pub elem_id_extn: u8, // offset=2
    pub bw_ind_param: u8, // offset=3
    pub control: u8, // offset=4
    pub ccfs0: u8, // offset=5
    pub ccfs1: u8, // offset=6
    pub disabled_sub_chan_bitmap: [u8; 2], // offset=7
}
unsafe impl Sync for wlan_ie_bw_ind {}
const _: [(); 9] = [(); core::mem::size_of::<wlan_ie_bw_ind>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_ie_bw_ind>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_ie_bw_ind, elem_id)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_ie_bw_ind, elem_len)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_ie_bw_ind, elem_id_extn)];
const _: [(); 3] = [(); core::mem::offset_of!(wlan_ie_bw_ind, bw_ind_param)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_ie_bw_ind, control)];
const _: [(); 5] = [(); core::mem::offset_of!(wlan_ie_bw_ind, ccfs0)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_ie_bw_ind, ccfs1)];
const _: [(); 7] = [(); core::mem::offset_of!(wlan_ie_bw_ind, disabled_sub_chan_bitmap)];

// kernel-abi | clang sizeof=5 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct wlan_ie_multilink {
    pub elem_id: u8, // offset=0
    pub elem_len: u8, // offset=1
    pub elem_id_ext: u8, // offset=2
    pub mlcontrol: u16, // offset=3
}
unsafe impl Sync for wlan_ie_multilink {}
const _: [(); 5] = [(); core::mem::size_of::<wlan_ie_multilink>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_ie_multilink>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_ie_multilink, elem_id)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_ie_multilink, elem_len)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_ie_multilink, elem_id_ext)];
const _: [(); 3] = [(); core::mem::offset_of!(wlan_ie_multilink, mlcontrol)];

// kernel-abi | clang sizeof=3 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct wlan_ie_tid_to_link_mapping {
    pub elem_id: u8, // offset=0
    pub elem_len: u8, // offset=1
    pub elem_id_extn: u8, // offset=2
    pub data: [u8; 0], // offset=3
}
unsafe impl Sync for wlan_ie_tid_to_link_mapping {}
const _: [(); 3] = [(); core::mem::size_of::<wlan_ie_tid_to_link_mapping>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_ie_tid_to_link_mapping>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_ie_tid_to_link_mapping, elem_id)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_ie_tid_to_link_mapping, elem_len)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_ie_tid_to_link_mapping, elem_id_extn)];
const _: [(); 3] = [(); core::mem::offset_of!(wlan_ie_tid_to_link_mapping, data)];

// kernel-abi | clang sizeof=140 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_link_force_context {
    pub force_state: ml_link_force_state, // offset=0
    _pad_0: [u8; 2],
    pub reqs: [set_link_req; 4], // offset=20
    pub emlsr_disable_req_flags: u32, // offset=100
    pub num_disallow_mode_comb: u32, // offset=104
    pub disallow_mode_link_bmap: [ml_link_disallow_mode_bitmap; 4], // offset=108
}
unsafe impl Sync for wlan_link_force_context {}
const _: [(); 140] = [(); core::mem::size_of::<wlan_link_force_context>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_link_force_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_link_force_context, force_state)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_link_force_context, reqs)];
const _: [(); 100] = [(); core::mem::offset_of!(wlan_link_force_context, emlsr_disable_req_flags)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_link_force_context, num_disallow_mode_comb)];
const _: [(); 108] = [(); core::mem::offset_of!(wlan_link_force_context, disallow_mode_link_bmap)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_cfr_rx_ops {
    pub cfr_support_set: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32)>, // offset=0
    pub cfr_info_send: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u64, *mut core::ffi::c_void, u64, *mut core::ffi::c_void, u64) -> u32>, // offset=8
    pub cfr_capture_count_support_set: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32) -> u32>, // offset=16
    pub cfr_mo_marking_support_set: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32) -> u32>, // offset=24
    pub cfr_aoa_for_rcc_support_set: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32) -> u32>, // offset=32
}
unsafe impl Sync for wlan_lmac_if_cfr_rx_ops {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_lmac_if_cfr_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_cfr_rx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_rx_ops, cfr_support_set)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_rx_ops, cfr_info_send)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_rx_ops, cfr_capture_count_support_set)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_rx_ops, cfr_mo_marking_support_set)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_rx_ops, cfr_aoa_for_rcc_support_set)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_cfr_tx_ops {
    pub cfr_init_pdev: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_pdev) -> u32>, // offset=0
    pub cfr_deinit_pdev: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_pdev) -> u32>, // offset=8
    pub cfr_enable_cfr_timer: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> i32>, // offset=16
    pub cfr_start_capture: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut wlan_objmgr_peer, *mut cfr_capture_params) -> i32>, // offset=24
    pub cfr_stop_capture: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut wlan_objmgr_peer) -> i32>, // offset=32
    pub cfr_config_rcc: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut cfr_rcc_param) -> u32>, // offset=40
    pub cfr_start_lut_timer: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev)>, // offset=48
    pub cfr_stop_lut_timer: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev)>, // offset=56
    pub cfr_default_ta_ra_cfg: Option<unsafe extern "C" fn(*mut cfr_rcc_param, bool, u16)>, // offset=64
    pub cfr_dump_lut_enh: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev)>, // offset=72
    pub cfr_rx_tlv_process: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void)>, // offset=80
    pub cfr_update_global_cfg: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev)>, // offset=88
    pub cfr_subscribe_ppdu_desc: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, bool) -> u32>, // offset=96
}
unsafe impl Sync for wlan_lmac_if_cfr_tx_ops {}
const _: [(); 104] = [(); core::mem::size_of::<wlan_lmac_if_cfr_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_cfr_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_init_pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_deinit_pdev)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_enable_cfr_timer)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_start_capture)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_stop_capture)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_config_rcc)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_start_lut_timer)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_stop_lut_timer)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_default_ta_ra_cfg)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_dump_lut_enh)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_rx_tlv_process)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_update_global_cfg)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_lmac_if_cfr_tx_ops, cfr_subscribe_ppdu_desc)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_crypto_rx_ops {
    pub crypto_encap: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut sk_buff, *mut u8, u8) -> u32>, // offset=0
    pub crypto_decap: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut sk_buff, *mut u8, u8) -> u32>, // offset=8
    pub crypto_enmic: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut sk_buff, *mut u8, u8) -> u32>, // offset=16
    pub crypto_demic: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut sk_buff, *mut u8, u8, u8) -> u32>, // offset=24
    pub set_peer_wep_keys: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_objmgr_peer) -> u32>, // offset=32
    pub get_rxpn: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut u8, u16) -> u32>, // offset=40
}
unsafe impl Sync for wlan_lmac_if_crypto_rx_ops {}
const _: [(); 48] = [(); core::mem::size_of::<wlan_lmac_if_crypto_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_crypto_rx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_rx_ops, crypto_encap)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_rx_ops, crypto_decap)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_rx_ops, crypto_enmic)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_rx_ops, crypto_demic)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_rx_ops, set_peer_wep_keys)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_rx_ops, get_rxpn)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_crypto_tx_ops {
    _pad_0: [u8; 8],
    pub setkey: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_crypto_key, *mut u8, u32) -> u32>, // offset=8
    pub delkey: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_crypto_key, *mut u8, u32) -> u32>, // offset=16
    _pad_1: [u8; 8],
    pub set_key: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_crypto_key, u32) -> u32>, // offset=32
    pub getpn: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut u8, u8, u32) -> u32>, // offset=40
    pub set_ltf_keyseed: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_crypto_ltf_keyseed_data) -> u32>, // offset=48
    pub set_vdev_param: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32, u32, u32) -> u32>, // offset=56
    pub register_events: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=64
    pub deregister_events: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=72
}
unsafe impl Sync for wlan_lmac_if_crypto_tx_ops {}
const _: [(); 80] = [(); core::mem::size_of::<wlan_lmac_if_crypto_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_crypto_tx_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_tx_ops, setkey)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_tx_ops, delkey)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_tx_ops, set_key)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_tx_ops, getpn)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_tx_ops, set_ltf_keyseed)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_tx_ops, set_vdev_param)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_tx_ops, register_events)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_lmac_if_crypto_tx_ops, deregister_events)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_direct_buf_rx_tx_ops {
    pub direct_buf_rx_module_register: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u8, *mut dbr_module_config, Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut direct_buf_rx_data) -> bool>) -> u32>, // offset=0
    pub direct_buf_rx_module_unregister: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u8) -> u32>, // offset=8
    _pad_0: [u8; 40],
    pub direct_buf_rx_stop_ring_debug: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u8) -> u32>, // offset=56
    _pad_1: [u8; 8],
    pub direct_buf_rx_stop_buffer_poisoning: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u8) -> u32>, // offset=72
}
unsafe impl Sync for wlan_lmac_if_direct_buf_rx_tx_ops {}
const _: [(); 80] = [(); core::mem::size_of::<wlan_lmac_if_direct_buf_rx_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_direct_buf_rx_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_direct_buf_rx_tx_ops, direct_buf_rx_module_register)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_direct_buf_rx_tx_ops, direct_buf_rx_module_unregister)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_lmac_if_direct_buf_rx_tx_ops, direct_buf_rx_stop_ring_debug)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_lmac_if_direct_buf_rx_tx_ops, direct_buf_rx_stop_buffer_poisoning)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_ftm_rx_ops {
    pub ftm_ev_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut u8, u32) -> u32>, // offset=0
}
unsafe impl Sync for wlan_lmac_if_ftm_rx_ops {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_lmac_if_ftm_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_ftm_rx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_ftm_rx_ops, ftm_ev_handler)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_ftm_tx_ops {
    pub ftm_attach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=0
    pub ftm_detach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=8
    pub ftm_cmd_send: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut u8, u32, u8) -> u32>, // offset=16
}
unsafe impl Sync for wlan_lmac_if_ftm_tx_ops {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_lmac_if_ftm_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_ftm_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_ftm_tx_ops, ftm_attach)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_ftm_tx_ops, ftm_detach)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_ftm_tx_ops, ftm_cmd_send)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_gpio_tx_ops {
    pub set_gpio_config: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut gpio_config_params) -> u32>, // offset=0
    pub set_gpio_output: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut gpio_output_params) -> u32>, // offset=8
}
unsafe impl Sync for wlan_lmac_if_gpio_tx_ops {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_lmac_if_gpio_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_gpio_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_gpio_tx_ops, set_gpio_config)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_gpio_tx_ops, set_gpio_output)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_green_ap_tx_ops {
    pub enable_egap: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut wlan_green_ap_egap_params) -> u32>, // offset=0
    pub ps_on_off_send: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, bool, u8) -> u32>, // offset=8
    pub reset_dev: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>, // offset=16
    pub get_current_channel: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u16>, // offset=24
    pub get_current_channel_flags: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u64>, // offset=32
    pub get_capab: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>, // offset=40
    pub ll_ps: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut green_ap_ll_ps_cmd_param) -> u32>, // offset=48
}
unsafe impl Sync for wlan_lmac_if_green_ap_tx_ops {}
const _: [(); 56] = [(); core::mem::size_of::<wlan_lmac_if_green_ap_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_green_ap_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_green_ap_tx_ops, enable_egap)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_green_ap_tx_ops, ps_on_off_send)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_green_ap_tx_ops, reset_dev)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_green_ap_tx_ops, get_current_channel)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_green_ap_tx_ops, get_current_channel_flags)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_green_ap_tx_ops, get_capab)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_green_ap_tx_ops, ll_ps)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_mgmt_txrx_tx_ops {
    pub mgmt_tx_send: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>, // offset=0
    pub beacon_send: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut sk_buff) -> u32>, // offset=8
    _pad_0: [u8; 8],
    pub tx_drain_nbuf_op: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut sk_buff)>, // offset=24
    pub reg_ev_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=32
    pub unreg_ev_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=40
    pub rx_frame_legacy_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut sk_buff, *mut mgmt_rx_event_params) -> u32>, // offset=48
}
unsafe impl Sync for wlan_lmac_if_mgmt_txrx_tx_ops {}
const _: [(); 56] = [(); core::mem::size_of::<wlan_lmac_if_mgmt_txrx_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_mgmt_txrx_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_mgmt_txrx_tx_ops, mgmt_tx_send)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_mgmt_txrx_tx_ops, beacon_send)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_mgmt_txrx_tx_ops, tx_drain_nbuf_op)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_mgmt_txrx_tx_ops, reg_ev_handler)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_mgmt_txrx_tx_ops, unreg_ev_handler)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_mgmt_txrx_tx_ops, rx_frame_legacy_handler)];

// kernel-abi | clang sizeof=288 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_mlme_tx_ops {
    _pad_0: [u8; 8],
    pub vdev_mlme_attach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=8
    pub vdev_mlme_detach: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=16
    _pad_1: [u8; 192],
    pub psoc_vdev_rsp_timer_inuse: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8) -> u32>, // offset=216
    _pad_2: [u8; 64],
}
unsafe impl Sync for wlan_lmac_if_mlme_tx_ops {}
const _: [(); 288] = [(); core::mem::size_of::<wlan_lmac_if_mlme_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_mlme_tx_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_mlme_tx_ops, vdev_mlme_attach)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_mlme_tx_ops, vdev_mlme_detach)];
const _: [(); 216] = [(); core::mem::offset_of!(wlan_lmac_if_mlme_tx_ops, psoc_vdev_rsp_timer_inuse)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_mlo_rx_ops {
    pub process_link_set_active_resp: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mlo_link_set_active_resp) -> u32>, // offset=0
    pub process_mlo_vdev_tid_to_link_map_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mlo_vdev_host_tid_to_link_map_resp) -> u32>, // offset=8
    pub mlo_link_removal_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mlo_link_removal_evt_params) -> u32>, // offset=16
    pub process_mlo_link_state_info_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut ml_link_state_info_event) -> u32>, // offset=24
    pub mlo_link_disable_request_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, // offset=32
    pub mlo_link_switch_request_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, // offset=40
    pub mlo_link_state_switch_event_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mlo_link_switch_state_info) -> u32>, // offset=48
    pub trace_link_set_active_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mlo_link_set_active_param, *mut mlo_link_set_active_resp)>, // offset=56
}
unsafe impl Sync for wlan_lmac_if_mlo_rx_ops {}
const _: [(); 64] = [(); core::mem::size_of::<wlan_lmac_if_mlo_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_mlo_rx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_rx_ops, process_link_set_active_resp)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_rx_ops, process_mlo_vdev_tid_to_link_map_event)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_rx_ops, mlo_link_removal_handler)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_rx_ops, process_mlo_link_state_info_event)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_rx_ops, mlo_link_disable_request_handler)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_rx_ops, mlo_link_switch_request_handler)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_rx_ops, mlo_link_state_switch_event_handler)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_rx_ops, trace_link_set_active_cb)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_mlo_tx_ops {
    pub register_events: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=0
    pub unregister_events: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=8
    pub link_set_active: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mlo_link_set_active_param) -> u32>, // offset=16
    pub request_link_state_info_cmd: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mlo_link_state_cmd_params) -> u32>, // offset=24
    pub send_link_set_bss_params_cmd: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mlo_link_bss_params) -> u32>, // offset=32
    pub send_tid_to_link_mapping: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_t2lm_info) -> u32>, // offset=40
    pub send_link_removal_cmd: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *const mlo_link_removal_cmd_params) -> u32>, // offset=48
    pub send_vdev_pause: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut mlo_vdev_pause) -> u32>, // offset=56
    pub send_mlo_link_switch_cnf_cmd: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_mlo_link_switch_cnf) -> u32>, // offset=64
    pub send_wsi_link_info_cmd: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut mlo_wsi_link_stats) -> u32>, // offset=72
}
unsafe impl Sync for wlan_lmac_if_mlo_tx_ops {}
const _: [(); 80] = [(); core::mem::size_of::<wlan_lmac_if_mlo_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_mlo_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_tx_ops, register_events)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_tx_ops, unregister_events)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_tx_ops, link_set_active)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_tx_ops, request_link_state_info_cmd)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_tx_ops, send_link_set_bss_params_cmd)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_tx_ops, send_tid_to_link_mapping)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_tx_ops, send_link_removal_cmd)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_tx_ops, send_vdev_pause)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_tx_ops, send_mlo_link_switch_cnf_cmd)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_lmac_if_mlo_tx_ops, send_wsi_link_info_cmd)];

// kernel-abi | clang sizeof=1368 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_rx_ops {
    _pad_0: [u8; 56],
    pub scan: wlan_lmac_if_scan_rx_ops, // offset=56
    _pad_1: [u8; 136],
    pub cfr_rx_ops: wlan_lmac_if_cfr_rx_ops, // offset=216
    pub sptrl_rx_ops: wlan_lmac_if_sptrl_rx_ops, // offset=256
    pub crypto_rx_ops: wlan_lmac_if_crypto_rx_ops, // offset=328
    _pad_2: [u8; 832],
    pub ftm_rx_ops: wlan_lmac_if_ftm_rx_ops, // offset=1208
    _pad_3: [u8; 152],
}
unsafe impl Sync for wlan_lmac_if_rx_ops {}
const _: [(); 1368] = [(); core::mem::size_of::<wlan_lmac_if_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_rx_ops>()];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_lmac_if_rx_ops, scan)];
const _: [(); 216] = [(); core::mem::offset_of!(wlan_lmac_if_rx_ops, cfr_rx_ops)];
const _: [(); 256] = [(); core::mem::offset_of!(wlan_lmac_if_rx_ops, sptrl_rx_ops)];
const _: [(); 328] = [(); core::mem::offset_of!(wlan_lmac_if_rx_ops, crypto_rx_ops)];
const _: [(); 1208] = [(); core::mem::offset_of!(wlan_lmac_if_rx_ops, ftm_rx_ops)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_scan_rx_ops {
    pub scan_ev_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut scan_event_info) -> u32>, // offset=0
    pub scan_set_max_active_scans: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u32) -> u32>, // offset=8
    pub cached_scan_report_ev_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>, // offset=16
}
unsafe impl Sync for wlan_lmac_if_scan_rx_ops {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_lmac_if_scan_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_scan_rx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_scan_rx_ops, scan_ev_handler)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_scan_rx_ops, scan_set_max_active_scans)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_scan_rx_ops, cached_scan_report_ev_handler)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_scan_tx_ops {
    pub scan_start: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut scan_start_request) -> u32>, // offset=0
    pub scan_cancel: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut scan_cancel_param) -> u32>, // offset=8
    pub pno_start: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut pno_scan_req_params) -> u32>, // offset=16
    pub pno_stop: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8) -> u32>, // offset=24
    pub obss_disable: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8) -> u32>, // offset=32
    pub scan_reg_ev_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, // offset=40
    pub scan_unreg_ev_handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, // offset=48
    _pad_0: [u8; 8],
    pub is_platform_eht_capable: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8) -> bool>, // offset=64
    pub get_cached_scan_report: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>, // offset=72
    pub get_cached_scan_report_fw_cap: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> bool>, // offset=80
}
unsafe impl Sync for wlan_lmac_if_scan_tx_ops {}
const _: [(); 88] = [(); core::mem::size_of::<wlan_lmac_if_scan_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_scan_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_scan_tx_ops, scan_start)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_scan_tx_ops, scan_cancel)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_scan_tx_ops, pno_start)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_scan_tx_ops, pno_stop)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_scan_tx_ops, obss_disable)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_scan_tx_ops, scan_reg_ev_handler)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_scan_tx_ops, scan_unreg_ev_handler)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_lmac_if_scan_tx_ops, is_platform_eht_capable)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_lmac_if_scan_tx_ops, get_cached_scan_report)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_lmac_if_scan_tx_ops, get_cached_scan_report_fw_cap)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_sptrl_rx_ops {
    pub sptrlro_get_pdev_target_handle: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> *mut core::ffi::c_void>, // offset=0
    pub sptrlro_get_psoc_target_handle: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> *mut core::ffi::c_void>, // offset=8
    pub sptrlro_vdev_get_chan_freq: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> i16>, // offset=16
    pub sptrlro_vdev_get_chan_freq_seg2: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> i16>, // offset=24
    pub sptrlro_vdev_get_ch_width: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> u32>, // offset=32
    pub sptrlro_vdev_get_sec20chan_freq_mhz: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut u16) -> i32>, // offset=40
    pub sptrlro_spectral_is_feature_disabled_pdev: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> bool>, // offset=48
    pub sptrlro_spectral_is_feature_disabled_psoc: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> bool>, // offset=56
    pub sptrlro_scan_complete_event: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_scan_event) -> u32>, // offset=64
}
unsafe impl Sync for wlan_lmac_if_sptrl_rx_ops {}
const _: [(); 72] = [(); core::mem::size_of::<wlan_lmac_if_sptrl_rx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_sptrl_rx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_rx_ops, sptrlro_get_pdev_target_handle)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_rx_ops, sptrlro_get_psoc_target_handle)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_rx_ops, sptrlro_vdev_get_chan_freq)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_rx_ops, sptrlro_vdev_get_chan_freq_seg2)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_rx_ops, sptrlro_vdev_get_ch_width)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_rx_ops, sptrlro_vdev_get_sec20chan_freq_mhz)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_rx_ops, sptrlro_spectral_is_feature_disabled_pdev)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_rx_ops, sptrlro_spectral_is_feature_disabled_psoc)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_rx_ops, sptrlro_scan_complete_event)];

// kernel-abi | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_sptrl_tx_ops {
    pub sptrlto_pdev_spectral_init: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> *mut core::ffi::c_void>, // offset=0
    pub sptrlto_pdev_spectral_deinit: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev)>, // offset=8
    pub sptrlto_psoc_spectral_init: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> *mut core::ffi::c_void>, // offset=16
    pub sptrlto_psoc_spectral_deinit: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc)>, // offset=24
    pub sptrlto_set_spectral_config: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *const spectral_cp_param, u32, *mut u32) -> u32>, // offset=32
    pub sptrlto_get_spectral_config: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_config, u32) -> u32>, // offset=40
    pub sptrlto_start_spectral_scan: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u8, u32, *mut u32) -> u32>, // offset=48
    pub sptrlto_stop_spectral_scan: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32, *mut u32) -> u32>, // offset=56
    pub sptrlto_is_spectral_active: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> bool>, // offset=64
    pub sptrlto_is_spectral_enabled: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> bool>, // offset=72
    pub sptrlto_set_debug_level: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, u32) -> u32>, // offset=80
    pub sptrlto_get_debug_level: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>, // offset=88
    pub sptrlto_get_spectral_capinfo: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_caps) -> u32>, // offset=96
    pub sptrlto_get_spectral_diagstats: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_diag_stats) -> u32>, // offset=104
    pub sptrlto_register_spectral_wmi_ops: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut spectral_wmi_ops) -> u32>, // offset=112
    pub sptrlto_register_spectral_tgt_ops: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut spectral_tgt_ops) -> u32>, // offset=120
    pub sptrlto_register_buffer_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut spectral_buffer_cb)>, // offset=128
    pub sptrlto_use_broadcast: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, bool) -> u32>, // offset=136
    pub sptrlto_deregister_buffer_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev)>, // offset=144
    pub sptrlto_process_spectral_report: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> i32>, // offset=152
    _pad_0: [u8; 8],
    pub sptrlto_direct_dma_support: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> bool>, // offset=168
    pub sptrlto_check_and_do_dbr_ring_debug: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>, // offset=176
    pub sptrlto_check_and_do_dbr_buff_debug: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>, // offset=184
    pub sptrlto_register_events: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=192
    pub sptrlto_unregister_events: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=200
    pub sptrlto_init_pdev_feature_caps: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>, // offset=208
}
unsafe impl Sync for wlan_lmac_if_sptrl_tx_ops {}
const _: [(); 216] = [(); core::mem::size_of::<wlan_lmac_if_sptrl_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_sptrl_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_pdev_spectral_init)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_pdev_spectral_deinit)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_psoc_spectral_init)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_psoc_spectral_deinit)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_set_spectral_config)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_get_spectral_config)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_start_spectral_scan)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_stop_spectral_scan)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_is_spectral_active)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_is_spectral_enabled)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_set_debug_level)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_get_debug_level)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_get_spectral_capinfo)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_get_spectral_diagstats)];
const _: [(); 112] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_register_spectral_wmi_ops)];
const _: [(); 120] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_register_spectral_tgt_ops)];
const _: [(); 128] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_register_buffer_cb)];
const _: [(); 136] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_use_broadcast)];
const _: [(); 144] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_deregister_buffer_cb)];
const _: [(); 152] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_process_spectral_report)];
const _: [(); 168] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_direct_dma_support)];
const _: [(); 176] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_check_and_do_dbr_ring_debug)];
const _: [(); 184] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_check_and_do_dbr_buff_debug)];
const _: [(); 192] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_register_events)];
const _: [(); 200] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_unregister_events)];
const _: [(); 208] = [(); core::mem::offset_of!(wlan_lmac_if_sptrl_tx_ops, sptrlto_init_pdev_feature_caps)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_target_tx_ops {
    _pad_0: [u8; 72],
    pub tgt_get_tgt_type: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=72
    _pad_1: [u8; 8],
    pub tgt_get_tgt_revision: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=88
}
unsafe impl Sync for wlan_lmac_if_target_tx_ops {}
const _: [(); 96] = [(); core::mem::size_of::<wlan_lmac_if_target_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_target_tx_ops>()];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_lmac_if_target_tx_ops, tgt_get_tgt_type)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_lmac_if_target_tx_ops, tgt_get_tgt_revision)];

// kernel-abi | clang sizeof=2192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_lmac_if_tx_ops {
    pub mgmt_txrx_tx_ops: wlan_lmac_if_mgmt_txrx_tx_ops, // offset=0
    pub scan: wlan_lmac_if_scan_tx_ops, // offset=56
    _pad_0: [u8; 240],
    pub cfr_tx_ops: wlan_lmac_if_cfr_tx_ops, // offset=384
    pub sptrl_tx_ops: wlan_lmac_if_sptrl_tx_ops, // offset=488
    pub crypto_tx_ops: wlan_lmac_if_crypto_tx_ops, // offset=704
    _pad_1: [u8; 832],
    pub target_tx_ops: wlan_lmac_if_target_tx_ops, // offset=1616
    pub dbr_tx_ops: wlan_lmac_if_direct_buf_rx_tx_ops, // offset=1712
    pub green_ap_tx_ops: wlan_lmac_if_green_ap_tx_ops, // offset=1792
    pub ftm_tx_ops: wlan_lmac_if_ftm_tx_ops, // offset=1848
    _pad_2: [u8; 48],
    pub gpio_ops: wlan_lmac_if_gpio_tx_ops, // offset=1920
    pub mlo_ops: wlan_lmac_if_mlo_tx_ops, // offset=1936
    _pad_3: [u8; 176],
}
unsafe impl Sync for wlan_lmac_if_tx_ops {}
const _: [(); 2192] = [(); core::mem::size_of::<wlan_lmac_if_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_lmac_if_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, mgmt_txrx_tx_ops)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, scan)];
const _: [(); 384] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, cfr_tx_ops)];
const _: [(); 488] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, sptrl_tx_ops)];
const _: [(); 704] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, crypto_tx_ops)];
const _: [(); 1616] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, target_tx_ops)];
const _: [(); 1712] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, dbr_tx_ops)];
const _: [(); 1792] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, green_ap_tx_ops)];
const _: [(); 1848] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, ftm_tx_ops)];
const _: [(); 1920] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, gpio_ops)];
const _: [(); 1936] = [(); core::mem::offset_of!(wlan_lmac_if_tx_ops, mlo_ops)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_logically_del_peer {
    pub list: list_head, // offset=0
    pub peer: *mut wlan_objmgr_peer, // offset=16
}
unsafe impl Sync for wlan_logically_del_peer {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_logically_del_peer>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_logically_del_peer>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_logically_del_peer, list)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_logically_del_peer, peer)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_ml_vdev_aid_mgr {
    pub aid_bitmap: [u64; 32], // offset=0
    pub start_aid: u16, // offset=256
    pub max_aid: u16, // offset=258
    _pad_0: [u8; 4],
    pub aid_mgr: [*mut wlan_vdev_aid_mgr; 2], // offset=264
}
unsafe impl Sync for wlan_ml_vdev_aid_mgr {}
const _: [(); 280] = [(); core::mem::size_of::<wlan_ml_vdev_aid_mgr>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_ml_vdev_aid_mgr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_ml_vdev_aid_mgr, aid_bitmap)];
const _: [(); 256] = [(); core::mem::offset_of!(wlan_ml_vdev_aid_mgr, start_aid)];
const _: [(); 258] = [(); core::mem::offset_of!(wlan_ml_vdev_aid_mgr, max_aid)];
const _: [(); 264] = [(); core::mem::offset_of!(wlan_ml_vdev_aid_mgr, aid_mgr)];

// kernel-abi | clang sizeof=7312 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlan_mlme_cfg {
    _pad_0: [u8; 1688],
    pub lfr: wlan_mlme_lfr_cfg, // offset=1688
    _pad_1: [u8; 4540],
}
unsafe impl Sync for wlan_mlme_cfg {}
const _: [(); 7312] = [(); core::mem::size_of::<wlan_mlme_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlme_cfg>()];
const _: [(); 1688] = [(); core::mem::offset_of!(wlan_mlme_cfg, lfr)];

// kernel-abi | clang sizeof=1084 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlme_lfr_cfg {
    _pad_0: [u8; 876],
    pub rso_user_config: rso_config_params, // offset=876
    _pad_1: [u8; 20],
}
unsafe impl Sync for wlan_mlme_lfr_cfg {}
const _: [(); 1084] = [(); core::mem::size_of::<wlan_mlme_lfr_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_mlme_lfr_cfg>()];
const _: [(); 876] = [(); core::mem::offset_of!(wlan_mlme_lfr_cfg, rso_user_config)];

// kernel-abi | clang sizeof=7776 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlme_psoc_ext_obj {
    pub cfg: wlan_mlme_cfg, // offset=0
    _pad_0: [u8; 464],
}
unsafe impl Sync for wlan_mlme_psoc_ext_obj {}
const _: [(); 7776] = [(); core::mem::size_of::<wlan_mlme_psoc_ext_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlme_psoc_ext_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlme_psoc_ext_obj, cfg)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_ap {
    pub num_ml_vdevs: u8, // offset=0
    _pad_0: [u8; 7],
    pub ml_aid_mgr: *mut wlan_ml_vdev_aid_mgr, // offset=8
    _pad_1: [u8; 40],
    pub mlo_vdev_quiet_bmap: [u64; 1], // offset=56
    pub mlo_vdev_up_bmap: [u64; 1], // offset=64
    pub assoc_list: wlan_mlo_sta_assoc_pending_list, // offset=72
    pub mlo_link_reject: u32, // offset=176
    _pad_2: [u8; 4],
}
unsafe impl Sync for wlan_mlo_ap {}
const _: [(); 184] = [(); core::mem::size_of::<wlan_mlo_ap>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlo_ap>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_ap, num_ml_vdevs)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_mlo_ap, ml_aid_mgr)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_mlo_ap, mlo_vdev_quiet_bmap)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_mlo_ap, mlo_vdev_up_bmap)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_mlo_ap, assoc_list)];
const _: [(); 176] = [(); core::mem::offset_of!(wlan_mlo_ap, mlo_link_reject)];

// kernel-abi | clang sizeof=3264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_dev_context {
    pub node: list_head, // offset=0
    pub mld_id: u8, // offset=16
    pub mld_addr: qdf_mac_addr, // offset=17
    _pad_0: [u8; 1],
    pub wlan_vdev_list: [*mut wlan_objmgr_vdev; 2], // offset=24
    pub wlan_vdev_count: u16, // offset=40
    pub wlan_bridge_vdev_count: u16, // offset=42
    _pad_1: [u8; 4],
    pub mlo_peer_list: wlan_mlo_peer_list, // offset=48
    _pad_2: [u8; 528],
    pub sta_ctx: *mut wlan_mlo_sta, // offset=2152
    pub ap_ctx: *mut wlan_mlo_ap, // offset=2160
    pub t2lm_ctx: wlan_t2lm_context, // offset=2168
    pub epcs_ctx: wlan_epcs_context, // offset=2984
    pub link_ctx: *mut mlo_link_switch_context, // offset=3248
    pub mlo_max_recom_simult_links: u8, // offset=3256
    pub mlo_extmld_cap_advertisement: bool, // offset=3257
    _pad_3: [u8; 6],
}
unsafe impl Sync for wlan_mlo_dev_context {}
const _: [(); 3264] = [(); core::mem::size_of::<wlan_mlo_dev_context>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlo_dev_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_dev_context, node)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_mlo_dev_context, mld_id)];
const _: [(); 17] = [(); core::mem::offset_of!(wlan_mlo_dev_context, mld_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_mlo_dev_context, wlan_vdev_list)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_mlo_dev_context, wlan_vdev_count)];
const _: [(); 42] = [(); core::mem::offset_of!(wlan_mlo_dev_context, wlan_bridge_vdev_count)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_mlo_dev_context, mlo_peer_list)];
const _: [(); 2152] = [(); core::mem::offset_of!(wlan_mlo_dev_context, sta_ctx)];
const _: [(); 2160] = [(); core::mem::offset_of!(wlan_mlo_dev_context, ap_ctx)];
const _: [(); 2168] = [(); core::mem::offset_of!(wlan_mlo_dev_context, t2lm_ctx)];
const _: [(); 2984] = [(); core::mem::offset_of!(wlan_mlo_dev_context, epcs_ctx)];
const _: [(); 3248] = [(); core::mem::offset_of!(wlan_mlo_dev_context, link_ctx)];
const _: [(); 3256] = [(); core::mem::offset_of!(wlan_mlo_dev_context, mlo_max_recom_simult_links)];
const _: [(); 3257] = [(); core::mem::offset_of!(wlan_mlo_dev_context, mlo_extmld_cap_advertisement)];

// kernel-abi | clang sizeof=2 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct wlan_mlo_eml_cap {
    _pad_0: [u8; 2],
}
unsafe impl Sync for wlan_mlo_eml_cap {}
impl wlan_mlo_eml_cap {
    #[inline(always)]
    pub const unsafe fn __bf_get_emlsr_supp(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_emlsr_supp(this: *mut Self, __val: u16) {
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
const _: [(); 2] = [(); core::mem::size_of::<wlan_mlo_eml_cap>()];
const _: [(); 2] = [(); core::mem::align_of::<wlan_mlo_eml_cap>()];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_key_mgmt {
    pub keys_saved: bool, // offset=0
    pub link_id: u8, // offset=1
}
unsafe impl Sync for wlan_mlo_key_mgmt {}
const _: [(); 2] = [(); core::mem::size_of::<wlan_mlo_key_mgmt>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_mlo_key_mgmt>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_key_mgmt, keys_saved)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_mlo_key_mgmt, link_id)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct wlan_mlo_link_mac_update {
    _pad_0: [u8; 4],
    pub link_mac_info: [mlo_vdev_link_mac_info; 3], // offset=4
    _pad_1: [u8; 3],
}
unsafe impl Sync for wlan_mlo_link_mac_update {}
const _: [(); 28] = [(); core::mem::size_of::<wlan_mlo_link_mac_update>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_mlo_link_mac_update>()];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_mlo_link_mac_update, link_mac_info)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_link_peer_entry {
    pub link_peer: *mut wlan_objmgr_peer, // offset=0
    pub link_addr: qdf_mac_addr, // offset=8
    pub link_ix: u8, // offset=14
    pub is_primary: bool, // offset=15
    pub hw_link_id: u8, // offset=16
    _pad_0: [u8; 7],
    pub assoc_rsp_buf: *mut sk_buff, // offset=24
    pub peer_assoc_sent: bool, // offset=32
    _pad_1: [u8; 7],
}
unsafe impl Sync for wlan_mlo_link_peer_entry {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_mlo_link_peer_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlo_link_peer_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_link_peer_entry, link_peer)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_mlo_link_peer_entry, link_addr)];
const _: [(); 14] = [(); core::mem::offset_of!(wlan_mlo_link_peer_entry, link_ix)];
const _: [(); 15] = [(); core::mem::offset_of!(wlan_mlo_link_peer_entry, is_primary)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_mlo_link_peer_entry, hw_link_id)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_mlo_link_peer_entry, assoc_rsp_buf)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_mlo_link_peer_entry, peer_assoc_sent)];

// kernel-abi | clang sizeof=16 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_link_reject_req {
    pub vdev_id: u8, // offset=0
    pub rej_ieee_link_id: u8, // offset=1
    pub rej_ap_link_addr: qdf_mac_addr, // offset=2
    pub acc_ieee_link_id: u8, // offset=8
    pub acc_ap_link_addr: qdf_mac_addr, // offset=9
    pub link_reject_update_in_progress: bool, // offset=15
}
unsafe impl Sync for wlan_mlo_link_reject_req {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_mlo_link_reject_req>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_mlo_link_reject_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_link_reject_req, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_mlo_link_reject_req, rej_ieee_link_id)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_mlo_link_reject_req, rej_ap_link_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_mlo_link_reject_req, acc_ieee_link_id)];
const _: [(); 9] = [(); core::mem::offset_of!(wlan_mlo_link_reject_req, acc_ap_link_addr)];
const _: [(); 15] = [(); core::mem::offset_of!(wlan_mlo_link_reject_req, link_reject_update_in_progress)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_link_switch_cnf {
    pub vdev_id: u32, // offset=0
    pub status: u32, // offset=4
    pub reason: u32, // offset=8
}
unsafe impl Sync for wlan_mlo_link_switch_cnf {}
const _: [(); 12] = [(); core::mem::size_of::<wlan_mlo_link_switch_cnf>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_mlo_link_switch_cnf>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_link_switch_cnf, vdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_mlo_link_switch_cnf, status)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_mlo_link_switch_cnf, reason)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_link_switch_notifier {
    pub in_use: bool, // offset=0
    _pad_0: [u8; 7],
    pub cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_mlo_link_switch_req, u32) -> u32>, // offset=8
}
unsafe impl Sync for wlan_mlo_link_switch_notifier {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_mlo_link_switch_notifier>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlo_link_switch_notifier>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_link_switch_notifier, in_use)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_mlo_link_switch_notifier, cb)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlan_mlo_link_switch_req {
    pub vdev_id: u8, // offset=0
    pub curr_ieee_link_id: u8, // offset=1
    pub new_ieee_link_id: u8, // offset=2
    pub peer_mld_addr: qdf_mac_addr, // offset=3
    _pad_0: [u8; 3],
    pub new_primary_freq: u32, // offset=12
    pub new_phymode: u32, // offset=16
    pub state: u32, // offset=20
    pub reason: u32, // offset=24
    pub restore_vdev_flag: bool, // offset=28
    _pad_1: [u8; 11],
}
unsafe impl Sync for wlan_mlo_link_switch_req {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_mlo_link_switch_req>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlo_link_switch_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_link_switch_req, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_mlo_link_switch_req, curr_ieee_link_id)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_mlo_link_switch_req, new_ieee_link_id)];
const _: [(); 3] = [(); core::mem::offset_of!(wlan_mlo_link_switch_req, peer_mld_addr)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_mlo_link_switch_req, new_primary_freq)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_mlo_link_switch_req, new_phymode)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_mlo_link_switch_req, state)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_mlo_link_switch_req, reason)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_mlo_link_switch_req, restore_vdev_flag)];

// kernel-abi | clang sizeof=800 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_peer_context {
    pub peer_node: list_head, // offset=0
    pub peer_list: [wlan_mlo_link_peer_entry; 2], // offset=16
    pub link_peer_cnt: u8, // offset=96
    pub max_links: u8, // offset=97
    pub link_asresp_cnt: u8, // offset=98
    _pad_0: [u8; 1],
    pub mlo_peer_id: u32, // offset=100
    pub peer_mld_addr: qdf_mac_addr, // offset=104
    _pad_1: [u8; 50],
    pub assoc_id: u16, // offset=160
    pub primary_umac_psoc_id: u8, // offset=162
    _pad_2: [u8; 1],
    pub ref_cnt: atomic_t, // offset=164
    pub ml_dev: *mut wlan_mlo_dev_context, // offset=168
    pub mlpeer_state: u32, // offset=176
    pub avg_link_rssi: i8, // offset=180
    _pad_3: [u8; 3],
    pub t2lm_policy: wlan_mlo_peer_t2lm_policy, // offset=184
    _pad_4: [u8; 4],
    pub epcs_info: wlan_mlo_peer_epcs_info, // offset=528
    _pad_5: [u8; 2],
    pub mlpeer_emlcap: wlan_mlo_eml_cap, // offset=578
    _pad_6: [u8; 16],
    pub migrate_primary_umac_psoc_id: u8, // offset=596
    pub primary_umac_migration_in_progress: bool, // offset=597
    _pad_7: [u8; 2],
    pub ttlm_sm: ttlm_state_sm, // offset=600
    pub ttlm_request_timer: qdf_mc_timer_s, // offset=656
}
unsafe impl Sync for wlan_mlo_peer_context {}
const _: [(); 800] = [(); core::mem::size_of::<wlan_mlo_peer_context>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlo_peer_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_peer_context, peer_node)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_mlo_peer_context, peer_list)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_mlo_peer_context, link_peer_cnt)];
const _: [(); 97] = [(); core::mem::offset_of!(wlan_mlo_peer_context, max_links)];
const _: [(); 98] = [(); core::mem::offset_of!(wlan_mlo_peer_context, link_asresp_cnt)];
const _: [(); 100] = [(); core::mem::offset_of!(wlan_mlo_peer_context, mlo_peer_id)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_mlo_peer_context, peer_mld_addr)];
const _: [(); 160] = [(); core::mem::offset_of!(wlan_mlo_peer_context, assoc_id)];
const _: [(); 162] = [(); core::mem::offset_of!(wlan_mlo_peer_context, primary_umac_psoc_id)];
const _: [(); 164] = [(); core::mem::offset_of!(wlan_mlo_peer_context, ref_cnt)];
const _: [(); 168] = [(); core::mem::offset_of!(wlan_mlo_peer_context, ml_dev)];
const _: [(); 176] = [(); core::mem::offset_of!(wlan_mlo_peer_context, mlpeer_state)];
const _: [(); 180] = [(); core::mem::offset_of!(wlan_mlo_peer_context, avg_link_rssi)];
const _: [(); 184] = [(); core::mem::offset_of!(wlan_mlo_peer_context, t2lm_policy)];
const _: [(); 528] = [(); core::mem::offset_of!(wlan_mlo_peer_context, epcs_info)];
const _: [(); 578] = [(); core::mem::offset_of!(wlan_mlo_peer_context, mlpeer_emlcap)];
const _: [(); 596] = [(); core::mem::offset_of!(wlan_mlo_peer_context, migrate_primary_umac_psoc_id)];
const _: [(); 597] = [(); core::mem::offset_of!(wlan_mlo_peer_context, primary_umac_migration_in_progress)];
const _: [(); 600] = [(); core::mem::offset_of!(wlan_mlo_peer_context, ttlm_sm)];
const _: [(); 656] = [(); core::mem::offset_of!(wlan_mlo_peer_context, ttlm_request_timer)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlan_mlo_peer_epcs_info {
    _pad_0: [u8; 40],
    pub state: u32, // offset=40
    pub self_gen_dialog_token: u8, // offset=44
    _pad_1: [u8; 3],
}
unsafe impl Sync for wlan_mlo_peer_epcs_info {}
const _: [(); 48] = [(); core::mem::size_of::<wlan_mlo_peer_epcs_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlo_peer_epcs_info>()];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_mlo_peer_epcs_info, state)];
const _: [(); 44] = [(); core::mem::offset_of!(wlan_mlo_peer_epcs_info, self_gen_dialog_token)];

// kernel-abi | clang sizeof=1576 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_peer_list {
    pub peer_hash: [qdf_list_s; 64], // offset=0
    _pad_0: [u8; 40],
}
unsafe impl Sync for wlan_mlo_peer_list {}
const _: [(); 1576] = [(); core::mem::size_of::<wlan_mlo_peer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlo_peer_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_peer_list, peer_hash)];

// kernel-abi | clang sizeof=340 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_peer_t2lm_policy {
    pub self_gen_dialog_token: u8, // offset=0
    _pad_0: [u8; 3],
    pub t2lm_enable_val: u32, // offset=4
    pub t2lm_negotiated_info: wlan_prev_t2lm_negotiated_info, // offset=8
    pub ongoing_tid_to_link_mapping: wlan_t2lm_onging_negotiation_info, // offset=168
}
unsafe impl Sync for wlan_mlo_peer_t2lm_policy {}
const _: [(); 340] = [(); core::mem::size_of::<wlan_mlo_peer_t2lm_policy>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_mlo_peer_t2lm_policy>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_peer_t2lm_policy, self_gen_dialog_token)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_mlo_peer_t2lm_policy, t2lm_enable_val)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_mlo_peer_t2lm_policy, t2lm_negotiated_info)];
const _: [(); 168] = [(); core::mem::offset_of!(wlan_mlo_peer_t2lm_policy, ongoing_tid_to_link_mapping)];

// kernel-abi | clang sizeof=1392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_sta {
    pub wlan_connect_req_links: [u64; 1], // offset=0
    pub wlan_connected_links: [u64; 1], // offset=8
    pub key_mgmt: [wlan_mlo_key_mgmt; 3], // offset=16
    _pad_0: [u8; 2],
    pub connect_req: *mut wlan_cm_connect_req, // offset=24
    pub copied_conn_req: *mut wlan_cm_connect_req, // offset=32
    _pad_1: [u8; 40],
    pub assoc_rsp: element_info, // offset=80
    pub mlo_quiet_status: [mlo_sta_quiet_status; 2], // offset=96
    _pad_2: [u8; 2],
    pub mlo_csa_param: [mlo_sta_csa_params; 2], // offset=104
    pub disconn_req: *mut wlan_cm_disconnect_req, // offset=184
    pub copied_reassoc_rsp: *mut wlan_cm_connect_resp, // offset=192
    pub ml_link_state: ml_link_state_cmd_info, // offset=200
    pub copied_t2lm_ie_assoc_rsp: wlan_t2lm_context, // offset=224
    pub ml_partner_info: mlo_partner_info, // offset=1040
    _pad_3: [u8; 4],
    pub link_force_ctx: wlan_link_force_context, // offset=1220
    pub emlsr_mode_req: u32, // offset=1360
    _pad_4: [u8; 1],
    pub ml_chan_switch_in_progress: bool, // offset=1365
    _pad_5: [u8; 2],
    pub ttlm_send_info: ttlm_send_cmd_info, // offset=1368
}
unsafe impl Sync for wlan_mlo_sta {}
const _: [(); 1392] = [(); core::mem::size_of::<wlan_mlo_sta>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlo_sta>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_sta, wlan_connect_req_links)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_mlo_sta, wlan_connected_links)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_mlo_sta, key_mgmt)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_mlo_sta, connect_req)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_mlo_sta, copied_conn_req)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_mlo_sta, assoc_rsp)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_mlo_sta, mlo_quiet_status)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_mlo_sta, mlo_csa_param)];
const _: [(); 184] = [(); core::mem::offset_of!(wlan_mlo_sta, disconn_req)];
const _: [(); 192] = [(); core::mem::offset_of!(wlan_mlo_sta, copied_reassoc_rsp)];
const _: [(); 200] = [(); core::mem::offset_of!(wlan_mlo_sta, ml_link_state)];
const _: [(); 224] = [(); core::mem::offset_of!(wlan_mlo_sta, copied_t2lm_ie_assoc_rsp)];
const _: [(); 1040] = [(); core::mem::offset_of!(wlan_mlo_sta, ml_partner_info)];
const _: [(); 1220] = [(); core::mem::offset_of!(wlan_mlo_sta, link_force_ctx)];
const _: [(); 1360] = [(); core::mem::offset_of!(wlan_mlo_sta, emlsr_mode_req)];
const _: [(); 1365] = [(); core::mem::offset_of!(wlan_mlo_sta, ml_chan_switch_in_progress)];
const _: [(); 1368] = [(); core::mem::offset_of!(wlan_mlo_sta, ttlm_send_info)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_sta_assoc_pending_list {
    pub peer_list: qdf_list_s, // offset=0
    pub is_timer_started: bool, // offset=24
    pub force_remove: bool, // offset=25
    _pad_0: [u8; 6],
    pub rem_peer_mld_mac: __qdf_timer_t, // offset=32
    pub list_lock: qdf_spinlock, // offset=88
}
unsafe impl Sync for wlan_mlo_sta_assoc_pending_list {}
const _: [(); 104] = [(); core::mem::size_of::<wlan_mlo_sta_assoc_pending_list>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlo_sta_assoc_pending_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_sta_assoc_pending_list, peer_list)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_mlo_sta_assoc_pending_list, is_timer_started)];
const _: [(); 25] = [(); core::mem::offset_of!(wlan_mlo_sta_assoc_pending_list, force_remove)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_mlo_sta_assoc_pending_list, rem_peer_mld_mac)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_mlo_sta_assoc_pending_list, list_lock)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_sta_entry {
    pub mac_node: list_head, // offset=0
    pub time: u64, // offset=16
    pub peer_mld_addr: qdf_mac_addr, // offset=24
    _pad_0: [u8; 2],
}
unsafe impl Sync for wlan_mlo_sta_entry {}
const _: [(); 32] = [(); core::mem::size_of::<wlan_mlo_sta_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_mlo_sta_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_sta_entry, mac_node)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_mlo_sta_entry, time)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_mlo_sta_entry, peer_mld_addr)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_mlo_t2lm_ie {
    pub disabled_link_bitmap: u16, // offset=0
    _pad_0: [u8; 2],
    pub t2lm: wlan_t2lm_info, // offset=4
}
unsafe impl Sync for wlan_mlo_t2lm_ie {}
const _: [(); 56] = [(); core::mem::size_of::<wlan_mlo_t2lm_ie>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_mlo_t2lm_ie>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_mlo_t2lm_ie, disabled_link_bitmap)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_mlo_t2lm_ie, t2lm)];

// kernel-abi | clang sizeof=11736 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_global {
    pub psoc: [*mut wlan_objmgr_psoc; 5], // offset=0
    pub mlo_ctx: *mut mlo_mgr_context, // offset=40
    pub psoc_create_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>; 54], // offset=48
    pub psoc_create_handler_arg: [*mut core::ffi::c_void; 54], // offset=480
    pub psoc_destroy_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>; 54], // offset=912
    pub psoc_destroy_handler_arg: [*mut core::ffi::c_void; 54], // offset=1344
    pub psoc_status_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void, u32)>; 54], // offset=1776
    pub psoc_status_handler_arg: [*mut core::ffi::c_void; 54], // offset=2208
    pub pdev_create_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>; 54], // offset=2640
    pub pdev_create_handler_arg: [*mut core::ffi::c_void; 54], // offset=3072
    pub pdev_destroy_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void) -> u32>; 54], // offset=3504
    pub pdev_destroy_handler_arg: [*mut core::ffi::c_void; 54], // offset=3936
    pub pdev_status_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut core::ffi::c_void, u32)>; 54], // offset=4368
    pub pdev_status_handler_arg: [*mut core::ffi::c_void; 54], // offset=4800
    pub vdev_create_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>; 54], // offset=5232
    pub vdev_create_handler_arg: [*mut core::ffi::c_void; 54], // offset=5664
    pub vdev_destroy_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void) -> u32>; 54], // offset=6096
    pub vdev_destroy_handler_arg: [*mut core::ffi::c_void; 54], // offset=6528
    pub vdev_peer_free_notify_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev)>; 54], // offset=6960
    pub vdev_status_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut core::ffi::c_void, u32)>; 54], // offset=7392
    pub vdev_status_handler_arg: [*mut core::ffi::c_void; 54], // offset=7824
    pub peer_create_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>; 54], // offset=8256
    pub peer_create_handler_arg: [*mut core::ffi::c_void; 54], // offset=8688
    pub peer_destroy_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void) -> u32>; 54], // offset=9120
    pub peer_destroy_handler_arg: [*mut core::ffi::c_void; 54], // offset=9552
    pub peer_status_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void, u32)>; 54], // offset=9984
    pub peer_status_handler_arg: [*mut core::ffi::c_void; 54], // offset=10416
    pub peer_phymode_change_notify_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut core::ffi::c_void)>; 54], // offset=10848
    pub peer_phymode_change_notify_handler_arg: [*mut core::ffi::c_void; 54], // offset=11280
    _pad_0: [u8; 8],
    pub global_lock: qdf_spinlock, // offset=11720
}
unsafe impl Sync for wlan_objmgr_global {}
const _: [(); 11736] = [(); core::mem::size_of::<wlan_objmgr_global>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_global>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_global, psoc)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_objmgr_global, mlo_ctx)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_objmgr_global, psoc_create_handler)];
const _: [(); 480] = [(); core::mem::offset_of!(wlan_objmgr_global, psoc_create_handler_arg)];
const _: [(); 912] = [(); core::mem::offset_of!(wlan_objmgr_global, psoc_destroy_handler)];
const _: [(); 1344] = [(); core::mem::offset_of!(wlan_objmgr_global, psoc_destroy_handler_arg)];
const _: [(); 1776] = [(); core::mem::offset_of!(wlan_objmgr_global, psoc_status_handler)];
const _: [(); 2208] = [(); core::mem::offset_of!(wlan_objmgr_global, psoc_status_handler_arg)];
const _: [(); 2640] = [(); core::mem::offset_of!(wlan_objmgr_global, pdev_create_handler)];
const _: [(); 3072] = [(); core::mem::offset_of!(wlan_objmgr_global, pdev_create_handler_arg)];
const _: [(); 3504] = [(); core::mem::offset_of!(wlan_objmgr_global, pdev_destroy_handler)];
const _: [(); 3936] = [(); core::mem::offset_of!(wlan_objmgr_global, pdev_destroy_handler_arg)];
const _: [(); 4368] = [(); core::mem::offset_of!(wlan_objmgr_global, pdev_status_handler)];
const _: [(); 4800] = [(); core::mem::offset_of!(wlan_objmgr_global, pdev_status_handler_arg)];
const _: [(); 5232] = [(); core::mem::offset_of!(wlan_objmgr_global, vdev_create_handler)];
const _: [(); 5664] = [(); core::mem::offset_of!(wlan_objmgr_global, vdev_create_handler_arg)];
const _: [(); 6096] = [(); core::mem::offset_of!(wlan_objmgr_global, vdev_destroy_handler)];
const _: [(); 6528] = [(); core::mem::offset_of!(wlan_objmgr_global, vdev_destroy_handler_arg)];
const _: [(); 6960] = [(); core::mem::offset_of!(wlan_objmgr_global, vdev_peer_free_notify_handler)];
const _: [(); 7392] = [(); core::mem::offset_of!(wlan_objmgr_global, vdev_status_handler)];
const _: [(); 7824] = [(); core::mem::offset_of!(wlan_objmgr_global, vdev_status_handler_arg)];
const _: [(); 8256] = [(); core::mem::offset_of!(wlan_objmgr_global, peer_create_handler)];
const _: [(); 8688] = [(); core::mem::offset_of!(wlan_objmgr_global, peer_create_handler_arg)];
const _: [(); 9120] = [(); core::mem::offset_of!(wlan_objmgr_global, peer_destroy_handler)];
const _: [(); 9552] = [(); core::mem::offset_of!(wlan_objmgr_global, peer_destroy_handler_arg)];
const _: [(); 9984] = [(); core::mem::offset_of!(wlan_objmgr_global, peer_status_handler)];
const _: [(); 10416] = [(); core::mem::offset_of!(wlan_objmgr_global, peer_status_handler_arg)];
const _: [(); 10848] = [(); core::mem::offset_of!(wlan_objmgr_global, peer_phymode_change_notify_handler)];
const _: [(); 11280] = [(); core::mem::offset_of!(wlan_objmgr_global, peer_phymode_change_notify_handler_arg)];
const _: [(); 11720] = [(); core::mem::offset_of!(wlan_objmgr_global, global_lock)];

// kernel-abi | clang sizeof=1360 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_pdev {
    _pad_0: [u8; 8],
    pub pdev_nif: wlan_objmgr_pdev_nif, // offset=8
    pub pdev_objmgr: wlan_objmgr_pdev_objmgr, // offset=40
    _pad_1: [u8; 8],
    pub pdev_comp_priv_obj: [*mut core::ffi::c_void; 54], // offset=584
    pub obj_status: [u32; 54], // offset=1016
    pub obj_state: u32, // offset=1232
    _pad_2: [u8; 12],
    pub pdev_lock: qdf_spinlock, // offset=1248
    pub peer_free_lock: qdf_spinlock, // offset=1264
    pub peer_free_list: qdf_list_s, // offset=1280
    pub peer_obj_free_work: __qdf_work_t, // offset=1304
    pub active_work_cnt: u32, // offset=1352
    _pad_3: [u8; 4],
}
unsafe impl Sync for wlan_objmgr_pdev {}
const _: [(); 1360] = [(); core::mem::size_of::<wlan_objmgr_pdev>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_pdev>()];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_objmgr_pdev, pdev_nif)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_objmgr_pdev, pdev_objmgr)];
const _: [(); 584] = [(); core::mem::offset_of!(wlan_objmgr_pdev, pdev_comp_priv_obj)];
const _: [(); 1016] = [(); core::mem::offset_of!(wlan_objmgr_pdev, obj_status)];
const _: [(); 1232] = [(); core::mem::offset_of!(wlan_objmgr_pdev, obj_state)];
const _: [(); 1248] = [(); core::mem::offset_of!(wlan_objmgr_pdev, pdev_lock)];
const _: [(); 1264] = [(); core::mem::offset_of!(wlan_objmgr_pdev, peer_free_lock)];
const _: [(); 1280] = [(); core::mem::offset_of!(wlan_objmgr_pdev, peer_free_list)];
const _: [(); 1304] = [(); core::mem::offset_of!(wlan_objmgr_pdev, peer_obj_free_work)];
const _: [(); 1352] = [(); core::mem::offset_of!(wlan_objmgr_pdev, active_work_cnt)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_pdev_nif {
    _pad_0: [u8; 16],
    pub pdev_ospriv: *mut pdev_osif_priv, // offset=16
    _pad_1: [u8; 8],
}
unsafe impl Sync for wlan_objmgr_pdev_nif {}
const _: [(); 32] = [(); core::mem::size_of::<wlan_objmgr_pdev_nif>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_pdev_nif>()];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_objmgr_pdev_nif, pdev_ospriv)];

// kernel-abi | clang sizeof=536 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_pdev_objmgr {
    pub wlan_pdev_id: u8, // offset=0
    pub wlan_vdev_count: u8, // offset=1
    pub max_vdev_count: u8, // offset=2
    pub print_cnt: u8, // offset=3
    _pad_0: [u8; 4],
    pub wlan_vdev_list: qdf_list_s, // offset=8
    pub wlan_peer_count: u16, // offset=32
    pub max_peer_count: u16, // offset=34
    pub temp_peer_count: u16, // offset=36
    _pad_1: [u8; 2],
    pub wlan_psoc: *mut wlan_objmgr_psoc, // offset=40
    pub ref_cnt: atomic_t, // offset=48
    pub ref_id_dbg: [atomic_t; 108], // offset=52
    _pad_2: [u8; 12],
    pub bcn: wlan_beacon_process, // offset=496
}
unsafe impl Sync for wlan_objmgr_pdev_objmgr {}
const _: [(); 536] = [(); core::mem::size_of::<wlan_objmgr_pdev_objmgr>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_pdev_objmgr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, wlan_pdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, wlan_vdev_count)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, max_vdev_count)];
const _: [(); 3] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, print_cnt)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, wlan_vdev_list)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, wlan_peer_count)];
const _: [(); 34] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, max_peer_count)];
const _: [(); 36] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, temp_peer_count)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, wlan_psoc)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, ref_cnt)];
const _: [(); 52] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, ref_id_dbg)];
const _: [(); 496] = [(); core::mem::offset_of!(wlan_objmgr_pdev_objmgr, bcn)];

// kernel-abi | clang sizeof=808 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_peer {
    pub psoc_peer: list_head, // offset=0
    pub vdev_peer: list_head, // offset=16
    pub free_node: list_head, // offset=32
    pub macaddr: [u8; 6], // offset=48
    _pad_0: [u8; 2],
    pub peer_mlme: wlan_objmgr_peer_mlme, // offset=56
    _pad_1: [u8; 4],
    pub peer_objmgr: wlan_objmgr_peer_objmgr, // offset=96
    pub peer_comp_priv_obj: [*mut core::ffi::c_void; 54], // offset=112
    pub obj_status: [u32; 54], // offset=544
    pub obj_state: u32, // offset=760
    _pad_2: [u8; 4],
    pub peer_lock: qdf_spinlock, // offset=768
    pub mlo_peer_ctx: *mut wlan_mlo_peer_context, // offset=784
    pub mldaddr: [u8; 6], // offset=792
    _pad_3: [u8; 6],
    pub mlo_bridge_peer: bool, // offset=804
    _pad_4: [u8; 3],
}
unsafe impl Sync for wlan_objmgr_peer {}
const _: [(); 808] = [(); core::mem::size_of::<wlan_objmgr_peer>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_peer>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_peer, psoc_peer)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_objmgr_peer, vdev_peer)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_objmgr_peer, free_node)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_objmgr_peer, macaddr)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_objmgr_peer, peer_mlme)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_objmgr_peer, peer_objmgr)];
const _: [(); 112] = [(); core::mem::offset_of!(wlan_objmgr_peer, peer_comp_priv_obj)];
const _: [(); 544] = [(); core::mem::offset_of!(wlan_objmgr_peer, obj_status)];
const _: [(); 760] = [(); core::mem::offset_of!(wlan_objmgr_peer, obj_state)];
const _: [(); 768] = [(); core::mem::offset_of!(wlan_objmgr_peer, peer_lock)];
const _: [(); 784] = [(); core::mem::offset_of!(wlan_objmgr_peer, mlo_peer_ctx)];
const _: [(); 792] = [(); core::mem::offset_of!(wlan_objmgr_peer, mldaddr)];
const _: [(); 804] = [(); core::mem::offset_of!(wlan_objmgr_peer, mlo_bridge_peer)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_peer_mlme {
    _pad_0: [u8; 12],
    pub peer_type: u32, // offset=12
    pub phymode: u32, // offset=16
    _pad_1: [u8; 16],
}
unsafe impl Sync for wlan_objmgr_peer_mlme {}
const _: [(); 36] = [(); core::mem::size_of::<wlan_objmgr_peer_mlme>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_objmgr_peer_mlme>()];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_objmgr_peer_mlme, peer_type)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_objmgr_peer_mlme, phymode)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_peer_objmgr {
    pub vdev: *mut wlan_objmgr_vdev, // offset=0
    pub ref_cnt: atomic_t, // offset=8
    pub print_cnt: u8, // offset=12
    _pad_0: [u8; 3],
}
unsafe impl Sync for wlan_objmgr_peer_objmgr {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_objmgr_peer_objmgr>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_peer_objmgr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_peer_objmgr, vdev)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_objmgr_peer_objmgr, ref_cnt)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_objmgr_peer_objmgr, print_cnt)];

// kernel-abi | clang sizeof=2840 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_psoc {
    _pad_0: [u8; 8],
    pub soc_nif: wlan_objmgr_psoc_nif, // offset=8
    pub soc_objmgr: wlan_objmgr_psoc_objmgr, // offset=48
    pub soc_cb: wlan_soc_southbound_cb, // offset=2128
    pub soc_comp_priv_obj: [*mut core::ffi::c_void; 54], // offset=2144
    pub obj_status: [u32; 54], // offset=2576
    pub obj_state: u32, // offset=2792
    _pad_1: [u8; 20],
    pub psoc_lock: qdf_spinlock, // offset=2816
    _pad_2: [u8; 8],
}
unsafe impl Sync for wlan_objmgr_psoc {}
const _: [(); 2840] = [(); core::mem::size_of::<wlan_objmgr_psoc>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_psoc>()];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_objmgr_psoc, soc_nif)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_objmgr_psoc, soc_objmgr)];
const _: [(); 2128] = [(); core::mem::offset_of!(wlan_objmgr_psoc, soc_cb)];
const _: [(); 2144] = [(); core::mem::offset_of!(wlan_objmgr_psoc, soc_comp_priv_obj)];
const _: [(); 2576] = [(); core::mem::offset_of!(wlan_objmgr_psoc, obj_status)];
const _: [(); 2792] = [(); core::mem::offset_of!(wlan_objmgr_psoc, obj_state)];
const _: [(); 2816] = [(); core::mem::offset_of!(wlan_objmgr_psoc, psoc_lock)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_psoc_nif {
    _pad_0: [u8; 34],
    pub user_config: wlan_objmgr_psoc_user_config, // offset=34
    _pad_1: [u8; 2],
}
unsafe impl Sync for wlan_objmgr_psoc_nif {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_objmgr_psoc_nif>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_objmgr_psoc_nif>()];
const _: [(); 34] = [(); core::mem::offset_of!(wlan_objmgr_psoc_nif, user_config)];

// kernel-abi | clang sizeof=2080 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_psoc_objmgr {
    pub psoc_id: u8, // offset=0
    pub wlan_pdev_count: u8, // offset=1
    pub wlan_pdev_id_map: u8, // offset=2
    _pad_0: [u8; 1],
    pub wlan_vdev_count: u16, // offset=4
    pub max_vdev_count: u16, // offset=6
    pub print_cnt: u8, // offset=8
    _pad_1: [u8; 1],
    pub wlan_peer_count: u16, // offset=10
    pub max_peer_count: u16, // offset=12
    pub temp_peer_count: u16, // offset=14
    pub wlan_pdev_list: [*mut wlan_objmgr_pdev; 1], // offset=16
    pub wlan_vdev_list: [*mut wlan_objmgr_vdev; 6], // offset=24
    pub wlan_vdev_id_map: [u64; 1], // offset=72
    pub peer_list: wlan_peer_list, // offset=80
    pub ref_cnt: atomic_t, // offset=1632
    pub ref_id_dbg: [atomic_t; 108], // offset=1636
    _pad_2: [u8; 12],
}
unsafe impl Sync for wlan_objmgr_psoc_objmgr {}
const _: [(); 2080] = [(); core::mem::size_of::<wlan_objmgr_psoc_objmgr>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_psoc_objmgr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, psoc_id)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, wlan_pdev_count)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, wlan_pdev_id_map)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, wlan_vdev_count)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, max_vdev_count)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, print_cnt)];
const _: [(); 10] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, wlan_peer_count)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, max_peer_count)];
const _: [(); 14] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, temp_peer_count)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, wlan_pdev_list)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, wlan_vdev_list)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, wlan_vdev_id_map)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, peer_list)];
const _: [(); 1632] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, ref_cnt)];
const _: [(); 1636] = [(); core::mem::offset_of!(wlan_objmgr_psoc_objmgr, ref_id_dbg)];

// kernel-abi | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_psoc_user_config {
    _pad_0: [u8; 4],
}
unsafe impl Sync for wlan_objmgr_psoc_user_config {}
const _: [(); 4] = [(); core::mem::size_of::<wlan_objmgr_psoc_user_config>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_objmgr_psoc_user_config>()];

// kernel-abi | clang sizeof=1400 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_vdev {
    pub vdev_node: list_head, // offset=0
    pub vdev_mlme: wlan_objmgr_vdev_mlme, // offset=16
    pub vdev_objmgr: wlan_objmgr_vdev_objmgr, // offset=144
    pub vdev_nif: wlan_objmgr_vdev_nif, // offset=656
    pub vdev_comp_priv_obj: [*mut core::ffi::c_void; 54], // offset=664
    pub obj_status: [u32; 54], // offset=1096
    pub obj_state: u32, // offset=1312
    _pad_0: [u8; 4],
    pub vdev_lock: qdf_spinlock, // offset=1320
    pub mlo_dev_ctx: *mut wlan_mlo_dev_context, // offset=1336
    _pad_1: [u8; 56],
}
unsafe impl Sync for wlan_objmgr_vdev {}
const _: [(); 1400] = [(); core::mem::size_of::<wlan_objmgr_vdev>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_vdev>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_vdev, vdev_node)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_objmgr_vdev, vdev_mlme)];
const _: [(); 144] = [(); core::mem::offset_of!(wlan_objmgr_vdev, vdev_objmgr)];
const _: [(); 656] = [(); core::mem::offset_of!(wlan_objmgr_vdev, vdev_nif)];
const _: [(); 664] = [(); core::mem::offset_of!(wlan_objmgr_vdev, vdev_comp_priv_obj)];
const _: [(); 1096] = [(); core::mem::offset_of!(wlan_objmgr_vdev, obj_status)];
const _: [(); 1312] = [(); core::mem::offset_of!(wlan_objmgr_vdev, obj_state)];
const _: [(); 1320] = [(); core::mem::offset_of!(wlan_objmgr_vdev, vdev_lock)];
const _: [(); 1336] = [(); core::mem::offset_of!(wlan_objmgr_vdev, mlo_dev_ctx)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_vdev_mlme {
    pub vdev_opmode: u32, // offset=0
    pub mlme_state: u32, // offset=4
    pub mlme_substate: u32, // offset=8
    _pad_0: [u8; 4],
    pub bss_chan: *mut wlan_channel, // offset=16
    pub des_chan: *mut wlan_channel, // offset=24
    _pad_1: [u8; 44],
    pub epcs_enable: bool, // offset=76
    pub mlo_link_id: u8, // offset=77
    _pad_2: [u8; 1],
    pub user_disable_eht: bool, // offset=79
    _pad_3: [u8; 48],
}
unsafe impl Sync for wlan_objmgr_vdev_mlme {}
const _: [(); 128] = [(); core::mem::size_of::<wlan_objmgr_vdev_mlme>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_vdev_mlme>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_vdev_mlme, vdev_opmode)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_objmgr_vdev_mlme, mlme_state)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_objmgr_vdev_mlme, mlme_substate)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_objmgr_vdev_mlme, bss_chan)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_objmgr_vdev_mlme, des_chan)];
const _: [(); 76] = [(); core::mem::offset_of!(wlan_objmgr_vdev_mlme, epcs_enable)];
const _: [(); 77] = [(); core::mem::offset_of!(wlan_objmgr_vdev_mlme, mlo_link_id)];
const _: [(); 79] = [(); core::mem::offset_of!(wlan_objmgr_vdev_mlme, user_disable_eht)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_vdev_nif {
    pub osdev: *mut vdev_osif_priv, // offset=0
}
unsafe impl Sync for wlan_objmgr_vdev_nif {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_objmgr_vdev_nif>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_vdev_nif>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_vdev_nif, osdev)];

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_objmgr_vdev_objmgr {
    pub vdev_id: u8, // offset=0
    pub print_cnt: u8, // offset=1
    _pad_0: [u8; 14],
    pub bss_peer: *mut wlan_objmgr_peer, // offset=16
    pub wlan_peer_list: qdf_list_s, // offset=24
    _pad_1: [u8; 8],
    pub wlan_peer_count: u16, // offset=56
    _pad_2: [u8; 2],
    pub wlan_ml_peer_count: atomic_t, // offset=60
    pub max_peer_count: u16, // offset=64
    _pad_3: [u8; 2],
    pub c_flags: u32, // offset=68
    pub ref_cnt: atomic_t, // offset=72
    pub ref_id_dbg: [atomic_t; 108], // offset=76
    _pad_4: [u8; 4],
}
unsafe impl Sync for wlan_objmgr_vdev_objmgr {}
const _: [(); 512] = [(); core::mem::size_of::<wlan_objmgr_vdev_objmgr>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_objmgr_vdev_objmgr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_objmgr_vdev_objmgr, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_objmgr_vdev_objmgr, print_cnt)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_objmgr_vdev_objmgr, bss_peer)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_objmgr_vdev_objmgr, wlan_peer_list)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_objmgr_vdev_objmgr, wlan_peer_count)];
const _: [(); 60] = [(); core::mem::offset_of!(wlan_objmgr_vdev_objmgr, wlan_ml_peer_count)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_objmgr_vdev_objmgr, max_peer_count)];
const _: [(); 68] = [(); core::mem::offset_of!(wlan_objmgr_vdev_objmgr, c_flags)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_objmgr_vdev_objmgr, ref_cnt)];
const _: [(); 76] = [(); core::mem::offset_of!(wlan_objmgr_vdev_objmgr, ref_id_dbg)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_op_mode_peer_count {
    pub opmode: u32, // offset=0
    pub peer_count: u16, // offset=4
    _pad_0: [u8; 2],
}
unsafe impl Sync for wlan_op_mode_peer_count {}
const _: [(); 8] = [(); core::mem::size_of::<wlan_op_mode_peer_count>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_op_mode_peer_count>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_op_mode_peer_count, opmode)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_op_mode_peer_count, peer_count)];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_pdev_green_ap_ctx {
    pub pdev: *mut wlan_objmgr_pdev, // offset=0
    pub ps_enable: u8, // offset=8
    pub ps_mode: u8, // offset=9
    pub ps_on_time: u8, // offset=10
    _pad_0: [u8; 1],
    pub ps_trans_time: u32, // offset=12
    pub num_nodes: u32, // offset=16
    pub num_nodes_multistream: u32, // offset=20
    pub ps_state: u32, // offset=24
    pub ps_event: u32, // offset=28
    pub ps_timer: __qdf_timer_t, // offset=32
    pub lock: qdf_spinlock, // offset=88
    pub bcn_mult: u32, // offset=104
    pub ps_en_cmd_cnt: atomic_t, // offset=108
    pub ps_dis_cmd_cnt: atomic_t, // offset=112
    _pad_1: [u8; 4],
    pub vdev: *mut wlan_objmgr_vdev, // offset=120
    pub hdd_cback: green_ap_hdd_callback, // offset=128
    pub egap_params: wlan_green_ap_egap_params, // offset=136
    pub dbg_enable: bool, // offset=152
    _pad_2: [u8; 7],
}
unsafe impl Sync for wlan_pdev_green_ap_ctx {}
const _: [(); 160] = [(); core::mem::size_of::<wlan_pdev_green_ap_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_pdev_green_ap_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, ps_enable)];
const _: [(); 9] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, ps_mode)];
const _: [(); 10] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, ps_on_time)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, ps_trans_time)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, num_nodes)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, num_nodes_multistream)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, ps_state)];
const _: [(); 28] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, ps_event)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, ps_timer)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, lock)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, bcn_mult)];
const _: [(); 108] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, ps_en_cmd_cnt)];
const _: [(); 112] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, ps_dis_cmd_cnt)];
const _: [(); 120] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, vdev)];
const _: [(); 128] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, hdd_cback)];
const _: [(); 136] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, egap_params)];
const _: [(); 152] = [(); core::mem::offset_of!(wlan_pdev_green_ap_ctx, dbg_enable)];

// kernel-abi | clang sizeof=1552 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_peer_list {
    pub peer_hash: [qdf_list_s; 64], // offset=0
    pub peer_list_lock: qdf_spinlock, // offset=1536
}
unsafe impl Sync for wlan_peer_list {}
const _: [(); 1552] = [(); core::mem::size_of::<wlan_peer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_peer_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_peer_list, peer_hash)];
const _: [(); 1536] = [(); core::mem::offset_of!(wlan_peer_list, peer_list_lock)];

// kernel-abi | clang sizeof=1744 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_pmo_ctx {
    pub pmo_suspend_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>; 54], // offset=0
    pub pmo_suspend_handler_arg: [*mut core::ffi::c_void; 54], // offset=432
    pub pmo_resume_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>; 54], // offset=864
    pub pmo_resume_handler_arg: [*mut core::ffi::c_void; 54], // offset=1296
    pub lock: qdf_spinlock, // offset=1728
}
unsafe impl Sync for wlan_pmo_ctx {}
const _: [(); 1744] = [(); core::mem::size_of::<wlan_pmo_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_pmo_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_pmo_ctx, pmo_suspend_handler)];
const _: [(); 432] = [(); core::mem::offset_of!(wlan_pmo_ctx, pmo_suspend_handler_arg)];
const _: [(); 864] = [(); core::mem::offset_of!(wlan_pmo_ctx, pmo_resume_handler)];
const _: [(); 1296] = [(); core::mem::offset_of!(wlan_pmo_ctx, pmo_resume_handler_arg)];
const _: [(); 1728] = [(); core::mem::offset_of!(wlan_pmo_ctx, lock)];

// kernel-abi | clang sizeof=352 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_pmo_tx_ops {
    pub send_arp_offload_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut pmo_arp_offload_params, *mut pmo_ns_offload_params) -> u32>, // offset=0
    pub send_conf_hw_filter_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut pmo_hw_filter_params) -> u32>, // offset=8
    pub send_ns_offload_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut pmo_arp_offload_params, *mut pmo_ns_offload_params) -> u32>, // offset=16
    pub send_set_pkt_filter: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut pmo_rcv_pkt_fltr_cfg) -> u32>, // offset=24
    pub send_clear_pkt_filter: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut pmo_rcv_pkt_fltr_clear_param) -> u32>, // offset=32
    pub send_enable_wow_wakeup_event_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut u32) -> u32>, // offset=40
    pub send_disable_wow_wakeup_event_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut u32) -> u32>, // offset=48
    pub send_add_wow_pattern: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u8, *const u8, u8, u8, *const u8, u8, bool) -> u32>, // offset=56
    pub del_wow_pattern: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u8) -> u32>, // offset=64
    pub send_enhance_mc_offload_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, bool) -> u32>, // offset=72
    pub send_set_mc_filter_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, qdf_mac_addr) -> u32>, // offset=80
    pub send_clear_mc_filter_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, qdf_mac_addr) -> u32>, // offset=88
    pub get_multiple_mc_filter_support: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> bool>, // offset=96
    pub send_set_multiple_mc_filter_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut pmo_mc_addr_list) -> u32>, // offset=104
    pub send_clear_multiple_mc_filter_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut pmo_mc_addr_list) -> u32>, // offset=112
    pub send_ra_filter_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u8, u16) -> u32>, // offset=120
    pub send_gtk_offload_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut pmo_gtk_req) -> u32>, // offset=128
    pub send_get_gtk_rsp_cmd: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> u32>, // offset=136
    pub send_action_frame_pattern_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut pmo_action_wakeup_set_params) -> u32>, // offset=144
    pub send_lphb_enable: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut pmo_lphb_enable_req) -> u32>, // offset=152
    pub send_lphb_tcp_params: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut pmo_lphb_tcp_params) -> u32>, // offset=160
    pub send_lphb_tcp_filter_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut pmo_lphb_tcp_filter_req) -> u32>, // offset=168
    pub send_lphb_upd_params: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut pmo_lphb_udp_params) -> u32>, // offset=176
    pub send_lphb_udp_filter_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut pmo_lphb_udp_filter_req) -> u32>, // offset=184
    pub send_vdev_param_update_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32) -> u32>, // offset=192
    pub send_vdev_sta_ps_param_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32) -> u32>, // offset=200
    pub send_igmp_offload_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut pmo_igmp_offload_req) -> u32>, // offset=208
    pub psoc_update_wow_bus_suspend: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8)>, // offset=216
    pub psoc_get_host_credits: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> i32>, // offset=224
    pub psoc_get_pending_cmnds: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> i32>, // offset=232
    pub update_target_suspend_flag: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8)>, // offset=240
    pub update_target_suspend_acked_flag: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8)>, // offset=248
    pub is_target_suspended: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> bool>, // offset=256
    pub psoc_send_wow_enable_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut pmo_wow_cmd_params) -> u32>, // offset=264
    pub psoc_send_supend_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut pmo_suspend_params) -> u32>, // offset=272
    pub psoc_set_runtime_pm_in_progress: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, bool)>, // offset=280
    pub psoc_get_runtime_pm_in_progress: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> bool>, // offset=288
    pub psoc_send_host_wakeup_ind: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=296
    pub psoc_send_target_resume_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=304
    pub psoc_send_d0wow_enable_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=312
    pub psoc_send_d0wow_disable_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> u32>, // offset=320
    pub psoc_send_idle_roam_suspend_mode: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8) -> u32>, // offset=328
    pub send_icmp_offload_req: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut pmo_icmp_offload) -> u32>, // offset=336
    pub psoc_set_wow_enable_ack_failed: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc)>, // offset=344
}
unsafe impl Sync for wlan_pmo_tx_ops {}
const _: [(); 352] = [(); core::mem::size_of::<wlan_pmo_tx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_pmo_tx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_arp_offload_req)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_conf_hw_filter_req)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_ns_offload_req)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_set_pkt_filter)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_clear_pkt_filter)];
const _: [(); 40] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_enable_wow_wakeup_event_req)];
const _: [(); 48] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_disable_wow_wakeup_event_req)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_add_wow_pattern)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, del_wow_pattern)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_enhance_mc_offload_req)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_set_mc_filter_req)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_clear_mc_filter_req)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, get_multiple_mc_filter_support)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_set_multiple_mc_filter_req)];
const _: [(); 112] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_clear_multiple_mc_filter_req)];
const _: [(); 120] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_ra_filter_req)];
const _: [(); 128] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_gtk_offload_req)];
const _: [(); 136] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_get_gtk_rsp_cmd)];
const _: [(); 144] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_action_frame_pattern_req)];
const _: [(); 152] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_lphb_enable)];
const _: [(); 160] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_lphb_tcp_params)];
const _: [(); 168] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_lphb_tcp_filter_req)];
const _: [(); 176] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_lphb_upd_params)];
const _: [(); 184] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_lphb_udp_filter_req)];
const _: [(); 192] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_vdev_param_update_req)];
const _: [(); 200] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_vdev_sta_ps_param_req)];
const _: [(); 208] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_igmp_offload_req)];
const _: [(); 216] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_update_wow_bus_suspend)];
const _: [(); 224] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_get_host_credits)];
const _: [(); 232] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_get_pending_cmnds)];
const _: [(); 240] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, update_target_suspend_flag)];
const _: [(); 248] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, update_target_suspend_acked_flag)];
const _: [(); 256] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, is_target_suspended)];
const _: [(); 264] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_send_wow_enable_req)];
const _: [(); 272] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_send_supend_req)];
const _: [(); 280] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_set_runtime_pm_in_progress)];
const _: [(); 288] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_get_runtime_pm_in_progress)];
const _: [(); 296] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_send_host_wakeup_ind)];
const _: [(); 304] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_send_target_resume_req)];
const _: [(); 312] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_send_d0wow_enable_req)];
const _: [(); 320] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_send_d0wow_disable_req)];
const _: [(); 328] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_send_idle_roam_suspend_mode)];
const _: [(); 336] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, send_icmp_offload_req)];
const _: [(); 344] = [(); core::mem::offset_of!(wlan_pmo_tx_ops, psoc_set_wow_enable_ack_failed)];

// kernel-abi | clang sizeof=160 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_prev_t2lm_negotiated_info {
    pub dialog_token: u16, // offset=0
    _pad_0: [u8; 2],
    pub t2lm_info: [wlan_t2lm_info; 3], // offset=4
}
unsafe impl Sync for wlan_prev_t2lm_negotiated_info {}
const _: [(); 160] = [(); core::mem::size_of::<wlan_prev_t2lm_negotiated_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_prev_t2lm_negotiated_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_prev_t2lm_negotiated_info, dialog_token)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_prev_t2lm_negotiated_info, t2lm_info)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_psoc_host_chainmask_capabilities {
    _pad_0: [u8; 4],
    pub chainmask: u32, // offset=4
}
unsafe impl Sync for wlan_psoc_host_chainmask_capabilities {}
impl wlan_psoc_host_chainmask_capabilities {
    #[inline(always)]
    pub const unsafe fn __bf_get_supports_aSpectral(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_supports_aSpectral(this: *mut Self, __val: u32) {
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
    pub const unsafe fn __bf_get_supports_aSpectral_160(this: *const Self) -> u32 {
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
    pub const unsafe fn __bf_set_supports_aSpectral_160(this: *mut Self, __val: u32) {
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
const _: [(); 8] = [(); core::mem::size_of::<wlan_psoc_host_chainmask_capabilities>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_psoc_host_chainmask_capabilities>()];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_psoc_host_chainmask_capabilities, chainmask)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_psoc_host_chainmask_table {
    _pad_0: [u8; 4],
    pub num_valid_chainmasks: u32, // offset=4
    pub cap_list: *mut wlan_psoc_host_chainmask_capabilities, // offset=8
}
unsafe impl Sync for wlan_psoc_host_chainmask_table {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_psoc_host_chainmask_table>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_psoc_host_chainmask_table>()];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_psoc_host_chainmask_table, num_valid_chainmasks)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_psoc_host_chainmask_table, cap_list)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_psoc_host_dbr_ring_caps {
    pub pdev_id: u32, // offset=0
    pub mod_id: u32, // offset=4
    pub ring_elems_min: u32, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for wlan_psoc_host_dbr_ring_caps {}
const _: [(); 20] = [(); core::mem::size_of::<wlan_psoc_host_dbr_ring_caps>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_psoc_host_dbr_ring_caps>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_psoc_host_dbr_ring_caps, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_psoc_host_dbr_ring_caps, mod_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_psoc_host_dbr_ring_caps, ring_elems_min)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wlan_psoc_host_mac_phy_caps {
    _pad_0: [u8; 212],
    pub chainmask_table_id: u32, // offset=212
    _pad_1: [u8; 40],
}
unsafe impl Sync for wlan_psoc_host_mac_phy_caps {}
impl wlan_psoc_host_mac_phy_caps {
    #[inline(always)]
    pub const unsafe fn __bf_get_supports_11be(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(20);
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
    pub const unsafe fn __bf_set_supports_11be(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(20);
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
}
const _: [(); 256] = [(); core::mem::size_of::<wlan_psoc_host_mac_phy_caps>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_psoc_host_mac_phy_caps>()];
const _: [(); 212] = [(); core::mem::offset_of!(wlan_psoc_host_mac_phy_caps, chainmask_table_id)];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_psoc_host_service_ext_param {
    _pad_0: [u8; 84],
    pub num_bin_scaling_params: u32, // offset=84
    pub chainmask_table: [wlan_psoc_host_chainmask_table; 5], // offset=88
    _pad_1: [u8; 32],
}
unsafe impl Sync for wlan_psoc_host_service_ext_param {}
const _: [(); 200] = [(); core::mem::size_of::<wlan_psoc_host_service_ext_param>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_psoc_host_service_ext_param>()];
const _: [(); 84] = [(); core::mem::offset_of!(wlan_psoc_host_service_ext_param, num_bin_scaling_params)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_psoc_host_service_ext_param, chainmask_table)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_psoc_host_spectral_scaling_params {
    pub pdev_id: u32, // offset=0
    pub formula_id: u32, // offset=4
    pub low_level_offset: u32, // offset=8
    pub high_level_offset: u32, // offset=12
    pub rssi_thr: u32, // offset=16
    pub default_agc_max_gain: u32, // offset=20
}
unsafe impl Sync for wlan_psoc_host_spectral_scaling_params {}
const _: [(); 24] = [(); core::mem::size_of::<wlan_psoc_host_spectral_scaling_params>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_psoc_host_spectral_scaling_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_psoc_host_spectral_scaling_params, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_psoc_host_spectral_scaling_params, formula_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_psoc_host_spectral_scaling_params, low_level_offset)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_psoc_host_spectral_scaling_params, high_level_offset)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_psoc_host_spectral_scaling_params, rssi_thr)];
const _: [(); 20] = [(); core::mem::offset_of!(wlan_psoc_host_spectral_scaling_params, default_agc_max_gain)];

// kernel-abi | clang sizeof=3 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_rejected_links_info {
    pub num_rej_link_cnt: u8, // offset=0
    pub rejected_link_ids: [u8; 2], // offset=1
}
unsafe impl Sync for wlan_rejected_links_info {}
const _: [(); 3] = [(); core::mem::size_of::<wlan_rejected_links_info>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_rejected_links_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_rejected_links_info, num_rej_link_cnt)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_rejected_links_info, rejected_link_ids)];

// kernel-abi | clang sizeof=200 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct wlan_roam_sync_info {
    pub auth_status: u8, // offset=0
    pub num_setup_links: u8, // offset=1
    _pad_0: [u8; 198],
}
unsafe impl Sync for wlan_roam_sync_info {}
const _: [(); 200] = [(); core::mem::size_of::<wlan_roam_sync_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_roam_sync_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_roam_sync_info, auth_status)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_roam_sync_info, num_setup_links)];

// kernel-abi | clang sizeof=68 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct wlan_scan_cache_bss {
    _pad_0: [u8; 68],
}
unsafe impl Sync for wlan_scan_cache_bss {}
const _: [(); 68] = [(); core::mem::size_of::<wlan_scan_cache_bss>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_scan_cache_bss>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_scan_cache_scan_report {
    _pad_0: [u8; 16],
    pub freq_list: *mut u32, // offset=16
    pub bss_list: *mut wlan_scan_cache_bss, // offset=24
}
unsafe impl Sync for wlan_scan_cache_scan_report {}
const _: [(); 32] = [(); core::mem::size_of::<wlan_scan_cache_scan_report>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_scan_cache_scan_report>()];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_scan_cache_scan_report, freq_list)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_scan_cache_scan_report, bss_list)];

// kernel-abi | clang sizeof=23968 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_scan_obj {
    _pad_0: [u8; 1600],
    pub scan_def: scan_default_params, // offset=1600
    _pad_1: [u8; 19240],
    pub rnr_channel_db: channel_list_db, // offset=21032
    pub duty_cycle_cnt_6ghz: u16, // offset=23960
    _pad_2: [u8; 1],
    pub aux_mac_support: bool, // offset=23963
    _pad_3: [u8; 4],
}
unsafe impl Sync for wlan_scan_obj {}
const _: [(); 23968] = [(); core::mem::size_of::<wlan_scan_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_scan_obj>()];
const _: [(); 1600] = [(); core::mem::offset_of!(wlan_scan_obj, scan_def)];
const _: [(); 21032] = [(); core::mem::offset_of!(wlan_scan_obj, rnr_channel_db)];
const _: [(); 23960] = [(); core::mem::offset_of!(wlan_scan_obj, duty_cycle_cnt_6ghz)];
const _: [(); 23963] = [(); core::mem::offset_of!(wlan_scan_obj, aux_mac_support)];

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

// kernel-abi | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union wlan_serialization_rules_info {
    pub scan_info: wlan_serialization_scan_info,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for wlan_serialization_rules_info {}
const _: [(); 4] = [(); core::mem::size_of::<wlan_serialization_rules_info>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_serialization_rules_info>()];

// kernel-abi | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_serialization_scan_info {
    _pad_0: [u8; 2],
    pub is_mlme_op_in_progress: bool, // offset=2
    pub is_scan_for_connect: bool, // offset=3
}
unsafe impl Sync for wlan_serialization_scan_info {}
const _: [(); 4] = [(); core::mem::size_of::<wlan_serialization_scan_info>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_serialization_scan_info>()];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_serialization_scan_info, is_mlme_op_in_progress)];
const _: [(); 3] = [(); core::mem::offset_of!(wlan_serialization_scan_info, is_scan_for_connect)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_sm {
    pub name: [u8; 64], // offset=0
    pub cur_state: u8, // offset=64
    pub num_states: u8, // offset=65
    pub last_event: u8, // offset=66
    _pad_0: [u8; 5],
    pub state_info: *mut wlan_sm_state_info, // offset=72
    pub ctx: *mut core::ffi::c_void, // offset=80
    pub in_state_transition: atomic_t, // offset=88
    _pad_1: [u8; 4],
    pub event_names: *mut *const u8, // offset=96
    pub num_event_names: u32, // offset=104
    _pad_2: [u8; 4],
}
unsafe impl Sync for wlan_sm {}
const _: [(); 112] = [(); core::mem::size_of::<wlan_sm>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_sm>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_sm, name)];
const _: [(); 64] = [(); core::mem::offset_of!(wlan_sm, cur_state)];
const _: [(); 65] = [(); core::mem::offset_of!(wlan_sm, num_states)];
const _: [(); 66] = [(); core::mem::offset_of!(wlan_sm, last_event)];
const _: [(); 72] = [(); core::mem::offset_of!(wlan_sm, state_info)];
const _: [(); 80] = [(); core::mem::offset_of!(wlan_sm, ctx)];
const _: [(); 88] = [(); core::mem::offset_of!(wlan_sm, in_state_transition)];
const _: [(); 96] = [(); core::mem::offset_of!(wlan_sm, event_names)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_sm, num_event_names)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_sm_state_info {
    pub state: u8, // offset=0
    pub parent_state: u8, // offset=1
    pub initial_substate: u8, // offset=2
    pub has_substates: u8, // offset=3
    _pad_0: [u8; 4],
    pub name: *const u8, // offset=8
    pub wlan_sm_entry: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=16
    pub wlan_sm_exit: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=24
    pub wlan_sm_event: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u16, *mut core::ffi::c_void) -> bool>, // offset=32
}
unsafe impl Sync for wlan_sm_state_info {}
const _: [(); 40] = [(); core::mem::size_of::<wlan_sm_state_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_sm_state_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_sm_state_info, state)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_sm_state_info, parent_state)];
const _: [(); 2] = [(); core::mem::offset_of!(wlan_sm_state_info, initial_substate)];
const _: [(); 3] = [(); core::mem::offset_of!(wlan_sm_state_info, has_substates)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_sm_state_info, name)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_sm_state_info, wlan_sm_entry)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_sm_state_info, wlan_sm_exit)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_sm_state_info, wlan_sm_event)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_soc_southbound_cb {
    pub tx_ops: *mut wlan_lmac_if_tx_ops, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for wlan_soc_southbound_cb {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_soc_southbound_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_soc_southbound_cb>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_soc_southbound_cb, tx_ops)];

// kernel-abi | clang sizeof=33 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_ssid {
    pub length: u8, // offset=0
    pub ssid: [u8; 32], // offset=1
}
unsafe impl Sync for wlan_ssid {}
const _: [(); 33] = [(); core::mem::size_of::<wlan_ssid>()];
const _: [(); 1] = [(); core::mem::align_of::<wlan_ssid>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_ssid, length)];
const _: [(); 1] = [(); core::mem::offset_of!(wlan_ssid, ssid)];

// kernel-abi | clang sizeof=816 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_t2lm_context {
    pub established_t2lm: wlan_mlo_t2lm_ie, // offset=0
    pub upcoming_t2lm: wlan_mlo_t2lm_ie, // offset=56
    pub t2lm_timer: wlan_t2lm_timer, // offset=112
    _pad_0: [u8; 48],
    pub link_update_handler: [Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_t2lm_info) -> u32>; 50], // offset=328
    pub is_valid_handler: [bool; 50], // offset=728
    _pad_1: [u8; 6],
    pub mst_start_tsf: u64, // offset=784
    pub mst_end_tsf: u64, // offset=792
    pub link_update_callback_index: i32, // offset=800
    _pad_2: [u8; 4],
    pub mlo_dev_ctx: *mut wlan_mlo_dev_context, // offset=808
}
unsafe impl Sync for wlan_t2lm_context {}
const _: [(); 816] = [(); core::mem::size_of::<wlan_t2lm_context>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_t2lm_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_t2lm_context, established_t2lm)];
const _: [(); 56] = [(); core::mem::offset_of!(wlan_t2lm_context, upcoming_t2lm)];
const _: [(); 112] = [(); core::mem::offset_of!(wlan_t2lm_context, t2lm_timer)];
const _: [(); 328] = [(); core::mem::offset_of!(wlan_t2lm_context, link_update_handler)];
const _: [(); 728] = [(); core::mem::offset_of!(wlan_t2lm_context, is_valid_handler)];
const _: [(); 784] = [(); core::mem::offset_of!(wlan_t2lm_context, mst_start_tsf)];
const _: [(); 792] = [(); core::mem::offset_of!(wlan_t2lm_context, mst_end_tsf)];
const _: [(); 800] = [(); core::mem::offset_of!(wlan_t2lm_context, link_update_callback_index)];
const _: [(); 808] = [(); core::mem::offset_of!(wlan_t2lm_context, mlo_dev_ctx)];

// kernel-abi | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_t2lm_info {
    pub direction: u32, // offset=0
    pub default_link_mapping: bool, // offset=4
    pub mapping_switch_time_present: bool, // offset=5
    pub expected_duration_present: bool, // offset=6
    _pad_0: [u8; 1],
    pub mapping_switch_time: u16, // offset=8
    _pad_1: [u8; 2],
    pub expected_duration: u32, // offset=12
    pub ieee_link_map_tid: [u16; 8], // offset=16
    pub hw_link_map_tid: [u16; 8], // offset=32
    _pad_2: [u8; 1],
    pub link_mapping_size: bool, // offset=49
    _pad_3: [u8; 2],
}
unsafe impl Sync for wlan_t2lm_info {}
const _: [(); 52] = [(); core::mem::size_of::<wlan_t2lm_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_t2lm_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_t2lm_info, direction)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_t2lm_info, default_link_mapping)];
const _: [(); 5] = [(); core::mem::offset_of!(wlan_t2lm_info, mapping_switch_time_present)];
const _: [(); 6] = [(); core::mem::offset_of!(wlan_t2lm_info, expected_duration_present)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_t2lm_info, mapping_switch_time)];
const _: [(); 12] = [(); core::mem::offset_of!(wlan_t2lm_info, expected_duration)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_t2lm_info, ieee_link_map_tid)];
const _: [(); 32] = [(); core::mem::offset_of!(wlan_t2lm_info, hw_link_map_tid)];
const _: [(); 49] = [(); core::mem::offset_of!(wlan_t2lm_info, link_mapping_size)];

// kernel-abi | clang sizeof=172 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_t2lm_onging_negotiation_info {
    pub category: u32, // offset=0
    pub dialog_token: u8, // offset=4
    _pad_0: [u8; 3],
    pub t2lm_info: [wlan_t2lm_info; 3], // offset=8
    pub t2lm_tx_status: u32, // offset=164
    pub t2lm_resp_type: u32, // offset=168
}
unsafe impl Sync for wlan_t2lm_onging_negotiation_info {}
const _: [(); 172] = [(); core::mem::size_of::<wlan_t2lm_onging_negotiation_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wlan_t2lm_onging_negotiation_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_t2lm_onging_negotiation_info, category)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_t2lm_onging_negotiation_info, dialog_token)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_t2lm_onging_negotiation_info, t2lm_info)];
const _: [(); 164] = [(); core::mem::offset_of!(wlan_t2lm_onging_negotiation_info, t2lm_tx_status)];
const _: [(); 168] = [(); core::mem::offset_of!(wlan_t2lm_onging_negotiation_info, t2lm_resp_type)];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_t2lm_timer {
    pub t2lm_timer: __qdf_hrtimer_data_internal_t, // offset=0
    pub timer_interval: u32, // offset=104
    pub timer_out_time: u32, // offset=108
    pub timer_started: bool, // offset=112
    _pad_0: [u8; 47],
    pub t2lm_ctx: *mut wlan_t2lm_context, // offset=160
}
unsafe impl Sync for wlan_t2lm_timer {}
const _: [(); 168] = [(); core::mem::size_of::<wlan_t2lm_timer>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_t2lm_timer>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_t2lm_timer, t2lm_timer)];
const _: [(); 104] = [(); core::mem::offset_of!(wlan_t2lm_timer, timer_interval)];
const _: [(); 108] = [(); core::mem::offset_of!(wlan_t2lm_timer, timer_out_time)];
const _: [(); 112] = [(); core::mem::offset_of!(wlan_t2lm_timer, timer_started)];
const _: [(); 160] = [(); core::mem::offset_of!(wlan_t2lm_timer, t2lm_ctx)];

// kernel-abi | clang sizeof=264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_vdev_aid_mgr {
    pub aid_bitmap: [u64; 32], // offset=0
    pub start_aid: u16, // offset=256
    pub max_aid: u16, // offset=258
    pub ref_cnt: atomic_t, // offset=260
}
unsafe impl Sync for wlan_vdev_aid_mgr {}
const _: [(); 264] = [(); core::mem::size_of::<wlan_vdev_aid_mgr>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_vdev_aid_mgr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_vdev_aid_mgr, aid_bitmap)];
const _: [(); 256] = [(); core::mem::offset_of!(wlan_vdev_aid_mgr, start_aid)];
const _: [(); 258] = [(); core::mem::offset_of!(wlan_vdev_aid_mgr, max_aid)];
const _: [(); 260] = [(); core::mem::offset_of!(wlan_vdev_aid_mgr, ref_cnt)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_vdev_ch_check_filter {
    pub flag: u8, // offset=0
    _pad_0: [u8; 7],
    pub vdev: *mut wlan_objmgr_vdev, // offset=8
}
unsafe impl Sync for wlan_vdev_ch_check_filter {}
const _: [(); 16] = [(); core::mem::size_of::<wlan_vdev_ch_check_filter>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_vdev_ch_check_filter>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_vdev_ch_check_filter, flag)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_vdev_ch_check_filter, vdev)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wlan_vdev_create_params {
    pub opmode: u32, // offset=0
    pub flags: u32, // offset=4
    pub size_vdev_priv: u64, // offset=8
    pub legacy_osif: *mut core::ffi::c_void, // offset=16
    pub macaddr: [u8; 6], // offset=24
    pub mataddr: [u8; 6], // offset=30
    pub mldaddr: [u8; 6], // offset=36
    pub mlo_sap_sync_disable: bool, // offset=42
    _pad_0: [u8; 5],
}
unsafe impl Sync for wlan_vdev_create_params {}
const _: [(); 48] = [(); core::mem::size_of::<wlan_vdev_create_params>()];
const _: [(); 8] = [(); core::mem::align_of::<wlan_vdev_create_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(wlan_vdev_create_params, opmode)];
const _: [(); 4] = [(); core::mem::offset_of!(wlan_vdev_create_params, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(wlan_vdev_create_params, size_vdev_priv)];
const _: [(); 16] = [(); core::mem::offset_of!(wlan_vdev_create_params, legacy_osif)];
const _: [(); 24] = [(); core::mem::offset_of!(wlan_vdev_create_params, macaddr)];
const _: [(); 30] = [(); core::mem::offset_of!(wlan_vdev_create_params, mataddr)];
const _: [(); 36] = [(); core::mem::offset_of!(wlan_vdev_create_params, mldaddr)];
const _: [(); 42] = [(); core::mem::offset_of!(wlan_vdev_create_params, mlo_sap_sync_disable)];

// kernel-abi | clang sizeof=872 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct wma_tgt_cfg {
    _pad_0: [u8; 872],
}
unsafe impl Sync for wma_tgt_cfg {}
const _: [(); 872] = [(); core::mem::size_of::<wma_tgt_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<wma_tgt_cfg>()];

// kernel-abi | clang sizeof=144 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_cfr_peer_tx_event_param {
    pub capture_method: u32, // offset=0
    pub vdev_id: u32, // offset=4
    pub peer_mac_addr: qdf_mac_addr, // offset=8
    _pad_0: [u8; 2],
    pub primary_20mhz_chan: u32, // offset=16
    pub bandwidth: u32, // offset=20
    pub phy_mode: u32, // offset=24
    pub band_center_freq1: u32, // offset=28
    pub band_center_freq2: u32, // offset=32
    pub spatial_streams: u32, // offset=36
    pub correlation_info_1: u32, // offset=40
    pub correlation_info_2: u32, // offset=44
    pub status: u32, // offset=48
    pub timestamp_us: u32, // offset=52
    pub counter: u32, // offset=56
    pub chain_rssi: [u32; 8], // offset=60
    pub chain_phase: [u16; 8], // offset=92
    pub cfo_measurement: i32, // offset=108
    pub agc_gain: [u8; 8], // offset=112
    pub rx_start_ts: u32, // offset=120
    _pad_1: [u8; 4],
    pub mcs_rate: u32, // offset=128
    pub gi_type: u32, // offset=132
    pub agc_gain_tbl_index: [u8; 8], // offset=136
}
unsafe impl Sync for wmi_cfr_peer_tx_event_param {}
const _: [(); 144] = [(); core::mem::size_of::<wmi_cfr_peer_tx_event_param>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_cfr_peer_tx_event_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, capture_method)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, vdev_id)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, peer_mac_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, primary_20mhz_chan)];
const _: [(); 20] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, bandwidth)];
const _: [(); 24] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, phy_mode)];
const _: [(); 28] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, band_center_freq1)];
const _: [(); 32] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, band_center_freq2)];
const _: [(); 36] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, spatial_streams)];
const _: [(); 40] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, correlation_info_1)];
const _: [(); 44] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, correlation_info_2)];
const _: [(); 48] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, status)];
const _: [(); 52] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, timestamp_us)];
const _: [(); 56] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, counter)];
const _: [(); 60] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, chain_rssi)];
const _: [(); 92] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, chain_phase)];
const _: [(); 108] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, cfo_measurement)];
const _: [(); 112] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, agc_gain)];
const _: [(); 120] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, rx_start_ts)];
const _: [(); 128] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, mcs_rate)];
const _: [(); 132] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, gi_type)];
const _: [(); 136] = [(); core::mem::offset_of!(wmi_cfr_peer_tx_event_param, agc_gain_tbl_index)];

// kernel-abi | clang sizeof=272 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_cfr_phase_delta_param {
    pub pdev_id: u32, // offset=0
    pub freq: u32, // offset=4
    pub max_chains: u32, // offset=8
    pub chain_phase_mask: u32, // offset=12
    pub phase_delta: [[u32; 31]; 2], // offset=16
    pub ibf_cal_val: [u32; 2], // offset=264
}
unsafe impl Sync for wmi_cfr_phase_delta_param {}
const _: [(); 272] = [(); core::mem::size_of::<wmi_cfr_phase_delta_param>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_cfr_phase_delta_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_cfr_phase_delta_param, pdev_id)];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_cfr_phase_delta_param, freq)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_cfr_phase_delta_param, max_chains)];
const _: [(); 12] = [(); core::mem::offset_of!(wmi_cfr_phase_delta_param, chain_phase_mask)];
const _: [(); 16] = [(); core::mem::offset_of!(wmi_cfr_phase_delta_param, phase_delta)];
const _: [(); 264] = [(); core::mem::offset_of!(wmi_cfr_phase_delta_param, ibf_cal_val)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_channel {
    _pad_0: [u8; 4],
    pub mhz: u32, // offset=4
    _pad_1: [u8; 20],
}
unsafe impl Sync for wmi_channel {}
const _: [(); 28] = [(); core::mem::size_of::<wmi_channel>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_channel>()];
const _: [(); 4] = [(); core::mem::offset_of!(wmi_channel, mhz)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_link_bss_params {
    pub link_id: u8, // offset=0
    pub ap_mld_mac: [u8; 6], // offset=1
    _pad_0: [u8; 1],
    pub chan: wlan_channel, // offset=8
}
unsafe impl Sync for wmi_host_link_bss_params {}
const _: [(); 48] = [(); core::mem::size_of::<wmi_host_link_bss_params>()];
const _: [(); 8] = [(); core::mem::align_of::<wmi_host_link_bss_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_link_bss_params, link_id)];
const _: [(); 1] = [(); core::mem::offset_of!(wmi_host_link_bss_params, ap_mld_mac)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_host_link_bss_params, chan)];

// kernel-abi | clang sizeof=7 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_link_state_params {
    pub vdev_id: u8, // offset=0
    pub mld_mac: [u8; 6], // offset=1
}
unsafe impl Sync for wmi_host_link_state_params {}
const _: [(); 7] = [(); core::mem::size_of::<wmi_host_link_state_params>()];
const _: [(); 1] = [(); core::mem::align_of::<wmi_host_link_state_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_link_state_params, vdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(wmi_host_link_state_params, mld_mac)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_pdev_utf_event {
    pub data: *mut u8, // offset=0
    pub datalen: u16, // offset=8
    _pad_0: [u8; 2],
    pub pdev_id: u32, // offset=12
}
unsafe impl Sync for wmi_host_pdev_utf_event {}
const _: [(); 16] = [(); core::mem::size_of::<wmi_host_pdev_utf_event>()];
const _: [(); 8] = [(); core::mem::align_of::<wmi_host_pdev_utf_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_pdev_utf_event, data)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_host_pdev_utf_event, datalen)];
const _: [(); 12] = [(); core::mem::offset_of!(wmi_host_pdev_utf_event, pdev_id)];

// kernel-abi | clang sizeof=88 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wmi_host_tid_to_link_map_params {
    pub pdev_id: u8, // offset=0
    pub peer_macaddr: [u8; 6], // offset=1
    pub num_dir: u8, // offset=7
    pub t2lm_info: [wlan_host_t2lm_of_tids; 3], // offset=8
    pub mapping_switch_time: u16, // offset=80
    _pad_0: [u8; 2],
    pub expected_duration: u32, // offset=84
}
unsafe impl Sync for wmi_host_tid_to_link_map_params {}
const _: [(); 88] = [(); core::mem::size_of::<wmi_host_tid_to_link_map_params>()];
const _: [(); 4] = [(); core::mem::align_of::<wmi_host_tid_to_link_map_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(wmi_host_tid_to_link_map_params, pdev_id)];
const _: [(); 1] = [(); core::mem::offset_of!(wmi_host_tid_to_link_map_params, peer_macaddr)];
const _: [(); 7] = [(); core::mem::offset_of!(wmi_host_tid_to_link_map_params, num_dir)];
const _: [(); 8] = [(); core::mem::offset_of!(wmi_host_tid_to_link_map_params, t2lm_info)];
const _: [(); 80] = [(); core::mem::offset_of!(wmi_host_tid_to_link_map_params, mapping_switch_time)];
const _: [(); 84] = [(); core::mem::offset_of!(wmi_host_tid_to_link_map_params, expected_duration)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wmi_unified {
    _pad_0: [u8; 896],
}
unsafe impl Sync for wmi_unified {}
const _: [(); 896] = [(); core::mem::size_of::<wmi_unified>()];
const _: [(); 8] = [(); core::mem::align_of::<wmi_unified>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct work_struct {
    _pad_0: [u8; 32],
}
unsafe impl Sync for work_struct {}
const _: [(); 32] = [(); core::mem::size_of::<work_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<work_struct>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct workqueue_struct { _opaque: [u8; 0] }
unsafe impl Sync for workqueue_struct {}

pub type disallow_mlo_mode_table_type = [[disallow_mlo_modes; 10]; 17];
pub type force_inactive_table_type = [[force_inactive_modes; 10]; 17];
