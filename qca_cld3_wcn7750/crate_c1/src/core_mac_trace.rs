// ===========================================================================
// LAYER 1: Module Core Logic — mac_trace
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/legacy/src/utils/src/mac_trace.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_trace_getcsr_roam_state(mut csr_roam_state: u16) -> *mut u8 {
    match ((((csr_roam_state) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return ((b"eCSR_ROAMING_STATE_STOP\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"eCSR_ROAMING_STATE_IDLE\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"eCSR_ROAMING_STATE_JOINING\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"eCSR_ROAMING_STATE_JOINED\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_trace_getcsr_roam_sub_state(mut csr_roam_sub_state: u16) -> *mut u8 {
    match ((((csr_roam_sub_state) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return ((b"eCSR_ROAM_SUBSTATE_NONE\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"eCSR_ROAM_SUBSTATE_START_BSS_REQ\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"eCSR_ROAM_SUBSTATE_DISASSOC_REQ\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"eCSR_ROAM_SUBSTATE_STOP_BSS_REQ\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"eCSR_ROAM_SUBSTATE_DEAUTH_REQ\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"eCSR_ROAM_SUBSTATE_WAIT_FOR_KEY\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_trace_get_lim_sme_state(mut lim_state: u16) -> *mut u8 {
    match ((((lim_state) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return ((b"eLIM_SME_OFFLINE_STATE\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"eLIM_SME_IDLE_STATE\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"eLIM_SME_SUSPEND_STATE\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"eLIM_SME_WT_JOIN_STATE\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"eLIM_SME_WT_AUTH_STATE\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"eLIM_SME_WT_ASSOC_STATE\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"eLIM_SME_WT_REASSOC_STATE\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"eLIM_SME_JOIN_FAILURE_STATE\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"eLIM_SME_ASSOCIATED_STATE\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"eLIM_SME_REASSOCIATED_STATE\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"eLIM_SME_LINK_EST_STATE\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"eLIM_SME_WT_PRE_AUTH_STATE\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"eLIM_SME_WT_DISASSOC_STATE\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"eLIM_SME_WT_DEAUTH_STATE\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"eLIM_SME_WT_START_BSS_STATE\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"eLIM_SME_WT_STOP_BSS_STATE\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"eLIM_SME_NORMAL_STATE\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_trace_get_lim_mlm_state(mut mlm_state: u16) -> *mut u8 {
    match ((((mlm_state) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return ((b"eLIM_MLM_OFFLINE_STATE\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"eLIM_MLM_IDLE_STATE\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_JOIN_BEACON_STATE\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"eLIM_MLM_JOINED_STATE\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"eLIM_MLM_BSS_STARTED_STATE\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_AUTH_FRAME2_STATE\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_AUTH_FRAME3_STATE\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_AUTH_FRAME4_STATE\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"eLIM_MLM_AUTH_RSP_TIMEOUT_STATE\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"eLIM_MLM_AUTHENTICATED_STATE\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_ASSOC_RSP_STATE\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_REASSOC_RSP_STATE\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"eLIM_MLM_ASSOCIATED_STATE\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"eLIM_MLM_REASSOCIATED_STATE\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"eLIM_MLM_LINK_ESTABLISHED_STATE\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_ASSOC_CNF_STATE\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_ADD_BSS_RSP_STATE\0".as_ptr()) as *mut u8);
        },
        17 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_DEL_BSS_RSP_STATE\0".as_ptr()) as *mut u8);
        },
        18 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_ADD_BSS_RSP_ASSOC_STATE\0".as_ptr()) as *mut u8);
        },
        19 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_ADD_BSS_RSP_REASSOC_STATE\0".as_ptr()) as *mut u8);
        },
        20 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_ADD_BSS_RSP_PREASSOC_STATE\0".as_ptr()) as *mut u8);
        },
        21 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_ADD_STA_RSP_STATE\0".as_ptr()) as *mut u8);
        },
        22 => '__kf_sw_1: {
            return ((b"eLIM_MLM_WT_DEL_STA_RSP_STATE\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_trace_get_sme_msg_string(mut sme_msg: u16) -> *mut u8 {
    match ((((sme_msg) as i32)) as i128) {
        5121 => '__kf_sw_1: {
            return ((b"eWNI_SME_SYS_READY_IND\0".as_ptr()) as *mut u8);
        },
        5125 => '__kf_sw_1: {
            return ((b"eWNI_SME_SETCONTEXT_RSP\0".as_ptr()) as *mut u8);
        },
        5128 => '__kf_sw_1: {
            return ((b"eWNI_SME_DISASSOC_REQ\0".as_ptr()) as *mut u8);
        },
        5129 => '__kf_sw_1: {
            return ((b"eWNI_SME_DISASSOC_RSP\0".as_ptr()) as *mut u8);
        },
        5130 => '__kf_sw_1: {
            return ((b"eWNI_SME_DISASSOC_IND\0".as_ptr()) as *mut u8);
        },
        5131 => '__kf_sw_1: {
            return ((b"eWNI_SME_DISASSOC_CNF\0".as_ptr()) as *mut u8);
        },
        5132 => '__kf_sw_1: {
            return ((b"eWNI_SME_DEAUTH_REQ\0".as_ptr()) as *mut u8);
        },
        5133 => '__kf_sw_1: {
            return ((b"eWNI_SME_DEAUTH_RSP\0".as_ptr()) as *mut u8);
        },
        5134 => '__kf_sw_1: {
            return ((b"eWNI_SME_DEAUTH_IND\0".as_ptr()) as *mut u8);
        },
        5135 => '__kf_sw_1: {
            return ((b"eWNI_SME_DISCONNECT_DONE_IND\0".as_ptr()) as *mut u8);
        },
        5139 => '__kf_sw_1: {
            return ((b"eWNI_SME_START_BSS_REQ\0".as_ptr()) as *mut u8);
        },
        5140 => '__kf_sw_1: {
            return ((b"eWNI_SME_START_BSS_RSP\0".as_ptr()) as *mut u8);
        },
        5141 => '__kf_sw_1: {
            return ((b"eWNI_SME_ASSOC_IND\0".as_ptr()) as *mut u8);
        },
        5142 => '__kf_sw_1: {
            return ((b"eWNI_SME_ASSOC_CNF\0".as_ptr()) as *mut u8);
        },
        5143 => '__kf_sw_1: {
            return ((b"eWNI_SME_SWITCH_CHL_IND\0".as_ptr()) as *mut u8);
        },
        5144 => '__kf_sw_1: {
            return ((b"eWNI_SME_STOP_BSS_REQ\0".as_ptr()) as *mut u8);
        },
        5145 => '__kf_sw_1: {
            return ((b"eWNI_SME_STOP_BSS_RSP\0".as_ptr()) as *mut u8);
        },
        5146 => '__kf_sw_1: {
            return ((b"eWNI_SME_DEAUTH_CNF\0".as_ptr()) as *mut u8);
        },
        5147 => '__kf_sw_1: {
            return ((b"eWNI_SME_MIC_FAILURE_IND\0".as_ptr()) as *mut u8);
        },
        5148 => '__kf_sw_1: {
            return ((b"eWNI_SME_ADDTS_REQ\0".as_ptr()) as *mut u8);
        },
        5153 => '__kf_sw_1: {
            return ((b"eWNI_SME_MSCS_REQ\0".as_ptr()) as *mut u8);
        },
        5149 => '__kf_sw_1: {
            return ((b"eWNI_SME_ADDTS_RSP\0".as_ptr()) as *mut u8);
        },
        5150 => '__kf_sw_1: {
            return ((b"eWNI_SME_DELTS_REQ\0".as_ptr()) as *mut u8);
        },
        5151 => '__kf_sw_1: {
            return ((b"eWNI_SME_DELTS_RSP\0".as_ptr()) as *mut u8);
        },
        5152 => '__kf_sw_1: {
            return ((b"eWNI_SME_DELTS_IND\0".as_ptr()) as *mut u8);
        },
        5156 => '__kf_sw_1: {
            return ((b"eWNI_SME_ASSOC_IND_UPPER_LAYER\0".as_ptr()) as *mut u8);
        },
        5157 => '__kf_sw_1: {
            return ((b"eWNI_SME_WPS_PBC_PROBE_REQ_IND\0".as_ptr()) as *mut u8);
        },
        5158 => '__kf_sw_1: {
            return ((b"eWNI_SME_UPPER_LAYER_ASSOC_CNF\0".as_ptr()) as *mut u8);
        },
        5159 => '__kf_sw_1: {
            return ((b"eWNI_SME_SESSION_UPDATE_PARAM\0".as_ptr()) as *mut u8);
        },
        5160 => '__kf_sw_1: {
            return ((b"eWNI_SME_CHNG_MCC_BEACON_INTERVAL\0".as_ptr()) as *mut u8);
        },
        5161 => '__kf_sw_1: {
            return ((b"eWNI_SME_GET_SNR_REQ\0".as_ptr()) as *mut u8);
        },
        5219 => '__kf_sw_1: {
            return ((b"eWNI_SME_LINK_STATUS_IND\0".as_ptr()) as *mut u8);
        },
        5162 => '__kf_sw_1: {
            return ((b"eWNI_SME_RRM_MSG_TYPE_BEGIN\0".as_ptr()) as *mut u8);
        },
        5163 => '__kf_sw_1: {
            return ((b"eWNI_SME_NEIGHBOR_REPORT_REQ_IND\0".as_ptr()) as *mut u8);
        },
        5164 => '__kf_sw_1: {
            return ((b"eWNI_SME_NEIGHBOR_REPORT_IND\0".as_ptr()) as *mut u8);
        },
        5165 => '__kf_sw_1: {
            return ((b"eWNI_SME_BEACON_REPORT_REQ_IND\0".as_ptr()) as *mut u8);
        },
        5166 => '__kf_sw_1: {
            return ((b"eWNI_SME_BEACON_REPORT_RESP_XMIT_IND\0".as_ptr()) as *mut u8);
        },
        5168 => '__kf_sw_1: {
            return ((b"eWNI_SME_CHAN_LOAD_REPORT_RESP_XMIT_IND\0".as_ptr()) as *mut u8);
        },
        5167 => '__kf_sw_1: {
            return ((b"eWNI_SME_CHAN_LOAD_REQ_IND\0".as_ptr()) as *mut u8);
        },
        5172 => '__kf_sw_1: {
            return ((b"eWNI_SME_FT_AGGR_QOS_REQ\0".as_ptr()) as *mut u8);
        },
        5173 => '__kf_sw_1: {
            return ((b"eWNI_SME_FT_AGGR_QOS_RSP\0".as_ptr()) as *mut u8);
        },
        5174 => '__kf_sw_1: {
            return ((b"eWNI_SME_ESE_ADJACENT_AP_REPORT\0".as_ptr()) as *mut u8);
        },
        5175 => '__kf_sw_1: {
            return ((b"eWNI_SME_REGISTER_MGMT_FRAME_REQ\0".as_ptr()) as *mut u8);
        },
        5176 => '__kf_sw_1: {
            return ((b"eWNI_SME_GENERIC_CHANGE_COUNTRY_CODE\0".as_ptr()) as *mut u8);
        },
        5177 => '__kf_sw_1: {
            return ((b"eWNI_SME_MAX_ASSOC_EXCEEDED\0".as_ptr()) as *mut u8);
        },
        5203 => '__kf_sw_1: {
            return ((b"eWNI_SME_DFS_RADAR_FOUND\0".as_ptr()) as *mut u8);
        },
        5204 => '__kf_sw_1: {
            return ((b"eWNI_SME_CHANNEL_CHANGE_REQ\0".as_ptr()) as *mut u8);
        },
        5205 => '__kf_sw_1: {
            return ((b"eWNI_SME_CHANNEL_CHANGE_RSP\0".as_ptr()) as *mut u8);
        },
        5206 => '__kf_sw_1: {
            return ((b"eWNI_SME_START_BEACON_REQ\0".as_ptr()) as *mut u8);
        },
        5207 => '__kf_sw_1: {
            return ((b"eWNI_SME_DFS_BEACON_CHAN_SW_IE_REQ\0".as_ptr()) as *mut u8);
        },
        5208 => '__kf_sw_1: {
            return ((b"eWNI_SME_DFS_CSAIE_TX_COMPLETE_IND\0".as_ptr()) as *mut u8);
        },
        5209 => '__kf_sw_1: {
            return ((b"eWNI_SME_STATS_EXT_EVENT\0".as_ptr()) as *mut u8);
        },
        5213 => '__kf_sw_1: {
            return ((b"eWNI_SME_UPDATE_ADDITIONAL_IES\0".as_ptr()) as *mut u8);
        },
        5214 => '__kf_sw_1: {
            return ((b"eWNI_SME_MODIFY_ADDITIONAL_IES\0".as_ptr()) as *mut u8);
        },
        5216 => '__kf_sw_1: {
            return ((b"eWNI_SME_SET_HT_2040_MODE\0".as_ptr()) as *mut u8);
        },
        5178 => '__kf_sw_1: {
            return ((b"eWNI_SME_TDLS_SEND_MGMT_REQ\0".as_ptr()) as *mut u8);
        },
        5180 => '__kf_sw_1: {
            return ((b"eWNI_SME_TDLS_ADD_STA_REQ\0".as_ptr()) as *mut u8);
        },
        5182 => '__kf_sw_1: {
            return ((b"eWNI_SME_TDLS_DEL_STA_REQ\0".as_ptr()) as *mut u8);
        },
        5194 => '__kf_sw_1: {
            return ((b"eWNI_SME_UNPROT_MGMT_FRM_IND\0".as_ptr()) as *mut u8);
        },
        5200 => '__kf_sw_1: {
            return ((b"eWNI_SME_GET_TSM_STATS_REQ\0".as_ptr()) as *mut u8);
        },
        5201 => '__kf_sw_1: {
            return ((b"eWNI_SME_GET_TSM_STATS_RSP\0".as_ptr()) as *mut u8);
        },
        5202 => '__kf_sw_1: {
            return ((b"eWNI_SME_TSM_IE_IND\0".as_ptr()) as *mut u8);
        },
        5225 => '__kf_sw_1: {
            return ((b"eWNI_SME_SET_HW_MODE_REQ\0".as_ptr()) as *mut u8);
        },
        5226 => '__kf_sw_1: {
            return ((b"eWNI_SME_SET_HW_MODE_RESP\0".as_ptr()) as *mut u8);
        },
        5227 => '__kf_sw_1: {
            return ((b"eWNI_SME_HW_MODE_TRANS_IND\0".as_ptr()) as *mut u8);
        },
        5228 => '__kf_sw_1: {
            return ((b"eWNI_SME_NSS_UPDATE_REQ\0".as_ptr()) as *mut u8);
        },
        5229 => '__kf_sw_1: {
            return ((b"eWNI_SME_NSS_UPDATE_RSP\0".as_ptr()) as *mut u8);
        },
        5241 => '__kf_sw_1: {
            return ((b"eWNI_SME_REGISTER_MGMT_FRAME_CB\0".as_ptr()) as *mut u8);
        },
        5242 => '__kf_sw_1: {
            return ((b"eWNI_SME_HT40_OBSS_SCAN_IND\0".as_ptr()) as *mut u8);
        },
        5221 => '__kf_sw_1: {
            return ((b"eWNI_SME_MSG_GET_TEMPERATURE_IND\0".as_ptr()) as *mut u8);
        },
        5222 => '__kf_sw_1: {
            return ((b"eWNI_SME_SNR_IND\0".as_ptr()) as *mut u8);
        },
        5237 => '__kf_sw_1: {
            return ((b"eWNI_SME_SET_THERMAL_LEVEL_IND\0".as_ptr()) as *mut u8);
        },
        5235 => '__kf_sw_1: {
            return ((b"eWNI_SME_SET_DUAL_MAC_CFG_REQ\0".as_ptr()) as *mut u8);
        },
        5236 => '__kf_sw_1: {
            return ((b"eWNI_SME_SET_DUAL_MAC_CFG_RESP\0".as_ptr()) as *mut u8);
        },
        5238 => '__kf_sw_1: {
            return ((b"eWNI_SME_SET_IE_REQ\0".as_ptr()) as *mut u8);
        },
        5239 => '__kf_sw_1: {
            return ((b"eWNI_SME_EXT_CHANGE_CHANNEL\0".as_ptr()) as *mut u8);
        },
        5240 => '__kf_sw_1: {
            return ((b"eWNI_SME_EXT_CHANGE_CHANNEL_IND\0".as_ptr()) as *mut u8);
        },
        5243 => '__kf_sw_1: {
            return ((b"eWNI_SME_SET_ANTENNA_MODE_REQ\0".as_ptr()) as *mut u8);
        },
        5244 => '__kf_sw_1: {
            return ((b"eWNI_SME_SET_ANTENNA_MODE_RESP\0".as_ptr()) as *mut u8);
        },
        5245 => '__kf_sw_1: {
            return ((b"eWNI_SME_TSF_EVENT\0".as_ptr()) as *mut u8);
        },
        5246 => '__kf_sw_1: {
            return ((b"eWNI_SME_MON_INIT_SESSION\0".as_ptr()) as *mut u8);
        },
        5276 => '__kf_sw_1: {
            return ((b"eWNI_SME_MON_DEINIT_SESSION\0".as_ptr()) as *mut u8);
        },
        5247 => '__kf_sw_1: {
            return ((b"eWNI_SME_PDEV_SET_HT_VHT_IE\0".as_ptr()) as *mut u8);
        },
        5248 => '__kf_sw_1: {
            return ((b"eWNI_SME_SET_VDEV_IES_PER_BAND\0".as_ptr()) as *mut u8);
        },
        5249 => '__kf_sw_1: {
            return ((b"eWNI_SME_SEND_DISASSOC_FRAME\0".as_ptr()) as *mut u8);
        },
        5250 => '__kf_sw_1: {
            return ((b"eWNI_SME_UPDATE_ACCESS_POLICY_VENDOR_IE\0".as_ptr()) as *mut u8);
        },
        5251 => '__kf_sw_1: {
            return ((b"eWNI_SME_DEFAULT_SCAN_IE\0".as_ptr()) as *mut u8);
        },
        5254 => '__kf_sw_1: {
            return ((b"eWNI_SME_LOST_LINK_INFO_IND\0".as_ptr()) as *mut u8);
        },
        5256 => '__kf_sw_1: {
            return ((b"eWNI_SME_RSO_CMD_STATUS_IND\0".as_ptr()) as *mut u8);
        },
        5262 => '__kf_sw_1: {
            return ((b"eWNI_SME_TRIGGER_SAE\0".as_ptr()) as *mut u8);
        },
        5263 => '__kf_sw_1: {
            return ((b"eWNI_SME_SEND_MGMT_FRAME_TX\0".as_ptr()) as *mut u8);
        },
        5264 => '__kf_sw_1: {
            return ((b"eWNI_SME_SEND_SAE_MSG\0".as_ptr()) as *mut u8);
        },
        5268 => '__kf_sw_1: {
            return ((b"eWNI_SME_CSA_RESTART_REQ\0".as_ptr()) as *mut u8);
        },
        5269 => '__kf_sw_1: {
            return ((b"eWNI_SME_CSA_RESTART_RSP\0".as_ptr()) as *mut u8);
        },
        5299 => '__kf_sw_1: {
            return ((b"eWNI_SME_MSG_TYPES_END\0".as_ptr()) as *mut u8);
        },
        5271 => '__kf_sw_1: {
            return ((b"eWNI_SME_HIDDEN_SSID_RESTART_RSP\0".as_ptr()) as *mut u8);
        },
        5273 => '__kf_sw_1: {
            return ((b"eWNI_SME_STA_CSA_CONTINUE_REQ\0".as_ptr()) as *mut u8);
        },
        5275 => '__kf_sw_1: {
            return ((b"eWNI_SME_ANTENNA_ISOLATION_RSP\0".as_ptr()) as *mut u8);
        },
        5283 => '__kf_sw_1: {
            return ((b"eWNI_SME_CH_SWITCH_STARTED_NOTIFY\0".as_ptr()) as *mut u8);
        },
        5307 => '__kf_sw_1: {
            return ((b"eWNI_SME_PASSTHRU_INIT_SESSION\0".as_ptr()) as *mut u8);
        },
        5308 => '__kf_sw_1: {
            return ((b"eWNI_SME_PASSTHRU_DEINIT_SESSION\0".as_ptr()) as *mut u8);
        },
        5312 => '__kf_sw_1: {
            return ((b"WNI_SME_PASSTHRU_PEER_SETUP\0".as_ptr()) as *mut u8);
        },
        5313 => '__kf_sw_1: {
            return ((b"WNI_SME_PASSTHRU_PEER_DEL\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_trace_get_wma_msg_string(mut wma_msg: u16) -> *mut u8 {
    match ((((wma_msg) as i32)) as i128) {
        4129 => '__kf_sw_1: {
            return ((b"WMA_ADD_STA_REQ\0".as_ptr()) as *mut u8);
        },
        4130 => '__kf_sw_1: {
            return ((b"WMA_ADD_STA_RSP\0".as_ptr()) as *mut u8);
        },
        4131 => '__kf_sw_1: {
            return ((b"WMA_DELETE_STA_REQ\0".as_ptr()) as *mut u8);
        },
        4132 => '__kf_sw_1: {
            return ((b"WMA_DELETE_STA_RSP\0".as_ptr()) as *mut u8);
        },
        4133 => '__kf_sw_1: {
            return ((b"WMA_ADD_BSS_REQ\0".as_ptr()) as *mut u8);
        },
        4135 => '__kf_sw_1: {
            return ((b"WMA_DELETE_BSS_REQ\0".as_ptr()) as *mut u8);
        },
        4174 => '__kf_sw_1: {
            return ((b"WMA_DELETE_BSS_HO_FAIL_REQ\0".as_ptr()) as *mut u8);
        },
        4136 => '__kf_sw_1: {
            return ((b"WMA_DELETE_BSS_RSP\0".as_ptr()) as *mut u8);
        },
        4175 => '__kf_sw_1: {
            return ((b"WMA_DELETE_BSS_HO_FAIL_RSP\0".as_ptr()) as *mut u8);
        },
        4145 => '__kf_sw_1: {
            return ((b"WMA_SEND_BEACON_REQ\0".as_ptr()) as *mut u8);
        },
        4147 => '__kf_sw_1: {
            return ((b"WMA_SET_BSSKEY_RSP\0".as_ptr()) as *mut u8);
        },
        4149 => '__kf_sw_1: {
            return ((b"WMA_SET_STAKEY_RSP\0".as_ptr()) as *mut u8);
        },
        4150 => '__kf_sw_1: {
            return ((b"WMA_UPDATE_EDCA_PROFILE_IND\0".as_ptr()) as *mut u8);
        },
        4151 => '__kf_sw_1: {
            return ((b"WMA_UPDATE_BEACON_IND\0".as_ptr()) as *mut u8);
        },
        4154 => '__kf_sw_1: {
            return ((b"WMA_ADD_TS_REQ\0".as_ptr()) as *mut u8);
        },
        4155 => '__kf_sw_1: {
            return ((b"WMA_DEL_TS_REQ\0".as_ptr()) as *mut u8);
        },
        4162 => '__kf_sw_1: {
            return ((b"WMA_MISSED_BEACON_IND\0".as_ptr()) as *mut u8);
        },
        4164 => '__kf_sw_1: {
            return ((b"WMA_PWR_SAVE_CFG\0".as_ptr()) as *mut u8);
        },
        4187 => '__kf_sw_1: {
            return ((b"WMA_SET_STA_BCASTKEY_RSP\0".as_ptr()) as *mut u8);
        },
        4188 => '__kf_sw_1: {
            return ((b"WMA_ADD_TS_RSP\0".as_ptr()) as *mut u8);
        },
        4260 => '__kf_sw_1: {
            return ((b"WMA_TSM_STATS_REQ\0".as_ptr()) as *mut u8);
        },
        4261 => '__kf_sw_1: {
            return ((b"WMA_TSM_STATS_RSP\0".as_ptr()) as *mut u8);
        },
        4465 => '__kf_sw_1: {
            return ((b"WMA_HT40_OBSS_SCAN_IND\0".as_ptr()) as *mut u8);
        },
        4195 => '__kf_sw_1: {
            return ((b"WMA_SET_MIMOPS_REQ\0".as_ptr()) as *mut u8);
        },
        4196 => '__kf_sw_1: {
            return ((b"WMA_SET_MIMOPS_RSP\0".as_ptr()) as *mut u8);
        },
        4197 => '__kf_sw_1: {
            return ((b"WMA_SYS_READY_IND\0".as_ptr()) as *mut u8);
        },
        4198 => '__kf_sw_1: {
            return ((b"WMA_SET_TX_POWER_REQ\0".as_ptr()) as *mut u8);
        },
        4199 => '__kf_sw_1: {
            return ((b"WMA_SET_TX_POWER_RSP\0".as_ptr()) as *mut u8);
        },
        4365 => '__kf_sw_1: {
            return ((b"WMA_ENABLE_UAPSD_REQ\0".as_ptr()) as *mut u8);
        },
        4366 => '__kf_sw_1: {
            return ((b"WMA_DISABLE_UAPSD_REQ\0".as_ptr()) as *mut u8);
        },
        4222 => '__kf_sw_1: {
            return ((b"WMA_SEND_PROBE_RSP_TMPL\0".as_ptr()) as *mut u8);
        },
        4226 => '__kf_sw_1: {
            return ((b"WMA_SET_MAX_TX_POWER_REQ\0".as_ptr()) as *mut u8);
        },
        4245 => '__kf_sw_1: {
            return ((b"WMA_SET_KEEP_ALIVE\0".as_ptr()) as *mut u8);
        },
        4607 => '__kf_sw_1: {
            return ((b"WMA_MSG_TYPES_END\0".as_ptr()) as *mut u8);
        },
        4237 => '__kf_sw_1: {
            return ((b"WMA_AGGR_QOS_REQ\0".as_ptr()) as *mut u8);
        },
        4238 => '__kf_sw_1: {
            return ((b"WMA_AGGR_QOS_RSP\0".as_ptr()) as *mut u8);
        },
        4267 => '__kf_sw_1: {
            return ((b"WMA_ROAM_PRE_AUTH_STATUS\0".as_ptr()) as *mut u8);
        },
        4251 => '__kf_sw_1: {
            return ((b"WMA_8023_MULTICAST_LIST_REQ\0".as_ptr()) as *mut u8);
        },
        4262 => '__kf_sw_1: {
            return ((b"WMA_SET_TM_LEVEL_REQ\0".as_ptr()) as *mut u8);
        },
        4263 => '__kf_sw_1: {
            return ((b"WMA_UPDATE_OP_MODE\0".as_ptr()) as *mut u8);
        },
        4300 => '__kf_sw_1: {
            return ((b"WMA_UPDATE_MEMBERSHIP\0".as_ptr()) as *mut u8);
        },
        4301 => '__kf_sw_1: {
            return ((b"WMA_UPDATE_USERPOS\0".as_ptr()) as *mut u8);
        },
        4295 => '__kf_sw_1: {
            return ((b"WMA_UPDATE_CHAN_LIST_REQ\0".as_ptr()) as *mut u8);
        },
        4291 => '__kf_sw_1: {
            return ((b"WMA_CLI_SET_CMD\0".as_ptr()) as *mut u8);
        },
        4315 => '__kf_sw_1: {
            return ((b"WMA_SET_PLM_REQ\0".as_ptr()) as *mut u8);
        },
        4287 => '__kf_sw_1: {
            return ((b"WMA_RATE_UPDATE_IND\0".as_ptr()) as *mut u8);
        },
        4303 => '__kf_sw_1: {
            return ((b"WMA_UPDATE_TDLS_PEER_STATE\0".as_ptr()) as *mut u8);
        },
        4280 => '__kf_sw_1: {
            return ((b"WMA_ADD_PERIODIC_TX_PTRN_IND\0".as_ptr()) as *mut u8);
        },
        4316 => '__kf_sw_1: {
            return ((b"WMA_TX_POWER_LIMIT\0".as_ptr()) as *mut u8);
        },
        4276 => '__kf_sw_1: {
            return ((b"WMA_DHCP_START_IND\0".as_ptr()) as *mut u8);
        },
        4277 => '__kf_sw_1: {
            return ((b"WMA_DHCP_STOP_IND\0".as_ptr()) as *mut u8);
        },
        4334 => '__kf_sw_1: {
            return ((b"WMA_CH_AVOID_UPDATE_REQ\0".as_ptr()) as *mut u8);
        },
        4313 => '__kf_sw_1: {
            return ((b"WMA_INIT_THERMAL_INFO_CMD\0".as_ptr()) as *mut u8);
        },
        4314 => '__kf_sw_1: {
            return ((b"WMA_SET_THERMAL_LEVEL\0".as_ptr()) as *mut u8);
        },
        4317 => '__kf_sw_1: {
            return ((b"WMA_SET_SAP_INTRABSS_DIS\0".as_ptr()) as *mut u8);
        },
        4342 => '__kf_sw_1: {
            return ((b"SIR_HAL_SET_BASE_MACADDR_IND\0".as_ptr()) as *mut u8);
        },
        4344 => '__kf_sw_1: {
            return ((b"WMA_LINK_STATUS_GET_REQ\0".as_ptr()) as *mut u8);
        },
        4462 => '__kf_sw_1: {
            return ((b"WMA_SET_IE_INFO\0".as_ptr()) as *mut u8);
        },
        4367 => '__kf_sw_1: {
            return ((b"WMA_GW_PARAM_UPDATE_REQ\0".as_ptr()) as *mut u8);
        },
        4467 => '__kf_sw_1: {
            return ((b"WMA_ADD_BCN_FILTER_CMDID\0".as_ptr()) as *mut u8);
        },
        4468 => '__kf_sw_1: {
            return ((b"WMA_REMOVE_BCN_FILTER_CMDID\0".as_ptr()) as *mut u8);
        },
        4472 => '__kf_sw_1: {
            return ((b"WMA_SET_ADAPT_DWELLTIME_CONF_PARAMS\0".as_ptr()) as *mut u8);
        },
        4469 => '__kf_sw_1: {
            return ((b"WDA_APF_GET_CAPABILITIES_REQ\0".as_ptr()) as *mut u8);
        },
        4473 => '__kf_sw_1: {
            return ((b"WMA_SET_PDEV_IE_REQ\0".as_ptr()) as *mut u8);
        },
        4488 => '__kf_sw_1: {
            return ((b"WMA_SEND_FREQ_RANGE_CONTROL_IND\0".as_ptr()) as *mut u8);
        },
        4496 => '__kf_sw_1: {
            return ((b"WMA_POWER_DEBUG_STATS_REQ\0".as_ptr()) as *mut u8);
        },
        4357 => '__kf_sw_1: {
            return ((b"SIR_HAL_SET_MAS\0".as_ptr()) as *mut u8);
        },
        4358 => '__kf_sw_1: {
            return ((b"SIR_HAL_SET_MIRACAST\0".as_ptr()) as *mut u8);
        },
        4360 => '__kf_sw_1: {
            return ((b"SIR_HAL_CONFIG_STATS_FACTOR\0".as_ptr()) as *mut u8);
        },
        4361 => '__kf_sw_1: {
            return ((b"SIR_HAL_CONFIG_GUARD_TIME\0".as_ptr()) as *mut u8);
        },
        4456 => '__kf_sw_1: {
            return ((b"SIR_HAL_START_STOP_LOGGING\0".as_ptr()) as *mut u8);
        },
        4288 => '__kf_sw_1: {
            return ((b"SIR_HAL_FLUSH_LOG_TO_FW\0".as_ptr()) as *mut u8);
        },
        4289 => '__kf_sw_1: {
            return ((b"SIR_HAL_SET_PCL_TO_FW\0".as_ptr()) as *mut u8);
        },
        4457 => '__kf_sw_1: {
            return ((b"SIR_HAL_PDEV_SET_HW_MODE\0".as_ptr()) as *mut u8);
        },
        4282 => '__kf_sw_1: {
            return ((b"SIR_HAL_PDEV_DUAL_MAC_CFG_REQ\0".as_ptr()) as *mut u8);
        },
        4227 => '__kf_sw_1: {
            return ((b"WMA_SET_MAX_TX_POWER_RSP\0".as_ptr()) as *mut u8);
        },
        4491 => '__kf_sw_1: {
            return ((b"WMA_SET_DTIM_PERIOD\0".as_ptr()) as *mut u8);
        },
        4297 => '__kf_sw_1: {
            return ((b"WMA_CSA_OFFLOAD_EVENT\0".as_ptr()) as *mut u8);
        },
        4321 => '__kf_sw_1: {
            return ((b"WMA_UPDATE_RX_NSS\0".as_ptr()) as *mut u8);
        },
        4545 => '__kf_sw_1: {
            return ((b"WMA_TWT_ADD_DIALOG_REQUEST\0".as_ptr()) as *mut u8);
        },
        4546 => '__kf_sw_1: {
            return ((b"WMA_TWT_DEL_DIALOG_REQUEST\0".as_ptr()) as *mut u8);
        },
        4547 => '__kf_sw_1: {
            return ((b"WMA_TWT_PAUSE_DIALOG_REQUEST\0".as_ptr()) as *mut u8);
        },
        4548 => '__kf_sw_1: {
            return ((b"WMA_TWT_RESUME_DIALOG_REQUEST\0".as_ptr()) as *mut u8);
        },
        4550 => '__kf_sw_1: {
            return ((b"WMA_TWT_NUDGE_DIALOG_REQUEST\0".as_ptr()) as *mut u8);
        },
        4281 => '__kf_sw_1: {
            return ((b"WMA_DEL_PERIODIC_TX_PTRN_IND\0".as_ptr()) as *mut u8);
        },
        4307 => '__kf_sw_1: {
            return ((b"WMA_DFS_BEACON_TX_SUCCESS_IND\0".as_ptr()) as *mut u8);
        },
        4319 => '__kf_sw_1: {
            return ((b"WMA_DISASSOC_TX_COMP\0".as_ptr()) as *mut u8);
        },
        4320 => '__kf_sw_1: {
            return ((b"WMA_DEAUTH_TX_COMP\0".as_ptr()) as *mut u8);
        },
        4318 => '__kf_sw_1: {
            return ((b"WMA_MODEM_POWER_STATE_IND\0".as_ptr()) as *mut u8);
        },
        4322 => '__kf_sw_1: {
            return ((b"WMA_STATS_EXT_REQUEST\0".as_ptr()) as *mut u8);
        },
        4348 => '__kf_sw_1: {
            return ((b"WMA_GET_TEMPERATURE_REQ\0".as_ptr()) as *mut u8);
        },
        4335 => '__kf_sw_1: {
            return ((b"WMA_LINK_LAYER_STATS_CLEAR_REQ\0".as_ptr()) as *mut u8);
        },
        4336 => '__kf_sw_1: {
            return ((b"WMA_LINK_LAYER_STATS_SET_REQ\0".as_ptr()) as *mut u8);
        },
        4337 => '__kf_sw_1: {
            return ((b"WMA_LINK_LAYER_STATS_GET_REQ\0".as_ptr()) as *mut u8);
        },
        4338 => '__kf_sw_1: {
            return ((b"WMA_LINK_LAYER_STATS_RESULTS_RSP\0".as_ptr()) as *mut u8);
        },
        4349 => '__kf_sw_1: {
            return ((b"WMA_SET_SCAN_MAC_OUI_REQ\0".as_ptr()) as *mut u8);
        },
        4466 => '__kf_sw_1: {
            return ((b"WMA_TSF_GPIO_PIN\0".as_ptr()) as *mut u8);
        },
        4461 => '__kf_sw_1: {
            return ((b"WMA_SET_RSSI_MONITOR_REQ\0".as_ptr()) as *mut u8);
        },
        4471 => '__kf_sw_1: {
            return ((b"WMA_SET_WISA_PARAMS\0".as_ptr()) as *mut u8);
        },
        4497 => '__kf_sw_1: {
            return ((b"WMA_SET_WOW_PULSE_CMD\0".as_ptr()) as *mut u8);
        },
        4501 => '__kf_sw_1: {
            return ((b"WMA_GET_RCPI_REQ\0".as_ptr()) as *mut u8);
        },
        4507 => '__kf_sw_1: {
            return ((b"WMA_SET_DBS_SCAN_SEL_CONF_PARAMS\0".as_ptr()) as *mut u8);
        },
        4527 => '__kf_sw_1: {
            return ((b"WMA_GET_ROAM_SCAN_STATS\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"WMA_PEER_CREATE_RESPONSE\0".as_ptr()) as *mut u8);
        },
        4537 => '__kf_sw_1: {
            return ((b"WMA_SET_THERMAL_THROTTLE_CFG\0".as_ptr()) as *mut u8);
        },
        4538 => '__kf_sw_1: {
            return ((b"WMA_SET_THERMAL_MGMT\0".as_ptr()) as *mut u8);
        },
        4552 => '__kf_sw_1: {
            return ((b"WMA_UPDATE_EDCA_PIFS_PARAM_IND\0".as_ptr()) as *mut u8);
        },
        4553 => '__kf_sw_1: {
            return ((b"WMA_ENABLE_ACTIVE_APF_MODE_IND\0".as_ptr()) as *mut u8);
        },
        4554 => '__kf_sw_1: {
            return ((b"WMA_DISABLE_ACTIVE_APF_MODE_IND\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

