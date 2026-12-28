// ===========================================================================
// LAYER 1: Module Core Logic — rrm_api
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/rrm/rrm_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_cache_mgmt_tx_power(mut mac: *mut mac_context, mut txPower: i8, mut pe_session: *mut pe_session) {
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Cache Mgmt Tx Power: %d\0".as_ptr()) as *const u8), ((txPower) as i32));
    if (!(!(pe_session).is_null())) {
        (((*(mac)).rrm).rrmPEContext).txMgmtPower = txPower;
    } else {
        (*(pe_session)).txMgmtPower = txPower;
    }
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_get_mgmt_tx_power(mut mac: *mut mac_context, mut pe_session: *mut pe_session) -> i8 {
    if (!(!(pe_session).is_null())) {
        return (((*(mac)).rrm).rrmPEContext).txMgmtPower;
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"tx mgmt pwr %d\0".as_ptr()) as *const u8), (((*(pe_session)).txMgmtPower) as i32));
    return (*(pe_session)).txMgmtPower;
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_send_set_max_tx_power_req(mut mac: *mut mac_context, mut txPower: i8, mut pe_session: *mut pe_session) -> u32 {
    let mut pMaxTxParams: *mut sMaxTxPowerParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sMaxTxPowerParams);
    let mut retCode: u32 = (0 as u32);
    let mut msgQ: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameters\0".as_ptr()) as *const u8), ((b"rrm_send_set_max_tx_power_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pMaxTxParams = ((__qdf_mem_malloc((20u64), ((b"rrm_send_set_max_tx_power_req\0".as_ptr()) as *const u8), (((122 as i32)) as u32))) as *mut sMaxTxPowerParams);
    if (!(!(pMaxTxParams).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(pMaxTxParams)).power = txPower;
    qdf_mem_copy((((((&raw mut ((*(pMaxTxParams)).bssId).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut ((*(pMaxTxParams)).selfStaMacAddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (msgQ).r#type = (((4226 as i32)) as u16);
    (msgQ).reserved = (0 as u16);
    (msgQ).bodyptr = ((pMaxTxParams) as *mut core::ffi::c_void);
    (msgQ).bodyval = (0 as u32);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Sending WMA_SET_MAX_TX_POWER_REQ with power(%d) to HAL\0".as_ptr()) as *const u8), ((txPower) as i32));
    {
    }
    retCode = wma_post_ctrl_msg(mac, (((&raw mut (msgQ))) as *mut scheduler_msg));
    if (((0 as u32)) != (retCode)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Posting WMA_SET_MAX_TX_POWER_REQ to HAL failed, reason=%X\0".as_ptr()) as *const u8), ((b"rrm_send_set_max_tx_power_req\0".as_ptr()) as *const u8), retCode);
        __qdf_mem_free(((pMaxTxParams) as *mut core::ffi::c_void));
        return retCode;
    }
    return retCode;
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_set_max_tx_power_rsp(mut mac: *mut mac_context, mut limMsgQ: *mut scheduler_msg) -> u32 {
    let mut retCode: u32 = (0 as u32);
    let mut pMaxTxParams: *mut sMaxTxPowerParams = (((*(limMsgQ)).bodyptr) as *mut sMaxTxPowerParams);
    let mut pe_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut sessionId: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    if qdf_is_macaddr_broadcast((((((&raw mut (*(pMaxTxParams)).bssId)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((((*(mac)).lim).maxBssId) as i32)))) { break '__kf_loop_1; }
                if ((((((*(((*(mac)).lim).gpSession).wrapping_offset((i) as isize))).valid) as i32)) == ((1 as i32))) {
                    pe_session = ((((((*(mac)).lim).gpSession).wrapping_offset((i) as isize))) as *mut pe_session);
                    rrm_cache_mgmt_tx_power(mac, (*(pMaxTxParams)).power, pe_session);
                }
            }
        }
    } else {
        pe_session = pe_find_session_by_bssid(mac, (((&raw mut ((*(pMaxTxParams)).bssId).bytes)) as *mut u8), (((&raw mut (sessionId))) as *mut u8));
        if (!(!(pe_session).is_null())) {
            retCode = (((16 as i32)) as u32);
        } else {
            rrm_cache_mgmt_tx_power(mac, (*(pMaxTxParams)).power, pe_session);
        }
    }
    __qdf_mem_free((*(limMsgQ)).bodyptr);
    (*(limMsgQ)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return retCode;
}

// source line 199
unsafe extern "C" fn rrm_calculate_and_fill_rcpi(mut rcpi: *mut u8, mut cur_rssi: i8) {
    if ((((cur_rssi) as i32)) <= (((110 as i32)).wrapping_neg())) {
        (*(rcpi)) = (0 as u8);
    } else {
        if ((((((cur_rssi) as i32)) > (((110 as i32)).wrapping_neg()))) && (((((cur_rssi) as i32)) <= ((0 as i32))))) {
            (*(rcpi)) = ((((((((cur_rssi) as i32)).wrapping_add((110 as i32)))).wrapping_mul((2 as i32)))) as u8);
        } else {
            (*(rcpi)) = (((220 as i32)) as u8);
        }
    }
}

// source line 221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_process_link_measurement_request(mut mac: *mut mac_context, mut pRxPacketInfo: *mut u8, mut pLinkReq: *mut sDot11fLinkMeasurementRequest, mut pe_session: *mut pe_session) -> u32 {
    let mut LinkReport: sSirMacLinkReport = { let mut __init: sSirMacLinkReport = core::mem::zeroed();
__init.dialogToken = (0 as u8);
__init };
    let mut pHdr: *mut sSirMacMgmtHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacMgmtHdr);
    let mut currentRSSI: i8 = (0 as i8);
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut ap_pwr_constraint: u8 = (0 as u8);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Received Link measurement request\0".as_ptr()) as *const u8));
    if (((((!(!(pRxPacketInfo).is_null()))) || ((!(!(pLinkReq).is_null()))))) || ((!(!(pe_session).is_null())))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameters - Ignoring the request\0".as_ptr()) as *const u8), ((b"rrm_process_link_measurement_request\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pHdr = (((*(((pRxPacketInfo) as *mut packetmeta))).mpdu_hdr_ptr) as *mut sSirMacMgmtHdr);
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj((*(pe_session)).vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"rrm_process_link_measurement_request\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((wlan_reg_is_ext_tpc_supported((*(mac)).psoc)) as i32)) != 0) && ((!((*(pe_session)).sta_follows_sap_power)))) {
        ap_pwr_constraint = ((*(mlme_obj)).reg_tpc_obj).ap_constraint_power;
        ((*(mlme_obj)).reg_tpc_obj).ap_constraint_power = ((*(pLinkReq)).MaxTxPower).maxTxPower;
        ((*(mlme_obj)).reg_tpc_obj).is_power_constraint_abs = ((1 as i32)) != 0;
        lim_calculate_tpc(mac, pe_session);
        (LinkReport).txPower = ((((*((((&raw mut ((*(mlme_obj)).reg_tpc_obj).chan_power_info)) as *mut chan_power_info)).wrapping_offset(((0 as i32)) as isize))).tx_power) as u8);
        if ((((*(mlme_obj)).mgmt).generic).tx_pwrlimit) != 0 {
            (LinkReport).txPower = (((if (((((LinkReport).txPower) as u32)) < ((((*(mlme_obj)).mgmt).generic).tx_pwrlimit)) { (((LinkReport).txPower) as u32) } else { (((*(mlme_obj)).mgmt).generic).tx_pwrlimit })) as u8);
            __qdf_trace_noop((((53 as i32)) as u32), ((b"HW power limit: %d, Link tx power: %d\0".as_ptr()) as *const u8), (((*(mlme_obj)).mgmt).generic).tx_pwrlimit, (((LinkReport).txPower) as i32));
        }
        if (((((LinkReport).txPower) as i32)) < ((8 as i32))) {
            (LinkReport).txPower = (((8 as i32)) as u8);
        } else {
            if (((((LinkReport).txPower) as i32)) > ((24 as i32))) {
                (LinkReport).txPower = (((24 as i32)) as u8);
            }
        }
        if ((((((*(pLinkReq)).MaxTxPower).maxTxPower) as i32)) != (((ap_pwr_constraint) as i32))) {
            tx_ops = wlan_reg_get_tx_ops((*(mac)).psoc);
            if ((*(tx_ops)).set_tpc_power).is_some() {
                (((*(tx_ops)).set_tpc_power).unwrap_unchecked())((*(mac)).psoc, pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session)), (((&raw mut (*(mlme_obj)).reg_tpc_obj)) as *mut reg_tpc_power_info));
            }
        }
    } else {
        if (!((*(pe_session)).sta_follows_sap_power)) {
            (*((((&raw mut ((*(mlme_obj)).reg_tpc_obj).reg_max)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((*(pe_session)).def_max_tx_pwr) as u8);
            ((*(mlme_obj)).reg_tpc_obj).ap_constraint_power = ((*(pLinkReq)).MaxTxPower).maxTxPower;
            (LinkReport).txPower = lim_get_max_tx_power(mac, mlme_obj);
            if ((!(mlme_obj).is_null()) && (((((*(mlme_obj)).mgmt).generic).tx_pwrlimit) != 0)) {
                (LinkReport).txPower = (((if (((((LinkReport).txPower) as u32)) < ((((*(mlme_obj)).mgmt).generic).tx_pwrlimit)) { (((LinkReport).txPower) as u32) } else { (((*(mlme_obj)).mgmt).generic).tx_pwrlimit })) as u8);
            }
            if (((((((LinkReport).txPower) as i32)) != ((((((*(pe_session)).maxTxPower) as u8)) as i32)))) && ((((0 as u32)) == (rrm_send_set_max_tx_power_req(mac, (((LinkReport).txPower) as i8), pe_session))))) {
                qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Local: %d\0".as_ptr()) as *const u8), ((b"rrm_process_link_measurement_request\0".as_ptr()) as *const u8), (((*(pe_session)).maxTxPower) as i32));
                (*(pe_session)).maxTxPower = (((LinkReport).txPower) as i8);
            }
        }
    }
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Link Request Tx Pwr: %d Link Report Tx Pwr: %d\0".as_ptr()) as *const u8), ((b"rrm_process_link_measurement_request\0".as_ptr()) as *const u8), ((((*(pLinkReq)).MaxTxPower).maxTxPower) as i32), (((LinkReport).txPower) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    (LinkReport).dialogToken = ((*(pLinkReq)).DialogToken).token;
    (LinkReport).rxAntenna = (0 as u8);
    (LinkReport).txAntenna = (0 as u8);
    currentRSSI = (((*(((pRxPacketInfo) as *mut packetmeta))).rssi_raw) as i8);
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((53 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Received Link report frame with %d\0".as_ptr()) as *const u8), ((b"rrm_process_link_measurement_request\0".as_ptr()) as *const u8), ((currentRSSI) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    rrm_calculate_and_fill_rcpi((((&raw mut (LinkReport).rcpi)) as *mut u8), currentRSSI);
    (LinkReport).rsni = (*(((pRxPacketInfo) as *mut packetmeta))).snr;
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Sending Link report frame\0".as_ptr()) as *const u8));
    return lim_send_link_report_action_frame(mac, (((&raw mut (LinkReport))) as *mut sSirMacLinkReport), (((&raw mut (*(pHdr)).sa)) as *mut u8), pe_session);
}

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_process_neighbor_report_response(mut mac: *mut mac_context, mut pNeighborRep: *mut sDot11fNeighborReportResponse, mut pe_session: *mut pe_session) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut pSmeNeighborRpt: *mut sSirNeighborReportInd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirNeighborReportInd);
    let mut length: u16 = 0 as u16;
    let mut i: u8 = 0 as u8;
    let mut mmhMsg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    if (((!(!(pNeighborRep).is_null()))) || ((!(!(pe_session).is_null())))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameters\0".as_ptr()) as *const u8), ((b"rrm_process_neighbor_report_response\0".as_ptr()) as *const u8));
        return status;
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Neighbor report response received\0".as_ptr()) as *const u8));
    if (((((((*(mac)).rrm).rrmPEContext).DialogToken) as i32)) != (((((*(pNeighborRep)).DialogToken).token) as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Dialog token mismatch in the received Neighbor report\0".as_ptr()) as *const u8), ((b"rrm_process_neighbor_report_response\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((*(pNeighborRep)).num_NeighborReport) as i32)) == ((0 as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No neighbor report in the frame...Dropping it\0".as_ptr()) as *const u8), ((b"rrm_process_neighbor_report_response\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"RRM:received num neighbor reports: %d\0".as_ptr()) as *const u8), (((*(pNeighborRep)).num_NeighborReport) as i32));
    if (((((*(pNeighborRep)).num_NeighborReport) as i32)) > ((15 as i32))) {
        (*(pNeighborRep)).num_NeighborReport = (((15 as i32)) as u16);
    }
    length = (((((40u64)).wrapping_add((((24u64)).wrapping_mul((((((((*(pNeighborRep)).num_NeighborReport) as i32)).wrapping_sub((1 as i32)))) as u64)))))) as u16);
    pSmeNeighborRpt = ((__qdf_mem_malloc(((length) as u64), ((b"rrm_process_neighbor_report_response\0".as_ptr()) as *const u8), (((377 as i32)) as u32))) as *mut sSirNeighborReportInd);
    if (!(!(pSmeNeighborRpt).is_null())) {
        return (((2 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(pNeighborRep)).num_NeighborReport) as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).length = (((24u64)) as u16);
            qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).bssId)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))).bssid)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
            _rrmInfo::__bf_set_fApPreauthReachable((((&raw mut (((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).bssidInfo).rrmInfo)) as *mut _rrmInfo), ((sDot11fIENeighborReport::__bf_get_APReachability((((((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))) as *const sDot11fIENeighborReport))) as u32));
            _rrmInfo::__bf_set_fSameSecurityMode((((&raw mut (((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).bssidInfo).rrmInfo)) as *mut _rrmInfo), ((sDot11fIENeighborReport::__bf_get_Security((((((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))) as *const sDot11fIENeighborReport))) as u32));
            _rrmInfo::__bf_set_fSameAuthenticator((((&raw mut (((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).bssidInfo).rrmInfo)) as *mut _rrmInfo), ((sDot11fIENeighborReport::__bf_get_KeyScope((((((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))) as *const sDot11fIENeighborReport))) as u32));
            _rrmInfo::__bf_set_fCapSpectrumMeasurement((((&raw mut (((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).bssidInfo).rrmInfo)) as *mut _rrmInfo), ((sDot11fIENeighborReport::__bf_get_SpecMgmtCap((((((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))) as *const sDot11fIENeighborReport))) as u32));
            _rrmInfo::__bf_set_fCapQos((((&raw mut (((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).bssidInfo).rrmInfo)) as *mut _rrmInfo), ((sDot11fIENeighborReport::__bf_get_QosCap((((((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))) as *const sDot11fIENeighborReport))) as u32));
            _rrmInfo::__bf_set_fCapApsd((((&raw mut (((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).bssidInfo).rrmInfo)) as *mut _rrmInfo), ((sDot11fIENeighborReport::__bf_get_apsd((((((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))) as *const sDot11fIENeighborReport))) as u32));
            _rrmInfo::__bf_set_fCapRadioMeasurement((((&raw mut (((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).bssidInfo).rrmInfo)) as *mut _rrmInfo), ((sDot11fIENeighborReport::__bf_get_rrm((((((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))) as *const sDot11fIENeighborReport))) as u32));
            _rrmInfo::__bf_set_fCapDelayedBlockAck((((&raw mut (((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).bssidInfo).rrmInfo)) as *mut _rrmInfo), ((sDot11fIENeighborReport::__bf_get_DelayedBA((((((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))) as *const sDot11fIENeighborReport))) as u32));
            _rrmInfo::__bf_set_fCapImmediateBlockAck((((&raw mut (((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).bssidInfo).rrmInfo)) as *mut _rrmInfo), ((sDot11fIENeighborReport::__bf_get_ImmBA((((((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))) as *const sDot11fIENeighborReport))) as u32));
            _rrmInfo::__bf_set_fMobilityDomain((((&raw mut (((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).bssidInfo).rrmInfo)) as *mut _rrmInfo), ((sDot11fIENeighborReport::__bf_get_MobilityDomain((((((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))) as *const sDot11fIENeighborReport))) as u32));
            if (((!(wlan_reg_is_6ghz_supported((*(mac)).psoc)))) && ((((wlan_reg_is_6ghz_op_class((*(mac)).pdev, ((*((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))).regulatoryClass)) as i32)) != 0)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel belongs to 6 ghz spectrum, abort\0".as_ptr()) as *const u8), ((b"rrm_process_neighbor_report_response\0".as_ptr()) as *const u8));
                __qdf_mem_free(((pSmeNeighborRpt) as *mut core::ffi::c_void));
                return (((16 as i32)) as u32);
            }
            ((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).regClass = ((*((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))).regulatoryClass;
            ((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).channel = ((*((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))).channel;
            ((*((((&raw mut (*(pSmeNeighborRpt)).sNeighborBssDescription)) as *mut sSirNeighborBssDescription)).wrapping_offset((i) as isize))).phyType = ((*((((&raw mut (*(pNeighborRep)).NeighborReport)) as *mut sDot11fIENeighborReport)).wrapping_offset((i) as isize))).PhyType;
        }
    }
    (*(pSmeNeighborRpt)).messageType = (((5164 as i32)) as u16);
    (*(pSmeNeighborRpt)).length = length;
    (*(pSmeNeighborRpt)).measurement_idx = (0 as u8);
    (*(pSmeNeighborRpt)).sessionId = (*(pe_session)).smeSessionId;
    (*(pSmeNeighborRpt)).numNeighborReports = (*(pNeighborRep)).num_NeighborReport;
    qdf_mem_copy((((((&raw mut (*(pSmeNeighborRpt)).bssId)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    (mmhMsg).r#type = (*(pSmeNeighborRpt)).messageType;
    (mmhMsg).bodyptr = ((pSmeNeighborRpt) as *mut core::ffi::c_void);
    {
    }
    lim_sys_process_mmh_msg_api(mac, (((&raw mut (mmhMsg))) as *mut scheduler_msg));
    return status;
}

// source line 461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_process_neighbor_report_req(mut mac: *mut mac_context, mut pNeighborReq: *mut sSirNeighborReportReqInd) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut NeighborReportReq: sSirMacNeighborReportReq = core::mem::zeroed::<sSirMacNeighborReportReq>();
    let mut pe_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut sessionId: u8 = 0 as u8;
    if (!(!(pNeighborReq).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NeighborReq is NULL\0".as_ptr()) as *const u8), ((b"rrm_process_neighbor_report_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pe_session = pe_find_session_by_bssid(mac, (((&raw mut (*(pNeighborReq)).bssId)) as *mut u8), (((&raw mut (sessionId))) as *mut u8));
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: session does not exist for given bssId\0".as_ptr()) as *const u8), ((b"rrm_process_neighbor_report_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"SSID present: %d\0".as_ptr()) as *const u8), (((*(pNeighborReq)).noSSID) as i32));
    qdf_mem_zero((((((&raw mut (NeighborReportReq))) as *mut sSirMacNeighborReportReq)) as *mut core::ffi::c_void), (((36u64)) as u32));
    (NeighborReportReq).dialogToken = { let __lp = ((&raw mut (((*(mac)).rrm).rrmPEContext).DialogToken)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    (NeighborReportReq).ssid_present = (((!(((*(pNeighborReq)).noSSID) != 0))) as u8);
    if ((NeighborReportReq).ssid_present) != 0 {
        qdf_mem_copy((((((&raw mut (NeighborReportReq).ssid)) as *mut sSirMacSSid)) as *mut core::ffi::c_void), (((((&raw mut (*(pNeighborReq)).ucSSID)) as *mut sSirMacSSid)) as *const core::ffi::c_void), (((34u64)) as u32));
        qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut ((NeighborReportReq).ssid).ssId)) as *mut u8)) as *mut core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((NeighborReportReq).ssid).length)) as *const u8)) as i32));
    }
    status = lim_send_neighbor_report_request_frame(mac, (((&raw mut (NeighborReportReq))) as *mut sSirMacNeighborReportReq), (((&raw mut (*(pNeighborReq)).bssId)) as *mut u8), pe_session);
    return status;
}

// source line 503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_get_country_code_from_connected_profile(mut mac: *mut mac_context, mut vdev_id: u8, mut country_code: *mut u8) {
    let mut status: u32 = wlan_cm_get_country_code((*(mac)).pdev, vdev_id, country_code);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Country info from bcn:%c%c 0x%x\0".as_ptr()) as *const u8), (((*(country_code).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(country_code).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(country_code).wrapping_offset(((2 as i32)) as isize))) as i32));
    if (((0 as u32)) != (status)) {
        qdf_mem_zero(((country_code) as *mut core::ffi::c_void), (((3 as i32)) as u32));
    }
    if (!(((*(country_code).wrapping_offset(((0 as i32)) as isize))) != 0)) {
        wlan_reg_read_current_country((*(mac)).psoc, country_code);
        (*(country_code).wrapping_offset(((2 as i32)) as isize)) = (((4 as i32)) as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Current country info %c%c 0x%x\0".as_ptr()) as *const u8), (((*(country_code).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(country_code).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(country_code).wrapping_offset(((2 as i32)) as isize))) as i32));
    }
}

// source line 538
unsafe extern "C" fn wlan_diag_log_beacon_rpt_req_event(mut token: u8, mut mode: u8, mut op_class: u8, mut chan: u8, mut req_mode: u8, mut duration: u32, mut pe_session: *mut pe_session) {
    let mut wlan_diag_event: wlan_diag_bcn_rpt = core::mem::zeroed::<wlan_diag_bcn_rpt>();
    qdf_mem_zero((((((&raw mut (wlan_diag_event))) as *mut wlan_diag_bcn_rpt)) as *mut core::ffi::c_void), (((52u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).vdev_id)) as *mut u16, ((wlan_vdev_get_id((*(pe_session)).vdev)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (wlan_diag_event).diag_cmn)) as *mut wlan_connectivity_log_diag_cmn)).ktime_us)) as *mut u64, ((qdf_ktime_to_us(qdf_ktime_get())) as u64));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).subtype)) as *mut u8, (((43 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).version)) as *mut u8, (((2 as i32)) as u8));
    if mlo_is_mld_sta((*(pe_session)).vdev) {
        wlan_diag_bcn_rpt::__bf_set_band((((&raw mut (wlan_diag_event))) as *mut wlan_diag_bcn_rpt), wlan_convert_freq_to_diag_band((((*(pe_session)).curr_op_freq) as u16)));
    }
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).meas_token)) as *mut u8, token);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).mode)) as *mut u16, ((mode) as u16));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).op_class)) as *mut u8, op_class);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).chan)) as *mut u8, chan);
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).duration)) as *mut u16, ((duration) as u16));
    core::ptr::write_unaligned(((&raw mut (wlan_diag_event).req_mode)) as *mut u8, req_mode);
    {
        host_diag_event_report_payload((((3384 as i32)) as u16), (((52u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut wlan_diag_bcn_rpt)) as *mut core::ffi::c_void));
    }
}

