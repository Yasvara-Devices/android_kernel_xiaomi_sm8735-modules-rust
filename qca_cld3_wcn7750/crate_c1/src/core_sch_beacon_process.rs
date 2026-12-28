// ===========================================================================
// LAYER 1: Module Core Logic — sch_beacon_process
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/sch/sch_beacon_process.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 59
unsafe extern "C" fn ap_beacon_process_5_ghz(mut mac_ctx: *mut mac_context, mut rx_pkt_info: *mut u8, mut bcn_struct: *mut sSirProbeRespBeacon, mut bcn_prm: *mut tUpdateBeaconParams, mut session: *mut pe_session, mut phy_mode: u32) {
    let mut mac_hdr: *mut sSirMacMgmtHdr = (((*(((rx_pkt_info) as *mut packetmeta))).mpdu_hdr_ptr) as *mut sSirMacMgmtHdr);
    if (!(((*(session)).htCapability) != 0)) {
        return;
    }
    if (((*(bcn_struct)).chan_freq) != ((*(session)).curr_op_freq)) {
        return;
    }
    if (((((!((((*(bcn_struct)).HTInfo).present) != 0))) || ((((3 as i32)) == (((sDot11fIEHTInfo::__bf_get_opMode((((&raw mut (*(bcn_struct)).HTInfo)) as *const sDot11fIEHTInfo))) as i32)))))) || ((((1 as i32)) == (((sDot11fIEHTInfo::__bf_get_opMode((((&raw mut (*(bcn_struct)).HTInfo)) as *const sDot11fIEHTInfo))) as i32))))) {
        lim_update_overlap_sta_param(mac_ctx, (((&raw mut (*(mac_hdr)).bssId)) as *mut u8), (((&raw mut (*(session)).gLimOverlap11aParams)) as *mut sLimProtStaParams));
        if (((((((*(session)).gLimOverlap11aParams).numSta) as i32)) != 0) && ((!((((*(session)).gLimOverlap11aParams).protectionEnabled) != 0)))) {
            lim_update_11a_protection(mac_ctx, (((1 as i32)) as u8), (((1 as i32)) as u8), bcn_prm, session);
        }
        return;
    }
    if (((2 as i32)) != (((sDot11fIEHTInfo::__bf_get_opMode((((&raw mut (*(bcn_struct)).HTInfo)) as *const sDot11fIEHTInfo))) as i32))) {
        return;
    }
    lim_update_overlap_sta_param(mac_ctx, (((&raw mut (*(mac_hdr)).bssId)) as *mut u8), (((&raw mut (*(session)).gLimOverlapHt20Params)) as *mut sLimProtStaParams));
    if (((((((*(session)).gLimOverlapHt20Params).numSta) as i32)) != 0) && ((!((((*(session)).gLimOverlapHt20Params).protectionEnabled) != 0)))) {
        lim_enable_ht20_protection(mac_ctx, (((1 as i32)) as u8), (((1 as i32)) as u8), bcn_prm, session);
    }
}

