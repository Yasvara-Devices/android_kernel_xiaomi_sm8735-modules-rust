// ===========================================================================
// LAYER 1: Module Core Logic — sch_message
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/sch/sch_message.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_set_beacon_interval(mut mac: *mut mac_context, mut pe_session: *mut pe_session) {
    let mut bi: u32 = ((((*(pe_session)).beaconParams).beaconInterval) as u32);
    if ((((bi) < ((((10 as i32)) as u32)))) || (((bi) > ((((10000 as i32)) as u32))))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Invalid beacon interval %d (should be [%d,%d]\0".as_ptr()) as *const u8), bi, (10 as i32), (10000 as i32));
        return;
    }
    ((*(mac)).sch).beacon_interval = ((bi) as u16);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_edca_profile_update_all(mut pmac: *mut mac_context) {
    let mut i: u32 = 0 as u32;
    let mut psession_entry: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*(pmac)).lim).maxBssId) as u32)))) { break '__kf_loop_1; }
            psession_entry = ((((((*(pmac)).lim).gpSession).wrapping_offset((i) as isize))) as *mut pe_session);
            if ((*(psession_entry)).valid) != 0 {
                sch_edca_profile_update(pmac, psession_entry, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [u32; 17]));
            }
        }
    }
}

// source line 103
unsafe extern "C" fn sch_get_params(mut mac: *mut mac_context, mut params: *mut [u32; 17], mut local: u8) -> u32 {
    let mut val: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    let mut prf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut edca_params: *mut wlan_mlme_edca_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_edca_params);
    let mut status: u32 = 0 as u32;
    let mut country_code_str: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ani_l: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((1 as i32)) as u32);
__init[2] = (((2 as i32)) as u32);
__init[3] = (((3 as i32)) as u32);
__init };
    let mut wme_l: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((8 as i32)) as u32);
__init[1] = (((9 as i32)) as u32);
__init[2] = (((10 as i32)) as u32);
__init[3] = (((11 as i32)) as u32);
__init };
    let mut etsi_l: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((16 as i32)) as u32);
__init[1] = (((17 as i32)) as u32);
__init[2] = (((18 as i32)) as u32);
__init[3] = (((19 as i32)) as u32);
__init };
    let mut ani_b: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((4 as i32)) as u32);
__init[1] = (((5 as i32)) as u32);
__init[2] = (((6 as i32)) as u32);
__init[3] = (((7 as i32)) as u32);
__init };
    let mut wme_b: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((12 as i32)) as u32);
__init[1] = (((13 as i32)) as u32);
__init[2] = (((14 as i32)) as u32);
__init[3] = (((15 as i32)) as u32);
__init };
    let mut etsi_b: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((20 as i32)) as u32);
