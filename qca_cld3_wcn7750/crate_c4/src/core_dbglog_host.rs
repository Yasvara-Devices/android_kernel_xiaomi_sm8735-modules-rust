// ===========================================================================
// LAYER 1: Module Core Logic — dbglog_host
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/utils/fwlog/dbglog_host.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_t47_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut get_version: i32 = 0 as i32;
    pub static mut gprint_limiter: i32 = 0 as i32;
    pub static mut tgt_assert_enable: bool = false;
    pub static mut g_fwlog_debug_description: [ATH_DEBUG_MASK_DESCRIPTION; 1] = unsafe { { let mut __init: [ATH_DEBUG_MASK_DESCRIPTION; 1] = core::mem::zeroed();
__init[0].Mask = (((256 as i32)) as u32);
__init[0].Description[0] = 102u8;
__init[0].Description[1] = 119u8;
__init[0].Description[2] = 108u8;
__init[0].Description[3] = 111u8;
__init[0].Description[4] = 103u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut debug_fwlog: _ATH_DEBUG_MODULE_DBG_INFO = unsafe { { let mut __init: _ATH_DEBUG_MODULE_DBG_INFO = core::mem::zeroed();
__init.pNext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _ATH_DEBUG_MODULE_DBG_INFO);
__init.ModuleName[0] = 102u8;
__init.ModuleName[1] = 119u8;
__init.ModuleName[2] = 108u8;
__init.ModuleName[3] = 111u8;
__init.ModuleName[4] = 103u8;
__init.ModuleDescription[0] = 70u8;
__init.ModuleDescription[1] = 105u8;
__init.ModuleDescription[2] = 114u8;
__init.ModuleDescription[3] = 109u8;
__init.ModuleDescription[4] = 119u8;
__init.ModuleDescription[5] = 97u8;
__init.ModuleDescription[6] = 114u8;
__init.ModuleDescription[7] = 101u8;
__init.ModuleDescription[8] = 32u8;
__init.ModuleDescription[9] = 68u8;
__init.ModuleDescription[10] = 101u8;
__init.ModuleDescription[11] = 98u8;
__init.ModuleDescription[12] = 117u8;
__init.ModuleDescription[13] = 103u8;
__init.ModuleDescription[14] = 32u8;
__init.ModuleDescription[15] = 76u8;
__init.ModuleDescription[16] = 111u8;
__init.ModuleDescription[17] = 103u8;
__init.Flags = (0 as u32);
__init.CurrentMask = (((7 as i32)) as u32);
__init.MaxDescriptions = (((1 as u64)) as i32);
__init.pMaskDescriptions = (((&raw mut (g_fwlog_debug_description))) as *mut ATH_DEBUG_MASK_DESCRIPTION);
__init } };
    #[unsafe(no_mangle)]
    pub static mut mod_print: [Option<unsafe extern "C" fn(u32, u16, u32, u32, u16, *mut u32) -> bool>; 159] = [None; 159];
    #[unsafe(no_mangle)]
    pub static mut dbglog_process_type: u32 = (((3 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut DBG_MSG_ARR: [[*mut u8; 256]; 159] = unsafe { { let mut __init: [[*mut u8; 256]; 159] = core::mem::zeroed();
__init[0][0] = ((b"INF_MSG_START\0".as_ptr()) as *mut u8);
__init[0][1] = ((b"INF_ASSERTION_FAILED\0".as_ptr()) as *mut u8);
__init[0][2] = ((b"INF_TARGET_ID\0".as_ptr()) as *mut u8);
__init[0][3] = ((b"INF_MSG_END\0".as_ptr()) as *mut u8);
__init[1][0] = ((b"WMI_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[1][1] = ((b"WMI_CMD_RX_XTND_PKT_TOO_SHORT\0".as_ptr()) as *mut u8);
__init[1][2] = ((b"WMI_EXTENDED_CMD_NOT_HANDLED\0".as_ptr()) as *mut u8);
__init[1][3] = ((b"WMI_CMD_RX_PKT_TOO_SHORT\0".as_ptr()) as *mut u8);
__init[1][4] = ((b"WMI_CALLING_WMI_EXTENSION_FN\0".as_ptr()) as *mut u8);
__init[1][5] = ((b"WMI_CMD_NOT_HANDLED\0".as_ptr()) as *mut u8);
__init[1][6] = ((b"WMI_IN_SYNC\0".as_ptr()) as *mut u8);
__init[1][7] = ((b"WMI_TARGET_WMI_SYNC_CMD\0".as_ptr()) as *mut u8);
__init[1][8] = ((b"WMI_SET_SNR_THRESHOLD_PARAMS\0".as_ptr()) as *mut u8);
__init[1][9] = ((b"WMI_SET_RSSI_THRESHOLD_PARAMS\0".as_ptr()) as *mut u8);
__init[1][10] = ((b"WMI_SET_LQ_THRESHOLD_PARAMS\0".as_ptr()) as *mut u8);
__init[1][11] = ((b"WMI_TARGET_CREATE_PSTREAM_CMD\0".as_ptr()) as *mut u8);
__init[1][12] = ((b"WMI_WI_DTM_INUSE\0".as_ptr()) as *mut u8);
__init[1][13] = ((b"WMI_TARGET_DELETE_PSTREAM_CMD\0".as_ptr()) as *mut u8);
__init[1][14] = ((b"WMI_TARGET_IMPLICIT_DELETE_PSTREAM_CMD\0".as_ptr()) as *mut u8);
__init[1][15] = ((b"WMI_TARGET_GET_BIT_RATE_CMD\0".as_ptr()) as *mut u8);
__init[1][16] = ((b"WMI_GET_RATE_MASK_CMD_FIX_RATE_MASK_IS\0".as_ptr()) as *mut u8);
__init[1][17] = ((b"WMI_TARGET_GET_AVAILABLE_CHANNELS_CMD\0".as_ptr()) as *mut u8);
__init[1][18] = ((b"WMI_TARGET_GET_TX_PWR_CMD\0".as_ptr()) as *mut u8);
__init[1][19] = ((b"WMI_FREE_EVBUF_WMIBUF\0".as_ptr()) as *mut u8);
__init[1][20] = ((b"WMI_FREE_EVBUF_DATABUF\0".as_ptr()) as *mut u8);
__init[1][21] = ((b"WMI_FREE_EVBUF_BADFLAG\0".as_ptr()) as *mut u8);
__init[1][22] = ((b"WMI_HTC_RX_ERROR_DATA_PACKET\0".as_ptr()) as *mut u8);
__init[1][23] = ((b"WMI_HTC_RX_SYNC_PAUSING_FOR_MBOX\0".as_ptr()) as *mut u8);
__init[1][24] = ((b"WMI_INCORRECT_WMI_DATA_HDR_DROPPING_PKT\0".as_ptr()) as *mut u8);
__init[1][25] = ((b"WMI_SENDING_READY_EVENT\0".as_ptr()) as *mut u8);
__init[1][26] = ((b"WMI_SETPOWER_MDOE_TO_MAXPERF\0".as_ptr()) as *mut u8);
__init[1][27] = ((b"WMI_SETPOWER_MDOE_TO_REC\0".as_ptr()) as *mut u8);
__init[1][28] = ((b"WMI_BSSINFO_EVENT_FROM\0".as_ptr()) as *mut u8);
__init[1][29] = ((b"WMI_TARGET_GET_STATS_CMD\0".as_ptr()) as *mut u8);
__init[1][30] = ((b"WMI_SENDING_SCAN_COMPLETE_EVENT\0".as_ptr()) as *mut u8);
__init[1][31] = ((b"WMI_SENDING_RSSI_INDB_THRESHOLD_EVENT \0".as_ptr()) as *mut u8);
__init[1][32] = ((b"WMI_SENDING_RSSI_INDBM_THRESHOLD_EVENT\0".as_ptr()) as *mut u8);
__init[1][33] = ((b"WMI_SENDING_LINK_QUALITY_THRESHOLD_EVENT\0".as_ptr()) as *mut u8);
__init[1][34] = ((b"WMI_SENDING_ERROR_REPORT_EVENT\0".as_ptr()) as *mut u8);
__init[1][35] = ((b"WMI_SENDING_CAC_EVENT\0".as_ptr()) as *mut u8);
__init[1][36] = ((b"WMI_TARGET_GET_ROAM_TABLE_CMD\0".as_ptr()) as *mut u8);
__init[1][37] = ((b"WMI_TARGET_GET_ROAM_DATA_CMD\0".as_ptr()) as *mut u8);
__init[1][38] = ((b"WMI_SENDING_GPIO_INTR_EVENT\0".as_ptr()) as *mut u8);
__init[1][39] = ((b"WMI_SENDING_GPIO_ACK_EVENT\0".as_ptr()) as *mut u8);
__init[1][40] = ((b"WMI_SENDING_GPIO_DATA_EVENT\0".as_ptr()) as *mut u8);
__init[1][41] = ((b"WMI_CMD_RX\0".as_ptr()) as *mut u8);
__init[1][42] = ((b"WMI_CMD_RX_XTND\0".as_ptr()) as *mut u8);
__init[1][43] = ((b"WMI_EVENT_SEND\0".as_ptr()) as *mut u8);
__init[1][44] = ((b"WMI_EVENT_SEND_XTND\0".as_ptr()) as *mut u8);
__init[1][45] = ((b"WMI_CMD_PARAMS_DUMP_START\0".as_ptr()) as *mut u8);
__init[1][46] = ((b"WMI_CMD_PARAMS_DUMP_END\0".as_ptr()) as *mut u8);
__init[1][47] = ((b"WMI_CMD_PARAMS\0".as_ptr()) as *mut u8);
__init[1][48] = ((b"WMI_EVENT_ALLOC_FAILURE\0".as_ptr()) as *mut u8);
__init[1][49] = ((b"WMI_DBGID_DCS_PARAM_CMD\0".as_ptr()) as *mut u8);
__init[1][50] = ((b"WMI_SEND_EVENT_WRONG_TLV\0".as_ptr()) as *mut u8);
__init[1][51] = ((b"WMI_SEND_EVENT_NO_TLV_DEF\0".as_ptr()) as *mut u8);
__init[1][52] = ((b"WMI_DBGID_DEFNITION_END\0".as_ptr()) as *mut u8);
__init[2][0] = ((b"PS_STA_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[2][1] = ((b"PS_STA_PM_ARB_REQUEST\0".as_ptr()) as *mut u8);
__init[2][2] = ((b"PS_STA_DELIVER_EVENT\0".as_ptr()) as *mut u8);
__init[2][3] = ((b"PS_STA_PSPOLL_SEQ_DONE\0".as_ptr()) as *mut u8);
__init[2][4] = ((b"PS_STA_COEX_MODE\0".as_ptr()) as *mut u8);
__init[2][5] = ((b"PS_STA_PSPOLL_ALLOW\0".as_ptr()) as *mut u8);
__init[2][6] = ((b"PS_STA_SET_PARAM\0".as_ptr()) as *mut u8);
__init[2][7] = ((b"PS_STA_SPECPOLL_TIMER_STARTED\0".as_ptr()) as *mut u8);
__init[2][8] = ((b"PS_STA_SPECPOLL_TIMER_STOPPED\0".as_ptr()) as *mut u8);
__init[3][0] = ((b"WHAL_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[3][1] = ((b"WHAL_ERROR_ANI_CONTROL\0".as_ptr()) as *mut u8);
__init[3][2] = ((b"WHAL_ERROR_CHIP_TEST1\0".as_ptr()) as *mut u8);
__init[3][3] = ((b"WHAL_ERROR_CHIP_TEST2\0".as_ptr()) as *mut u8);
__init[3][4] = ((b"WHAL_ERROR_EEPROM_CHECKSUM\0".as_ptr()) as *mut u8);
__init[3][5] = ((b"WHAL_ERROR_EEPROM_MACADDR\0".as_ptr()) as *mut u8);
__init[3][6] = ((b"WHAL_ERROR_INTERRUPT_HIU\0".as_ptr()) as *mut u8);
__init[3][7] = ((b"WHAL_ERROR_KEYCACHE_RESET\0".as_ptr()) as *mut u8);
__init[3][8] = ((b"WHAL_ERROR_KEYCACHE_SET\0".as_ptr()) as *mut u8);
__init[3][9] = ((b"WHAL_ERROR_KEYCACHE_TYPE\0".as_ptr()) as *mut u8);
__init[3][10] = ((b"WHAL_ERROR_KEYCACHE_TKIPENTRY\0".as_ptr()) as *mut u8);
__init[3][11] = ((b"WHAL_ERROR_KEYCACHE_WEPLENGTH\0".as_ptr()) as *mut u8);
__init[3][12] = ((b"WHAL_ERROR_PHY_INVALID_CHANNEL\0".as_ptr()) as *mut u8);
__init[3][13] = ((b"WHAL_ERROR_POWER_AWAKE\0".as_ptr()) as *mut u8);
__init[3][14] = ((b"WHAL_ERROR_POWER_SET\0".as_ptr()) as *mut u8);
__init[3][15] = ((b"WHAL_ERROR_RECV_STOPDMA\0".as_ptr()) as *mut u8);
__init[3][16] = ((b"WHAL_ERROR_RECV_STOPPCU\0".as_ptr()) as *mut u8);
__init[3][17] = ((b"WHAL_ERROR_RESET_CHANNF1\0".as_ptr()) as *mut u8);
__init[3][18] = ((b"WHAL_ERROR_RESET_CHANNF2\0".as_ptr()) as *mut u8);
__init[3][19] = ((b"WHAL_ERROR_RESET_PM\0".as_ptr()) as *mut u8);
__init[3][20] = ((b"WHAL_ERROR_RESET_OFFSETCAL\0".as_ptr()) as *mut u8);
__init[3][21] = ((b"WHAL_ERROR_RESET_RFGRANT\0".as_ptr()) as *mut u8);
__init[3][22] = ((b"WHAL_ERROR_RESET_RXFRAME\0".as_ptr()) as *mut u8);
__init[3][23] = ((b"WHAL_ERROR_RESET_STOPDMA\0".as_ptr()) as *mut u8);
__init[3][24] = ((b"WHAL_ERROR_RESET_ERRID\0".as_ptr()) as *mut u8);
__init[3][25] = ((b"WHAL_ERROR_RESET_ADCDCCAL1\0".as_ptr()) as *mut u8);
__init[3][26] = ((b"WHAL_ERROR_RESET_ADCDCCAL2\0".as_ptr()) as *mut u8);
__init[3][27] = ((b"WHAL_ERROR_RESET_TXIQCAL\0".as_ptr()) as *mut u8);
__init[3][28] = ((b"WHAL_ERROR_RESET_RXIQCAL\0".as_ptr()) as *mut u8);
__init[3][29] = ((b"WHAL_ERROR_RESET_CARRIERLEAK\0".as_ptr()) as *mut u8);
__init[3][30] = ((b"WHAL_ERROR_XMIT_COMPUTE\0".as_ptr()) as *mut u8);
__init[3][31] = ((b"WHAL_ERROR_XMIT_NOQUEUE\0".as_ptr()) as *mut u8);
__init[3][32] = ((b"WHAL_ERROR_XMIT_ACTIVEQUEUE\0".as_ptr()) as *mut u8);
__init[3][33] = ((b"WHAL_ERROR_XMIT_BADTYPE\0".as_ptr()) as *mut u8);
__init[3][34] = ((b"WHAL_ERROR_XMIT_STOPDMA\0".as_ptr()) as *mut u8);
__init[3][35] = ((b"WHAL_ERROR_INTERRUPT_BB_PANIC\0".as_ptr()) as *mut u8);
__init[3][36] = ((b"WHAL_ERROR_PAPRD_MAXGAIN_ABOVE_WINDOW\0".as_ptr()) as *mut u8);
__init[3][37] = ((b"WHAL_ERROR_QCU_HW_PAUSE_MISMATCH\0".as_ptr()) as *mut u8);
__init[3][38] = ((b"WHAL_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[4][0] = ((b"COEX_DEBUGID_START\0".as_ptr()) as *mut u8);
__init[4][1] = ((b"BTCOEX_DBG_MCI_1\0".as_ptr()) as *mut u8);
__init[4][2] = ((b"BTCOEX_DBG_MCI_2\0".as_ptr()) as *mut u8);
__init[4][3] = ((b"BTCOEX_DBG_MCI_3\0".as_ptr()) as *mut u8);
__init[4][4] = ((b"BTCOEX_DBG_MCI_4\0".as_ptr()) as *mut u8);
__init[4][5] = ((b"BTCOEX_DBG_MCI_5\0".as_ptr()) as *mut u8);
__init[4][6] = ((b"BTCOEX_DBG_MCI_6\0".as_ptr()) as *mut u8);
__init[4][7] = ((b"BTCOEX_DBG_MCI_7\0".as_ptr()) as *mut u8);
__init[4][8] = ((b"BTCOEX_DBG_MCI_8\0".as_ptr()) as *mut u8);
__init[4][9] = ((b"BTCOEX_DBG_MCI_9\0".as_ptr()) as *mut u8);
__init[4][10] = ((b"BTCOEX_DBG_MCI_10\0".as_ptr()) as *mut u8);
__init[4][11] = ((b"COEX_WAL_BTCOEX_INIT\0".as_ptr()) as *mut u8);
__init[4][12] = ((b"COEX_WAL_PAUSE\0".as_ptr()) as *mut u8);
__init[4][13] = ((b"COEX_WAL_RESUME\0".as_ptr()) as *mut u8);
__init[4][14] = ((b"COEX_UPDATE_AFH\0".as_ptr()) as *mut u8);
__init[4][15] = ((b"COEX_HWQ_EMPTY_CB\0".as_ptr()) as *mut u8);
__init[4][16] = ((b"COEX_MCI_TIMER_HANDLER\0".as_ptr()) as *mut u8);
__init[4][17] = ((b"COEX_MCI_RECOVER\0".as_ptr()) as *mut u8);
__init[4][18] = ((b"ERROR_COEX_MCI_ISR\0".as_ptr()) as *mut u8);
__init[4][19] = ((b"ERROR_COEX_MCI_GPM\0".as_ptr()) as *mut u8);
__init[4][20] = ((b"COEX_ProfileType\0".as_ptr()) as *mut u8);
__init[4][21] = ((b"COEX_LinkID\0".as_ptr()) as *mut u8);
__init[4][22] = ((b"COEX_LinkState\0".as_ptr()) as *mut u8);
__init[4][23] = ((b"COEX_LinkRole\0".as_ptr()) as *mut u8);
__init[4][24] = ((b"COEX_LinkRate\0".as_ptr()) as *mut u8);
__init[4][25] = ((b"COEX_VoiceType\0".as_ptr()) as *mut u8);
__init[4][26] = ((b"COEX_TInterval\0".as_ptr()) as *mut u8);
__init[4][27] = ((b"COEX_WRetrx\0".as_ptr()) as *mut u8);
__init[4][28] = ((b"COEX_Attempts\0".as_ptr()) as *mut u8);
__init[4][29] = ((b"COEX_PerformanceState\0".as_ptr()) as *mut u8);
__init[4][30] = ((b"COEX_LinkType\0".as_ptr()) as *mut u8);
__init[4][31] = ((b"COEX_RX_MCI_GPM_VERSION_QUERY\0".as_ptr()) as *mut u8);
__init[4][32] = ((b"COEX_RX_MCI_GPM_VERSION_RESPONSE\0".as_ptr()) as *mut u8);
__init[4][33] = ((b"COEX_RX_MCI_GPM_STATUS_QUERY\0".as_ptr()) as *mut u8);
__init[4][34] = ((b"COEX_STATE_WLAN_VDEV_DOWN\0".as_ptr()) as *mut u8);
__init[4][35] = ((b"COEX_STATE_WLAN_VDEV_START\0".as_ptr()) as *mut u8);
__init[4][36] = ((b"COEX_STATE_WLAN_VDEV_CONNECTED\0".as_ptr()) as *mut u8);
__init[4][37] = ((b"COEX_STATE_WLAN_VDEV_SCAN_STARTED\0".as_ptr()) as *mut u8);
__init[4][38] = ((b"COEX_STATE_WLAN_VDEV_SCAN_END\0".as_ptr()) as *mut u8);
__init[4][39] = ((b"COEX_STATE_WLAN_DEFAULT\0".as_ptr()) as *mut u8);
__init[4][40] = ((b"COEX_CHANNEL_CHANGE\0".as_ptr()) as *mut u8);
__init[4][41] = ((b"COEX_POWER_CHANGE\0".as_ptr()) as *mut u8);
__init[4][42] = ((b"COEX_CONFIG_MGR\0".as_ptr()) as *mut u8);
__init[4][43] = ((b"COEX_TX_MCI_GPM_BT_CAL_REQ\0".as_ptr()) as *mut u8);
__init[4][44] = ((b"COEX_TX_MCI_GPM_BT_CAL_GRANT\0".as_ptr()) as *mut u8);
__init[4][45] = ((b"COEX_TX_MCI_GPM_BT_CAL_DONE\0".as_ptr()) as *mut u8);
__init[4][46] = ((b"COEX_TX_MCI_GPM_WLAN_CAL_REQ\0".as_ptr()) as *mut u8);
__init[4][47] = ((b"COEX_TX_MCI_GPM_WLAN_CAL_GRANT\0".as_ptr()) as *mut u8);
__init[4][48] = ((b"COEX_TX_MCI_GPM_WLAN_CAL_DONE\0".as_ptr()) as *mut u8);
__init[4][49] = ((b"COEX_TX_MCI_GPM_BT_DEBUG\0".as_ptr()) as *mut u8);
__init[4][50] = ((b"COEX_TX_MCI_GPM_VERSION_QUERY\0".as_ptr()) as *mut u8);
__init[4][51] = ((b"COEX_TX_MCI_GPM_VERSION_RESPONSE\0".as_ptr()) as *mut u8);
__init[4][52] = ((b"COEX_TX_MCI_GPM_STATUS_QUERY\0".as_ptr()) as *mut u8);
__init[4][53] = ((b"COEX_TX_MCI_GPM_HALT_BT_GPM\0".as_ptr()) as *mut u8);
__init[4][54] = ((b"COEX_TX_MCI_GPM_WLAN_CHANNELS\0".as_ptr()) as *mut u8);
__init[4][55] = ((b"COEX_TX_MCI_GPM_BT_PROFILE_INFO\0".as_ptr()) as *mut u8);
__init[4][56] = ((b"COEX_TX_MCI_GPM_BT_STATUS_UPDATE\0".as_ptr()) as *mut u8);
__init[4][57] = ((b"COEX_TX_MCI_GPM_BT_UPDATE_FLAGS\0".as_ptr()) as *mut u8);
__init[4][58] = ((b"COEX_TX_MCI_GPM_UNKNOWN\0".as_ptr()) as *mut u8);
__init[4][59] = ((b"COEX_TX_MCI_SYS_WAKING\0".as_ptr()) as *mut u8);
__init[4][60] = ((b"COEX_TX_MCI_LNA_TAKE\0".as_ptr()) as *mut u8);
__init[4][61] = ((b"COEX_TX_MCI_LNA_TRANS\0".as_ptr()) as *mut u8);
__init[4][62] = ((b"COEX_TX_MCI_SYS_SLEEPING\0".as_ptr()) as *mut u8);
__init[4][63] = ((b"COEX_TX_MCI_REQ_WAKE\0".as_ptr()) as *mut u8);
__init[4][64] = ((b"COEX_TX_MCI_REMOTE_RESET\0".as_ptr()) as *mut u8);
__init[4][65] = ((b"COEX_TX_MCI_TYPE_UNKNOWN\0".as_ptr()) as *mut u8);
__init[4][66] = ((b"COEX_WHAL_MCI_RESET\0".as_ptr()) as *mut u8);
__init[4][67] = ((b"COEX_POLL_BT_CAL_DONE_TIMEOUT\0".as_ptr()) as *mut u8);
__init[4][68] = ((b"COEX_WHAL_PAUSE\0".as_ptr()) as *mut u8);
__init[4][69] = ((b"COEX_RX_MCI_GPM_BT_CAL_REQ\0".as_ptr()) as *mut u8);
__init[4][70] = ((b"COEX_RX_MCI_GPM_BT_CAL_DONE\0".as_ptr()) as *mut u8);
__init[4][71] = ((b"COEX_RX_MCI_GPM_BT_CAL_GRANT\0".as_ptr()) as *mut u8);
__init[4][72] = ((b"COEX_WLAN_CAL_START\0".as_ptr()) as *mut u8);
__init[4][73] = ((b"COEX_WLAN_CAL_RESULT\0".as_ptr()) as *mut u8);
__init[4][74] = ((b"COEX_BtMciState\0".as_ptr()) as *mut u8);
__init[4][75] = ((b"COEX_BtCalState\0".as_ptr()) as *mut u8);
__init[4][76] = ((b"COEX_WlanCalState\0".as_ptr()) as *mut u8);
__init[4][77] = ((b"COEX_RxReqWakeCount\0".as_ptr()) as *mut u8);
__init[4][78] = ((b"COEX_RxRemoteResetCount\0".as_ptr()) as *mut u8);
__init[4][79] = ((b"COEX_RESTART_CAL\0".as_ptr()) as *mut u8);
__init[4][80] = ((b"COEX_SENDMSG_QUEUE\0".as_ptr()) as *mut u8);
__init[4][81] = ((b"COEX_RESETSEQ_LNAINFO_TIMEOUT\0".as_ptr()) as *mut u8);
__init[4][82] = ((b"COEX_MCI_ISR_IntRaw\0".as_ptr()) as *mut u8);
__init[4][83] = ((b"COEX_MCI_ISR_Int1Raw\0".as_ptr()) as *mut u8);
__init[4][84] = ((b"COEX_MCI_ISR_RxMsgRaw\0".as_ptr()) as *mut u8);
__init[4][85] = ((b"COEX_WHAL_COEX_RESET\0".as_ptr()) as *mut u8);
__init[4][86] = ((b"COEX_WAL_COEX_INIT\0".as_ptr()) as *mut u8);
__init[4][87] = ((b"COEX_TXRX_CNT_LIMIT_ISR\0".as_ptr()) as *mut u8);
__init[4][88] = ((b"COEX_CH_BUSY\0".as_ptr()) as *mut u8);
__init[4][89] = ((b"COEX_REASSESS_WLAN_STATE\0".as_ptr()) as *mut u8);
__init[4][90] = ((b"COEX_BTCOEX_WLAN_STATE_UPDATE\0".as_ptr()) as *mut u8);
__init[4][91] = ((b"COEX_BT_NUM_OF_PROFILES\0".as_ptr()) as *mut u8);
__init[4][92] = ((b"COEX_BT_NUM_OF_HID_PROFILES\0".as_ptr()) as *mut u8);
__init[4][93] = ((b"COEX_BT_NUM_OF_ACL_PROFILES\0".as_ptr()) as *mut u8);
__init[4][94] = ((b"COEX_BT_NUM_OF_HI_ACL_PROFILES\0".as_ptr()) as *mut u8);
__init[4][95] = ((b"COEX_BT_NUM_OF_VOICE_PROFILES\0".as_ptr()) as *mut u8);
__init[4][96] = ((b"COEX_WLAN_AGGR_LIMIT\0".as_ptr()) as *mut u8);
__init[4][97] = ((b"COEX_BT_LOW_PRIO_BUDGET\0".as_ptr()) as *mut u8);
__init[4][98] = ((b"COEX_BT_HI_PRIO_BUDGET\0".as_ptr()) as *mut u8);
__init[4][99] = ((b"COEX_BT_IDLE_TIME\0".as_ptr()) as *mut u8);
__init[4][100] = ((b"COEX_SET_COEX_WEIGHT\0".as_ptr()) as *mut u8);
__init[4][101] = ((b"COEX_WLAN_WEIGHT_GROUP\0".as_ptr()) as *mut u8);
__init[4][102] = ((b"COEX_BT_WEIGHT_GROUP\0".as_ptr()) as *mut u8);
__init[4][103] = ((b"COEX_BT_INTERVAL_ALLOC\0".as_ptr()) as *mut u8);
__init[4][104] = ((b"COEX_BT_SCHEME\0".as_ptr()) as *mut u8);
__init[4][105] = ((b"COEX_BT_MGR\0".as_ptr()) as *mut u8);
__init[4][106] = ((b"COEX_BT_SM_ERROR\0".as_ptr()) as *mut u8);
__init[4][107] = ((b"COEX_SYSTEM_UPDATE\0".as_ptr()) as *mut u8);
__init[4][108] = ((b"COEX_LOW_PRIO_LIMIT\0".as_ptr()) as *mut u8);
__init[4][109] = ((b"COEX_HI_PRIO_LIMIT\0".as_ptr()) as *mut u8);
__init[4][110] = ((b"COEX_BT_INTERVAL_START\0".as_ptr()) as *mut u8);
__init[4][111] = ((b"COEX_WLAN_INTERVAL_START\0".as_ptr()) as *mut u8);
__init[4][112] = ((b"COEX_NON_LINK_BUDGET\0".as_ptr()) as *mut u8);
__init[4][113] = ((b"COEX_CONTENTION_MSG\0".as_ptr()) as *mut u8);
__init[4][114] = ((b"COEX_SET_NSS\0".as_ptr()) as *mut u8);
__init[4][115] = ((b"COEX_SELF_GEN_MASK\0".as_ptr()) as *mut u8);
__init[4][116] = ((b"COEX_PROFILE_ERROR\0".as_ptr()) as *mut u8);
__init[4][117] = ((b"COEX_WLAN_INIT\0".as_ptr()) as *mut u8);
__init[4][118] = ((b"COEX_BEACON_MISS\0".as_ptr()) as *mut u8);
__init[4][119] = ((b"COEX_BEACON_OK\0".as_ptr()) as *mut u8);
__init[4][120] = ((b"COEX_BTCOEX_SCAN_ACTIVITY\0".as_ptr()) as *mut u8);
__init[4][121] = ((b"COEX_SCAN_ACTIVITY\0".as_ptr()) as *mut u8);
__init[4][122] = ((b"COEX_FORCE_QUIETTIME\0".as_ptr()) as *mut u8);
__init[4][123] = ((b"COEX_BT_MGR_QUIETTIME\0".as_ptr()) as *mut u8);
__init[4][124] = ((b"COEX_BT_INACTIVITY_TRIGGER\0".as_ptr()) as *mut u8);
__init[4][125] = ((b"COEX_BT_INACTIVITY_REPORTED\0".as_ptr()) as *mut u8);
__init[4][126] = ((b"COEX_TX_MCI_GPM_WLAN_PRIO\0".as_ptr()) as *mut u8);
__init[4][127] = ((b"COEX_TX_MCI_GPM_BT_PAUSE_PROFILE\0".as_ptr()) as *mut u8);
__init[4][128] = ((b"COEX_TX_MCI_GPM_WLAN_SET_ACL_INACTIVITY\0".as_ptr()) as *mut u8);
__init[4][129] = ((b"COEX_RX_MCI_GPM_BT_ACL_INACTIVITY_REPORT\0".as_ptr()) as *mut u8);
__init[4][130] = ((b"COEX_GENERIC_ERROR\0".as_ptr()) as *mut u8);
__init[4][131] = ((b"COEX_RX_RATE_THRESHOLD\0".as_ptr()) as *mut u8);
__init[4][132] = ((b"COEX_RSSI\0".as_ptr()) as *mut u8);
__init[4][133] = ((b"COEX_WLAN_VDEV_NOTIF_START\0".as_ptr()) as *mut u8);
__init[4][134] = ((b"COEX_WLAN_VDEV_NOTIF_UP\0".as_ptr()) as *mut u8);
__init[4][135] = ((b"COEX_WLAN_VDEV_NOTIF_DOWN\0".as_ptr()) as *mut u8);
__init[4][136] = ((b"COEX_WLAN_VDEV_NOTIF_STOP\0".as_ptr()) as *mut u8);
__init[4][137] = ((b"COEX_WLAN_VDEV_NOTIF_ADD_PEER\0".as_ptr()) as *mut u8);
__init[4][138] = ((b"COEX_WLAN_VDEV_NOTIF_DELETE_PEER\0".as_ptr()) as *mut u8);
__init[4][139] = ((b"COEX_WLAN_VDEV_NOTIF_CONNECTED_PEER\0".as_ptr()) as *mut u8);
__init[4][140] = ((b"COEX_WLAN_VDEV_NOTIF_PAUSE\0".as_ptr()) as *mut u8);
__init[4][141] = ((b"COEX_WLAN_VDEV_NOTIF_UNPAUSED\0".as_ptr()) as *mut u8);
__init[4][142] = ((b"COEX_STATE_WLAN_VDEV_PEER_ADD\0".as_ptr()) as *mut u8);
__init[4][143] = ((b"COEX_STATE_WLAN_VDEV_CONNECTED_PEER\0".as_ptr()) as *mut u8);
__init[4][144] = ((b"COEX_STATE_WLAN_VDEV_DELETE_PEER\0".as_ptr()) as *mut u8);
__init[4][145] = ((b"COEX_STATE_WLAN_VDEV_PAUSE\0".as_ptr()) as *mut u8);
__init[4][146] = ((b"COEX_STATE_WLAN_VDEV_UNPAUSED\0".as_ptr()) as *mut u8);
__init[4][147] = ((b"COEX_SCAN_CALLBACK\0".as_ptr()) as *mut u8);
__init[4][148] = ((b"COEX_RC_SET_CHAINMASK\0".as_ptr()) as *mut u8);
__init[4][149] = ((b"COEX_TX_MCI_GPM_WLAN_SET_BT_RXSS_THRES\0".as_ptr()) as *mut u8);
__init[4][150] = ((b"COEX_TX_MCI_GPM_BT_RXSS_THRES_QUERY\0".as_ptr()) as *mut u8);
__init[4][151] = ((b"COEX_BT_RXSS_THRES\0".as_ptr()) as *mut u8);
__init[4][152] = ((b"COEX_BT_PROFILE_ADD_RMV\0".as_ptr()) as *mut u8);
__init[4][153] = ((b"COEX_BT_SCHED_INFO\0".as_ptr()) as *mut u8);
__init[4][154] = ((b"COEX_TRF_MGMT\0".as_ptr()) as *mut u8);
__init[4][155] = ((b"COEX_SCHED_START\0".as_ptr()) as *mut u8);
__init[4][156] = ((b"COEX_SCHED_RESULT\0".as_ptr()) as *mut u8);
__init[4][157] = ((b"COEX_SCHED_ERROR\0".as_ptr()) as *mut u8);
__init[4][158] = ((b"COEX_SCHED_PRE_OP\0".as_ptr()) as *mut u8);
__init[4][159] = ((b"COEX_SCHED_POST_OP\0".as_ptr()) as *mut u8);
__init[4][160] = ((b"COEX_RX_RATE\0".as_ptr()) as *mut u8);
__init[4][161] = ((b"COEX_ACK_PRIORITY\0".as_ptr()) as *mut u8);
__init[4][162] = ((b"COEX_STATE_WLAN_VDEV_UP\0".as_ptr()) as *mut u8);
__init[4][163] = ((b"COEX_STATE_WLAN_VDEV_PEER_UPDATE\0".as_ptr()) as *mut u8);
__init[4][164] = ((b"COEX_STATE_WLAN_VDEV_STOP\0".as_ptr()) as *mut u8);
__init[4][165] = ((b"COEX_WLAN_PAUSE_PEER\0".as_ptr()) as *mut u8);
__init[4][166] = ((b"COEX_WLAN_UNPAUSE_PEER\0".as_ptr()) as *mut u8);
__init[4][167] = ((b"COEX_WLAN_PAUSE_INTERVAL_START\0".as_ptr()) as *mut u8);
__init[4][168] = ((b"COEX_WLAN_POSTPAUSE_INTERVAL_START\0".as_ptr()) as *mut u8);
__init[4][169] = ((b"COEX_TRF_FREERUN\0".as_ptr()) as *mut u8);
__init[4][170] = ((b"COEX_TRF_SHAPE_PM\0".as_ptr()) as *mut u8);
__init[4][171] = ((b"COEX_TRF_SHAPE_PSP\0".as_ptr()) as *mut u8);
__init[4][172] = ((b"COEX_TRF_SHAPE_S_CTS\0".as_ptr()) as *mut u8);
__init[4][173] = ((b"COEX_CHAIN_CONFIG\0".as_ptr()) as *mut u8);
__init[4][174] = ((b"COEX_SYSTEM_MONITOR\0".as_ptr()) as *mut u8);
__init[4][175] = ((b"COEX_SINGLECHAIN_INIT\0".as_ptr()) as *mut u8);
__init[4][176] = ((b"COEX_MULTICHAIN_INIT\0".as_ptr()) as *mut u8);
__init[4][177] = ((b"COEX_SINGLECHAIN_DBG_1\0".as_ptr()) as *mut u8);
__init[4][178] = ((b"COEX_SINGLECHAIN_DBG_2\0".as_ptr()) as *mut u8);
__init[4][179] = ((b"COEX_SINGLECHAIN_DBG_3\0".as_ptr()) as *mut u8);
__init[4][180] = ((b"COEX_MULTICHAIN_DBG_1\0".as_ptr()) as *mut u8);
__init[4][181] = ((b"COEX_MULTICHAIN_DBG_2\0".as_ptr()) as *mut u8);
__init[4][182] = ((b"COEX_MULTICHAIN_DBG_3\0".as_ptr()) as *mut u8);
__init[4][183] = ((b"COEX_PSP_TX_CB\0".as_ptr()) as *mut u8);
__init[4][184] = ((b"COEX_PSP_RX_CB\0".as_ptr()) as *mut u8);
__init[4][185] = ((b"COEX_PSP_STAT_1\0".as_ptr()) as *mut u8);
__init[4][186] = ((b"COEX_PSP_SPEC_POLL\0".as_ptr()) as *mut u8);
__init[4][187] = ((b"COEX_PSP_READY_STATE\0".as_ptr()) as *mut u8);
__init[4][188] = ((b"COEX_PSP_TX_STATUS_STATE\0".as_ptr()) as *mut u8);
__init[4][189] = ((b"COEX_PSP_RX_STATUS_STATE_1\0".as_ptr()) as *mut u8);
__init[4][190] = ((b"COEX_PSP_NOT_READY_STATE\0".as_ptr()) as *mut u8);
__init[4][191] = ((b"COEX_PSP_DISABLED_STATE\0".as_ptr()) as *mut u8);
__init[4][192] = ((b"COEX_PSP_ENABLED_STATE\0".as_ptr()) as *mut u8);
__init[4][193] = ((b"COEX_PSP_SEND_PSPOLL\0".as_ptr()) as *mut u8);
__init[4][194] = ((b"COEX_PSP_MGR_ENTER\0".as_ptr()) as *mut u8);
__init[4][195] = ((b"COEX_PSP_MGR_RESULT\0".as_ptr()) as *mut u8);
__init[4][196] = ((b"COEX_PSP_NONWLAN_INTERVAL\0".as_ptr()) as *mut u8);
__init[4][197] = ((b"COEX_PSP_STAT_2\0".as_ptr()) as *mut u8);
__init[4][198] = ((b"COEX_PSP_RX_STATUS_STATE_2\0".as_ptr()) as *mut u8);
__init[4][199] = ((b"COEX_PSP_ERROR\0".as_ptr()) as *mut u8);
__init[4][200] = ((b"COEX_T2BT\0".as_ptr()) as *mut u8);
__init[4][201] = ((b"COEX_BT_DURATION\0".as_ptr()) as *mut u8);
__init[4][202] = ((b"COEX_TX_MCI_GPM_WLAN_SCHED_INFO_TRIG\0".as_ptr()) as *mut u8);
__init[4][203] = ((b"COEX_TX_MCI_GPM_WLAN_SCHED_INFO_TRIG_RSP\0".as_ptr()) as *mut u8);
__init[4][204] = ((b"COEX_TX_MCI_GPM_SCAN_OP\0".as_ptr()) as *mut u8);
__init[4][205] = ((b"COEX_TX_MCI_GPM_BT_PAUSE_GPM_TX\0".as_ptr()) as *mut u8);
__init[4][206] = ((b"COEX_CTS2S_SEND\0".as_ptr()) as *mut u8);
__init[4][207] = ((b"COEX_CTS2S_RESULT\0".as_ptr()) as *mut u8);
__init[4][208] = ((b"COEX_ENTER_OCS\0".as_ptr()) as *mut u8);
__init[4][209] = ((b"COEX_EXIT_OCS\0".as_ptr()) as *mut u8);
__init[4][210] = ((b"COEX_UPDATE_OCS\0".as_ptr()) as *mut u8);
__init[4][211] = ((b"COEX_STATUS_OCS\0".as_ptr()) as *mut u8);
__init[4][212] = ((b"COEX_STATS_BT\0".as_ptr()) as *mut u8);
__init[4][213] = ((b"COEX_MWS_WLAN_INIT\0".as_ptr()) as *mut u8);
__init[4][214] = ((b"COEX_MWS_WBTMR_SYNC\0".as_ptr()) as *mut u8);
__init[4][215] = ((b"COEX_MWS_TYPE2_RX\0".as_ptr()) as *mut u8);
__init[4][216] = ((b"COEX_MWS_TYPE2_TX\0".as_ptr()) as *mut u8);
__init[4][217] = ((b"COEX_MWS_WLAN_CHAVD\0".as_ptr()) as *mut u8);
__init[4][218] = ((b"COEX_MWS_WLAN_CHAVD_INSERT\0".as_ptr()) as *mut u8);
__init[4][219] = ((b"COEX_MWS_WLAN_CHAVD_MERGE\0".as_ptr()) as *mut u8);
__init[4][220] = ((b"COEX_MWS_WLAN_CHAVD_RPT\0".as_ptr()) as *mut u8);
__init[4][221] = ((b"COEX_MWS_CP_MSG_SEND\0".as_ptr()) as *mut u8);
__init[4][222] = ((b"COEX_MWS_CP_ESCAPE\0".as_ptr()) as *mut u8);
__init[4][223] = ((b"COEX_MWS_CP_UNFRAME\0".as_ptr()) as *mut u8);
__init[4][224] = ((b"COEX_MWS_CP_SYNC_UPDATE\0".as_ptr()) as *mut u8);
__init[4][225] = ((b"COEX_MWS_CP_SYNC\0".as_ptr()) as *mut u8);
__init[4][226] = ((b"COEX_MWS_CP_WLAN_STATE_IND\0".as_ptr()) as *mut u8);
__init[4][227] = ((b"COEX_MWS_CP_SYNCRESP_TIMEOUT\0".as_ptr()) as *mut u8);
__init[4][228] = ((b"COEX_MWS_SCHEME_UPDATE\0".as_ptr()) as *mut u8);
__init[4][229] = ((b"COEX_MWS_WLAN_EVENT\0".as_ptr()) as *mut u8);
__init[4][230] = ((b"COEX_MWS_UART_UNESCAPE\0".as_ptr()) as *mut u8);
__init[4][231] = ((b"COEX_MWS_UART_ENCODE_SEND\0".as_ptr()) as *mut u8);
__init[4][232] = ((b"COEX_MWS_UART_RECV_DECODE\0".as_ptr()) as *mut u8);
__init[4][233] = ((b"COEX_MWS_UL_HDL\0".as_ptr()) as *mut u8);
__init[4][234] = ((b"COEX_MWS_REMOTE_EVENT\0".as_ptr()) as *mut u8);
__init[4][235] = ((b"COEX_MWS_OTHER\0".as_ptr()) as *mut u8);
__init[4][236] = ((b"COEX_MWS_ERROR\0".as_ptr()) as *mut u8);
__init[4][237] = ((b"COEX_MWS_ANT_DIVERSITY\0".as_ptr()) as *mut u8);
__init[4][238] = ((b"COEX_P2P_GO\0".as_ptr()) as *mut u8);
__init[4][239] = ((b"COEX_P2P_CLIENT\0".as_ptr()) as *mut u8);
__init[4][240] = ((b"COEX_SCC_1\0".as_ptr()) as *mut u8);
__init[4][241] = ((b"COEX_SCC_2\0".as_ptr()) as *mut u8);
__init[4][242] = ((b"COEX_MCC_1\0".as_ptr()) as *mut u8);
__init[4][243] = ((b"COEX_MCC_2\0".as_ptr()) as *mut u8);
__init[4][244] = ((b"COEX_TRF_SHAPE_NOA\0".as_ptr()) as *mut u8);
__init[4][245] = ((b"COEX_NOA_ONESHOT\0".as_ptr()) as *mut u8);
__init[4][246] = ((b"COEX_NOA_PERIODIC\0".as_ptr()) as *mut u8);
__init[4][247] = ((b"COEX_LE_1\0".as_ptr()) as *mut u8);
__init[4][248] = ((b"COEX_LE_2\0".as_ptr()) as *mut u8);
__init[4][249] = ((b"COEX_ANT_1\0".as_ptr()) as *mut u8);
__init[4][250] = ((b"COEX_ANT_2\0".as_ptr()) as *mut u8);
__init[4][251] = ((b"COEX_ENTER_NOA\0".as_ptr()) as *mut u8);
__init[4][252] = ((b"COEX_EXIT_NOA\0".as_ptr()) as *mut u8);
__init[4][253] = ((b"COEX_BT_SCAN_PROTECT\0".as_ptr()) as *mut u8);
__init[4][254] = ((b"COEX_DEBUG_ID_END\0".as_ptr()) as *mut u8);
__init[5][0] = ((b"ROAM_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[5][1] = ((b"ROAM_MODULE_INIT\0".as_ptr()) as *mut u8);
__init[5][2] = ((b"ROAM_DEV_START\0".as_ptr()) as *mut u8);
__init[5][3] = ((b"ROAM_CONFIG_RSSI_THRESH\0".as_ptr()) as *mut u8);
__init[5][4] = ((b"ROAM_CONFIG_SCAN_PERIOD\0".as_ptr()) as *mut u8);
__init[5][5] = ((b"ROAM_CONFIG_AP_PROFILE\0".as_ptr()) as *mut u8);
__init[5][6] = ((b"ROAM_CONFIG_CHAN_LIST\0".as_ptr()) as *mut u8);
__init[5][7] = ((b"ROAM_CONFIG_SCAN_PARAMS\0".as_ptr()) as *mut u8);
__init[5][8] = ((b"ROAM_CONFIG_RSSI_CHANGE\0".as_ptr()) as *mut u8);
__init[5][9] = ((b"ROAM_SCAN_TIMER_START\0".as_ptr()) as *mut u8);
__init[5][10] = ((b"ROAM_SCAN_TIMER_EXPIRE\0".as_ptr()) as *mut u8);
__init[5][11] = ((b"ROAM_SCAN_TIMER_STOP\0".as_ptr()) as *mut u8);
__init[5][12] = ((b"ROAM_SCAN_STARTED\0".as_ptr()) as *mut u8);
__init[5][13] = ((b"ROAM_SCAN_COMPLETE\0".as_ptr()) as *mut u8);
__init[5][14] = ((b"ROAM_SCAN_CANCELLED\0".as_ptr()) as *mut u8);
__init[5][15] = ((b"ROAM_CANDIDATE_FOUND\0".as_ptr()) as *mut u8);
__init[5][16] = ((b"ROAM_RSSI_ACTIVE_SCAN\0".as_ptr()) as *mut u8);
__init[5][17] = ((b"ROAM_RSSI_ACTIVE_ROAM\0".as_ptr()) as *mut u8);
__init[5][18] = ((b"ROAM_RSSI_GOOD\0".as_ptr()) as *mut u8);
__init[5][19] = ((b"ROAM_BMISS_FIRST_RECV\0".as_ptr()) as *mut u8);
__init[5][20] = ((b"ROAM_DEV_STOP\0".as_ptr()) as *mut u8);
__init[5][21] = ((b"ROAM_FW_OFFLOAD_ENABLE\0".as_ptr()) as *mut u8);
__init[5][22] = ((b"ROAM_CANDIDATE_SSID_MATCH\0".as_ptr()) as *mut u8);
__init[5][23] = ((b"ROAM_CANDIDATE_SECURITY_MATCH\0".as_ptr()) as *mut u8);
__init[5][24] = ((b"ROAM_LOW_RSSI_INTERRUPT\0".as_ptr()) as *mut u8);
__init[5][25] = ((b"ROAM_HIGH_RSSI_INTERRUPT\0".as_ptr()) as *mut u8);
__init[5][26] = ((b"ROAM_SCAN_REQUESTED\0".as_ptr()) as *mut u8);
__init[5][27] = ((b"ROAM_BETTER_CANDIDATE_FOUND\0".as_ptr()) as *mut u8);
__init[5][28] = ((b"ROAM_BETTER_AP_EVENT\0".as_ptr()) as *mut u8);
__init[5][29] = ((b"ROAM_CANCEL_LOW_PRIO_SCAN\0".as_ptr()) as *mut u8);
__init[5][30] = ((b"ROAM_FINAL_BMISS_RECVD\0".as_ptr()) as *mut u8);
__init[5][31] = ((b"ROAM_CONFIG_SCAN_MODE\0".as_ptr()) as *mut u8);
__init[5][32] = ((b"ROAM_BMISS_FINAL_SCAN_ENABLE\0".as_ptr()) as *mut u8);
__init[5][33] = ((b"ROAM_SUITABLE_AP_EVENT\0".as_ptr()) as *mut u8);
__init[5][34] = ((b"ROAM_RSN_IE_PARSE_ERROR\0".as_ptr()) as *mut u8);
__init[5][35] = ((b"ROAM_WPA_IE_PARSE_ERROR\0".as_ptr()) as *mut u8);
__init[5][36] = ((b"ROAM_SCAN_CMD_FROM_HOST\0".as_ptr()) as *mut u8);
__init[5][37] = ((b"ROAM_HO_SORT_CANDIDATE\0".as_ptr()) as *mut u8);
__init[5][38] = ((b"ROAM_HO_SAVE_CANDIDATE\0".as_ptr()) as *mut u8);
__init[5][39] = ((b"ROAM_HO_GET_CANDIDATE\0".as_ptr()) as *mut u8);
__init[5][40] = ((b"ROAM_HO_OFFLOAD_SET_PARAM\0".as_ptr()) as *mut u8);
__init[5][41] = ((b"ROAM_HO_SM\0".as_ptr()) as *mut u8);
__init[5][42] = ((b"ROAM_HO_HTT_SAVED\0".as_ptr()) as *mut u8);
__init[5][43] = ((b"ROAM_HO_SYNC_START\0".as_ptr()) as *mut u8);
__init[5][44] = ((b"ROAM_HO_START\0".as_ptr()) as *mut u8);
__init[5][45] = ((b"ROAM_HO_COMPLETE\0".as_ptr()) as *mut u8);
__init[5][46] = ((b"ROAM_HO_STOP\0".as_ptr()) as *mut u8);
__init[5][47] = ((b"ROAM_HO_HTT_FORWARD\0".as_ptr()) as *mut u8);
__init[5][48] = ((b"ROAM_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[6][0] = ((b"RESMGR_CHMGR_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[6][1] = ((b"RESMGR_CHMGR_PAUSE_COMPLETE\0".as_ptr()) as *mut u8);
__init[6][2] = ((b"RESMGR_CHMGR_CHANNEL_CHANGE\0".as_ptr()) as *mut u8);
__init[6][3] = ((b"RESMGR_CHMGR_RESUME_COMPLETE\0".as_ptr()) as *mut u8);
__init[6][4] = ((b"RESMGR_CHMGR_VDEV_PAUSE\0".as_ptr()) as *mut u8);
__init[6][5] = ((b"RESMGR_CHMGR_VDEV_UNPAUSE\0".as_ptr()) as *mut u8);
__init[6][6] = ((b"RESMGR_CHMGR_CTS2S_TX_COMP\0".as_ptr()) as *mut u8);
__init[6][7] = ((b"RESMGR_CHMGR_CFEND_TX_COMP\0".as_ptr()) as *mut u8);
__init[6][8] = ((b"RESMGR_CHMGR_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[7][0] = ((b"RESMGR_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[7][1] = ((b"RESMGR_OCS_ALLOCRAM_SIZE\0".as_ptr()) as *mut u8);
__init[7][2] = ((b"RESMGR_OCS_RESOURCES\0".as_ptr()) as *mut u8);
__init[7][3] = ((b"RESMGR_LINK_CREATE\0".as_ptr()) as *mut u8);
__init[7][4] = ((b"RESMGR_LINK_DELETE\0".as_ptr()) as *mut u8);
__init[7][5] = ((b"RESMGR_OCS_CHREQ_CREATE\0".as_ptr()) as *mut u8);
__init[7][6] = ((b"RESMGR_OCS_CHREQ_DELETE\0".as_ptr()) as *mut u8);
__init[7][7] = ((b"RESMGR_OCS_CHREQ_START\0".as_ptr()) as *mut u8);
__init[7][8] = ((b"RESMGR_OCS_CHREQ_STOP\0".as_ptr()) as *mut u8);
__init[7][9] = ((b"RESMGR_OCS_SCHEDULER_INVOKED\0".as_ptr()) as *mut u8);
__init[7][10] = ((b"RESMGR_OCS_CHREQ_GRANT\0".as_ptr()) as *mut u8);
__init[7][11] = ((b"RESMGR_OCS_CHREQ_COMPLETE\0".as_ptr()) as *mut u8);
__init[7][12] = ((b"RESMGR_OCS_NEXT_TSFTIME\0".as_ptr()) as *mut u8);
__init[7][13] = ((b"RESMGR_OCS_TSF_TIMEOUT_US\0".as_ptr()) as *mut u8);
__init[7][14] = ((b"RESMGR_OCS_CURR_CAT_WINDOW\0".as_ptr()) as *mut u8);
__init[7][15] = ((b"RESMGR_OCS_CURR_CAT_WINDOW_REQ\0".as_ptr()) as *mut u8);
__init[7][16] = ((b"RESMGR_OCS_CURR_CAT_WINDOW_TIMESLOT\0".as_ptr()) as *mut u8);
__init[7][17] = ((b"RESMGR_OCS_CHREQ_RESTART\0".as_ptr()) as *mut u8);
__init[7][18] = ((b"RESMGR_OCS_CLEANUP_CH_ALLOCATORS\0".as_ptr()) as *mut u8);
__init[7][19] = ((b"RESMGR_OCS_PURGE_CHREQ\0".as_ptr()) as *mut u8);
__init[7][20] = ((b"RESMGR_OCS_CH_ALLOCATOR_FREE\0".as_ptr()) as *mut u8);
__init[7][21] = ((b"RESMGR_OCS_RECOMPUTE_SCHEDULE\0".as_ptr()) as *mut u8);
__init[7][22] = ((b"RESMGR_OCS_NEW_CAT_WINDOW_REQ\0".as_ptr()) as *mut u8);
__init[7][23] = ((b"RESMGR_OCS_NEW_CAT_WINDOW_TIMESLOT\0".as_ptr()) as *mut u8);
__init[7][24] = ((b"RESMGR_OCS_CUR_CH_ALLOC\0".as_ptr()) as *mut u8);
__init[7][25] = ((b"RESMGR_OCS_WIN_CH_ALLOC\0".as_ptr()) as *mut u8);
__init[7][26] = ((b"RESMGR_OCS_SCHED_CH_CHANGE\0".as_ptr()) as *mut u8);
__init[7][27] = ((b"RESMGR_OCS_CONSTRUCT_CAT_WIN\0".as_ptr()) as *mut u8);
__init[7][28] = ((b"RESMGR_OCS_CHREQ_PREEMPTED\0".as_ptr()) as *mut u8);
__init[7][29] = ((b"RESMGR_OCS_CH_SWITCH_REQ\0".as_ptr()) as *mut u8);
__init[7][30] = ((b"RESMGR_OCS_CHANNEL_SWITCHED\0".as_ptr()) as *mut u8);
__init[7][31] = ((b"RESMGR_OCS_CLEANUP_STALE_REQS\0".as_ptr()) as *mut u8);
__init[7][32] = ((b"RESMGR_OCS_CHREQ_UPDATE\0".as_ptr()) as *mut u8);
__init[7][33] = ((b"RESMGR_OCS_REG_NOA_NOTIF\0".as_ptr()) as *mut u8);
__init[7][34] = ((b"RESMGR_OCS_DEREG_NOA_NOTIF\0".as_ptr()) as *mut u8);
__init[7][35] = ((b"RESMGR_OCS_GEN_PERIODIC_NOA\0".as_ptr()) as *mut u8);
__init[7][36] = ((b"RESMGR_OCS_RECAL_QUOTAS\0".as_ptr()) as *mut u8);
__init[7][37] = ((b"RESMGR_OCS_GRANTED_QUOTA_STATS\0".as_ptr()) as *mut u8);
__init[7][38] = ((b"RESMGR_OCS_ALLOCATED_QUOTA_STATS\0".as_ptr()) as *mut u8);
__init[7][39] = ((b"RESMGR_OCS_REQ_QUOTA_STATS\0".as_ptr()) as *mut u8);
__init[7][40] = ((b"RESMGR_OCS_TRACKING_TIME_FIRED\0".as_ptr()) as *mut u8);
__init[7][41] = ((b"RESMGR_VC_ARBITRATE_ATTRIBUTES\0".as_ptr()) as *mut u8);
__init[7][42] = ((b"RESMGR_OCS_LATENCY_STRICT_TIME_SLOT\0".as_ptr()) as *mut u8);
__init[7][43] = ((b"RESMGR_OCS_CURR_TSF\0".as_ptr()) as *mut u8);
__init[7][44] = ((b"RESMGR_OCS_QUOTA_REM\0".as_ptr()) as *mut u8);
__init[7][45] = ((b"RESMGR_OCS_LATENCY_CASE_NO\0".as_ptr()) as *mut u8);
__init[7][46] = ((b"RESMGR_OCS_WIN_CAT_DUR\0".as_ptr()) as *mut u8);
__init[7][47] = ((b"RESMGR_VC_UPDATE_CUR_VC\0".as_ptr()) as *mut u8);
__init[7][48] = ((b"RESMGR_VC_REG_UNREG_LINK\0".as_ptr()) as *mut u8);
__init[7][49] = ((b"RESMGR_VC_PRINT_LINK\0".as_ptr()) as *mut u8);
__init[7][50] = ((b"RESMGR_OCS_MISS_TOLERANCE\0".as_ptr()) as *mut u8);
__init[7][51] = ((b"RESMGR_DYN_SCH_ALLOCRAM_SIZE\0".as_ptr()) as *mut u8);
__init[7][52] = ((b"RESMGR_DYN_SCH_ENABLE\0".as_ptr()) as *mut u8);
__init[7][53] = ((b"RESMGR_DYN_SCH_ACTIVE\0".as_ptr()) as *mut u8);
__init[7][54] = ((b"RESMGR_DYN_SCH_CH_STATS_START\0".as_ptr()) as *mut u8);
__init[7][55] = ((b"RESMGR_DYN_SCH_CH_SX_STATS\0".as_ptr()) as *mut u8);
__init[7][56] = ((b"RESMGR_DYN_SCH_TOT_UTIL_PER\0".as_ptr()) as *mut u8);
__init[7][57] = ((b"RESMGR_DYN_SCH_HOME_CH_QUOTA\0".as_ptr()) as *mut u8);
__init[7][58] = ((b"RESMGR_OCS_REG_RECAL_QUOTA_NOTIF\0".as_ptr()) as *mut u8);
__init[7][59] = ((b"RESMGR_OCS_DEREG_RECAL_QUOTA_NOTIF\0".as_ptr()) as *mut u8);
__init[7][60] = ((b"RESMGR_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[8][0] = ((b"VDEV_MGR_DEBID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[8][1] = ((b"VDEV_MGR_FIRST_BEACON_MISS_DETECTED\0".as_ptr()) as *mut u8);
__init[8][2] = ((b"VDEV_MGR_FINAL_BEACON_MISS_DETECTED\0".as_ptr()) as *mut u8);
__init[8][3] = ((b"VDEV_MGR_BEACON_IN_SYNC\0".as_ptr()) as *mut u8);
__init[8][4] = ((b"VDEV_MGR_AP_KEEPALIVE_IDLE\0".as_ptr()) as *mut u8);
__init[8][5] = ((b"VDEV_MGR_AP_KEEPALIVE_INACTIVE\0".as_ptr()) as *mut u8);
__init[8][6] = ((b"VDEV_MGR_AP_KEEPALIVE_UNRESPONSIVE\0".as_ptr()) as *mut u8);
__init[8][7] = ((b"VDEV_MGR_AP_TBTT_CONFIG\0".as_ptr()) as *mut u8);
__init[8][8] = ((b"VDEV_MGR_FIRST_BCN_RECEIVED\0".as_ptr()) as *mut u8);
__init[8][9] = ((b"VDEV_MGR_VDEV_START\0".as_ptr()) as *mut u8);
__init[8][10] = ((b"VDEV_MGR_VDEV_UP\0".as_ptr()) as *mut u8);
__init[8][11] = ((b"VDEV_MGR_PEER_AUTHORIZED\0".as_ptr()) as *mut u8);
__init[8][12] = ((b"VDEV_MGR_OCS_HP_LP_REQ_POSTED\0".as_ptr()) as *mut u8);
__init[8][13] = ((b"VDEV_MGR_VDEV_START_OCS_HP_REQ_COMPLETE\0".as_ptr()) as *mut u8);
__init[8][14] = ((b"VDEV_MGR_VDEV_START_OCS_HP_REQ_STOP\0".as_ptr()) as *mut u8);
__init[8][15] = ((b"VDEV_MGR_HP_START_TIME\0".as_ptr()) as *mut u8);
__init[8][16] = ((b"VDEV_MGR_VDEV_PAUSE_DELAY_UPDATE\0".as_ptr()) as *mut u8);
__init[8][17] = ((b"VDEV_MGR_VDEV_PAUSE_FAIL\0".as_ptr()) as *mut u8);
__init[8][18] = ((b"VDEV_MGR_GEN_PERIODIC_NOA\0".as_ptr()) as *mut u8);
__init[8][19] = ((b"VDEV_MGR_OFF_CHAN_GO_CH_REQ_SETUP\0".as_ptr()) as *mut u8);
__init[8][20] = ((b"VDEV_MGR_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[9][0] = ((b"SCAN_START_COMMAND_FAILED\0".as_ptr()) as *mut u8);
__init[9][1] = ((b"SCAN_STOP_COMMAND_FAILED\0".as_ptr()) as *mut u8);
__init[9][2] = ((b"SCAN_EVENT_SEND_FAILED\0".as_ptr()) as *mut u8);
__init[9][3] = ((b"SCAN_ENGINE_START\0".as_ptr()) as *mut u8);
__init[9][4] = ((b"SCAN_ENGINE_CANCEL_COMMAND\0".as_ptr()) as *mut u8);
__init[9][5] = ((b"SCAN_ENGINE_STOP_DUE_TO_TIMEOUT\0".as_ptr()) as *mut u8);
__init[9][6] = ((b"SCAN_EVENT_SEND_TO_HOST\0".as_ptr()) as *mut u8);
__init[9][7] = ((b"SCAN_FWLOG_EVENT_ADD\0".as_ptr()) as *mut u8);
__init[9][8] = ((b"SCAN_FWLOG_EVENT_REM\0".as_ptr()) as *mut u8);
__init[9][9] = ((b"SCAN_FWLOG_EVENT_PREEMPTED\0".as_ptr()) as *mut u8);
__init[9][10] = ((b"SCAN_FWLOG_EVENT_RESTARTED\0".as_ptr()) as *mut u8);
__init[9][11] = ((b"SCAN_FWLOG_EVENT_COMPLETED\0".as_ptr()) as *mut u8);
__init[10][0] = ((b"RATECTRL_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[10][1] = ((b"RATECTRL_DBGID_ASSOC\0".as_ptr()) as *mut u8);
__init[10][2] = ((b"RATECTRL_DBGID_NSS_CHANGE\0".as_ptr()) as *mut u8);
__init[10][3] = ((b"RATECTRL_DBGID_CHAINMASK_ERR\0".as_ptr()) as *mut u8);
__init[10][4] = ((b"RATECTRL_DBGID_UNEXPECTED_FRAME\0".as_ptr()) as *mut u8);
__init[10][5] = ((b"RATECTRL_DBGID_WAL_RCQUERY\0".as_ptr()) as *mut u8);
__init[10][6] = ((b"RATECTRL_DBGID_WAL_RCUPDATE\0".as_ptr()) as *mut u8);
__init[10][7] = ((b"RATECTRL_DBGID_GTX_UPDATE\0".as_ptr()) as *mut u8);
__init[10][8] = ((b"RATECTRL_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[11][0] = ((b"AP_PS_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[11][1] = ((b"AP_PS_DBGID_UPDATE_TIM\0".as_ptr()) as *mut u8);
__init[11][2] = ((b"AP_PS_DBGID_PEER_STATE_CHANGE\0".as_ptr()) as *mut u8);
__init[11][3] = ((b"AP_PS_DBGID_PSPOLL\0".as_ptr()) as *mut u8);
__init[11][4] = ((b"AP_PS_DBGID_PEER_CREATE\0".as_ptr()) as *mut u8);
__init[11][5] = ((b"AP_PS_DBGID_PEER_DELETE\0".as_ptr()) as *mut u8);
__init[11][6] = ((b"AP_PS_DBGID_VDEV_CREATE\0".as_ptr()) as *mut u8);
__init[11][7] = ((b"AP_PS_DBGID_VDEV_DELETE\0".as_ptr()) as *mut u8);
__init[11][8] = ((b"AP_PS_DBGID_SYNC_TIM\0".as_ptr()) as *mut u8);
__init[11][9] = ((b"AP_PS_DBGID_NEXT_RESPONSE\0".as_ptr()) as *mut u8);
__init[11][10] = ((b"AP_PS_DBGID_START_SP\0".as_ptr()) as *mut u8);
__init[11][11] = ((b"AP_PS_DBGID_COMPLETED_EOSP\0".as_ptr()) as *mut u8);
__init[11][12] = ((b"AP_PS_DBGID_TRIGGER\0".as_ptr()) as *mut u8);
__init[11][13] = ((b"AP_PS_DBGID_DUPLICATE_TRIGGER\0".as_ptr()) as *mut u8);
__init[11][14] = ((b"AP_PS_DBGID_UAPSD_RESPONSE\0".as_ptr()) as *mut u8);
__init[11][15] = ((b"AP_PS_DBGID_SEND_COMPLETE\0".as_ptr()) as *mut u8);
__init[11][16] = ((b"AP_PS_DBGID_SEND_N_COMPLETE\0".as_ptr()) as *mut u8);
__init[11][17] = ((b"AP_PS_DBGID_DETECT_OUT_OF_SYNC_STA\0".as_ptr()) as *mut u8);
__init[11][18] = ((b"AP_PS_DBGID_DELIVER_CAB\0".as_ptr()) as *mut u8);
__init[12][0] = ((b"\0".as_ptr()) as *mut u8);
__init[13][0] = ((b"MGMT_TXRX_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[13][1] = ((b"MGMT_TXRX_FORWARD_TO_HOST\0".as_ptr()) as *mut u8);
__init[13][2] = ((b"MGMT_TXRX_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[14][0] = ((b"DATA_TXRX_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[14][1] = ((b"DATA_TXRX_DBGID_RX_DATA_SEQ_LEN_INFO\0".as_ptr()) as *mut u8);
__init[14][2] = ((b"DATA_TXRX_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[15][0] = ((b"\0".as_ptr()) as *mut u8);
__init[16][0] = ((b"\0".as_ptr()) as *mut u8);
__init[17][0] = ((b"BEACON_EVENT_SWBA_SEND_FAILED\0".as_ptr()) as *mut u8);
__init[17][1] = ((b"BEACON_EVENT_EARLY_RX_BMISS_STATUS\0".as_ptr()) as *mut u8);
__init[17][2] = ((b"BEACON_EVENT_EARLY_RX_SLEEP_SLOP\0".as_ptr()) as *mut u8);
__init[17][3] = ((b"BEACON_EVENT_EARLY_RX_CONT_BMISS_TIMEOUT\0".as_ptr()) as *mut u8);
__init[17][4] = ((b"BEACON_EVENT_EARLY_RX_PAUSE_SKIP_BCN_NUM\0".as_ptr()) as *mut u8);
__init[17][5] = ((b"BEACON_EVENT_EARLY_RX_CLK_DRIFT\0".as_ptr()) as *mut u8);
__init[17][6] = ((b"BEACON_EVENT_EARLY_RX_AP_DRIFT\0".as_ptr()) as *mut u8);
__init[17][7] = ((b"BEACON_EVENT_EARLY_RX_BCN_TYPE\0".as_ptr()) as *mut u8);
__init[18][0] = ((b"OFFLOAD_MGR_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[18][1] = ((b"OFFLOADMGR_REGISTER_OFFLOAD\0".as_ptr()) as *mut u8);
__init[18][2] = ((b"OFFLOADMGR_DEREGISTER_OFFLOAD\0".as_ptr()) as *mut u8);
__init[18][3] = ((b"OFFLOADMGR_NO_REG_DATA_HANDLERS\0".as_ptr()) as *mut u8);
__init[18][4] = ((b"OFFLOADMGR_NO_REG_EVENT_HANDLERS\0".as_ptr()) as *mut u8);
__init[18][5] = ((b"OFFLOADMGR_REG_OFFLOAD_FAILED\0".as_ptr()) as *mut u8);
__init[18][6] = ((b"OFFLOADMGR_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[19][0] = ((b"WAL_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[19][1] = ((b"WAL_DBGID_FAST_WAKE_REQUEST\0".as_ptr()) as *mut u8);
__init[19][2] = ((b"WAL_DBGID_FAST_WAKE_RELEASE\0".as_ptr()) as *mut u8);
__init[19][3] = ((b"WAL_DBGID_SET_POWER_STATE\0".as_ptr()) as *mut u8);
__init[19][4] = ((b"WAL_DBGID_MISSING\0".as_ptr()) as *mut u8);
__init[19][5] = ((b"WAL_DBGID_CHANNEL_CHANGE_FORCE_RESET\0".as_ptr()) as *mut u8);
__init[19][6] = ((b"WAL_DBGID_CHANNEL_CHANGE\0".as_ptr()) as *mut u8);
__init[19][7] = ((b"WAL_DBGID_VDEV_START\0".as_ptr()) as *mut u8);
__init[19][8] = ((b"WAL_DBGID_VDEV_STOP\0".as_ptr()) as *mut u8);
__init[19][9] = ((b"WAL_DBGID_VDEV_UP\0".as_ptr()) as *mut u8);
__init[19][10] = ((b"WAL_DBGID_VDEV_DOWN\0".as_ptr()) as *mut u8);
__init[19][11] = ((b"WAL_DBGID_SW_WDOG_RESET\0".as_ptr()) as *mut u8);
__init[19][12] = ((b"WAL_DBGID_TX_SCH_REGISTER_TIDQ\0".as_ptr()) as *mut u8);
__init[19][13] = ((b"WAL_DBGID_TX_SCH_UNREGISTER_TIDQ\0".as_ptr()) as *mut u8);
__init[19][14] = ((b"WAL_DBGID_TX_SCH_TICKLE_TIDQ\0".as_ptr()) as *mut u8);
__init[19][15] = ((b"WAL_DBGID_XCESS_FAILURES\0".as_ptr()) as *mut u8);
__init[19][16] = ((b"WAL_DBGID_AST_ADD_WDS_ENTRY\0".as_ptr()) as *mut u8);
__init[19][17] = ((b"WAL_DBGID_AST_DEL_WDS_ENTRY\0".as_ptr()) as *mut u8);
__init[19][18] = ((b"WAL_DBGID_AST_WDS_ENTRY_PEER_CHG\0".as_ptr()) as *mut u8);
__init[19][19] = ((b"WAL_DBGID_AST_WDS_SRC_LEARN_FAIL\0".as_ptr()) as *mut u8);
__init[19][20] = ((b"WAL_DBGID_STA_KICKOUT\0".as_ptr()) as *mut u8);
__init[19][21] = ((b"WAL_DBGID_BAR_TX_FAIL\0".as_ptr()) as *mut u8);
__init[19][22] = ((b"WAL_DBGID_BAR_ALLOC_FAIL\0".as_ptr()) as *mut u8);
__init[19][23] = ((b"WAL_DBGID_LOCAL_DATA_TX_FAIL\0".as_ptr()) as *mut u8);
__init[19][24] = ((b"WAL_DBGID_SECURITY_PM4_QUEUED\0".as_ptr()) as *mut u8);
__init[19][25] = ((b"WAL_DBGID_SECURITY_GM1_QUEUED\0".as_ptr()) as *mut u8);
__init[19][26] = ((b"WAL_DBGID_SECURITY_PM4_SENT\0".as_ptr()) as *mut u8);
__init[19][27] = ((b"WAL_DBGID_SECURITY_ALLOW_DATA\0".as_ptr()) as *mut u8);
__init[19][28] = ((b"WAL_DBGID_SECURITY_UCAST_KEY_SET\0".as_ptr()) as *mut u8);
__init[19][29] = ((b"WAL_DBGID_SECURITY_MCAST_KEY_SET\0".as_ptr()) as *mut u8);
__init[19][30] = ((b"WAL_DBGID_SECURITY_ENCR_EN\0".as_ptr()) as *mut u8);
__init[19][31] = ((b"WAL_DBGID_BB_WDOG_TRIGGERED\0".as_ptr()) as *mut u8);
__init[19][32] = ((b"WAL_DBGID_RX_LOCAL_BUFS_LWM\0".as_ptr()) as *mut u8);
__init[19][33] = ((b"WAL_DBGID_RX_LOCAL_DROP_LARGE_MGMT\0".as_ptr()) as *mut u8);
__init[19][34] = ((b"WAL_DBGID_VHT_ILLEGAL_RATE_PHY_ERR_DETECTED\0".as_ptr()) as *mut u8);
__init[19][35] = ((b"WAL_DBGID_DEV_RESET\0".as_ptr()) as *mut u8);
__init[19][36] = ((b"WAL_DBGID_TX_BA_SETUP\0".as_ptr()) as *mut u8);
__init[19][37] = ((b"WAL_DBGID_RX_BA_SETUP\0".as_ptr()) as *mut u8);
__init[19][38] = ((b"WAL_DBGID_DEV_TX_TIMEOUT\0".as_ptr()) as *mut u8);
__init[19][39] = ((b"WAL_DBGID_DEV_RX_TIMEOUT\0".as_ptr()) as *mut u8);
__init[19][40] = ((b"WAL_DBGID_STA_VDEV_XRETRY\0".as_ptr()) as *mut u8);
__init[19][41] = ((b"WAL_DBGID_DCS\0".as_ptr()) as *mut u8);
__init[19][42] = ((b"WAL_DBGID_MGMT_TX_FAIL\0".as_ptr()) as *mut u8);
__init[19][43] = ((b"WAL_DBGID_SET_M4_SENT_MANUALLY\0".as_ptr()) as *mut u8);
__init[19][44] = ((b"WAL_DBGID_PROCESS_4_WAY_HANDSHAKE\0".as_ptr()) as *mut u8);
__init[19][45] = ((b"WAL_DBGID_WAL_CHANNEL_CHANGE_START\0".as_ptr()) as *mut u8);
__init[19][46] = ((b"WAL_DBGID_WAL_CHANNEL_CHANGE_COMPLETE\0".as_ptr()) as *mut u8);
__init[19][47] = ((b"WAL_DBGID_WHAL_CHANNEL_CHANGE_START\0".as_ptr()) as *mut u8);
__init[19][48] = ((b"WAL_DBGID_WHAL_CHANNEL_CHANGE_COMPLETE\0".as_ptr()) as *mut u8);
__init[19][49] = ((b"WAL_DBGID_TX_MGMT_DESCID_SEQ_TYPE_LEN\0".as_ptr()) as *mut u8);
__init[19][50] = ((b"WAL_DBGID_TX_DATA_MSDUID_SEQ_TYPE_LEN\0".as_ptr()) as *mut u8);
__init[19][51] = ((b"WAL_DBGID_TX_DISCARD\0".as_ptr()) as *mut u8);
__init[19][52] = ((b"WAL_DBGID_TX_MGMT_COMP_DESCID_STATUS\0".as_ptr()) as *mut u8);
__init[19][53] = ((b"WAL_DBGID_TX_DATA_COMP_MSDUID_STATUS\0".as_ptr()) as *mut u8);
__init[19][54] = ((b"WAL_DBGID_RESET_PCU_CYCLE_CNT\0".as_ptr()) as *mut u8);
__init[19][55] = ((b"WAL_DBGID_SETUP_RSSI_INTERRUPTS\0".as_ptr()) as *mut u8);
__init[19][56] = ((b"WAL_DBGID_BRSSI_CONFIG\0".as_ptr()) as *mut u8);
__init[19][57] = ((b"WAL_DBGID_CURRENT_BRSSI_AVE\0".as_ptr()) as *mut u8);
__init[19][58] = ((b"WAL_DBGID_BCN_TX_COMP\0".as_ptr()) as *mut u8);
__init[19][59] = ((b"WAL_DBGID_SET_HW_CHAINMASK\0".as_ptr()) as *mut u8);
__init[19][60] = ((b"WAL_DBGID_SET_HW_CHAINMASK_TXRX_STOP_FAIL\0".as_ptr()) as *mut u8);
__init[19][61] = ((b"WAL_DBGID_GET_HW_CHAINMASK\0".as_ptr()) as *mut u8);
__init[19][62] = ((b"WAL_DBGID_SMPS_DISABLE\0".as_ptr()) as *mut u8);
__init[19][63] = ((b"WAL_DBGID_SMPS_ENABLE_HW_CNTRL\0".as_ptr()) as *mut u8);
__init[19][64] = ((b"WAL_DBGID_SMPS_SWSEL_CHAINMASK\0".as_ptr()) as *mut u8);
__init[19][65] = ((b"WAL_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[20][0] = ((b"\0".as_ptr()) as *mut u8);
__init[21][0] = ((b"\0".as_ptr()) as *mut u8);
__init[22][0] = ((b"RTT_CALL_FLOW\0".as_ptr()) as *mut u8);
__init[22][1] = ((b"RTT_REQ_SUB_TYPE\0".as_ptr()) as *mut u8);
__init[22][2] = ((b"RTT_MEAS_REQ_HEAD\0".as_ptr()) as *mut u8);
__init[22][3] = ((b"RTT_MEAS_REQ_BODY\0".as_ptr()) as *mut u8);
__init[22][4] = ((b"\0".as_ptr()) as *mut u8);
__init[22][5] = ((b"\0".as_ptr()) as *mut u8);
__init[22][6] = ((b"RTT_INIT_GLOBAL_STATE\0".as_ptr()) as *mut u8);
__init[22][7] = ((b"\0".as_ptr()) as *mut u8);
__init[22][8] = ((b"RTT_REPORT\0".as_ptr()) as *mut u8);
__init[22][9] = ((b"\0".as_ptr()) as *mut u8);
__init[22][10] = ((b"RTT_ERROR_REPORT\0".as_ptr()) as *mut u8);
__init[22][11] = ((b"RTT_TIMER_STOP\0".as_ptr()) as *mut u8);
__init[22][12] = ((b"RTT_SEND_TM_FRAME\0".as_ptr()) as *mut u8);
__init[22][13] = ((b"RTT_V3_RESP_CNT\0".as_ptr()) as *mut u8);
__init[22][14] = ((b"RTT_V3_RESP_FINISH\0".as_ptr()) as *mut u8);
__init[22][15] = ((b"RTT_CHANNEL_SWITCH_REQ\0".as_ptr()) as *mut u8);
__init[22][16] = ((b"RTT_CHANNEL_SWITCH_GRANT\0".as_ptr()) as *mut u8);
__init[22][17] = ((b"RTT_CHANNEL_SWITCH_COMPLETE\0".as_ptr()) as *mut u8);
__init[22][18] = ((b"RTT_CHANNEL_SWITCH_PREEMPT\0".as_ptr()) as *mut u8);
__init[22][19] = ((b"RTT_CHANNEL_SWITCH_STOP\0".as_ptr()) as *mut u8);
__init[22][20] = ((b"RTT_TIMER_START\0".as_ptr()) as *mut u8);
__init[23][0] = ((b"RESOURCE_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[23][1] = ((b"RESOURCE_PEER_ALLOC\0".as_ptr()) as *mut u8);
__init[23][2] = ((b"RESOURCE_PEER_FREE\0".as_ptr()) as *mut u8);
__init[23][3] = ((b"RESOURCE_PEER_ALLOC_WAL_PEER\0".as_ptr()) as *mut u8);
__init[23][4] = ((b"RESOURCE_PEER_NBRHOOD_MGMT_ALLOC\0".as_ptr()) as *mut u8);
__init[23][5] = ((b"RESOURCE_PEER_NBRHOOD_MGMT_INFO,RESOURCE_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[24][0] = ((b"WLAN_DCS_DBGID_INIT\0".as_ptr()) as *mut u8);
__init[24][1] = ((b"WLAN_DCS_DBGID_WMI_CWINT\0".as_ptr()) as *mut u8);
__init[24][2] = ((b"WLAN_DCS_DBGID_TIMER\0".as_ptr()) as *mut u8);
__init[24][3] = ((b"WLAN_DCS_DBGID_CMDG\0".as_ptr()) as *mut u8);
__init[24][4] = ((b"WLAN_DCS_DBGID_CMDS\0".as_ptr()) as *mut u8);
__init[24][5] = ((b"WLAN_DCS_DBGID_DINIT\0".as_ptr()) as *mut u8);
__init[25][0] = ((b"\0".as_ptr()) as *mut u8);
__init[26][0] = ((b"ANI_DBGID_POLL\0".as_ptr()) as *mut u8);
__init[26][1] = ((b"ANI_DBGID_CONTROL\0".as_ptr()) as *mut u8);
__init[26][2] = ((b"ANI_DBGID_OFDM_PARAMS\0".as_ptr()) as *mut u8);
__init[26][3] = ((b"ANI_DBGID_CCK_PARAMS\0".as_ptr()) as *mut u8);
__init[26][4] = ((b"ANI_DBGID_RESET\0".as_ptr()) as *mut u8);
__init[26][5] = ((b"ANI_DBGID_RESTART\0".as_ptr()) as *mut u8);
__init[26][6] = ((b"ANI_DBGID_OFDM_LEVEL\0".as_ptr()) as *mut u8);
__init[26][7] = ((b"ANI_DBGID_CCK_LEVEL\0".as_ptr()) as *mut u8);
__init[26][8] = ((b"ANI_DBGID_FIRSTEP\0".as_ptr()) as *mut u8);
__init[26][9] = ((b"ANI_DBGID_CYCPWR\0".as_ptr()) as *mut u8);
__init[26][10] = ((b"ANI_DBGID_MRC_CCK\0".as_ptr()) as *mut u8);
__init[26][11] = ((b"ANI_DBGID_SELF_CORR_LOW\0".as_ptr()) as *mut u8);
__init[26][12] = ((b"ANI_DBGID_ENABLE\0".as_ptr()) as *mut u8);
__init[26][13] = ((b"ANI_DBGID_CURRENT_LEVEL\0".as_ptr()) as *mut u8);
__init[26][14] = ((b"ANI_DBGID_POLL_PERIOD\0".as_ptr()) as *mut u8);
__init[26][15] = ((b"ANI_DBGID_LISTEN_PERIOD\0".as_ptr()) as *mut u8);
__init[26][16] = ((b"ANI_DBGID_OFDM_LEVEL_CFG\0".as_ptr()) as *mut u8);
__init[26][17] = ((b"ANI_DBGID_CCK_LEVEL_CFG\0".as_ptr()) as *mut u8);
__init[27][0] = ((b"P2P_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[27][1] = ((b"P2P_DEV_REGISTER\0".as_ptr()) as *mut u8);
__init[27][2] = ((b"P2P_HANDLE_NOA\0".as_ptr()) as *mut u8);
__init[27][3] = ((b"P2P_UPDATE_SCHEDULE_OPPS\0".as_ptr()) as *mut u8);
__init[27][4] = ((b"P2P_UPDATE_SCHEDULE\0".as_ptr()) as *mut u8);
__init[27][5] = ((b"P2P_UPDATE_START_TIME\0".as_ptr()) as *mut u8);
__init[27][6] = ((b"P2P_UPDATE_START_TIME_DIFF_TSF32\0".as_ptr()) as *mut u8);
__init[27][7] = ((b"P2P_UPDATE_START_TIME_FINAL\0".as_ptr()) as *mut u8);
__init[27][8] = ((b"P2P_SETUP_SCHEDULE_TIMER\0".as_ptr()) as *mut u8);
__init[27][9] = ((b"P2P_PROCESS_SCHEDULE_AFTER_CALC\0".as_ptr()) as *mut u8);
__init[27][10] = ((b"P2P_PROCESS_SCHEDULE_STARTED_TIMER\0".as_ptr()) as *mut u8);
__init[27][11] = ((b"P2P_CALC_SCHEDULES_FIRST_CALL_ALL_NEXT_EVENT\0".as_ptr()) as *mut u8);
__init[27][12] = ((b"P2P_CALC_SCHEDULES_FIRST_VALUE\0".as_ptr()) as *mut u8);
__init[27][13] = ((b"P2P_CALC_SCHEDULES_EARLIEST_NEXT_EVENT\0".as_ptr()) as *mut u8);
__init[27][14] = ((b"P2P_CALC_SCHEDULES_SANITY_COUNT\0".as_ptr()) as *mut u8);
__init[27][15] = ((b"P2P_CALC_SCHEDULES_CALL_ALL_NEXT_EVENT_FROM_WHILE_LOOP\0".as_ptr()) as *mut u8);
__init[27][16] = ((b"P2P_CALC_SCHEDULES_TIMEOUT_1\0".as_ptr()) as *mut u8);
__init[27][17] = ((b"P2P_CALC_SCHEDULES_TIMEOUT_2\0".as_ptr()) as *mut u8);
__init[27][18] = ((b"P2P_FIND_ALL_NEXT_EVENTS_REQ_EXPIRED\0".as_ptr()) as *mut u8);
__init[27][19] = ((b"P2P_FIND_ALL_NEXT_EVENTS_REQ_ACTIVE\0".as_ptr()) as *mut u8);
__init[27][20] = ((b"P2P_FIND_NEXT_EVENT_REQ_NOT_STARTED\0".as_ptr()) as *mut u8);
__init[27][21] = ((b"P2P_FIND_NEXT_EVENT_REQ_COMPLETE_NON_PERIODIC\0".as_ptr()) as *mut u8);
__init[27][22] = ((b"P2P_FIND_NEXT_EVENT_IN_MID_OF_NOA\0".as_ptr()) as *mut u8);
__init[27][23] = ((b"P2P_FIND_NEXT_EVENT_REQ_COMPLETE\0".as_ptr()) as *mut u8);
__init[27][24] = ((b"P2P_SCHEDULE_TIMEOUT\0".as_ptr()) as *mut u8);
__init[27][25] = ((b"P2P_CALC_SCHEDULES_ENTER\0".as_ptr()) as *mut u8);
__init[27][26] = ((b"P2P_PROCESS_SCHEDULE_ENTER\0".as_ptr()) as *mut u8);
__init[27][27] = ((b"P2P_FIND_ALL_NEXT_EVENTS_INDIVIDUAL_REQ_AFTER_CHANGE\0".as_ptr()) as *mut u8);
__init[27][28] = ((b"P2P_FIND_ALL_NEXT_EVENTS_INDIVIDUAL_REQ_BEFORE_CHANGE\0".as_ptr()) as *mut u8);
__init[27][29] = ((b"P2P_FIND_ALL_NEXT_EVENTS_ENTER\0".as_ptr()) as *mut u8);
__init[27][30] = ((b"P2P_FIND_NEXT_EVENT_ENTER\0".as_ptr()) as *mut u8);
__init[27][31] = ((b"P2P_NOA_GO_PRESENT\0".as_ptr()) as *mut u8);
__init[27][32] = ((b"P2P_NOA_GO_ABSENT\0".as_ptr()) as *mut u8);
__init[27][33] = ((b"P2P_GO_NOA_NOTIF\0".as_ptr()) as *mut u8);
__init[27][34] = ((b"P2P_GO_TBTT_OFFSET\0".as_ptr()) as *mut u8);
__init[27][35] = ((b"P2P_GO_GET_NOA_INFO\0".as_ptr()) as *mut u8);
__init[27][36] = ((b"P2P_GO_ADD_ONE_SHOT_NOA\0".as_ptr()) as *mut u8);
__init[27][37] = ((b"P2P_GO_GET_NOA_IE\0".as_ptr()) as *mut u8);
__init[27][38] = ((b"P2P_GO_BCN_TX_COMP\0".as_ptr()) as *mut u8);
__init[27][39] = ((b"P2P_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[28][0] = ((b"CSA_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[28][1] = ((b"CSA_OFFLOAD_POOL_INIT\0".as_ptr()) as *mut u8);
__init[28][2] = ((b"CSA_OFFLOAD_REGISTER_VDEV\0".as_ptr()) as *mut u8);
__init[28][3] = ((b"CSA_OFFLOAD_DEREGISTER_VDEV\0".as_ptr()) as *mut u8);
__init[28][4] = ((b"CSA_DEREGISTER_VDEV_ERROR\0".as_ptr()) as *mut u8);
__init[28][5] = ((b"CSA_OFFLOAD_BEACON_RECEIVED\0".as_ptr()) as *mut u8);
__init[28][6] = ((b"CSA_OFFLOAD_BEACON_CSA_RECV\0".as_ptr()) as *mut u8);
__init[28][7] = ((b"CSA_OFFLOAD_CSA_RECV_ERROR_IE\0".as_ptr()) as *mut u8);
__init[28][8] = ((b"CSA_OFFLOAD_CSA_TIMER_ERROR\0".as_ptr()) as *mut u8);
__init[28][9] = ((b"CSA_OFFLOAD_CSA_TIMER_EXP\0".as_ptr()) as *mut u8);
__init[28][10] = ((b"CSA_OFFLOAD_WMI_EVENT_ERROR\0".as_ptr()) as *mut u8);
__init[28][11] = ((b"CSA_OFFLOAD_WMI_EVENT_SENT\0".as_ptr()) as *mut u8);
__init[28][12] = ((b"CSA_OFFLOAD_WMI_CHANSWITCH_RECV\0".as_ptr()) as *mut u8);
__init[28][13] = ((b"CSA_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[29][0] = ((b"\0".as_ptr()) as *mut u8);
__init[30][0] = ((b"WLAN_CHATTER_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[30][1] = ((b"WLAN_CHATTER_ENTER\0".as_ptr()) as *mut u8);
__init[30][2] = ((b"WLAN_CHATTER_EXIT\0".as_ptr()) as *mut u8);
__init[30][3] = ((b"WLAN_CHATTER_FILTER_HIT\0".as_ptr()) as *mut u8);
__init[30][4] = ((b"WLAN_CHATTER_FILTER_MISS\0".as_ptr()) as *mut u8);
__init[30][5] = ((b"WLAN_CHATTER_FILTER_FULL\0".as_ptr()) as *mut u8);
__init[30][6] = ((b"WLAN_CHATTER_FILTER_TM_ADJ\0".as_ptr()) as *mut u8);
__init[30][7] = ((b"WLAN_CHATTER_BUFFER_FULL\0".as_ptr()) as *mut u8);
__init[30][8] = ((b"WLAN_CHATTER_TIMEOUT\0".as_ptr()) as *mut u8);
__init[30][9] = ((b"WLAN_CHATTER_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[31][0] = ((b"WOW_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[31][1] = ((b"WOW_ENABLE_CMDID\0".as_ptr()) as *mut u8);
__init[31][2] = ((b"WOW_RECV_DATA_PKT\0".as_ptr()) as *mut u8);
__init[31][3] = ((b"WOW_WAKE_HOST_DATA\0".as_ptr()) as *mut u8);
__init[31][4] = ((b"WOW_RECV_MGMT\0".as_ptr()) as *mut u8);
__init[31][5] = ((b"WOW_WAKE_HOST_MGMT\0".as_ptr()) as *mut u8);
__init[31][6] = ((b"WOW_RECV_EVENT\0".as_ptr()) as *mut u8);
__init[31][7] = ((b"WOW_WAKE_HOST_EVENT\0".as_ptr()) as *mut u8);
__init[31][8] = ((b"WOW_INIT\0".as_ptr()) as *mut u8);
__init[31][9] = ((b"WOW_RECV_MAGIC_PKT\0".as_ptr()) as *mut u8);
__init[31][10] = ((b"WOW_RECV_BITMAP_PATTERN\0".as_ptr()) as *mut u8);
__init[31][11] = ((b"WOW_AP_VDEV_DISALLOW\0".as_ptr()) as *mut u8);
__init[31][12] = ((b"WOW_STA_VDEV_DISALLOW\0".as_ptr()) as *mut u8);
__init[31][13] = ((b"WOW_P2PGO_VDEV_DISALLOW\0".as_ptr()) as *mut u8);
__init[31][14] = ((b"WOW_NS_OFLD_ENABLE\0".as_ptr()) as *mut u8);
__init[31][15] = ((b"WOW_ARP_OFLD_ENABLE\0".as_ptr()) as *mut u8);
__init[31][16] = ((b"WOW_NS_ARP_OFLD_DISABLE\0".as_ptr()) as *mut u8);
__init[31][17] = ((b"WOW_NS_RECEIVED\0".as_ptr()) as *mut u8);
__init[31][18] = ((b"WOW_NS_REPLIED\0".as_ptr()) as *mut u8);
__init[31][19] = ((b"WOW_ARP_RECEIVED\0".as_ptr()) as *mut u8);
__init[31][20] = ((b"WOW_ARP_REPLIED\0".as_ptr()) as *mut u8);
__init[31][21] = ((b"WOW_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[32][0] = ((b"\0".as_ptr()) as *mut u8);
__init[33][0] = ((b"\0".as_ptr()) as *mut u8);
__init[34][0] = ((b"TP_CHANGE_CHANNEL\0".as_ptr()) as *mut u8);
__init[34][1] = ((b"TP_LOCAL_SEND\0".as_ptr()) as *mut u8);
__init[35][0] = ((b"STA_SMPS_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[35][1] = ((b"STA_SMPS_DBGID_CREATE_PDEV_INSTANCE\0".as_ptr()) as *mut u8);
__init[35][2] = ((b"STA_SMPS_DBGID_CREATE_VIRTUAL_CHAN_INSTANCE\0".as_ptr()) as *mut u8);
__init[35][3] = ((b"STA_SMPS_DBGID_DELETE_VIRTUAL_CHAN_INSTANCE\0".as_ptr()) as *mut u8);
__init[35][4] = ((b"STA_SMPS_DBGID_CREATE_STA_INSTANCE\0".as_ptr()) as *mut u8);
__init[35][5] = ((b"STA_SMPS_DBGID_DELETE_STA_INSTANCE\0".as_ptr()) as *mut u8);
__init[35][6] = ((b"STA_SMPS_DBGID_VIRTUAL_CHAN_SMPS_START\0".as_ptr()) as *mut u8);
__init[35][7] = ((b"STA_SMPS_DBGID_VIRTUAL_CHAN_SMPS_STOP\0".as_ptr()) as *mut u8);
__init[35][8] = ((b"STA_SMPS_DBGID_SEND_SMPS_ACTION_FRAME\0".as_ptr()) as *mut u8);
__init[35][9] = ((b"STA_SMPS_DBGID_HOST_FORCED_MODE\0".as_ptr()) as *mut u8);
__init[35][10] = ((b"STA_SMPS_DBGID_FW_FORCED_MODE\0".as_ptr()) as *mut u8);
__init[35][11] = ((b"STA_SMPS_DBGID_RSSI_THRESHOLD_CROSSED\0".as_ptr()) as *mut u8);
__init[35][12] = ((b"STA_SMPS_DBGID_SMPS_ACTION_FRAME_COMPLETION\0".as_ptr()) as *mut u8);
__init[35][13] = ((b"STA_SMPS_DBGID_DTIM_EBT_EVENT_CHMASK_UPDATE\0".as_ptr()) as *mut u8);
__init[35][14] = ((b"STA_SMPS_DBGID_DTIM_CHMASK_UPDATE\0".as_ptr()) as *mut u8);
__init[35][15] = ((b"STA_SMPS_DBGID_DTIM_BEACON_EVENT_CHMASK_UPDATE\0".as_ptr()) as *mut u8);
__init[35][16] = ((b"STA_SMPS_DBGID_DTIM_POWER_STATE_CHANGE\0".as_ptr()) as *mut u8);
__init[35][17] = ((b"STA_SMPS_DBGID_DTIM_CHMASK_UPDATE_SLEEP\0".as_ptr()) as *mut u8);
__init[35][18] = ((b"STA_SMPS_DBGID_DTIM_CHMASK_UPDATE_AWAKE\0".as_ptr()) as *mut u8);
__init[35][19] = ((b"SMPS_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[36][0] = ((b"SWBMISS_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[36][1] = ((b"SWBMISS_ENABLED\0".as_ptr()) as *mut u8);
__init[36][2] = ((b"SWBMISS_DISABLED\0".as_ptr()) as *mut u8);
__init[36][3] = ((b"SWBMISS_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[37][0] = ((b"\0".as_ptr()) as *mut u8);
__init[38][0] = ((b"TDLS_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[38][1] = ((b"TDLS_DBGID_VDEV_CREATE\0".as_ptr()) as *mut u8);
__init[38][2] = ((b"TDLS_DBGID_VDEV_DELETE\0".as_ptr()) as *mut u8);
__init[38][3] = ((b"TDLS_DBGID_ENABLED_PASSIVE\0".as_ptr()) as *mut u8);
__init[38][4] = ((b"TDLS_DBGID_ENABLED_ACTIVE\0".as_ptr()) as *mut u8);
__init[38][5] = ((b"TDLS_DBGID_DISABLED\0".as_ptr()) as *mut u8);
__init[38][6] = ((b"TDLS_DBGID_CONNTRACK_TIMER\0".as_ptr()) as *mut u8);
__init[38][7] = ((b"TDLS_DBGID_WAL_SET\0".as_ptr()) as *mut u8);
__init[38][8] = ((b"TDLS_DBGID_WAL_GET\0".as_ptr()) as *mut u8);
__init[38][9] = ((b"TDLS_DBGID_WAL_PEER_UPDATE_SET\0".as_ptr()) as *mut u8);
__init[38][10] = ((b"TDLS_DBGID_WAL_PEER_UPDATE_EVT\0".as_ptr()) as *mut u8);
__init[38][11] = ((b"TDLS_DBGID_WAL_VDEV_CREATE\0".as_ptr()) as *mut u8);
__init[38][12] = ((b"TDLS_DBGID_WAL_VDEV_DELETE\0".as_ptr()) as *mut u8);
__init[38][13] = ((b"TDLS_DBGID_WLAN_EVENT\0".as_ptr()) as *mut u8);
__init[38][14] = ((b"TDLS_DBGID_WLAN_PEER_UPDATE_SET\0".as_ptr()) as *mut u8);
__init[38][15] = ((b"TDLS_DBGID_PEER_EVT_DRP_THRESH\0".as_ptr()) as *mut u8);
__init[38][16] = ((b"TDLS_DBGID_PEER_EVT_DRP_RATE\0".as_ptr()) as *mut u8);
__init[38][17] = ((b"TDLS_DBGID_PEER_EVT_DRP_RSSI\0".as_ptr()) as *mut u8);
__init[38][18] = ((b"TDLS_DBGID_PEER_EVT_DISCOVER\0".as_ptr()) as *mut u8);
__init[38][19] = ((b"TDLS_DBGID_PEER_EVT_DELETE\0".as_ptr()) as *mut u8);
__init[38][20] = ((b"TDLS_DBGID_PEER_CAP_UPDATE\0".as_ptr()) as *mut u8);
__init[38][21] = ((b"TDLS_DBGID_UAPSD_SEND_PTI_FRAME\0".as_ptr()) as *mut u8);
__init[38][22] = ((b"TDLS_DBGID_UAPSD_SEND_PTI_FRAME2PEER\0".as_ptr()) as *mut u8);
__init[38][23] = ((b"TDLS_DBGID_UAPSD_START_PTR_TIMER\0".as_ptr()) as *mut u8);
__init[38][24] = ((b"TDLS_DBGID_UAPSD_CANCEL_PTR_TIMER\0".as_ptr()) as *mut u8);
__init[38][25] = ((b"TDLS_DBGID_UAPSD_PTR_TIMER_TIMEOUT\0".as_ptr()) as *mut u8);
__init[38][26] = ((b"TDLS_DBGID_UAPSD_STA_PS_EVENT_HANDLER\0".as_ptr()) as *mut u8);
__init[38][27] = ((b"TDLS_DBGID_UAPSD_PEER_EVENT_HANDLER\0".as_ptr()) as *mut u8);
__init[38][28] = ((b"TDLS_DBGID_UAPSD_PS_DEFAULT_SETTINGS\0".as_ptr()) as *mut u8);
__init[38][29] = ((b"TDLS_DBGID_UAPSD_GENERIC\0".as_ptr()) as *mut u8);
__init[39][0] = ((b"WLAN_HB_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[39][1] = ((b"WLAN_HB_DBGID_INIT\0".as_ptr()) as *mut u8);
__init[39][2] = ((b"WLAN_HB_DBGID_TCP_GET_TXBUF_FAIL\0".as_ptr()) as *mut u8);
__init[39][3] = ((b"WLAN_HB_DBGID_TCP_SEND_FAIL\0".as_ptr()) as *mut u8);
__init[39][4] = ((b"WLAN_HB_DBGID_BSS_PEER_NULL\0".as_ptr()) as *mut u8);
__init[39][5] = ((b"WLAN_HB_DBGID_UDP_GET_TXBUF_FAIL\0".as_ptr()) as *mut u8);
__init[39][6] = ((b"WLAN_HB_DBGID_UDP_SEND_FAIL\0".as_ptr()) as *mut u8);
__init[39][7] = ((b"WLAN_HB_DBGID_WMI_CMD_INVALID_PARAM\0".as_ptr()) as *mut u8);
__init[39][8] = ((b"WLAN_HB_DBGID_WMI_CMD_INVALID_OP\0".as_ptr()) as *mut u8);
__init[39][9] = ((b"WLAN_HB_DBGID_WOW_NOT_ENTERED\0".as_ptr()) as *mut u8);
__init[39][10] = ((b"WLAN_HB_DBGID_ALLOC_SESS_FAIL\0".as_ptr()) as *mut u8);
__init[39][11] = ((b"WLAN_HB_DBGID_CTX_NULL\0".as_ptr()) as *mut u8);
__init[39][12] = ((b"WLAN_HB_DBGID_CHKSUM_ERR\0".as_ptr()) as *mut u8);
__init[39][13] = ((b"WLAN_HB_DBGID_UDP_TX\0".as_ptr()) as *mut u8);
__init[39][14] = ((b"WLAN_HB_DBGID_TCP_TX\0".as_ptr()) as *mut u8);
__init[39][15] = ((b"WLAN_HB_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[40][0] = ((b"TXBFEE_DBGID_START\0".as_ptr()) as *mut u8);
__init[40][1] = ((b"TXBFEE_DBGID_NDPA_RECEIVED\0".as_ptr()) as *mut u8);
__init[40][2] = ((b"TXBFEE_DBGID_HOST_CONFIG_TXBFEE_TYPE\0".as_ptr()) as *mut u8);
__init[40][3] = ((b"TXBFER_DBGID_SEND_NDPA\0".as_ptr()) as *mut u8);
__init[40][4] = ((b"TXBFER_DBGID_GET_NDPA_BUF_FAIL\0".as_ptr()) as *mut u8);
__init[40][5] = ((b"TXBFER_DBGID_SEND_NDPA_FAIL\0".as_ptr()) as *mut u8);
__init[40][6] = ((b"TXBFER_DBGID_GET_NDP_BUF_FAIL\0".as_ptr()) as *mut u8);
__init[40][7] = ((b"TXBFER_DBGID_SEND_NDP_FAIL\0".as_ptr()) as *mut u8);
__init[40][8] = ((b"TXBFER_DBGID_GET_BRPOLL_BUF_FAIL\0".as_ptr()) as *mut u8);
__init[40][9] = ((b"TXBFER_DBGID_SEND_BRPOLL_FAIL\0".as_ptr()) as *mut u8);
__init[40][10] = ((b"TXBFER_DBGID_HOST_CONFIG_CMDID\0".as_ptr()) as *mut u8);
__init[40][11] = ((b"TXBFEE_DBGID_HOST_CONFIG_CMDID\0".as_ptr()) as *mut u8);
__init[40][12] = ((b"TXBFEE_DBGID_ENABLED_ENABLED_UPLOAD_H\0".as_ptr()) as *mut u8);
__init[40][13] = ((b"TXBFEE_DBGID_UPLOADH_CV_TAG\0".as_ptr()) as *mut u8);
__init[40][14] = ((b"TXBFEE_DBGID_UPLOADH_H_TAG\0".as_ptr()) as *mut u8);
__init[40][15] = ((b"TXBFEE_DBGID_CAPTUREH_RECEIVED\0".as_ptr()) as *mut u8);
__init[40][16] = ((b"TXBFEE_DBGID_PACKET_IS_STEERED\0".as_ptr()) as *mut u8);
__init[40][17] = ((b"TXBFEE_UPLOADH_EVENT_ALLOC_MEM_FAIL\0".as_ptr()) as *mut u8);
__init[40][18] = ((b"TXBFEE_DBGID_END\0".as_ptr()) as *mut u8);
__init[42][0] = ((b"THERMAL_MGR_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[42][1] = ((b"THERMAL_MGR_NEW_THRESH\0".as_ptr()) as *mut u8);
__init[42][2] = ((b"THERMAL_MGR_THRESH_CROSSED\0".as_ptr()) as *mut u8);
__init[42][3] = ((b"THERMAL_MGR_DBGID_DEFINITION END\0".as_ptr()) as *mut u8);
__init[43][0] = ((b"\0".as_ptr()) as *mut u8);
__init[44][0] = ((b"RMC_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[44][1] = ((b"RMC_CREATE_INSTANCE\0".as_ptr()) as *mut u8);
__init[44][2] = ((b"RMC_DELETE_INSTANCE\0".as_ptr()) as *mut u8);
__init[44][3] = ((b"RMC_LDR_SEL\0".as_ptr()) as *mut u8);
__init[44][4] = ((b"RMC_NO_LDR\0".as_ptr()) as *mut u8);
__init[44][5] = ((b"RMC_LDR_NOT_SEL\0".as_ptr()) as *mut u8);
__init[44][6] = ((b"RMC_LDR_INF_SENT\0".as_ptr()) as *mut u8);
__init[44][7] = ((b"RMC_PEER_ADD\0".as_ptr()) as *mut u8);
__init[44][8] = ((b"RMC_PEER_DELETE\0".as_ptr()) as *mut u8);
__init[44][9] = ((b"RMC_PEER_UNKNOWN\0".as_ptr()) as *mut u8);
__init[44][10] = ((b"RMC_SET_MODE\0".as_ptr()) as *mut u8);
__init[44][11] = ((b"RMC_SET_ACTION_PERIOD\0".as_ptr()) as *mut u8);
__init[44][12] = ((b"RMC_ACRION_FRAME_RX\0".as_ptr()) as *mut u8);
__init[44][13] = ((b"RMC_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[45][0] = ((b"WLAN_STATS_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[45][1] = ((b"WLAN_STATS_DBGID_EST_LINKSPEED_VDEV_EN_DIS\0".as_ptr()) as *mut u8);
__init[45][2] = ((b"WLAN_STATS_DBGID_EST_LINKSPEED_CHAN_TIME_START\0".as_ptr()) as *mut u8);
__init[45][3] = ((b"WLAN_STATS_DBGID_EST_LINKSPEED_CHAN_TIME_END\0".as_ptr()) as *mut u8);
__init[45][4] = ((b"WLAN_STATS_DBGID_EST_LINKSPEED_CALC\0".as_ptr()) as *mut u8);
__init[45][5] = ((b"WLAN_STATS_DBGID_EST_LINKSPEED_UPDATE_HOME_CHAN\0".as_ptr()) as *mut u8);
__init[45][6] = ((b"WLAN_STATS_DBGID_DEFINITION_END\0".as_ptr()) as *mut u8);
__init[47][0] = ((b"IBSS_PS_DBGID_DEFINITION_START\0".as_ptr()) as *mut u8);
__init[47][1] = ((b"IBSS_PS_DBGID_PEER_CREATE\0".as_ptr()) as *mut u8);
__init[47][2] = ((b"IBSS_PS_DBGID_PEER_DELETE\0".as_ptr()) as *mut u8);
__init[47][3] = ((b"IBSS_PS_DBGID_VDEV_CREATE\0".as_ptr()) as *mut u8);
__init[47][4] = ((b"IBSS_PS_DBGID_VDEV_DELETE\0".as_ptr()) as *mut u8);
__init[47][5] = ((b"IBSS_PS_DBGID_VDEV_EVENT\0".as_ptr()) as *mut u8);
__init[47][6] = ((b"IBSS_PS_DBGID_PEER_EVENT\0".as_ptr()) as *mut u8);
__init[47][7] = ((b"IBSS_PS_DBGID_DELIVER_CAB\0".as_ptr()) as *mut u8);
__init[47][8] = ((b"IBSS_PS_DBGID_DELIVER_UC_DATA\0".as_ptr()) as *mut u8);
__init[47][9] = ((b"IBSS_PS_DBGID_DELIVER_UC_DATA_ERROR\0".as_ptr()) as *mut u8);
__init[47][10] = ((b"IBSS_PS_DBGID_UC_INACTIVITY_TMR_RESTART\0".as_ptr()) as *mut u8);
__init[47][11] = ((b"IBSS_PS_DBGID_MC_INACTIVITY_TMR_RESTART\0".as_ptr()) as *mut u8);
__init[47][12] = ((b"IBSS_PS_DBGID_NULL_TX_COMPLETION\0".as_ptr()) as *mut u8);
__init[47][13] = ((b"IBSS_PS_DBGID_ATIM_TIMER_START\0".as_ptr()) as *mut u8);
__init[47][14] = ((b"IBSS_PS_DBGID_UC_ATIM_SEND\0".as_ptr()) as *mut u8);
__init[47][15] = ((b"IBSS_PS_DBGID_BC_ATIM_SEND\0".as_ptr()) as *mut u8);
__init[47][16] = ((b"IBSS_PS_DBGID_UC_TIMEOUT\0".as_ptr()) as *mut u8);
__init[47][17] = ((b"IBSS_PS_DBGID_PWR_COLLAPSE_ALLOWED\0".as_ptr()) as *mut u8);
__init[47][18] = ((b"IBSS_PS_DBGID_PWR_COLLAPSE_NOT_ALLOWED\0".as_ptr()) as *mut u8);
__init[47][19] = ((b"IBSS_PS_DBGID_SET_PARAM\0".as_ptr()) as *mut u8);
__init[47][20] = ((b"IBSS_PS_DBGID_HOST_TX_PAUSE\0".as_ptr()) as *mut u8);
__init[47][21] = ((b"IBSS_PS_DBGID_HOST_TX_UNPAUSE\0".as_ptr()) as *mut u8);
__init[47][22] = ((b"IBSS_PS_DBGID_PS_DESC_BIN_HWM\0".as_ptr()) as *mut u8);
__init[47][23] = ((b"IBSS_PS_DBGID_PS_DESC_BIN_LWM\0".as_ptr()) as *mut u8);
__init[47][24] = ((b"IBSS_PS_DBGID_PS_KICKOUT_PEER\0".as_ptr()) as *mut u8);
__init[47][25] = ((b"IBSS_PS_DBGID_SET_PEER_PARAM\0".as_ptr()) as *mut u8);
__init[47][26] = ((b"IBSS_PS_DBGID_BCN_ATIM_WIN_MISMATCH\0".as_ptr()) as *mut u8);
__init[47][27] = ((b"IBSS_PS_DBGID_RX_CHAINMASK_CHANGE\0".as_ptr()) as *mut u8);
__init[48][0] = ((b"HIF_UART_DBGID_START\0".as_ptr()) as *mut u8);
__init[48][1] = ((b"HIF_UART_DBGID_POWER_STATE\0".as_ptr()) as *mut u8);
__init[48][2] = ((b"HIF_UART_DBGID_TXRX_FLOW\0".as_ptr()) as *mut u8);
__init[48][3] = ((b"HIF_UART_DBGID_TXRX_CTRL_CHAR\0".as_ptr()) as *mut u8);
__init[48][4] = ((b"HIF_UART_DBGID_TXRX_BUF_DUMP\0".as_ptr()) as *mut u8);
__init[49][0] = ((b"\0".as_ptr()) as *mut u8);
__init[50][0] = ((b"EXTSCAN_START\0".as_ptr()) as *mut u8);
__init[50][1] = ((b"EXTSCAN_STOP\0".as_ptr()) as *mut u8);
__init[50][2] = ((b"EXTSCAN_CLEAR_ENTRY_CONTENT\0".as_ptr()) as *mut u8);
__init[50][3] = ((b"EXTSCAN_GET_FREE_ENTRY_SUCCESS\0".as_ptr()) as *mut u8);
__init[50][4] = ((b"EXTSCAN_GET_FREE_ENTRY_INCONSISTENT\0".as_ptr()) as *mut u8);
__init[50][5] = ((b"EXTSCAN_GET_FREE_ENTRY_NO_MORE_ENTRIES\0".as_ptr()) as *mut u8);
__init[50][6] = ((b"EXTSCAN_CREATE_ENTRY_SUCCESS\0".as_ptr()) as *mut u8);
__init[50][7] = ((b"EXTSCAN_CREATE_ENTRY_ERROR\0".as_ptr()) as *mut u8);
__init[50][8] = ((b"EXTSCAN_SEARCH_SCAN_ENTRY_QUEUE\0".as_ptr()) as *mut u8);
__init[50][9] = ((b"EXTSCAN_SEARCH_SCAN_ENTRY_KEY_FOUND\0".as_ptr()) as *mut u8);
__init[50][10] = ((b"EXTSCAN_SEARCH_SCAN_ENTRY_KEY_NOT_FOUND\0".as_ptr()) as *mut u8);
__init[50][11] = ((b"EXTSCAN_ADD_ENTRY\0".as_ptr()) as *mut u8);
__init[50][12] = ((b"EXTSCAN_BUCKET_SEND_OPERATION_EVENT\0".as_ptr()) as *mut u8);
__init[50][13] = ((b"EXTSCAN_BUCKET_SEND_OPERATION_EVENT_FAILED\0".as_ptr()) as *mut u8);
__init[50][14] = ((b"EXTSCAN_BUCKET_START_SCAN_CYCLE\0".as_ptr()) as *mut u8);
__init[50][15] = ((b"EXTSCAN_BUCKET_PERIODIC_TIMER\0".as_ptr()) as *mut u8);
__init[50][16] = ((b"EXTSCAN_SEND_START_STOP_EVENT\0".as_ptr()) as *mut u8);
__init[50][17] = ((b"EXTSCAN_NOTIFY_WLAN_CHANGE\0".as_ptr()) as *mut u8);
__init[50][18] = ((b"EXTSCAN_NOTIFY_WLAN_HOTLIST_MATCH\0".as_ptr()) as *mut u8);
__init[50][19] = ((b"EXTSCAN_MAIN_RECEIVED_FRAME\0".as_ptr()) as *mut u8);
__init[50][20] = ((b"EXTSCAN_MAIN_NO_SSID_IE\0".as_ptr()) as *mut u8);
__init[50][21] = ((b"EXTSCAN_MAIN_MALFORMED_FRAME\0".as_ptr()) as *mut u8);
__init[50][22] = ((b"EXTSCAN_FIND_BSSID_BY_REFERENCE\0".as_ptr()) as *mut u8);
__init[50][23] = ((b"EXTSCAN_FIND_BSSID_BY_REFERENCE_ERROR\0".as_ptr()) as *mut u8);
__init[50][24] = ((b"EXTSCAN_NOTIFY_TABLE_USAGE\0".as_ptr()) as *mut u8);
__init[50][25] = ((b"EXTSCAN_FOUND_RSSI_ENTRY\0".as_ptr()) as *mut u8);
__init[50][26] = ((b"EXTSCAN_BSSID_FOUND_RSSI_SAMPLE\0".as_ptr()) as *mut u8);
__init[50][27] = ((b"EXTSCAN_BSSID_ADDED_RSSI_SAMPLE\0".as_ptr()) as *mut u8);
__init[50][28] = ((b"EXTSCAN_BSSID_REPLACED_RSSI_SAMPLE\0".as_ptr()) as *mut u8);
__init[50][29] = ((b"EXTSCAN_BSSID_TRANSFER_CURRENT_SAMPLES\0".as_ptr()) as *mut u8);
__init[50][30] = ((b"EXTSCAN_BUCKET_PROCESS_SCAN_EVENT\0".as_ptr()) as *mut u8);
__init[50][31] = ((b"EXTSCAN_BUCKET_CANNOT_FIND_BUCKET\0".as_ptr()) as *mut u8);
__init[50][32] = ((b"EXTSCAN_START_SCAN_REQUEST_FAILED\0".as_ptr()) as *mut u8);
__init[50][33] = ((b"EXTSCAN_BUCKET_STOP_CURRENT_SCANS\0".as_ptr()) as *mut u8);
__init[50][34] = ((b"EXTSCAN_BUCKET_SCAN_STOP_REQUEST\0".as_ptr()) as *mut u8);
__init[50][35] = ((b"EXTSCAN_BUCKET_PERIODIC_TIMER_ERROR\0".as_ptr()) as *mut u8);
__init[50][36] = ((b"EXTSCAN_BUCKET_START_OPERATION\0".as_ptr()) as *mut u8);
__init[50][37] = ((b"EXTSCAN_START_INTERNAL_ERROR\0".as_ptr()) as *mut u8);
__init[50][38] = ((b"EXTSCAN_NOTIFY_HOTLIST_MATCH\0".as_ptr()) as *mut u8);
__init[50][39] = ((b"EXTSCAN_CONFIG_HOTLIST_TABLE\0".as_ptr()) as *mut u8);
__init[50][40] = ((b"EXTSCAN_CONFIG_WLAN_CHANGE_TABLE\0".as_ptr()) as *mut u8);
__init[51][0] = ((b"UNIT_TEST_GEN\0".as_ptr()) as *mut u8);
__init[52][0] = ((b"MLME_DEBUG_CMN\0".as_ptr()) as *mut u8);
__init[52][1] = ((b"MLME_IF\0".as_ptr()) as *mut u8);
__init[52][2] = ((b"MLME_AUTH\0".as_ptr()) as *mut u8);
__init[52][3] = ((b"MLME_REASSOC\0".as_ptr()) as *mut u8);
__init[52][4] = ((b"MLME_DEAUTH\0".as_ptr()) as *mut u8);
__init[52][5] = ((b"MLME_DISASSOC\0".as_ptr()) as *mut u8);
__init[52][6] = ((b"MLME_ROAM\0".as_ptr()) as *mut u8);
__init[52][7] = ((b"MLME_RETRY\0".as_ptr()) as *mut u8);
__init[52][8] = ((b"MLME_TIMER\0".as_ptr()) as *mut u8);
__init[52][9] = ((b"MLME_FRMPARSE\0".as_ptr()) as *mut u8);
__init[53][0] = ((b"SUPPL_INIT\0".as_ptr()) as *mut u8);
__init[53][1] = ((b"SUPPL_RECV_EAPOL\0".as_ptr()) as *mut u8);
__init[53][2] = ((b"SUPPL_RECV_EAPOL_TIMEOUT\0".as_ptr()) as *mut u8);
__init[53][3] = ((b"SUPPL_SEND_EAPOL\0".as_ptr()) as *mut u8);
__init[53][4] = ((b"SUPPL_MIC_MISMATCH\0".as_ptr()) as *mut u8);
__init[53][5] = ((b"SUPPL_FINISH\0".as_ptr()) as *mut u8);
__init } };
    pub static fops_dbglog_block: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(dbglog_block_open);
__init.release = Some(dbglog_block_release);
__init.read = Some(dbglog_block_read);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(default_llseek);
__init } };
}
use __globals::get_version;
use __globals::gprint_limiter;
use __globals::tgt_assert_enable;
use __globals::g_fwlog_debug_description;
pub use __globals::debug_fwlog;
pub use __globals::mod_print;
pub use __globals::dbglog_process_type;
pub use __globals::DBG_MSG_ARR;
use __globals::fops_dbglog_block;

// source line 85
unsafe extern "C" fn dbglog_get_module_str(mut module_id: u32) -> *const u8 {
    match ((module_id) as i128) {
        0 => '__kf_sw_1: {
            return ((b"INF\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"WMI\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"STA PS\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"WHAL\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"COEX\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"ROAM\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"CHANMGR\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"RESMGR\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"VDEV\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"SCAN\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"RC\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"AP PS\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"BA\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"MGMT\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"DATA\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"HTT\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"HOST\0".as_ptr()) as *const u8);
        },
        17 => '__kf_sw_1: {
            return ((b"BEACON\0".as_ptr()) as *const u8);
        },
        18 => '__kf_sw_1: {
            return ((b"OFFLOAD\0".as_ptr()) as *const u8);
        },
        19 => '__kf_sw_1: {
            return ((b"WAL\0".as_ptr()) as *const u8);
        },
        20 => '__kf_sw_1: {
            return ((b"DE\0".as_ptr()) as *const u8);
        },
        21 => '__kf_sw_1: {
            return ((b"PCIELP\0".as_ptr()) as *const u8);
        },
        22 => '__kf_sw_1: {
            return ((b"RTT\0".as_ptr()) as *const u8);
        },
        24 => '__kf_sw_1: {
            return ((b"DCS\0".as_ptr()) as *const u8);
        },
        25 => '__kf_sw_1: {
            return ((b"CACHEMGR\0".as_ptr()) as *const u8);
        },
        26 => '__kf_sw_1: {
            return ((b"ANI\0".as_ptr()) as *const u8);
        },
        34 => '__kf_sw_1: {
            return ((b"TESTPOINT\0".as_ptr()) as *const u8);
        },
        35 => '__kf_sw_1: {
            return ((b"STA_SMPS\0".as_ptr()) as *const u8);
        },
        38 => '__kf_sw_1: {
            return ((b"TDLS\0".as_ptr()) as *const u8);
        },
        27 => '__kf_sw_1: {
            return ((b"P2P\0".as_ptr()) as *const u8);
        },
        31 => '__kf_sw_1: {
            return ((b"WoW\0".as_ptr()) as *const u8);
        },
        47 => '__kf_sw_1: {
            return ((b"IBSS PS\0".as_ptr()) as *const u8);
        },
        50 => '__kf_sw_1: {
            return ((b"ExtScan\0".as_ptr()) as *const u8);
        },
        51 => '__kf_sw_1: {
            return ((b"UNIT_TEST\0".as_ptr()) as *const u8);
        },
        52 => '__kf_sw_1: {
            return ((b"MLME\0".as_ptr()) as *const u8);
        },
        53 => '__kf_sw_1: {
            return ((b"SUPPLICANT\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_module_log_enable(mut wmi_handle: *mut wmi_unified, mut mod_id: u32, mut isenable: bool) -> i32 {
    let mut val: u32 = (0 as u32);
    if ((mod_id) > ((((159 as i32)) as u32))) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbglog_module_log_enable: Invalid module id %d\n\0".as_ptr()) as *const u8), ((b"dbglog_module_log_enable\0".as_ptr()) as *const u8), mod_id);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        { let __old = val; let __nv = (__old | (((((mod_id) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32)))); val = __nv; __nv };
    }
    if isenable {
        {
            { let __old = val; let __nv = (__old | ((((1 as i32)) as u32))); val = __nv; __nv };
        }
    } else {
        {
            { let __old = val; let __nv = (__old | ((((5 as i32)) as u32))); val = __nv; __nv };
        }
    }
    wma_config_debug_module_cmd(wmi_handle, (((1 as i32)) as u32), val, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (0 as u32));
    return (0 as i32);
}

// source line 1291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_vap_log_enable(mut wmi_handle: *mut wmi_unified, mut vap_id: u16, mut isenable: bool) -> i32 {
    if ((((vap_id) as i32)) > ((15 as i32))) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbglog_vap_log_enable:Invalid vap_id %d\n\0".as_ptr()) as *const u8), ((b"dbglog_vap_log_enable\0".as_ptr()) as *const u8), ((vap_id) as i32));
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    wma_config_debug_module_cmd(wmi_handle, (((if (((isenable) as i32)) != 0 { (2 as i32) } else { (3 as i32) })) as u32), ((vap_id) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (0 as u32));
    return (0 as i32);
}

// source line 1309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_set_log_lvl(mut wmi_handle: *mut wmi_unified, mut log_lvl: u32) -> i32 {
    let mut val: u32 = (0 as u32);
    if ((log_lvl) > ((((6 as i32)) as u32))) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbglog_set_log_lvl:Invalid log level %d\n\0".as_ptr()) as *const u8), ((b"dbglog_set_log_lvl\0".as_ptr()) as *const u8), log_lvl);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        { let __old = val; let __nv = (__old | (((((-65536i128) as i32)) as u32))); val = __nv; __nv };
    }
    {
        { let __old = val; let __nv = (__old | (((log_lvl) & ((((255 as i32)) as u32))))); val = __nv; __nv };
    }
    wma_config_debug_module_cmd(wmi_handle, (((1 as i32)) as u32), val, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (0 as u32));
    return (0 as i32);
}

// source line 1328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_set_mod_log_lvl(mut wmi_handle: *mut wmi_unified, mut mod_log_lvl: u32) -> i32 {
    wma_config_debug_module_cmd(wmi_handle, (((1 as i32)) as u32), mod_log_lvl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (0 as u32));
    return (0 as i32);
}

// source line 1337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_set_mod_wow_log_lvl(mut wmi_handle: *mut wmi_unified, mut mod_log_lvl: u32) -> i32 {
    wma_config_debug_module_cmd(wmi_handle, (((6 as i32)) as u32), mod_log_lvl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (0 as u32));
    return (0 as i32);
}

// source line 1348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_set_vap_enable_bitmap(mut wmi_handle: *mut wmi_unified, mut vap_enable_bitmap: u32) {
    wma_config_debug_module_cmd(wmi_handle, (((4 as i32)) as u32), vap_enable_bitmap, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (0 as u32));
}

// source line 1357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_set_mod_enable_bitmap(mut wmi_handle: *mut wmi_unified, mut log_level: u32, mut mod_enable_bitmap: *mut u32, mut bitmap_len: u32) {
    wma_config_debug_module_cmd(wmi_handle, (((5 as i32)) as u32), log_level, mod_enable_bitmap, bitmap_len);
}

// source line 1365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_report_enable(mut wmi_handle: *mut wmi_unified, mut isenable: bool) -> i32 {
    let mut bitmap: [i32; 2] = { let mut __init: [i32; 2] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    if isenable {
        dbglog_set_vap_enable_bitmap(wmi_handle, (((65535 as i32)) as u32));
        (*((((&raw mut (bitmap))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (((4294967295 as u32)) as i32);
        (*((((&raw mut (bitmap))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (31 as i32);
        dbglog_set_mod_enable_bitmap(wmi_handle, (0 as u32), (((((&raw mut (bitmap))) as *mut i32)) as *mut u32), (((2 as i32)) as u32));
    } else {
        dbglog_set_vap_enable_bitmap(wmi_handle, (((*((((&raw mut (bitmap))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32));
        dbglog_set_mod_enable_bitmap(wmi_handle, (((6 as i32)) as u32), (((((&raw mut (bitmap))) as *mut i32)) as *mut u32), (((2 as i32)) as u32));
    }
    return (0 as i32);
}

// source line 1384
unsafe extern "C" fn dbglog_get_msg(mut moduleid: u32, mut debugid: u32) -> *mut u8 {
    static mut unknown_str: [u8; 64] = [0 as u8; 64];
    if ((((moduleid) < ((((159 as i32)) as u32)))) && (((debugid) < ((((256 as i32)) as u32))))) {
        let mut str: *mut u8 = (*((((((((&raw mut (DBG_MSG_ARR))) as *mut [*mut u8; 256])).wrapping_offset((moduleid) as isize))) as *mut *mut u8)).wrapping_offset((debugid) as isize));
        if ((!(str).is_null()) && ((((((*(str).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))))) {
            return str;
        }
    }
    snprintf((((&raw mut (unknown_str))) as *mut u8), (64u64), ((b"UNKNOWN %u:%u\0".as_ptr()) as *const u8), moduleid, debugid);
    return (((&raw mut (unknown_str))) as *mut u8);
}

// source line 1401
unsafe extern "C" fn dbglog_printf(mut timestamp: u32, mut vap_id: u16, mut fmt: *const u8, mut __kforge_va: ...) {
    let mut buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut ap: __va_list = core::mem::zeroed::<__va_list>();
    if ((((vap_id) as i32)) < ((15 as i32))) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FWLOG: [%u] vap-%u \0".as_ptr()) as *const u8), ((b"dbglog_printf\0".as_ptr()) as *const u8), timestamp, ((vap_id) as i32));
            }
        }
    } else {
        {
            if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FWLOG: [%u] \0".as_ptr()) as *const u8), ((b"dbglog_printf\0".as_ptr()) as *const u8), timestamp);
            }
        }
    }
    { let __dst = ((&raw mut (ap))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    vsnprintf((((&raw mut (buf))) as *mut u8), (128u64), fmt, ap);
    ();
    {
        if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s\n\0".as_ptr()) as *const u8), ((b"dbglog_printf\0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
        }
    }
}

// source line 1423
unsafe extern "C" fn dbglog_printf_no_line_break(mut timestamp: u32, mut vap_id: u16, mut fmt: *const u8, mut __kforge_va: ...) {
    let mut buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut ap: __va_list = core::mem::zeroed::<__va_list>();
    if ((((vap_id) as i32)) < ((15 as i32))) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FWLOG: [%u] vap-%u \0".as_ptr()) as *const u8), ((b"dbglog_printf_no_line_break\0".as_ptr()) as *const u8), timestamp, ((vap_id) as i32));
            }
        }
    } else {
        {
            if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FWLOG: [%u] \0".as_ptr()) as *const u8), ((b"dbglog_printf_no_line_break\0".as_ptr()) as *const u8), timestamp);
            }
        }
    }
    { let __dst = ((&raw mut (ap))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    vsnprintf((((&raw mut (buf))) as *mut u8), (128u64), fmt, ap);
    ();
    {
        if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s\0".as_ptr()) as *const u8), ((b"dbglog_printf_no_line_break\0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
        }
    }
}

// source line 1448
unsafe extern "C" fn dbglog_default_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    let mut i: i32 = 0 as i32;
    if ((((vap_id) as i32)) < ((15 as i32))) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FWLOG: [%u] vap-%u %s ( \0".as_ptr()) as *const u8), ((b"dbglog_default_print_handler\0".as_ptr()) as *const u8), timestamp, ((vap_id) as i32), dbglog_get_msg(mod_id, dbg_id));
            }
        }
    } else {
        {
            if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FWLOG: [%u] %s ( \0".as_ptr()) as *const u8), ((b"dbglog_default_print_handler\0".as_ptr()) as *const u8), timestamp, dbglog_get_msg(mod_id, dbg_id));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((numargs) as i32)))) { break '__kf_loop_1; }
            {
                if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %#x\0".as_ptr()) as *const u8), ((b"dbglog_default_print_handler\0".as_ptr()) as *const u8), (*(args).wrapping_offset((i) as isize)));
                }
            }
            if ((((i).wrapping_add((1 as i32)))) < (((numargs) as i32))) {
                {
                    if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: , \0".as_ptr()) as *const u8), ((b"dbglog_default_print_handler\0".as_ptr()) as *const u8));
                    }
                }
            }
        }
    }
    {
        if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  )\n\0".as_ptr()) as *const u8), ((b"dbglog_default_print_handler\0".as_ptr()) as *const u8));
        }
    }
    return ((1 as i32)) != 0;
}

// source line 1481
unsafe extern "C" fn dbglog_print_raw_data(mut buffer: *mut u32, mut length: u32) -> i32 {
    let mut timestamp: u32 = 0 as u32;
    let mut debugid: u32 = 0 as u32;
    let mut moduleid: u32 = 0 as u32;
    let mut numargs: u16 = 0 as u16;
    let mut curArgs: u16 = 0 as u16;
    let mut count: u32 = 0 as u32;
    let mut totalWriteLen: u32 = 0 as u32;
    let mut writeLen: u32 = 0 as u32;
    let mut parseArgsString: [u8; 109] = core::mem::zeroed::<[u8; 109]>();
    let mut dbgidString: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                count = (0 as u32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(((((count).wrapping_add((((1 as i32)) as u32)))) < (length)))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                debugid = (((*(buffer).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize))) & ((((1023 as i32)) as u32)));
                moduleid = (((((*(buffer).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize))) & ((((261120 as i32)) as u32)))) >> (((10 as i32)) as u32));
                numargs = (((((((*(buffer).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize))) & ((4227858432 as u32)))) >> (((26 as i32)) as u32))) as u16);
                timestamp = (((*(buffer).wrapping_offset((count) as isize))) & ((4294967295 as u32)));
                if (!(((((((moduleid) < ((((159 as i32)) as u32)))) && (((debugid) < ((((256 as i32)) as u32)))))) && (((((numargs) as i32)) <= ((9 as i32))))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                qdf_mem_zero((((((&raw mut (parseArgsString))) as *mut u8)) as *mut core::ffi::c_void), (((109u64)) as u32));
                totalWriteLen = (0 as u32);
                if (((!((numargs) != 0))) || (((((((count).wrapping_add(((numargs) as u32)))).wrapping_add((((2 as i32)) as u32)))) > (length)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                {
                    curArgs = (0 as u16);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = curArgs; let __nv = (__old).wrapping_add(1); curArgs = __nv; __old }; }
                        if !(((((curArgs) as i32)) < (((numargs) as i32)))) { break '__kf_loop_1; }
                        writeLen = ((snprintf(((((&raw mut (parseArgsString))) as *mut u8)).wrapping_offset((totalWriteLen) as isize), (((((((109 as i32)) as u32)).wrapping_sub(totalWriteLen))) as u64), ((b"%x \0".as_ptr()) as *const u8), (*(buffer).wrapping_offset((((((count).wrapping_add((((2 as i32)) as u32)))).wrapping_add(((curArgs) as u32)))) as isize)))) as u32);
                        { let __old = totalWriteLen; let __nv = __old.wrapping_add(writeLen); totalWriteLen = __nv; __nv };
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: skip_args_processing
            2 => {
                if ((debugid) < ((((256 as i32)) as u32))) {
                    dbgidString = (*((((((((&raw mut (DBG_MSG_ARR))) as *mut [*mut u8; 256])).wrapping_offset((moduleid) as isize))) as *mut *mut u8)).wrapping_offset((debugid) as isize));
                    if !(dbgidString).is_null() {
                        {
                            if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fw:%s(%x %x):%s\n\0".as_ptr()) as *const u8), ((b"dbglog_print_raw_data\0".as_ptr()) as *const u8), dbgidString, timestamp, (*(buffer).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)), (((&raw mut (parseArgsString))) as *mut u8));
                            }
                        }
                    } else {
                        {
                            if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fw:%s:m:%x,id:%x(%x %x):%s\n\0".as_ptr()) as *const u8), ((b"dbglog_print_raw_data\0".as_ptr()) as *const u8), ((b"UNKNOWN\0".as_ptr()) as *mut u8), moduleid, debugid, timestamp, (*(buffer).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)), (((&raw mut (parseArgsString))) as *mut u8));
                            }
                        }
                    }
                } else {
                    if ((debugid) == ((((1000 as i32)) as u32))) {
                        {
                            if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fw:%s:m:%x,id:%x(%x %x):%s\n\0".as_ptr()) as *const u8), ((b"dbglog_print_raw_data\0".as_ptr()) as *const u8), ((b"DBGLOG_SM_MSG\0".as_ptr()) as *mut u8), moduleid, debugid, timestamp, (*(buffer).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)), (((&raw mut (parseArgsString))) as *mut u8));
                            }
                        }
                    } else {
                        {
                            if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fw:%s:m:%x,id:%x(%x %x):%s\n\0".as_ptr()) as *const u8), ((b"dbglog_print_raw_data\0".as_ptr()) as *const u8), ((b"UNKNOWN\0".as_ptr()) as *mut u8), moduleid, debugid, timestamp, (*(buffer).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize)), (((&raw mut (parseArgsString))) as *mut u8));
                            }
                        }
                    }
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_1
            3 => {
                { let __old = count; let __nv = __old.wrapping_add(((((((numargs) as i32)).wrapping_add((2 as i32)))) as u32)); count = __nv; __nv };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            4 => {
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1565
unsafe extern "C" fn dbglog_debugfs_raw_data(mut wmi_handle: *mut wmi_unified, mut buf: *const u8, mut length: u32, mut dropped: u32) -> i32 {
    let mut fwlog: *mut fwdebug = (((&raw mut (*(wmi_handle)).dbglog)) as *mut fwdebug);
    let mut slot: *mut dbglog_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dbglog_slot);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut slot_len: u64 = 0 as u64;
    if ({ let mut __ret_warn_on: i32 = (((!((!(((length) > ((((1500 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((19 as i32)).wrapping_neg();
    }
    slot_len = (1516 as u64);
    skb = alloc_skb(((slot_len) as u32), (3264 as u32));
    if (!(!(skb).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    slot = ((skb_put(skb, ((slot_len) as u32))) as *mut dbglog_slot);
    core::ptr::write_unaligned(((&raw mut (*(slot)).diag_type)) as *mut u32, (((2 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(slot)).timestamp)) as *mut u32, ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(slot)).length)) as *mut u32, length);
    core::ptr::write_unaligned(((&raw mut (*(slot)).dropped)) as *mut u32, dropped);
    memcpy((((((&raw mut (*(slot)).payload)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((length) as u64));
    memset(((((((&raw mut (*(slot)).payload)) as *mut u8)).wrapping_offset((length) as isize)) as *mut core::ffi::c_void), (0 as i32), (((((((1500 as i32)) as u32)).wrapping_sub(length))) as u64));
    spin_lock_bh((((&raw mut ((*(fwlog)).fwlog_queue).lock)) as *mut spinlock));
    __skb_queue_tail((((&raw mut (*(fwlog)).fwlog_queue)) as *mut sk_buff_head), skb);
    complete((((&raw mut (*(fwlog)).fwlog_completion)) as *mut completion));
    '__kf_loop_1: while ((skb_queue_len((((((&raw mut (*(fwlog)).fwlog_queue)) as *mut sk_buff_head)) as *const sk_buff_head))) > ((((20 as i32)) as u32))) {
        skb = __skb_dequeue((((&raw mut (*(fwlog)).fwlog_queue)) as *mut sk_buff_head));
        if !(skb).is_null() {
            kfree_skb(skb);
        }
    }
    {
        if (!((spin_is_locked((((&raw mut ((*(fwlog)).fwlog_queue).lock)) as *mut spinlock))) != 0)) {
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_2();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: unlock addr=%pK, %s\0".as_ptr()) as *const u8), ((b"dbglog_debugfs_raw_data\0".as_ptr()) as *const u8), (((&raw mut ((*(fwlog)).fwlog_queue).lock)) as *mut spinlock), (if (!((spin_is_locked((((&raw mut ((*(fwlog)).fwlog_queue).lock)) as *mut spinlock))) != 0)) { ((b"Not locked\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
        }
        spin_unlock_bh((((&raw mut ((*(fwlog)).fwlog_queue).lock)) as *mut spinlock));
    }
    return (1 as i32);
}

// source line 1620
unsafe extern "C" fn nl_srv_bcast_fw_logs(mut skb: *mut sk_buff) -> i32 {
    return nl_srv_bcast(skb, (2 as i32), (27 as i32));
}

// source line 1637
unsafe extern "C" fn send_fw_diag_nl_data(mut buffer: *const u8, mut len: u32, mut event_type: u32) -> i32 {
    let mut skb_out: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nlh: *mut nlmsghdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsghdr);
    let mut res: i32 = (0 as i32);
    let mut wnl: *mut sAniNlMsg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniNlMsg);
    let mut radio: i32 = 0 as i32;
    let mut msg_len: i32 = 0 as i32;
    if ({ let mut __ret_warn_on: i32 = (((!((!(((len) > ((((1500 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_3();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((19 as i32)).wrapping_neg();
    }
    if ((nl_srv_is_initialized()) != ((0 as i32))) {
        return ((5 as i32)).wrapping_neg();
    }
    radio = cds_get_radio_index();
    if ((radio) == (((22 as i32)).wrapping_neg())) {
        return ((5 as i32)).wrapping_neg();
    }
    if (cds_is_multicast_logging()) != 0 {
        msg_len = ((((((len) as u64)).wrapping_add((4u64)))) as i32);
        skb_out = nlmsg_new(((msg_len) as u64), (3264 as u32));
        if (!(!(skb_out).is_null())) {
            {
                if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate new skb\n\0".as_ptr()) as *const u8), ((b"send_fw_diag_nl_data\0".as_ptr()) as *const u8));
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        nlh = nlmsg_put(skb_out, (0 as u32), (0 as u32), (27 as i32), msg_len, (0 as i32));
        if (!(!(nlh).is_null())) {
            kfree_skb(skb_out);
            return ((90 as i32)).wrapping_neg();
        }
        wnl = ((nlh) as *mut sAniNlMsg);
        (*(wnl)).radio = radio;
        memcpy((((nlmsg_data(((nlh) as *const nlmsghdr))) as *mut u8).wrapping_offset(((4u64)) as isize) as *mut core::ffi::c_void), ((buffer) as *const core::ffi::c_void), ((len) as u64));
        res = nl_srv_bcast_fw_logs(skb_out);
        if ((((res) < ((0 as i32)))) && (((res) != (((3 as i32)).wrapping_neg())))) {
            {
                if ((((debug_fwlog).CurrentMask) & ((((16 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: nl_srv_bcast_fw_logs failed 0x%x\n\0".as_ptr()) as *const u8), ((b"send_fw_diag_nl_data\0".as_ptr()) as *const u8), ((b"send_fw_diag_nl_data\0".as_ptr()) as *const u8), res);
                }
            }
            return res;
        }
    }
    return res;
}

// source line 1696
unsafe extern "C" fn process_fw_diag_event_data(mut datap: *mut u8, mut num_data: u32) -> i32 {
    let mut diag_type: u32 = 0 as u32;
    let mut nl_data_len: u32 = 0 as u32;
    let mut diag_data_len: u32 = 0 as u32;
    let mut diag_data: *mut wlan_diag_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_diag_data);
    '__kf_loop_1: while ((((num_data) as u64)) >= ((12u64))) {
        diag_data = ((datap) as *mut wlan_diag_data);
        diag_type = (((*(diag_data)).word0) & ((((255 as i32)) as u32)));
        diag_data_len = (((((*(diag_data)).word0) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
        nl_data_len = (((((12u64)).wrapping_add(((diag_data_len) as u64)))) as u32);
        if ((nl_data_len) > (num_data)) {
            {
                if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: processed all the messages\n\0".as_ptr()) as *const u8), ((b"process_fw_diag_event_data\0".as_ptr()) as *const u8));
                }
            }
            return (0 as i32);
        }
        match ((diag_type) as i128) {
            0 => '__kf_sw_2: {
                return send_fw_diag_nl_data(((datap) as *const u8), nl_data_len, diag_type);
                break '__kf_sw_2;
            },
            1 => '__kf_sw_2: {
                return send_fw_diag_nl_data(((datap) as *const u8), nl_data_len, diag_type);
                break '__kf_sw_2;
            },
            _ => {}
        }
        { let __old = datap; let __nv = __old.wrapping_offset((nl_data_len) as isize); datap = __nv; __nv };
        { let __old = num_data; let __nv = __old.wrapping_sub(nl_data_len); num_data = __nv; __nv };
    }
    return (0 as i32);
}

// source line 1734
unsafe extern "C" fn send_diag_netlink_data(mut buffer: *const u8, mut len: u32, mut cmd: u32) -> i32 {
    let mut skb_out: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nlh: *mut nlmsghdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsghdr);
    let mut res: i32 = (0 as i32);
    let mut slot: *mut dbglog_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dbglog_slot);
    let mut slot_len: u64 = 0 as u64;
    let mut wnl: *mut sAniNlMsg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniNlMsg);
    let mut radio: i32 = 0 as i32;
    if ({ let mut __ret_warn_on: i32 = (((!((!(((len) > ((((1500 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_4();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((19 as i32)).wrapping_neg();
    }
    if ((nl_srv_is_initialized()) != ((0 as i32))) {
        return ((5 as i32)).wrapping_neg();
    }
    radio = cds_get_radio_index();
    if ((radio) == (((22 as i32)).wrapping_neg())) {
        return ((5 as i32)).wrapping_neg();
    }
    if (cds_is_multicast_logging()) != 0 {
        slot_len = (1520 as u64);
        skb_out = nlmsg_new(slot_len, (2080 as u32));
        if (!(!(skb_out).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((123 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate new skb\0".as_ptr()) as *const u8), ((b"send_diag_netlink_data\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((-1i128) as i32);
        }
        nlh = nlmsg_put(skb_out, (0 as u32), (0 as u32), (27 as i32), ((slot_len) as i32), (0 as i32));
        if (!(!(nlh).is_null())) {
            kfree_skb(skb_out);
            return ((90 as i32)).wrapping_neg();
        }
        wnl = ((nlh) as *mut sAniNlMsg);
        (*(wnl)).radio = radio;
        slot = (((((nlmsg_data(((nlh) as *const nlmsghdr))) as *mut u8).wrapping_offset(((4u64)) as isize) as *mut core::ffi::c_void)) as *mut dbglog_slot);
        core::ptr::write_unaligned(((&raw mut (*(slot)).diag_type)) as *mut u32, cmd);
        core::ptr::write_unaligned(((&raw mut (*(slot)).timestamp)) as *mut u32, ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(slot)).length)) as *mut u32, len);
        core::ptr::write_unaligned(((&raw mut (*(slot)).dropped)) as *mut u32, ((get_version) as u32));
        memcpy((((((&raw mut (*(slot)).payload)) as *mut u8)) as *mut core::ffi::c_void), ((buffer) as *const core::ffi::c_void), ((len) as u64));
        memset(((((((&raw mut (*(slot)).payload)) as *mut u8)).wrapping_offset((len) as isize)) as *mut core::ffi::c_void), (0 as i32), (((((((1500 as i32)) as u32)).wrapping_sub(len))) as u64));
        res = nl_srv_bcast_fw_logs(skb_out);
        if ((((res) < ((0 as i32)))) && (((res) != (((3 as i32)).wrapping_neg())))) {
            {
                if ((((debug_fwlog).CurrentMask) & ((((16 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: nl_srv_bcast_fw_logs failed 0x%x\n\0".as_ptr()) as *const u8), ((b"send_diag_netlink_data\0".as_ptr()) as *const u8), ((b"send_diag_netlink_data\0".as_ptr()) as *const u8), res);
                }
            }
            return res;
        }
    }
    return res;
}

// source line 1799
unsafe extern "C" fn dbglog_process_netlink_data(mut wmi_handle: *mut wmi_unified, mut buffer: *const u8, mut len: u32, mut dropped: u32) -> i32 {
    let mut skb_out: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nlh: *mut nlmsghdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsghdr);
    let mut res: i32 = (0 as i32);
    let mut slot: *mut dbglog_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dbglog_slot);
    let mut slot_len: u64 = 0 as u64;
    let mut wnl: *mut sAniNlMsg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniNlMsg);
    let mut radio: i32 = 0 as i32;
    if ({ let mut __ret_warn_on: i32 = (((!((!(((len) > ((((1500 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qca_cld3_wcn7750_c4_dbglog_host_5();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((19 as i32)).wrapping_neg();
    }
    if ((nl_srv_is_initialized()) != ((0 as i32))) {
        return ((5 as i32)).wrapping_neg();
    }
    radio = cds_get_radio_index();
    if ((radio) == (((22 as i32)).wrapping_neg())) {
        return ((5 as i32)).wrapping_neg();
    }
    if (cds_is_multicast_logging()) != 0 {
        slot_len = (1520 as u64);
        skb_out = nlmsg_new(slot_len, (3264 as u32));
        if (!(!(skb_out).is_null())) {
            {
                if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate new skb\n\0".as_ptr()) as *const u8), ((b"dbglog_process_netlink_data\0".as_ptr()) as *const u8));
                }
            }
            return ((-1i128) as i32);
        }
        nlh = nlmsg_put(skb_out, (0 as u32), (0 as u32), (27 as i32), ((slot_len) as i32), (0 as i32));
        if (!(!(nlh).is_null())) {
            kfree_skb(skb_out);
            return ((90 as i32)).wrapping_neg();
        }
        wnl = ((nlh) as *mut sAniNlMsg);
        (*(wnl)).radio = radio;
        slot = (((((nlmsg_data(((nlh) as *const nlmsghdr))) as *mut u8).wrapping_offset(((4u64)) as isize) as *mut core::ffi::c_void)) as *mut dbglog_slot);
        core::ptr::write_unaligned(((&raw mut (*(slot)).diag_type)) as *mut u32, (((2 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(slot)).timestamp)) as *mut u32, ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(slot)).length)) as *mut u32, len);
        core::ptr::write_unaligned(((&raw mut (*(slot)).dropped)) as *mut u32, dropped);
        memcpy((((((&raw mut (*(slot)).payload)) as *mut u8)) as *mut core::ffi::c_void), ((buffer) as *const core::ffi::c_void), ((len) as u64));
        memset(((((((&raw mut (*(slot)).payload)) as *mut u8)).wrapping_offset((len) as isize)) as *mut core::ffi::c_void), (0 as i32), (((((((1500 as i32)) as u32)).wrapping_sub(len))) as u64));
        res = nl_srv_bcast_fw_logs(skb_out);
        if ((((res) < ((0 as i32)))) && (((res) != (((3 as i32)).wrapping_neg())))) {
            {
                if ((((debug_fwlog).CurrentMask) & ((((16 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: nl_srv_bcast_fw_logs failed 0x%x\n\0".as_ptr()) as *const u8), ((b"dbglog_process_netlink_data\0".as_ptr()) as *const u8), ((b"dbglog_process_netlink_data\0".as_ptr()) as *const u8), res);
                }
            }
            return res;
        }
    }
    return res;
}

// source line 1871
unsafe extern "C" fn diag_fw_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((scn) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_DIAG_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_DIAG_EVENTID_param_tlvs);
    let mut datap: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    let mut buffer: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if (!(!(wma).is_null())) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL Pointer assigned\n\0".as_ptr()) as *const u8), ((b"diag_fw_handler\0".as_ptr()) as *const u8));
            }
        }
        return ((-1i128) as i32);
    }
    if cds_is_pm_fw_debug_enable() {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"Received fw data of len: %d\n\0".as_ptr()) as *const u8), datalen);
    }
    if ((*(wma)).is_fw_assert) != 0 {
        datap = data;
        len = datalen;
        (*(wma)).is_fw_assert = (0 as u8);
    } else {
        param_buf = ((data) as *mut WMI_DIAG_EVENTID_param_tlvs);
        if (!(!(param_buf).is_null())) {
            {
                if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get NULL point message from FW\n\0".as_ptr()) as *const u8), ((b"diag_fw_handler\0".as_ptr()) as *const u8));
                }
            }
            return ((-1i128) as i32);
        }
        datap = (*(param_buf)).bufp;
        len = (*(param_buf)).num_bufp;
        if (!((get_version) != 0)) {
            if ((((len) as u64)) < ((8 as u64))) {
                {
                    if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: len is less than expected\n\0".as_ptr()) as *const u8), ((b"diag_fw_handler\0".as_ptr()) as *const u8));
                    }
                }
                return ((-1i128) as i32);
            }
            buffer = ((datap) as *mut u32);
            { let __old = buffer; let __nv = (__old).wrapping_offset(1); buffer = __nv; __old };
            if (((0 as u32)) == ((((((*(buffer))) & ((4278190080 as u32)))) >> (((24 as i32)) as u32)))) {
                if ((((len) as u64)) < ((12 as u64))) {
                    {
                        if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: len is less than expected\n\0".as_ptr()) as *const u8), ((b"diag_fw_handler\0".as_ptr()) as *const u8));
                        }
                    }
                    return ((-1i128) as i32);
                }
                { let __old = buffer; let __nv = (__old).wrapping_offset(1); buffer = __nv; __old };
                if (((0 as u32)) == ((((((*(buffer))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32)))) {
                    if ((((len) as u64)) < ((16 as u64))) {
                        {
                            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: len is less than expected\n\0".as_ptr()) as *const u8), ((b"diag_fw_handler\0".as_ptr()) as *const u8));
                            }
                        }
                        return ((-1i128) as i32);
                    }
                    { let __old = buffer; let __nv = (__old).wrapping_offset(1); buffer = __nv; __old };
                    get_version = (((*(buffer))) as i32);
                }
            }
        }
    }
    if ((dbglog_process_type) == ((((1 as i32)) as u32))) {
        if (!((gprint_limiter) != 0)) {
            {
                if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NOT Supported only supports net link socket\n\0".as_ptr()) as *const u8), ((b"diag_fw_handler\0".as_ptr()) as *const u8));
                }
            }
            gprint_limiter = (1 as i32);
        }
        return (0 as i32);
    }
    if ((dbglog_process_type) == ((((3 as i32)) as u32))) {
        return send_diag_netlink_data(((datap) as *const u8), len, (((4 as i32)) as u32));
    }
    if ((dbglog_process_type) == ((((2 as i32)) as u32))) {
        if (!((gprint_limiter) != 0)) {
            {
                if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NOT Supported only supports net link socket\n\0".as_ptr()) as *const u8), ((b"diag_fw_handler\0".as_ptr()) as *const u8));
                }
            }
            gprint_limiter = (1 as i32);
        }
        return (0 as i32);
    }
    if (!((gprint_limiter) != 0)) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NOT Supported only supports net link socket\n\0".as_ptr()) as *const u8), ((b"diag_fw_handler\0".as_ptr()) as *const u8));
            }
        }
        gprint_limiter = (1 as i32);
    }
    return (0 as i32);
}

// source line 1969
unsafe extern "C" fn fw_diag_data_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut param_buf: *mut WMI_DIAG_DATA_CONTAINER_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_DIAG_DATA_CONTAINER_EVENTID_param_tlvs);
    let mut datap: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut num_data: u32 = 0 as u32;
    param_buf = ((data) as *mut WMI_DIAG_DATA_CONTAINER_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Got NULL point message from FW\n\0".as_ptr()) as *const u8), ((b"fw_diag_data_event_handler\0".as_ptr()) as *const u8));
            }
        }
        return ((-1i128) as i32);
    }
    num_data = (*(param_buf)).num_bufp;
    datap = (*(param_buf)).bufp;
    return process_fw_diag_event_data(datap, num_data);
}

// source line 1990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_parse_debug_logs(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((scn) as *mut t_wma_handle);
    let mut count: u32 = 0 as u32;
    let mut buffer: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut timestamp: u32 = 0 as u32;
    let mut debugid: u32 = 0 as u32;
    let mut moduleid: u32 = 0 as u32;
    let mut vapid: u16 = 0 as u16;
    let mut numargs: u16 = 0 as u16;
    let mut length: u64 = 0 as u64;
    let mut dropped: u32 = 0 as u32;
    let mut param_buf: *mut WMI_DEBUG_MESG_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_DEBUG_MESG_EVENTID_param_tlvs);
    let mut datap: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL Pointer assigned\n\0".as_ptr()) as *const u8), ((b"dbglog_parse_debug_logs\0".as_ptr()) as *const u8));
            }
        }
        return ((-1i128) as i32);
    }
    if ((*(wma)).is_fw_assert) != 0 {
        datap = data;
        len = datalen;
        (*(wma)).is_fw_assert = (0 as u8);
    } else {
        param_buf = ((data) as *mut WMI_DEBUG_MESG_EVENTID_param_tlvs);
        if (!(!(param_buf).is_null())) {
            {
                if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get NULL point message from FW\n\0".as_ptr()) as *const u8), ((b"dbglog_parse_debug_logs\0".as_ptr()) as *const u8));
                }
            }
            return ((-1i128) as i32);
        }
        datap = (*(param_buf)).bufp;
        len = (*(param_buf)).num_bufp;
    }
    if ((((len) as u64)) < ((4u64))) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length\n\0".as_ptr()) as *const u8), ((b"dbglog_parse_debug_logs\0".as_ptr()) as *const u8));
            }
        }
        return ((-1i128) as i32);
    }
    dropped = (*(((datap) as *mut u32)));
    if ((dropped) > ((0 as u32))) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((8 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %d log buffers are dropped\n\0".as_ptr()) as *const u8), ((b"dbglog_parse_debug_logs\0".as_ptr()) as *const u8), dropped);
            }
        }
    }
    { let __old = datap; let __nv = __old.wrapping_offset(((4u64)) as isize); datap = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_sub((((4u64)) as u32)); len = __nv; __nv };
    count = (0 as u32);
    buffer = ((datap) as *mut u32);
    length = ((((len) >> (((2 as i32)) as u32))) as u64);
    if ((dbglog_process_type) == ((((1 as i32)) as u32))) {
        return dbglog_print_raw_data(buffer, ((length) as u32));
    }
    if ((dbglog_process_type) == ((((3 as i32)) as u32))) {
        return dbglog_process_netlink_data((((*(wma)).wmi_handle) as *mut wmi_unified), ((((buffer) as *mut u8)) as *const u8), len, dropped);
    }
    if ((dbglog_process_type) == ((((2 as i32)) as u32))) {
        return dbglog_debugfs_raw_data((((*(wma)).wmi_handle) as *mut wmi_unified), ((((buffer) as *mut u8)) as *const u8), len, dropped);
    }
    '__kf_loop_1: while ((((((count).wrapping_add((((2 as i32)) as u32)))) as u64)) < (length)) {
        timestamp = (((*(buffer).wrapping_offset((count) as isize))) & ((4294967295 as u32)));
        debugid = (((*(buffer).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize))) & ((((1023 as i32)) as u32)));
        moduleid = (((((*(buffer).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize))) & ((((261120 as i32)) as u32)))) >> (((10 as i32)) as u32));
        vapid = (((((((*(buffer).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize))) & ((((66846720 as i32)) as u32)))) >> (((18 as i32)) as u32))) as u16);
        numargs = (((((((*(buffer).wrapping_offset((((count).wrapping_add((((1 as i32)) as u32)))) as isize))) & ((4227858432 as u32)))) >> (((26 as i32)) as u32))) as u16);
        if ((((((((count).wrapping_add((((2 as i32)) as u32)))).wrapping_add(((numargs) as u32)))) as u64)) > (length)) {
            return (0 as i32);
        }
        if ((moduleid) >= ((((159 as i32)) as u32))) {
            return (0 as i32);
        }
        if (!(((*((((&raw mut (mod_print))) as *mut Option<unsafe extern "C" fn(u32, u16, u32, u32, u16, *mut u32) -> bool>)).wrapping_offset((moduleid) as isize))).is_some())) {
            dbglog_default_print_handler(moduleid, vapid, debugid, timestamp, numargs, ((buffer).wrapping_offset(((2 as i32)) as isize)).wrapping_offset((count) as isize));
        } else {
            if (!((((*((((&raw mut (mod_print))) as *mut Option<unsafe extern "C" fn(u32, u16, u32, u32, u16, *mut u32) -> bool>)).wrapping_offset((moduleid) as isize))).unwrap_unchecked())(moduleid, vapid, debugid, timestamp, numargs, ((buffer).wrapping_offset(((2 as i32)) as isize)).wrapping_offset((count) as isize)))) {
                dbglog_default_print_handler(moduleid, vapid, debugid, timestamp, numargs, ((buffer).wrapping_offset(((2 as i32)) as isize)).wrapping_offset((count) as isize));
            }
        }
        { let __old = count; let __nv = __old.wrapping_add(((((((numargs) as i32)).wrapping_add((2 as i32)))) as u32)); count = __nv; __nv };
    }
    return (0 as i32);
}

// source line 2109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_reg_modprint(mut mod_id: u32, mut printfn: Option<unsafe extern "C" fn(u32, u16, u32, u32, u16, *mut u32) -> bool>) {
    if (!(((*((((&raw mut (mod_print))) as *mut Option<unsafe extern "C" fn(u32, u16, u32, u32, u16, *mut u32) -> bool>)).wrapping_offset((mod_id) as isize))).is_some())) {
        (*((((&raw mut (mod_print))) as *mut Option<unsafe extern "C" fn(u32, u16, u32, u32, u16, *mut u32) -> bool>)).wrapping_offset((mod_id) as isize)) = printfn;
    } else {
        {
            if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: module print is already registered for this module %d\n\0".as_ptr()) as *const u8), ((b"dbglog_reg_modprint\0".as_ptr()) as *const u8), mod_id);
            }
        }
    }
}

// source line 2121
unsafe extern "C" fn dbglog_sm_print(mut timestamp: u32, mut vap_id: u16, mut numargs: u16, mut args: *mut u32, mut module_prefix: *const u8, mut states: *mut *const u8, mut num_states: u32, mut events: *mut *const u8, mut num_events: u32) {
    let mut r#type: u8 = 0 as u8;
    let mut arg1: u8 = 0 as u8;
    let mut arg2: u8 = 0 as u8;
    let mut arg3: u8 = 0 as u8;
    let mut extra: u32 = 0 as u32;
    let mut extra2: u32 = 0 as u32;
    let mut extra3: u32 = 0 as u32;
    if ((((numargs) as i32)) != ((4 as i32))) {
        return;
    }
    r#type = (((((((*(args).wrapping_offset(((0 as i32)) as isize))) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    arg1 = (((((((*(args).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    arg2 = (((((((*(args).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    arg3 = (((((*(args).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) as u8);
    extra = (*(args).wrapping_offset(((1 as i32)) as isize));
    extra2 = (*(args).wrapping_offset(((2 as i32)) as isize));
    extra3 = (*(args).wrapping_offset(((3 as i32)) as isize));
    match ((((r#type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            if ((((((arg1) as u32)) < (num_states))) && (((((arg2) as u32)) < (num_states)))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: %s => %s (%#x, %#x, %#x)\0".as_ptr()) as *const u8), module_prefix, (*(states).wrapping_offset((arg1) as isize)), (*(states).wrapping_offset((arg2) as isize)), extra, extra2, extra3);
            } else {
                dbglog_printf(timestamp, vap_id, ((b"%s: %u => %u (%#x, %#x, %#x)\0".as_ptr()) as *const u8), module_prefix, ((arg1) as i32), ((arg2) as i32), extra, extra2, extra3);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((((((arg1) as u32)) < (num_states))) && (((((arg2) as u32)) < (num_events)))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: %s < %s (%#x, %#x, %#x)\0".as_ptr()) as *const u8), module_prefix, (*(states).wrapping_offset((arg1) as isize)), (*(events).wrapping_offset((arg2) as isize)), extra, extra2, extra3);
            } else {
                dbglog_printf(timestamp, vap_id, ((b"%s: %u < %u (%#x, %#x, %#x)\0".as_ptr()) as *const u8), module_prefix, ((arg1) as i32), ((arg2) as i32), extra, extra2, extra3);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            match ((((arg1) as i32)) as i128) {
                0 => '__kf_sw_2: {
                    if ((((((arg2) as u32)) < (num_states))) && (((((arg3) as u32)) < (num_events)))) {
                        dbglog_printf(timestamp, vap_id, ((b"%s: unhandled event %s in state %s (%#x, %#x, %#x)\0".as_ptr()) as *const u8), module_prefix, (*(events).wrapping_offset((arg3) as isize)), (*(states).wrapping_offset((arg2) as isize)), extra, extra2, extra3);
                    } else {
                        dbglog_printf(timestamp, vap_id, ((b"%s: unhandled event %u in state %u (%#x, %#x, %#x)\0".as_ptr()) as *const u8), module_prefix, ((arg3) as i32), ((arg2) as i32), extra, extra2, extra3);
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
}

// source line 2196
unsafe extern "C" fn dbglog_sta_powersave_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    static mut states: [*const u8; 13] = unsafe { { let mut __init: [*const u8; 13] = core::mem::zeroed();
__init[0] = ((b"IDLE\0".as_ptr()) as *const u8);
__init[1] = ((b"ACTIVE\0".as_ptr()) as *const u8);
__init[2] = ((b"SLEEP_TXQ_FLUSH\0".as_ptr()) as *const u8);
__init[3] = ((b"SLEEP_TX_SENT\0".as_ptr()) as *const u8);
__init[4] = ((b"PAUSE\0".as_ptr()) as *const u8);
__init[5] = ((b"SLEEP_DOZE\0".as_ptr()) as *const u8);
__init[6] = ((b"SLEEP_AWAKE\0".as_ptr()) as *const u8);
__init[7] = ((b"ACTIVE_TXQ_FLUSH\0".as_ptr()) as *const u8);
__init[8] = ((b"ACTIVE_TX_SENT\0".as_ptr()) as *const u8);
__init[9] = ((b"PAUSE_TXQ_FLUSH\0".as_ptr()) as *const u8);
__init[10] = ((b"PAUSE_TX_SENT\0".as_ptr()) as *const u8);
__init[11] = ((b"IDLE_TXQ_FLUSH\0".as_ptr()) as *const u8);
__init[12] = ((b"IDLE_TX_SENT\0".as_ptr()) as *const u8);
__init } };
    static mut events: [*const u8; 19] = unsafe { { let mut __init: [*const u8; 19] = core::mem::zeroed();
__init[0] = ((b"START\0".as_ptr()) as *const u8);
__init[1] = ((b"STOP\0".as_ptr()) as *const u8);
__init[2] = ((b"PAUSE\0".as_ptr()) as *const u8);
__init[3] = ((b"UNPAUSE\0".as_ptr()) as *const u8);
__init[4] = ((b"TIM\0".as_ptr()) as *const u8);
__init[5] = ((b"DTIM\0".as_ptr()) as *const u8);
__init[6] = ((b"SEND_COMPLETE\0".as_ptr()) as *const u8);
__init[7] = ((b"PRE_SEND\0".as_ptr()) as *const u8);
__init[8] = ((b"RX\0".as_ptr()) as *const u8);
__init[9] = ((b"HWQ_EMPTY\0".as_ptr()) as *const u8);
__init[10] = ((b"PAUSE_TIMEOUT\0".as_ptr()) as *const u8);
__init[11] = ((b"TXRX_INACTIVITY_TIMEOUT\0".as_ptr()) as *const u8);
__init[12] = ((b"PSPOLL_TIMEOUT\0".as_ptr()) as *const u8);
__init[13] = ((b"UAPSD_TIMEOUT\0".as_ptr()) as *const u8);
__init[14] = ((b"DELAYED_SLEEP_TIMEOUT\0".as_ptr()) as *const u8);
__init[15] = ((b"SEND_N_COMPLETE\0".as_ptr()) as *const u8);
__init[16] = ((b"TIDQ_PAUSE_COMPLETE\0".as_ptr()) as *const u8);
__init[17] = ((b"SEND_PSPOLL\0".as_ptr()) as *const u8);
__init[18] = ((b"SEND_SPEC_PSPOLL\0".as_ptr()) as *const u8);
__init } };
    match ((dbg_id) as i128) {
        1000 => '__kf_sw_1: {
            dbglog_sm_print(timestamp, vap_id, numargs, args, ((b"STA PS\0".as_ptr()) as *const u8), (((((&raw mut (states))) as *const *const u8)) as *mut *const u8), (((13 as u64)) as u32), (((((&raw mut (events))) as *const *const u8)) as *mut *const u8), (((19 as u64)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"PM ARB request flags=%x, last_time=%x %s: %s\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), dbglog_get_module_str((*(args).wrapping_offset(((0 as i32)) as isize))), (if ((*(args).wrapping_offset(((3 as i32)) as isize))) != 0 { ((b"SLEEP\0".as_ptr()) as *mut u8) } else { ((b"WAKE\0".as_ptr()) as *mut u8) }));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((2 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"STA PS: %s %s\0".as_ptr()) as *const u8), (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((0 as u32))) { ((b"PAUSE_COMPLETE\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32))) { ((b"UNPAUSE_COMPLETE\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"SLEEP\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((3 as i32)) as u32))) { ((b"AWAKE\0".as_ptr()) as *mut u8) } else { ((b"UNKNOWN\0".as_ptr()) as *mut u8) }) }) }) }), (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((0 as u32))) { ((b"SUCCESS\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))) { ((b"TXQ_FLUSH_TIMEOUT\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"NO_ACK\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((3 as i32)) as u32))) { ((b"RX_LEAK_TIMEOUT\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((4 as i32)) as u32))) { ((b"PSPOLL_UAPSD_BUSY_TIMEOUT\0".as_ptr()) as *mut u8) } else { ((b"UNKNOWN\0".as_ptr()) as *mut u8) }) }) }) }) }));
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((5 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"STA PS poll: queue=%u comp=%u rsp=%u rsp_dur=%u fc=%x qos=%x %s\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (((((*(args).wrapping_offset(((4 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32))), (((((*(args).wrapping_offset(((4 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), (if (((((*(args).wrapping_offset(((4 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((0 as u32))) { ((b"SUCCESS\0".as_ptr()) as *mut u8) } else { (if (((((*(args).wrapping_offset(((4 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((((1 as i32)) as u32))) { ((b"NO_ACK\0".as_ptr()) as *mut u8) } else { (if (((((*(args).wrapping_offset(((4 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((((2 as i32)) as u32))) { ((b"DROPPED\0".as_ptr()) as *mut u8) } else { (if (((((*(args).wrapping_offset(((4 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((((3 as i32)) as u32))) { ((b"FILTERED\0".as_ptr()) as *mut u8) } else { (if (((((*(args).wrapping_offset(((4 as i32)) as isize))) & ((((255 as i32)) as u32)))) == ((((4 as i32)) as u32))) { ((b"RSP_TIMEOUT\0".as_ptr()) as *mut u8) } else { ((b"UNKNOWN\0".as_ptr()) as *mut u8) }) }) }) }) }));
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"STA PS COEX MODE %s\0".as_ptr()) as *const u8), (if ((*(args).wrapping_offset(((0 as i32)) as isize))) != 0 { ((b"ENABLED\0".as_ptr()) as *mut u8) } else { ((b"DISABLED\0".as_ptr()) as *mut u8) }));
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((3 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"STA PS-Poll %s flags=%x time=%u\0".as_ptr()) as *const u8), (if ((*(args).wrapping_offset(((0 as i32)) as isize))) != 0 { ((b"ALLOW\0".as_ptr()) as *mut u8) } else { ((b"DISALLOW\0".as_ptr()) as *mut u8) }), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((2 as i32))) {
                let mut params: [__anon_rec_485b6324de80; 16] = { let mut __init: [__anon_rec_485b6324de80; 16] = core::mem::zeroed();
__init[0].name = ((b"MAX_SLEEP_ATTEMPTS\0".as_ptr()) as *mut u8);
__init[0].is_time_param = (0 as i32);
__init[1].name = ((b"DELAYED_SLEEP\0".as_ptr()) as *mut u8);
__init[1].is_time_param = (1 as i32);
__init[2].name = ((b"TXRX_INACTIVITY\0".as_ptr()) as *mut u8);
__init[2].is_time_param = (1 as i32);
__init[3].name = ((b"MAX_TX_BEFORE_WAKE\0".as_ptr()) as *mut u8);
__init[3].is_time_param = (0 as i32);
__init[4].name = ((b"UAPSD_TIMEOUT\0".as_ptr()) as *mut u8);
__init[4].is_time_param = (1 as i32);
__init[5].name = ((b"UAPSD_CONFIG\0".as_ptr()) as *mut u8);
__init[5].is_time_param = (0 as i32);
__init[6].name = ((b"PSPOLL_RESPONSE_TIMEOUT\0".as_ptr()) as *mut u8);
__init[6].is_time_param = (1 as i32);
__init[7].name = ((b"MAX_PSPOLL_BEFORE_WAKE\0".as_ptr()) as *mut u8);
__init[7].is_time_param = (0 as i32);
__init[8].name = ((b"RX_WAKE_POLICY\0".as_ptr()) as *mut u8);
__init[8].is_time_param = (0 as i32);
__init[9].name = ((b"DELAYED_PAUSE_RX_LEAK\0".as_ptr()) as *mut u8);
__init[9].is_time_param = (1 as i32);
__init[10].name = ((b"TXRX_INACTIVITY_BLOCKED_RETRY\0".as_ptr()) as *mut u8);
__init[10].is_time_param = (1 as i32);
__init[11].name = ((b"SPEC_WAKE_INTERVAL\0".as_ptr()) as *mut u8);
__init[11].is_time_param = (1 as i32);
__init[12].name = ((b"MAX_SPEC_NODATA_PSPOLL\0".as_ptr()) as *mut u8);
__init[12].is_time_param = (0 as i32);
__init[13].name = ((b"ESTIMATED_PSPOLL_RESP_TIME\0".as_ptr()) as *mut u8);
__init[13].is_time_param = (1 as i32);
__init[14].name = ((b"QPOWER_MAX_PSPOLL_BEFORE_WAKE\0".as_ptr()) as *mut u8);
__init[14].is_time_param = (0 as i32);
__init[15].name = ((b"QPOWER_ENABLE\0".as_ptr()) as *mut u8);
__init[15].is_time_param = (0 as i32);
__init };
                let mut param: u32 = (*(args).wrapping_offset(((0 as i32)) as isize));
                let mut value: u32 = (*(args).wrapping_offset(((1 as i32)) as isize));
                if ((((param) as u64)) < ((16 as u64))) {
                    if (((*((((&raw mut (params))) as *mut __anon_rec_485b6324de80)).wrapping_offset((param) as isize))).is_time_param) != 0 {
                        dbglog_printf(timestamp, vap_id, ((b"STA PS SET_PARAM %s => %u (us)\0".as_ptr()) as *const u8), ((*((((&raw mut (params))) as *mut __anon_rec_485b6324de80)).wrapping_offset((param) as isize))).name, value);
                    } else {
                        dbglog_printf(timestamp, vap_id, ((b"STA PS SET_PARAM %s => %#x\0".as_ptr()) as *const u8), ((*((((&raw mut (params))) as *mut __anon_rec_485b6324de80)).wrapping_offset((param) as isize))).name, value);
                    }
                } else {
                    dbglog_printf(timestamp, vap_id, ((b"STA PS SET_PARAM %x => %#x\0".as_ptr()) as *const u8), param, value);
                }
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"SPEC Poll Timer Started: Beacon time Remaining:%d wakeup interval:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"SPEC Poll Timer Stopped\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 2395
unsafe extern "C" fn dbglog_ibss_powersave_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    static mut nw_states: [*const u8; 6] = unsafe { { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"WAIT_FOR_TBTT\0".as_ptr()) as *const u8);
__init[1] = ((b"ATIM_WINDOW_PRE_BCN\0".as_ptr()) as *const u8);
__init[2] = ((b"ATIM_WINDOW_POST_BCN\0".as_ptr()) as *const u8);
__init[3] = ((b"OUT_OF_ATIM_WINDOW\0".as_ptr()) as *const u8);
__init[4] = ((b"PAUSE_PENDING\0".as_ptr()) as *const u8);
__init[5] = ((b"PAUSED\0".as_ptr()) as *const u8);
__init } };
    static mut ps_states: [*const u8; 8] = unsafe { { let mut __init: [*const u8; 8] = core::mem::zeroed();
__init[0] = ((b"ACTIVE\0".as_ptr()) as *const u8);
__init[1] = ((b"SLEEP_TX_SEND\0".as_ptr()) as *const u8);
__init[2] = ((b"SLEEP_DOZE_PAUSE_PENDING\0".as_ptr()) as *const u8);
__init[3] = ((b"SLEEP_DOZE\0".as_ptr()) as *const u8);
__init[4] = ((b"SLEEP_AWAKE\0".as_ptr()) as *const u8);
__init[5] = ((b"ACTIVE_TX_SEND\0".as_ptr()) as *const u8);
__init[6] = ((b"PAUSE_TX_SEND\0".as_ptr()) as *const u8);
__init[7] = ((b"PAUSED\0".as_ptr()) as *const u8);
__init } };
    static mut peer_ps_states: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"ACTIVE\0".as_ptr()) as *const u8);
__init[1] = ((b"SLEEP_AWAKE\0".as_ptr()) as *const u8);
__init[2] = ((b"SLEEP_DOZE\0".as_ptr()) as *const u8);
__init[3] = ((b"PS_UNKNOWN\0".as_ptr()) as *const u8);
__init } };
    static mut events: [*const u8; 23] = unsafe { { let mut __init: [*const u8; 23] = core::mem::zeroed();
__init[0] = ((b"START\0".as_ptr()) as *const u8);
__init[1] = ((b"STOP\0".as_ptr()) as *const u8);
__init[2] = ((b"SWBA\0".as_ptr()) as *const u8);
__init[3] = ((b"TBTT\0".as_ptr()) as *const u8);
__init[4] = ((b"TX_BCN_CMP\0".as_ptr()) as *const u8);
__init[5] = ((b"SEND_COMPLETE\0".as_ptr()) as *const u8);
__init[6] = ((b"SEND_N_COMPLETE\0".as_ptr()) as *const u8);
__init[7] = ((b"PRE_SEND\0".as_ptr()) as *const u8);
__init[8] = ((b"RX\0".as_ptr()) as *const u8);
__init[9] = ((b"UC_INACTIVITY_TIMEOUT\0".as_ptr()) as *const u8);
__init[10] = ((b"BC_INACTIVITY_TIMEOUT\0".as_ptr()) as *const u8);
__init[11] = ((b"ATIM_WINDOW_BEGIN\0".as_ptr()) as *const u8);
__init[12] = ((b"ATIM_WINDOW_END\0".as_ptr()) as *const u8);
__init[13] = ((b"HWQ_EMPTY\0".as_ptr()) as *const u8);
__init[14] = ((b"UC_ATIM_RCVD\0".as_ptr()) as *const u8);
__init[15] = ((b"TRAFFIC_EXCHANGE_DONE\0".as_ptr()) as *const u8);
__init[16] = ((b"POWER_SAVE_STATE_CHANGE\0".as_ptr()) as *const u8);
__init[17] = ((b"NEW_PEER_JOIN\0".as_ptr()) as *const u8);
__init[18] = ((b"IBSS_VDEV_PAUSE_REQUEST\0".as_ptr()) as *const u8);
__init[19] = ((b"IBSS_VDEV_PAUSE_RESPONSE\0".as_ptr()) as *const u8);
__init[20] = ((b"IBSS_VDEV_PAUSE_TIMEOUT\0".as_ptr()) as *const u8);
__init[21] = ((b"IBSS_VDEV_UNPAUSE_REQUEST\0".as_ptr()) as *const u8);
__init[22] = ((b"PS_STATE_CHANGE\0".as_ptr()) as *const u8);
__init } };
    let mut sub_module: u32 = 0 as u32;
    match ((dbg_id) as i128) {
        1000 => '__kf_sw_1: {
            sub_module = (((((*(args).wrapping_offset(((1 as i32)) as isize))) >> (((30 as i32)) as u32))) & ((((3 as i32)) as u32)));
            match ((sub_module) as i128) {
                0 => '__kf_sw_2: {
                    dbglog_sm_print(timestamp, vap_id, numargs, args, ((b"IBSS PS NW\0".as_ptr()) as *const u8), (((((&raw mut (nw_states))) as *const *const u8)) as *mut *const u8), (((6 as u64)) as u32), (((((&raw mut (events))) as *const *const u8)) as *mut *const u8), (((23 as u64)) as u32));
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    dbglog_sm_print(timestamp, vap_id, numargs, args, ((b"IBSS PS Self\0".as_ptr()) as *const u8), (((((&raw mut (ps_states))) as *const *const u8)) as *mut *const u8), (((8 as u64)) as u32), (((((&raw mut (events))) as *const *const u8)) as *mut *const u8), (((23 as u64)) as u32));
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    dbglog_sm_print(timestamp, vap_id, numargs, args, ((b"IBSS PS Peer\0".as_ptr()) as *const u8), (((((&raw mut (peer_ps_states))) as *const *const u8)) as *mut *const u8), (((4 as u64)) as u32), (((((&raw mut (events))) as *const *const u8)) as *mut *const u8), (((23 as u64)) as u32));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((2 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: peer alloc failed for peer ID:%u\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            } else {
                if ((((numargs) as i32)) == ((1 as i32))) {
                    dbglog_printf(timestamp, vap_id, ((b"IBSS PS: create peer ID=%u\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: delete peer ID=%u num_peers:%d num_sleeping_peers:%d ps_enabled_for_this_peer:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: vdev alloc failed\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            } else {
                if ((((numargs) as i32)) == ((0 as i32))) {
                    dbglog_printf(timestamp, vap_id, ((b"IBSS PS: vdev created\0".as_ptr()) as *const u8));
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"IBSS PS: vdev deleted\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((5 as i32)) as u32))) {
                    dbglog_printf(timestamp, vap_id, ((b"IBSS PS: vdev event for peer add\0".as_ptr()) as *const u8));
                } else {
                    if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((7 as i32)) as u32))) {
                        dbglog_printf(timestamp, vap_id, ((b"IBSS PS: vdev event for peer delete\0".as_ptr()) as *const u8));
                    } else {
                        dbglog_printf(timestamp, vap_id, ((b"IBSS PS: vdev event %u\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
                    }
                }
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((65535 as i32)) as u32))) {
                    dbglog_printf(timestamp, vap_id, ((b"IBSS PS: pre_send for peer:%u peer_type:%u sm_event_mask:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
                } else {
                    if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((131072 as i32)) as u32))) {
                        dbglog_printf(timestamp, vap_id, ((b"IBSS PS: send_complete for peer:%u peer_type:%u sm_event_mask:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
                    } else {
                        if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((16 as i32)) as u32))) {
                            dbglog_printf(timestamp, vap_id, ((b"IBSS PS: send_n_complete for peer:%u peer_type:%u sm_event_mask:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
                        } else {
                            if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((64 as i32)) as u32))) {
                                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: rx event for peer:%u peer_type:%u sm_event_mask:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
                            } else {
                                if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((4 as i32)) as u32))) {
                                    dbglog_printf(timestamp, vap_id, ((b"IBSS PS: hw_q_empty for peer:%u peer_type:%u sm_event_mask:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
                                }
                            }
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: Deliver CAB n_mpdu:%d send_flags:%0x tid_cur:%d q_depth_for_other_tid:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: Deliver UC data peer:%d tid:%d n_mpdu:%d send_flags:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: Deliver UC data error peer:%d tid:%d allowed_tidmask:%0x, pending_tidmap:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((2 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: UC timer restart peer:%d timer_val:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: MC timer restart timer_val:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((3 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: null tx completion peer:%d tx_completion_status:%d flags:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: ATIM timer start tsf:%0x %0x tbtt:%0x %0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((2 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: Send ATIM to peer:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)));
            } else {
                if ((((numargs) as i32)) == ((1 as i32))) {
                    dbglog_printf(timestamp, vap_id, ((b"IBSS PS: no peers to send UC ATIM\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)));
                }
            }
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((2 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: MC Data, num_of_peers:%d bc_atim_sent:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((2 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: UC timeout for peer:%d send_null:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"IBSS PS: allow power collapse\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((0 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: power collapse not allowed by INI\0".as_ptr()) as *const u8));
            } else {
                if ((((numargs) as i32)) == ((1 as i32))) {
                    dbglog_printf(timestamp, vap_id, ((b"IBSS PS: power collapse not allowed since peer id:%d is not PS capable\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
                } else {
                    if ((((numargs) as i32)) == ((2 as i32))) {
                        dbglog_printf(timestamp, vap_id, ((b"IBSS PS: power collapse not allowed - no peers in NW\0".as_ptr()) as *const u8));
                    } else {
                        if ((((numargs) as i32)) == ((3 as i32))) {
                            if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32))) {
                                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: power collapse not allowed, non-zero qdepth %d %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
                            } else {
                                if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((3 as i32)) as u32))) {
                                    dbglog_printf(timestamp, vap_id, ((b"IBSS PS: power collapse not allowed by peer:%d peer_flags:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
                                }
                            }
                        } else {
                            if ((((numargs) as i32)) == ((5 as i32))) {
                                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: power collapse not allowed by state m/c nw_cur_state:%d nw_next_state:%d ps_cur_state:%d flags:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
                            }
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((2 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: Set Param ID:%0x Value:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: Pausing host, vdev_map:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: Unpausing host, vdev_map:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: LWM, vdev_map:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: HWM, vdev_map:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((3 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: Kickout peer id:%d atim_fail_cnt:%d status:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((3 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"IBSS PS: Set Peer Id:%d Param ID:%0x Value:%0x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((57005 as i32)) as u32))) {
                    dbglog_printf(timestamp, vap_id, ((b"IBSS PS: ATIM window length mismatch, our's:%d, peer id:%d, peer's:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
                } else {
                    if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((48879 as i32)) as u32))) {
                        dbglog_printf(timestamp, vap_id, ((b"IBSS PS: Peer ATIM window length changed, peer id:%d, peer recorded atim window:%d new atim window:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
                    }
                }
            }
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((2 as i32))) {
                if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))) {
                    dbglog_printf(timestamp, vap_id, ((b"IBSS PS: Voting for low power chainmask from :%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
                } else {
                    dbglog_printf(timestamp, vap_id, ((b"IBSS PS: Voting for high power chainmask from :%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 2759
unsafe extern "C" fn dbglog_ratectrl_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    match ((dbg_id) as i128) {
        1 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"RATE: ChainMask %d, phymode %d, ni_flags 0x%08x, vht_mcs_set 0x%04x, ht_mcs_set 0x%04x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"RATE: NEW NSS %d\n\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"RATE: Chainmask ERR %d %d %d\n\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"RATE: WARN1: rate %d flags 0x%08x\n\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ratectrl_dbgid_wal_rcquery [rix1 %d rix2 %d rix3 %d proberix %d ppduflag 0x%x] \0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ratectrl_dbgid_wal_rcupdate [numelems %d ppduflag 0x%x] \0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            {
                match (((*(args).wrapping_offset(((0 as i32)) as isize))) as i128) {
                    255 => '__kf_sw_2: {
                        dbglog_printf(timestamp, vap_id, ((b"GtxInitPwrCfg [bw[last %d|cur %d] rtcode 0x%x tpc %d tpc_init_pwr_cfg %d] \0".as_ptr()) as *const u8), (((*(args).wrapping_offset(((1 as i32)) as isize))) >> (((8 as i32)) as u32)), (((*(args).wrapping_offset(((1 as i32)) as isize))) & ((((255 as i32)) as u32))), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
                        break '__kf_sw_2;
                    },
                    254 => '__kf_sw_2: {
                        dbglog_printf(timestamp, vap_id, ((b"gtx_cfg_addr [RTMask0@0x%x PERThreshold@0x%x gtxTPCMin@0x%x userGtxMask@0x%x] \0".as_ptr()) as *const u8), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        dbglog_printf(timestamp, vap_id, ((b"gtx_update [act %d bw %d rix 0x%x tpc %d per %d lastrssi %d] \0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)), (*(args).wrapping_offset(((5 as i32)) as isize)));
                    },
                }
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ((1 as i32)) != 0;
}

// source line 2822
unsafe extern "C" fn dbglog_ani_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    match ((dbg_id) as i128) {
        12 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI Enable:  %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI POLLING: AccumListenTime %d ListenTime %d ofdmphyerr %d cckphyerr %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI Restart\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI CURRENT LEVEL ofdm level %d cck level %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI UPDATE ofdm level %d firstep %d firstep_low %d cycpwr_thr %d self_corr_low %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI  UPDATE cck level %d firstep %d firstep_low %d mrc_cck %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI CONTROL ofdmlevel %d ccklevel %d\n\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI ofdm_control firstep %d cycpwr %d\n\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI cck_control mrc_cck %d barker_threshold %d\n\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI resetting resetflag %d resetCause %8x channel index %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI self_corr_low %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI firstep %d firstep_low %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI mrc_cck %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI cypwr_thresh %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI Configure poll period to %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI Configure listen period to %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI Configure ofdm level to %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI Configure cck level to %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"ANI arg1 %d arg2 %d arg3 %d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            break '__kf_sw_1;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 2917
unsafe extern "C" fn dbglog_ap_powersave_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    match ((dbg_id) as i128) {
        1 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((2 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: TIM update AID=%u %s\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (if ((*(args).wrapping_offset(((1 as i32)) as isize))) != 0 { ((b"set\0".as_ptr()) as *mut u8) } else { ((b"clear\0".as_ptr()) as *mut u8) }));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((2 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: AID=%u power save %s\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (if ((*(args).wrapping_offset(((1 as i32)) as isize))) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((3 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: AID=%u pspoll response tid=%u flags=%x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: create peer AID=%u\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: delete peer AID=%u\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"AP PS: vdev create\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"AP PS: vdev delete\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((3 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: AID=%u advertised=%#x buffered=%#x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: AID=%u select next response %s%s%s\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (if ((*(args).wrapping_offset(((1 as i32)) as isize))) != 0 { ((b"(usp active) \0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if ((*(args).wrapping_offset(((2 as i32)) as isize))) != 0 { ((b"(pending usp) \0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if ((*(args).wrapping_offset(((3 as i32)) as isize))) != 0 { ((b"(pending poll response)\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
            }
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((3 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: AID=%u START SP tsf=%#x (%u)\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((3 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: AID=%u EOSP eosp_tsf=%#x trigger_tsf=%#x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: AID=%u TRIGGER tsf=%#x %s%s\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (if ((*(args).wrapping_offset(((2 as i32)) as isize))) != 0 { ((b"(usp active) \0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if ((*(args).wrapping_offset(((3 as i32)) as isize))) != 0 { ((b"(send_n in progress)\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
            }
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: AID=%u DUP TRIGGER tsf=%#x seq=%u ac=%u\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((5 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: AID=%u UAPSD response tid=%u, n_mpdu=%u flags=%#x max_sp=%u current_sp=%u\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (((((*(args).wrapping_offset(((4 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32))), (((*(args).wrapping_offset(((4 as i32)) as isize))) & ((((65535 as i32)) as u32))));
            }
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((5 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: AID=%u SEND_COMPLETE fc=%#x qos=%#x %s%s\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (if ((*(args).wrapping_offset(((3 as i32)) as isize))) != 0 { ((b"(usp active) \0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if ((*(args).wrapping_offset(((4 as i32)) as isize))) != 0 { ((b"(pending poll response)\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
            }
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((3 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: AID=%u SEND_N_COMPLETE %s%s\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (if ((*(args).wrapping_offset(((1 as i32)) as isize))) != 0 { ((b"(usp active) \0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if ((*(args).wrapping_offset(((2 as i32)) as isize))) != 0 { ((b"(pending poll response)\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
            }
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: AID=%u detected out-of-sync now=%u tx_waiting=%u txq_depth=%u\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"AP PS: CAB %s n_mpdus=%u, flags=%x, extra=%u\0".as_ptr()) as *const u8), (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((17 as i32)) as u32))) { ((b"MGMT\0".as_ptr()) as *mut u8) } else { ((b"DATA\0".as_ptr()) as *mut u8) }), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 3060
unsafe extern "C" fn dbglog_wal_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    static mut states: [*const u8; 6] = unsafe { { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"ACTIVE\0".as_ptr()) as *const u8);
__init[1] = ((b"WAIT\0".as_ptr()) as *const u8);
__init[2] = ((b"WAIT_FILTER\0".as_ptr()) as *const u8);
__init[3] = ((b"PAUSE\0".as_ptr()) as *const u8);
__init[4] = ((b"PAUSE_SEND_N\0".as_ptr()) as *const u8);
__init[5] = ((b"BLOCK\0".as_ptr()) as *const u8);
__init } };
    static mut events: [*const u8; 8] = unsafe { { let mut __init: [*const u8; 8] = core::mem::zeroed();
__init[0] = ((b"PAUSE\0".as_ptr()) as *const u8);
__init[1] = ((b"PAUSE_FILTER\0".as_ptr()) as *const u8);
__init[2] = ((b"UNPAUSE\0".as_ptr()) as *const u8);
__init[3] = ((b"BLOCK\0".as_ptr()) as *const u8);
__init[4] = ((b"BLOCK_FILTER\0".as_ptr()) as *const u8);
__init[5] = ((b"UNBLOCK\0".as_ptr()) as *const u8);
__init[6] = ((b"HWQ_EMPTY\0".as_ptr()) as *const u8);
__init[7] = ((b"ALLOW_N\0".as_ptr()) as *const u8);
__init } };
    match ((dbg_id) as i128) {
        1000 => '__kf_sw_1: {
            dbglog_sm_print(timestamp, vap_id, numargs, args, ((b"TID PAUSE\0".as_ptr()) as *const u8), (((((&raw mut (states))) as *const *const u8)) as *mut *const u8), (((6 as u64)) as u32), (((((&raw mut (events))) as *const *const u8)) as *mut *const u8), (((8 as u64)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((3 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"WAL %s => %s, req_count=%u\0".as_ptr()) as *const u8), (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32))) { ((b"NETWORK SLEEP\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"AWAKE\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((3 as i32)) as u32))) { ((b"SYSTEM SLEEP\0".as_ptr()) as *mut u8) } else { ((b"UNKNOWN\0".as_ptr()) as *mut u8) }) }) }), (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))) { ((b"NETWORK SLEEP\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"AWAKE\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((3 as i32)) as u32))) { ((b"SYSTEM SLEEP\0".as_ptr()) as *mut u8) } else { ((b"UNKNOWN\0".as_ptr()) as *mut u8) }) }) }), (*(args).wrapping_offset(((2 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"WAL channel change (force reset) freq=%u, flags=%u mode=%u rx_ok=%u tx_ok=%u\0".as_ptr()) as *const u8), (((*(args).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32))), (((((*(args).wrapping_offset(((0 as i32)) as isize))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((2 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"WAL channel change freq=%u, mode=%u flags=%u rx_ok=1 tx_ok=1\0".as_ptr()) as *const u8), (((*(args).wrapping_offset(((0 as i32)) as isize))) & ((((65535 as i32)) as u32))), (((((*(args).wrapping_offset(((0 as i32)) as isize))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"WAL %s vdev started\0".as_ptr()) as *const u8), (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((0 as u32))) { ((b"AP\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32))) { ((b"STA\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"IBSS\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"MONITOR\0".as_ptr()) as *mut u8) } else { ((b"UNKNOWN\0".as_ptr()) as *mut u8) }) }) }) }));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL %s vdev stopped\0".as_ptr()) as *const u8), (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((0 as u32))) { ((b"AP\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32))) { ((b"STA\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"IBSS\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"MONITOR\0".as_ptr()) as *mut u8) } else { ((b"UNKNOWN\0".as_ptr()) as *mut u8) }) }) }) }));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL %s vdev up, count=%u\0".as_ptr()) as *const u8), (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((0 as u32))) { ((b"AP\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32))) { ((b"STA\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"IBSS\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"MONITOR\0".as_ptr()) as *mut u8) } else { ((b"UNKNOWN\0".as_ptr()) as *mut u8) }) }) }) }), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL %s vdev down, count=%u\0".as_ptr()) as *const u8), (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((0 as u32))) { ((b"AP\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32))) { ((b"STA\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"IBSS\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"MONITOR\0".as_ptr()) as *mut u8) } else { ((b"UNKNOWN\0".as_ptr()) as *mut u8) }) }) }) }), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        49 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL Tx Mgmt frame desc_id=0x%x, seq=0x%x, type=0x%x, len=0x%x islocal=0x%x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (((((*(args).wrapping_offset(((3 as i32)) as isize))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32)), (((*(args).wrapping_offset(((3 as i32)) as isize))) & ((((65535 as i32)) as u32))));
            break '__kf_sw_1;
        },
        52 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL Tx Mgmt frame completion desc_id=0x%x, status=0x%x, islocal=0x%x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            break '__kf_sw_1;
        },
        50 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL Tx Data frame msdu_id=0x%x, seq=0x%x, type=0x%x, len=0x%x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            break '__kf_sw_1;
        },
        53 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL Tx Data frame completion desc_id=0x%x, status=0x%x, seq=0x%x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            break '__kf_sw_1;
        },
        54 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL PCU cycle counter value at reset:%x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        51 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL Tx enqueue discard msdu_id=0x%x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        60 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL_DBGID_SET_HW_CHAINMASK pdev=%d, txchain=0x%x, rxchain=0x%x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            break '__kf_sw_1;
        },
        61 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL_DBGID_SET_HW_CHAINMASK_TXRX_STOP_FAIL rxstop=%d, txstop=%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        62 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL_DBGID_GET_HW_CHAINMASK txchain=0x%x, rxchain=0x%x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        63 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL_DBGID_SMPS_DISABLE\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL_DBGID_SMPS_ENABLE_HW_CNTRL low_pwr_mask=0x%x, high_pwr_mask=0x%x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        65 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"WAL_DBGID_SMPS_SWSEL_CHAINMASK low_pwr=0x%x, chain_mask=0x%x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 3215
unsafe extern "C" fn dbglog_scan_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    static mut states: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"IDLE\0".as_ptr()) as *const u8);
__init[1] = ((b"BSSCHAN\0".as_ptr()) as *const u8);
__init[2] = ((b"WAIT_FOREIGN_CHAN\0".as_ptr()) as *const u8);
__init[3] = ((b"FOREIGN_CHANNEL\0".as_ptr()) as *const u8);
__init[4] = ((b"TERMINATING\0".as_ptr()) as *const u8);
__init } };
    static mut events: [*const u8; 8] = unsafe { { let mut __init: [*const u8; 8] = core::mem::zeroed();
__init[0] = ((b"REQ\0".as_ptr()) as *const u8);
__init[1] = ((b"STOP\0".as_ptr()) as *const u8);
__init[2] = ((b"BSSCHAN\0".as_ptr()) as *const u8);
__init[3] = ((b"FOREIGN_CHAN\0".as_ptr()) as *const u8);
__init[4] = ((b"CHECK_ACTIVITY\0".as_ptr()) as *const u8);
__init[5] = ((b"REST_TIME_EXPIRE\0".as_ptr()) as *const u8);
__init[6] = ((b"DWELL_TIME_EXPIRE\0".as_ptr()) as *const u8);
__init[7] = ((b"PROBE_TIME_EXPIRE\0".as_ptr()) as *const u8);
__init } };
    match ((dbg_id) as i128) {
        1000 => '__kf_sw_1: {
            dbglog_sm_print(timestamp, vap_id, numargs, args, ((b"SCAN\0".as_ptr()) as *const u8), (((((&raw mut (states))) as *const *const u8)) as *mut *const u8), (((5 as u64)) as u32), (((((&raw mut (events))) as *const *const u8)) as *mut *const u8), (((8 as u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 3253
unsafe extern "C" fn dbglog_coex_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    let mut i: u8 = 0 as u8;
    let mut dbg_id_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    static mut wlan_rx_xput_status: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"WLAN_XPUT_NORMAL\0".as_ptr()) as *const u8);
__init[1] = ((b"WLAN_XPUT_UNDER_THRESH\0".as_ptr()) as *const u8);
__init[2] = ((b"WLAN_XPUT_CRITICAL\0".as_ptr()) as *const u8);
__init[3] = ((b"WLAN_XPUT_RECOVERY_TIMEOUT\0".as_ptr()) as *const u8);
__init } };
    static mut coex_sched_req: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"SCHED_REQ_NEXT\0".as_ptr()) as *const u8);
__init[1] = ((b"SCHED_REQ_BT\0".as_ptr()) as *const u8);
__init[2] = ((b"SCHED_REQ_WLAN\0".as_ptr()) as *const u8);
__init[3] = ((b"SCHED_REQ_POSTPAUSE\0".as_ptr()) as *const u8);
__init[4] = ((b"SCHED_REQ_UNPAUSE\0".as_ptr()) as *const u8);
__init } };
    static mut coex_sched_type: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"SCHED_NONE\0".as_ptr()) as *const u8);
__init[1] = ((b"SCHED_WLAN\0".as_ptr()) as *const u8);
__init[2] = ((b"SCHED_BT\0".as_ptr()) as *const u8);
__init[3] = ((b"SCHED_WLAN_PAUSE\0".as_ptr()) as *const u8);
__init[4] = ((b"SCHED_WLAN_POSTPAUSE\0".as_ptr()) as *const u8);
__init[5] = ((b"SCHED_WLAN_UNPAUSE\0".as_ptr()) as *const u8);
__init[6] = ((b"COEX_SCHED_MWS\0".as_ptr()) as *const u8);
__init } };
    static mut coex_trf_mgmt_type: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"TRF_MGMT_FREERUN\0".as_ptr()) as *const u8);
__init[1] = ((b"TRF_MGMT_SHAPE_PM\0".as_ptr()) as *const u8);
__init[2] = ((b"TRF_MGMT_SHAPE_PSP\0".as_ptr()) as *const u8);
__init[3] = ((b"TRF_MGMT_SHAPE_S_CTS\0".as_ptr()) as *const u8);
__init[4] = ((b"TRF_MGMT_SHAPE_OCS\0".as_ptr()) as *const u8);
__init[5] = ((b"TRF_MGMT_SHAPE_FIXED_TIME\0".as_ptr()) as *const u8);
__init[6] = ((b"TRF_MGMT_SHAPE_NOA\0".as_ptr()) as *const u8);
__init[7] = ((b"TRF_MGMT_SHAPE_OCS_CRITICAL\0".as_ptr()) as *const u8);
__init[8] = ((b"TRF_MGMT_NONE\0".as_ptr()) as *const u8);
__init } };
    static mut coex_system_status: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"ALL_OFF\0".as_ptr()) as *const u8);
__init[1] = ((b"BTCOEX_NOT_REQD\0".as_ptr()) as *const u8);
__init[2] = ((b"WLAN_IS_IDLE\0".as_ptr()) as *const u8);
__init[3] = ((b"EXECUTE_SCHEME\0".as_ptr()) as *const u8);
__init[4] = ((b"BT_FULL_CONCURRENCY\0".as_ptr()) as *const u8);
__init[5] = ((b"WLAN_SLEEPING\0".as_ptr()) as *const u8);
__init[6] = ((b"WLAN_IS_PAUSED\0".as_ptr()) as *const u8);
__init[7] = ((b"WAIT_FOR_NEXT_ACTION\0".as_ptr()) as *const u8);
__init[8] = ((b"SOC_WAKE\0".as_ptr()) as *const u8);
__init } };
    static mut wlan_rssi_type: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"LOW_RSSI\0".as_ptr()) as *const u8);
__init[1] = ((b"MID_RSSI\0".as_ptr()) as *const u8);
__init[2] = ((b"HI_RSSI\0".as_ptr()) as *const u8);
__init[3] = ((b"INVALID_RSSI\0".as_ptr()) as *const u8);
__init } };
    static mut coex_bt_scheme: [*const u8; 6] = unsafe { { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"IDLE_CTRL\0".as_ptr()) as *const u8);
__init[1] = ((b"ACTIVE_ASYNC_CTRL\0".as_ptr()) as *const u8);
__init[2] = ((b"PASSIVE_SYNC_CTRL\0".as_ptr()) as *const u8);
__init[3] = ((b"ACTIVE_SYNC_CTRL\0".as_ptr()) as *const u8);
__init[4] = ((b"DEFAULT_CTRL\0".as_ptr()) as *const u8);
__init[5] = ((b"CONCURRENCY_CTRL\0".as_ptr()) as *const u8);
__init } };
    static mut wal_peer_rx_rate_stats_event_sent: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"PR_RX_EVT_SENT_NONE\0".as_ptr()) as *const u8);
__init[1] = ((b"PR_RX_EVT_SENT_LOWER\0".as_ptr()) as *const u8);
__init[2] = ((b"PR_RX_EVT_SENT_UPPER\0".as_ptr()) as *const u8);
__init } };
    static mut wlan_psp_stimulus: [*const u8; 23] = unsafe { { let mut __init: [*const u8; 23] = core::mem::zeroed();
__init[0] = ((b"ENTRY\0".as_ptr()) as *const u8);
__init[1] = ((b"EXIT\0".as_ptr()) as *const u8);
__init[2] = ((b"PS_READY\0".as_ptr()) as *const u8);
__init[3] = ((b"PS_NOT_READY\0".as_ptr()) as *const u8);
__init[4] = ((b"RX_MORE_DATA_RCVD\0".as_ptr()) as *const u8);
__init[5] = ((b"RX_NO_MORE_DATA_RCVD\0".as_ptr()) as *const u8);
__init[6] = ((b"TX_DATA_COMPLT\0".as_ptr()) as *const u8);
__init[7] = ((b"TX_COMPLT\0".as_ptr()) as *const u8);
__init[8] = ((b"TIM_SET\0".as_ptr()) as *const u8);
__init[9] = ((b"REQ\0".as_ptr()) as *const u8);
__init[10] = ((b"DONE_SUCCESS\0".as_ptr()) as *const u8);
__init[11] = ((b"DONE_NO_PS_POLL_ACK\0".as_ptr()) as *const u8);
__init[12] = ((b"DONE_RESPONSE_TMO\0".as_ptr()) as *const u8);
__init[13] = ((b"DONE_DROPPED\0".as_ptr()) as *const u8);
__init[14] = ((b"DONE_FILTERED\0".as_ptr()) as *const u8);
__init[15] = ((b"WLAN_START\0".as_ptr()) as *const u8);
__init[16] = ((b"NONWLAN_START\0".as_ptr()) as *const u8);
__init[17] = ((b"NONWLAN_INTVL_UPDATE\0".as_ptr()) as *const u8);
__init[18] = ((b"NULL_TX\0".as_ptr()) as *const u8);
__init[19] = ((b"NULL_TX_COMPLT\0".as_ptr()) as *const u8);
__init[20] = ((b"BMISS_FIRST\0".as_ptr()) as *const u8);
__init[21] = ((b"NULL_TX_FAIL\0".as_ptr()) as *const u8);
__init[22] = ((b"RX_NO_MORE_DATA_DATAFRM\0".as_ptr()) as *const u8);
__init } };
    static mut coex_pspoll_state: [*const u8; 6] = unsafe { { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"STATE_DISABLED\0".as_ptr()) as *const u8);
__init[1] = ((b"STATE_NOT_READY\0".as_ptr()) as *const u8);
__init[2] = ((b"STATE_ENABLED\0".as_ptr()) as *const u8);
__init[3] = ((b"STATE_READY\0".as_ptr()) as *const u8);
__init[4] = ((b"STATE_TX_STATUS\0".as_ptr()) as *const u8);
__init[5] = ((b"STATE_RX_STATUS\0".as_ptr()) as *const u8);
__init } };
    static mut coex_scheduler_interval: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"COEX_SCHED_NONWLAN_INT\0".as_ptr()) as *const u8);
__init[1] = ((b"COEX_SCHED_WLAN_INT\0".as_ptr()) as *const u8);
__init } };
    static mut wlan_weight: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"BT_COEX_BASE\0".as_ptr()) as *const u8);
__init[1] = ((b"BT_COEX_LOW\0".as_ptr()) as *const u8);
__init[2] = ((b"BT_COEX_MID\0".as_ptr()) as *const u8);
__init[3] = ((b"BT_COEX_MID_NONSYNC\0".as_ptr()) as *const u8);
__init[4] = ((b"BT_COEX_HI_NONVOICE\0".as_ptr()) as *const u8);
__init[5] = ((b"BT_COEX_HI\0".as_ptr()) as *const u8);
__init[6] = ((b"BT_COEX_CRITICAL\0".as_ptr()) as *const u8);
__init } };
    static mut wlan_power_state: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"SLEEP\0".as_ptr()) as *const u8);
__init[1] = ((b"AWAKE\0".as_ptr()) as *const u8);
__init[2] = ((b"FULL_SLEEP\0".as_ptr()) as *const u8);
__init } };
    static mut coex_psp_error_type: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"DISABLED_STATE\0".as_ptr()) as *const u8);
__init[1] = ((b"VDEV_NULL\0".as_ptr()) as *const u8);
__init[2] = ((b"COEX_PSP_ENTRY\0".as_ptr()) as *const u8);
__init[3] = ((b"ZERO_INTERVAL\0".as_ptr()) as *const u8);
__init[4] = ((b"COEX_PSP_EXIT\0".as_ptr()) as *const u8);
__init[5] = ((b"READY_DISABLED\0".as_ptr()) as *const u8);
__init[6] = ((b"READY_NOT_DISABLED\0".as_ptr()) as *const u8);
__init[7] = ((b"POLL_PKT_DROPPED\0".as_ptr()) as *const u8);
__init[8] = ((b"SET_TIMER_PARAM\0".as_ptr()) as *const u8);
__init } };
    static mut wlan_phymode: [*const u8; 15] = unsafe { { let mut __init: [*const u8; 15] = core::mem::zeroed();
__init[0] = ((b"A\0".as_ptr()) as *const u8);
__init[1] = ((b"G\0".as_ptr()) as *const u8);
__init[2] = ((b"B\0".as_ptr()) as *const u8);
__init[3] = ((b"G_ONLY\0".as_ptr()) as *const u8);
__init[4] = ((b"NA_HT20\0".as_ptr()) as *const u8);
__init[5] = ((b"NG_HT20\0".as_ptr()) as *const u8);
__init[6] = ((b"NA_HT40\0".as_ptr()) as *const u8);
__init[7] = ((b"NG_HT40\0".as_ptr()) as *const u8);
__init[8] = ((b"AC_VHT20\0".as_ptr()) as *const u8);
__init[9] = ((b"AC_VHT40\0".as_ptr()) as *const u8);
__init[10] = ((b"AC_VHT80\0".as_ptr()) as *const u8);
__init[11] = ((b"AC_VHT20_2G\0".as_ptr()) as *const u8);
__init[12] = ((b"AC_VHT40_2G\0".as_ptr()) as *const u8);
__init[13] = ((b"AC_VHT80_2G\0".as_ptr()) as *const u8);
__init[14] = ((b"UNKNOWN\0".as_ptr()) as *const u8);
__init } };
    static mut wlan_curr_band: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"2G\0".as_ptr()) as *const u8);
__init[1] = ((b"5G\0".as_ptr()) as *const u8);
__init } };
    dbg_id_str = dbglog_get_msg(mod_id, dbg_id);
    match ((dbg_id) as i128) {
        107 => '__kf_sw_1: {
            if ((((((numargs) as i32)) == ((1 as i32)))) && ((((*(args).wrapping_offset(((0 as i32)) as isize))) < ((((9 as i32)) as u32))))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: %s\0".as_ptr()) as *const u8), dbg_id_str, (*((((&raw mut (coex_system_status))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((0 as i32)) as isize))) as isize)));
            } else {
                if ((((((((numargs) as i32)) >= ((5 as i32)))) && ((((*(args).wrapping_offset(((0 as i32)) as isize))) < ((((9 as i32)) as u32)))))) && ((((*(args).wrapping_offset(((2 as i32)) as isize))) < ((((9 as i32)) as u32))))) {
                    dbglog_printf(timestamp, vap_id, ((b"%s: %s, WlanSysState(0x%x), %s, NumChains(%u), AggrLimit(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*((((&raw mut (coex_system_status))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (coex_trf_mgmt_type))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((2 as i32)) as isize))) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
                } else {
                    return ((0 as i32)) != 0;
                }
            }
            break '__kf_sw_1;
        },
        155 => '__kf_sw_1: {
            if ((((((((((((numargs) as i32)) >= ((5 as i32)))) && ((((*(args).wrapping_offset(((0 as i32)) as isize))) < ((((5 as i32)) as u32)))))) && ((((*(args).wrapping_offset(((2 as i32)) as isize))) < ((((9 as i32)) as u32)))))) && ((((*(args).wrapping_offset(((3 as i32)) as isize))) < ((((4 as i32)) as u32)))))) && ((((*(args).wrapping_offset(((4 as i32)) as isize))) < ((((4 as i32)) as u32))))) {
                if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((4294967295 as u32))) {
                    dbglog_printf(timestamp, vap_id, ((b"%s: %s, DETERMINE_DURATION, %s, %s, %s\0".as_ptr()) as *const u8), dbg_id_str, (*((((&raw mut (coex_sched_req))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((0 as i32)) as isize))) as isize)), (*((((&raw mut (coex_trf_mgmt_type))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((2 as i32)) as isize))) as isize)), (*((((&raw mut (wlan_rx_xput_status))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((3 as i32)) as isize))) as isize)), (*((((&raw mut (wlan_rssi_type))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((4 as i32)) as isize))) as isize)));
                } else {
                    dbglog_printf(timestamp, vap_id, ((b"%s: %s, IntvlDur(%u), %s, %s, %s\0".as_ptr()) as *const u8), dbg_id_str, (*((((&raw mut (coex_sched_req))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (coex_trf_mgmt_type))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((2 as i32)) as isize))) as isize)), (*((((&raw mut (wlan_rx_xput_status))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((3 as i32)) as isize))) as isize)), (*((((&raw mut (wlan_rssi_type))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((4 as i32)) as isize))) as isize)));
                }
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        156 => '__kf_sw_1: {
            if ((((((((((numargs) as i32)) >= ((5 as i32)))) && ((((*(args).wrapping_offset(((0 as i32)) as isize))) < ((((5 as i32)) as u32)))))) && ((((*(args).wrapping_offset(((1 as i32)) as isize))) < ((((9 as i32)) as u32)))))) && ((((*(args).wrapping_offset(((2 as i32)) as isize))) < ((((9 as i32)) as u32))))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: %s, %s, %s, CoexMgrPolicy(%u), IdleOverride(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*((((&raw mut (coex_sched_req))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((0 as i32)) as isize))) as isize)), (*((((&raw mut (coex_trf_mgmt_type))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((1 as i32)) as isize))) as isize)), (*((((&raw mut (coex_trf_mgmt_type))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((2 as i32)) as isize))) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        104 => '__kf_sw_1: {
            if ((((((numargs) as i32)) >= ((1 as i32)))) && ((((*(args).wrapping_offset(((0 as i32)) as isize))) < ((((6 as i32)) as u32))))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: %s\0".as_ptr()) as *const u8), dbg_id_str, (*((((&raw mut (coex_bt_scheme))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((0 as i32)) as isize))) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        169 => '__kf_sw_1: {
            if ((((((numargs) as i32)) >= ((5 as i32)))) && ((((*(args).wrapping_offset(((0 as i32)) as isize))) < ((((7 as i32)) as u32))))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: %s, AllocatedBtIntvls(%u), BtIntvlCnt(%u), AllocatedWlanIntvls(%u), WlanIntvlCnt(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*((((&raw mut (coex_sched_type))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        170 => '__kf_sw_1: {
            if ((((numargs) as i32)) >= ((3 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: IntvlLength(%u), BtDuration(%u), WlanDuration(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        174 => '__kf_sw_1: {
            if ((((((((numargs) as i32)) >= ((5 as i32)))) && ((((*(args).wrapping_offset(((1 as i32)) as isize))) < ((((4 as i32)) as u32)))))) && ((((*(args).wrapping_offset(((4 as i32)) as isize))) < ((((4 as i32)) as u32))))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: WlanRxCritical(%u), %s, MinDirectRxRate(%u), MonitorActiveNum(%u), %s\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (wlan_rx_xput_status))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((1 as i32)) as isize))) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (wlan_rssi_type))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((4 as i32)) as isize))) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        160 => '__kf_sw_1: {
            if ((((((numargs) as i32)) >= ((5 as i32)))) && ((((*(args).wrapping_offset(((4 as i32)) as isize))) < ((((3 as i32)) as u32))))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: NumUnderThreshPeers(%u), MinDirectRate(%u), LastRateSample(%u), DeltaT(%u), %s\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (wal_peer_rx_rate_stats_event_sent))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((4 as i32)) as isize))) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        111 => '__kf_sw_1: {
            if ((((numargs) as i32)) >= ((5 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: WlanIntvlCnt(%u), Duration(%u), Weight(%u), BaseIdleOverride(%u), WeightMat[0](0x%x)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        168 => '__kf_sw_1: {
            if ((((numargs) as i32)) >= ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: WlanPostPauseIntvlCnt(%u), XputMonitorActiveNum(%u), Duration(%u), Weight(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        110 => '__kf_sw_1: {
            if ((((numargs) as i32)) >= ((5 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: BtIntvlCnt(%u), Duration(%u), Weight(%u), BaseIdleOverride(%u), WeightMat[0](0x%x), \0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        41 => '__kf_sw_1: {
            if ((((((((numargs) as i32)) >= ((3 as i32)))) && ((((*(args).wrapping_offset(((1 as i32)) as isize))) < ((((3 as i32)) as u32)))))) && ((((*(args).wrapping_offset(((2 as i32)) as isize))) < ((((3 as i32)) as u32))))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: Event(0x%x) %s->%s\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (wlan_power_state))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((1 as i32)) as isize))) as isize)), (*((((&raw mut (wlan_power_state))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((2 as i32)) as isize))) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        40 => '__kf_sw_1: {
            if ((((((((numargs) as i32)) >= ((5 as i32)))) && ((((*(args).wrapping_offset(((3 as i32)) as isize))) < ((((2 as i32)) as u32)))))) && ((((*(args).wrapping_offset(((4 as i32)) as isize))) < ((((15 as i32)) as u32))))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: %uMhz->%uMhz, WlanSysState(0x%x), CurrBand(%s), PhyMode(%s)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (wlan_curr_band))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((3 as i32)) as isize))) as isize)), (*((((&raw mut (wlan_phymode))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((4 as i32)) as isize))) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        194 => '__kf_sw_1: {
            if ((((((((((numargs) as i32)) >= ((5 as i32)))) && ((((*(args).wrapping_offset(((0 as i32)) as isize))) < ((((23 as i32)) as u32)))))) && ((((*(args).wrapping_offset(((1 as i32)) as isize))) < ((((6 as i32)) as u32)))))) && ((((*(args).wrapping_offset(((3 as i32)) as isize))) < ((((2 as i32)) as u32))))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: %s, %s, PsPollAvg(%u), %s, CurrT(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*((((&raw mut (wlan_psp_stimulus))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((0 as i32)) as isize))) as isize)), (*((((&raw mut (coex_pspoll_state))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((1 as i32)) as isize))) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (coex_scheduler_interval))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((3 as i32)) as isize))) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        177 | 178 | 179 | 180 | 181 | 182 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 => '__kf_sw_1: {
            if ((((numargs) as i32)) > ((0 as i32))) {
                dbglog_printf_no_line_break(timestamp, vap_id, ((b"%s: %u\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)));
                {
                    i = (((1 as i32)) as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((numargs) as i32)))) { break '__kf_loop_2; }
                        dbglog_printf_no_line_break(timestamp, vap_id, ((b"%u\0".as_ptr()) as *const u8), (*(args).wrapping_offset((i) as isize)));
                    }
                }
                dbglog_printf_no_line_break(timestamp, vap_id, ((b"\n\0".as_ptr()) as *const u8));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            if ((((numargs) as i32)) >= ((4 as i32))) {
                if ((*(args).wrapping_offset(((0 as i32)) as isize))) != 0 {
                    dbglog_printf(timestamp, vap_id, ((b"%s Alloc: LocalID(%u), RemoteID(%u), MinFreeLocalID(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
                } else {
                    dbglog_printf(timestamp, vap_id, ((b"%s Dealloc: LocalID(%u), RemoteID(%u), MinFreeLocalID(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
                }
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        195 => '__kf_sw_1: {
            if ((((((numargs) as i32)) >= ((5 as i32)))) && ((((*(args).wrapping_offset(((0 as i32)) as isize))) < ((((6 as i32)) as u32))))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: %s, PsPollAvg(%u), EstimationOverrun(%u), EstimationUnderun(%u), NotReadyErr(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*((((&raw mut (coex_pspoll_state))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        171 => '__kf_sw_1: {
            if ((((((((numargs) as i32)) >= ((5 as i32)))) && ((((*(args).wrapping_offset(((0 as i32)) as isize))) < ((((7 as i32)) as u32)))))) && ((((*(args).wrapping_offset(((1 as i32)) as isize))) < ((((7 as i32)) as u32))))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: %s, %s, Dur(%u), BtTriggerRecvd(%u), PspWlanCritical(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*((((&raw mut (coex_sched_type))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((0 as i32)) as isize))) as isize)), (*((((&raw mut (wlan_weight))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((1 as i32)) as isize))) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        186 => '__kf_sw_1: {
            if ((((numargs) as i32)) >= ((5 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: PsPollSpecEna(%u), Count(%u), NextTS(%u), AllowSpecPsPollTx(%u), Intvl(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        187 => '__kf_sw_1: {
            if ((((numargs) as i32)) >= ((5 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: T2NonWlan(%u), CoexSchedulerEndTS(%u), MoreData(%u), PSPRespExpectedTS(%u), NonWlanIdleT(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        196 => '__kf_sw_1: {
            if ((((numargs) as i32)) >= ((4 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: NonWlanBaseIntvl(%u), NonWlanIdleT(%u), PSPSpecIntvl(%u), ApRespTimeout(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        199 => '__kf_sw_1: {
            if ((((((numargs) as i32)) >= ((1 as i32)))) && ((((*(args).wrapping_offset(((0 as i32)) as isize))) < ((((9 as i32)) as u32))))) {
                dbglog_printf_no_line_break(timestamp, vap_id, ((b"%s: %s\0".as_ptr()) as *const u8), dbg_id_str, (*((((&raw mut (coex_psp_error_type))) as *const *const u8)).wrapping_offset(((*(args).wrapping_offset(((0 as i32)) as isize))) as isize)));
                {
                    i = (((1 as i32)) as u8);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((numargs) as i32)))) { break '__kf_loop_3; }
                        {
                            if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: , %u\0".as_ptr()) as *const u8), ((b"dbglog_coex_print_handler\0".as_ptr()) as *const u8), (*(args).wrapping_offset((i) as isize)));
                            }
                        }
                    }
                }
                {
                    if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: \n\0".as_ptr()) as *const u8), ((b"dbglog_coex_print_handler\0".as_ptr()) as *const u8));
                    }
                }
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        185 => '__kf_sw_1: {
            if ((((numargs) as i32)) >= ((5 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: ApResp0(%u), ApResp1(%u), ApResp2(%u), ApResp3(%u), ApResp4(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        197 => '__kf_sw_1: {
            if ((((numargs) as i32)) >= ((5 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"%s: DataPt(%u), Max(%u), NextApRespIndex(%u), NumOfValidDataPts(%u), PsPollAvg(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        189 => '__kf_sw_1: {
            if ((((numargs) as i32)) >= ((5 as i32))) {
                if ((*(args).wrapping_offset(((2 as i32)) as isize))) != 0 {
                    dbglog_printf(timestamp, vap_id, ((b"%s: RsExpectedTS(%u), RespActualTS(%u), Overrun, RsOverrunT(%u), RsRxDur(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
                } else {
                    dbglog_printf(timestamp, vap_id, ((b"%s: RsExpectedTS(%u), RespActualTS(%u), Underrun, RsUnderrunT(%u), RsRxDur(%u)\0".as_ptr()) as *const u8), dbg_id_str, (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)), (*(args).wrapping_offset(((4 as i32)) as isize)));
                }
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 3748
unsafe extern "C" fn dbglog_beacon_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    static mut states: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"INIT\0".as_ptr()) as *const u8);
__init[1] = ((b"ADJUST_START\0".as_ptr()) as *const u8);
__init[2] = ((b"ADJUSTING\0".as_ptr()) as *const u8);
__init[3] = ((b"ADJUST_HOLD\0".as_ptr()) as *const u8);
__init } };
    static mut events: [*const u8; 8] = unsafe { { let mut __init: [*const u8; 8] = core::mem::zeroed();
__init[0] = ((b"ADJUST_START\0".as_ptr()) as *const u8);
__init[1] = ((b"ADJUST_RESTART\0".as_ptr()) as *const u8);
__init[2] = ((b"ADJUST_STOP\0".as_ptr()) as *const u8);
__init[3] = ((b"ADJUST_PAUSE\0".as_ptr()) as *const u8);
__init[4] = ((b"ADJUST_UNPAUSE\0".as_ptr()) as *const u8);
__init[5] = ((b"ADJUST_INC_SLOP_STEP\0".as_ptr()) as *const u8);
__init[6] = ((b"ADJUST_HOLD\0".as_ptr()) as *const u8);
__init[7] = ((b"ADJUST_HOLD_TIME_OUT\0".as_ptr()) as *const u8);
__init } };
    match ((dbg_id) as i128) {
        1000 => '__kf_sw_1: {
            dbglog_sm_print(timestamp, vap_id, numargs, args, ((b"EARLY_RX\0".as_ptr()) as *const u8), (((((&raw mut (states))) as *const *const u8)) as *mut *const u8), (((4 as u64)) as u32), (((((&raw mut (events))) as *const *const u8)) as *mut *const u8), (((8 as u64)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((3 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"early_rx bmiss status:rcv=%d total=%d miss=%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"early_rx update sleep_slop:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"early_rx cont bmiss timeout,update sleep_slop:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"early_rx skip bcn num:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"early_rx clk drift:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"early_rx ap drift:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if ((((numargs) as i32)) == ((1 as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"early_rx bcn type:%d\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 3830
unsafe extern "C" fn dbglog_data_txrx_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    match ((dbg_id) as i128) {
        1 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"DATA RX seq=0x%x, len=0x%x, stored=0x%x, duperr=0x%x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (((((*(args).wrapping_offset(((2 as i32)) as isize))) & ((4294901760 as u32)))) >> (((16 as i32)) as u32)), (((*(args).wrapping_offset(((2 as i32)) as isize))) & ((((65535 as i32)) as u32))));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 3851
unsafe extern "C" fn dbglog_smps_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    static mut states: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"S_INACTIVE\0".as_ptr()) as *const u8);
__init[1] = ((b"S_STATIC\0".as_ptr()) as *const u8);
__init[2] = ((b"S_DYNAMIC\0".as_ptr()) as *const u8);
__init[3] = ((b"S_STALLED\0".as_ptr()) as *const u8);
__init[4] = ((b"S_INACTIVE_WAIT\0".as_ptr()) as *const u8);
__init[5] = ((b"S_STATIC_WAIT\0".as_ptr()) as *const u8);
__init[6] = ((b"S_DYNAMIC_WAIT\0".as_ptr()) as *const u8);
__init } };
    static mut events: [*const u8; 11] = unsafe { { let mut __init: [*const u8; 11] = core::mem::zeroed();
__init[0] = ((b"E_STOP\0".as_ptr()) as *const u8);
__init[1] = ((b"E_STOP_COMPL\0".as_ptr()) as *const u8);
__init[2] = ((b"E_START\0".as_ptr()) as *const u8);
__init[3] = ((b"E_STATIC\0".as_ptr()) as *const u8);
__init[4] = ((b"E_STATIC_COMPL\0".as_ptr()) as *const u8);
__init[5] = ((b"E_DYNAMIC\0".as_ptr()) as *const u8);
__init[6] = ((b"E_DYNAMIC_COMPL\0".as_ptr()) as *const u8);
__init[7] = ((b"E_STALL\0".as_ptr()) as *const u8);
__init[8] = ((b"E_RSSI_ABOVE_THRESH\0".as_ptr()) as *const u8);
__init[9] = ((b"E_RSSI_BELOW_THRESH\0".as_ptr()) as *const u8);
__init[10] = ((b"E_FORCED_NONE\0".as_ptr()) as *const u8);
__init } };
    match ((dbg_id) as i128) {
        1000 => '__kf_sw_1: {
            dbglog_sm_print(timestamp, vap_id, numargs, args, ((b"STA_SMPS SM\0".as_ptr()) as *const u8), (((((&raw mut (states))) as *const *const u8)) as *mut *const u8), (((7 as u64)) as u32), (((((&raw mut (events))) as *const *const u8)) as *mut *const u8), (((11 as u64)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS Create PDEV ctx %#x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS Create Virtual Chan ctx %#x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS Delete Virtual Chan ctx %#x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS Create STA ctx %#x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS Delete STA ctx %#x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS STA %#x Signal SMPS mode as %s; cb_flags %#x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((0 as u32))) { ((b"DISABLED\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))) { ((b"STATIC\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((3 as i32)) as u32))) { ((b"DYNAMIC\0".as_ptr()) as *mut u8) } else { ((b"UNKNOWN\0".as_ptr()) as *mut u8) }) }) }), (*(args).wrapping_offset(((2 as i32)) as isize)));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS_DBGID_DTIM_EBT_EVENT_CHMASK_UPDATE\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS_DBGID_DTIM_CHMASK_UPDATE tx_mask %#x rx_mask %#x arb_dtim_mask %#x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS_DBGID_DTIM_BEACON_EVENT_CHMASK_UPDATE\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS_DBGID_DTIM_POWER_STATE_CHANGE cur_pwr_state %s new_pwr_state %s\0".as_ptr()) as *const u8), (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32))) { ((b"SLEEP\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"AWAKE\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((0 as i32)) as isize))) == ((((3 as i32)) as u32))) { ((b"FULL_SLEEP\0".as_ptr()) as *mut u8) } else { ((b"UNKNOWN\0".as_ptr()) as *mut u8) }) }) }), (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))) { ((b"SLEEP\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((2 as i32)) as u32))) { ((b"AWAKE\0".as_ptr()) as *mut u8) } else { (if (((*(args).wrapping_offset(((1 as i32)) as isize))) == ((((3 as i32)) as u32))) { ((b"FULL_SLEEP\0".as_ptr()) as *mut u8) } else { ((b"UNKNOWN\0".as_ptr()) as *mut u8) }) }) }));
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS_DBGID_DTIM_CHMASK_UPDATE_SLEEP tx_mask %#x rx_mask %#x orig_rx %#x dtim_rx %#x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)), (*(args).wrapping_offset(((3 as i32)) as isize)));
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS_DBGID_DTIM_CHMASK_UPDATE_AWAKE tx_mask %#x rx_mask %#x orig_rx %#x\0".as_ptr()) as *const u8), (*(args).wrapping_offset(((0 as i32)) as isize)), (*(args).wrapping_offset(((1 as i32)) as isize)), (*(args).wrapping_offset(((2 as i32)) as isize)));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            dbglog_printf(timestamp, vap_id, ((b"STA_SMPS: UNKNOWN DBGID!\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 3970
unsafe extern "C" fn dbglog_p2p_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    static mut states: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"ACTIVE\0".as_ptr()) as *const u8);
__init[1] = ((b"DOZE\0".as_ptr()) as *const u8);
__init[2] = ((b"TX_BCN\0".as_ptr()) as *const u8);
__init[3] = ((b"CTWIN\0".as_ptr()) as *const u8);
__init[4] = ((b"OPPPS\0".as_ptr()) as *const u8);
__init } };
    static mut events: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"ONESHOT_NOA\0".as_ptr()) as *const u8);
__init[1] = ((b"CTWINDOW\0".as_ptr()) as *const u8);
__init[2] = ((b"PERIODIC_NOA\0".as_ptr()) as *const u8);
__init[3] = ((b"IDLE\0".as_ptr()) as *const u8);
__init[4] = ((b"NOA_CHANGED\0".as_ptr()) as *const u8);
__init[5] = ((b"TBTT\0".as_ptr()) as *const u8);
__init[6] = ((b"TX_BCN_CMP\0".as_ptr()) as *const u8);
__init[7] = ((b"OPPPS_OK\0".as_ptr()) as *const u8);
__init[8] = ((b"OPPPS_CHANGED\0".as_ptr()) as *const u8);
__init } };
    match ((dbg_id) as i128) {
        1000 => '__kf_sw_1: {
            dbglog_sm_print(timestamp, vap_id, numargs, args, ((b"P2P GO PS\0".as_ptr()) as *const u8), (((((&raw mut (states))) as *const *const u8)) as *mut *const u8), (((5 as u64)) as u32), (((((&raw mut (events))) as *const *const u8)) as *mut *const u8), (((9 as u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 4009
unsafe extern "C" fn dbglog_pcielp_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    static mut states: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"STOP\0".as_ptr()) as *const u8);
__init[1] = ((b"TX\0".as_ptr()) as *const u8);
__init[2] = ((b"RX\0".as_ptr()) as *const u8);
__init[3] = ((b"SLEEP\0".as_ptr()) as *const u8);
__init[4] = ((b"SUSPEND\0".as_ptr()) as *const u8);
__init } };
    static mut events: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"VDEV_UP\0".as_ptr()) as *const u8);
__init[1] = ((b"ALL_VDEV_DOWN\0".as_ptr()) as *const u8);
__init[2] = ((b"AWAKE\0".as_ptr()) as *const u8);
__init[3] = ((b"SLEEP\0".as_ptr()) as *const u8);
__init[4] = ((b"TX_ACTIVITY\0".as_ptr()) as *const u8);
__init[5] = ((b"TX_INACTIVITY\0".as_ptr()) as *const u8);
__init[6] = ((b"TX_AC_CHANGE\0".as_ptr()) as *const u8);
__init[7] = ((b"SUSPEND\0".as_ptr()) as *const u8);
__init[8] = ((b"RESUME\0".as_ptr()) as *const u8);
__init } };
    match ((dbg_id) as i128) {
        1000 => '__kf_sw_1: {
            dbglog_sm_print(timestamp, vap_id, numargs, args, ((b"PCIELP\0".as_ptr()) as *const u8), (((((&raw mut (states))) as *const *const u8)) as *mut *const u8), (((5 as u64)) as u32), (((((&raw mut (events))) as *const *const u8)) as *mut *const u8), (((9 as u64)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 4049
unsafe extern "C" fn dbglog_block_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut fwlog: *mut fwdebug = (((*(inode)).i_private) as *mut fwdebug);
    if (*(fwlog)).fwlog_open {
        return ((16 as i32)).wrapping_neg();
    }
    (*(fwlog)).fwlog_open = ((1 as i32)) != 0;
    (*(file)).private_data = (*(inode)).i_private;
    return (0 as i32);
}

// source line 4062
unsafe extern "C" fn dbglog_block_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut fwlog: *mut fwdebug = (((*(inode)).i_private) as *mut fwdebug);
    (*(fwlog)).fwlog_open = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 4071
unsafe extern "C" fn dbglog_block_read(mut file: *mut file, mut user_buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut fwlog: *mut fwdebug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fwdebug);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret_cnt: i64 = 0 as i64;
    let mut len: u64 = 0 as u64;
    let mut not_copied: u64 = 0 as u64;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        fwlog = (((*(file)).private_data) as *mut fwdebug);
        len = (0 as u64);
        buf = ((__qdf_mem_valloc(count, ((b"dbglog_block_read\0".as_ptr()) as *const u8), (((4082 as i32)) as u32))) as *mut u8);
        if (!(!(buf).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        spin_lock_bh((((&raw mut ((*(fwlog)).fwlog_queue).lock)) as *mut spinlock));
        if ((skb_queue_len((((((&raw mut (*(fwlog)).fwlog_queue)) as *mut sk_buff_head)) as *const sk_buff_head))) == ((0 as u32))) {
            init_completion((((&raw mut (*(fwlog)).fwlog_completion)) as *mut completion));
            spin_unlock_bh((((&raw mut ((*(fwlog)).fwlog_queue).lock)) as *mut spinlock));
            ret = wait_for_completion_interruptible((((&raw mut (*(fwlog)).fwlog_completion)) as *mut completion));
            if ((ret) == (((512 as i32)).wrapping_neg())) {
                __qdf_mem_vfree(((buf) as *mut core::ffi::c_void));
                return ((ret) as i64);
            }
            spin_lock_bh((((&raw mut ((*(fwlog)).fwlog_queue).lock)) as *mut spinlock));
        }
        '__kf_loop_1: while !({ let __v: *mut sk_buff = __skb_dequeue((((&raw mut (*(fwlog)).fwlog_queue)) as *mut sk_buff_head)); skb = __v; __v }).is_null() {
            if (((((*(skb)).len) as u64)) > (((count).wrapping_sub(len)))) {
                __skb_queue_head((((&raw mut (*(fwlog)).fwlog_queue)) as *mut sk_buff_head), skb);
                break '__kf_loop_1;
            }
            memcpy((((buf).wrapping_offset((len) as isize)) as *mut core::ffi::c_void), (((*(skb)).data) as *const core::ffi::c_void), (((*(skb)).len) as u64));
            { let __old = len; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); len = __nv; __nv };
            kfree_skb(skb);
        }
        spin_unlock_bh((((&raw mut ((*(fwlog)).fwlog_queue).lock)) as *mut spinlock));
        not_copied = copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), len);
        if ((not_copied) != ((0 as u64))) {
            ret_cnt = ((((14 as i32)).wrapping_neg()) as i64);
            break '__lbl_out;
        }
        (*(ppos)) = (((((((*(ppos))) as u64)).wrapping_add(len))) as i64);
        ret_cnt = ((len) as i64);
    } // label: out
    __qdf_mem_vfree(((buf) as *mut core::ffi::c_void));
    return ret_cnt;
    0 as i64
}

// source line 4144
unsafe extern "C" fn dbglog_debugfs_init(mut wmi_handle: *mut wmi_unified) {
    skb_queue_head_init((((&raw mut ((*(wmi_handle)).dbglog).fwlog_queue)) as *mut sk_buff_head));
    init_completion((((&raw mut ((*(wmi_handle)).dbglog).fwlog_completion)) as *mut completion));
    (*(wmi_handle)).debugfs_phy = qdf_debugfs_create_dir(((b"cldwcn7750\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if (!(!((*(wmi_handle)).debugfs_phy).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create WMI debug fs\0".as_ptr()) as *const u8), ((b"dbglog_debugfs_init\0".as_ptr()) as *const u8));
        return;
    }
    qdf_debugfs_create_entry(((b"dbglog_block\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (*(wmi_handle)).debugfs_phy, (((((&raw mut (*(wmi_handle)).dbglog)) as *mut fwdebug)) as *mut core::ffi::c_void), (((&raw const (fops_dbglog_block))) as *const file_operations));
    return;
}

// source line 4164
unsafe extern "C" fn dbglog_debugfs_remove(mut wmi_handle: *mut wmi_unified) {
    skb_queue_purge((((&raw mut ((*(wmi_handle)).dbglog).fwlog_queue)) as *mut sk_buff_head));
    complete((((&raw mut ((*(wmi_handle)).dbglog).fwlog_completion)) as *mut completion));
    qdf_debugfs_remove_dir_recursive((*(wmi_handle)).debugfs_phy);
}

// source line 4193
unsafe extern "C" fn cnss_diag_handle_crash_inject(mut slot: *mut dbglog_slot) {
    match ((core::ptr::read_unaligned(((&raw mut (*(slot)).diag_type)) as *const u32)) as i128) {
        6 => '__kf_sw_1: {
            if ((core::ptr::read_unaligned(((&raw mut (*(slot)).length)) as *const u32)) != ((((2 as i32)) as u32))) {
                {
                    if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crash_inject cmd error\n\0".as_ptr()) as *const u8), ((b"cnss_diag_handle_crash_inject\0".as_ptr()) as *const u8));
                    }
                }
                return;
            }
            {
                if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s : DIAG_TYPE_CRASH_INJECT: %d %d\n\0".as_ptr()) as *const u8), ((b"cnss_diag_handle_crash_inject\0".as_ptr()) as *const u8), ((b"cnss_diag_handle_crash_inject\0".as_ptr()) as *const u8), (((*((((&raw mut (*(slot)).payload)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(slot)).payload)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32));
                }
            }
            if (!(tgt_assert_enable)) {
                {
                    if ((((debug_fwlog).CurrentMask) & ((((4 as i32)) as u32)))) != 0 {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: tgt Assert Disabled\n\0".as_ptr()) as *const u8), ((b"cnss_diag_handle_crash_inject\0".as_ptr()) as *const u8), ((b"cnss_diag_handle_crash_inject\0".as_ptr()) as *const u8));
                    }
                }
                return;
            }
            wma_cli_set2_command((0 as i32), (3 as i32), (((*((((&raw mut (*(slot)).payload)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32), (((*((((&raw mut (*(slot)).payload)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32), (3 as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown cmd[%d] error\n\0".as_ptr()) as *const u8), ((b"cnss_diag_handle_crash_inject\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(slot)).diag_type)) as *const u32));
                }
            }
            break '__kf_sw_1;
        },
    }
}

// source line 4236
unsafe extern "C" fn cnss_diag_cmd_handler(mut data: *const core::ffi::c_void, mut data_len: i32, mut ctx: *mut core::ffi::c_void, mut pid: i32) {
    let mut slot: *mut dbglog_slot = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dbglog_slot);
    let mut tb: [*mut nlattr; 46] = core::mem::zeroed::<[*mut nlattr; 46]>();
    let mut len: i32 = 0 as i32;
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (6 as i32), ((data) as *const nlattr), data_len, (core::ptr::null_mut::<core::ffi::c_void>() as *const nla_policy))) != 0 {
        {
            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: nla parse fails\n\0".as_ptr()) as *const u8), ((b"cnss_diag_cmd_handler\0".as_ptr()) as *const u8), ((b"cnss_diag_cmd_handler\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: attr VENDOR_DATA fails\n\0".as_ptr()) as *const u8), ((b"cnss_diag_cmd_handler\0".as_ptr()) as *const u8), ((b"cnss_diag_cmd_handler\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    len = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as i32);
    if ((((len) as u64)) < ((16u64))) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: attr length less than sizeof(struct dbglog_slot)\n\0".as_ptr()) as *const u8), ((b"cnss_diag_cmd_handler\0".as_ptr()) as *const u8), ((b"cnss_diag_cmd_handler\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    slot = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *mut dbglog_slot);
    if ((((len) as u64)) != ((((16u64)).wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(slot)).length)) as *const u32)) as u64))))) {
        {
            if ((((debug_fwlog).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: attr length check fails\n\0".as_ptr()) as *const u8), ((b"cnss_diag_cmd_handler\0".as_ptr()) as *const u8), ((b"cnss_diag_cmd_handler\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    cnss_diag_handle_crash_inject(slot);
    return;
}

// source line 4278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_diag_activate_service() -> i32 {
    register_cld_cmd_cb((((27 as i32)) as u8), Some(cnss_diag_cmd_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 4284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_diag_deactivate_service() -> i32 {
    deregister_cld_cmd_cb((((27 as i32)) as u8));
    return (0 as i32);
}

// source line 4350
unsafe extern "C" fn dbglog_wow_print_handler(mut mod_id: u32, mut vap_id: u16, mut dbg_id: u32, mut timestamp: u32, mut numargs: u16, mut args: *mut u32) -> bool {
    match ((dbg_id) as i128) {
        14 => '__kf_sw_1: {
            if (((4 as i32)) == (((numargs) as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"Enable NS offload, for sender %02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x\0".as_ptr()) as *const u8), (((*(((((((args).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)))) as i32), (((*((((((((args).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32), (((*(((((((args).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8)))) as i32), (((*((((((((args).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32), (((*(((((((args).wrapping_offset(((2 as i32)) as isize))) as *mut u32)) as *mut u8)))) as i32), (((*((((((((args).wrapping_offset(((2 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((2 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((2 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32), (((*(((((((args).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u8)))) as i32), (((*((((((((args).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            if (((1 as i32)) == (((numargs) as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"Enable ARP offload, for sender %d.%d.%d.%d\0".as_ptr()) as *const u8), (((*(((args) as *mut u8)))) as i32), (((*((((args) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((args) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((args) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            if (((0 as i32)) == (((numargs) as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"disable NS/ARP offload\0".as_ptr()) as *const u8));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            if (((4 as i32)) == (((numargs) as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"NS requested from %02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x\0".as_ptr()) as *const u8), (((*(((((((args).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)))) as i32), (((*((((((((args).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32), (((*(((((((args).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8)))) as i32), (((*((((((((args).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32), (((*(((((((args).wrapping_offset(((2 as i32)) as isize))) as *mut u32)) as *mut u8)))) as i32), (((*((((((((args).wrapping_offset(((2 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((2 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((2 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32), (((*(((((((args).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u8)))) as i32), (((*((((((((args).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            if (((4 as i32)) == (((numargs) as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"NS replied to %02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x:%02x%02x\0".as_ptr()) as *const u8), (((*(((((((args).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)))) as i32), (((*((((((((args).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32), (((*(((((((args).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8)))) as i32), (((*((((((((args).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32), (((*(((((((args).wrapping_offset(((2 as i32)) as isize))) as *mut u32)) as *mut u8)))) as i32), (((*((((((((args).wrapping_offset(((2 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((2 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((2 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32), (((*(((((((args).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u8)))) as i32), (((*((((((((args).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((((((args).wrapping_offset(((3 as i32)) as isize))) as *mut u32)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            if (((1 as i32)) == (((numargs) as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"ARP requested from %d.%d.%d.%d\0".as_ptr()) as *const u8), (((*(((args) as *mut u8)))) as i32), (((*((((args) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((args) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((args) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            if (((1 as i32)) == (((numargs) as i32))) {
                dbglog_printf(timestamp, vap_id, ((b"ARP replied to %d.%d.%d.%d\0".as_ptr()) as *const u8), (((*(((args) as *mut u8)))) as i32), (((*((((args) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))) as i32), (((*((((args) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32), (((*((((args) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32));
            } else {
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 4481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_parser_type_init(mut wmi_handle: *mut wmi_unified, mut r#type: i32) -> i32 {
    if ((r#type) >= ((4 as i32))) {
        return ((-1i128) as i32);
    }
    dbglog_process_type = ((r#type) as u32);
    gprint_limiter = (0 as i32);
    return (0 as i32);
}

// source line 4492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_init(mut wmi_handle: *mut wmi_unified) -> i32 {
    let mut res: u32 = 0 as u32;
    qdf_mem_set((((((&raw mut (mod_print))) as *mut Option<unsafe extern "C" fn(u32, u16, u32, u32, u16, *mut u32) -> bool>)) as *mut core::ffi::c_void), (((1272u64)) as u32), (0 as u32));
    dbglog_reg_modprint((((2 as i32)) as u32), Some(dbglog_sta_powersave_print_handler));
    dbglog_reg_modprint((((11 as i32)) as u32), Some(dbglog_ap_powersave_print_handler));
    dbglog_reg_modprint((((19 as i32)) as u32), Some(dbglog_wal_print_handler));
    dbglog_reg_modprint((((9 as i32)) as u32), Some(dbglog_scan_print_handler));
    dbglog_reg_modprint((((10 as i32)) as u32), Some(dbglog_ratectrl_print_handler));
    dbglog_reg_modprint((((26 as i32)) as u32), Some(dbglog_ani_print_handler));
    dbglog_reg_modprint((((4 as i32)) as u32), Some(dbglog_coex_print_handler));
    dbglog_reg_modprint((((17 as i32)) as u32), Some(dbglog_beacon_print_handler));
    dbglog_reg_modprint((((31 as i32)) as u32), Some(dbglog_wow_print_handler));
    dbglog_reg_modprint((((14 as i32)) as u32), Some(dbglog_data_txrx_print_handler));
    dbglog_reg_modprint((((35 as i32)) as u32), Some(dbglog_smps_print_handler));
    dbglog_reg_modprint((((27 as i32)) as u32), Some(dbglog_p2p_print_handler));
    dbglog_reg_modprint((((21 as i32)) as u32), Some(dbglog_pcielp_print_handler));
    dbglog_reg_modprint((((47 as i32)) as u32), Some(dbglog_ibss_powersave_print_handler));
    tgt_assert_enable = (*(wmi_handle)).tgt_force_assert_enable;
    res = wmi_unified_register_event_handler(wmi_handle, (((2 as i32)) as u32), Some(dbglog_parse_debug_logs), (((3 as i32)) as u8));
    if (((0 as u32)) != (res)) {
        return ((-1i128) as i32);
    }
    res = wmi_unified_register_event_handler(wmi_handle, (((100 as i32)) as u32), Some(fw_diag_data_event_handler), (((3 as i32)) as u8));
    if (((0 as u32)) != (res)) {
        return ((-1i128) as i32);
    }
    res = wmi_unified_register_event_handler(wmi_handle, (((104 as i32)) as u32), Some(diag_fw_handler), (((3 as i32)) as u8));
    if (((0 as u32)) != (res)) {
        return ((-1i128) as i32);
    }
    dbglog_debugfs_init(wmi_handle);
    return (0 as i32);
}

// source line 4549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dbglog_deinit(mut wmi_handle: *mut wmi_unified) -> i32 {
    let mut res: u32 = 0 as u32;
    dbglog_debugfs_remove(wmi_handle);
    tgt_assert_enable = ((0 as i32)) != 0;
    res = wmi_unified_unregister_event_handler(wmi_handle, (((2 as i32)) as u32));
    if (((0 as u32)) != (res)) {
        return ((-1i128) as i32);
    }
    return (0 as i32);
}