// source line 102
unsafe extern "C" fn ap_beacon_process_24_ghz(mut mac_ctx: *mut mac_context, mut rx_pkt_info: *mut u8, mut bcn_struct: *mut sSirProbeRespBeacon, mut bcn_prm: *mut tUpdateBeaconParams, mut session: *mut pe_session, mut phy_mode: u32) {
    let mut mac_hdr: *mut sSirMacMgmtHdr = (((*(((rx_pkt_info) as *mut packetmeta))).mpdu_hdr_ptr) as *mut sSirMacMgmtHdr);
    let mut tmp_exp: bool = ((0 as i32)) != 0;
    if ((((phy_mode) == ((((2 as i32)) as u32)))) && ((((0 as i32)) == ((((*(session)).htCapability) as i32))))) {
        if (((*(bcn_struct)).chan_freq) != ((*(session)).curr_op_freq)) {
            return;
        }
        tmp_exp = (((((!(((*(bcn_struct)).erpPresent) != 0))) && ((!((((*(bcn_struct)).HTInfo).present) != 0))))) || ((((((!(((*((*(mac_ctx)).mlme_cfg)).sta).ignore_peer_erp_info))) && (((((*(bcn_struct)).erpPresent) as i32)) != 0))) && ((((((sSirMacErpInfo::__bf_get_useProtection((((&raw mut (*(bcn_struct)).erpIEInfo)) as *const sSirMacErpInfo))) as i32)) != 0) || ((((sSirMacErpInfo::__bf_get_nonErpPresent((((&raw mut (*(bcn_struct)).erpIEInfo)) as *const sSirMacErpInfo))) as i32)) != 0))))));
        if (!(tmp_exp)) {
            return;
        }
        if wlan_cm_get_ese_assoc((*(mac_ctx)).pdev, pe_session::__fld_get_vdev_id(((session) as *const pe_session))) {
            qdf_trace_msg((((53 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: [INFOLOG]ESE 11g erpPresent=%d useProtection=%d nonErpPresent=%d\0".as_ptr()) as *const u8), ((b"ap_beacon_process_24_ghz\0".as_ptr()) as *const u8), (((*(bcn_struct)).erpPresent) as i32), ((sSirMacErpInfo::__bf_get_useProtection((((&raw mut (*(bcn_struct)).erpIEInfo)) as *const sSirMacErpInfo))) as i32), ((sSirMacErpInfo::__bf_get_nonErpPresent((((&raw mut (*(bcn_struct)).erpIEInfo)) as *const sSirMacErpInfo))) as i32));
        }
        lim_enable_overlap11g_protection(mac_ctx, bcn_prm, mac_hdr, session);
        return;
    }
    if (!(((*(session)).htCapability) != 0)) {
        return;
    }
    if (((*(bcn_struct)).chan_freq) != ((*(session)).curr_op_freq)) {
        return;
    }
    tmp_exp = (((((!(((*(bcn_struct)).erpPresent) != 0))) && ((!((((*(bcn_struct)).HTInfo).present) != 0))))) || ((((((!(((*((*(mac_ctx)).mlme_cfg)).sta).ignore_peer_erp_info))) && (((((*(bcn_struct)).erpPresent) as i32)) != 0))) && ((((((sSirMacErpInfo::__bf_get_useProtection((((&raw mut (*(bcn_struct)).erpIEInfo)) as *const sSirMacErpInfo))) as i32)) != 0) || ((((sSirMacErpInfo::__bf_get_nonErpPresent((((&raw mut (*(bcn_struct)).erpIEInfo)) as *const sSirMacErpInfo))) as i32)) != 0))))));
    if tmp_exp {
        if wlan_cm_get_ese_assoc((*(mac_ctx)).pdev, pe_session::__fld_get_vdev_id(((session) as *const pe_session))) {
            qdf_trace_msg((((53 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: [INFOLOG]ESE 11g erpPresent=%d useProtection=%d nonErpPresent=%d\0".as_ptr()) as *const u8), ((b"ap_beacon_process_24_ghz\0".as_ptr()) as *const u8), (((*(bcn_struct)).erpPresent) as i32), ((sSirMacErpInfo::__bf_get_useProtection((((&raw mut (*(bcn_struct)).erpIEInfo)) as *const sSirMacErpInfo))) as i32), ((sSirMacErpInfo::__bf_get_nonErpPresent((((&raw mut (*(bcn_struct)).erpIEInfo)) as *const sSirMacErpInfo))) as i32));
        }
        lim_enable_overlap11g_protection(mac_ctx, bcn_prm, mac_hdr, session);
    }
    tmp_exp = ((((((((*(bcn_struct)).erpPresent) as i32)) != 0) && ((!((((((sSirMacErpInfo::__bf_get_useProtection((((&raw mut (*(bcn_struct)).erpIEInfo)) as *const sSirMacErpInfo))) as i32)) != 0) || ((((sSirMacErpInfo::__bf_get_nonErpPresent((((&raw mut (*(bcn_struct)).erpIEInfo)) as *const sSirMacErpInfo))) as i32)) != 0))))))) && ((!((((*(bcn_struct)).HTInfo).present) != 0))));
    if tmp_exp {
        lim_update_overlap_sta_param(mac_ctx, (((&raw mut (*(mac_hdr)).bssId)) as *mut u8), (((&raw mut (*(session)).gLimOverlap11gParams)) as *mut sLimProtStaParams));
        if (((((((*(session)).gLimOverlap11gParams).numSta) as i32)) != 0) && ((!((((*(session)).gLimOverlap11gParams).protectionEnabled) != 0)))) {
            lim_enable_ht_protection_from11g(mac_ctx, (((1 as i32)) as u8), (((1 as i32)) as u8), bcn_prm, session);
        }
    }
    if (!((((*(bcn_struct)).HTInfo).present) != 0)) {
        return;
    }
    if (((((1 as i32)) == (((sDot11fIEHTInfo::__bf_get_opMode((((&raw mut (*(bcn_struct)).HTInfo)) as *const sDot11fIEHTInfo))) as i32)))) && ((!(((*((*(mac_ctx)).mlme_cfg)).sap_protection_cfg).ignore_peer_ht_opmode)))) {
        if (((((((1 as i32)) as u32)) == (((*(mac_ctx)).lim).gHTOperMode))) || ((((((3 as i32)) as u32)) == (((*(mac_ctx)).lim).gHTOperMode)))) {
            return;
        }
        lim_update_overlap_sta_param(mac_ctx, (((&raw mut (*(mac_hdr)).bssId)) as *mut u8), (((&raw mut (*(session)).gLimOverlap11gParams)) as *mut sLimProtStaParams));
        if (((((((*(session)).gLimOverlap11gParams).numSta) as i32)) != 0) && ((!((((*(session)).gLimOverlap11gParams).protectionEnabled) != 0)))) {
            lim_enable_ht_protection_from11g(mac_ctx, (((1 as i32)) as u8), (((1 as i32)) as u8), bcn_prm, session);
        }
        return;
    }
    if (((2 as i32)) == (((sDot11fIEHTInfo::__bf_get_opMode((((&raw mut (*(bcn_struct)).HTInfo)) as *const sDot11fIEHTInfo))) as i32))) {
        lim_update_overlap_sta_param(mac_ctx, (((&raw mut (*(mac_hdr)).bssId)) as *mut u8), (((&raw mut (*(session)).gLimOverlapHt20Params)) as *mut sLimProtStaParams));
        if (((((((*(session)).gLimOverlapHt20Params).numSta) as i32)) != 0) && ((!((((*(session)).gLimOverlapHt20Params).protectionEnabled) != 0)))) {
            lim_enable_ht20_protection(mac_ctx, (((1 as i32)) as u8), (((1 as i32)) as u8), bcn_prm, session);
        }
    }
}

// source line 225
unsafe extern "C" fn ap_beacon_process(mut mac_ctx: *mut mac_context, mut rx_pkt_info: *mut u8, mut bcn_struct: *mut sSirProbeRespBeacon, mut bcn_prm: *mut tUpdateBeaconParams, mut session: *mut pe_session) {
    let mut phy_mode: u32 = 0 as u32;
    let mut rf_band: u32 = (((3 as i32)) as u32);
    rf_band = (*(session)).limRFBand;
    lim_get_phy_mode(mac_ctx, (((&raw mut (phy_mode))) as *mut u32), session);
    if (((((1 as i32)) as u32)) == (rf_band)) {
        ap_beacon_process_5_ghz(mac_ctx, rx_pkt_info, bcn_struct, bcn_prm, session, phy_mode);
    } else {
        if (((0 as u32)) == (rf_band)) {
            ap_beacon_process_24_ghz(mac_ctx, rx_pkt_info, bcn_struct, bcn_prm, session, phy_mode);
        }
    }
}

// source line 261
unsafe extern "C" fn sch_bcn_process_sta(mut mac_ctx: *mut mac_context, mut bcn: *mut sSirProbeRespBeacon, mut rx_pkt_info: *mut u8, mut session: *mut pe_session, mut beaconParams: *mut tUpdateBeaconParams, mut sendProbeReq: *mut u8, mut pMh: *mut sSirMacMgmtHdr) -> bool {
    let mut bi: u32 = 0 as u32;
    let mut sta: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut status: u32 = 0 as u32;
    if (((*(bcn)).chan_freq) != ((*(session)).curr_op_freq)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel Change freq from %d --> %d - Ignoring beacon!\0".as_ptr()) as *const u8), ((b"sch_bcn_process_sta\0".as_ptr()) as *const u8), (*(session)).curr_op_freq, (*(bcn)).chan_freq);
        return ((0 as i32)) != 0;
    }
    if ((((((*(bcn)).channelSwitchPresent) as i32)) != 0) && ((((wma_is_csa_offload_enabled()) as i32)) != 0)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ignore bcn as channel switch IE present and csa offload is enabled\0".as_ptr()) as *const u8), ((b"sch_bcn_process_sta\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    lim_detect_change_in_ap_capabilities(mac_ctx, bcn, session, ((1 as i32)) != 0);
    (*(beaconParams)).bss_idx = pe_session::__fld_get_vdev_id(((session) as *const pe_session));
    qdf_mem_copy((((((((&raw mut (*(session)).lastBeaconTimeStamp)) as *mut u64)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(bcn)).timeStamp)) as *mut u32)) as *mut u8)) as *const core::ffi::c_void), (((8u64)) as u32));
    { let __lp = ((&raw mut (*(session)).currentBssBeaconCnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((((*(session)).bcon_dtim_period) as i32)) != (((core::ptr::read_unaligned(((&raw mut ((*(bcn)).tim).dtimPeriod)) as *const u8)) as i32))) {
        (*(session)).bcon_dtim_period = core::ptr::read_unaligned(((&raw mut ((*(bcn)).tim).dtimPeriod)) as *const u8);
        lim_send_set_dtim_period(mac_ctx, core::ptr::read_unaligned(((&raw mut ((*(bcn)).tim).dtimPeriod)) as *const u8), session);
    }
    {
    }
    {
    }
    bi = ((((*(session)).beaconParams).beaconInterval) as u32);
    if ((bi) != ((((*(bcn)).beaconInterval) as u32))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Beacon interval changed from %d to %d\0".as_ptr()) as *const u8), (((*(bcn)).beaconInterval) as i32), bi);
        bi = (((*(bcn)).beaconInterval) as u32);
        ((*(session)).beaconParams).beaconInterval = ((bi) as u16);
        { let __lp = ((&raw mut (*(beaconParams)).paramChangeBitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
        (*(beaconParams)).beaconInterval = ((bi) as u16);
    }
    if ((*(bcn)).cfPresent) != 0 {
        if (!(((((((core::ptr::read_unaligned(((&raw mut ((*(bcn)).cfParamSet).cfpPeriod)) as *const u8)) as i32)) >= ((0 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut ((*(bcn)).cfParamSet).cfpPeriod)) as *const u8)) as i32)) <= ((255 as i32))))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in setting CFG item CFP Period\0".as_ptr()) as *const u8), ((b"sch_bcn_process_sta\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        ((*((*(mac_ctx)).mlme_cfg)).rates).cfp_period = core::ptr::read_unaligned(((&raw mut ((*(bcn)).cfParamSet).cfpPeriod)) as *const u8);
    }
    if ((*(bcn)).timPresent) != 0 {
        if ((((((core::ptr::read_unaligned(((&raw mut ((*(bcn)).tim).dtimPeriod)) as *const u8)) as i32)) >= ((0 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut ((*(bcn)).tim).dtimPeriod)) as *const u8)) as i32)) <= ((65535 as i32))))) {
            ((*((*(mac_ctx)).mlme_cfg)).sap_cfg).dtim_interval = ((core::ptr::read_unaligned(((&raw mut ((*(bcn)).tim).dtimPeriod)) as *const u8)) as u16);
        }
    }
    if ((((((*(mac_ctx)).lim).gLimProtectionControl) as i32)) != ((0 as i32))) {
        lim_decide_sta_protection(mac_ctx, bcn, beaconParams, session);
    }
    if ((*(bcn)).erpPresent) != 0 {
        if (sSirMacErpInfo::__bf_get_barkerPreambleMode((((&raw mut (*(bcn)).erpIEInfo)) as *const sSirMacErpInfo))) != 0 {
            lim_enable_short_preamble(mac_ctx, (0 as u8), beaconParams, session);
        } else {
            lim_enable_short_preamble(mac_ctx, (((1 as i32)) as u8), beaconParams, session);
        }
    }
    lim_update_short_slot(mac_ctx, bcn, beaconParams, session);
    sta = dph_get_hash_entry(mac_ctx, (((1 as i32)) as u16), (((&raw mut ((*(session)).dph).dphHashTable)) as *mut dph_hash_table));
    if ((((((((*(bcn)).wmeEdcaPresent) as i32)) != 0) && ((((pe_session::__bf_get_limWmeEnabled(((session) as *const pe_session))) as i32)) != 0))) || (((((((*(bcn)).edcaPresent) as i32)) != 0) && ((((pe_session::__bf_get_limQosEnabled(((session) as *const pe_session))) as i32)) != 0)))) {
        if ((((sSirMacQosInfo::__bf_get_count((((&raw mut ((*(bcn)).edcaParams).qosInfo)) as *const sSirMacQosInfo))) as i32)) != ((((*(session)).gLimEdcaParamSetCount) as i32))) {
            qdf_mem_copy((((((&raw mut ((*(sta)).qos).peer_edca_params)) as *mut sSirMacEdcaParamSetIE)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn)).edcaParams)) as *mut sSirMacEdcaParamSetIE)) as *const core::ffi::c_void), (((24u64)) as u32));
            status = sch_beacon_edca_process(mac_ctx, (((&raw mut (*(bcn)).edcaParams)) as *mut sSirMacEdcaParamSetIE), session);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: EDCA parameter processing error\0".as_ptr()) as *const u8), ((b"sch_bcn_process_sta\0".as_ptr()) as *const u8));
            } else {
                if !(sta).is_null() {
                    lim_set_active_edca_params(mac_ctx, (((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord), session);
                    lim_send_edca_params(mac_ctx, (((&raw mut (*(session)).gLimEdcaParamsActive)) as *mut sSirMacEdcaParamRecord), ((pe_session::__fld_get_vdev_id(((session) as *const pe_session))) as u16), ((0 as i32)) != 0);
                    sch_qos_concurrency_update();
                } else {
                    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Self Entry missing in Hash Table\0".as_ptr()) as *const u8), ((b"sch_bcn_process_sta\0".as_ptr()) as *const u8));
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    if ((((((((*(bcn)).qosCapabilityPresent) as i32)) != 0) && ((((pe_session::__bf_get_limQosEnabled(((session) as *const pe_session))) as i32)) != 0))) && (((((sSirMacQosInfo::__bf_get_count((((&raw mut ((*(bcn)).qosCapability).qosInfo)) as *const sSirMacQosInfo))) as i32)) != ((((*(session)).gLimEdcaParamSetCount) as i32))))) {
        (*(sendProbeReq)) = (((1 as i32)) as u8);
    }
    return ((1 as i32)) != 0;
}

// source line 392
unsafe extern "C" fn sch_bcn_update_he_ies(mut mac_ctx: *mut mac_context, mut sta_ds: *mut sDphHashNode, mut session: *mut pe_session, mut bcn: *mut sSirProbeRespBeacon, mut mac_hdr: *mut sSirMacMgmtHdr) {
    let mut session_bss_col_disabled_flag: u8 = 0 as u8;
    let mut anything_changed: bool = ((0 as i32)) != 0;
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    if ((((((*(session)).is_session_obss_color_collision_det_enabled) as i32)) != 0) || ((!(!((*(session)).vdev).is_null())))) {
        return;
    }
    des_chan = wlan_vdev_mlme_get_des_chan((*(session)).vdev);
    if (((!(!(des_chan).is_null()))) || ((!(({ let mut mode: u32 = (*(des_chan)).ch_phymode;
((((((((((((((((((((((mode) == ((((21 as i32)) as u32)))) || (((mode) == ((((22 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) as i32) }) != 0)))) {
        return;
    }
    if (((((((*(session)).he_op).present) as i32)) != 0) && ((((((*(bcn)).he_op).present) as i32)) != 0)) {
        if (((((((*(bcn)).vendor_he_bss_color_change).present) as i32)) != 0) && (((((sDot11fIEhe_op::__bf_get_bss_color((((&raw mut (*(session)).he_op)) as *const sDot11fIEhe_op))) as i32)) != (((sDot11fIEbss_color_change::__bf_get_new_color((((&raw mut (*(bcn)).vendor_he_bss_color_change)) as *const sDot11fIEbss_color_change))) as i32))))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"bss color changed from [%d] to [%d]\0".as_ptr()) as *const u8), ((sDot11fIEhe_op::__bf_get_bss_color((((&raw mut (*(session)).he_op)) as *const sDot11fIEhe_op))) as i32), ((sDot11fIEbss_color_change::__bf_get_new_color((((&raw mut (*(bcn)).vendor_he_bss_color_change)) as *const sDot11fIEbss_color_change))) as i32));
            sDot11fIEhe_op::__bf_set_bss_color((((&raw mut (*(session)).he_op)) as *mut sDot11fIEhe_op), sDot11fIEbss_color_change::__bf_get_new_color((((&raw mut (*(bcn)).vendor_he_bss_color_change)) as *const sDot11fIEbss_color_change)));
            anything_changed = ((1 as i32)) != 0;
        }
        session_bss_col_disabled_flag = sDot11fIEhe_op::__bf_get_bss_col_disabled((((&raw mut (*(session)).he_op)) as *const sDot11fIEhe_op));
        if ((((session_bss_col_disabled_flag) as i32)) != (((sDot11fIEhe_op::__bf_get_bss_col_disabled((((&raw mut (*(bcn)).he_op)) as *const sDot11fIEhe_op))) as i32))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"color disable flag changed from [%d] to [%d]\0".as_ptr()) as *const u8), ((sDot11fIEhe_op::__bf_get_bss_col_disabled((((&raw mut (*(session)).he_op)) as *const sDot11fIEhe_op))) as i32), ((sDot11fIEhe_op::__bf_get_bss_col_disabled((((&raw mut (*(bcn)).he_op)) as *const sDot11fIEhe_op))) as i32));
            sDot11fIEhe_op::__bf_set_bss_col_disabled((((&raw mut (*(session)).he_op)) as *mut sDot11fIEhe_op), sDot11fIEhe_op::__bf_get_bss_col_disabled((((&raw mut (*(bcn)).he_op)) as *const sDot11fIEhe_op)));
            anything_changed = ((1 as i32)) != 0;
        }
    }
    if anything_changed {
        lim_send_he_ie_update(mac_ctx, session);
    }
}

// source line 444
unsafe extern "C" fn sch_bcn_update_opmode_change(mut mac_ctx: *mut mac_context, mut sta_ds: *mut sDphHashNode, mut session: *mut pe_session, mut bcn: *mut sSirProbeRespBeacon, mut mac_hdr: *mut sSirMacMgmtHdr) {
    let mut ch_bw: u32 = 0 as u32;
    let mut ch_width: u32 = (0 as u32);
    let mut vht_caps: *mut sDot11fIEVHTCaps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEVHTCaps);
    let mut vht_op: *mut sDot11fIEVHTOperation = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEVHTOperation);
    let mut bcn_vht_chwidth: u8 = (0 as u8);
    if (*(session)).ch_switch_in_progress {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Ignore opmode change as channel switch is in progress\0".as_ptr()) as *const u8));
        return;
    }
    if (sDot11fIEeht_op::__bf_get_eht_op_information_present((((&raw mut (*(bcn)).eht_op)) as *const sDot11fIEeht_op))) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Ignore opmode change as there is EHT operation information\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(bcn)).VHTCaps).present) != 0 {
        vht_caps = (((&raw mut (*(bcn)).VHTCaps)) as *mut sDot11fIEVHTCaps);
        vht_op = (((&raw mut (*(bcn)).VHTOperation)) as *mut sDot11fIEVHTOperation);
    } else {
        if ((((*(bcn)).vendor_vht_ie).VHTCaps).present) != 0 {
            vht_caps = (((&raw mut ((*(bcn)).vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps);
            vht_op = (((&raw mut ((*(bcn)).vendor_vht_ie).VHTOperation)) as *mut sDot11fIEVHTOperation);
        }
    }
    if (((!(((*(session)).vhtCapability) != 0))) || ((!(((((!(vht_op).is_null()) && (((((*(vht_op)).present) as i32)) != 0))) && (!(vht_caps).is_null())))))) {
        return;
    }
    if (((*(bcn)).OperatingMode).present) != 0 {
        lim_update_nss(mac_ctx, sta_ds, sDot11fIEOperatingMode::__bf_get_rxNSS((((&raw mut (*(bcn)).OperatingMode)) as *const sDot11fIEOperatingMode)), session);
        ch_width = lim_get_omn_channel_width((((&raw mut (*(bcn)).OperatingMode)) as *mut sDot11fIEOperatingMode));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"OMN IE present in bcn/probe rsp, ie width: %d ch_width: %d\0".as_ptr()) as *const u8), ((sDot11fIEOperatingMode::__bf_get_chanWidth((((&raw mut (*(bcn)).OperatingMode)) as *const sDot11fIEOperatingMode))) as i32), ch_width);
        lim_update_omn_ie_ch_width((*(session)).vdev, ch_width);
    }
    bcn_vht_chwidth = ((lim_get_vht_ch_width(vht_caps, vht_op, (((&raw mut (*(bcn)).HTInfo)) as *mut sDot11fIEHTInfo), (((&raw mut (*(bcn)).HTCaps)) as *mut sDot11fIEHTCaps), (((&raw mut (*(bcn)).OperatingMode)) as *mut sDot11fIEOperatingMode))) as u8);
    lim_update_channel_width(mac_ctx, sta_ds, session, ((bcn_vht_chwidth) as u32), (((&raw mut (ch_bw))) as *mut u32));
}

// source line 511
unsafe extern "C" fn lim_detect_change_in_srp(mut mac_ctx: *mut mac_context, mut sta: *mut sDphHashNode, mut session: *mut pe_session, mut bcn: *mut sSirProbeRespBeacon) {
    let mut sr_ie: sDot11fIEspatial_reuse = core::mem::zeroed::<sDot11fIEspatial_reuse>();
    let mut ret: i32 = (0 as i32);
    sr_ie = ((*(sta)).parsed_ies).srp_ie;
    if ((((((sr_ie).present) as i32)) != 0) || ((((((*(bcn)).srp_ie).present) as i32)) != 0)) {
        ret = qdf_mem_cmp((((((&raw mut (sr_ie))) as *mut sDot11fIEspatial_reuse)) as *const core::ffi::c_void), (((((&raw mut (*(bcn)).srp_ie)) as *mut sDot11fIEspatial_reuse)) as *const core::ffi::c_void), (21u64));
        if (ret) != 0 {
            ((*(sta)).parsed_ies).srp_ie = (*(bcn)).srp_ie;
            lim_update_vdev_sr_elements(session, sta);
            lim_handle_sr_cap((*(session)).vdev, (((2 as i32)) as u32));
        }
    }
}

// source line 546
unsafe extern "C" fn sch_bcn_process_sta_opmode(mut mac_ctx: *mut mac_context, mut bcn: *mut sSirProbeRespBeacon, mut rx_pkt_info: *mut u8, mut session: *mut pe_session, mut beaconParams: *mut tUpdateBeaconParams, mut sendProbeReq: *mut u8, mut pMh: *mut sSirMacMgmtHdr) {
    let mut sta: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut aid: u16 = 0 as u16;
    sta = dph_lookup_hash_entry(mac_ctx, (((&raw mut (*(pMh)).sa)) as *mut u8), (((&raw mut (aid))) as *mut u16), (((&raw mut ((*(session)).dph).dphHashTable)) as *mut dph_hash_table));
    if (!(!(sta).is_null())) {
        return;
    }
    sch_bcn_update_opmode_change(mac_ctx, sta, session, bcn, pMh);
    sch_bcn_update_he_ies(mac_ctx, sta, session, bcn, pMh);
    lim_detect_change_in_srp(mac_ctx, sta, session, bcn);
    return;
}

// source line 577
unsafe extern "C" fn get_local_power_constraint_beacon(mut bcn: *mut sSirProbeRespBeacon, mut local_constraint: *mut i8, mut is_power_constraint_abs: *mut bool) {
    if (((*(bcn)).eseTxPwr).present) != 0 {
        (*(local_constraint)) = ((((*(bcn)).eseTxPwr).power_limit) as i8);
        (*(is_power_constraint_abs)) = ((1 as i32)) != 0;
    }
}

// source line 597
unsafe extern "C" fn __sch_beacon_process_for_session(mut mac_ctx: *mut mac_context, mut bcn: *mut sSirProbeRespBeacon, mut rx_pkt_info: *mut u8, mut session: *mut pe_session) {
    let mut beaconParams: tUpdateBeaconParams = core::mem::zeroed::<tUpdateBeaconParams>();
    let mut sendProbeReq: u8 = (0 as u8);
    let mut pMh: *mut sSirMacMgmtHdr = (((*(((rx_pkt_info) as *mut packetmeta))).mpdu_hdr_ptr) as *mut sSirMacMgmtHdr);
    let mut local_constraint: i8 = (0 as i8);
    let mut chan_freq: u32 = (0 as u32);
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut ap_constraint_change: bool = ((0 as i32)) != 0;
    let mut tpe_change: bool = ((0 as i32)) != 0;
    let mut allow_tpc: bool = ((0 as i32)) != 0;
    let mut regMax: i8 = (0 as i8);
    let mut maxTxPower: i8 = (0 as i8);
    let mut status: u32 = 0 as u32;
    let mut skip_tpe: bool = ((0 as i32)) != 0;
    let mut is_sap_go_switched_ch: bool = false;
    let mut pwr_type_6g: u32 = 0 as u32;
    let mut bpcc: u8 = 0 as u8;
    let mut cu_flag: bool = ((1 as i32)) != 0;
    let mut is_power_constraint_abs: bool = ((0 as i32)) != 0;
    let mut rf_mode_force_pwr_type: i8 = 0 as i8;
    if mlo_is_mld_sta((*(session)).vdev) {
        if (!(mlo_check_if_all_vdev_up((*(session)).vdev))) {
            __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"Ignore beacon processing, not all VDEVs are UP\0".as_ptr()) as *const u8));
            return;
        }
        cu_flag = ((0 as i32)) != 0;
        status = lim_get_bpcc_from_mlo_ie(bcn, (((&raw mut (bpcc))) as *mut u8));
        if (((0 as u32)) == (status)) {
            let mut link_id: u8 = wlan_vdev_get_link_id((*(session)).vdev);
            cu_flag = lim_check_cu_happens((*(session)).vdev, link_id, bpcc);
        }
        lim_process_ml_reconfig(mac_ctx, session, rx_pkt_info);
        lim_process_beacon_eht_op(session, bcn);
    }
    if (!(cu_flag)) {
        return;
    }
    qdf_mem_zero((((((&raw mut (beaconParams))) as *mut tUpdateBeaconParams)) as *mut core::ffi::c_void), (((28u64)) as u32));
    (beaconParams).paramChangeBitmap = (0 as u16);
    if (((*(session)).limSystemRole) == ((((2 as i32)) as u32))) {
        is_sap_go_switched_ch = wlan_vdev_mlme_is_sap_go_move_before_sta((*(session)).vdev);
        if is_sap_go_switched_ch {
            policy_mgr_sta_sap_dfs_enforce_scc((*(mac_ctx)).psoc, pe_session::__fld_get_vdev_id(((session) as *const pe_session)));
        }
        if (((0 as i32)) == (((sch_bcn_process_sta(mac_ctx, bcn, rx_pkt_info, session, (((&raw mut (beaconParams))) as *mut tUpdateBeaconParams), (((&raw mut (sendProbeReq))) as *mut u8), pMh)) as i32))) {
            return;
        }
    }
    if (((((!(((((((*(session)).vhtCapability) as i32)) != 0) && ((((((((*(bcn)).OperatingMode).present) as i32)) != 0) || ((((((*(bcn)).VHTOperation).present) as i32)) != 0))))))) && (((((*(session)).htCapability) as i32)) != 0))) && ((((((*(bcn)).HTInfo).present) as i32)) != 0)) {
        lim_update_sta_run_time_ht_switch_chnl_params(mac_ctx, (((&raw mut (*(bcn)).HTInfo)) as *mut sDot11fIEHTInfo), session);
    }
    if (((*(session)).limSystemRole) == ((((2 as i32)) as u32))) {
        sch_bcn_process_sta_opmode(mac_ctx, bcn, rx_pkt_info, session, (((&raw mut (beaconParams))) as *mut tUpdateBeaconParams), (((&raw mut (sendProbeReq))) as *mut u8), pMh);
    }
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj((*(session)).vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"__sch_beacon_process_for_session\0".as_ptr()) as *const u8));
        return;
    }
    if (!(wlan_reg_is_6ghz_chan_freq((((*(bcn)).chan_freq) as u16)))) {
        skip_tpe = wlan_mlme_skip_tpe((*(mac_ctx)).psoc);
    } else {
        if (!(((*((((&raw mut ((*(bcn)).countryInfoParam).countryString)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel is 6G but country IE not present\0".as_ptr()) as *const u8), ((b"__sch_beacon_process_for_session\0".as_ptr()) as *const u8));
            return;
        }
        if (sDot11fIEhe_op::__bf_get_oper_info_6g_present((((&raw mut (*(bcn)).he_op)) as *const sDot11fIEhe_op))) != 0 {
            (*(session)).ap_defined_power_type_6g = __anon_rec_18587cfda5e3::__bf_get_reg_info((((&raw mut (((*(bcn)).he_op).oper_info_6g).info)) as *const __anon_rec_18587cfda5e3));
            if lim_is_ap_power_type_6g_invalid(session) {
                (*(session)).ap_defined_power_type_6g = (((4 as i32)) as u8);
                __qdf_trace_noop((((53 as i32)) as u32), ((b"AP power type is invalid, defaulting to MAX_AP_TYPE\0".as_ptr()) as *const u8));
            }
        } else {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"AP power type is null, defaulting to MAX_AP_TYPE\0".as_ptr()) as *const u8));
            (*(session)).ap_defined_power_type_6g = (((4 as i32)) as u8);
        }
        status = wlan_mlme_get_rf_mode_force_pwr_type((*(mac_ctx)).psoc, (((&raw mut (rf_mode_force_pwr_type))) as *mut i8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get RF test mode for power type value\0".as_ptr()) as *const u8), ((b"__sch_beacon_process_for_session\0".as_ptr()) as *const u8));
            return;
        }
        status = wlan_reg_get_best_6g_power_type((*(mac_ctx)).psoc, (*(mac_ctx)).pdev, (((&raw mut (pwr_type_6g))) as *mut u32), (((*(session)).ap_defined_power_type_6g) as u32), (*(bcn)).chan_freq, rf_mode_force_pwr_type);
        if (((0 as u32)) != (status)) {
            return;
        }
        (*(session)).best_6g_power_type = ((pwr_type_6g) as u8);
        mlme_set_best_6g_power_type((*(session)).vdev, pwr_type_6g);
    }
    if (((((wlan_reg_is_ext_tpc_supported((*(mac_ctx)).psoc)) as i32)) != 0) && ((!((*(session)).sta_follows_sap_power)))) {
        tx_ops = wlan_reg_get_tx_ops((*(mac_ctx)).psoc);
        lim_parse_tpe_ie(mac_ctx, session, (((&raw mut (*(bcn)).transmit_power_env)) as *mut sDot11fIEtransmit_power_env), (*(bcn)).num_transmit_power_env, (((&raw mut (*(bcn)).he_op)) as *mut sDot11fIEhe_op), (((&raw mut (tpe_change))) as *mut bool));
        if ((*((*(mac_ctx)).mlme_cfg)).sta).allow_tpc_from_ap {
            get_local_power_constraint_beacon(bcn, (((&raw mut (local_constraint))) as *mut i8), (((&raw mut (is_power_constraint_abs))) as *mut bool));
            if ((((((((*(mac_ctx)).rrm).rrmPEContext).rrmEnable) as i32)) != 0) && (((((*(bcn)).powerConstraintPresent) as i32)) != 0)) {
                local_constraint = ((((*(bcn)).localPowerConstraint).localPowerConstraints) as i8);
                is_power_constraint_abs = ((0 as i32)) != 0;
            }
            allow_tpc = ((1 as i32)) != 0;
        }
        if (((((allow_tpc) as i32)) != 0) && (((((local_constraint) as i32)) != (((((*(mlme_obj)).reg_tpc_obj).ap_constraint_power) as i32))))) {
            ((*(mlme_obj)).reg_tpc_obj).ap_constraint_power = ((local_constraint) as u8);
            ((*(mlme_obj)).reg_tpc_obj).is_power_constraint_abs = is_power_constraint_abs;
            ap_constraint_change = ((1 as i32)) != 0;
        }
        if (((((((ap_constraint_change) as i32)) != 0) || ((((((tpe_change) as i32)) != 0) && ((!(skip_tpe))))))) || (((((*(session)).cal_tpc_post_csa) as i32)) != 0)) {
            lim_calculate_tpc(mac_ctx, session);
            (*(session)).cal_tpc_post_csa = ((0 as i32)) != 0;
            if ((*(tx_ops)).set_tpc_power).is_some() {
                (((*(tx_ops)).set_tpc_power).unwrap_unchecked())((*(mac_ctx)).psoc, pe_session::__fld_get_vdev_id(((session) as *const pe_session)), (((&raw mut (*(mlme_obj)).reg_tpc_obj)) as *mut reg_tpc_power_info));
            }
        }
    } else {
        if (!((*(session)).sta_follows_sap_power)) {
            regMax = ((wlan_reg_get_channel_reg_power_for_freq((*(mac_ctx)).pdev, (*(session)).curr_op_freq)) as i8);
            local_constraint = regMax;
            if ((*((*(mac_ctx)).mlme_cfg)).sta).allow_tpc_from_ap {
                get_local_power_constraint_beacon(bcn, (((&raw mut (local_constraint))) as *mut i8), (((&raw mut (is_power_constraint_abs))) as *mut bool));
                if ((((((((*(mac_ctx)).rrm).rrmPEContext).rrmEnable) as i32)) != 0) && (((((*(bcn)).powerConstraintPresent) as i32)) != 0)) {
                    local_constraint = regMax;
                    { let __old = local_constraint; let __nv = __old.wrapping_sub(((((((*(bcn)).localPowerConstraint).localPowerConstraints) as i32)) as i8)); local_constraint = __nv; __nv };
                    is_power_constraint_abs = ((0 as i32)) != 0;
                }
            }
            ((*(mlme_obj)).reg_tpc_obj).is_power_constraint_abs = is_power_constraint_abs;
            (*((((&raw mut ((*(mlme_obj)).reg_tpc_obj).reg_max)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((regMax) as u8);
            ((*(mlme_obj)).reg_tpc_obj).ap_constraint_power = ((local_constraint) as u8);
            (*((((&raw mut ((*(mlme_obj)).reg_tpc_obj).frequency)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(session)).curr_op_freq;
            maxTxPower = ((lim_get_max_tx_power(mac_ctx, mlme_obj)) as i8);
            if ((((maxTxPower) as i32)) != ((((*(session)).maxTxPower) as i32))) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"New maxTx power %d, old pwr %d\0".as_ptr()) as *const u8), ((maxTxPower) as i32), (((*(session)).maxTxPower) as i32));
                __qdf_trace_noop((((53 as i32)) as u32), ((b"regMax %d, local %d\0".as_ptr()) as *const u8), ((regMax) as i32), ((local_constraint) as i32));
                status = lim_send_set_max_tx_power_req(mac_ctx, maxTxPower, session);
                if ((status) == ((0 as u32))) {
                    (*(session)).maxTxPower = maxTxPower;
                }
            }
        }
    }
    if (((*(bcn)).HTInfo).present) != 0 {
        chan_freq = wlan_reg_legacy_chan_to_freq((*(mac_ctx)).pdev, ((*(bcn)).HTInfo).primaryChannel);
        lim_received_hb_handler(mac_ctx, chan_freq, session);
    } else {
        lim_received_hb_handler(mac_ctx, (*(bcn)).chan_freq, session);
    }
    if (sendProbeReq) != 0 {
        lim_send_probe_req_mgmt_frame(mac_ctx, (((&raw mut (*(session)).ssId)) as *mut sSirMacSSid), (((&raw mut (*(session)).bssId)) as *mut u8), (*(session)).curr_op_freq, (((&raw mut (*(session)).self_mac_addr)) as *mut u8), (((*(session)).dot11mode) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    }
    if (((((0 as i32)) == ((((((*(mac_ctx)).sap).SapDfsInfo).is_dfs_cac_timer_running) as i32)))) && (((((beaconParams).paramChangeBitmap) as i32)) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Beacon for session[%d] got changed param change bitmap: 0x%x\0".as_ptr()) as *const u8), (((*(session)).peSessionId) as i32), (((beaconParams).paramChangeBitmap) as i32));
        lim_send_beacon_params(mac_ctx, (((&raw mut (beaconParams))) as *mut tUpdateBeaconParams), session);
    }
    if (((*(session)).opmode) == ((((2 as i32)) as u32))) {
        if (*(session)).send_p2p_conf_frame {
            lim_p2p_oper_chan_change_confirm_action_frame(mac_ctx, (((&raw mut (*(session)).bssId)) as *mut u8), session);
            (*(session)).send_p2p_conf_frame = ((0 as i32)) != 0;
        }
        if (*(session)).post_csa_notify_cap {
            lim_send_channel_usage_req_notif_cap_action_frame(pe_session::__fld_get_vdev_id(((session) as *const pe_session)));
        }
    }
    lim_process_beacon_eht(mac_ctx, session, bcn);
    lim_process_bcn_prb_rsp_t2lm(mac_ctx, session, bcn);
}

// source line 844
unsafe extern "C" fn ap_update_bss_color_info(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut bss_color: u8) {
    if (!(!(session).is_null())) {
        return;
    }
    if ((((((bss_color) as i32)) < ((1 as i32)))) || (((((bss_color) as i32)) > ((63 as i32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid BSS color\0".as_ptr()) as *const u8), ((b"ap_update_bss_color_info\0".as_ptr()) as *const u8));
        return;
    }
    { let __lp = ((&raw mut ((*((((&raw mut (*(session)).bss_color_info)) as *mut bss_color_info)).wrapping_offset((((((bss_color) as i32)).wrapping_sub((1 as i32)))) as isize))).seen_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    ((*((((&raw mut (*(session)).bss_color_info)) as *mut bss_color_info)).wrapping_offset((((((bss_color) as i32)).wrapping_sub((1 as i32)))) as isize))).timestamp = qdf_get_system_timestamp();
}

// source line 861
unsafe extern "C" fn ap_get_new_bss_color(mut mac_ctx: *mut mac_context, mut session: *mut pe_session) -> u8 {
    let mut i: i32 = 0 as i32;
    let mut new_bss_color: u8 = 0 as u8;
    let mut color_info: bss_color_info = core::mem::zeroed::<bss_color_info>();
    let mut cur_timestamp: u64 = 0 as u64;
    if (!(!(session).is_null())) {
        return (0 as u8);
    }
    color_info = (*((((&raw mut (*(session)).bss_color_info)) as *mut bss_color_info)).wrapping_offset(((0 as i32)) as isize));
    new_bss_color = (0 as u8);
    cur_timestamp = qdf_get_system_timestamp();
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((63 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(session)).bss_color_info)) as *mut bss_color_info)).wrapping_offset((i) as isize))).seen_count) == ((0 as u64))) {
                new_bss_color = ((((i).wrapping_add((1 as i32)))) as u8);
                return new_bss_color;
            }
            if (((((color_info).seen_count) > (((*((((&raw mut (*(session)).bss_color_info)) as *mut bss_color_info)).wrapping_offset((i) as isize))).seen_count))) && (((((cur_timestamp).wrapping_sub(((*((((&raw mut (*(session)).bss_color_info)) as *mut bss_color_info)).wrapping_offset((i) as isize))).timestamp))) > ((((30000 as i32)) as u64))))) {
                color_info = (*((((&raw mut (*(session)).bss_color_info)) as *mut bss_color_info)).wrapping_offset((i) as isize));
                new_bss_color = ((((i).wrapping_add((1 as i32)))) as u8);
            }
        }
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"new bss color: %d\0".as_ptr()) as *const u8), ((new_bss_color) as i32));
    return new_bss_color;
}

// source line 892
unsafe extern "C" fn sch_check_bss_color_ie(mut mac_ctx: *mut mac_context, mut ap_session: *mut pe_session, mut bcn: *mut sSirProbeRespBeacon, mut bcn_prm: *mut tUpdateBeaconParams) {
    if (((((((*(ap_session)).he_op).present) as i32)) != 0) && ((!((sDot11fIEhe_op::__bf_get_bss_color((((&raw mut (*(ap_session)).he_op)) as *const sDot11fIEhe_op))) != 0)))) {
        if (((((((*(bcn)).he_op).present) as i32)) != 0) && (((((sDot11fIEhe_op::__bf_get_bss_color((((&raw mut (*(bcn)).he_op)) as *const sDot11fIEhe_op))) as i32)) == (((sDot11fIEhe_op::__bf_get_bss_color((((&raw mut (*(ap_session)).he_op)) as *const sDot11fIEhe_op))) as i32))))) {
            sDot11fIEhe_op::__bf_set_bss_col_disabled((((&raw mut (*(ap_session)).he_op)) as *mut sDot11fIEhe_op), (((1 as i32)) as u8));
            { let __lp = ((&raw mut (*(bcn_prm)).paramChangeBitmap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2048 as i32)) as u16))); *__lp = __nv; __nv };
            ((*(ap_session)).he_bss_color_change).countdown = (((10 as i32)) as u8);
            sDot11fIEbss_color_change::__bf_set_new_color((((&raw mut (*(ap_session)).he_bss_color_change)) as *mut sDot11fIEbss_color_change), ap_get_new_bss_color(mac_ctx, ap_session));
            sDot11fIEhe_op::__bf_set_bss_color((((&raw mut (*(ap_session)).he_op)) as *mut sDot11fIEhe_op), sDot11fIEbss_color_change::__bf_get_new_color((((&raw mut (*(ap_session)).he_bss_color_change)) as *const sDot11fIEbss_color_change)));
            (*(bcn_prm)).bss_color = ((sDot11fIEhe_op::__bf_get_bss_color((((&raw mut (*(ap_session)).he_op)) as *const sDot11fIEhe_op))) as u32);
            (*(bcn_prm)).bss_color_disabled = (sDot11fIEhe_op::__bf_get_bss_col_disabled((((&raw mut (*(ap_session)).he_op)) as *const sDot11fIEhe_op))) != 0;
            (*(ap_session)).bss_color_changing = (((1 as i32)) as u8);
        } else {
            if (((*(bcn)).he_op).present) != 0 {
                ap_update_bss_color_info(mac_ctx, ap_session, sDot11fIEhe_op::__bf_get_bss_color((((&raw mut (*(bcn)).he_op)) as *const sDot11fIEhe_op)));
            }
        }
    }
}

// source line 935
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_beacon_process_for_ap(mut mac_ctx: *mut mac_context, mut session_id: u8, mut rx_pkt_info: *mut u8, mut bcn: *mut sSirProbeRespBeacon) {
    let mut ap_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut bcn_prm: tUpdateBeaconParams = core::mem::zeroed::<tUpdateBeaconParams>();
    if (((!(!(bcn).is_null()))) || ((!(!(rx_pkt_info).is_null())))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"bcn %pK or rx_pkt_info %pKis NULL\0".as_ptr()) as *const u8), bcn, rx_pkt_info);
        return;
    }
    ap_session = pe_find_session_by_session_id(mac_ctx, session_id);
    if (!(!(ap_session).is_null())) {
        return;
    }
    if (!((((*(ap_session)).limSystemRole) == ((((1 as i32)) as u32))))) {
        return;
    }
    qdf_mem_zero((((((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams)) as *mut core::ffi::c_void), (((28u64)) as u32));
    (bcn_prm).paramChangeBitmap = (0 as u16);
    (bcn_prm).bss_idx = pe_session::__fld_get_vdev_id(((ap_session) as *const pe_session));
    if (!((*(ap_session)).is_session_obss_color_collision_det_enabled)) {
        sch_check_bss_color_ie(mac_ctx, ap_session, bcn, (((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams));
    }
    if (((((((*(ap_session)).gLimProtectionControl) as i32)) != ((0 as i32)))) && ((!((*(ap_session)).is_session_obss_offload_enabled)))) {
        ap_beacon_process(mac_ctx, rx_pkt_info, bcn, (((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams), ap_session);
    }
    if (((((0 as i32)) == ((((((*(mac_ctx)).sap).SapDfsInfo).is_dfs_cac_timer_running) as i32)))) && (((((bcn_prm).paramChangeBitmap) as i32)) != 0)) {
        sch_set_fixed_beacon_fields(mac_ctx, ap_session);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Beacon for PE session[%d] got changed\0".as_ptr()) as *const u8), (((*(ap_session)).peSessionId) as i32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"sending beacon param change bitmap: 0x%x\0".as_ptr()) as *const u8), (((bcn_prm).paramChangeBitmap) as i32));
        lim_send_beacon_params(mac_ctx, (((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams), ap_session);
    }
}

// source line 995
unsafe extern "C" fn sch_send_beacon_report(mut mac_ctx: *mut mac_context, mut beacon_struct: *mut sSirProbeRespBeacon, mut session: *mut pe_session) {
    let mut beacon_report: wlan_beacon_report = core::mem::zeroed::<wlan_beacon_report>();
    let mut sme_bcn_cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut wlan_beacon_report) -> u32> = ((*(mac_ctx)).lim).sme_bcn_rcv_callback;
    if (!((sme_bcn_cb).is_some())) {
        return;
    }
    if (!((((*(session)).limSystemRole) == ((((2 as i32)) as u32))))) {
        return;
    }
    if (sir_compare_mac_addr((((&raw mut (*(session)).bssId)) as *mut u8), (((&raw mut (*(beacon_struct)).bssid)) as *mut u8))) != 0 {
        qdf_mem_copy((((((&raw mut ((beacon_report).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(beacon_struct)).bssid)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
        qdf_mem_copy((((((&raw mut (beacon_report).time_stamp)) as *mut u64)) as *mut core::ffi::c_void), (((((&raw mut (*(beacon_struct)).timeStamp)) as *mut [u32; 2])) as *const core::ffi::c_void), (((8u64)) as u32));
        (beacon_report).beacon_interval = (*(beacon_struct)).beaconInterval;
        (beacon_report).frequency = (*(beacon_struct)).chan_freq;
        ((beacon_report).ssid).length = core::ptr::read_unaligned(((&raw mut ((*(beacon_struct)).ssId).length)) as *const u8);
        qdf_mem_copy((((((&raw mut ((beacon_report).ssid).ssid)) as *mut [u8; 32])) as *mut core::ffi::c_void), (((((&raw mut ((*(beacon_struct)).ssId).ssId)) as *mut [u8; 33])) as *const core::ffi::c_void), ((((beacon_report).ssid).length) as u32));
        (beacon_report).boot_time = qdf_do_div(qdf_get_monotonic_boottime(), (((1000 as i32)) as u32));
        (beacon_report).vdev_id = pe_session::__fld_get_vdev_id(((session) as *const pe_session));
        ((sme_bcn_cb).unwrap_unchecked())((*(mac_ctx)).hdd_handle, (((&raw mut (beacon_report))) as *mut wlan_beacon_report));
    }
}

// source line 1053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_beacon_process(mut mac_ctx: *mut mac_context, mut rx_pkt_info: *mut u8, mut session: *mut pe_session) {
    static mut bcn: sSirProbeRespBeacon = unsafe { core::mem::zeroed() };
    if (!(!(session).is_null())) {
        return;
    }
    if (((((*(session)).limSystemRole) == ((((2 as i32)) as u32)))) && ((((!(wlan_cm_is_vdev_connected((*(session)).vdev)))) || ((((mlo_mgr_is_link_switch_in_progress((*(session)).vdev)) as i32)) != 0)))) {
        __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"vdev %d, drop beacon\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((session) as *const pe_session))) as i32));
        return;
    }
    if ((sir_convert_beacon_frame2_struct(mac_ctx, rx_pkt_info, (((&raw mut (bcn))) as *mut sSirProbeRespBeacon))) != ((0 as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: beacon parsing failed\0".as_ptr()) as *const u8), ((b"sch_beacon_process\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    (*(session)).dtimPeriod = core::ptr::read_unaligned(((&raw mut ((bcn).tim).dtimPeriod)) as *const u8);
    sch_send_beacon_report(mac_ctx, (((&raw mut (bcn))) as *mut sSirProbeRespBeacon), session);
    __sch_beacon_process_for_session(mac_ctx, (((&raw mut (bcn))) as *mut sSirProbeRespBeacon), rx_pkt_info, session);
}

// source line 1102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_beacon_edca_process(mut mac: *mut mac_context, mut edca: *mut sSirMacEdcaParamSetIE, mut session: *mut pe_session) -> u32 {
    let mut follow_ap_edca: bool = false;
    let mut log_ptr: *mut host_log_qos_edca_pkt_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut host_log_qos_edca_pkt_type);
    if (!(!((*(mac)).mlme_cfg).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlme cfg\0".as_ptr()) as *const u8), ((b"sch_beacon_edca_process\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    follow_ap_edca = mlme_get_follow_ap_edca_flag((*(session)).vdev);
    (*(session)).gLimEdcaParamSetCount = sSirMacQosInfo::__bf_get_count((((&raw mut (*(edca)).qosInfo)) as *const sSirMacQosInfo));
    (*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(edca)).acbe)) as *const sSirMacEdcaParamRecord);
    (*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(edca)).acbk)) as *const sSirMacEdcaParamRecord);
    (*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(edca)).acvi)) as *const sSirMacEdcaParamRecord);
    (*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut (*(edca)).acvo)) as *const sSirMacEdcaParamRecord);
    if (((((((*((*(mac)).mlme_cfg)).edca_params).enable_edca_params) as i32)) != 0) && ((!(follow_ap_edca)))) {
        sSirMacAciAifsn::__bf_set_aifsn((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), (((((*((*(mac)).mlme_cfg)).edca_params).edca_ac_vo).vo_aifs) as u8));
        sSirMacAciAifsn::__bf_set_aifsn((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), (((((*((*(mac)).mlme_cfg)).edca_params).edca_ac_vi).vi_aifs) as u8));
        sSirMacAciAifsn::__bf_set_aifsn((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), (((((*((*(mac)).mlme_cfg)).edca_params).edca_ac_bk).bk_aifs) as u8));
        sSirMacAciAifsn::__bf_set_aifsn((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), (((((*((*(mac)).mlme_cfg)).edca_params).edca_ac_be).be_aifs) as u8));
        sSirMacCW::__bf_set_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *mut sSirMacCW), (((((*((*(mac)).mlme_cfg)).edca_params).edca_ac_vo).vo_cwmin) as u8));
        sSirMacCW::__bf_set_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *mut sSirMacCW), (((((*((*(mac)).mlme_cfg)).edca_params).edca_ac_vi).vi_cwmin) as u8));
        sSirMacCW::__bf_set_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *mut sSirMacCW), (((((*((*(mac)).mlme_cfg)).edca_params).edca_ac_bk).bk_cwmin) as u8));
        sSirMacCW::__bf_set_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *mut sSirMacCW), (((((*((*(mac)).mlme_cfg)).edca_params).edca_ac_be).be_cwmin) as u8));
        sSirMacCW::__bf_set_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *mut sSirMacCW), (((((*((*(mac)).mlme_cfg)).edca_params).edca_ac_vo).vo_cwmax) as u8));
        sSirMacCW::__bf_set_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *mut sSirMacCW), (((((*((*(mac)).mlme_cfg)).edca_params).edca_ac_vi).vi_cwmax) as u8));
        sSirMacCW::__bf_set_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *mut sSirMacCW), (((((*((*(mac)).mlme_cfg)).edca_params).edca_ac_bk).bk_cwmax) as u8));
        sSirMacCW::__bf_set_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *mut sSirMacCW), (((((*((*(mac)).mlme_cfg)).edca_params).edca_ac_be).be_cwmax) as u8));
    }
    {
        log_ptr = ((__qdf_mem_malloc((28u64), ((b"sch_beacon_edca_process\0".as_ptr()) as *const u8), (((1153 as i32)) as u32))) as *mut host_log_qos_edca_pkt_type);
        if !(log_ptr).is_null() {
            host_diag_log_set_code(((log_ptr) as *mut core::ffi::c_void), (((5274 as i32)) as u16));
            host_diag_log_set_length(((log_ptr) as *mut core::ffi::c_void), (((28u64)) as u16));
        }
    }
    if !(log_ptr).is_null() {
        (*(log_ptr)).aci_be = sSirMacAciAifsn::__bf_get_aci((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *const sSirMacAciAifsn));
        (*(log_ptr)).cw_be = ((((((((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)) << (((4 as i32)) as u32))) | (((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8);
        (*(log_ptr)).txoplimit_be = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).txoplimit)) as *const u16);
        (*(log_ptr)).aci_bk = sSirMacAciAifsn::__bf_get_aci((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *const sSirMacAciAifsn));
        (*(log_ptr)).cw_bk = ((((((((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)) << (((4 as i32)) as u32))) | (((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8);
        (*(log_ptr)).txoplimit_bk = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).txoplimit)) as *const u16);
        (*(log_ptr)).aci_vi = sSirMacAciAifsn::__bf_get_aci((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn));
        (*(log_ptr)).cw_vi = ((((((((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)) << (((4 as i32)) as u32))) | (((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8);
        (*(log_ptr)).txoplimit_vi = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).txoplimit)) as *const u16);
        (*(log_ptr)).aci_vo = sSirMacAciAifsn::__bf_get_aci((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn));
        (*(log_ptr)).cw_vo = ((((((((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)) << (((4 as i32)) as u32))) | (((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8);
        (*(log_ptr)).txoplimit_vo = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).txoplimit)) as *const u16);
    }
    {
        if !(log_ptr).is_null() {
            host_diag_log_submit(((log_ptr) as *mut core::ffi::c_void));
            __qdf_mem_free(((log_ptr) as *mut core::ffi::c_void));
        }
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Edca param enabled %d. Updating Local Params to: AC_BE: AIFSN: %d, ACM %d, CWmin %d, CWmax %d, TxOp %d  AC_BK: AIFSN: %d, ACM %d, CWmin %d, CWmax %d, TxOp %d  AC_VI: AIFSN: %d, ACM %d, CWmin %d, CWmax %d, TxOp %d  AC_VO: AIFSN: %d, ACM %d, CWmin %d, CWmax %d, TxOp %d\0".as_ptr()) as *const u8), ((((*((*(mac)).mlme_cfg)).edca_params).enable_edca_params) as i32), ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32), ((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32), ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).txoplimit)) as *const u16)) as i32), ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32), ((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32), ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).txoplimit)) as *const u16)) as i32), ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32), ((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32), ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).txoplimit)) as *const u16)) as i32), ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32), ((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32), ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).txoplimit)) as *const u16)) as i32));
    return (0 as u32);
}

// source line 1211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_enable_obss_detection_config(mut mac_ctx: *mut mac_context, mut session: *mut pe_session) {
    let mut status: u32 = (0 as u32);
    if (!(!(session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid session, protection not enabled\0".as_ptr()) as *const u8), ((b"lim_enable_obss_detection_config\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(session)).gLimProtectionControl) as i32)) == ((0 as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: protectiond disabled, force policy, session %d\0".as_ptr()) as *const u8), ((b"lim_enable_obss_detection_config\0".as_ptr()) as *const u8), (((*(session)).smeSessionId) as i32));
        return;
    }
    if ((*((*(mac_ctx)).mlme_cfg)).obss_ht40).obss_detection_offload_enabled {
        status = lim_obss_send_detection_cfg(mac_ctx, session, ((1 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: offload enable failed, trying legacy\0".as_ptr()) as *const u8), ((b"lim_enable_obss_detection_config\0".as_ptr()) as *const u8), (((*(session)).smeSessionId) as i32));
            (*(session)).is_session_obss_offload_enabled = ((0 as i32)) != 0;
        } else {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev %d: offload detection enabled\0".as_ptr()) as *const u8), (((*(session)).smeSessionId) as i32));
            (*(session)).is_session_obss_offload_enabled = ((1 as i32)) != 0;
            lim_obss_send_detection_cfg(mac_ctx, session, ((1 as i32)) != 0);
        }
    }
    if (((!(((*((*(mac_ctx)).mlme_cfg)).obss_ht40).obss_detection_offload_enabled))) || ((((0 as u32)) != (status)))) {
        status = qdf_mc_timer_start((((&raw mut (*(session)).protection_fields_reset_timer)) as *mut qdf_mc_timer_s), (((4000 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: start timer failed\0".as_ptr()) as *const u8), ((b"lim_enable_obss_detection_config\0".as_ptr()) as *const u8), (((*(session)).smeSessionId) as i32));
        } else {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev %d: legacy detection enabled\0".as_ptr()) as *const u8), (((*(session)).smeSessionId) as i32));
        }
    }
}

// source line 1256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_obss_generate_detection_config(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut cfg: *mut obss_detection_cfg) -> u32 {
    let mut phy_mode: u32 = 0 as u32;
    let mut rf_band: u32 = (((3 as i32)) as u32);
    let mut cur_detect: *mut obss_detection_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut obss_detection_cfg);
    if (((((!(!(mac_ctx).is_null()))) || ((!(!(session).is_null()))))) || ((!(!(cfg).is_null())))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid params mac_ctx %pK, session %pK, cfg %pK\0".as_ptr()) as *const u8), ((b"lim_obss_generate_detection_config\0".as_ptr()) as *const u8), mac_ctx, session, cfg);
        return (((4 as i32)) as u32);
    }
    lim_get_phy_mode(mac_ctx, (((&raw mut (phy_mode))) as *mut u32), session);
    rf_band = (*(session)).limRFBand;
    qdf_mem_zero(((cfg) as *mut core::ffi::c_void), (((7u64)) as u32));
    cur_detect = (((&raw mut (*(session)).current_obss_detection)) as *mut obss_detection_cfg);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"band:%d, phy_mode:%d, ht_cap:%d, ht_oper_mode:%d\0".as_ptr()) as *const u8), rf_band, phy_mode, (((*(session)).htCapability) as i32), ((*(mac_ctx)).lim).gHTOperMode);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"assoc_sta: 11b:%d, 11g:%d, 11a:%d, ht20:%d\0".as_ptr()) as *const u8), ((((*(session)).gLim11bParams).protectionEnabled) as i32), ((((*(session)).gLim11gParams).protectionEnabled) as i32), ((((*(session)).gLim11aParams).protectionEnabled) as i32), ((((*(session)).gLimHt20Params).protectionEnabled) as i32));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"obss: 11b:%d, 11g:%d, 11a:%d, ht20:%d\0".as_ptr()) as *const u8), ((((*(session)).gLimOlbcParams).protectionEnabled) as i32), ((((*(session)).gLimOverlap11gParams).protectionEnabled) as i32), ((((*(session)).gLimOverlap11aParams).protectionEnabled) as i32), ((((*(session)).gLimOverlapHt20Params).protectionEnabled) as i32));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"detect: b_ap:%d, b_s:%d, g:%d, a:%d, htl:%d, htm:%d, ht20:%d\0".as_ptr()) as *const u8), (((*(cur_detect)).obss_11b_ap_detect_mode) as i32), (((*(cur_detect)).obss_11b_sta_detect_mode) as i32), (((*(cur_detect)).obss_11g_ap_detect_mode) as i32), (((*(cur_detect)).obss_11a_detect_mode) as i32), (((*(cur_detect)).obss_ht_legacy_detect_mode) as i32), (((*(cur_detect)).obss_ht_mixed_detect_mode) as i32), (((*(cur_detect)).obss_ht_20mhz_detect_mode) as i32));
    if ((rf_band) == ((0 as u32))) {
        if ((((((phy_mode) == ((((2 as i32)) as u32)))) || (((((*(session)).htCapability) as i32)) != 0))) && ((!((((*(session)).gLim11bParams).protectionEnabled) != 0)))) {
            if (((!((((*(session)).gLimOlbcParams).protectionEnabled) != 0))) && ((!((((*(session)).gLimOverlap11gParams).protectionEnabled) != 0)))) {
                (*(cfg)).obss_11b_ap_detect_mode = (((1 as i32)) as u8);
                (*(cfg)).obss_11b_sta_detect_mode = (((1 as i32)) as u8);
            } else {
                if (((((*(cur_detect)).obss_11b_ap_detect_mode) as i32)) == ((1 as i32))) {
                    (*(cfg)).obss_11b_ap_detect_mode = (((2 as i32)) as u8);
                }
                if (((((*(cur_detect)).obss_11b_sta_detect_mode) as i32)) == ((1 as i32))) {
                    (*(cfg)).obss_11b_sta_detect_mode = (((2 as i32)) as u8);
                }
            }
        } else {
            if (((*(session)).gLim11bParams).protectionEnabled) != 0 {
                ((*(session)).gLimOlbcParams).protectionEnabled = (0 as u8);
            }
        }
        if ((((((((*(session)).htCapability) as i32)) != 0) && ((((sCfgProtection::__bf_get_overlapFromllg((((&raw mut (*(session)).cfgProtection)) as *const sCfgProtection))) as i32)) != 0))) && ((!((((*(session)).gLim11gParams).protectionEnabled) != 0)))) {
            if (!((((*(session)).gLimOverlap11gParams).protectionEnabled) != 0)) {
                (*(cfg)).obss_11g_ap_detect_mode = (((1 as i32)) as u8);
                (*(cfg)).obss_ht_legacy_detect_mode = (((1 as i32)) as u8);
                (*(cfg)).obss_ht_mixed_detect_mode = (((1 as i32)) as u8);
            } else {
                if (((((*(cur_detect)).obss_11g_ap_detect_mode) as i32)) == ((1 as i32))) {
                    (*(cfg)).obss_11g_ap_detect_mode = (((2 as i32)) as u8);
                }
                if (((((*(cur_detect)).obss_ht_legacy_detect_mode) as i32)) == ((1 as i32))) {
                    (*(cfg)).obss_ht_legacy_detect_mode = (((2 as i32)) as u8);
                }
                if (((((*(cur_detect)).obss_ht_mixed_detect_mode) as i32)) == ((1 as i32))) {
                    (*(cfg)).obss_ht_mixed_detect_mode = (((2 as i32)) as u8);
                }
            }
        } else {
            if (((*(session)).gLim11gParams).protectionEnabled) != 0 {
                ((*(session)).gLimOverlap11gParams).protectionEnabled = (0 as u8);
            }
        }
        if ((*((*(mac_ctx)).mlme_cfg)).sta).ignore_peer_erp_info {
            (*(cfg)).obss_11b_sta_detect_mode = (0 as u8);
        }
        if ((*((*(mac_ctx)).mlme_cfg)).sap_protection_cfg).ignore_peer_ht_opmode {
            (*(cfg)).obss_ht_legacy_detect_mode = (0 as u8);
        }
    }
    if ((((rf_band) == ((((1 as i32)) as u32)))) && (((((*(session)).htCapability) as i32)) != 0)) {
        if (!((((*(session)).gLim11aParams).protectionEnabled) != 0)) {
            if (!((((*(session)).gLimOverlap11aParams).protectionEnabled) != 0)) {
                (*(cfg)).obss_11a_detect_mode = (((1 as i32)) as u8);
            } else {
                if (((((*(cur_detect)).obss_11a_detect_mode) as i32)) == ((1 as i32))) {
                    (*(cfg)).obss_11a_detect_mode = (((2 as i32)) as u8);
                }
            }
        } else {
            ((*(session)).gLimOverlap11aParams).protectionEnabled = (0 as u8);
        }
    }
    if ((((((rf_band) == ((0 as u32)))) || (((rf_band) == ((((1 as i32)) as u32)))))) && (((((*(session)).htCapability) as i32)) != 0)) {
        if (!((((*(session)).gLimHt20Params).protectionEnabled) != 0)) {
            if (!((((*(session)).gLimOverlapHt20Params).protectionEnabled) != 0)) {
                (*(cfg)).obss_ht_20mhz_detect_mode = (((1 as i32)) as u8);
            } else {
                if (((((*(cur_detect)).obss_ht_20mhz_detect_mode) as i32)) == ((1 as i32))) {
                    (*(cfg)).obss_ht_20mhz_detect_mode = (((2 as i32)) as u8);
                }
            }
        } else {
            ((*(session)).gLimOverlapHt20Params).protectionEnabled = (0 as u8);
        }
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"b_ap:%d, b_s:%d, g:%d, a:%d, ht_le:%d, ht_m:%d, ht_20:%d\0".as_ptr()) as *const u8), (((*(cfg)).obss_11b_ap_detect_mode) as i32), (((*(cfg)).obss_11b_sta_detect_mode) as i32), (((*(cfg)).obss_11g_ap_detect_mode) as i32), (((*(cfg)).obss_11a_detect_mode) as i32), (((*(cfg)).obss_ht_legacy_detect_mode) as i32), (((*(cfg)).obss_ht_mixed_detect_mode) as i32), (((*(cfg)).obss_ht_20mhz_detect_mode) as i32));
    return (0 as u32);
}