// source line 588
#[inline(always)]
unsafe extern "C" fn rrm_update_mac_cp_stats(mut ev: *mut infra_cp_stats_event, mut mac_ctx: *mut mac_context) {
    let mut rrm_report: *mut sSirMacRadioMeasureReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
    let mut counter_stats: *mut counter_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut counter_stats);
    let mut ev_counter_stats: group_id_0 = core::mem::zeroed::<group_id_0>();
    let mut mac_stats: *mut mac_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_stats);
    let mut ev_mac_stats: group_id_1 = core::mem::zeroed::<group_id_1>();
    rrm_report = (((&raw mut ((((*(mac_ctx)).rrm).rrmPEContext).rrm_sta_stats).rrm_report)) as *mut sSirMacRadioMeasureReport);
    counter_stats = (((&raw mut ((((*(rrm_report)).report).statistics_report).group_stats).counter_stats)) as *mut counter_stats);
    mac_stats = (((&raw mut ((((*(rrm_report)).report).statistics_report).group_stats).mac_stats)) as *mut mac_stats);
    ev_counter_stats = ((*((*(ev)).sta_stats)).group).counter_stats;
    ev_mac_stats = ((*((*(ev)).sta_stats)).group).mac_stats;
    match (((((((*(rrm_report)).report).statistics_report).group_id) as i32)) as i128) {
        0 => '__kf_sw_1: {
            (*(counter_stats)).failed_count = (((ev_counter_stats).failed_count).wrapping_sub((*(counter_stats)).failed_count));
            (*(counter_stats)).group_received_frame_count = (((ev_counter_stats).group_received_frame_count).wrapping_sub((*(counter_stats)).group_received_frame_count));
            (*(counter_stats)).fcs_error_count = (((ev_counter_stats).fcs_error_count).wrapping_sub((*(counter_stats)).fcs_error_count));
            (*(counter_stats)).transmitted_frame_count = (((ev_counter_stats).transmitted_frame_count).wrapping_sub((*(counter_stats)).transmitted_frame_count));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(mac_stats)).rts_success_count = (((ev_mac_stats).rts_success_count).wrapping_sub((*(mac_stats)).rts_success_count));
            (*(mac_stats)).rts_failure_count = (((ev_mac_stats).rts_failure_count).wrapping_sub((*(mac_stats)).rts_failure_count));
            (*(mac_stats)).ack_failure_count = (((ev_mac_stats).ack_failure_count).wrapping_sub((*(mac_stats)).ack_failure_count));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"group id not supported\0".as_ptr()) as *const u8));
        },
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"counter stats: group rx frame count %d failed_count %d fcs_error %d tx frame count %d mac stats: rts success count %d rts fail count %d ack fail count %d\0".as_ptr()) as *const u8), (*(counter_stats)).group_received_frame_count, (*(counter_stats)).failed_count, (*(counter_stats)).fcs_error_count, (*(counter_stats)).transmitted_frame_count, (*(mac_stats)).rts_success_count, (*(mac_stats)).rts_failure_count, (*(mac_stats)).ack_failure_count);
}