__init[1] = (((21 as i32)) as u32);
__init[2] = (((22 as i32)) as u32);
__init[3] = (((23 as i32)) as u32);
__init };
    edca_params = (((&raw mut (*((*(mac)).mlme_cfg)).edca_params)) as *mut wlan_mlme_edca_params);
    wlan_reg_get_cc_and_src((*(mac)).psoc, (((&raw mut (country_code_str))) as *mut u8));
    if cds_is_etsi_europe_country((((&raw mut (country_code_str))) as *mut u8)) {
        val = (((3 as i32)) as u32);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"switch to ETSI EUROPE profile country code %c%c\0".as_ptr()) as *const u8), (((*((((&raw mut (country_code_str))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (country_code_str))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32));
    } else {
        val = ((*((*(mac)).mlme_cfg)).wmm_params).edca_profile;
    }
    if ((val) >= ((((4 as i32)) as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid EDCA_PROFILE %d, using %d instead\0".as_ptr()) as *const u8), ((b"sch_get_params\0".as_ptr()) as *const u8), val, (0 as i32));
        val = (0 as u32);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"EdcaProfile: Using %d (%s)\0".as_ptr()) as *const u8), val, (if ((val) == ((((1 as i32)) as u32))) { ((b"WMM\0".as_ptr()) as *mut u8) } else { ((b"HiPerf\0".as_ptr()) as *mut u8) }));
    if (local) != 0 {
        match ((val) as i128) {
            1 => '__kf_sw_1: {
                prf = (((((((&raw mut (wme_l))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                prf = (((((((&raw mut (etsi_l))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                prf = (((((((&raw mut (ani_l))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                break '__kf_sw_1;
            },
        }
    } else {
        match ((val) as i128) {
            1 => '__kf_sw_2: {
                prf = (((((((&raw mut (wme_b))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                break '__kf_sw_2;
            },
            3 => '__kf_sw_2: {
                prf = (((((((&raw mut (etsi_b))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                prf = (((((((&raw mut (ani_b))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                break '__kf_sw_2;
            },
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_3; }
            let mut data: [u8; 17] = core::mem::zeroed::<[u8; 17]>();
            status = wlan_mlme_get_edca_params(edca_params, (((((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((*(prf).wrapping_offset((i) as isize))) as u8)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get failed for ac:%d\0".as_ptr()) as *const u8), ((b"sch_get_params\0".as_ptr()) as *const u8), i);
                return (((16 as i32)) as u32);
            }
            {
                idx = (0 as u32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((idx) < ((((17 as i32)) as u32)))) { break '__kf_loop_4; }
                    (*(((((params).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((idx) as isize)) = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset((idx) as isize))) as u32);
                }
            }
        }
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"GetParams: local=%d, profile = %d Done\0".as_ptr()) as *const u8), ((local) as i32), val);
    return (0 as u32);
}

// source line 205
unsafe extern "C" fn broadcast_wmm_of_concurrent_sta_session(mut mac_ctx: *mut mac_context, mut session: *mut pe_session) -> bool {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut concurrent_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(mac_ctx)).lim).maxBssId) as i32)))) { break '__kf_loop_1; }
            if (!(((((((((((((*(((*(mac_ctx)).lim).gpSession).wrapping_offset((i) as isize))).valid) as i32)) == ((1 as i32)))) && (((((((*(((*(mac_ctx)).lim).gpSession).wrapping_offset((i) as isize))).peSessionId) as i32)) != ((((*(session)).peSessionId) as i32)))))) && (((((*(((*(mac_ctx)).lim).gpSession).wrapping_offset((i) as isize))).curr_op_freq) == ((*(session)).curr_op_freq))))) && (((((*(((*(mac_ctx)).lim).gpSession).wrapping_offset((i) as isize))).limSystemRole) == ((((2 as i32)) as u32))))))) {
                continue '__kf_loop_1;
            }
            concurrent_session = ((((((*(mac_ctx)).lim).gpSession).wrapping_offset((i) as isize))) as *mut pe_session);
            break '__kf_loop_1;
        }
    }
    if (!(!(concurrent_session).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!((qdf_mem_cmp((((((&raw mut (*(session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)) as *const core::ffi::c_void), (((((&raw mut (*(concurrent_session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)) as *const core::ffi::c_void), (20u64))) != 0)) {
        return ((0 as i32)) != 0;
    }
    {
        j = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
            sSirMacAciAifsn::__bf_set_acm((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).aci)) as *mut sSirMacAciAifsn), sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(concurrent_session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).aci)) as *const sSirMacAciAifsn)));
            sSirMacAciAifsn::__bf_set_aifsn((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).aci)) as *mut sSirMacAciAifsn), sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(concurrent_session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).aci)) as *const sSirMacAciAifsn)));
            sSirMacCW::__bf_set_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).cw)) as *mut sSirMacCW), sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(concurrent_session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).cw)) as *const sSirMacCW)));
            sSirMacCW::__bf_set_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).cw)) as *mut sSirMacCW), sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(concurrent_session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).cw)) as *const sSirMacCW)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).txoplimit)) as *mut u16, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(concurrent_session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).txoplimit)) as *const u16));
            __qdf_trace_noop((((53 as i32)) as u32), ((b"QoSUpdateBCast changed again due to concurrent INFRA STA session: AC :%d: AIFSN: %d, ACM %d, CWmin %d, CWmax %d, TxOp %d\0".as_ptr()) as *const u8), ((j) as i32), ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).cw)) as *const sSirMacCW))) as i32), ((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).cw)) as *const sSirMacCW))) as i32), ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((j) as isize))).txoplimit)) as *const u16)) as i32));
        }
    }
    return ((1 as i32)) != 0;
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_qos_update_broadcast(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut usr_params: *mut [u32; 17]) {
    let mut params: [[u32; 17]; 4] = core::mem::zeroed::<[[u32; 17]; 4]>();
    let mut cwminidx: u32 = 0 as u32;
    let mut cwmaxidx: u32 = 0 as u32;
    let mut txopidx: u32 = 0 as u32;
    let mut phyMode: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut updated: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    let mut debug_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    if ((((((*(pe_session)).user_edca_set) as i32)) != 0) && (!(usr_params).is_null())) {
        qdf_mem_copy((((((&raw mut (params))) as *mut [u32; 17])) as *mut core::ffi::c_void), ((((((usr_params).wrapping_offset(((0 as i32)) as isize))) as *mut [u32; 17])) as *const core::ffi::c_void), (((272 as u64)) as u32));
    } else {
        if ((sch_get_params(mac, (((&raw mut (params))) as *mut [u32; 17]), (0 as u8))) != ((0 as u32))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"QosUpdateBroadcast: failed\0".as_ptr()) as *const u8));
            return;
        }
    }
    lim_get_phy_mode(mac, (((&raw mut (phyMode))) as *mut u32), pe_session);
    if ((phyMode) == ((((2 as i32)) as u32))) {
        cwminidx = (((12 as i32)) as u32);
        cwmaxidx = (((14 as i32)) as u32);
        txopidx = (((16 as i32)) as u32);
    } else {
        if ((phyMode) == ((((1 as i32)) as u32))) {
            cwminidx = (((7 as i32)) as u32);
            cwmaxidx = (((9 as i32)) as u32);
            txopidx = (((11 as i32)) as u32);
        } else {
            cwminidx = (((2 as i32)) as u32);
            cwmaxidx = (((4 as i32)) as u32);
            txopidx = (((6 as i32)) as u32);
        }
    }
    debug_str = ((__qdf_mem_malloc((((512 as i32)) as u64), ((b"sch_qos_update_broadcast\0".as_ptr()) as *const u8), (((301 as i32)) as u32))) as *mut u8);
    if (!(!(debug_str).is_null())) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)) != ((((((*((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8)) as i32))) {
                sSirMacAciAifsn::__bf_set_acm((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).aci)) as *mut sSirMacAciAifsn), (((*((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8));
                updated = ((1 as i32)) != 0;
            }
            if ((((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)) != ((((((*((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8)) as i32))) {
                sSirMacAciAifsn::__bf_set_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).aci)) as *mut sSirMacAciAifsn), (((*((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8));
                updated = ((1 as i32)) != 0;
            }
            if ((((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).cw)) as *const sSirMacCW))) as i32)) != (((convert_cw((((((((*((((((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cwminidx) as isize))) as *mut u32)))) << (((8 as i32)) as u32))).wrapping_add((*(((((((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cwminidx) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))))) as u16))) as i32))) {
                sSirMacCW::__bf_set_min((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).cw)) as *mut sSirMacCW), convert_cw((((((((*((((((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cwminidx) as isize))) as *mut u32)))) << (((8 as i32)) as u32))).wrapping_add((*(((((((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cwminidx) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))))) as u16)));
                updated = ((1 as i32)) != 0;
            }
            if ((((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).cw)) as *const sSirMacCW))) as i32)) != (((convert_cw((((((((*((((((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cwmaxidx) as isize))) as *mut u32)))) << (((8 as i32)) as u32))).wrapping_add((*(((((((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cwmaxidx) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))))) as u16))) as i32))) {
                sSirMacCW::__bf_set_max((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).cw)) as *mut sSirMacCW), convert_cw((((((((*((((((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cwmaxidx) as isize))) as *mut u32)))) << (((8 as i32)) as u32))).wrapping_add((*(((((((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cwmaxidx) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))))) as u16)));
                updated = ((1 as i32)) != 0;
            }
            if ((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).txoplimit)) as *const u16)) as i32)) != ((((((*((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((txopidx) as isize))) as u16)) as i32))) {
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).txoplimit)) as *mut u16, (((*((((((((&raw mut (params))) as *mut [u32; 17])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((txopidx) as isize))) as u16));
                updated = ((1 as i32)) != 0;
            }
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((debug_str).wrapping_offset((len) as isize), (((((((512 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"AC[%d]: AIFSN %d ACM %d CWmin %d CWmax %d TxOp %d, \0".as_ptr()) as *const u8), ((i) as i32), ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).cw)) as *const sSirMacCW))) as i32), ((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).cw)) as *const sSirMacCW))) as i32), ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).txoplimit)) as *const u16)) as i32))) as u32)); len = __nv; __nv };
        }
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"QosUpdBcast: mode %d, %s\0".as_ptr()) as *const u8), phyMode, debug_str);
    __qdf_mem_free(((debug_str) as *mut core::ffi::c_void));
    if broadcast_wmm_of_concurrent_sta_session(mac, pe_session) {
        updated = ((1 as i32)) != 0;
    }
    if updated {
        { let __lp = ((&raw mut (*(pe_session)).gLimEdcaParamSetCount)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    status = sch_set_fixed_beacon_fields(mac, pe_session);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set beacon fields!\0".as_ptr()) as *const u8), ((b"sch_qos_update_broadcast\0".as_ptr()) as *const u8));
    }
}

// source line 366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_qos_update_local(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut usr_params: *mut [u32; 17]) {
    let mut params: [[u32; 17]; 4] = core::mem::zeroed::<[[u32; 17]; 4]>();
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((53 as i32)) as u32), ((b"user_edca_set : %u\0".as_ptr()) as *const u8), (((*(pe_session)).user_edca_set) as i32));
    if (((((*(pe_session)).user_edca_set) as i32)) == ((0 as i32))) {
        status = sch_get_params(mac, (((&raw mut (params))) as *mut [u32; 17]), (((1 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sch_get_params(local) failed\0".as_ptr()) as *const u8), ((b"sch_qos_update_local\0".as_ptr()) as *const u8));
            return;
        }
        set_sch_edca_params(mac, (((&raw mut (params))) as *mut [u32; 17]), pe_session);
    } else {
        if !(usr_params).is_null() {
            set_sch_edca_params(mac, usr_params, pe_session);
        }
    }
    lim_set_active_edca_params(mac, (((&raw mut (*(pe_session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord), pe_session);
    lim_send_edca_params(mac, (((&raw mut (*(pe_session)).gLimEdcaParamsActive)) as *mut sSirMacEdcaParamRecord), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as u16), ((0 as i32)) != 0);
}

// source line 403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_set_default_edca_params(mut mac: *mut mac_context, mut pe_session: *mut pe_session) {
    let mut params: [[u32; 17]; 4] = core::mem::zeroed::<[[u32; 17]; 4]>();
    if ((get_wmm_local_params(mac, (((&raw mut (params))) as *mut [u32; 17]))) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_wmm_local_params() failed\0".as_ptr()) as *const u8), ((b"sch_set_default_edca_params\0".as_ptr()) as *const u8));
        return;
    }
    set_sch_edca_params(mac, (((&raw mut (params))) as *mut [u32; 17]), pe_session);
    return;
}

// source line 426
unsafe extern "C" fn set_sch_edca_params(mut mac: *mut mac_context, mut params: *mut [u32; 17], mut pe_session: *mut pe_session) {
    let mut i: u32 = 0 as u32;
    let mut cwminidx: u32 = 0 as u32;
    let mut cwmaxidx: u32 = 0 as u32;
    let mut txopidx: u32 = 0 as u32;
    let mut phyMode: u32 = 0 as u32;
    lim_get_phy_mode(mac, (((&raw mut (phyMode))) as *mut u32), pe_session);
    if ((phyMode) == ((((2 as i32)) as u32))) {
        cwminidx = (((12 as i32)) as u32);
        cwmaxidx = (((14 as i32)) as u32);
        txopidx = (((16 as i32)) as u32);
    } else {
        if ((phyMode) == ((((1 as i32)) as u32))) {
            cwminidx = (((7 as i32)) as u32);
            cwmaxidx = (((9 as i32)) as u32);
            txopidx = (((11 as i32)) as u32);
        } else {
            cwminidx = (((2 as i32)) as u32);
            cwmaxidx = (((4 as i32)) as u32);
            txopidx = (((6 as i32)) as u32);
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            sSirMacAciAifsn::__bf_set_acm((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).aci)) as *mut sSirMacAciAifsn), (((*(((((params).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8));
            sSirMacAciAifsn::__bf_set_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).aci)) as *mut sSirMacAciAifsn), (((*(((((params).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8));
            sSirMacCW::__bf_set_min((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).cw)) as *mut sSirMacCW), convert_cw((((((((*(((((((((params).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cwminidx) as isize))) as *mut u32)))) << (((8 as i32)) as u32))).wrapping_add((*((((((((((params).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cwminidx) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))))) as u16)));
            sSirMacCW::__bf_set_max((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).cw)) as *mut sSirMacCW), convert_cw((((((((*(((((((((params).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cwmaxidx) as isize))) as *mut u32)))) << (((8 as i32)) as u32))).wrapping_add((*((((((((((params).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((cwmaxidx) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))))) as u16)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParams)) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).txoplimit)) as *mut u16, (((*(((((params).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((txopidx) as isize))) as u16));
        }
    }
    return;
}

// source line 477
unsafe extern "C" fn get_wmm_local_params(mut mac_ctx: *mut mac_context, mut params: *mut [u32; 17]) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut edca_params: *mut wlan_mlme_edca_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_edca_params);
    let mut wme_l: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((8 as i32)) as u32);
__init[1] = (((9 as i32)) as u32);
__init[2] = (((10 as i32)) as u32);
__init[3] = (((11 as i32)) as u32);
__init };
    if (!(!((*(mac_ctx)).mlme_cfg).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL mlme cfg\0".as_ptr()) as *const u8), ((b"get_wmm_local_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    edca_params = (((&raw mut (*((*(mac_ctx)).mlme_cfg)).edca_params)) as *mut wlan_mlme_edca_params);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut data: [u8; 17] = core::mem::zeroed::<[u8; 17]>();
            status = wlan_mlme_get_edca_params(edca_params, (((((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((*((((&raw mut (wme_l))) as *mut u32)).wrapping_offset((i) as isize))) as u8)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get failed for ac:[%d]\0".as_ptr()) as *const u8), ((b"get_wmm_local_params\0".as_ptr()) as *const u8), i);
                return (((16 as i32)) as u32);
            }
            {
                idx = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((idx) < ((((17 as i32)) as u32)))) { break '__kf_loop_2; }
                    (*(((((params).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((idx) as isize)) = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset((idx) as isize))) as u32);
                }
            }
        }
    }
    return (0 as u32);
}

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_qos_concurrency_update() {
    lim_send_conc_params_update();
}

// source line 521
unsafe extern "C" fn sch_qos_update_edca_pifs_param_for_ll_sap(mut mac: *mut mac_context, mut vdev_id: u8) {
    let mut param: wlan_edca_pifs_param_ie = { let mut __init: wlan_edca_pifs_param_ie = core::mem::zeroed();
__init.edca_param_type = (0 as u8);
__init };
    let mut edca_param_type: u32 = (0 as u32);
    edca_param_type = ((*((*(mac)).mlme_cfg)).edca_params).edca_param_type;
    wlan_mlme_set_edca_pifs_param((((&raw mut (param))) as *mut wlan_edca_pifs_param_ie), edca_param_type);
    lim_send_edca_pifs_param(mac, (((&raw mut (param))) as *mut wlan_edca_pifs_param_ie), vdev_id);
}

// source line 542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_edca_profile_update(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut usr_params: *mut [u32; 17]) {
    if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
        sch_qos_update_local(mac, pe_session, usr_params);
        sch_qos_update_broadcast(mac, pe_session, usr_params);
        sch_qos_concurrency_update();
        if policy_mgr_is_vdev_ll_lt_sap((*(mac)).psoc, ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as u32)) {
            sch_qos_update_edca_pifs_param_for_ll_sap(mac, pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session)));
        }
    }
}