// source line 1403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_obss_send_detection_cfg(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut force: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut obss_cfg: obss_detection_cfg = core::mem::zeroed::<obss_detection_cfg>();
    let mut req_param: *mut wmi_obss_detection_cfg_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_obss_detection_cfg_param);
    if (!(!(session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid session\0".as_ptr()) as *const u8), ((b"lim_obss_send_detection_cfg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!((*(session)).is_session_obss_offload_enabled)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"obss offload protectiond disabled, session %d\0".as_ptr()) as *const u8), (((*(session)).smeSessionId) as i32));
        return (0 as u32);
    }
    if (((((*(session)).gLimProtectionControl) as i32)) == ((0 as i32))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"protectiond disabled, force from policy, session %d\0".as_ptr()) as *const u8), (((*(session)).smeSessionId) as i32));
        return (0 as u32);
    }
    status = lim_obss_generate_detection_config(mac_ctx, session, (((&raw mut (obss_cfg))) as *mut obss_detection_cfg));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to generate obss detection cfg, session %d\0".as_ptr()) as *const u8), ((b"lim_obss_send_detection_cfg\0".as_ptr()) as *const u8), (((*(session)).smeSessionId) as i32));
        return status;
    }
    if (((qdf_mem_cmp((((((&raw mut (*(session)).obss_offload_cfg)) as *mut obss_detection_cfg)) as *const core::ffi::c_void), (((((&raw mut (obss_cfg))) as *mut obss_detection_cfg)) as *const core::ffi::c_void), (7u64))) != 0) || ((((force) as i32)) != 0)) {
        let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        req_param = ((__qdf_mem_malloc((36u64), ((b"lim_obss_send_detection_cfg\0".as_ptr()) as *const u8), (((1442 as i32)) as u32))) as *mut wmi_obss_detection_cfg_param);
        if (!(!(req_param).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut (*(session)).obss_offload_cfg)) as *mut obss_detection_cfg)) as *mut core::ffi::c_void), (((((&raw mut (obss_cfg))) as *mut obss_detection_cfg)) as *const core::ffi::c_void), (((7u64)) as u32));
        (*(req_param)).vdev_id = (((*(session)).smeSessionId) as u32);
        (*(req_param)).obss_detect_period_ms = (((4000 as i32)) as u32);
        (*(req_param)).obss_11b_ap_detect_mode = (((obss_cfg).obss_11b_ap_detect_mode) as u32);
        (*(req_param)).obss_11b_sta_detect_mode = (((obss_cfg).obss_11b_sta_detect_mode) as u32);
        (*(req_param)).obss_11g_ap_detect_mode = (((obss_cfg).obss_11g_ap_detect_mode) as u32);
        (*(req_param)).obss_11a_detect_mode = (((obss_cfg).obss_11a_detect_mode) as u32);
        (*(req_param)).obss_ht_legacy_detect_mode = (((obss_cfg).obss_ht_legacy_detect_mode) as u32);
        (*(req_param)).obss_ht_20mhz_detect_mode = (((obss_cfg).obss_ht_20mhz_detect_mode) as u32);
        (*(req_param)).obss_ht_mixed_detect_mode = (((obss_cfg).obss_ht_mixed_detect_mode) as u32);
        (msg).r#type = (((4521 as i32)) as u16);
        (msg).bodyptr = ((req_param) as *mut core::ffi::c_void);
        (msg).reserved = (0 as u16);
        status = scheduler_post_message_debug((((53 as i32)) as u32), (((54 as i32)) as u32), (((54 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1469 as i32), ((b"lim_obss_send_detection_cfg\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            __qdf_mem_free(((req_param) as *mut core::ffi::c_void));
            return status;
        }
    } else {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Skipping WMA_OBSS_DETECTION_REQ, force = %d\0".as_ptr()) as *const u8), ((force) as i32));
    }
    return status;
}

// source line 1481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_process_obss_detection_ind(mut mac_ctx: *mut mac_context, mut obss_detection: *mut wmi_obss_detect_info) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut detect_masks: u32 = 0 as u32;
    let mut reason: u32 = 0 as u32;
    let mut obss_cfg: *mut obss_detection_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut obss_detection_cfg);
    let mut enable: bool = false;
    let mut session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut bcn_prm: tUpdateBeaconParams = core::mem::zeroed::<tUpdateBeaconParams>();
    let mut rf_band: u32 = 0 as u32;
    let mut cur_detect: *mut obss_detection_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut obss_detection_cfg);
    '__lbl_wrong_detection: {
        rf_band = (((3 as i32)) as u32);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"obss detect ind id %d, reason %d, msk 0x%x, %pM\0".as_ptr()) as *const u8), (*(obss_detection)).vdev_id, (*(obss_detection)).reason, (*(obss_detection)).matched_detection_masks, (((&raw mut (*(obss_detection)).matched_bssid_addr)) as *mut u8));
        session = pe_find_session_by_vdev_id(mac_ctx, (((*(obss_detection)).vdev_id) as u8));
        if (!(!(session).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get session for id %d\0".as_ptr()) as *const u8), ((b"lim_process_obss_detection_ind\0".as_ptr()) as *const u8), (*(obss_detection)).vdev_id);
            return (((4 as i32)) as u32);
        }
        if (!((((*(session)).limSystemRole) == ((((1 as i32)) as u32))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: session %d is not AP\0".as_ptr()) as *const u8), ((b"lim_process_obss_detection_ind\0".as_ptr()) as *const u8), (*(obss_detection)).vdev_id);
            return (((4 as i32)) as u32);
        }
        if (!((*(session)).is_session_obss_offload_enabled)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Offload already disabled for session %d\0".as_ptr()) as *const u8), ((b"lim_process_obss_detection_ind\0".as_ptr()) as *const u8), (*(obss_detection)).vdev_id);
            return (0 as u32);
        }
        reason = (*(obss_detection)).reason;
        detect_masks = (*(obss_detection)).matched_detection_masks;
        if ((reason) == ((((1 as i32)) as u32))) {
            enable = ((1 as i32)) != 0;
        } else {
            if ((reason) == ((((2 as i32)) as u32))) {
                enable = ((0 as i32)) != 0;
            } else {
                if ((reason) == ((0 as u32))) {
                    (*(session)).is_session_obss_offload_enabled = ((0 as i32)) != 0;
                    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW indicated obss offload disabled\0".as_ptr()) as *const u8), ((b"lim_process_obss_detection_ind\0".as_ptr()) as *const u8));
                    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Enabling host based detection, session %d\0".as_ptr()) as *const u8), ((b"lim_process_obss_detection_ind\0".as_ptr()) as *const u8), (*(obss_detection)).vdev_id);
                    status = qdf_mc_timer_start((((&raw mut (*(session)).protection_fields_reset_timer)) as *mut qdf_mc_timer_s), (((4000 as i32)) as u32));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot start protection reset timer\0".as_ptr()) as *const u8), ((b"lim_process_obss_detection_ind\0".as_ptr()) as *const u8));
                    }
                    return (0 as u32);
                } else {
                    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid reason %d, session %d\0".as_ptr()) as *const u8), ((b"lim_process_obss_detection_ind\0".as_ptr()) as *const u8), (*(obss_detection)).reason, (*(obss_detection)).vdev_id);
                    return (((4 as i32)) as u32);
                }
            }
        }
        rf_band = (*(session)).limRFBand;
        qdf_mem_zero((((((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams)) as *mut core::ffi::c_void), (((28u64)) as u32));
        obss_cfg = (((&raw mut (*(session)).obss_offload_cfg)) as *mut obss_detection_cfg);
        cur_detect = (((&raw mut (*(session)).current_obss_detection)) as *mut obss_detection_cfg);
        if (((detect_masks) & ((((1 as i32)) as u32)))) != 0 {
            if ((((reason) != ((((*(obss_cfg)).obss_11b_ap_detect_mode) as u32)))) || (((rf_band) != ((0 as u32))))) {
                break '__lbl_wrong_detection;
            }
            lim_enable11g_protection(mac_ctx, ((enable) as u8), (((1 as i32)) as u8), (((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams), session);
            (*(cur_detect)).obss_11b_ap_detect_mode = ((reason) as u8);
        }
        if (((detect_masks) & ((((2 as i32)) as u32)))) != 0 {
            if ((((reason) != ((((*(obss_cfg)).obss_11b_sta_detect_mode) as u32)))) || (((rf_band) != ((0 as u32))))) {
                break '__lbl_wrong_detection;
            }
            lim_enable11g_protection(mac_ctx, ((enable) as u8), (((1 as i32)) as u8), (((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams), session);
            (*(cur_detect)).obss_11b_sta_detect_mode = ((reason) as u8);
        }
        if (((detect_masks) & ((((4 as i32)) as u32)))) != 0 {
            if ((((reason) != ((((*(obss_cfg)).obss_11g_ap_detect_mode) as u32)))) || (((rf_band) != ((0 as u32))))) {
                break '__lbl_wrong_detection;
            }
            lim_enable_ht_protection_from11g(mac_ctx, ((enable) as u8), (((1 as i32)) as u8), (((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams), session);
            (*(cur_detect)).obss_11g_ap_detect_mode = ((reason) as u8);
        }
        if (((detect_masks) & ((((8 as i32)) as u32)))) != 0 {
            if ((((reason) != ((((*(obss_cfg)).obss_11a_detect_mode) as u32)))) || (((rf_band) != ((((1 as i32)) as u32))))) {
                break '__lbl_wrong_detection;
            }
            lim_update_11a_protection(mac_ctx, ((enable) as u8), (((1 as i32)) as u8), (((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams), session);
            (*(cur_detect)).obss_11a_detect_mode = ((reason) as u8);
        }
        if (((detect_masks) & ((((16 as i32)) as u32)))) != 0 {
            if ((((reason) != ((((*(obss_cfg)).obss_ht_legacy_detect_mode) as u32)))) || (((rf_band) != ((0 as u32))))) {
                break '__lbl_wrong_detection;
            }
            lim_enable_ht_protection_from11g(mac_ctx, ((enable) as u8), (((1 as i32)) as u8), (((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams), session);
            (*(cur_detect)).obss_ht_legacy_detect_mode = ((reason) as u8);
        }
        if (((detect_masks) & ((((32 as i32)) as u32)))) != 0 {
            if ((((reason) != ((((*(obss_cfg)).obss_ht_mixed_detect_mode) as u32)))) || (((rf_band) != ((0 as u32))))) {
                break '__lbl_wrong_detection;
            }
            lim_enable_ht_protection_from11g(mac_ctx, ((enable) as u8), (((1 as i32)) as u8), (((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams), session);
            (*(cur_detect)).obss_ht_mixed_detect_mode = ((reason) as u8);
        }
        if (((detect_masks) & ((((64 as i32)) as u32)))) != 0 {
            if ((reason) != ((((*(obss_cfg)).obss_ht_20mhz_detect_mode) as u32))) {
                break '__lbl_wrong_detection;
            }
            lim_enable_ht20_protection(mac_ctx, ((enable) as u8), (((1 as i32)) as u8), (((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams), session);
            (*(cur_detect)).obss_ht_20mhz_detect_mode = ((reason) as u8);
        }
        if (((((0 as i32)) == ((((((*(mac_ctx)).sap).SapDfsInfo).is_dfs_cac_timer_running) as i32)))) && (((((bcn_prm).paramChangeBitmap) as i32)) != 0)) {
            sch_set_fixed_beacon_fields(mac_ctx, session);
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Beacon for PE session: %d got changed: 0x%x\0".as_ptr()) as *const u8), (((*(session)).smeSessionId) as i32), (((bcn_prm).paramChangeBitmap) as i32));
            if (!((((0 as u32)) == (lim_send_beacon_params(mac_ctx, (((&raw mut (bcn_prm))) as *mut tUpdateBeaconParams), session))))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send beacon param, session %d\0".as_ptr()) as *const u8), ((b"lim_process_obss_detection_ind\0".as_ptr()) as *const u8), (*(obss_detection)).vdev_id);
                return (((5 as i32)) as u32);
            }
        }
        status = lim_obss_send_detection_cfg(mac_ctx, session, ((1 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send obss detection cfg, session %d\0".as_ptr()) as *const u8), ((b"lim_process_obss_detection_ind\0".as_ptr()) as *const u8), (*(obss_detection)).vdev_id);
            return status;
        }
        return (0 as u32);
    } // label: wrong_detection
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Wrong detection, session %d\0".as_ptr()) as *const u8), (*(obss_detection)).vdev_id);
    return (((4 as i32)) as u32);
    0 as u32
}