// source line 662
#[inline(always)]
unsafe extern "C" fn rmm_sta_stats_response_cb(mut ev: *mut infra_cp_stats_event, mut cookie: *mut core::ffi::c_void) {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut vdev_id: u8 = 0 as u8;
    let mut index: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut pcurrent_req: *mut sRRMReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
    let mut rrm_report: *mut sSirMacRadioMeasureReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
    mac = ((__cds_get_context((((53 as i32)) as u32), ((b"rmm_sta_stats_response_cb\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        return;
    }
    index = ((((*(mac)).rrm).rrmPEContext).rrm_sta_stats).index;
    status = wlan_cp_stats_infra_cp_deregister_resp_cb((*(mac)).psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to deregister callback %d\0".as_ptr()) as *const u8), ((b"rmm_sta_stats_response_cb\0".as_ptr()) as *const u8), status);
    }
    pcurrent_req = (*((((&raw mut (((*(mac)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((index) as isize));
    if (!(!(pcurrent_req).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Current request is NULL\0".as_ptr()) as *const u8), ((b"rmm_sta_stats_response_cb\0".as_ptr()) as *const u8));
        qdf_mem_zero((((((&raw mut (((*(mac)).rrm).rrmPEContext).rrm_sta_stats)) as *mut rrm_sta_stats)) as *mut core::ffi::c_void), (((280u64)) as u32));
        return;
    }
    vdev_id = ((((*(mac)).rrm).rrmPEContext).rrm_sta_stats).vdev_id;
    session = pe_find_session_by_vdev_id(mac, vdev_id);
    if (!(!(session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Session does not exist for given vdev id %d\0".as_ptr()) as *const u8), ((b"rmm_sta_stats_response_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        rrm_cleanup(mac, ((((*(mac)).rrm).rrmPEContext).rrm_sta_stats).index);
        return;
    }
    rrm_report = (((&raw mut ((((*(mac)).rrm).rrmPEContext).rrm_sta_stats).rrm_report)) as *mut sSirMacRadioMeasureReport);
    rrm_update_mac_cp_stats(ev, mac);
    { let __lp = ((&raw mut ((((*(mac)).rrm).rrmPEContext).rrm_sta_stats).rrm_sta_stats_res_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if ((((((((((*(mac)).rrm).rrmPEContext).rrm_sta_stats).rrm_sta_stats_res_count) as i32)) == ((2 as i32)))) || ((!(((((*(rrm_report)).report).statistics_report).meas_duration) != 0)))) {
        lim_send_radio_measure_report_action_frame(mac, (*(pcurrent_req)).dialog_token, (((1 as i32)) as u8), ((1 as i32)) != 0, (((&raw mut ((((*(mac)).rrm).rrmPEContext).rrm_sta_stats).rrm_report)) as *mut sSirMacRadioMeasureReport), (((&raw mut ((((*(mac)).rrm).rrmPEContext).rrm_sta_stats).peer)) as *mut u8), session);
        rrm_cleanup(mac, index);
    }
}

// source line 723
unsafe extern "C" fn rrm_update_vdev_stats(mut rrm_report: *mut sSirMacRadioMeasureReport, mut vdev_id: u8) -> u32 {
    let mut stats: *mut cdp_vdev_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_vdev_stats);
    let mut status: u32 = 0 as u32;
    let mut counter_stats: *mut counter_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut counter_stats);
    let mut mac_stats: *mut mac_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_stats);
    counter_stats = (((&raw mut ((((*(rrm_report)).report).statistics_report).group_stats).counter_stats)) as *mut counter_stats);
    mac_stats = (((&raw mut ((((*(rrm_report)).report).statistics_report).group_stats).mac_stats)) as *mut mac_stats);
    stats = ((__qdf_mem_malloc((4616u64), ((b"rrm_update_vdev_stats\0".as_ptr()) as *const u8), (((735 as i32)) as u32))) as *mut cdp_vdev_stats);
    if (!(!(stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = ((cdp_host_get_vdev_stats(((__cds_get_context((((71 as i32)) as u32), ((b"rrm_update_vdev_stats\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), vdev_id, stats, ((1 as i32)) != 0)) as u32);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get stats %d\0".as_ptr()) as *const u8), ((b"rrm_update_vdev_stats\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((stats) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"counter stats count: fragment (tx: %d rx: %d) group tx: %llu mac stats count: retry : %d multiple retry: %d frame duplicate %d\0".as_ptr()) as *const u8), ((*(stats)).tx).fragment_count, ((*(stats)).rx).fragment_count, (((*(stats)).tx).mcast).num, ((*(stats)).tx).retry_count, ((*(stats)).tx).multiple_retry_count, ((*(stats)).rx).duplicate_count);
    match (((((((*(rrm_report)).report).statistics_report).group_id) as i32)) as i128) {
        0 => '__kf_sw_1: {
            (*(counter_stats)).transmitted_fragment_count = ((((*(stats)).tx).fragment_count).wrapping_sub((*(counter_stats)).transmitted_fragment_count));
            (*(counter_stats)).received_fragment_count = ((((*(stats)).rx).fragment_count).wrapping_sub((*(counter_stats)).received_fragment_count));
            (*(counter_stats)).group_transmitted_frame_count = (((((((*(stats)).tx).mcast).num).wrapping_sub((((*(counter_stats)).group_transmitted_frame_count) as u64)))) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(mac_stats)).retry_count = ((((*(stats)).tx).retry_count).wrapping_sub((*(mac_stats)).retry_count));
            (*(mac_stats)).multiple_retry_count = ((((*(stats)).tx).multiple_retry_count).wrapping_sub((*(mac_stats)).multiple_retry_count));
            (*(mac_stats)).frame_duplicate_count = ((((*(stats)).rx).duplicate_count).wrapping_sub((*(mac_stats)).frame_duplicate_count));
            break '__kf_sw_1;
        },
        _ => {}
    }
    __qdf_mem_free(((stats) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 783
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_send_sta_stats_req(mut mac: *mut mac_context, mut session: *mut pe_session, mut peer_mac: *mut u8) -> u32 {
    let mut info: infra_cp_stats_cmd_info = core::mem::zeroed::<infra_cp_stats_cmd_info>();
    let mut resp_cb: Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>::None);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut report: *mut sSirMacRadioMeasureReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
    '__lbl_get_stats_fail: {
        info = { let mut __init: infra_cp_stats_cmd_info = core::mem::zeroed();
__init.stats_id = (0 as u32);
__init };
        resp_cb = (Option::<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>::None);
        status = wlan_cp_stats_infra_cp_get_context((*(mac)).psoc, (((&raw mut (resp_cb))) as *mut Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>), (((&raw mut (context))) as *mut *mut core::ffi::c_void));
        if (resp_cb).is_some() {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: another request already in progress\0".as_ptr()) as *const u8), ((b"rrm_send_sta_stats_req\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        (info).request_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (info).stats_id = (((6 as i32)) as u32);
        (info).action = (0 as u32);
        (info).infra_cp_stats_resp_cb = Some(rmm_sta_stats_response_cb);
        (info).num_pdev_ids = (0 as u32);
        (info).num_vdev_ids = (((1 as i32)) as u32);
        (*((((&raw mut (info).vdev_id)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((wlan_vdev_get_id((*(session)).vdev)) as u32);
        (info).num_mac_addr_list = (((1 as i32)) as u32);
        (info).num_pdev_ids = (0 as u32);
        ((((*(mac)).rrm).rrmPEContext).rrm_sta_stats).vdev_id = wlan_vdev_get_id((*(session)).vdev);
        qdf_mem_copy((((((((((&raw mut (info).peer_mac_addr)) as *mut [u8; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut [u8; 6])) as *mut core::ffi::c_void), ((peer_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
        report = (((&raw mut ((((*(mac)).rrm).rrmPEContext).rrm_sta_stats).rrm_report)) as *mut sSirMacRadioMeasureReport);
        status = rrm_update_vdev_stats(report, wlan_vdev_get_id((*(session)).vdev));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register resp callback: %d\0".as_ptr()) as *const u8), ((b"rrm_send_sta_stats_req\0".as_ptr()) as *const u8), status);
            return status;
        }
        status = wlan_cp_stats_infra_cp_register_resp_cb((*(mac)).psoc, (((&raw mut (info))) as *mut infra_cp_stats_cmd_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register resp callback: %d\0".as_ptr()) as *const u8), ((b"rrm_send_sta_stats_req\0".as_ptr()) as *const u8), status);
            return status;
        }
        status = wlan_cp_stats_send_infra_cp_req((*(mac)).psoc, (((&raw mut (info))) as *mut infra_cp_stats_cmd_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send stats request status: %d\0".as_ptr()) as *const u8), ((b"rrm_send_sta_stats_req\0".as_ptr()) as *const u8), status);
            break '__lbl_get_stats_fail;
        }
        return (0 as u32);
    } // label: get_stats_fail
    status = wlan_cp_stats_infra_cp_deregister_resp_cb((*(mac)).psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to deregister callback %d\0".as_ptr()) as *const u8), ((b"rrm_send_sta_stats_req\0".as_ptr()) as *const u8), status);
    }
    return status;
    0 as u32
}

// source line 856
unsafe extern "C" fn rrm_get_max_meas_duration(mut mac: *mut mac_context, mut pe_session: *mut pe_session) -> u16 {
    let mut max_dur: i8 = 0 as i8;
    let mut max_meas_dur: u16 = 0 as u16;
    let mut sign: u16 = 0 as u16;
    max_dur = ((((((sRRMCaps::__bf_get_nonOperatingChanMax((((&raw mut (((*(mac)).rrm).rrmPEContext).rrmEnabledCaps)) as *const sRRMCaps))) as i32)).wrapping_sub((4 as i32)))) as i8);
    sign = (((if ((((max_dur) as i32)) < ((0 as i32))) { (1 as i32) } else { (0 as i32) })) as u16);
    max_dur = (((((1 as i64)) << (((if ((((max_dur) as i32)) < ((0 as i32))) { (((max_dur) as i32)).wrapping_neg() } else { ((max_dur) as i32) })) as u32))) as i8);
    if (!((sign) != 0)) {
        max_meas_dur = ((((((max_dur) as i32)).wrapping_mul(((((*(pe_session)).beaconParams).beaconInterval) as i32)))) as u16);
    } else {
        max_meas_dur = (({ let __a: i32 = ((((*(pe_session)).beaconParams).beaconInterval) as i32); let __b: i32 = ((max_dur) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    }
    return max_meas_dur;
}

// source line 899
unsafe extern "C" fn rrm_process_sta_stats_report_req(mut mac: *mut mac_context, mut pCurrentReq: *mut sRRMReq, mut sta_stats_req: *mut sDot11fIEMeasurementRequest, mut pe_session: *mut pe_session) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut meas_duration: u16 = (((10 as i32)) as u16);
    let mut max_meas_duration: u16 = 0 as u16;
    let mut rrm_sta_statistics: *mut rrm_sta_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rrm_sta_stats);
    max_meas_duration = rrm_get_max_meas_duration(mac, pe_session);
    if (((((((*(sta_stats_req)).measurement_request).sta_stats).meas_duration) as i32)) > ((10 as i32))) {
        meas_duration = (((*(sta_stats_req)).measurement_request).sta_stats).meas_duration;
    }
    if ((((meas_duration) as i32)) > (((max_meas_duration) as i32))) {
        if (sDot11fIEMeasurementRequest::__bf_get_durationMandatory(((sta_stats_req) as *const sDot11fIEMeasurementRequest))) != 0 {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"Dropping the req: duration mandatory & max duration > meas duration\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        meas_duration = max_meas_duration;
    }
    if qdf_is_macaddr_broadcast((((((((&raw mut (((*(sta_stats_req)).measurement_request).sta_stats).peer_mac_addr)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Dropping req: broadcast address not supported\0".as_ptr()) as *const u8), ((b"rrm_process_sta_stats_report_req\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    rrm_sta_statistics = (((&raw mut (((*(mac)).rrm).rrmPEContext).rrm_sta_stats)) as *mut rrm_sta_stats);
    ((*(rrm_sta_statistics)).rrm_report).token = (*(pCurrentReq)).token;
    ((*(rrm_sta_statistics)).rrm_report).r#type = (*(pCurrentReq)).r#type;
    ((*(rrm_sta_statistics)).rrm_report).refused = (0 as u8);
    ((*(rrm_sta_statistics)).rrm_report).incapable = (0 as u8);
    ((((*(rrm_sta_statistics)).rrm_report).report).statistics_report).group_id = (((*(sta_stats_req)).measurement_request).sta_stats).group_identity;
    ((((*(rrm_sta_statistics)).rrm_report).report).statistics_report).meas_duration = meas_duration;
    __qdf_trace_noop((((53 as i32)) as u32), ((b"sta stats req vdev :%d, meas_dur:%d, max_dur:%d group id %d\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32), ((meas_duration) as i32), ((max_meas_duration) as i32), (((((*(sta_stats_req)).measurement_request).sta_stats).group_identity) as i32));
    match (((((((*(sta_stats_req)).measurement_request).sta_stats).group_identity) as i32)) as i128) {
        0 | 1 => '__kf_sw_1: {
            status = rrm_send_sta_stats_req(mac, pe_session, (((&raw mut (((*(sta_stats_req)).measurement_request).sta_stats).peer_mac_addr)) as *mut u8));
            if (!((((0 as u32)) == (status)))) {
                return (((2 as i32)) as u32);
            }
            ((((*(mac)).lim).lim_timers).rrm_sta_stats_resp_timer).sessionId = (((*(pe_session)).peSessionId) as u8);
            tx_timer_change((((&raw mut (((*(mac)).lim).lim_timers).rrm_sta_stats_resp_timer)) as *mut TX_TIMER_STRUCT), (({ let __a: i32 = ((meas_duration) as i32); let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64), (0 as u64));
            if ((tx_timer_activate((((&raw mut (((*(mac)).lim).lim_timers).rrm_sta_stats_resp_timer)) as *mut TX_TIMER_STRUCT))) != ((0 as u32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to start sta stats timer\0".as_ptr()) as *const u8), ((b"rrm_process_sta_stats_report_req\0".as_ptr()) as *const u8));
                return (((2 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"group id %d not supported\0".as_ptr()) as *const u8), (((((*(sta_stats_req)).measurement_request).sta_stats).group_identity) as i32));
            return (((1 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_process_rrm_sta_stats_request_failure(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut peer: *mut u8, mut status: u32, mut index: u8) {
    let mut p_report: *mut sSirMacRadioMeasureReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
    let mut p_current_req: *mut sRRMReq = (*((((&raw mut (((*(mac)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((index) as isize));
    if (!(!(p_current_req).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Current request is NULL\0".as_ptr()) as *const u8), ((b"rrm_process_rrm_sta_stats_request_failure\0".as_ptr()) as *const u8));
        return;
    }
    p_report = ((__qdf_mem_malloc((264u64), ((b"rrm_process_rrm_sta_stats_request_failure\0".as_ptr()) as *const u8), (((995 as i32)) as u32))) as *mut sSirMacRadioMeasureReport);
    if (!(!(p_report).is_null())) {
        return;
    }
    (*(p_report)).token = (*(p_current_req)).token;
    (*(p_report)).r#type = (((7 as i32)) as u8);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Measurement index:%d status %d token %d\0".as_ptr()) as *const u8), ((index) as i32), status, (((*(p_report)).token) as i32));
    match ((status) as i128) {
        3 | 2 => '__kf_sw_1: {
            (*(p_report)).refused = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(p_report)).incapable = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid RRM status, failed to send report\0".as_ptr()) as *const u8), ((b"rrm_process_rrm_sta_stats_request_failure\0".as_ptr()) as *const u8));
            __qdf_mem_free(((p_report) as *mut core::ffi::c_void));
            return;
        },
    }
    lim_send_radio_measure_report_action_frame(mac, (*(p_current_req)).dialog_token, (((1 as i32)) as u8), ((1 as i32)) != 0, p_report, peer, pe_session);
    __qdf_mem_free(((p_report) as *mut core::ffi::c_void));
}

// source line 1038
unsafe extern "C" fn rrm_check_other_sta_sats_req_in_progress(mut rrm_req: *mut sDot11fRadioMeasurementRequest) -> bool {
    let mut count: u8 = (0 as u8);
    let mut i: u8 = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((i) as isize))).measurement_type) as i32)) == ((7 as i32))) {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
            if ((((count) as i32)) > ((1 as i32))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1066
unsafe extern "C" fn rrm_process_sta_stats_req(mut mac: *mut mac_context, mut peer: *mut u8, mut session_entry: *mut pe_session, mut radiomes_report: *mut *mut sSirMacRadioMeasureReport, mut rrm_req: *mut sDot11fRadioMeasurementRequest, mut num_report: *mut u8, mut index: i32) -> u32 {
    let mut rrm_status: u32 = 0 as u32;
    let mut curr_req: *mut sRRMReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
    let mut status: u32 = 0 as u32;
    '__lbl_failure: {
        rrm_status = (0 as u32);
        status = (0 as u32);
        if ((index) >= ((5 as i32))) {
            status = rrm_reject_req(radiomes_report, rrm_req, num_report, ((index) as u8), ((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset(((0 as i32)) as isize))).measurement_type);
            return status;
        }
        if rrm_check_other_sta_sats_req_in_progress(rrm_req) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"another sta stats request already in progress\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        curr_req = ((__qdf_mem_malloc((304u64), ((b"rrm_process_sta_stats_req\0".as_ptr()) as *const u8), (((1090 as i32)) as u32))) as *mut sRRMReq);
        if (!(!(curr_req).is_null())) {
            (*((((&raw mut (((*(mac)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((index) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
            qdf_mem_zero((((((&raw mut (((*(mac)).rrm).rrmPEContext).rrm_sta_stats)) as *mut rrm_sta_stats)) as *mut core::ffi::c_void), (((280u64)) as u32));
            return (((2 as i32)) as u32);
        }
        (*(curr_req)).dialog_token = ((*(rrm_req)).DialogToken).token;
        (*(curr_req)).token = ((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((index) as isize))).measurement_token;
        (*(curr_req)).measurement_idx = ((index) as u8);
        (*(curr_req)).r#type = ((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((index) as isize))).measurement_type;
        qdf_mem_set((((((&raw mut (((*(mac)).rrm).rrmPEContext).rrm_sta_stats)) as *mut rrm_sta_stats)) as *mut core::ffi::c_void), (((280u64)) as u32), (0 as u32));
        ((((*(mac)).rrm).rrmPEContext).rrm_sta_stats).index = ((index) as u8);
        (*((((&raw mut (((*(mac)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((index) as isize)) = curr_req;
        { let __lp = ((&raw mut (((*(mac)).rrm).rrmPEContext).num_active_request)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        qdf_mem_copy((((((&raw mut ((((*(mac)).rrm).rrmPEContext).rrm_sta_stats).peer)) as *mut u8)) as *mut core::ffi::c_void), ((peer) as *const core::ffi::c_void), (((6 as i32)) as u32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Processing sta stats Report req %d num_active_req:%d\0".as_ptr()) as *const u8), index, (((((*(mac)).rrm).rrmPEContext).num_active_request) as i32));
        rrm_status = rrm_process_sta_stats_report_req(mac, curr_req, (((((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((index) as isize))) as *mut sDot11fIEMeasurementRequest), session_entry);
        if (((0 as u32)) != (rrm_status)) {
            break '__lbl_failure;
        }
        return (0 as u32);
    } // label: failure
    rrm_process_rrm_sta_stats_request_failure(mac, session_entry, peer, rrm_status, ((index) as u8));
    rrm_cleanup(mac, ((index) as u8));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 1143
unsafe extern "C" fn rrm_process_beacon_report_req(mut mac: *mut mac_context, mut pCurrentReq: *mut sRRMReq, mut pBeaconReq: *mut sDot11fIEMeasurementRequest, mut pe_session: *mut pe_session) -> u32 {
    let mut mmh_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut psbrr: *mut sSirBeaconReportReqInd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirBeaconReportReqInd);
    let mut num_rpt: u8 = 0 as u8;
    let mut idx_rpt: u8 = 0 as u8;
    let mut measDuration: u16 = 0 as u16;
    let mut maxMeasduration: u16 = 0 as u16;
    let mut ie_ap_chan_rpt: *mut sDot11fIEAPChannelReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEAPChannelReport);
    let mut tmp_idx: u8 = 0 as u8;
    let mut buf_left: u8 = 0 as u8;
    let mut buf_cons: u8 = 0 as u8;
    let mut ch_ctr: u16 = (0 as u16);
    let mut ch_buf: [u8; 45] = core::mem::zeroed::<[u8; 45]>();
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut country: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut req_mode: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe_session is NULL\0".as_ptr()) as *const u8), ((b"rrm_process_beacon_report_req\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    if ((((wlan_policy_mgr_get_ll_lt_sap_vdev_id((*(mac)).psoc)) as i32)) != ((255 as i32))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"RX: [802.11 BCN_RPT] reject req as ll_lt_sap is present\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    if (((((((((*(pBeaconReq)).measurement_request).Beacon).rrm_reporting).present) as i32)) != 0) && (((((((((*(pBeaconReq)).measurement_request).Beacon).rrm_reporting).reporting_condition) as i32)) != ((0 as i32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"RX: [802.11 BCN_RPT] Dropping req: Reporting condition included is not zero\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    maxMeasduration = rrm_get_max_meas_duration(mac, pe_session);
    if (((((((*(pBeaconReq)).measurement_request).Beacon).meas_mode) as i32)) == ((0 as i32))) {
        { let __old = maxMeasduration; let __nv = __old.wrapping_add((((10 as i32)) as u16)); maxMeasduration = __nv; __nv };
    }
    measDuration = (((*(pBeaconReq)).measurement_request).Beacon).meas_duration;
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((53 as i32)) as u32), (((4 as i32)) as u32), ((b"RX: [802.11 BCN_RPT] seq:%d SSID:%.*s BSSID:%pM Token:%d op_class:%d ch:%d meas_mode:%d meas_duration:%d max_meas_dur: %d\0".as_ptr()) as *const u8), (((((*(mac)).rrm).rrmPEContext).prev_rrm_report_seq_num) as i32), ((((((*(pBeaconReq)).measurement_request).Beacon).SSID).num_ssid) as i32), (((&raw mut ((((*(pBeaconReq)).measurement_request).Beacon).SSID).ssid)) as *mut u8), (((&raw mut (((*(pBeaconReq)).measurement_request).Beacon).BSSID)) as *mut u8), (((*(pBeaconReq)).measurement_token) as i32), (((((*(pBeaconReq)).measurement_request).Beacon).regClass) as i32), (((((*(pBeaconReq)).measurement_request).Beacon).channel) as i32), (((((*(pBeaconReq)).measurement_request).Beacon).meas_mode) as i32), ((measDuration) as i32), ((maxMeasduration) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    req_mode = ((((((((((((sDot11fIEMeasurementRequest::__bf_get_parallel(((pBeaconReq) as *const sDot11fIEMeasurementRequest))) as i32)) | (((((sDot11fIEMeasurementRequest::__bf_get_enable(((pBeaconReq) as *const sDot11fIEMeasurementRequest))) as i32)) << (((1 as i32)) as u32))))) | (((((sDot11fIEMeasurementRequest::__bf_get_request(((pBeaconReq) as *const sDot11fIEMeasurementRequest))) as i32)) << (((2 as i32)) as u32))))) | (((((sDot11fIEMeasurementRequest::__bf_get_report(((pBeaconReq) as *const sDot11fIEMeasurementRequest))) as i32)) << (((3 as i32)) as u32))))) | (((((sDot11fIEMeasurementRequest::__bf_get_durationMandatory(((pBeaconReq) as *const sDot11fIEMeasurementRequest))) as i32)) << (((4 as i32)) as u32))))) as u8);
    wlan_diag_log_beacon_rpt_req_event((*(pBeaconReq)).measurement_token, (((*(pBeaconReq)).measurement_request).Beacon).meas_mode, (((*(pBeaconReq)).measurement_request).Beacon).regClass, (((*(pBeaconReq)).measurement_request).Beacon).channel, req_mode, ((measDuration) as u32), pe_session);
    if ((((((measDuration) as i32)) == ((0 as i32)))) && ((((((((*(pBeaconReq)).measurement_request).Beacon).meas_mode) as i32)) != ((2 as i32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"RX: [802.11 BCN_RPT] Invalid measurement duration\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    if ((((maxMeasduration) as i32)) < (((measDuration) as i32))) {
        if (sDot11fIEMeasurementRequest::__bf_get_durationMandatory(((pBeaconReq) as *const sDot11fIEMeasurementRequest))) != 0 {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"RX: [802.11 BCN_RPT] Dropping the req: duration mandatory & maxduration > measduration\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        measDuration = maxMeasduration;
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"measurement duration %d\0".as_ptr()) as *const u8), ((measDuration) as i32));
    (((*(pCurrentReq)).request).Beacon).reportingDetail = (((if (((((((*(pBeaconReq)).measurement_request).Beacon).BcnReportingDetail).present) as i32)) != 0 { ((((((*(pBeaconReq)).measurement_request).Beacon).BcnReportingDetail).reportingDetail) as i32) } else { (2 as i32) })) as u8);
    if (((((*(pBeaconReq)).measurement_request).Beacon).last_beacon_report_indication).present) != 0 {
        (((*(pCurrentReq)).request).Beacon).last_beacon_report_indication = ((((*(pBeaconReq)).measurement_request).Beacon).last_beacon_report_indication).last_fragment;
        __qdf_trace_noop((((53 as i32)) as u32), ((b"RX: [802.11 BCN_RPT] Last Bcn Report in the req: %d\0".as_ptr()) as *const u8), (((((*(pCurrentReq)).request).Beacon).last_beacon_report_indication) as i32));
    } else {
        (((*(pCurrentReq)).request).Beacon).last_beacon_report_indication = (0 as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"RX: [802.11 BCN_RPT] Last Bcn rpt ind not present\0".as_ptr()) as *const u8));
    }
    if (((((*(pBeaconReq)).measurement_request).Beacon).RequestedInfo).present) != 0 {
        if (!((((((*(pBeaconReq)).measurement_request).Beacon).RequestedInfo).num_requested_eids) != 0)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"RX: [802.11 BCN_RPT]: Requested num of EID is 0\0".as_ptr()) as *const u8));
            return (((3 as i32)) as u32);
        }
        ((((*(pCurrentReq)).request).Beacon).reqIes).pElementIds = ((__qdf_mem_malloc((((1u64)).wrapping_mul(((((((*(pBeaconReq)).measurement_request).Beacon).RequestedInfo).num_requested_eids) as u64))), ((b"rrm_process_beacon_report_req\0".as_ptr()) as *const u8), (((1256 as i32)) as u32))) as *mut u8);
        if (!(!(((((*(pCurrentReq)).request).Beacon).reqIes).pElementIds).is_null())) {
            return (((3 as i32)) as u32);
        }
        ((((*(pCurrentReq)).request).Beacon).reqIes).num = ((((*(pBeaconReq)).measurement_request).Beacon).RequestedInfo).num_requested_eids;
        qdf_mem_copy(((((((*(pCurrentReq)).request).Beacon).reqIes).pElementIds) as *mut core::ffi::c_void), (((((&raw mut ((((*(pBeaconReq)).measurement_request).Beacon).RequestedInfo).requested_eids)) as *mut u8)) as *const core::ffi::c_void), ((((((*(pCurrentReq)).request).Beacon).reqIes).num) as u32));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((((((*(pCurrentReq)).request).Beacon).reqIes).num) as i32)))) { break '__kf_loop_1; }
                __qdf_trace_noop((((53 as i32)) as u32), ((b"RX: [802.11 BCN_RPT]:Requested EID is %d\0".as_ptr()) as *const u8), (((*((((&raw mut ((((*(pBeaconReq)).measurement_request).Beacon).RequestedInfo).requested_eids)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
            }
        }
    }
    if (((((*(pBeaconReq)).measurement_request).Beacon).ExtRequestedInfo).present) != 0 {
        if (!((((((*(pBeaconReq)).measurement_request).Beacon).ExtRequestedInfo).num_req_element_id_ext) != 0)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX: [802.11 BCN_RPT]: Requested num of Extn EID is 0\0".as_ptr()) as *const u8), ((b"rrm_process_beacon_report_req\0".as_ptr()) as *const u8));
            return (((3 as i32)) as u32);
        }
        if ((((((((*(pBeaconReq)).measurement_request).Beacon).ExtRequestedInfo).req_element_id) as i32)) != ((255 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX: [802.11 BCN_RPT]: Extn Element ID is not 0xFF\0".as_ptr()) as *const u8), ((b"rrm_process_beacon_report_req\0".as_ptr()) as *const u8));
            return (((3 as i32)) as u32);
        }
        (((((*(pCurrentReq)).request).Beacon).reqIes).ext_info).eid = ((((*(pBeaconReq)).measurement_request).Beacon).ExtRequestedInfo).req_element_id;
        (((((*(pCurrentReq)).request).Beacon).reqIes).ext_info).num_eid_ext = ((((*(pBeaconReq)).measurement_request).Beacon).ExtRequestedInfo).num_req_element_id_ext;
        qdf_mem_copy((((((&raw mut (((((*(pCurrentReq)).request).Beacon).reqIes).ext_info).eid_ext)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((((*(pBeaconReq)).measurement_request).Beacon).ExtRequestedInfo).req_element_id_ext)) as *mut u8)) as *const core::ffi::c_void), (((((((*(pCurrentReq)).request).Beacon).reqIes).ext_info).num_eid_ext) as u32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"RX: [802.11 BCN_RPT]: EID is %d\0".as_ptr()) as *const u8), (((((((*(pCurrentReq)).request).Beacon).reqIes).ext_info).eid) as i32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"RX: [802.11 BCN_RPT]:Num of Extn EID is %d\0".as_ptr()) as *const u8), (((((((*(pCurrentReq)).request).Beacon).reqIes).ext_info).num_eid_ext) as i32));
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((((((*(pCurrentReq)).request).Beacon).reqIes).ext_info).num_eid_ext) as i32)))) { break '__kf_loop_2; }
                __qdf_trace_noop((((53 as i32)) as u32), ((b"RX: [802.11 BCN_RPT]:Requested Extn EID is %d\0".as_ptr()) as *const u8), (((*((((&raw mut ((((*(pBeaconReq)).measurement_request).Beacon).ExtRequestedInfo).req_element_id_ext)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
            }
        }
    }
    psbrr = ((__qdf_mem_malloc((132u64), ((b"rrm_process_beacon_report_req\0".as_ptr()) as *const u8), (((1300 as i32)) as u32))) as *mut sSirBeaconReportReqInd);
    if (!(!(psbrr).is_null())) {
        return (((3 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(psbrr)).bssId)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    (*(psbrr)).messageType = (((5165 as i32)) as u16);
    (*(psbrr)).length = (((132u64)) as u16);
    (*(psbrr)).uDialogToken = (((*(pBeaconReq)).measurement_token) as u16);
    (*(psbrr)).msgSource = (((2 as i32)) as u32);
    (*(psbrr)).randomizationInterval = (({ let __a: i32 = (((((((*(pBeaconReq)).measurement_request).Beacon).randomization) as i32)) << (((10 as i32)) as u32)); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*(psbrr)).measurement_idx = (*(pCurrentReq)).measurement_idx;
    if (((!(wlan_reg_is_6ghz_supported((*(mac)).psoc)))) && ((((wlan_reg_is_6ghz_op_class((*(mac)).pdev, (((*(pBeaconReq)).measurement_request).Beacon).regClass)) as i32)) != 0)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"RX: [802.11 BCN_RPT] Ch belongs to 6 ghz spectrum, abort\0".as_ptr()) as *const u8));
        __qdf_mem_free(((psbrr) as *mut core::ffi::c_void));
        return (((3 as i32)) as u32);
    }
    rrm_get_country_code_from_connected_profile(mac, pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session)), (((&raw mut (country))) as *mut u8));
    ((*(psbrr)).channel_info).chan_num = (((*(pBeaconReq)).measurement_request).Beacon).channel;
    ((*(psbrr)).channel_info).reg_class = (((*(pBeaconReq)).measurement_request).Beacon).regClass;
    if (((((((*(psbrr)).channel_info).chan_num) as i32)) != 0) && (((((((*(psbrr)).channel_info).chan_num) as i32)) != ((255 as i32))))) {
        ((*(psbrr)).channel_info).chan_freq = wlan_reg_country_chan_opclass_to_freq((*(mac)).pdev, (((&raw mut (country))) as *mut u8), ((*(psbrr)).channel_info).chan_num, ((*(psbrr)).channel_info).reg_class, ((0 as i32)) != 0);
        if (!((((*(psbrr)).channel_info).chan_freq) != 0)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"invalid ch freq, chan_num %d\0".as_ptr()) as *const u8), ((((*(psbrr)).channel_info).chan_num) as i32));
            __qdf_mem_free(((psbrr) as *mut core::ffi::c_void));
            return (((3 as i32)) as u32);
        }
    } else {
        ((*(psbrr)).channel_info).chan_freq = (0 as u32);
    }
    __qdf_trace_noop((((52 as i32)) as u32), ((b"opclass %d, ch %d freq %d AP's country code %c%c 0x%x index:%d\0".as_ptr()) as *const u8), ((((*(psbrr)).channel_info).reg_class) as i32), ((((*(psbrr)).channel_info).chan_num) as i32), ((*(psbrr)).channel_info).chan_freq, (((*((((&raw mut (country))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (country))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (country))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(psbrr)).measurement_idx) as i32));
    (*((((&raw mut (*(psbrr)).measurementDuration)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = measDuration;
    (*((((&raw mut (*(psbrr)).fMeasurementtype)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((*(pBeaconReq)).measurement_request).Beacon).meas_mode;
    qdf_mem_copy((((((&raw mut (*(psbrr)).macaddrBssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(pBeaconReq)).measurement_request).Beacon).BSSID)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    if (((((*(pBeaconReq)).measurement_request).Beacon).SSID).present) != 0 {
        ((*(psbrr)).ssId).length = ((((*(pBeaconReq)).measurement_request).Beacon).SSID).num_ssid;
        qdf_mem_copy((((((&raw mut ((*(psbrr)).ssId).ssId)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((((*(pBeaconReq)).measurement_request).Beacon).SSID).ssid)) as *mut u8)) as *const core::ffi::c_void), ((((*(psbrr)).ssId).length) as u32));
    }
    (*(pCurrentReq)).token = (*(pBeaconReq)).measurement_token;
    num_rpt = (((((*(pBeaconReq)).measurement_request).Beacon).num_APChannelReport) as u8);
    {
        idx_rpt = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = idx_rpt; let __nv = (__old).wrapping_add(1); idx_rpt = __nv; __old }; }
            if !(((((idx_rpt) as i32)) < (((num_rpt) as i32)))) { break '__kf_loop_3; }
            ie_ap_chan_rpt = (((((((&raw mut (((*(pBeaconReq)).measurement_request).Beacon).APChannelReport)) as *mut sDot11fIEAPChannelReport)).wrapping_offset((idx_rpt) as isize))) as *mut sDot11fIEAPChannelReport);
            {
                tmp_idx = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = tmp_idx; let __nv = (__old).wrapping_add(1); tmp_idx = __nv; __old }; }
                    if !(((((tmp_idx) as i32)) < ((((*(ie_ap_chan_rpt)).num_channelList) as i32)))) { break '__kf_loop_4; }
                    if (((!(wlan_reg_is_6ghz_supported((*(mac)).psoc)))) && ((((wlan_reg_is_6ghz_op_class((*(mac)).pdev, (*(ie_ap_chan_rpt)).regulatoryClass)) as i32)) != 0)) {
                        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"RX: [802.11 BCN_RPT] Ch belongs to 6 ghz spectrum, abort\0".as_ptr()) as *const u8));
                        __qdf_mem_free(((psbrr) as *mut core::ffi::c_void));
                        return (((3 as i32)) as u32);
                    }
                    (*((((&raw mut ((*(psbrr)).channel_list).chan_freq_lst)) as *mut u32)).wrapping_offset(({ let __old = ch_ctr; let __nv = (__old).wrapping_add(1); ch_ctr = __nv; __old }) as isize)) = wlan_reg_country_chan_opclass_to_freq((*(mac)).pdev, (((&raw mut (country))) as *mut u8), (*((((&raw mut (*(ie_ap_chan_rpt)).channelList)) as *mut u8)).wrapping_offset((tmp_idx) as isize)), (*(ie_ap_chan_rpt)).regulatoryClass, ((1 as i32)) != 0);
                    if ((((ch_ctr) as u64)) >= ((8 as u64))) {
                        break '__kf_loop_4;
                    }
                }
            }
            if ((((ch_ctr) as u64)) >= ((8 as u64))) {
                break '__kf_loop_3;
            }
        }
    }
    ((*(psbrr)).channel_list).num_channels = ((ch_ctr) as u8);
    buf_left = (((45u64)) as u8);
    tmp_buf = (((&raw mut (ch_buf))) as *mut u8);
    {
        idx_rpt = (0 as u8);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = idx_rpt; let __nv = (__old).wrapping_add(1); idx_rpt = __nv; __old }; }
            if !(((((idx_rpt) as i32)) < (((ch_ctr) as i32)))) { break '__kf_loop_5; }
            buf_cons = ((snprintf(tmp_buf, ((buf_left) as u64), ((b"%d \0".as_ptr()) as *const u8), (*((((&raw mut ((*(psbrr)).channel_list).chan_freq_lst)) as *mut u32)).wrapping_offset((idx_rpt) as isize)))) as u8);
            { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u8)); buf_left = __nv; __nv };
            { let __old = tmp_buf; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); tmp_buf = __nv; __nv };
        }
    }
    if (ch_ctr) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((4 as i32)) as u32), ((b"RX: [802.11 BCN_RPT] Ch-list:%s\0".as_ptr()) as *const u8), (((&raw mut (ch_buf))) as *mut u8));
    }
    (mmh_msg).r#type = (((5165 as i32)) as u16);
    (mmh_msg).bodyptr = ((psbrr) as *mut core::ffi::c_void);
    {
    }
    lim_sys_process_mmh_msg_api(mac, (((&raw mut (mmh_msg))) as *mut scheduler_msg));
    return (0 as u32);
}

// source line 1423
unsafe extern "C" fn rrm_check_ml_ie(mut ies: *mut u8, mut len: u16, mut mlie_copy_len: *mut u8) -> *mut u8 {
    let mut ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ml_ie_total_len: u64 = 0 as u64;
    let mut mlie_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ml_common_info_length: u8 = 0 as u8;
    let mut ml_bv_ie_len: u8 = 0 as u8;
    '__lbl_end: {
        ml_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ml_ie_total_len = (0 as u64);
        mlie_copy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ml_common_info_length = (0 as u8);
        ml_bv_ie_len = (0 as u8);
        util_find_mlie(ies, ((len) as u64), (((&raw mut (ml_ie))) as *mut *mut u8), (((&raw mut (ml_ie_total_len))) as *mut u64));
        if (!(!(ml_ie).is_null())) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"[802.11 BCN_RPT]: Not ML AP total_len:%d\0".as_ptr()) as *const u8), ((len) as i32));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        __qdf_trace_noop((((143 as i32)) as u32), ((b"[802.11 BCN_RPT]: ML IE is present ml_ie_total_len:%zu\0".as_ptr()) as *const u8), ml_ie_total_len);
        util_get_mlie_common_info_len(ml_ie, ml_ie_total_len, (((&raw mut (ml_common_info_length))) as *mut u8));
        if ((((ml_common_info_length) as u64)) > (ml_ie_total_len)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Common info length greater than mlie length %du %zu\0".as_ptr()) as *const u8), ((b"rrm_check_ml_ie\0".as_ptr()) as *const u8), ((ml_common_info_length) as i32), ml_ie_total_len);
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        ml_bv_ie_len = (((((5u64)).wrapping_add(((ml_common_info_length) as u64)))) as u8);
        if (ml_bv_ie_len) != 0 {
            mlie_copy = ((__qdf_mem_malloc(((ml_bv_ie_len) as u64), ((b"rrm_check_ml_ie\0".as_ptr()) as *const u8), (((1451 as i32)) as u32))) as *mut u8);
            if (!(!(mlie_copy).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed\0".as_ptr()) as *const u8), ((b"rrm_check_ml_ie\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            qdf_mem_copy(((mlie_copy) as *mut core::ffi::c_void), ((ml_ie) as *const core::ffi::c_void), ((ml_bv_ie_len) as u32));
            (*(mlie_copy).wrapping_offset(((1 as i32)) as isize)) = ((((((ml_bv_ie_len) as u64)).wrapping_sub((2u64)))) as u8);
            (*(mlie_copy_len)) = ml_bv_ie_len;
        }
    } // label: end
    return mlie_copy;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 1466
unsafe extern "C" fn rrm_copy_ml_ie(mut eid: u8, mut extn_eid: u8, mut ml_ie: *mut u8, mut ml_len: u16, mut pIes: *mut u8) -> bool {
    if ((((((((eid) as i32)) == ((255 as i32)))) || ((!((eid) != 0))))) && (((((extn_eid) as i32)) == ((107 as i32))))) {
        if ((((!(ml_ie).is_null()) && ((((ml_len) as i32)) != 0))) && (!(pIes).is_null())) {
            qdf_mem_copy(((pIes) as *mut core::ffi::c_void), ((ml_ie) as *const core::ffi::c_void), ((ml_len) as u32));
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Dump ML IE:\0".as_ptr()) as *const u8));
            qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), ((ml_ie) as *mut core::ffi::c_void), ((ml_len) as i32));
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1515
unsafe extern "C" fn rrm_fill_beacon_ies(mut mac: *mut mac_context, mut pIes: *mut u8, mut pNumIes: *mut u8, mut pIesMaxSize: u8, mut eids: *mut u8, mut numEids: u8, mut eid: u8, mut extn_eids: *mut u8, mut extn_eids_count: u8, mut start_offset: u16, mut bss_desc: *mut bss_description) -> u16 {
    let mut pBcnIes: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u8 = 0 as u8;
    let mut BcnNumIes: u16 = 0 as u16;
    let mut total_ies_len: u16 = 0 as u16;
    let mut len: u16 = 0 as u16;
    let mut rem_len: u16 = (0 as u16);
    let mut num_eids: u8 = (0 as u8);
    let mut ml_len: u8 = (0 as u8);
    let mut ml_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((((!(!(pIes).is_null()))) || ((!(!(pNumIes).is_null()))))) || ((!(!(bss_desc).is_null())))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameters\0".as_ptr()) as *const u8), ((b"rrm_fill_beacon_ies\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    num_eids = (((if (!(!(eids).is_null())) { (0 as i32) } else { ((numEids) as i32) })) as u8);
    { let __old = num_eids; let __nv = __old.wrapping_add((((if (!(!(extn_eids).is_null())) { (0 as i32) } else { ((extn_eids_count) as i32) })) as u8)); num_eids = __nv; __nv };
    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extn_eids_count %d\0".as_ptr()) as *const u8), ((b"rrm_fill_beacon_ies\0".as_ptr()) as *const u8), ((extn_eids_count) as i32));
    total_ies_len = (((((((((*(bss_desc)).length) as u64)).wrapping_add((2u64)))).wrapping_sub(((((104usize) as *mut [u32; 0])) as u64)))) as u16);
    BcnNumIes = total_ies_len;
    if ((((start_offset) as i32)) > (((BcnNumIes) as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid start offset %d Bcn IE len %d\0".as_ptr()) as *const u8), ((b"rrm_fill_beacon_ies\0".as_ptr()) as *const u8), ((start_offset) as i32), ((total_ies_len) as i32));
        return (0 as u16);
    }
    pBcnIes = (((((((((&raw mut (*(bss_desc)).ieFields)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8);
    ml_copy = rrm_check_ml_ie(pBcnIes, total_ies_len, (((&raw mut (ml_len))) as *mut u8));
    { let __old = pBcnIes; let __nv = __old.wrapping_offset((((start_offset) as i32)) as isize); pBcnIes = __nv; __nv };
    BcnNumIes = ((((((BcnNumIes) as i32)).wrapping_sub(((start_offset) as i32)))) as u16);
    (*(pNumIes)) = (0 as u8);
    if ((((start_offset) as i32)) == ((0 as i32))) {
        (*(((pIes) as *mut u32))) = (*((((&raw mut (*(bss_desc)).timeStamp)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        { let __lp = (pNumIes) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((4u64)) as u8)); *__lp = __nv; __nv };
        { let __old = pIes; let __nv = __old.wrapping_offset(((4u64)) as isize); pIes = __nv; __nv };
        (*(((pIes) as *mut u32))) = (*((((&raw mut (*(bss_desc)).timeStamp)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        { let __lp = (pNumIes) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((4u64)) as u8)); *__lp = __nv; __nv };
        { let __old = pIes; let __nv = __old.wrapping_offset(((4u64)) as isize); pIes = __nv; __nv };
        (*(((pIes) as *mut u16))) = (*(bss_desc)).beaconInterval;
        { let __lp = (pNumIes) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((2u64)) as u8)); *__lp = __nv; __nv };
        { let __old = pIes; let __nv = __old.wrapping_offset(((2u64)) as isize); pIes = __nv; __nv };
        (*(((pIes) as *mut u16))) = (*(bss_desc)).capabilityInfo;
        { let __lp = (pNumIes) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((2u64)) as u8)); *__lp = __nv; __nv };
        { let __old = pIes; let __nv = __old.wrapping_offset(((2u64)) as isize); pIes = __nv; __nv };
    }
    '__kf_loop_1: while ((((BcnNumIes) as i32)) >= ((2 as i32))) {
        len = (((*((pBcnIes).wrapping_offset(((1 as i32)) as isize)))) as u16);
        { let __old = len; let __nv = __old.wrapping_add((((2 as i32)) as u16)); len = __nv; __nv };
        __qdf_trace_noop((((53 as i32)) as u32), ((b"EID = %d, len = %d total = %d\0".as_ptr()) as *const u8), (((*(pBcnIes))) as i32), (((*((pBcnIes).wrapping_offset(((1 as i32)) as isize)))) as i32), ((len) as i32));
        if (((((((*(pBcnIes))) as i32)) == ((255 as i32)))) && ((((((*((pBcnIes).wrapping_offset(((2 as i32)) as isize)))) as i32)) > ((0 as i32))))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Extended EID = %d\0".as_ptr()) as *const u8), (((*((pBcnIes).wrapping_offset(((2 as i32)) as isize)))) as i32));
        }
        if ((((((BcnNumIes) as i32)) < (((len) as i32)))) || (((((len) as i32)) <= ((2 as i32))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RRM: Invalid IE len:%d exp_len:%d\0".as_ptr()) as *const u8), ((b"rrm_fill_beacon_ies\0".as_ptr()) as *const u8), ((len) as i32), ((BcnNumIes) as i32));
            break '__kf_loop_1;
        }
        i = (0 as u8);
        '__kf_loop_2: loop {
            '__kf_dw_2: {
                if (((((!(!(eids).is_null()))) || ((((((*(pBcnIes))) as i32)) == ((((*(eids).wrapping_offset((i) as isize))) as i32)))))) || ((((((((*(pBcnIes))) as i32)) == (((eid) as i32)))) && (((!(extn_eids).is_null()) && ((((((*((pBcnIes).wrapping_offset(((2 as i32)) as isize)))) as i32)) == ((((*(extn_eids).wrapping_offset((i) as isize))) as i32))))))))) {
                    if (((((((*(pNumIes))) as i32)).wrapping_add(((len) as i32)))) < (((pIesMaxSize) as i32))) {
                        if rrm_copy_ml_ie((*(pBcnIes)), (*((pBcnIes).wrapping_offset(((2 as i32)) as isize))), ml_copy, ((ml_len) as u16), pIes) {
                            { let __old = pIes; let __nv = __old.wrapping_offset((((ml_len) as i32)) as isize); pIes = __nv; __nv };
                            { let __lp = (pNumIes) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((((ml_len) as i32)) as u8)); *__lp = __nv; __nv };
                            __qdf_trace_noop((((53 as i32)) as u32), ((b"ies_filled_len:%d last_filled_ie_len:%d\0".as_ptr()) as *const u8), (((*(pNumIes))) as i32), ((ml_len) as i32));
                            break '__kf_loop_2;
                        }
                        qdf_mem_copy(((pIes) as *mut core::ffi::c_void), ((pBcnIes) as *const core::ffi::c_void), ((len) as u32));
                        { let __old = pIes; let __nv = __old.wrapping_offset((((len) as i32)) as isize); pIes = __nv; __nv };
                        { let __lp = (pNumIes) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((((len) as i32)) as u8)); *__lp = __nv; __nv };
                        __qdf_trace_noop((((53 as i32)) as u32), ((b"ies_filled_len:%d last_filled_ie_len:%d\0".as_ptr()) as *const u8), (((*(pNumIes))) as i32), ((len) as i32));
                        break '__kf_loop_2;
                    }
                    rem_len = ((((((((total_ies_len) as i32)).wrapping_sub((((*(pNumIes))) as i32)))).wrapping_sub(((start_offset) as i32)))) as u16);
                    if ((((start_offset) as i32)) == ((0 as i32))) {
                        { let __old = rem_len; let __nv = __old.wrapping_add((((12 as i32)) as u16)); rem_len = __nv; __nv };
                    }
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"rem_len %d ies added %d\0".as_ptr()) as *const u8), ((rem_len) as i32), (((*(pNumIes))) as i32));
                    break '__kf_loop_2;
                }
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            }
            if !(((((i) as i32)) < (((num_eids) as i32)))) { break '__kf_loop_2; }
        }
        if (rem_len) != 0 {
            break '__kf_loop_1;
        }
        { let __old = pBcnIes; let __nv = __old.wrapping_offset((((len) as i32)) as isize); pBcnIes = __nv; __nv };
        { let __old = BcnNumIes; let __nv = __old.wrapping_sub(((((len) as i32)) as u16)); BcnNumIes = __nv; __nv };
    }
    __qdf_mem_free(((ml_copy) as *mut core::ffi::c_void));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Total length of Ies added = %d rem_len %d\0".as_ptr()) as *const u8), (((*(pNumIes))) as i32), ((rem_len) as i32));
    return rem_len;
}

// source line 1656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_process_beacon_report_xmit(mut mac_ctx: *mut mac_context, mut beacon_xmit_ind: *mut sSirBeaconReportXmitInd) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut report: *mut sSirMacRadioMeasureReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
    let mut beacon_report: *mut sSirMacBeaconReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacBeaconReport);
    let mut bss_desc: *mut bss_description = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bss_description);
    let mut curr_req: *mut sRRMReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
    let mut session_entry: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut session_id: u8 = 0 as u8;
    let mut counter: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut bss_desc_count: u8 = 0 as u8;
    let mut report_index: u8 = 0 as u8;
    let mut rem_len: u16 = 0 as u16;
    let mut offset: u16 = 0 as u16;
    let mut frag_id: u8 = 0 as u8;
    let mut num_frames: u8 = 0 as u8;
    let mut num_reports_in_frame: u8 = 0 as u8;
    let mut final_measurement_index: u8 = 0 as u8;
    let mut populated_beacon_report_size: u32 = 0 as u32;
    let mut dot11_meas_rpt_size: u32 = 0 as u32;
    let mut max_reports_in_frame: u32 = 0 as u32;
    let mut radio_meas_rpt_size: u32 = 0 as u32;
    let mut is_last_measurement_frame: bool = false;
    '__lbl_end: {
        status = (0 as u32);
        report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
        bss_desc_count = (0 as u8);
        report_index = (0 as u8);
        rem_len = (0 as u16);
        offset = (0 as u16);
        frag_id = (0 as u8);
        populated_beacon_report_size = (0 as u32);
        dot11_meas_rpt_size = (0 as u32);
        max_reports_in_frame = (0 as u32);
        radio_meas_rpt_size = (0 as u32);
        if (!(!(beacon_xmit_ind).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received beacon_xmit_ind is NULL in PE\0".as_ptr()) as *const u8), ((b"rrm_process_beacon_report_xmit\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (((((*(beacon_xmit_ind)).measurement_idx) as u64)) >= ((5 as u64))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received measurement_idx is out of range: %u - %zu\0".as_ptr()) as *const u8), ((b"rrm_process_beacon_report_xmit\0".as_ptr()) as *const u8), (((*(beacon_xmit_ind)).measurement_idx) as i32), (5 as u64));
            return (((16 as i32)) as u32);
        }
        curr_req = (*((((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset(((*(beacon_xmit_ind)).measurement_idx) as isize));
        if (!(!(curr_req).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received report xmit while there is no request pending in PE\0".as_ptr()) as *const u8), ((b"rrm_process_beacon_report_xmit\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Received beacon report xmit indication on idx:%d\0".as_ptr()) as *const u8), (((*(beacon_xmit_ind)).measurement_idx) as i32));
        if ((((((((*(beacon_xmit_ind)).numBssDesc) as i32)) != 0) || (((((*(curr_req)).sendEmptyBcnRpt) as i32)) != 0))) || (((((((((*(beacon_xmit_ind)).fMeasureDone) as i32)) != 0) && (((((((*(curr_req)).request).Beacon).last_beacon_report_indication) as i32)) != 0))) && ((((((((((*(mac_ctx)).rrm).rrmPEContext).num_active_request) as i32)).wrapping_sub((1 as i32)))) == ((0 as i32))))))) {
            (*(beacon_xmit_ind)).numBssDesc = (((if (((((*(beacon_xmit_ind)).numBssDesc) as i32)) == ((0 as i32))) { (1 as i32) } else { (((*(beacon_xmit_ind)).numBssDesc) as i32) })) as u8);
            session_entry = pe_find_session_by_bssid(mac_ctx, (((&raw mut (*(beacon_xmit_ind)).bssId)) as *mut u8), (((&raw mut (session_id))) as *mut u8));
            if (!(!(session_entry).is_null())) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TX: [802.11 BCN_RPT] Session does not exist for bssId:%pM\0".as_ptr()) as *const u8), ((b"rrm_process_beacon_report_xmit\0".as_ptr()) as *const u8), (((&raw mut (*(beacon_xmit_ind)).bssId)) as *mut u8));
                status = (((16 as i32)) as u32);
                break '__lbl_end;
            }
            report = ((__qdf_mem_malloc((8448 as u64), ((b"rrm_process_beacon_report_xmit\0".as_ptr()) as *const u8), (((1725 as i32)) as u32))) as *mut sSirMacRadioMeasureReport);
            if (!(!(report).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_end;
            }
            {
                i = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as i32)) < ((32 as i32)))) && (((((bss_desc_count) as i32)) < ((((*(beacon_xmit_ind)).numBssDesc) as i32)))))) { break '__kf_loop_1; }
                    beacon_report = (((&raw mut (((*(report).wrapping_offset((i) as isize))).report).beaconReport)) as *mut sSirMacBeaconReport);
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"TX: [802.11 BCN_RPT] report %d bss %d\0".as_ptr()) as *const u8), ((i) as i32), ((bss_desc_count) as i32));
                    bss_desc = (*((((&raw mut (*(beacon_xmit_ind)).pBssDescription)) as *mut *mut bss_description)).wrapping_offset((bss_desc_count) as isize));
                    ((*(report).wrapping_offset((i) as isize))).token = (((*(beacon_xmit_ind)).uDialogToken) as u8);
                    ((*(report).wrapping_offset((i) as isize))).refused = (0 as u8);
                    ((*(report).wrapping_offset((i) as isize))).incapable = (0 as u8);
                    ((*(report).wrapping_offset((i) as isize))).r#type = (((5 as i32)) as u8);
                    if (((((*(beacon_xmit_ind)).length) as u64)) < ((88u64))) {
                        continue '__kf_loop_1;
                    }
                    (*(beacon_report)).regClass = (*(beacon_xmit_ind)).regClass;
                    if !(bss_desc).is_null() {
                        (*(beacon_report)).channel = wlan_reg_freq_to_chan((*(mac_ctx)).pdev, (*(bss_desc)).chan_freq);
                        qdf_mem_copy((((((&raw mut (*(beacon_report)).measStartTime)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(bss_desc)).startTSF)) as *mut u32)) as *const core::ffi::c_void), (((8u64)) as u32));
                        (*(beacon_report)).measDuration = (((*(beacon_xmit_ind)).duration) as u8);
                        (*(beacon_report)).phyType = (((*(bss_desc)).nwType) as u8);
                        (*(beacon_report)).bcnProbeRsp = (((1 as i32)) as u8);
                        (*(beacon_report)).rsni = (0 as u8);
                        rrm_calculate_and_fill_rcpi((((&raw mut (*(beacon_report)).rcpi)) as *mut u8), (*(bss_desc)).rssi);
                        (*(beacon_report)).antennaId = (0 as u8);
                        (*(beacon_report)).parentTSF = (*(bss_desc)).parentTSF;
                        qdf_mem_copy((((((&raw mut (*(beacon_report)).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(bss_desc)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
                    }
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"TX: [802.11 BCN_RPT] reporting detail requested %d\0".as_ptr()) as *const u8), (((((*(curr_req)).request).Beacon).reportingDetail) as i32));
                    match (((((((*(curr_req)).request).Beacon).reportingDetail) as i32)) as i128) {
                        0 => '__kf_sw_2: {
                            break '__kf_sw_2;
                        },
                        1 => '__kf_sw_2: {
                            if (!(!(bss_desc).is_null())) {
                                break '__kf_sw_2;
                            }
                            rem_len = rrm_fill_beacon_ies(mac_ctx, (((((((&raw mut (*(beacon_report)).Ies)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((&raw mut (*(beacon_report)).numIes)) as *mut u8), (((215 as i32)) as u8), ((((*(curr_req)).request).Beacon).reqIes).pElementIds, ((((*(curr_req)).request).Beacon).reqIes).num, (((((*(curr_req)).request).Beacon).reqIes).ext_info).eid, (((((((&raw mut (((((*(curr_req)).request).Beacon).reqIes).ext_info).eid_ext)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((*(curr_req)).request).Beacon).reqIes).ext_info).num_eid_ext, offset, bss_desc);
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            if (!(!(bss_desc).is_null())) {
                                break '__kf_sw_2;
                            }
                            rem_len = rrm_fill_beacon_ies(mac_ctx, (((((((&raw mut (*(beacon_report)).Ies)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((&raw mut (*(beacon_report)).numIes)) as *mut u8), (((215 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u8), (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u8), offset, bss_desc);
                            break '__kf_sw_2;
                        },
                    }
                    ((*(beacon_report)).frame_body_frag_id).id = bss_desc_count;
                    ((*(beacon_report)).frame_body_frag_id).frag_id = frag_id;
                    if (((((rem_len) as i32)) != 0) && (((((((*(curr_req)).request).Beacon).last_beacon_report_indication) as i32)) != 0)) {
                        offset = (((((((((((*(bss_desc)).length) as u64)).wrapping_add((2u64)))).wrapping_sub(((((104usize) as *mut [u32; 0])) as u64)))).wrapping_sub(((rem_len) as u64)))) as u16);
                        __qdf_trace_noop((((53 as i32)) as u32), ((b"TX: [802.11 BCN_RPT] offset %d ie_len %lu rem_len %d frag_id %d\0".as_ptr()) as *const u8), ((offset) as i32), (((((((*(bss_desc)).length) as u64)).wrapping_add((2u64)))).wrapping_sub(((((104usize) as *mut [u32; 0])) as u64))), ((rem_len) as i32), ((frag_id) as i32));
                        { let __old = frag_id; let __nv = (__old).wrapping_add(1); frag_id = __nv; __old };
                        ((*(beacon_report)).frame_body_frag_id).more_frags = ((1 as i32)) != 0;
                    } else {
                        offset = (0 as u16);
                        ((*(beacon_report)).frame_body_frag_id).more_frags = ((0 as i32)) != 0;
                        frag_id = (0 as u8);
                        { let __old = bss_desc_count; let __nv = (__old).wrapping_add(1); bss_desc_count = __nv; __old };
                        __qdf_trace_noop((((53 as i32)) as u32), ((b"TX: [802.11 BCN_RPT] No remaining IEs\0".as_ptr()) as *const u8));
                    }
                    if ((((*(curr_req)).request).Beacon).last_beacon_report_indication) != 0 {
                        (*(beacon_report)).last_bcn_report_ind_support = (((1 as i32)) as u8);
                    }
                }
            }
            __qdf_trace_noop((((53 as i32)) as u32), ((b"TX: [802.11 BCN_RPT] Total reports filled %d, last bcn_rpt ind:%d\0".as_ptr()) as *const u8), ((i) as i32), (((((*(curr_req)).request).Beacon).last_beacon_report_indication) as i32));
            radio_meas_rpt_size = (((264u64)) as u32);
            populated_beacon_report_size = ((((i) as u32)).wrapping_mul(radio_meas_rpt_size));
            num_frames = (({ let __a: u32 = populated_beacon_report_size; let __b: u32 = (((2304 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            if ({ let __a: u32 = populated_beacon_report_size; let __b: u32 = (((2304 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                { let __old = num_frames; let __nv = (__old).wrapping_add(1); num_frames = __nv; __old };
            }
            dot11_meas_rpt_size = (((272 as u64)) as u32);
            max_reports_in_frame = { let __a: u32 = (((2304 as i32)) as u32); let __b: u32 = dot11_meas_rpt_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            {
                j = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((num_frames) as i32)))) { break '__kf_loop_3; }
                    num_reports_in_frame = (((if ((((((((i) as i32)).wrapping_sub(((report_index) as i32)))) as u32)) < ((if ((max_reports_in_frame) < ((((8 as i32)) as u32))) { max_reports_in_frame } else { (((8 as i32)) as u32) }))) { ((((((i) as i32)).wrapping_sub(((report_index) as i32)))) as u32) } else { (if ((max_reports_in_frame) < ((((8 as i32)) as u32))) { max_reports_in_frame } else { (((8 as i32)) as u32) }) })) as u8);
                    final_measurement_index = (((*(mac_ctx)).rrm).rrmPEContext).num_active_request;
                    is_last_measurement_frame = ((((((((j) as i32)) == (((((num_frames) as i32)).wrapping_sub((1 as i32)))))) && (((((*(beacon_xmit_ind)).fMeasureDone) as i32)) != 0))) && ((!((((((final_measurement_index) as i32)).wrapping_sub((1 as i32)))) != 0))));
                    lim_send_radio_measure_report_action_frame(mac_ctx, (*(curr_req)).dialog_token, num_reports_in_frame, is_last_measurement_frame, ((((report).wrapping_offset((report_index) as isize))) as *mut sSirMacRadioMeasureReport), (((&raw mut (*(beacon_xmit_ind)).bssId)) as *mut u8), session_entry);
                    { let __old = report_index; let __nv = __old.wrapping_add(((((num_reports_in_frame) as i32)) as u8)); report_index = __nv; __nv };
                }
            }
            (*(curr_req)).sendEmptyBcnRpt = (0 as u8);
        }
    } // label: end
    {
        counter = (0 as u8);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = counter; let __nv = (__old).wrapping_add(1); counter = __nv; __old }; }
            if !(((((counter) as i32)) < ((((*(beacon_xmit_ind)).numBssDesc) as i32)))) { break '__kf_loop_4; }
            __qdf_mem_free((((*((((&raw mut (*(beacon_xmit_ind)).pBssDescription)) as *mut *mut bss_description)).wrapping_offset((counter) as isize))) as *mut core::ffi::c_void));
        }
    }
    if ((*(beacon_xmit_ind)).fMeasureDone) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Measurement done idx:%d\0".as_ptr()) as *const u8), (((*(beacon_xmit_ind)).measurement_idx) as i32));
        rrm_cleanup(mac_ctx, (*(beacon_xmit_ind)).measurement_idx);
    }
    if !(report).is_null() {
        __qdf_mem_free(((report) as *mut core::ffi::c_void));
    }
    return status;
    0 as u32
}

// source line 1912
unsafe extern "C" fn rrm_process_beacon_request_failure(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut peer: *mut u8, mut status: u32, mut index: u8) {
    let mut pReport: *mut sSirMacRadioMeasureReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
    let mut pCurrentReq: *mut sRRMReq = (*((((&raw mut (((*(mac)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((index) as isize));
    if (!(!(pCurrentReq).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Current request is NULL\0".as_ptr()) as *const u8), ((b"rrm_process_beacon_request_failure\0".as_ptr()) as *const u8));
        return;
    }
    pReport = ((__qdf_mem_malloc((264u64), ((b"rrm_process_beacon_request_failure\0".as_ptr()) as *const u8), (((1925 as i32)) as u32))) as *mut sSirMacRadioMeasureReport);
    if (!(!(pReport).is_null())) {
        return;
    }
    (*(pReport)).token = (*(pCurrentReq)).token;
    (*(pReport)).r#type = (((5 as i32)) as u8);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Measurement index:%d status %d token %d\0".as_ptr()) as *const u8), ((index) as i32), status, (((*(pReport)).token) as i32));
    match ((status) as i128) {
        2 => '__kf_sw_1: {
            (*(pReport)).refused = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(pReport)).incapable = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX [802.11 BCN_RPT] Beacon request processing failed no report sent\0".as_ptr()) as *const u8), ((b"rrm_process_beacon_request_failure\0".as_ptr()) as *const u8));
            __qdf_mem_free(((pReport) as *mut core::ffi::c_void));
            return;
        },
    }
    if ((((*(pCurrentReq)).request).Beacon).last_beacon_report_indication) != 0 {
        (((*(pReport)).report).beaconReport).last_bcn_report_ind_support = (((1 as i32)) as u8);
    }
    lim_send_radio_measure_report_action_frame(mac, (*(pCurrentReq)).dialog_token, (((1 as i32)) as u8), ((1 as i32)) != 0, pReport, peer, pe_session);
    __qdf_mem_free(((pReport) as *mut core::ffi::c_void));
    return;
}

// source line 1976
unsafe extern "C" fn rrm_process_beacon_req(mut mac_ctx: *mut mac_context, mut peer: *mut u8, mut session_entry: *mut pe_session, mut radiomes_report: *mut *mut sSirMacRadioMeasureReport, mut rrm_req: *mut sDot11fRadioMeasurementRequest, mut num_report: *mut u8, mut index: i32) -> u32 {
    let mut rrm_status: u32 = (0 as u32);
    let mut report: *mut sSirMacRadioMeasureReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
    let mut curr_req: *mut sRRMReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
    let mut status: u32 = (0 as u32);
    if ((index) >= ((5 as i32))) {
        status = rrm_reject_req((((&raw mut (report))) as *mut *mut sSirMacRadioMeasureReport), rrm_req, num_report, ((index) as u8), ((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset(((0 as i32)) as isize))).measurement_type);
        return status;
    }
    curr_req = ((__qdf_mem_malloc((304u64), ((b"rrm_process_beacon_req\0".as_ptr()) as *const u8), (((1994 as i32)) as u32))) as *mut sRRMReq);
    if (!(!(curr_req).is_null())) {
        (*((((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((index) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
        return (((2 as i32)) as u32);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Processing Beacon Report request %d\0".as_ptr()) as *const u8), index);
    (*(curr_req)).dialog_token = ((*(rrm_req)).DialogToken).token;
    (*(curr_req)).token = ((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((index) as isize))).measurement_token;
    (*(curr_req)).sendEmptyBcnRpt = (((1 as i32)) as u8);
    (*(curr_req)).measurement_idx = ((index) as u8);
    (*((((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((index) as isize)) = curr_req;
    { let __lp = ((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).num_active_request)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Processing Bcn Report req %d num_active_req:%d\0".as_ptr()) as *const u8), index, (((((*(mac_ctx)).rrm).rrmPEContext).num_active_request) as i32));
    rrm_status = rrm_process_beacon_report_req(mac_ctx, curr_req, (((((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((index) as isize))) as *mut sDot11fIEMeasurementRequest), session_entry);
    if (((0 as u32)) != (rrm_status)) {
        rrm_process_beacon_request_failure(mac_ctx, session_entry, peer, rrm_status, ((index) as u8));
        rrm_cleanup(mac_ctx, ((index) as u8));
    }
    return (0 as u32);
}

// source line 2032
unsafe extern "C" fn rrm_process_channel_load_req(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut curr_req: *mut sRRMReq, mut peer: *mut u8, mut chan_load_req: *mut sDot11fIEMeasurementRequest) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut load_ind: *mut ch_load_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_load_ind);
    let mut bw_ind: bw_ind_element = { let mut __init: bw_ind_element = core::mem::zeroed();
__init.is_bw_ind_element = ((0 as i32)) != 0;
__init };
    let mut wide_bw: wide_bw_chan_switch = { let mut __init: wide_bw_chan_switch = core::mem::zeroed();
__init.is_wide_bw_chan_switch = (0 as u8);
__init };
    let mut rrm_report: rrm_reporting = core::mem::zeroed::<rrm_reporting>();
    let mut op_class: u8 = 0 as u8;
    let mut channel: u8 = 0 as u8;
    let mut randomization_intv: u16 = 0 as u16;
    let mut meas_duration: u16 = 0 as u16;
    let mut max_meas_duration: u16 = 0 as u16;
    let mut is_rrm_reporting: bool = false;
    let mut is_wide_bw_chan_switch: bool = false;
    let mut country: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut chan_freq: u32 = 0 as u32;
    let mut is_freq_enabled: bool = false;
    let mut is_bw_ind: bool = false;
    if ((((wlan_policy_mgr_get_ll_lt_sap_vdev_id((*(mac)).psoc)) as i32)) != ((255 as i32))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"RX:[802.11 CH_LOAD] reject req as ll_lt_sap is present\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    is_rrm_reporting = (((((*(chan_load_req)).measurement_request).channel_load).rrm_reporting).present) != 0;
    is_wide_bw_chan_switch = (((((*(chan_load_req)).measurement_request).channel_load).wide_bw_chan_switch).present) != 0;
    is_bw_ind = (((((*(chan_load_req)).measurement_request).channel_load).bw_indication).present) != 0;
    __qdf_trace_noop((((53 as i32)) as u32), ((b"RX:[802.11 CH_LOAD] vdev: %d, is_rrm_reporting: %d, is_wide_bw_chan_switch: %d, is_bw_ind: %d\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32), ((is_rrm_reporting) as i32), ((is_wide_bw_chan_switch) as i32), ((is_bw_ind) as i32));
    if is_rrm_reporting {
        (rrm_report).threshold = ((((*(chan_load_req)).measurement_request).channel_load).rrm_reporting).threshold;
        (rrm_report).reporting_condition = ((((*(chan_load_req)).measurement_request).channel_load).rrm_reporting).reporting_condition;
        __qdf_trace_noop((((53 as i32)) as u32), ((b"RX:[802.11 CH_LOAD] threshold:%d reporting_c:%d\0".as_ptr()) as *const u8), (((rrm_report).threshold) as i32), (((rrm_report).reporting_condition) as i32));
        if (((((rrm_report).reporting_condition) as i32)) != ((0 as i32))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"RX:[802.11 CH_LOAD]: Dropping req\0".as_ptr()) as *const u8));
            return (((1 as i32)) as u32);
        }
    }
    if is_bw_ind {
        (bw_ind).is_bw_ind_element = ((1 as i32)) != 0;
        (bw_ind).channel_width = sDot11fIEbw_indication::__bf_get_channel_width((((&raw mut (((*(chan_load_req)).measurement_request).channel_load).bw_indication)) as *const sDot11fIEbw_indication));
        (bw_ind).ccfi0 = ((((*(chan_load_req)).measurement_request).channel_load).bw_indication).ccfs0;
        (bw_ind).ccfi1 = ((((*(chan_load_req)).measurement_request).channel_load).bw_indication).ccfs1;
        (bw_ind).center_freq = wlan_reg_compute_6g_center_freq_from_cfi((bw_ind).ccfi0);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"RX:[802.11 CH_LOAD] chan_width:%d ccfs0:%d, ccfs1:%d, center_freq:%d\0".as_ptr()) as *const u8), (((bw_ind).channel_width) as i32), (((bw_ind).ccfi0) as i32), (((bw_ind).ccfi1) as i32), (bw_ind).center_freq);
        if (((((((((((bw_ind).channel_width) as i32)) == ((0 as i32)))) || ((!(((bw_ind).ccfi0) != 0))))) || ((((((bw_ind).channel_width) as i32)) < ((7 as i32)))))) || ((!(((bw_ind).center_freq) != 0)))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Dropping req: invalid is_bw_ind_element IE\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
    }
    if is_wide_bw_chan_switch {
        (wide_bw).is_wide_bw_chan_switch = (((1 as i32)) as u8);
        (wide_bw).channel_width = ((((*(chan_load_req)).measurement_request).channel_load).wide_bw_chan_switch).new_chan_width;
        (wide_bw).center_chan_freq0 = ((((*(chan_load_req)).measurement_request).channel_load).wide_bw_chan_switch).new_center_chan_freq0;
        (wide_bw).center_chan_freq1 = ((((*(chan_load_req)).measurement_request).channel_load).wide_bw_chan_switch).new_center_chan_freq1;
        __qdf_trace_noop((((53 as i32)) as u32), ((b"RX:[802.11 CH_LOAD] cw:%d ccf0:%d, ccf1:%d\0".as_ptr()) as *const u8), (((wide_bw).channel_width) as i32), (((wide_bw).center_chan_freq0) as i32), (((wide_bw).center_chan_freq1) as i32));
        if (((((((wide_bw).channel_width) as i32)) < ((0 as i32)))) || ((((((wide_bw).channel_width) as i32)) >= ((7 as i32))))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Dropping req: invalid wide_bw IE\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
    }
    op_class = (((*(chan_load_req)).measurement_request).channel_load).op_class;
    channel = (((*(chan_load_req)).measurement_request).channel_load).channel;
    meas_duration = (((*(chan_load_req)).measurement_request).channel_load).meas_duration;
    randomization_intv = (((*(chan_load_req)).measurement_request).channel_load).randomization_intv;
    max_meas_duration = rrm_get_max_meas_duration(mac, pe_session);
    if ((((max_meas_duration) as i32)) < (((meas_duration) as i32))) {
        if (sDot11fIEMeasurementRequest::__bf_get_durationMandatory(((chan_load_req) as *const sDot11fIEMeasurementRequest))) != 0 {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"RX:[802.11 CH_LOAD] Dropping the req: duration mandatory & max duration > meas duration\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        meas_duration = max_meas_duration;
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"RX:[802.11 CH_LOAD] vdev :%d, seq:%d Token:%d op_c:%d ch:%d meas_dur:%d, rand intv: %d, max_dur:%d\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32), (((((*(mac)).rrm).rrmPEContext).prev_rrm_report_seq_num) as i32), (((*(chan_load_req)).measurement_token) as i32), ((op_class) as i32), ((channel) as i32), ((meas_duration) as i32), ((randomization_intv) as i32), ((max_meas_duration) as i32));
    if (((!((meas_duration) != 0))) || (((((meas_duration) as i32)) > ((110 as i32))))) {
        return (((2 as i32)) as u32);
    }
    if (((!(wlan_reg_is_6ghz_supported((*(mac)).psoc)))) && ((((wlan_reg_is_6ghz_op_class((*(mac)).pdev, op_class)) as i32)) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"RX: [802.11 CH_LOAD] Ch belongs to 6 ghz spectrum, abort\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    rrm_get_country_code_from_connected_profile(mac, pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session)), (((&raw mut (country))) as *mut u8));
    chan_freq = wlan_reg_country_chan_opclass_to_freq((*(mac)).pdev, (((&raw mut (country))) as *mut u8), channel, op_class, ((0 as i32)) != 0);
    if (!((chan_freq) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Invalid ch freq for country code %c%c 0x%x\0".as_ptr()) as *const u8), (((*((((&raw mut (country))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (country))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (country))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32));
        return (((1 as i32)) as u32);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"freq:%d, country code %c%c 0x%x\0".as_ptr()) as *const u8), chan_freq, (((*((((&raw mut (country))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (country))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (country))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32));
    is_freq_enabled = wlan_reg_is_freq_enabled((*(mac)).pdev, chan_freq, (0 as i32));
    if (!(is_freq_enabled)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"No channels populated with requested operation class and current country, Hence abort the rrm operation\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    load_ind = ((__qdf_mem_malloc((44u64), ((b"rrm_process_channel_load_req\0".as_ptr()) as *const u8), (((2159 as i32)) as u32))) as *mut ch_load_ind);
    if (!(!(load_ind).is_null())) {
        return (((3 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut ((*(load_ind)).peer_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((peer) as *const core::ffi::c_void), (((6u64)) as u32));
    (*(load_ind)).message_type = (((5167 as i32)) as u16);
    (*(load_ind)).length = (((44u64)) as u16);
    (*(load_ind)).dialog_token = (((*(chan_load_req)).measurement_token) as u16);
    (*(load_ind)).msg_source = (((2 as i32)) as u32);
    (*(load_ind)).randomization_intv = (({ let __a: i32 = ((((randomization_intv) as i32)) << (((10 as i32)) as u32)); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*(load_ind)).measurement_idx = (*(curr_req)).measurement_idx;
    (*(load_ind)).channel = channel;
    (*(load_ind)).req_freq = chan_freq;
    (*(load_ind)).op_class = op_class;
    (*(load_ind)).meas_duration = meas_duration;
    (*(curr_req)).token = (*(chan_load_req)).measurement_token;
    if is_wide_bw_chan_switch {
        (*(load_ind)).wide_bw = wide_bw;
    }
    if is_bw_ind {
        (*(load_ind)).bw_ind = bw_ind;
    }
    (msg).r#type = (((5167 as i32)) as u16);
    (msg).bodyptr = ((load_ind) as *mut core::ffi::c_void);
    {
    }
    lim_sys_process_mmh_msg_api(mac, (((&raw mut (msg))) as *mut scheduler_msg));
    return (0 as u32);
}

// source line 2204
unsafe extern "C" fn rrm_process_chan_load_request_failure(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut peer: *mut u8, mut status: u32, mut index: u8) {
    let mut report: *mut sSirMacRadioMeasureReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
    let mut curr_req: *mut sRRMReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
    '__lbl_cleanup: {
        '__lbl_free: {
            report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
            curr_req = (*((((&raw mut (((*(mac)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((index) as isize));
            if (!(!(curr_req).is_null())) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Current request is NULL\0".as_ptr()) as *const u8));
                break '__lbl_cleanup;
            }
            report = ((__qdf_mem_malloc((264u64), ((b"rrm_process_chan_load_request_failure\0".as_ptr()) as *const u8), (((2216 as i32)) as u32))) as *mut sSirMacRadioMeasureReport);
            if (!(!(report).is_null())) {
                break '__lbl_cleanup;
            }
            (*(report)).token = (*(curr_req)).token;
            (*(report)).r#type = (((3 as i32)) as u8);
            __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev:%d measurement index:%d status %d token %d\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32), ((index) as i32), status, (((*(report)).token) as i32));
            match ((status) as i128) {
                2 | 3 => '__kf_sw_1: {
                    (*(report)).refused = (((1 as i32)) as u8);
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    (*(report)).incapable = (((1 as i32)) as u8);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    break '__lbl_free;
                },
            }
            lim_send_radio_measure_report_action_frame(mac, (*(curr_req)).dialog_token, (((1 as i32)) as u8), ((1 as i32)) != 0, report, peer, pe_session);
        } // label: free
        __qdf_mem_free(((report) as *mut core::ffi::c_void));
    } // label: cleanup
    rrm_cleanup(mac, index);
}

// source line 2245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_process_chan_load_report_xmit(mut mac_ctx: *mut mac_context, mut chan_load_ind: *mut chan_load_xmit_ind) {
    let mut report: *mut sSirMacRadioMeasureReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
    let mut channel_load_report: *mut chan_load_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chan_load_report);
    let mut curr_req: *mut sRRMReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
    let mut session_entry: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut session_id: u8 = 0 as u8;
    let mut idx: u8 = 0 as u8;
    let mut sessionBssId: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_end: {
        report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
        if (!(!(chan_load_ind).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received chan_load_xmit_ind is NULL in PE\0".as_ptr()) as *const u8), ((b"rrm_process_chan_load_report_xmit\0".as_ptr()) as *const u8));
            return;
        }
        idx = (*(chan_load_ind)).measurement_idx;
        if ((((idx) as u64)) >= ((5 as u64))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received measurement_idx is out of range: %u - %zu\0".as_ptr()) as *const u8), ((b"rrm_process_chan_load_report_xmit\0".as_ptr()) as *const u8), ((idx) as i32), (5 as u64));
            return;
        }
        curr_req = (*((((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((idx) as isize));
        if (!(!(curr_req).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no request pending in PE\0".as_ptr()) as *const u8), ((b"rrm_process_chan_load_report_xmit\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Received chan load report xmit indication on idx:%d\0".as_ptr()) as *const u8), ((idx) as i32));
        sessionBssId = ((*((((&raw mut ((*(mac_ctx)).rrm).rrmSmeContext)) as *mut sRrmSMEContext)).wrapping_offset((idx) as isize))).sessionBssId;
        session_entry = pe_find_session_by_bssid(mac_ctx, (((&raw mut (sessionBssId).bytes)) as *mut u8), (((&raw mut (session_id))) as *mut u8));
        if (!(!(session_entry).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL session for bssId %pM\0".as_ptr()) as *const u8), ((b"rrm_process_chan_load_report_xmit\0".as_ptr()) as *const u8), (((&raw mut (sessionBssId).bytes)) as *mut u8));
            break '__lbl_end;
        }
        if (!((*(chan_load_ind)).is_report_success)) {
            rrm_process_chan_load_request_failure(mac_ctx, session_entry, (((&raw mut (sessionBssId).bytes)) as *mut u8), (((2 as i32)) as u32), idx);
            return;
        }
        report = ((__qdf_mem_malloc((264u64), ((b"rrm_process_chan_load_report_xmit\0".as_ptr()) as *const u8), (((2294 as i32)) as u32))) as *mut sSirMacRadioMeasureReport);
        if (!(!(report).is_null())) {
            break '__lbl_end;
        }
        (*(report)).token = (((*(chan_load_ind)).dialog_token) as u8);
        (*(report)).refused = (0 as u8);
        (*(report)).incapable = (0 as u8);
        (*(report)).r#type = (((3 as i32)) as u8);
        channel_load_report = (((&raw mut (((*(report).wrapping_offset(((0 as i32)) as isize))).report).channel_load_report)) as *mut chan_load_report);
        (*(channel_load_report)).op_class = (*(chan_load_ind)).op_class;
        (*(channel_load_report)).channel = (*(chan_load_ind)).channel;
        (*(channel_load_report)).rrm_scan_tsf = (*(chan_load_ind)).rrm_scan_tsf;
        (*(channel_load_report)).meas_duration = (*(chan_load_ind)).duration;
        (*(channel_load_report)).chan_load = (*(chan_load_ind)).chan_load;
        qdf_mem_copy((((((&raw mut (*(channel_load_report)).bw_ind)) as *mut sir_mac_bw_ind_element)) as *mut core::ffi::c_void), (((((&raw mut (*(chan_load_ind)).bw_ind)) as *mut bw_ind_element)) as *const core::ffi::c_void), (((4u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(channel_load_report)).wide_bw)) as *mut sir_mac_wide_bw_chan_switch)) as *mut core::ffi::c_void), (((((&raw mut (*(chan_load_ind)).wide_bw)) as *mut wide_bw_chan_switch)) as *const core::ffi::c_void), (((4u64)) as u32));
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send chan load report for bssId:%pM reg_class:%d, channel:%d, measStartTime:%lu, measDuration:%d, chan_load:%d\0".as_ptr()) as *const u8), ((b"rrm_process_chan_load_report_xmit\0".as_ptr()) as *const u8), (((&raw mut (sessionBssId).bytes)) as *mut u8), (((*(channel_load_report)).op_class) as i32), (((*(channel_load_report)).channel) as i32), (*(channel_load_report)).rrm_scan_tsf, (((*(channel_load_report)).meas_duration) as i32), (((*(channel_load_report)).chan_load) as i32));
        lim_send_radio_measure_report_action_frame(mac_ctx, (*(curr_req)).dialog_token, (((1 as i32)) as u8), ((1 as i32)) != 0, ((((report).wrapping_offset(((0 as i32)) as isize))) as *mut sSirMacRadioMeasureReport), (((&raw mut (sessionBssId).bytes)) as *mut u8), session_entry);
    } // label: end
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Measurement done idx:%d\0".as_ptr()) as *const u8), ((idx) as i32));
    rrm_cleanup(mac_ctx, idx);
    __qdf_mem_free(((report) as *mut core::ffi::c_void));
    return;
}

// source line 2352
unsafe extern "C" fn rrm_process_chan_load_req(mut mac_ctx: *mut mac_context, mut session_entry: *mut pe_session, mut report: *mut *mut sSirMacRadioMeasureReport, mut rrm_req: *mut sDot11fRadioMeasurementRequest, mut peer: *mut u8, mut num_report: *mut u8, mut index: i32) -> u32 {
    let mut rrm_status: u32 = (0 as u32);
    let mut curr_req: *mut sRRMReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
    let mut status: u32 = (0 as u32);
    if ((index) >= ((5 as i32))) {
        status = rrm_reject_req(report, rrm_req, num_report, ((index) as u8), ((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset(((0 as i32)) as isize))).measurement_type);
        return status;
    }
    curr_req = ((__qdf_mem_malloc((304u64), ((b"rrm_process_chan_load_req\0".as_ptr()) as *const u8), (((2368 as i32)) as u32))) as *mut sRRMReq);
    if (!(!(curr_req).is_null())) {
        (*((((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((index) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
        return (((2 as i32)) as u32);
    }
    (*(curr_req)).dialog_token = ((*(rrm_req)).DialogToken).token;
    (*(curr_req)).token = ((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((index) as isize))).measurement_token;
    (*(curr_req)).measurement_idx = ((index) as u8);
    (*((((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((index) as isize)) = curr_req;
    { let __lp = ((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).num_active_request)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Processing channel load req index: %d num_active_req:%d\0".as_ptr()) as *const u8), index, (((((*(mac_ctx)).rrm).rrmPEContext).num_active_request) as i32));
    rrm_status = rrm_process_channel_load_req(mac_ctx, session_entry, curr_req, peer, (((((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((index) as isize))) as *mut sDot11fIEMeasurementRequest));
    if (((0 as u32)) != (rrm_status)) {
        rrm_process_chan_load_request_failure(mac_ctx, session_entry, peer, rrm_status, ((index) as u8));
    }
    return (0 as u32);
}

// source line 2405
unsafe extern "C" fn update_rrm_report(mut mac_ctx: *mut mac_context, mut report: *mut *mut sSirMacRadioMeasureReport, mut rrm_req: *mut sDot11fRadioMeasurementRequest, mut num_report: *mut u8, mut index: i32) -> u32 {
    let mut rrm_report: *mut sSirMacRadioMeasureReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
    if (!(!((*(report))).is_null())) {
        (*(report)) = ((__qdf_mem_malloc((((264u64)).wrapping_mul((((((((*(rrm_req)).num_MeasurementRequest) as i32)).wrapping_sub(index))) as u64))), ((b"update_rrm_report\0".as_ptr()) as *const u8), (((2418 as i32)) as u32))) as *mut sSirMacRadioMeasureReport);
        if (!(!((*(report))).is_null())) {
            return (((2 as i32)) as u32);
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"rrm beacon type incapable of %d report\0".as_ptr()) as *const u8), (((*(num_report))) as i32));
    }
    rrm_report = (*(report));
    ((*(rrm_report).wrapping_offset(((*(num_report))) as isize))).incapable = (((1 as i32)) as u8);
    ((*(rrm_report).wrapping_offset(((*(num_report))) as isize))).r#type = ((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((index) as isize))).measurement_type;
    ((*(rrm_report).wrapping_offset(((*(num_report))) as isize))).token = ((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((index) as isize))).measurement_token;
    { let __lp = (num_report) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 2433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_reject_req(mut radiomes_report: *mut *mut sSirMacRadioMeasureReport, mut rrm_req: *mut sDot11fRadioMeasurementRequest, mut num_report: *mut u8, mut index: u8, mut measurement_type: u8) -> u32 {
    let mut report: *mut sSirMacRadioMeasureReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
    if (!(!((*(radiomes_report))).is_null())) {
        (*(radiomes_report)) = ((__qdf_mem_malloc((((264u64)).wrapping_mul((((((((*(rrm_req)).num_MeasurementRequest) as i32)).wrapping_sub(((index) as i32)))) as u64))), ((b"rrm_reject_req\0".as_ptr()) as *const u8), (((2446 as i32)) as u32))) as *mut sSirMacRadioMeasureReport);
        if (!(!((*(radiomes_report))).is_null())) {
            return (((2 as i32)) as u32);
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"rrm beacon refused of %d report, index: %d in beacon table\0".as_ptr()) as *const u8), (((*(num_report))) as i32), ((index) as i32));
    }
    report = (*(radiomes_report));
    ((*(report).wrapping_offset(((*(num_report))) as isize))).refused = (((1 as i32)) as u8);
    ((*(report).wrapping_offset(((*(num_report))) as isize))).r#type = measurement_type;
    ((*(report).wrapping_offset(((*(num_report))) as isize))).token = ((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((index) as isize))).measurement_token;
    { let __lp = (num_report) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 2480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_process_radio_measurement_request(mut mac_ctx: *mut mac_context, mut peer: *mut u8, mut rrm_req: *mut sDot11fRadioMeasurementRequest, mut session_entry: *mut pe_session, mut pHdr: *mut sSirMacMgmtHdr, mut frame_len: u32, mut pRxPacketInfo: *mut u8) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut index: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut report: *mut sSirMacRadioMeasureReport = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
    let mut num_report: u8 = 0 as u8;
    let mut reject: bool = false;
    '__lbl_end: {
        status = (0 as u32);
        report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRadioMeasureReport);
        num_report = (0 as u8);
        reject = ((0 as i32)) != 0;
        if (!(((*(rrm_req)).num_MeasurementRequest) != 0)) {
            report = ((__qdf_mem_malloc((264u64), ((b"rrm_process_radio_measurement_request\0".as_ptr()) as *const u8), (((2494 as i32)) as u32))) as *mut sSirMacRadioMeasureReport);
            if (!(!(report).is_null())) {
                return (((2 as i32)) as u32);
            }
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX: [802.11 RRM] No requestIes in the measurement request, sending incapable report\0".as_ptr()) as *const u8), ((b"rrm_process_radio_measurement_request\0".as_ptr()) as *const u8));
            (*(report)).incapable = (((1 as i32)) as u8);
            num_report = (((1 as i32)) as u8);
            lim_send_radio_measure_report_action_frame(mac_ctx, ((*(rrm_req)).DialogToken).token, num_report, ((1 as i32)) != 0, report, peer, session_entry);
            __qdf_mem_free(((report) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
        if ((((((*(rrm_req)).NumOfRepetitions).repetitions) as i32)) > ((0 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: RX: [802.11 RRM] number of repetitions %d, sending incapable report\0".as_ptr()) as *const u8), ((b"rrm_process_radio_measurement_request\0".as_ptr()) as *const u8), ((((*(rrm_req)).NumOfRepetitions).repetitions) as i32));
            report = ((__qdf_mem_malloc((264u64), ((b"rrm_process_radio_measurement_request\0".as_ptr()) as *const u8), (((2514 as i32)) as u32))) as *mut sSirMacRadioMeasureReport);
            if (!(!(report).is_null())) {
                return (((2 as i32)) as u32);
            }
            (*(report)).incapable = (((1 as i32)) as u8);
            (*(report)).r#type = ((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset(((0 as i32)) as isize))).measurement_type;
            num_report = (((1 as i32)) as u8);
            break '__lbl_end;
        }
        {
            index = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((((index) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
                if !((*((((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((index) as isize))).is_null() {
                    reject = ((1 as i32)) != 0;
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"RRM req for index: %d is already in progress\0".as_ptr()) as *const u8), ((index) as i32));
                    break '__kf_loop_1;
                }
            }
        }
        if reject {
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as i32)) < ((((*(rrm_req)).num_MeasurementRequest) as i32)))) && (((((i) as i32)) < ((5 as i32)))))) { break '__kf_loop_2; }
                    status = rrm_reject_req((((&raw mut (report))) as *mut *mut sSirMacRadioMeasureReport), rrm_req, (((&raw mut (num_report))) as *mut u8), i, ((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((i) as isize))).measurement_type);
                    if (((0 as u32)) != (status)) {
                        __qdf_trace_noop((((53 as i32)) as u32), ((b"Fail to Reject rrm req for index: %d\0".as_ptr()) as *const u8), ((i) as i32));
                        return status;
                    }
                }
            }
            break '__lbl_end;
        }
        qdf_mem_zero((((((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).beacon_rpt_chan_list)) as *mut u32)) as *mut core::ffi::c_void), (((255 as u64)) as u32));
        (((*(mac_ctx)).rrm).rrmPEContext).beacon_rpt_chan_num = (0 as u8);
        {
            i = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as i32)) < ((((*(rrm_req)).num_MeasurementRequest) as i32)))) && (((((i) as i32)) < ((5 as i32)))))) { break '__kf_loop_3; }
                match ((((((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((i) as isize))).measurement_type) as i32)) as i128) {
                    3 => '__kf_sw_4: {
                        status = rrm_process_chan_load_req(mac_ctx, session_entry, (((&raw mut (report))) as *mut *mut sSirMacRadioMeasureReport), rrm_req, peer, (((&raw mut (num_report))) as *mut u8), ((i) as i32));
                        if (((0 as u32)) != (status)) {
                            return status;
                        }
                        break '__kf_sw_4;
                    },
                    5 => '__kf_sw_4: {
                        status = rrm_process_beacon_req(mac_ctx, peer, session_entry, (((&raw mut (report))) as *mut *mut sSirMacRadioMeasureReport), rrm_req, (((&raw mut (num_report))) as *mut u8), ((i) as i32));
                        if (((0 as u32)) != (status)) {
                            return status;
                        }
                        break '__kf_sw_4;
                    },
                    7 => '__kf_sw_4: {
                        status = rrm_process_sta_stats_req(mac_ctx, peer, session_entry, (((&raw mut (report))) as *mut *mut sSirMacRadioMeasureReport), rrm_req, (((&raw mut (num_report))) as *mut u8), ((i) as i32));
                        break '__kf_sw_4;
                    },
                    8 | 11 | 16 => '__kf_sw_4: {
                        lim_send_sme_mgmt_frame_ind(mac_ctx, sSirMacFrameCtl::__bf_get_subType((((&raw mut (*(pHdr)).fc)) as *const sSirMacFrameCtl)), ((pHdr) as *mut u8), ((((((frame_len) as u64)).wrapping_add((24u64)))) as u32), (0 as u16), (*(((pRxPacketInfo) as *mut packetmeta))).frequency, (((*(((pRxPacketInfo) as *mut packetmeta))).rssi) as i8), (0 as u32));
                        __qdf_trace_noop((((53 as i32)) as u32), ((b"RRM with type: %d sent to userspace\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(rrm_req)).MeasurementRequest)) as *mut sDot11fIEMeasurementRequest)).wrapping_offset((i) as isize))).measurement_type) as i32));
                        break '__kf_sw_4;
                    },
                    _ => '__kf_sw_4: {
                        status = update_rrm_report(mac_ctx, (((&raw mut (report))) as *mut *mut sSirMacRadioMeasureReport), rrm_req, (((&raw mut (num_report))) as *mut u8), ((i) as i32));
                        if (((0 as u32)) != (status)) {
                            return status;
                        }
                        break '__kf_sw_4;
                    },
                }
            }
        }
    } // label: end
    if !(report).is_null() {
        lim_send_radio_measure_report_action_frame(mac_ctx, ((*(rrm_req)).DialogToken).token, num_report, ((1 as i32)) != 0, report, peer, session_entry);
        __qdf_mem_free(((report) as *mut core::ffi::c_void));
    }
    return status;
    0 as u32
}

// source line 2624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_get_start_tsf(mut mac: *mut mac_context, mut pStartTSF: *mut u32) {
    (*(pStartTSF).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (((*(mac)).rrm).rrmPEContext).startTSF)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(pStartTSF).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (((*(mac)).rrm).rrmPEContext).startTSF)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
}

// source line 2640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_get_capabilities(mut mac: *mut mac_context, mut pe_session: *mut pe_session) -> *mut sRRMCaps {
    return (((&raw mut (((*(mac)).rrm).rrmPEContext).rrmEnabledCaps)) as *mut sRRMCaps);
}

// source line 2651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_initialize(mut mac: *mut mac_context) -> u32 {
    let mut pRRMCaps: *mut sRRMCaps = (((&raw mut (((*(mac)).rrm).rrmPEContext).rrmEnabledCaps)) as *mut sRRMCaps);
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (((*(mac)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
        }
    }
    (((*(mac)).rrm).rrmPEContext).txMgmtPower = (0 as i8);
    (((*(mac)).rrm).rrmPEContext).DialogToken = (0 as u8);
    (((*(mac)).rrm).rrmPEContext).rrmEnable = (0 as u8);
    (((*(mac)).rrm).rrmPEContext).prev_rrm_report_seq_num = (((65535 as i32)) as u16);
    (((*(mac)).rrm).rrmPEContext).num_active_request = (0 as u8);
    qdf_mem_zero(((pRRMCaps) as *mut core::ffi::c_void), (((5u64)) as u32));
    sRRMCaps::__bf_set_LinkMeasurement(((pRRMCaps) as *mut sRRMCaps), (((1 as i32)) as u8));
    sRRMCaps::__bf_set_NeighborRpt(((pRRMCaps) as *mut sRRMCaps), (((1 as i32)) as u8));
    sRRMCaps::__bf_set_BeaconPassive(((pRRMCaps) as *mut sRRMCaps), (((1 as i32)) as u8));
    sRRMCaps::__bf_set_BeaconActive(((pRRMCaps) as *mut sRRMCaps), (((1 as i32)) as u8));
    sRRMCaps::__bf_set_BeaconTable(((pRRMCaps) as *mut sRRMCaps), (((1 as i32)) as u8));
    sRRMCaps::__bf_set_APChanReport(((pRRMCaps) as *mut sRRMCaps), (((1 as i32)) as u8));
    sRRMCaps::__bf_set_fine_time_meas_rpt(((pRRMCaps) as *mut sRRMCaps), (((1 as i32)) as u8));
    sRRMCaps::__bf_set_lci_capability(((pRRMCaps) as *mut sRRMCaps), (((1 as i32)) as u8));
    sRRMCaps::__bf_set_ChannelLoad(((pRRMCaps) as *mut sRRMCaps), (((1 as i32)) as u8));
    sRRMCaps::__bf_set_statistics(((pRRMCaps) as *mut sRRMCaps), (((1 as i32)) as u8));
    sRRMCaps::__bf_set_operatingChanMax(((pRRMCaps) as *mut sRRMCaps), (((3 as i32)) as u8));
    sRRMCaps::__bf_set_nonOperatingChanMax(((pRRMCaps) as *mut sRRMCaps), (((3 as i32)) as u8));
    return (0 as u32);
}

// source line 2684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rrm_cleanup(mut mac: *mut mac_context, mut idx: u8) {
    let mut cur_rrm_req: *mut sRRMReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
    if ((((*(mac)).rrm).rrmPEContext).num_active_request) != 0 {
        { let __lp = ((&raw mut (((*(mac)).rrm).rrmPEContext).num_active_request)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    cur_rrm_req = (*((((&raw mut (((*(mac)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((idx) as isize));
    if (!(!(cur_rrm_req).is_null())) {
        return;
    }
    if (((((*(cur_rrm_req)).request).Beacon).reqIes).num) != 0 {
        __qdf_mem_free(((((((*(cur_rrm_req)).request).Beacon).reqIes).pElementIds) as *mut core::ffi::c_void));
        ((((*(cur_rrm_req)).request).Beacon).reqIes).pElementIds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ((((*(cur_rrm_req)).request).Beacon).reqIes).num = (0 as u8);
    }
    if (((((*(cur_rrm_req)).r#type) as i32)) == ((7 as i32))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"deactivate rrm sta stats timer\0".as_ptr()) as *const u8));
        lim_deactivate_and_change_timer(mac, (((22 as i32)) as u32));
        qdf_mem_zero((((((&raw mut (((*(mac)).rrm).rrmPEContext).rrm_sta_stats)) as *mut rrm_sta_stats)) as *mut core::ffi::c_void), (((280u64)) as u32));
    }
    __qdf_mem_free(((cur_rrm_req) as *mut core::ffi::c_void));
    (*((((&raw mut (((*(mac)).rrm).rrmPEContext).pCurrentReq)) as *mut *mut sRRMReq)).wrapping_offset((idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMReq);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"cleanup rrm req idx:%d, num_active_request:%d\0".as_ptr()) as *const u8), ((idx) as i32), (((((*(mac)).rrm).rrmPEContext).num_active_request) as i32));
}

// source line 2722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_update_rrm_capability(mut mac_ctx: *mut mac_context) {
    (((*(mac_ctx)).rrm).rrmPEContext).rrmEnable = (((*(mac_ctx)).rrm).rrmConfig).rrm_enabled;
    qdf_mem_copy((((((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).rrmEnabledCaps)) as *mut sRRMCaps)) as *mut core::ffi::c_void), (((((&raw mut (((*(mac_ctx)).rrm).rrmConfig).rm_capability)) as *mut [u8; 5])) as *const core::ffi::c_void), (((5 as i32)) as u32));
}

