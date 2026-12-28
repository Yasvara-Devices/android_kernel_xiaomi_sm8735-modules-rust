// ===========================================================================
// LAYER 1: Module Core Logic — lim_process_tdls
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_process_tdls.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static eth_890d_header: [u8; 8] = unsafe { { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (((170 as i32)) as u8);
__init[1] = (((170 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (0 as u8);
__init[4] = (0 as u8);
__init[5] = (0 as u8);
__init[6] = (((137 as i32)) as u8);
__init[7] = (((13 as i32)) as u8);
__init } };
    pub static eth_890d_tdls_discvory_frm_hdr: [u8; 5] = unsafe { { let mut __init: [u8; 5] = core::mem::zeroed();
__init[0] = (((137 as i32)) as u8);
__init[1] = (((13 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((12 as i32)) as u8);
__init[4] = (((10 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut e_tdls_link: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    pub static mut e_tdls_req_type: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    pub static mut e_tdls_peer_capability: u32 = 0 as u32;
}
use __globals::eth_890d_header;
use __globals::eth_890d_tdls_discvory_frm_hdr;
pub use __globals::e_tdls_link;
pub use __globals::e_tdls_req_type;
pub use __globals::e_tdls_peer_capability;

// source line 170
unsafe extern "C" fn lim_trace_tdls_action_string(mut tdlsActionCode: u8) -> *const u8 {
    match ((((tdlsActionCode) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return ((b"TDLS_SETUP_REQUEST\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"TDLS_SETUP_RESPONSE\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"TDLS_SETUP_CONFIRM\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"TDLS_TEARDOWN\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"TDLS_PEER_TRAFFIC_INDICATION\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"TDLS_CHANNEL_SWITCH_REQUEST\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"TDLS_CHANNEL_SWITCH_RESPONSE\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"TDLS_PEER_TRAFFIC_RESPONSE\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"TDLS_DISCOVERY_REQUEST\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"TDLS_DISCOVERY_RESPONSE\0".as_ptr()) as *const u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN\0".as_ptr()) as *const u8);
}

// source line 190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_init_tdls_data(mut mac: *mut mac_context, mut pe_session: *mut pe_session) {
    lim_init_peer_idxpool(mac, pe_session);
    return;
}

// source line 198
unsafe extern "C" fn is_duplicate_chan(mut arr: *mut u8, mut index: u8, mut ch_id: u8) -> bool {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((index) as i32)))) { break '__kf_loop_1; }
            if (((((*(arr).wrapping_offset((i) as isize))) as i32)) == (((ch_id) as i32))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 209
unsafe extern "C" fn populate_dot11f_tdls_offchannel_params(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut suppChannels: *mut sDot11fIESuppChannels, mut suppOperClasses: *mut sDot11fIESuppOperatingClasses) {
    let mut num_chans: u32 = (((100 as i32)) as u32);
    let mut validChan: [u8; 100] = core::mem::zeroed::<[u8; 100]>();
    let mut i: u8 = 0 as u8;
    let mut count_opclss: u8 = (((1 as i32)) as u8);
    let mut valid_count: u8 = (0 as u8);
    let mut chanOffset: u8 = 0 as u8;
    let mut op_class: u8 = 0 as u8;
    let mut numClasses: u8 = 0 as u8;
    let mut classes: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut band: u32 = 0 as u32;
    let mut nss_2g: u8 = 0 as u8;
    let mut nss_5g: u8 = 0 as u8;
    let mut ch_freq: u32 = 0 as u32;
    let mut reg_cc: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut num_6g_chans: i32 = (0 as i32);
    num_chans = ((*((*(mac)).mlme_cfg)).reg).valid_channel_list_num;
    if wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq) {
        band = (((1 as i32)) as u32);
    } else {
        band = (((2 as i32)) as u32);
    }
    nss_5g = (((if ((((((*(mac)).vdev_type_nss_5g).tdls) as i32)) < ((((*(mac)).user_configured_nss) as i32))) { ((((*(mac)).vdev_type_nss_5g).tdls) as i32) } else { (((*(mac)).user_configured_nss) as i32) })) as u8);
    nss_2g = (((if ((((((*(mac)).vdev_type_nss_2g).tdls) as i32)) < ((((*(mac)).user_configured_nss) as i32))) { ((((*(mac)).vdev_type_nss_2g).tdls) as i32) } else { (((*(mac)).user_configured_nss) as i32) })) as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_chans))) { break '__kf_loop_1; }
            ch_freq = (*((((&raw mut ((*((*(mac)).mlme_cfg)).reg).valid_channel_freq_list)) as *mut u32)).wrapping_offset((i) as isize));
            (*((((&raw mut (validChan))) as *mut u8)).wrapping_offset((i) as isize)) = wlan_reg_freq_to_chan((*(mac)).pdev, (*((((&raw mut ((*((*(mac)).mlme_cfg)).reg).valid_channel_freq_list)) as *mut u32)).wrapping_offset((i) as isize)));
            if is_duplicate_chan((((&raw mut (validChan))) as *mut u8), i, (*((((&raw mut (validChan))) as *mut u8)).wrapping_offset((i) as isize))) {
                continue '__kf_loop_1;
            }
            if ((((((((band) == ((((2 as i32)) as u32)))) && ((((2 as i32)) == (((nss_5g) as i32)))))) && ((((1 as i32)) == (((nss_2g) as i32)))))) && ((((wlan_reg_is_dfs_for_freq((*(mac)).pdev, ch_freq)) as i32)) != 0)) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"skipping channel: %d, nss_5g: %d, nss_2g: %d\0".as_ptr()) as *const u8), (((*((((&raw mut (validChan))) as *mut u8)).wrapping_offset((i) as isize))) as i32), ((nss_5g) as i32), ((nss_2g) as i32));
                continue '__kf_loop_1;
            } else {
                if wlan_reg_is_dsrc_freq(ch_freq) {
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"skipping freq: %d from the valid freq list\0".as_ptr()) as *const u8), ch_freq);
                    continue '__kf_loop_1;
                }
            }
            if wlan_reg_is_6ghz_chan_freq(((ch_freq) as u16)) {
                if (!(tdls_is_6g_freq_allowed((*(mac)).pdev, ch_freq))) {
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"6 GHz freq non VLP or non PSC %d\0".as_ptr()) as *const u8), ch_freq);
                    continue '__kf_loop_1;
                } else {
                    { let __old = num_6g_chans; let __nv = __old.wrapping_add((1 as i32)); num_6g_chans = __nv; __nv };
                }
            }
            if ((((valid_count) as u64)) >= ((48 as u64))) {
                break '__kf_loop_1;
            }
            (*((((((((&raw mut (*(suppChannels)).bands)) as *mut [u8; 2])).wrapping_offset((valid_count) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (validChan))) as *mut u8)).wrapping_offset((i) as isize));
            (*((((((((&raw mut (*(suppChannels)).bands)) as *mut [u8; 2])).wrapping_offset((valid_count) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u8);
            { let __old = valid_count; let __nv = (__old).wrapping_add(1); valid_count = __nv; __old };
        }
    }
    (*(suppChannels)).num_bands = valid_count;
    (*(suppChannels)).present = (((1 as i32)) as u8);
    match (((*(pe_session)).htSecondaryChannelOffset) as i128) {
        0 => '__kf_sw_2: {
            chanOffset = (0 as u8);
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            chanOffset = (((1 as i32)) as u8);
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            chanOffset = (((3 as i32)) as u8);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            chanOffset = (((5 as i32)) as u8);
            break '__kf_sw_2;
        },
    }
    wlan_reg_read_current_country((*(mac)).psoc, (((&raw mut (reg_cc))) as *mut u8));
    op_class = ((wlan_reg_dmn_get_opclass_from_channel((((&raw mut (reg_cc))) as *mut u8), wlan_reg_freq_to_chan((*(mac)).pdev, (*(pe_session)).curr_op_freq), chanOffset)) as u8);
    (*(suppOperClasses)).present = (((1 as i32)) as u8);
    (*((((&raw mut (*(suppOperClasses)).classes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = op_class;
    wlan_reg_dmn_get_curr_opclasses((((&raw mut (numClasses))) as *mut u8), (((((((&raw mut (classes))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((numClasses) as i32)))) { break '__kf_loop_3; }
            if (((((wlan_reg_is_6ghz_op_class((*(mac)).pdev, (*((((&raw mut (classes))) as *mut u8)).wrapping_offset((i) as isize)))) as i32)) != 0) && ((!((num_6g_chans) != 0)))) {
                continue '__kf_loop_3;
            }
            (*((((&raw mut (*(suppOperClasses)).classes)) as *mut u8)).wrapping_offset((count_opclss) as isize)) = (*((((&raw mut (classes))) as *mut u8)).wrapping_offset((i) as isize));
            { let __old = count_opclss; let __nv = (__old).wrapping_add(1); count_opclss = __nv; __old };
        }
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"countryCodeCurrent: %s, curr_op_freq: %d, htSecondaryChannelOffset: %d, chanOffset: %d op class: %d num_supportd_chan %d total opclasses %d num_supportd_opclass %d\0".as_ptr()) as *const u8), (((&raw mut (reg_cc))) as *mut u8), (*(pe_session)).curr_op_freq, (*(pe_session)).htSecondaryChannelOffset, ((chanOffset) as i32), ((op_class) as i32), ((valid_count) as i32), ((numClasses) as i32), ((count_opclss) as i32));
    (*(suppOperClasses)).num_classes = count_opclss;
    return;
}

// source line 350
unsafe extern "C" fn lim_tdls_copy_self_mac(mut session: *mut pe_session, mut init_sta_addr: *mut u8) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    if wlan_vdev_mlme_is_mlo_vdev((*(session)).vdev) {
        mlo_dev_ctx = (*((*(session)).vdev)).mlo_dev_ctx;
        if (!(!(mlo_dev_ctx).is_null())) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"mlo_dev_ctx is NULL\0".as_ptr()) as *const u8));
            return;
        }
        qdf_mem_copy(((init_sta_addr) as *mut core::ffi::c_void), (((((&raw mut ((*(mlo_dev_ctx)).mld_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    } else {
        qdf_mem_copy(((init_sta_addr) as *mut core::ffi::c_void), (((((&raw mut (*(session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
}

// source line 383
unsafe extern "C" fn populate_dot11f_link_iden(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut linkIden: *mut sDot11fIELinkIdentifier, mut peer_mac: qdf_mac_addr, mut reqType: u8) {
    let mut initaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut respaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (if ((((reqType) as i32)) == ((0 as i32))) { { { let __v: *mut u8 = (((&raw mut (*(linkIden)).InitStaAddr)) as *mut u8); initaddr = __v; __v }; { let __v: *mut u8 = (((&raw mut (*(linkIden)).RespStaAddr)) as *mut u8); respaddr = __v; __v } } } else { { { let __v: *mut u8 = (((&raw mut (*(linkIden)).InitStaAddr)) as *mut u8); respaddr = __v; __v }; { let __v: *mut u8 = (((&raw mut (*(linkIden)).RespStaAddr)) as *mut u8); initaddr = __v; __v } } });
    qdf_mem_copy((((((&raw mut (*(linkIden)).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    lim_tdls_copy_self_mac(pe_session, initaddr);
    qdf_mem_copy(((respaddr) as *mut core::ffi::c_void), (((((&raw mut (peer_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (*(linkIden)).present = (((1 as i32)) as u8);
    return;
}

// source line 409
unsafe extern "C" fn populate_dot11f_tdls_ext_capability(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut extCapability: *mut sDot11fIEExtCap) {
    let mut p_ext_cap: *mut s_ext_cap = (((((&raw mut (*(extCapability)).bytes)) as *mut u8)) as *mut s_ext_cap);
    s_ext_cap::__bf_set_tdls_peer_psm_supp(((p_ext_cap) as *mut s_ext_cap), (0 as u8));
    s_ext_cap::__bf_set_tdls_peer_uapsd_buffer_sta(((p_ext_cap) as *mut s_ext_cap), ((*(mac)).lim).gLimTDLSBufStaEnabled);
    if (((((1 as i32)) == (((((*(mac)).lim).gLimTDLSOffChannelEnabled) as i32)))) && ((!(mlme_get_tdls_chan_switch_prohibited((*(pe_session)).vdev))))) {
        s_ext_cap::__bf_set_tdls_channel_switching(((p_ext_cap) as *mut s_ext_cap), (((1 as i32)) as u8));
        s_ext_cap::__bf_set_tdls_chan_swit_prohibited(((p_ext_cap) as *mut s_ext_cap), (0 as u8));
    } else {
        s_ext_cap::__bf_set_tdls_channel_switching(((p_ext_cap) as *mut s_ext_cap), (0 as u8));
        s_ext_cap::__bf_set_tdls_chan_swit_prohibited(((p_ext_cap) as *mut s_ext_cap), (((1 as i32)) as u8));
    }
    s_ext_cap::__bf_set_tdls_support(((p_ext_cap) as *mut s_ext_cap), (((1 as i32)) as u8));
    s_ext_cap::__bf_set_tdls_prohibited(((p_ext_cap) as *mut s_ext_cap), (0 as u8));
    if (((((wlan_cfg80211_tdls_is_fw_wideband_capable((*(pe_session)).vdev)) as i32)) != 0) && ((((((((*(mac)).lim).gLimTDLSOffChannelEnabled) as i32)) != 0) || ((!(wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq))))))) {
        s_ext_cap::__bf_set_tdls_wider_bw(((p_ext_cap) as *mut s_ext_cap), (((1 as i32)) as u8));
    }
    (*(extCapability)).present = (((1 as i32)) as u8);
    (*(extCapability)).num_bytes = lim_compute_ext_cap_ie_length(extCapability);
    return;
}

// source line 453
unsafe extern "C" fn lim_prepare_tdls_frame_header(mut mac: *mut mac_context, mut pFrame: *mut u8, mut link_iden: *mut sDot11fIELinkIdentifier, mut tdlsLinkType: u8, mut reqType: u8, mut tid: u8, mut pe_session: *mut pe_session) -> u32 {
    let mut pMacHdr: *mut sSirMacDataHdr3a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacDataHdr3a);
    let mut header_offset: u32 = (0 as u32);
    let mut addr1: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut addr3: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut toDs: u8 = (((if ((((tdlsLinkType) as i32)) == ((0 as i32))) { (1 as i32) } else { (0 as i32) })) as u8);
    let mut peerMac: *mut u8 = (if ((((reqType) as i32)) == ((0 as i32))) { (((&raw mut (*(link_iden)).RespStaAddr)) as *mut u8) } else { (((&raw mut (*(link_iden)).InitStaAddr)) as *mut u8) });
    let mut staMac: *mut u8 = (if ((((reqType) as i32)) == ((0 as i32))) { (((&raw mut (*(link_iden)).InitStaAddr)) as *mut u8) } else { (((&raw mut (*(link_iden)).RespStaAddr)) as *mut u8) });
    let mut sta_ds: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut aid: u16 = (0 as u16);
    let mut qos_mode: u8 = (0 as u8);
    pMacHdr = ((pFrame) as *mut sSirMacDataHdr3a);
    (if ((((tdlsLinkType) as i32)) == ((0 as i32))) { { { let __v: *mut u8 = (((&raw mut (*(link_iden)).bssid)) as *mut u8); addr1 = __v; __v }; { let __v: *mut u8 = peerMac; addr3 = __v; __v } } } else { { { let __v: *mut u8 = peerMac; addr1 = __v; __v }; { let __v: *mut u8 = (((&raw mut (*(link_iden)).bssid)) as *mut u8); addr3 = __v; __v } } });
    sSirMacFrameCtl::__bf_set_protVer((((&raw mut (*(pMacHdr)).fc)) as *mut sSirMacFrameCtl), (0 as u8));
    sSirMacFrameCtl::__bf_set_type((((&raw mut (*(pMacHdr)).fc)) as *mut sSirMacFrameCtl), (((2 as i32)) as u8));
    sta_ds = dph_lookup_hash_entry(mac, peerMac, (((&raw mut (aid))) as *mut u16), (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table));
    if !(sta_ds).is_null() {
        qos_mode = sDphHashNode::__bf_get_qosMode(((sta_ds) as *const sDphHashNode));
    }
    sSirMacFrameCtl::__bf_set_subType((((&raw mut (*(pMacHdr)).fc)) as *mut sSirMacFrameCtl), (((if (((((((((((pe_session::__bf_get_limQosEnabled(((pe_session) as *const pe_session))) as i32)) != 0) && (((((((((*(pe_session)).limCurrentBssCaps) as i32)) & ((512 as i32)))) >> (((9 as i32)) as u32))) != 0))) || ((((((pe_session::__bf_get_limWmeEnabled(((pe_session) as *const pe_session))) as i32)) != 0) && (((((((((*(pe_session)).limCurrentBssQosCaps) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) != 0))))) && (((((tdlsLinkType) as i32)) == ((0 as i32)))))) || (((((((tdlsLinkType) as i32)) == ((1 as i32)))) && ((((qos_mode) as i32)) != 0)))) { (0 as i32) } else { (8 as i32) })) as u8));
    sSirMacFrameCtl::__bf_set_toDS((((&raw mut (*(pMacHdr)).fc)) as *mut sSirMacFrameCtl), toDs);
    sSirMacFrameCtl::__bf_set_powerMgmt((((&raw mut (*(pMacHdr)).fc)) as *mut sSirMacFrameCtl), (0 as u8));
    sSirMacFrameCtl::__bf_set_wep((((&raw mut (*(pMacHdr)).fc)) as *mut sSirMacFrameCtl), (((if (((*(pe_session)).encryptType) == ((0 as u32))) { (0 as i32) } else { (1 as i32) })) as u8));
    qdf_mem_copy((((((&raw mut (*(pMacHdr)).addr1)) as *mut u8)) as *mut core::ffi::c_void), ((addr1) as *const core::ffi::c_void), (((6u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(pMacHdr)).addr2)) as *mut u8)) as *mut core::ffi::c_void), ((staMac) as *const core::ffi::c_void), (((6u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(pMacHdr)).addr3)) as *mut u8)) as *mut core::ffi::c_void), ((addr3) as *const core::ffi::c_void), (((6u64)) as u32));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Preparing TDLS frame header to %s A1:%pM, A2:%pM, A3:%pM\0".as_ptr()) as *const u8), (if ((((tdlsLinkType) as i32)) == ((0 as i32))) { ((b"AP\0".as_ptr()) as *mut u8) } else { ((b"DIRECT\0".as_ptr()) as *mut u8) }), (((&raw mut (*(pMacHdr)).addr1)) as *mut u8), (((&raw mut (*(pMacHdr)).addr2)) as *mut u8), (((&raw mut (*(pMacHdr)).addr3)) as *mut u8));
    if ((((sSirMacFrameCtl::__bf_get_subType((((&raw mut (*(pMacHdr)).fc)) as *const sSirMacFrameCtl))) as i32)) == ((8 as i32))) {
        sSirMacQosCtl::__bf_set_tid((((&raw mut (*(pMacHdr)).qosControl)) as *mut sSirMacQosCtl), tid);
        { let __old = header_offset; let __nv = __old.wrapping_add((((26u64)) as u32)); header_offset = __nv; __nv };
    } else {
        { let __old = header_offset; let __nv = __old.wrapping_add((((24u64)) as u32)); header_offset = __nv; __nv };
    }
    qdf_mem_copy((((pFrame).wrapping_offset((header_offset) as isize)) as *mut core::ffi::c_void), (((((((&raw const (eth_890d_header))) as *const u8)) as *mut u8)) as *const core::ffi::c_void), (((8u64)) as u32));
    { let __old = header_offset; let __nv = __old.wrapping_add((((8u64)) as u32)); header_offset = __nv; __nv };
    (*((pFrame).wrapping_offset((header_offset) as isize))) = (((2 as i32)) as u8);
    { let __old = header_offset; let __nv = __old.wrapping_add((((1 as i32)) as u32)); header_offset = __nv; __nv };
    return header_offset;
}

// source line 555
unsafe extern "C" fn lim_mgmt_tdls_tx_complete(mut context: *mut core::ffi::c_void, mut buf: *mut sk_buff, mut tx_complete: u32, mut params: *mut core::ffi::c_void) -> u32 {
    let mut mac_ctx: *mut mac_context = ((context) as *mut mac_context);
    let mut ethernet_hdr: *mut tdls_ethernet_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_ethernet_hdr);
    let mut action_hdr: *mut sSirMacActionFrameHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacActionFrameHdr);
    let mut is_tdls_discvory_frm: bool = ((0 as i32)) != 0;
    if (((((255 as i32)) as u32)) != (((*(mac_ctx)).lim).tdls_frm_session_id)) {
        if ((!(buf).is_null()) && (((qdf_nbuf_len(buf)) >= ((17 as u64))))) {
            ethernet_hdr = ((qdf_nbuf_data(buf)) as *mut tdls_ethernet_hdr);
            is_tdls_discvory_frm = (!((qdf_mem_cmp((((qdf_nbuf_data(buf)).wrapping_offset(((12u64)) as isize)) as *const core::ffi::c_void), (((((&raw const (eth_890d_tdls_discvory_frm_hdr))) as *const u8)) as *const core::ffi::c_void), (5u64))) != 0));
            if (((((is_tdls_discvory_frm) as i32)) != 0) && (((tx_complete) == ((0 as u32))))) {
                wlan_tdls_increment_discovery_attempts((*(mac_ctx)).psoc, ((((*(mac_ctx)).lim).tdls_frm_session_id) as u8), (((&raw mut (*(ethernet_hdr)).dest_addr)) as *mut u8));
            }
        }
        lim_send_sme_mgmt_tx_completion(mac_ctx, ((*(mac_ctx)).lim).tdls_frm_session_id, tx_complete);
        ((*(mac_ctx)).lim).tdls_frm_session_id = (((255 as i32)) as u32);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"tdls_frm_session_id: %x tx_complete: %x is_discovery:%d\0".as_ptr()) as *const u8), ((*(mac_ctx)).lim).tdls_frm_session_id, tx_complete, ((is_tdls_discvory_frm) as i32));
    if !(buf).is_null() {
        qdf_nbuf_free(buf);
    }
    return (0 as u32);
}

// source line 613
unsafe extern "C" fn lim_get_assoc_link_vdev_id(mut session: *mut pe_session) -> u8 {
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if wlan_vdev_mlme_is_mlo_vdev((*(session)).vdev) {
        assoc_vdev = wlan_mlo_get_assoc_link_vdev((*(session)).vdev);
        if !(assoc_vdev).is_null() {
            return wlan_vdev_get_id(assoc_vdev);
        }
    }
    return (*(session)).smeSessionId;
}

// source line 636
unsafe extern "C" fn lim_send_tdls_dis_req_frame(mut mac: *mut mac_context, mut peer_mac: qdf_mac_addr, mut dialog: u8, mut pe_session: *mut pe_session, mut ac: u32) -> u32 {
    let mut tdls_dis_req: *mut sDot11fTDLSDisReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fTDLSDisReq);
    let mut status: u32 = (0 as u32);
    let mut nPayload: u32 = (0 as u32);
    let mut size: u32 = (0 as u32);
    let mut nBytes: u32 = (0 as u32);
    let mut header_offset: u32 = (0 as u32);
    let mut pFrame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pPacket: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut vdev_id: u8 = 0 as u8;
    let mut qdf_status: u32 = 0 as u32;
    let mut padLen: u32 = (0 as u32);
    let mut smeSessionId: u8 = (0 as u8);
    let mut mlo_ie_len: u16 = (0 as u16);
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe_session is NULL\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_req_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tdls_dis_req = ((__qdf_mem_malloc((22u64), ((b"lim_send_tdls_dis_req_frame\0".as_ptr()) as *const u8), (((663 as i32)) as u32))) as *mut sDot11fTDLSDisReq);
    if (!(!(tdls_dis_req).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocation failed for DisReq\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_req_frame\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    smeSessionId = (*(pe_session)).smeSessionId;
    ((*(tdls_dis_req)).Category).category = (((12 as i32)) as u8);
    ((*(tdls_dis_req)).Action).action = (((10 as i32)) as u8);
    ((*(tdls_dis_req)).DialogToken).token = dialog;
    size = (((6u64)) as u32);
    populate_dot11f_link_iden(mac, pe_session, (((&raw mut (*(tdls_dis_req)).LinkIdentifier)) as *mut sDot11fIELinkIdentifier), peer_mac, (0 as u8));
    if wlan_vdev_mlme_is_mlo_vdev((*(pe_session)).vdev) {
        mlo_ie_len = lim_send_tdls_mgmt_frame_mlo(mac, pe_session);
    }
    status = dot11f_get_packed_tdls_dis_req_size(((mac) as *mut core::ffi::c_void), tdls_dis_req, (((&raw mut (nPayload))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to calculate the packed size for a discovery Request (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_req_frame\0".as_ptr()) as *const u8), status);
        nPayload = (((22u64)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while calculating the packed size for a discovery Request (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_req_frame\0".as_ptr()) as *const u8), status);
        }
    }
    nBytes = ((((((((((((nPayload) as u64)).wrapping_add((if (((((((pe_session::__bf_get_limQosEnabled(((pe_session) as *const pe_session))) as i32)) != 0) && (((((((((*(pe_session)).limCurrentBssCaps) as i32)) & ((512 as i32)))) >> (((9 as i32)) as u32))) != 0))) || ((((((pe_session::__bf_get_limWmeEnabled(((pe_session) as *const pe_session))) as i32)) != 0) && (((((((((*(pe_session)).limCurrentBssQosCaps) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) != 0)))) { (26u64) } else { (24u64) })))).wrapping_add((8u64)))).wrapping_add((((1 as i32)) as u64)))).wrapping_add(((mlo_ie_len) as u64)))) as u32);
    if ((((nPayload).wrapping_add((((1 as i32)) as u32)))) < ((((46 as i32)) as u32))) {
        padLen = (((((46 as i32)) as u32)).wrapping_sub(((nPayload).wrapping_add((((1 as i32)) as u32)))));
        if ((padLen) < ((((5 as i32)) as u32))) {
            padLen = (((5 as i32)) as u32);
        }
        { let __old = nBytes; let __nv = __old.wrapping_add(padLen); nBytes = __nv; __nv };
    }
    qdf_status = cds_packet_alloc(((nBytes) as u16), (((((&raw mut (pFrame))) as *mut *mut u8)) as *mut *mut core::ffi::c_void), (((&raw mut (pPacket))) as *mut *mut core::ffi::c_void));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate: %d bytes for a TDLS Discovery Request\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_req_frame\0".as_ptr()) as *const u8), nBytes);
        __qdf_mem_free(((tdls_dis_req) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((pFrame) as *mut core::ffi::c_void), nBytes);
    header_offset = lim_prepare_tdls_frame_header(mac, pFrame, (((&raw mut (*(tdls_dis_req)).LinkIdentifier)) as *mut sDot11fIELinkIdentifier), (0 as u8), (0 as u8), (((if ((ac) == ((((1 as i32)) as u32))) { (4 as i32) } else { (1 as i32) })) as u8), pe_session);
    status = dot11f_pack_tdls_dis_req(((mac) as *mut core::ffi::c_void), tdls_dis_req, (pFrame).wrapping_offset((header_offset) as isize), nPayload, (((&raw mut (nPayload))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack a TDLS discovery req (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_req_frame\0".as_ptr()) as *const u8), status);
        cds_packet_free(pPacket);
        __qdf_mem_free(((tdls_dis_req) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while packing TDLS Discovery Request (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_req_frame\0".as_ptr()) as *const u8), status);
        }
    }
    if (mlo_ie_len) != 0 {
        qdf_status = lim_fill_complete_mlo_ie(pe_session, mlo_ie_len, ((pFrame).wrapping_offset((header_offset) as isize)).wrapping_offset((nPayload) as isize));
        if (((0 as u32)) != (qdf_status)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"assemble ml ie error\0".as_ptr()) as *const u8));
            mlo_ie_len = (0 as u16);
        }
        { let __old = nPayload; let __nv = __old.wrapping_add(((mlo_ie_len) as u32)); nPayload = __nv; __nv };
    }
    lim_cp_stats_cstats_log_disc_req_evt(tdls_dis_req, pe_session);
    __qdf_mem_free(((tdls_dis_req) as *mut core::ffi::c_void));
    if ((padLen) != ((0 as u32))) {
        let mut padVendorSpecific: *mut u8 = ((pFrame).wrapping_offset((header_offset) as isize)).wrapping_offset((nPayload) as isize);
        (*(padVendorSpecific).wrapping_offset(((0 as i32)) as isize)) = (((221 as i32)) as u8);
        (*(padVendorSpecific).wrapping_offset(((1 as i32)) as isize)) = ((((padLen).wrapping_sub((((2 as i32)) as u32)))) as u8);
        (*(padVendorSpecific).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
        (*(padVendorSpecific).wrapping_offset(((3 as i32)) as isize)) = (((160 as i32)) as u8);
        (*(padVendorSpecific).wrapping_offset(((4 as i32)) as isize)) = (((198 as i32)) as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Padding Vendor Specific Ie Len: %d\0".as_ptr()) as *const u8), padLen);
        if ((padLen) > ((((5 as i32)) as u32))) {
            qdf_mem_zero((((((pFrame).wrapping_offset((header_offset) as isize)).wrapping_offset((nPayload) as isize)).wrapping_offset(((5 as i32)) as isize)) as *mut core::ffi::c_void), ((padLen).wrapping_sub((((5 as i32)) as u32))));
        }
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"[TDLS] action: %d (%s) -AP-> OTA peer=%pM\0".as_ptr()) as *const u8), (10 as i32), lim_trace_tdls_action_string((((10 as i32)) as u8)), (((&raw mut (peer_mac).bytes)) as *mut u8));
    ((*(mac)).lim).tdls_frm_session_id = (((*(pe_session)).smeSessionId) as u32);
    vdev_id = lim_get_assoc_link_vdev_id(pe_session);
    lim_diag_mgmt_tx_event_report(mac, ((((pFrame) as *mut sSirMacMgmtHdr)) as *mut core::ffi::c_void), pe_session, (0 as u16), (0 as u16));
    qdf_status = wma_tx_packet(__cds_get_context((((54 as i32)) as u32), ((b"lim_send_tdls_dis_req_frame\0".as_ptr()) as *const u8)), pPacket, ((nBytes) as u16), (((5 as i32)) as u32), (((1 as i32)) as u32), (((4 as i32)) as u8), Some(lim_tx_complete), ((pFrame) as *mut core::ffi::c_void), Some(lim_mgmt_tdls_tx_complete), (((192 as i32)) as u8), vdev_id, ((0 as i32)) != 0, (0 as u16), (((12 as i32)) as u32), (0 as i8), (0 as u16));
    if (!((((0 as u32)) == (qdf_status)))) {
        ((*(mac)).lim).tdls_frm_session_id = (((255 as i32)) as u32);
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not send TDLS Discovery Request frame\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_req_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 852
unsafe extern "C" fn populate_dot11f_tdls_ht_vht_cap(mut mac: *mut mac_context, mut selfDot11Mode: u32, mut htCap: *mut sDot11fIEHTCaps, mut vhtCap: *mut sDot11fIEVHTCaps, mut pe_session: *mut pe_session) {
    let mut nss: u8 = 0 as u8;
    let mut val_len: u64 = 0 as u64;
    let mut vht_cap_info: *mut mlme_vht_capabilities_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_vht_capabilities_info);
    let mut is_wideband: bool = wlan_cfg80211_tdls_is_fw_wideband_capable((*(pe_session)).vdev);
    vht_cap_info = (((&raw mut ((*((*(mac)).mlme_cfg)).vht_caps).vht_cap_info)) as *mut mlme_vht_capabilities_info);
    if wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq) {
        nss = ((*(mac)).vdev_type_nss_2g).tdls;
    } else {
        nss = ((*(mac)).vdev_type_nss_5g).tdls;
    }
    nss = (((if ((((nss) as i32)) < ((((*(mac)).user_configured_nss) as i32))) { ((nss) as i32) } else { (((*(mac)).user_configured_nss) as i32) })) as u8);
    if ((((if ((((((((((((((((((selfDot11Mode) == ((((5 as i32)) as u32)))) || (((selfDot11Mode) == ((((7 as i32)) as u32)))))) || (((selfDot11Mode) == ((((8 as i32)) as u32)))))) || (((selfDot11Mode) == ((((9 as i32)) as u32)))))) || (((selfDot11Mode) == ((((10 as i32)) as u32)))))) || (((selfDot11Mode) == ((((11 as i32)) as u32)))))) || (((selfDot11Mode) == ((((12 as i32)) as u32)))))) || (((selfDot11Mode) == ((((13 as i32)) as u32)))))) || (((selfDot11Mode) == ((0 as u32))))) { (1 as i32) } else { (0 as i32) })) != 0) && ((!(lim_is_he_6ghz_band(pe_session))))) {
        populate_dot11f_ht_caps(mac, pe_session, htCap);
        val_len = (((16 as i32)) as u64);
        wlan_mlme_get_cfg_str((((((((&raw mut (*(htCap)).supportedMCSSet)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((&raw mut ((*((*(mac)).mlme_cfg)).rates).supported_mcs_set)) as *mut mlme_cfg_str), (((&raw mut (val_len))) as *mut u64));
        if (((((((wlan_reg_is_5ghz_ch_freq((*(pe_session)).curr_op_freq)) as i32)) != 0) && ((!(wlan_reg_is_dfs_for_freq((*(mac)).pdev, (*(pe_session)).curr_op_freq)))))) && ((((is_wideband) as i32)) != 0)) {
            sDot11fIEHTCaps::__bf_set_supportedChannelWidthSet(((htCap) as *mut sDot11fIEHTCaps), (((1 as i32)) as u16));
        } else {
            if (((*(pe_session)).ch_width) == ((0 as u32))) {
                sDot11fIEHTCaps::__bf_set_supportedChannelWidthSet(((htCap) as *mut sDot11fIEHTCaps), (0 as u16));
            }
        }
        if (((1 as i32)) == (((nss) as i32))) {
            (*((((&raw mut (*(htCap)).supportedMCSSet)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        }
    } else {
        (*(htCap)).present = (0 as u8);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"HT present: %hu, Chan Width: %hu\0".as_ptr()) as *const u8), (((*(htCap)).present) as i32), ((sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet(((htCap) as *const sDot11fIEHTCaps))) as i32));
    if (((((((wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq)) as i32)) != 0) && (((((*(vht_cap_info)).b24ghz_band) as i32)) != 0))) || ((((wlan_reg_is_5ghz_ch_freq((*(pe_session)).curr_op_freq)) as i32)) != 0)) {
        if ((((if ((((((((((((((selfDot11Mode) == ((((8 as i32)) as u32)))) || (((selfDot11Mode) == ((((9 as i32)) as u32)))))) || (((selfDot11Mode) == ((((10 as i32)) as u32)))))) || (((selfDot11Mode) == ((((11 as i32)) as u32)))))) || (((selfDot11Mode) == ((((12 as i32)) as u32)))))) || (((selfDot11Mode) == ((((13 as i32)) as u32)))))) || (((selfDot11Mode) == ((0 as u32))))) { (1 as i32) } else { (0 as i32) })) != 0) && ((((wma_get_fw_wlan_feat_caps((((2 as i32)) as u32))) as i32)) != 0)) {
            populate_dot11f_vht_caps(mac, pe_session, vhtCap);
            sDot11fIEVHTCaps::__bf_set_suBeamformeeCap(((vhtCap) as *mut sDot11fIEVHTCaps), (0 as u32));
            sDot11fIEVHTCaps::__bf_set_suBeamFormerCap(((vhtCap) as *mut sDot11fIEVHTCaps), (0 as u32));
            sDot11fIEVHTCaps::__bf_set_muBeamformeeCap(((vhtCap) as *mut sDot11fIEVHTCaps), (0 as u32));
            sDot11fIEVHTCaps::__bf_set_muBeamformerCap(((vhtCap) as *mut sDot11fIEVHTCaps), (0 as u32));
            (*(vhtCap)).rxMCSMap = (((*(vht_cap_info)).rx_mcs_map) as u16);
            sDot11fIEVHTCaps::__bf_set_rxHighSupDataRate(((vhtCap) as *mut sDot11fIEVHTCaps), (((*(vht_cap_info)).rx_supp_data_rate) as u16));
            (*(vhtCap)).txMCSMap = (((*(vht_cap_info)).tx_mcs_map) as u16);
            sDot11fIEVHTCaps::__bf_set_txSupDataRate(((vhtCap) as *mut sDot11fIEVHTCaps), (((*(vht_cap_info)).tx_supp_data_rate) as u16));
            if ((((nss) as i32)) == ((1 as i32))) {
                { let __lp = ((&raw mut (*(vhtCap)).txMCSMap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((12 as i32)) as u16))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(vhtCap)).rxMCSMap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((12 as i32)) as u16))); *__lp = __nv; __nv };
                sDot11fIEVHTCaps::__bf_set_txSupDataRate(((vhtCap) as *mut sDot11fIEVHTCaps), (((390 as i32)) as u16));
                sDot11fIEVHTCaps::__bf_set_rxHighSupDataRate(((vhtCap) as *mut sDot11fIEVHTCaps), (((390 as i32)) as u16));
            }
        } else {
            (*(vhtCap)).present = (0 as u8);
        }
    } else {
        (*(vhtCap)).present = (0 as u8);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"VHT present: %hu, Chan Width: %u\0".as_ptr()) as *const u8), (((*(vhtCap)).present) as i32), ((sDot11fIEVHTCaps::__bf_get_supportedChannelWidthSet(((vhtCap) as *const sDot11fIEVHTCaps))) as i32));
}

// source line 973
unsafe extern "C" fn lim_tdls_populate_dot11f_6hgz_he_caps(mut mac: *mut mac_context, mut add_sta_req: *mut tdls_add_sta_req, mut pDot11f: *mut sDot11fIEhe_6ghz_band_cap) {
    let mut peer_cfg: __anon_rec_08f5413ab1b6 = core::mem::zeroed::<__anon_rec_08f5413ab1b6>();
    if (((!((((*(add_sta_req)).he_6ghz_cap).a_mpdu_params) != 0))) && ((!((((*(add_sta_req)).he_6ghz_cap).info) != 0)))) {
        __qdf_trace_noop((0 as u32), ((b"6Ghz HE capabilities not present\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (peer_cfg).he_6ghz_cap)) as *mut hecap_6ghz)) as *mut core::ffi::c_void), (((((&raw mut (*(add_sta_req)).he_6ghz_cap)) as *mut hecap_6ghz)) as *const core::ffi::c_void), (((2u64)) as u32));
    (*(pDot11f)).present = (((1 as i32)) as u8);
    sDot11fIEhe_6ghz_band_cap::__bf_set_min_mpdu_start_spacing(((pDot11f) as *mut sDot11fIEhe_6ghz_band_cap), he_6ghz_capability_info::__bf_get_min_mpdu_start_spacing((((&raw mut (peer_cfg).dot11f)) as *const he_6ghz_capability_info)));
    sDot11fIEhe_6ghz_band_cap::__bf_set_max_ampdu_len_exp(((pDot11f) as *mut sDot11fIEhe_6ghz_band_cap), he_6ghz_capability_info::__bf_get_max_ampdu_len_exp((((&raw mut (peer_cfg).dot11f)) as *const he_6ghz_capability_info)));
    sDot11fIEhe_6ghz_band_cap::__bf_set_max_mpdu_len(((pDot11f) as *mut sDot11fIEhe_6ghz_band_cap), he_6ghz_capability_info::__bf_get_max_mpdu_len((((&raw mut (peer_cfg).dot11f)) as *const he_6ghz_capability_info)));
    sDot11fIEhe_6ghz_band_cap::__bf_set_sm_pow_save(((pDot11f) as *mut sDot11fIEhe_6ghz_band_cap), he_6ghz_capability_info::__bf_get_sm_pow_save((((&raw mut (peer_cfg).dot11f)) as *const he_6ghz_capability_info)));
    sDot11fIEhe_6ghz_band_cap::__bf_set_rd_responder(((pDot11f) as *mut sDot11fIEhe_6ghz_band_cap), he_6ghz_capability_info::__bf_get_rd_responder((((&raw mut (peer_cfg).dot11f)) as *const he_6ghz_capability_info)));
    sDot11fIEhe_6ghz_band_cap::__bf_set_rx_ant_pattern_consistency(((pDot11f) as *mut sDot11fIEhe_6ghz_band_cap), he_6ghz_capability_info::__bf_get_rx_ant_pattern_consistency((((&raw mut (peer_cfg).dot11f)) as *const he_6ghz_capability_info)));
    sDot11fIEhe_6ghz_band_cap::__bf_set_tx_ant_pattern_consistency(((pDot11f) as *mut sDot11fIEhe_6ghz_band_cap), he_6ghz_capability_info::__bf_get_tx_ant_pattern_consistency((((&raw mut (peer_cfg).dot11f)) as *const he_6ghz_capability_info)));
    lim_log_he_6g_cap(mac, pDot11f);
}

// source line 1007
unsafe extern "C" fn lim_populate_tdls_setup_6g_cap(mut mac: *mut mac_context, mut hecap_6g: *mut sDot11fIEhe_6ghz_band_cap, mut session: *mut pe_session) {
    if !(hecap_6g).is_null() {
        populate_dot11f_he_6ghz_cap(mac, session, hecap_6g);
    }
}

// source line 1030
unsafe extern "C" fn lim_fill_session_he_width(mut session: *mut pe_session, mut heCap: *mut sDot11fIEhe_cap) {
    '__lbl_bw_160: {
        '__lbl_bw_80: {
            '__lbl_bw_40: {
                '__lbl_bw_20: {
                    if (((*(session)).ch_width) == ((0 as u32))) {
                        break '__lbl_bw_20;
                    } else {
                        if (((*(session)).ch_width) == ((((1 as i32)) as u32))) {
                            sDot11fIEhe_cap::__bf_set_chan_width_0(((heCap) as *mut sDot11fIEhe_cap), (((1 as i32)) as u32));
                            break '__lbl_bw_40;
                        } else {
                            if (((*(session)).ch_width) == ((((2 as i32)) as u32))) {
                                sDot11fIEhe_cap::__bf_set_chan_width_1(((heCap) as *mut sDot11fIEhe_cap), (((1 as i32)) as u32));
                                break '__lbl_bw_80;
                            } else {
                                if (((*(session)).ch_width) == ((((3 as i32)) as u32))) {
                                    sDot11fIEhe_cap::__bf_set_chan_width_2(((heCap) as *mut sDot11fIEhe_cap), (((1 as i32)) as u32));
                                    break '__lbl_bw_160;
                                } else {
                                    if (((*(session)).ch_width) == ((((4 as i32)) as u32))) {
                                        sDot11fIEhe_cap::__bf_set_chan_width_3(((heCap) as *mut sDot11fIEhe_cap), (((1 as i32)) as u32));
                                        return;
                                    }
                                }
                            }
                        }
                    }
                } // label: bw_20
                sDot11fIEhe_cap::__bf_set_chan_width_0(((heCap) as *mut sDot11fIEhe_cap), (0 as u32));
            } // label: bw_40
            sDot11fIEhe_cap::__bf_set_chan_width_1(((heCap) as *mut sDot11fIEhe_cap), (0 as u32));
        } // label: bw_80
        sDot11fIEhe_cap::__bf_set_chan_width_2(((heCap) as *mut sDot11fIEhe_cap), (0 as u32));
    } // label: bw_160
    sDot11fIEhe_cap::__bf_set_chan_width_3(((heCap) as *mut sDot11fIEhe_cap), (0 as u32));
}

// source line 1063
unsafe extern "C" fn lim_tdls_set_he_chan_width(mut mac: *mut mac_context, mut heCap: *mut sDot11fIEhe_cap, mut session: *mut pe_session, mut wideband_sta: bool) {
    if (((!(wideband_sta))) || ((((wlan_reg_is_24ghz_ch_freq((*(session)).curr_op_freq)) as i32)) != 0)) {
        lim_fill_session_he_width(session, heCap);
        return;
    }
    if wlan_reg_is_5ghz_ch_freq((*(session)).curr_op_freq) {
        if wlan_reg_is_dfs_for_freq((*(mac)).pdev, (*(session)).curr_op_freq) {
            lim_fill_session_he_width(session, heCap);
            return;
        }
        if (((*(session)).ch_width) <= ((((2 as i32)) as u32))) {
            sDot11fIEhe_cap::__bf_set_chan_width_2(((heCap) as *mut sDot11fIEhe_cap), (0 as u32));
        }
        sDot11fIEhe_cap::__bf_set_chan_width_3(((heCap) as *mut sDot11fIEhe_cap), (0 as u32));
        sDot11fIEhe_cap::__bf_set_chan_width_4(((heCap) as *mut sDot11fIEhe_cap), (0 as u32));
        sDot11fIEhe_cap::__bf_set_chan_width_5(((heCap) as *mut sDot11fIEhe_cap), (0 as u32));
        sDot11fIEhe_cap::__bf_set_chan_width_6(((heCap) as *mut sDot11fIEhe_cap), (0 as u32));
    }
}

// source line 1094
unsafe extern "C" fn lim_tdls_populate_ppe_caps(mut mac: *mut mac_context, mut session: *mut pe_session, mut he_cap: *mut sDot11fIEhe_cap) {
    let mut ppet: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!((sDot11fIEhe_cap::__bf_get_ppet_present(((he_cap) as *const sDot11fIEhe_cap))) != 0)) {
        return;
    }
    if (!(wlan_reg_is_24ghz_ch_freq((*(session)).curr_op_freq))) {
        ppet = (((&raw mut ((*((*(mac)).mlme_cfg)).he_caps).he_ppet_5g)) as *mut u8);
    } else {
        ppet = (((&raw mut ((*((*(mac)).mlme_cfg)).he_caps).he_ppet_2g)) as *mut u8);
    }
    (((*(he_cap)).ppet).ppe_threshold).num_ppe_th = ((lim_truncate_ppet(ppet, (((25 as i32)) as u32))) as u8);
    if ((((*(he_cap)).ppet).ppe_threshold).num_ppe_th) != 0 {
        qdf_mem_copy((((((&raw mut (((*(he_cap)).ppet).ppe_threshold).ppe_th)) as *mut u8)) as *mut core::ffi::c_void), ((ppet) as *const core::ffi::c_void), (((25 as i32)) as u32));
    } else {
        (((*(he_cap)).ppet).ppe_threshold).num_ppe_th = (((1 as i32)) as u8);
    }
}

// source line 1126
unsafe extern "C" fn populate_dot11f_set_tdls_he_cap(mut mac: *mut mac_context, mut selfDot11Mode: u32, mut heCap: *mut sDot11fIEhe_cap, mut hecap_6g: *mut sDot11fIEhe_6ghz_band_cap, mut session: *mut pe_session) {
    if ((if ((((((((((selfDot11Mode) == ((((10 as i32)) as u32)))) || (((selfDot11Mode) == ((((11 as i32)) as u32)))))) || (((selfDot11Mode) == ((((12 as i32)) as u32)))))) || (((selfDot11Mode) == ((((13 as i32)) as u32)))))) || (((selfDot11Mode) == ((0 as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        populate_dot11f_he_caps(mac, (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session), (*(session)).opmode, (0 as u32), (0 as u32), heCap);
        lim_tdls_set_he_chan_width(mac, heCap, session, wlan_cfg80211_tdls_is_fw_wideband_capable((*(session)).vdev));
        lim_tdls_populate_ppe_caps(mac, session, heCap);
        lim_log_he_cap(mac, heCap);
        lim_populate_tdls_setup_6g_cap(mac, hecap_6g, session);
    } else {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Not populating he cap as SelfDot11Mode not HE %d\0".as_ptr()) as *const u8), selfDot11Mode);
    }
}

// source line 1146
unsafe extern "C" fn lim_tdls_fill_dis_rsp_he_cap(mut mac: *mut mac_context, mut selfDot11Mode: u32, mut tdls_dis_rsp: *mut sDot11fTDLSDisRsp, mut pe_session: *mut pe_session) {
    populate_dot11f_set_tdls_he_cap(mac, selfDot11Mode, (((&raw mut (*(tdls_dis_rsp)).he_cap)) as *mut sDot11fIEhe_cap), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEhe_6ghz_band_cap), pe_session);
}

// source line 1157
unsafe extern "C" fn lim_tdls_fill_setup_req_he_cap(mut mac: *mut mac_context, mut selfDot11Mode: u32, mut tdls_setup_req: *mut sDot11fTDLSSetupReq, mut pe_session: *mut pe_session) {
    populate_dot11f_set_tdls_he_cap(mac, selfDot11Mode, (((&raw mut (*(tdls_setup_req)).he_cap)) as *mut sDot11fIEhe_cap), (((&raw mut (*(tdls_setup_req)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap), pe_session);
}

// source line 1168
unsafe extern "C" fn lim_tdls_fill_setup_rsp_he_cap(mut mac: *mut mac_context, mut selfDot11Mode: u32, mut tdls_setup_rsp: *mut sDot11fTDLSSetupRsp, mut pe_session: *mut pe_session) {
    populate_dot11f_set_tdls_he_cap(mac, selfDot11Mode, (((&raw mut (*(tdls_setup_rsp)).he_cap)) as *mut sDot11fIEhe_cap), (((&raw mut (*(tdls_setup_rsp)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap), pe_session);
}

// source line 1179
unsafe extern "C" fn lim_tdls_populate_he_operations(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut he_op: *mut sDot11fIEhe_op) {
    let mut he_cap_info: *mut wlan_mlme_he_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_he_caps);
    let mut mcs_set: u16 = (0 as u16);
    he_cap_info = (((&raw mut (*((*(mac)).mlme_cfg)).he_caps)) as *mut wlan_mlme_he_caps);
    sDot11fIEhe_op::__bf_set_co_located_bss(((he_op) as *mut sDot11fIEhe_op), (0 as u16));
    sDot11fIEhe_op::__bf_set_bss_color(((he_op) as *mut sDot11fIEhe_op), sDot11fIEbss_color_change::__bf_get_new_color((((&raw mut (*(pe_session)).he_bss_color_change)) as *const sDot11fIEbss_color_change)));
    if (!((sDot11fIEhe_op::__bf_get_bss_color(((he_op) as *const sDot11fIEhe_op))) != 0)) {
        sDot11fIEhe_op::__bf_set_bss_col_disabled(((he_op) as *mut sDot11fIEhe_op), (((1 as i32)) as u8));
    }
    mcs_set = (((*(he_cap_info)).he_ops_basic_mcs_nss) as u16);
    if (((((*(pe_session)).nss) as i32)) == ((1 as i32))) {
        { let __old = mcs_set; let __nv = (__old | ((((65532 as i32)) as u16))); mcs_set = __nv; __nv };
    } else {
        { let __old = mcs_set; let __nv = (__old | ((((65520 as i32)) as u16))); mcs_set = __nv; __nv };
    }
    (*((((((&raw mut (*(he_op)).basic_mcs_nss)) as *mut u8)) as *mut u16))) = mcs_set;
    populate_dot11f_he_operation(mac, pe_session, he_op);
}

// source line 1204
unsafe extern "C" fn lim_tdls_fill_setup_cnf_he_op(mut mac: *mut mac_context, mut peer_capability: u32, mut tdls_setup_cnf: *mut sDot11fTDLSSetupCnf, mut pe_session: *mut pe_session) {
    if (((peer_capability) & ((((8 as i32)) as u32)))) != 0 {
        lim_tdls_populate_he_operations(mac, pe_session, (((&raw mut (*(tdls_setup_cnf)).he_op)) as *mut sDot11fIEhe_op));
    }
}

// source line 1215
unsafe extern "C" fn lim_tdls_fill_he_wideband_offchannel_mcs(mut mac_ctx: *mut mac_context, mut stads: *mut sDphHashNode, mut nss: u8, mut session: *mut pe_session) {
    let mut rates: *mut supported_rates = (((&raw mut (*(stads)).supportedRates)) as *mut supported_rates);
    let mut peer_he_caps: *mut sDot11fIEhe_cap = (((&raw mut (*(stads)).he_config)) as *mut sDot11fIEhe_cap);
    let mut tdls_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_peer_candidate: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut curr_peer_candidate: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut i: i32 = (0 as i32);
    let mut rx_he_mcs_map_160: u16 = (((65530 as i32)) as u16);
    let mut tx_he_mcs_map_160: u16 = (((65530 as i32)) as u16);
    let mut status: u32 = 0 as u32;
    tdls_obj = wlan_vdev_get_tdls_vdev_obj((*(session)).vdev);
    if (!(!(tdls_obj).is_null())) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"failed to ger tdls priv object\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            head = (((((((&raw mut (*(tdls_obj)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
            status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
            '__kf_loop_2: while (((0 as u32)) == (status)) {
                curr_peer_candidate = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
                if (!((qdf_mem_cmp((((((&raw mut ((*(curr_peer_candidate)).peer_mac).bytes)) as *mut [u8; 6])) as *const core::ffi::c_void), (((((&raw mut (*(stads)).staAddr)) as *mut [u8; 6])) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                    tdls_peer_candidate = curr_peer_candidate;
                    break '__kf_loop_2;
                }
                status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
            }
        }
    }
    if (!(!(tdls_peer_candidate).is_null())) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"failed to ger tdls peer object\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(stads)).ch_width) == ((((3 as i32)) as u32))) {
        lim_populate_he_mcs_per_bw(mac_ctx, (((&raw mut (*(rates)).rx_he_mcs_map_160)) as *mut u16), (((&raw mut (*(rates)).tx_he_mcs_map_160)) as *mut u16), (*((((((&raw mut (*(peer_he_caps)).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))), (*((((((&raw mut (*(peer_he_caps)).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))), nss, (*((((((&raw mut (((*((*(mac_ctx)).mlme_cfg)).he_caps).dot11_he_cap).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))), (*((((((&raw mut (((*((*(mac_ctx)).mlme_cfg)).he_caps).dot11_he_cap).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))));
    } else {
        if ((((((*(tdls_peer_candidate)).pref_off_chan_width) as i32)) & ((8 as i32)))) != 0 {
            lim_populate_he_mcs_per_bw(mac_ctx, (((&raw mut (*(rates)).rx_he_mcs_map_160)) as *mut u16), (((&raw mut (*(rates)).tx_he_mcs_map_160)) as *mut u16), rx_he_mcs_map_160, tx_he_mcs_map_160, nss, (*((((((&raw mut (((*((*(mac_ctx)).mlme_cfg)).he_caps).dot11_he_cap).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))), (*((((((&raw mut (((*((*(mac_ctx)).mlme_cfg)).he_caps).dot11_he_cap).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))));
        } else {
            (*(rates)).tx_he_mcs_map_160 = (((65535 as i32)) as u16);
            (*(rates)).rx_he_mcs_map_160 = (((65535 as i32)) as u16);
        }
    }
    if (((*(stads)).ch_width) == ((((4 as i32)) as u32))) {
        lim_populate_he_mcs_per_bw(mac_ctx, (((&raw mut (*(rates)).rx_he_mcs_map_80_80)) as *mut u16), (((&raw mut (*(rates)).tx_he_mcs_map_80_80)) as *mut u16), (*((((((&raw mut (*(peer_he_caps)).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16))), (*((((((&raw mut (*(peer_he_caps)).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16))), nss, (*((((((&raw mut (((*((*(mac_ctx)).mlme_cfg)).he_caps).dot11_he_cap).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16))), (*((((((&raw mut (((*((*(mac_ctx)).mlme_cfg)).he_caps).dot11_he_cap).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16))));
    } else {
        (*(rates)).tx_he_mcs_map_80_80 = (((65535 as i32)) as u16);
        (*(rates)).rx_he_mcs_map_80_80 = (((65535 as i32)) as u16);
    }
}

// source line 1302
unsafe extern "C" fn lim_tdls_populate_he_matching_rate_set(mut mac_ctx: *mut mac_context, mut stads: *mut sDphHashNode, mut nss: u8, mut session: *mut pe_session) {
    lim_populate_he_mcs_set(mac_ctx, (((&raw mut (*(stads)).supportedRates)) as *mut supported_rates), (((&raw mut (*(stads)).he_config)) as *mut sDot11fIEhe_cap), session, nss);
    lim_tdls_fill_he_wideband_offchannel_mcs(mac_ctx, stads, nss, session);
}

// source line 1314
unsafe extern "C" fn lim_tdls_populate_dot11f_he_caps(mut mac: *mut mac_context, mut add_sta_req: *mut tdls_add_sta_req, mut pDot11f: *mut sDot11fIEhe_cap) -> u32 {
    let mut chan_width: u32 = 0 as u32;
    let mut uHECapInfo: __anon_rec_5107f4f2e00a = core::mem::zeroed::<__anon_rec_5107f4f2e00a>();
    if (((((*(add_sta_req)).he_cap_len) as i32)) < ((17 as i32))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"He_capability invalid\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (uHECapInfo).nCfgValue)) as *mut hecap)) as *mut core::ffi::c_void), (((((&raw mut (*(add_sta_req)).he_cap)) as *mut hecap)) as *const core::ffi::c_void), (((29u64)) as u32));
    (*(pDot11f)).present = (((1 as i32)) as u8);
    sDot11fIEhe_cap::__bf_set_htc_he(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_htc_he((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_twt_request(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_twt_request((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_twt_responder(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_twt_responder((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_fragmentation(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_fragmentation((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_max_num_frag_msdu_amsdu_exp(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_max_num_frag_msdu_amsdu_exp((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_min_frag_size(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_min_frag_size((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_trigger_frm_mac_pad(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_trigger_frm_mac_pad((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_multi_tid_aggr_rx_supp(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_multi_tid_aggr_rx_supp((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_he_link_adaptation(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_he_link_adaptation((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_all_ack(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_all_ack((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_trigd_rsp_sched(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_trigd_rsp_sched((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_a_bsr(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_a_bsr((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_broadcast_twt(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_broadcast_twt((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_ba_32bit_bitmap(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_ba_32bit_bitmap((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_mu_cascade(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_mu_cascade((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_ack_enabled_multitid(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_ack_enabled_multitid((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_omi_a_ctrl(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_omi_a_ctrl((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_ofdma_ra(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_ofdma_ra((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_max_ampdu_len_exp_ext(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_max_ampdu_len_exp_ext((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_amsdu_frag(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_amsdu_frag((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_flex_twt_sched(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_flex_twt_sched((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_rx_ctrl_frame(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_rx_ctrl_frame((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_bsrp_ampdu_aggr(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_bsrp_ampdu_aggr((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_qtp(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_qtp((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_a_bqr(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_a_bqr((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_spatial_reuse_param_rspder(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_spatial_reuse_param_rspder((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_ops_supp(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_ops_supp((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_ndp_feedback_supp(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_ndp_feedback_supp((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_amsdu_in_ampdu(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_amsdu_in_ampdu((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    chan_width = he_capability_info::__bf_get_chan_width((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info));
    sDot11fIEhe_cap::__bf_set_chan_width_0(((pDot11f) as *mut sDot11fIEhe_cap), ((chan_width) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_chan_width_1(((pDot11f) as *mut sDot11fIEhe_cap), ((((chan_width) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_chan_width_2(((pDot11f) as *mut sDot11fIEhe_cap), ((((chan_width) >> (((2 as i32)) as u32))) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_chan_width_3(((pDot11f) as *mut sDot11fIEhe_cap), ((((chan_width) >> (((3 as i32)) as u32))) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_chan_width_4(((pDot11f) as *mut sDot11fIEhe_cap), ((((chan_width) >> (((4 as i32)) as u32))) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_chan_width_5(((pDot11f) as *mut sDot11fIEhe_cap), ((((chan_width) >> (((5 as i32)) as u32))) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_chan_width_6(((pDot11f) as *mut sDot11fIEhe_cap), ((((chan_width) >> (((6 as i32)) as u32))) & ((((1 as i32)) as u32))));
    sDot11fIEhe_cap::__bf_set_rx_pream_puncturing(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_rx_pream_puncturing((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_device_class(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_device_class((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_ldpc_coding(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_ldpc_coding((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_he_1x_ltf_800_gi_ppdu(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_he_1x_ltf_800_gi_ppdu((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_midamble_tx_rx_max_nsts(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_midamble_tx_rx_max_nsts((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_he_4x_ltf_3200_gi_ndp(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_he_4x_ltf_3200_gi_ndp((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_tb_ppdu_tx_stbc_lt_80mhz(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_tb_ppdu_tx_stbc_lt_80mhz((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_rx_stbc_lt_80mhz(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_rx_stbc_lt_80mhz((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_tb_ppdu_tx_stbc_gt_80mhz(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_tb_ppdu_tx_stbc_gt_80mhz((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_rx_stbc_gt_80mhz(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_rx_stbc_gt_80mhz((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_doppler(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_doppler((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_ul_mu(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_ul_mu((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_dcm_enc_tx(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_dcm_enc_tx((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_dcm_enc_rx(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_dcm_enc_rx((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_ul_he_mu(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_ul_he_mu((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_su_beamformer(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_su_beamformer((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_su_beamformee(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_su_beamformee((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_mu_beamformer(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_mu_beamformer((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_bfee_sts_lt_80(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_bfee_sts_lt_80((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_bfee_sts_gt_80(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_bfee_sts_gt_80((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_num_sounding_lt_80(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_num_sounding_lt_80((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_num_sounding_gt_80(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_num_sounding_gt_80((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_su_feedback_tone16(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_su_feedback_tone16((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_mu_feedback_tone16(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_mu_feedback_tone16((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_codebook_su(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_codebook_su((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_codebook_mu(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_codebook_mu((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_beamforming_feedback(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_beamforming_feedback((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_he_er_su_ppdu(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_he_er_su_ppdu((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_dl_mu_mimo_part_bw(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_dl_mu_mimo_part_bw((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_ppet_present(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_ppet_present((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_srp(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_srp((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_power_boost(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_power_boost((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_he_ltf_800_gi_4x(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_he_ltf_800_gi_4x((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_max_nc(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_max_nc((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_er_he_ltf_800_gi_4x(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_er_he_ltf_800_gi_4x((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_he_ppdu_20_in_40Mhz_2G(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_he_ppdu_20_in_40Mhz_2G((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_he_ppdu_20_in_160_80p80Mhz(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_he_ppdu_20_in_160_80p80Mhz((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_he_ppdu_80_in_160_80p80Mhz(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_he_ppdu_80_in_160_80p80Mhz((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_er_1x_he_ltf_gi(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_er_1x_he_ltf_gi((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_midamble_tx_rx_1x_he_ltf(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_midamble_tx_rx_1x_he_ltf((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    sDot11fIEhe_cap::__bf_set_reserved2(((pDot11f) as *mut sDot11fIEhe_cap), he_capability_info::__bf_get_reserved2((((&raw mut (uHECapInfo).he_cap)) as *const he_capability_info)));
    (*(pDot11f)).rx_he_mcs_map_lt_80 = core::ptr::read_unaligned(((&raw mut ((uHECapInfo).he_cap).rx_he_mcs_map_lt_80)) as *const u16);
    (*(pDot11f)).tx_he_mcs_map_lt_80 = core::ptr::read_unaligned(((&raw mut ((uHECapInfo).he_cap).tx_he_mcs_map_lt_80)) as *const u16);
    if (sDot11fIEhe_cap::__bf_get_chan_width_2(((pDot11f) as *const sDot11fIEhe_cap))) != 0 {
        (*((((((&raw mut (*(pDot11f)).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))) = core::ptr::read_unaligned(((&raw mut ((uHECapInfo).he_cap).rx_he_mcs_map_160)) as *const u16);
        (*((((((&raw mut (*(pDot11f)).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16))) = core::ptr::read_unaligned(((&raw mut ((uHECapInfo).he_cap).tx_he_mcs_map_160)) as *const u16);
    }
    if (sDot11fIEhe_cap::__bf_get_chan_width_3(((pDot11f) as *const sDot11fIEhe_cap))) != 0 {
        (*((((((&raw mut (*(pDot11f)).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16))) = core::ptr::read_unaligned(((&raw mut ((uHECapInfo).he_cap).rx_he_mcs_map_80_80)) as *const u16);
        (*((((((&raw mut (*(pDot11f)).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16))) = core::ptr::read_unaligned(((&raw mut ((uHECapInfo).he_cap).tx_he_mcs_map_80_80)) as *const u16);
    }
    return (0 as u32);
}

// source line 1449
unsafe extern "C" fn lim_tdls_check_and_force_he_ldpc_cap(mut pe_session: *mut pe_session, mut sta: *mut sDphHashNode) {
    if ((!(pe_session).is_null()) && ((((((*(sta)).he_config).present) as i32)) != 0)) {
        lim_check_and_force_he_ldpc_cap(pe_session, (((&raw mut (*(sta)).he_config)) as *mut sDot11fIEhe_cap));
    }
}

// source line 1456
unsafe extern "C" fn lim_tdls_get_he_ch_width(mut pe_session: *mut pe_session, mut he_cap: *mut sDot11fIEhe_cap) -> u32 {
    let mut ch_width: u32 = (0 as u32);
    if (((((wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq)) as i32)) != 0) && ((((sDot11fIEhe_cap::__bf_get_chan_width_0(((he_cap) as *const sDot11fIEhe_cap))) as i32)) != 0)) {
        return (((1 as i32)) as u32);
    }
    if (sDot11fIEhe_cap::__bf_get_chan_width_3(((he_cap) as *const sDot11fIEhe_cap))) != 0 {
        ch_width = (((4 as i32)) as u32);
    } else {
        if (sDot11fIEhe_cap::__bf_get_chan_width_2(((he_cap) as *const sDot11fIEhe_cap))) != 0 {
            ch_width = (((3 as i32)) as u32);
        } else {
            if (sDot11fIEhe_cap::__bf_get_chan_width_1(((he_cap) as *const sDot11fIEhe_cap))) != 0 {
                ch_width = (((2 as i32)) as u32);
            }
        }
    }
    return ch_width;
}

// source line 1475
unsafe extern "C" fn lim_tdls_update_node_he_caps(mut mac: *mut mac_context, mut add_sta_req: *mut tdls_add_sta_req, mut sta: *mut sDphHashNode, mut pe_session: *mut pe_session, mut wide_band_peer: bool) {
    let mut status: u32 = (0 as u32);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Populating HE IEs\0".as_ptr()) as *const u8));
    status = lim_tdls_populate_dot11f_he_caps(mac, add_sta_req, (((&raw mut (*(sta)).he_config)) as *mut sDot11fIEhe_cap));
    if ((status) != ((0 as u32))) {
        return;
    }
    if (!((((*(sta)).he_config).present) != 0)) {
        return;
    }
    ((*(sta)).mlmStaContext).he_capable = ((1 as i32)) != 0;
    lim_tdls_set_he_chan_width(mac, (((&raw mut (*(sta)).he_config)) as *mut sDot11fIEhe_cap), pe_session, wide_band_peer);
    lim_log_he_cap(mac, (((&raw mut (*(sta)).he_config)) as *mut sDot11fIEhe_cap));
    if lim_is_he_6ghz_band(pe_session) {
        lim_tdls_populate_dot11f_6hgz_he_caps(mac, add_sta_req, (((&raw mut (*(sta)).he_6g_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap));
        lim_update_stads_he_6ghz_op(pe_session, sta);
    }
    (*(sta)).ch_width = lim_tdls_get_he_ch_width(pe_session, (((&raw mut (*(sta)).he_config)) as *mut sDot11fIEhe_cap));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"sta->ch_width %d\0".as_ptr()) as *const u8), (*(sta)).ch_width);
}

// source line 1565
unsafe extern "C" fn lim_ieee80211_pack_ehtcap_tdls(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut len: *mut u8) -> *mut u8 {
    let mut he_cap: sDot11fIEhe_cap = core::mem::zeroed::<sDot11fIEhe_cap>();
    let mut eht_cap_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_band_2g: bool = false;
    let mut self_mode: u32 = 0 as u32;
    if (((!(!(pe_session).is_null()))) || ((!(!(len).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    eht_cap_ie = ((__qdf_mem_malloc((((257 as i32)) as u64), ((b"lim_ieee80211_pack_ehtcap_tdls\0".as_ptr()) as *const u8), (((1576 as i32)) as u32))) as *mut u8);
    if (!(!(eht_cap_ie).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for eht_cap_ie\0".as_ptr()) as *const u8), ((b"lim_ieee80211_pack_ehtcap_tdls\0".as_ptr()) as *const u8));
        (*(len)) = (0 as u8);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    is_band_2g = wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq);
    self_mode = ((*((*(mac)).mlme_cfg)).dot11_mode).dot11_mode;
    populate_dot11f_set_tdls_he_cap(mac, self_mode, (((&raw mut (he_cap))) as *mut sDot11fIEhe_cap), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEhe_6ghz_band_cap), pe_session);
    lim_ieee80211_pack_ehtcap(eht_cap_ie, (*(pe_session)).eht_config, he_cap, is_band_2g);
    (*(len)) = (((((((*(eht_cap_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u8);
    return eht_cap_ie;
}

// source line 1610
unsafe extern "C" fn lim_send_tdls_dis_rsp_frame(mut mac: *mut mac_context, mut peer_mac: qdf_mac_addr, mut dialog: u8, mut pe_session: *mut pe_session, mut addIe: *mut u8, mut addIeLen: u16) -> u32 {
    let mut tdls_dis_rsp: *mut sDot11fTDLSDisRsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fTDLSDisRsp);
    let mut caps: u16 = (0 as u16);
    let mut status: u32 = (0 as u32);
    let mut nPayload: u32 = (0 as u32);
    let mut nBytes: u32 = (0 as u32);
    let mut pFrame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pPacket: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut qdf_status: u32 = 0 as u32;
    let mut selfDot11Mode: u32 = 0 as u32;
    let mut selfaddr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut smeSessionId: u8 = (0 as u8);
    let mut mlo_ie_len: u16 = (0 as u16);
    let mut eht_cap_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut eht_cap_ie_len: u8 = (0 as u8);
    let mut action: u16 = 0 as u16;
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe_session is NULL\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tdls_dis_rsp = ((__qdf_mem_malloc((968u64), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8), (((1642 as i32)) as u32))) as *mut sDot11fTDLSDisRsp);
    if (!(!(tdls_dis_rsp).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocation failed for DisRsp\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    smeSessionId = (*(pe_session)).smeSessionId;
    ((*(tdls_dis_rsp)).Category).category = (((4 as i32)) as u8);
    ((*(tdls_dis_rsp)).Action).action = (((14 as i32)) as u8);
    ((*(tdls_dis_rsp)).DialogToken).token = dialog;
    populate_dot11f_link_iden(mac, pe_session, (((&raw mut (*(tdls_dis_rsp)).LinkIdentifier)) as *mut sDot11fIELinkIdentifier), peer_mac, (((1 as i32)) as u8));
    if ((lim_get_capability_info(mac, (((&raw mut (caps))) as *mut u16), pe_session)) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not retrieve Capabilities value\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8));
    }
    swap_bit_field16(caps, (((((&raw mut (*(tdls_dis_rsp)).Capabilities)) as *mut sDot11fFfCapabilities)) as *mut u16));
    if (((((16 as i32)) as u32)) == (populate_dot11f_rates_tdls(mac, (((&raw mut (*(tdls_dis_rsp)).SuppRates)) as *mut sDot11fIESuppRates), (((&raw mut (*(tdls_dis_rsp)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates), wlan_reg_freq_to_chan((*(mac)).pdev, (*(pe_session)).curr_op_freq)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not populate supported data rates\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8));
    }
    populate_dot11f_tdls_ext_capability(mac, pe_session, (((&raw mut (*(tdls_dis_rsp)).ExtCap)) as *mut sDot11fIEExtCap));
    selfDot11Mode = ((*((*(mac)).mlme_cfg)).dot11_mode).dot11_mode;
    populate_dot11f_tdls_ht_vht_cap(mac, selfDot11Mode, (((&raw mut (*(tdls_dis_rsp)).HTCaps)) as *mut sDot11fIEHTCaps), (((&raw mut (*(tdls_dis_rsp)).VHTCaps)) as *mut sDot11fIEVHTCaps), pe_session);
    lim_tdls_fill_dis_rsp_he_cap(mac, selfDot11Mode, tdls_dis_rsp, pe_session);
    if wlan_vdev_mlme_is_mlo_vdev((*(pe_session)).vdev) {
        mlo_ie_len = lim_send_tdls_mgmt_frame_mlo(mac, pe_session);
    }
    if lim_is_session_eht_capable(pe_session) {
        eht_cap_ie = lim_ieee80211_pack_ehtcap_tdls(mac, pe_session, (((&raw mut (eht_cap_ie_len))) as *mut u8));
        if (!(!(eht_cap_ie).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for eht_cap_ie\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8));
            __qdf_mem_free(((tdls_dis_rsp) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
    }
    if (((((1 as i32)) == (((((*(mac)).lim).gLimTDLSOffChannelEnabled) as i32)))) && ((!(mlme_get_tdls_chan_switch_prohibited((*(pe_session)).vdev))))) {
        populate_dot11f_tdls_offchannel_params(mac, pe_session, (((&raw mut (*(tdls_dis_rsp)).SuppChannels)) as *mut sDot11fIESuppChannels), (((&raw mut (*(tdls_dis_rsp)).SuppOperatingClasses)) as *mut sDot11fIESuppOperatingClasses));
        if ((((((*((*(mac)).mlme_cfg)).gen).band_capability) as u64)) != ((1 as u64))) {
            ((*(tdls_dis_rsp)).ht2040_bss_coexistence).present = (((1 as i32)) as u8);
            sDot11fIEht2040_bss_coexistence::__bf_set_info_request((((&raw mut (*(tdls_dis_rsp)).ht2040_bss_coexistence)) as *mut sDot11fIEht2040_bss_coexistence), (((1 as i32)) as u8));
        }
    } else {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"TDLS offchan not enabled, or channel switch prohibited by AP, gLimTDLSOffChannelEnabled: %d tdls_chan_swit_prohibited: %d\0".as_ptr()) as *const u8), ((((*(mac)).lim).gLimTDLSOffChannelEnabled) as i32), ((mlme_get_tdls_chan_switch_prohibited((*(pe_session)).vdev)) as i32));
    }
    status = dot11f_get_packed_tdls_dis_rsp_size(((mac) as *mut core::ffi::c_void), tdls_dis_rsp, (((&raw mut (nPayload))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to calculate the packed size for a Discovery Response (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8), status);
        nPayload = (((1400u64)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while calculating the packed size for a Discovery Response (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8), status);
        }
    }
    nBytes = ((((((((((((nPayload) as u64)).wrapping_add((24u64)))).wrapping_add(((addIeLen) as u64)))).wrapping_add(((eht_cap_ie_len) as u64)))).wrapping_add(((mlo_ie_len) as u64)))) as u32);
    qdf_status = cds_packet_alloc(((nBytes) as u16), (((((&raw mut (pFrame))) as *mut *mut u8)) as *mut *mut core::ffi::c_void), (((&raw mut (pPacket))) as *mut *mut core::ffi::c_void));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate %d bytes for a TDLS Discovery Request\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8), nBytes);
        __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
        __qdf_mem_free(((tdls_dis_rsp) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((pFrame) as *mut core::ffi::c_void), nBytes);
    lim_tdls_copy_self_mac(pe_session, (((&raw mut (selfaddr))) as *mut u8));
    lim_populate_mac_header(mac, pFrame, (0 as u8), (((13 as i32)) as u8), (((&raw mut (peer_mac).bytes)) as *mut u8), (((&raw mut (selfaddr))) as *mut u8));
    {
        let mut pMacHdr: *mut sSirMacMgmtHdr = ((pFrame) as *mut sSirMacMgmtHdr);
        sSirMacFrameCtl::__bf_set_toDS((((&raw mut (*(pMacHdr)).fc)) as *mut sSirMacFrameCtl), (0 as u8));
        sSirMacFrameCtl::__bf_set_powerMgmt((((&raw mut (*(pMacHdr)).fc)) as *mut sSirMacFrameCtl), (0 as u8));
        sir_copy_mac_addr((((&raw mut (*(pMacHdr)).bssId)) as *mut u8), (((&raw mut (*(pe_session)).bssId)) as *mut u8));
    }
    status = dot11f_pack_tdls_dis_rsp(((mac) as *mut core::ffi::c_void), tdls_dis_rsp, (pFrame).wrapping_offset(((24u64)) as isize), nPayload, (((&raw mut (nPayload))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack a TDLS discovery response (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8), status);
        cds_packet_free(pPacket);
        __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
        __qdf_mem_free(((tdls_dis_rsp) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while packing TDLS Discovery Response (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8), status);
        }
    }
    if (eht_cap_ie_len) != 0 {
        qdf_mem_copy(((((pFrame).wrapping_offset(((24u64)) as isize)).wrapping_offset((nPayload) as isize)) as *mut core::ffi::c_void), ((eht_cap_ie) as *const core::ffi::c_void), ((eht_cap_ie_len) as u32));
        __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
        { let __old = nPayload; let __nv = __old.wrapping_add(((eht_cap_ie_len) as u32)); nPayload = __nv; __nv };
    }
    if (mlo_ie_len) != 0 {
        qdf_status = lim_fill_complete_mlo_ie(pe_session, mlo_ie_len, ((pFrame).wrapping_offset(((24u64)) as isize)).wrapping_offset((nPayload) as isize));
        if (((0 as u32)) != (qdf_status)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"assemble ml ie error\0".as_ptr()) as *const u8));
            mlo_ie_len = (0 as u16);
        }
        { let __old = nPayload; let __nv = __old.wrapping_add(((mlo_ie_len) as u32)); nPayload = __nv; __nv };
    }
    lim_cp_stats_cstats_log_disc_resp_evt(tdls_dis_rsp, pe_session);
    __qdf_mem_free(((tdls_dis_rsp) as *mut core::ffi::c_void));
    if (((0 as i32)) != (((addIeLen) as i32))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Copy Additional Ie Len: %d\0".as_ptr()) as *const u8), ((addIeLen) as i32));
        qdf_mem_copy(((((pFrame).wrapping_offset(((24u64)) as isize)).wrapping_offset((nPayload) as isize)) as *mut core::ffi::c_void), ((addIe) as *const core::ffi::c_void), ((addIeLen) as u32));
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"[TDLS] action: %d (%s) -DIRECT-> OTA peer=%pM\0".as_ptr()) as *const u8), (14 as i32), lim_trace_tdls_action_string((((14 as i32)) as u8)), (((&raw mut (peer_mac).bytes)) as *mut u8));
    ((*(mac)).lim).tdls_frm_session_id = (((*(pe_session)).smeSessionId) as u32);
    lim_diag_mgmt_tx_event_report(mac, ((((pFrame) as *mut sSirMacMgmtHdr)) as *mut core::ffi::c_void), pe_session, (0 as u16), (0 as u16));
    action = (((1038 as i32)) as u16);
    qdf_status = wma_tx_packet(__cds_get_context((((54 as i32)) as u32), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8)), pPacket, ((nBytes) as u16), (((3 as i32)) as u32), (0 as u32), (0 as u8), Some(lim_tx_complete), ((pFrame) as *mut core::ffi::c_void), Some(lim_mgmt_tdls_tx_complete), (((2 as i32)) as u8), smeSessionId, ((0 as i32)) != 0, (0 as u16), (((12 as i32)) as u32), (0 as i8), action);
    if (!((((0 as u32)) == (qdf_status)))) {
        ((*(mac)).lim).tdls_frm_session_id = (((255 as i32)) as u32);
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not send TDLS Discovery Response frame!\0".as_ptr()) as *const u8), ((b"lim_send_tdls_dis_rsp_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1878
unsafe extern "C" fn populate_dotf_tdls_vht_aid(mut mac: *mut mac_context, mut selfDot11Mode: u32, mut peerMac: qdf_mac_addr, mut Aid: *mut sDot11fIEAID, mut pe_session: *mut pe_session) {
    if ((((((((wlan_reg_freq_to_chan((*(mac)).pdev, (*(pe_session)).curr_op_freq)) as i32)) <= ((14 as i32)))) && (((((((*((*(mac)).mlme_cfg)).vht_caps).vht_cap_info).b24ghz_band) as i32)) != 0))) || (((((wlan_reg_freq_to_chan((*(mac)).pdev, (*(pe_session)).curr_op_freq)) as i32)) >= ((14 as i32))))) {
        if ((((if ((((((((((((((selfDot11Mode) == ((((8 as i32)) as u32)))) || (((selfDot11Mode) == ((((9 as i32)) as u32)))))) || (((selfDot11Mode) == ((((10 as i32)) as u32)))))) || (((selfDot11Mode) == ((((11 as i32)) as u32)))))) || (((selfDot11Mode) == ((((12 as i32)) as u32)))))) || (((selfDot11Mode) == ((((13 as i32)) as u32)))))) || (((selfDot11Mode) == ((0 as u32))))) { (1 as i32) } else { (0 as i32) })) != 0) && ((((wma_get_fw_wlan_feat_caps((((2 as i32)) as u32))) as i32)) != 0)) {
            let mut aid: u16 = 0 as u16;
            let mut sta: *mut sDphHashNode = dph_lookup_hash_entry(mac, (((&raw mut (peerMac).bytes)) as *mut u8), (((&raw mut (aid))) as *mut u16), (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table));
            if !(sta).is_null() {
                (*(Aid)).present = (((1 as i32)) as u8);
                (*(Aid)).assocId = ((((((aid) as i32)) | ((49152 as i32)))) as u16);
            } else {
                (*(Aid)).present = (0 as u8);
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta is NULL for %pM\0".as_ptr()) as *const u8), ((b"populate_dotf_tdls_vht_aid\0".as_ptr()) as *const u8), (((&raw mut (peerMac).bytes)) as *mut u8));
            }
        }
    } else {
        (*(Aid)).present = (0 as u8);
        qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Vht not enable from ini for 2.4GHz\0".as_ptr()) as *const u8), ((b"populate_dotf_tdls_vht_aid\0".as_ptr()) as *const u8));
    }
}

// source line 1953
#[inline(always)]
unsafe extern "C" fn wma_tx_frame_with_tx_complete_send(mut mac: *mut mac_context, mut pPacket: *mut core::ffi::c_void, mut nBytes: u16, mut tid: u8, mut pFrame: *mut u8, mut smeSessionId: u8, mut flag: bool) -> u32 {
    return wma_tx_packet(__cds_get_context((((54 as i32)) as u32), ((b"wma_tx_frame_with_tx_complete_send\0".as_ptr()) as *const u8)), pPacket, nBytes, (((5 as i32)) as u32), (((1 as i32)) as u32), tid, Some(lim_tx_complete), ((pFrame) as *mut core::ffi::c_void), Some(lim_mgmt_tdls_tx_complete), (((192 as i32)) as u8), smeSessionId, ((0 as i32)) != 0, (0 as u16), (((12 as i32)) as u32), (0 as i8), (0 as u16));
}

// source line 1974
unsafe extern "C" fn lim_is_wide_band_set(mut ext_capability: *mut u8) -> bool {
    let mut p_ext_cap: *mut s_ext_cap = ((ext_capability) as *mut s_ext_cap);
    if (!(!(p_ext_cap).is_null())) {
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"p_ext_cap->tdls_wider_bw %d\0".as_ptr()) as *const u8), ((s_ext_cap::__bf_get_tdls_wider_bw(((p_ext_cap) as *const s_ext_cap))) as i32));
    return (s_ext_cap::__bf_get_tdls_wider_bw(((p_ext_cap) as *const s_ext_cap))) != 0;
}

// source line 1989
unsafe extern "C" fn lim_send_tdls_link_setup_req_frame(mut mac: *mut mac_context, mut peer_mac: qdf_mac_addr, mut dialog: u8, mut pe_session: *mut pe_session, mut addIe: *mut u8, mut addIeLen: u16, mut ac: u32) -> u32 {
    let mut tdls_setup_req: *mut sDot11fTDLSSetupReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fTDLSSetupReq);
    let mut caps: u16 = (0 as u16);
    let mut status: u32 = (0 as u32);
    let mut payload: u32 = (0 as u32);
    let mut nbytes: u32 = (0 as u32);
    let mut header_offset: u32 = (0 as u32);
    let mut vdev_id: u8 = 0 as u8;
    let mut frame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut packet: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut qdf_status: u32 = 0 as u32;
    let mut selfDot11Mode: u32 = 0 as u32;
    let mut smeSessionId: u8 = (0 as u8);
    let mut sp_length: u8 = (0 as u8);
    let mut mlo_ie_len: u16 = (0 as u16);
    let mut eht_cap_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut eht_cap_ie_len: u8 = (0 as u8);
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe_session is NULL\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_req_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tdls_setup_req = ((__qdf_mem_malloc((1224u64), ((b"lim_send_tdls_link_setup_req_frame\0".as_ptr()) as *const u8), (((2024 as i32)) as u32))) as *mut sDot11fTDLSSetupReq);
    if (!(!(tdls_setup_req).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocation failed for SetupReq\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_req_frame\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    smeSessionId = (*(pe_session)).smeSessionId;
    ((*(tdls_setup_req)).Category).category = (((12 as i32)) as u8);
    ((*(tdls_setup_req)).Action).action = (0 as u8);
    ((*(tdls_setup_req)).DialogToken).token = dialog;
    populate_dot11f_link_iden(mac, pe_session, (((&raw mut (*(tdls_setup_req)).LinkIdentifier)) as *mut sDot11fIELinkIdentifier), peer_mac, (0 as u8));
    if ((lim_get_capability_info(mac, (((&raw mut (caps))) as *mut u16), pe_session)) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not retrieve Capabilities value\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_req_frame\0".as_ptr()) as *const u8));
    }
    swap_bit_field16(caps, (((((&raw mut (*(tdls_setup_req)).Capabilities)) as *mut sDot11fFfCapabilities)) as *mut u16));
    if (((((16 as i32)) as u32)) == (populate_dot11f_rates_tdls(mac, (((&raw mut (*(tdls_setup_req)).SuppRates)) as *mut sDot11fIESuppRates), (((&raw mut (*(tdls_setup_req)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates), wlan_reg_freq_to_chan((*(mac)).pdev, (*(pe_session)).curr_op_freq)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not populate supported data rates\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_req_frame\0".as_ptr()) as *const u8));
    }
    populate_dot11f_tdls_ext_capability(mac, pe_session, (((&raw mut (*(tdls_setup_req)).ExtCap)) as *mut sDot11fIEExtCap));
    if (((1 as i32)) == (((((*(mac)).lim).gLimTDLSWmmMode) as i32))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"populate WMM IE in Setup Request Frame\0".as_ptr()) as *const u8));
        sp_length = ((*((*(mac)).mlme_cfg)).wmm_params).max_sp_length;
        ((*(tdls_setup_req)).WMMInfoStation).version = (((1 as i32)) as u8);
        sDot11fIEWMMInfoStation::__bf_set_acvo_uapsd((((&raw mut (*(tdls_setup_req)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation), ((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((1 as i32)))) as u8));
        sDot11fIEWMMInfoStation::__bf_set_acvi_uapsd((((&raw mut (*(tdls_setup_req)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation), ((((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) as u8));
        sDot11fIEWMMInfoStation::__bf_set_acbk_uapsd((((&raw mut (*(tdls_setup_req)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation), ((((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((4 as i32)))) >> (((2 as i32)) as u32))) as u8));
        sDot11fIEWMMInfoStation::__bf_set_acbe_uapsd((((&raw mut (*(tdls_setup_req)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation), ((((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((8 as i32)))) >> (((3 as i32)) as u32))) as u8));
        sDot11fIEWMMInfoStation::__bf_set_max_sp_length((((&raw mut (*(tdls_setup_req)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation), sp_length);
        ((*(tdls_setup_req)).WMMInfoStation).present = (((1 as i32)) as u8);
    } else {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"populate QOS IE in Setup Request Frame\0".as_ptr()) as *const u8));
        ((*(tdls_setup_req)).QOSCapsStation).present = (((1 as i32)) as u8);
        sDot11fIEQOSCapsStation::__bf_set_max_sp_length((((&raw mut (*(tdls_setup_req)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation), (0 as u8));
        sDot11fIEQOSCapsStation::__bf_set_qack((((&raw mut (*(tdls_setup_req)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation), (0 as u8));
        sDot11fIEQOSCapsStation::__bf_set_acbe_uapsd((((&raw mut (*(tdls_setup_req)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation), ((((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((8 as i32)))) >> (((3 as i32)) as u32))) as u8));
        sDot11fIEQOSCapsStation::__bf_set_acbk_uapsd((((&raw mut (*(tdls_setup_req)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation), ((((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((4 as i32)))) >> (((2 as i32)) as u32))) as u8));
        sDot11fIEQOSCapsStation::__bf_set_acvi_uapsd((((&raw mut (*(tdls_setup_req)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation), ((((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) as u8));
        sDot11fIEQOSCapsStation::__bf_set_acvo_uapsd((((&raw mut (*(tdls_setup_req)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation), ((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((1 as i32)))) as u8));
    }
    selfDot11Mode = ((*((*(mac)).mlme_cfg)).dot11_mode).dot11_mode;
    populate_dot11f_tdls_ht_vht_cap(mac, selfDot11Mode, (((&raw mut (*(tdls_setup_req)).HTCaps)) as *mut sDot11fIEHTCaps), (((&raw mut (*(tdls_setup_req)).VHTCaps)) as *mut sDot11fIEVHTCaps), pe_session);
    lim_tdls_fill_setup_req_he_cap(mac, selfDot11Mode, tdls_setup_req, pe_session);
    populate_dotf_tdls_vht_aid(mac, selfDot11Mode, peer_mac, (((&raw mut (*(tdls_setup_req)).AID)) as *mut sDot11fIEAID), pe_session);
    if wlan_vdev_mlme_is_mlo_vdev((*(pe_session)).vdev) {
        mlo_ie_len = lim_send_tdls_mgmt_frame_mlo(mac, pe_session);
    }
    if lim_is_session_eht_capable(pe_session) {
        eht_cap_ie = lim_ieee80211_pack_ehtcap_tdls(mac, pe_session, (((&raw mut (eht_cap_ie_len))) as *mut u8));
        if (!(!(eht_cap_ie).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for eht_cap_ie\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_req_frame\0".as_ptr()) as *const u8));
            __qdf_mem_free(((tdls_setup_req) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
    }
    if (((((1 as i32)) == (((((*(mac)).lim).gLimTDLSOffChannelEnabled) as i32)))) && ((!(mlme_get_tdls_chan_switch_prohibited((*(pe_session)).vdev))))) {
        populate_dot11f_tdls_offchannel_params(mac, pe_session, (((&raw mut (*(tdls_setup_req)).SuppChannels)) as *mut sDot11fIESuppChannels), (((&raw mut (*(tdls_setup_req)).SuppOperatingClasses)) as *mut sDot11fIESuppOperatingClasses));
        if ((((((*((*(mac)).mlme_cfg)).gen).band_capability) as u64)) != ((1 as u64))) {
            ((*(tdls_setup_req)).ht2040_bss_coexistence).present = (((1 as i32)) as u8);
            sDot11fIEht2040_bss_coexistence::__bf_set_info_request((((&raw mut (*(tdls_setup_req)).ht2040_bss_coexistence)) as *mut sDot11fIEht2040_bss_coexistence), (((1 as i32)) as u8));
        }
    } else {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"TDLS offchan not enabled, or channel switch prohibited by AP, gLimTDLSOffChannelEnabled: %d tdls_chan_swit_prohibited: %d\0".as_ptr()) as *const u8), ((((*(mac)).lim).gLimTDLSOffChannelEnabled) as i32), ((mlme_get_tdls_chan_switch_prohibited((*(pe_session)).vdev)) as i32));
    }
    status = dot11f_get_packed_tdls_setup_req_size(((mac) as *mut core::ffi::c_void), tdls_setup_req, (((&raw mut (payload))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to calculate the packed size for a Setup Request (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_req_frame\0".as_ptr()) as *const u8), status);
        payload = (((1400u64)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while calculating the packed size for a Setup Request (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_req_frame\0".as_ptr()) as *const u8), status);
        }
    }
    nbytes = ((((((((((((((((payload) as u64)).wrapping_add((if (((((((pe_session::__bf_get_limQosEnabled(((pe_session) as *const pe_session))) as i32)) != 0) && (((((((((*(pe_session)).limCurrentBssCaps) as i32)) & ((512 as i32)))) >> (((9 as i32)) as u32))) != 0))) || ((((((pe_session::__bf_get_limWmeEnabled(((pe_session) as *const pe_session))) as i32)) != 0) && (((((((((*(pe_session)).limCurrentBssQosCaps) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) != 0)))) { (26u64) } else { (24u64) })))).wrapping_add((8u64)))).wrapping_add((((1 as i32)) as u64)))).wrapping_add(((addIeLen) as u64)))).wrapping_add(((eht_cap_ie_len) as u64)))).wrapping_add(((mlo_ie_len) as u64)))) as u32);
    qdf_status = cds_packet_alloc(((nbytes) as u16), (((((&raw mut (frame))) as *mut *mut u8)) as *mut *mut core::ffi::c_void), (((&raw mut (packet))) as *mut *mut core::ffi::c_void));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate %d bytes for a TDLS Setup Request\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_req_frame\0".as_ptr()) as *const u8), nbytes);
        __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
        __qdf_mem_free(((tdls_setup_req) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((frame) as *mut core::ffi::c_void), nbytes);
    header_offset = lim_prepare_tdls_frame_header(mac, frame, (((&raw mut (*(tdls_setup_req)).LinkIdentifier)) as *mut sDot11fIELinkIdentifier), (0 as u8), (0 as u8), (((if ((ac) == ((((1 as i32)) as u32))) { (4 as i32) } else { (1 as i32) })) as u8), pe_session);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"SupportedChnlWidth: %x rxMCSMap: %x rxMCSMap: %x txSupDataRate: %x\0".as_ptr()) as *const u8), ((sDot11fIEVHTCaps::__bf_get_supportedChannelWidthSet((((&raw mut (*(tdls_setup_req)).VHTCaps)) as *const sDot11fIEVHTCaps))) as i32), ((((*(tdls_setup_req)).VHTCaps).rxMCSMap) as i32), ((((*(tdls_setup_req)).VHTCaps).txMCSMap) as i32), ((sDot11fIEVHTCaps::__bf_get_txSupDataRate((((&raw mut (*(tdls_setup_req)).VHTCaps)) as *const sDot11fIEVHTCaps))) as i32));
    status = dot11f_pack_tdls_setup_req(((mac) as *mut core::ffi::c_void), tdls_setup_req, (frame).wrapping_offset((header_offset) as isize), payload, (((&raw mut (payload))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack a TDLS Setup request (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_req_frame\0".as_ptr()) as *const u8), status);
        cds_packet_free(packet);
        __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
        __qdf_mem_free(((tdls_setup_req) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while packing TDLS Setup Request (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_req_frame\0".as_ptr()) as *const u8), status);
        }
    }
    lim_cp_stats_cstats_log_setup_req_evt(tdls_setup_req, pe_session);
    __qdf_mem_free(((tdls_setup_req) as *mut core::ffi::c_void));
    if ((((addIeLen) as i32)) != ((0 as i32))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Copy Additional Ie Len = %d\0".as_ptr()) as *const u8), ((addIeLen) as i32));
        qdf_mem_copy(((((frame).wrapping_offset((header_offset) as isize)).wrapping_offset((payload) as isize)) as *mut core::ffi::c_void), ((addIe) as *const core::ffi::c_void), ((addIeLen) as u32));
        { let __old = payload; let __nv = __old.wrapping_add(((addIeLen) as u32)); payload = __nv; __nv };
    }
    if (eht_cap_ie_len) != 0 {
        qdf_mem_copy(((((frame).wrapping_offset((header_offset) as isize)).wrapping_offset((payload) as isize)) as *mut core::ffi::c_void), ((eht_cap_ie) as *const core::ffi::c_void), ((eht_cap_ie_len) as u32));
        __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
        { let __old = payload; let __nv = __old.wrapping_add(((eht_cap_ie_len) as u32)); payload = __nv; __nv };
    }
    if (mlo_ie_len) != 0 {
        qdf_status = lim_fill_complete_mlo_ie(pe_session, mlo_ie_len, ((frame).wrapping_offset((header_offset) as isize)).wrapping_offset((payload) as isize));
        if (((0 as u32)) != (qdf_status)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"assemble ml ie error\0".as_ptr()) as *const u8));
            mlo_ie_len = (0 as u16);
        }
        { let __old = payload; let __nv = __old.wrapping_add(((mlo_ie_len) as u32)); payload = __nv; __nv };
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"[TDLS] action: %d (%s) -AP-> OTA peer=%pM\0".as_ptr()) as *const u8), (0 as i32), lim_trace_tdls_action_string((0 as u8)), (((&raw mut (peer_mac).bytes)) as *mut u8));
    ((*(mac)).lim).tdls_frm_session_id = (((*(pe_session)).smeSessionId) as u32);
    vdev_id = lim_get_assoc_link_vdev_id(pe_session);
    lim_diag_mgmt_tx_event_report(mac, ((((frame) as *mut sSirMacMgmtHdr)) as *mut core::ffi::c_void), pe_session, (0 as u16), (0 as u16));
    qdf_status = wma_tx_frame_with_tx_complete_send(mac, packet, ((nbytes) as u16), (((4 as i32)) as u8), frame, vdev_id, ((1 as i32)) != 0);
    if (!((((0 as u32)) == (qdf_status)))) {
        ((*(mac)).lim).tdls_frm_session_id = (((255 as i32)) as u32);
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not send TDLS Setup Request frame!\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_req_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2313
unsafe extern "C" fn lim_send_tdls_teardown_frame(mut mac: *mut mac_context, mut peer_mac: qdf_mac_addr, mut reason: u16, mut responder: u8, mut pe_session: *mut pe_session, mut addIe: *mut u8, mut addIeLen: u16, mut ac: u32) -> u32 {
    let mut teardown: *mut sDot11fTDLSTeardown = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fTDLSTeardown);
    let mut status: u32 = (0 as u32);
    let mut payload: u32 = (0 as u32);
    let mut nbytes: u32 = (0 as u32);
    let mut header_offset: u32 = (0 as u32);
    let mut frame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut packet: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut vdev_id: u8 = 0 as u8;
    let mut qdf_status: u32 = 0 as u32;
    let mut padlen: u32 = (0 as u32);
    let mut smeSessionId: u8 = (0 as u8);
    let mut sta_ds: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut aid: u16 = (0 as u16);
    let mut qos_mode: u8 = (0 as u8);
    let mut tdls_link_type: u8 = 0 as u8;
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe_session is NULL\0".as_ptr()) as *const u8), ((b"lim_send_tdls_teardown_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    teardown = ((__qdf_mem_malloc((244u64), ((b"lim_send_tdls_teardown_frame\0".as_ptr()) as *const u8), (((2344 as i32)) as u32))) as *mut sDot11fTDLSTeardown);
    if (!(!(teardown).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocation failed for teardown\0".as_ptr()) as *const u8), ((b"lim_send_tdls_teardown_frame\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    smeSessionId = (*(pe_session)).smeSessionId;
    ((*(teardown)).Category).category = (((12 as i32)) as u8);
    ((*(teardown)).Action).action = (((3 as i32)) as u8);
    ((*(teardown)).Reason).code = reason;
    populate_dot11f_link_iden(mac, pe_session, (((&raw mut (*(teardown)).LinkIdentifier)) as *mut sDot11fIELinkIdentifier), peer_mac, (((if ((((responder) as i32)) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) as u8));
    status = dot11f_get_packed_tdls_teardown_size(((mac) as *mut core::ffi::c_void), teardown, (((&raw mut (payload))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to calculate the packed size for a discovery Request (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_teardown_frame\0".as_ptr()) as *const u8), status);
        payload = (((1400u64)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while calculating the packed size for a discovery Request (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_teardown_frame\0".as_ptr()) as *const u8), status);
        }
    }
    sta_ds = dph_lookup_hash_entry(mac, (((&raw mut (*(pe_session)).bssId)) as *mut u8), (((&raw mut (aid))) as *mut u16), (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table));
    if !(sta_ds).is_null() {
        qos_mode = sDphHashNode::__bf_get_qosMode(((sta_ds) as *const sDphHashNode));
    }
    if ((((reason) as i32)) == ((25 as i32))) {
        tdls_link_type = (0 as u8);
    } else {
        tdls_link_type = (((1 as i32)) as u8);
    }
    nbytes = ((((((((payload) as u64)).wrapping_add((8u64)))).wrapping_add((((1 as i32)) as u64)))) as u32);
    { let __old = nbytes; let __nv = __old.wrapping_add(((addIeLen) as u32)); nbytes = __nv; __nv };
    if (((((((((((pe_session::__bf_get_limQosEnabled(((pe_session) as *const pe_session))) as i32)) != 0) && (((((((((*(pe_session)).limCurrentBssCaps) as i32)) & ((512 as i32)))) >> (((9 as i32)) as u32))) != 0))) || ((((((pe_session::__bf_get_limWmeEnabled(((pe_session) as *const pe_session))) as i32)) != 0) && (((((((((*(pe_session)).limCurrentBssQosCaps) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) != 0))))) && (((((tdls_link_type) as i32)) == ((0 as i32)))))) || (((((((tdls_link_type) as i32)) == ((1 as i32)))) && ((((qos_mode) as i32)) != 0)))) {
        { let __old = nbytes; let __nv = __old.wrapping_add((((26u64)) as u32)); nbytes = __nv; __nv };
    } else {
        { let __old = nbytes; let __nv = __old.wrapping_add((((24u64)) as u32)); nbytes = __nv; __nv };
    }
    if ((((payload).wrapping_add((((1 as i32)) as u32)))) < ((((46 as i32)) as u32))) {
        padlen = (((((46 as i32)) as u32)).wrapping_sub(((payload).wrapping_add((((1 as i32)) as u32)))));
        if ((padlen) < ((((5 as i32)) as u32))) {
            padlen = (((5 as i32)) as u32);
        }
        { let __old = nbytes; let __nv = __old.wrapping_add(padlen); nbytes = __nv; __nv };
    }
    qdf_status = cds_packet_alloc(((nbytes) as u16), (((((&raw mut (frame))) as *mut *mut u8)) as *mut *mut core::ffi::c_void), (((&raw mut (packet))) as *mut *mut core::ffi::c_void));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate %d bytes for a TDLS Teardown Frame.\0".as_ptr()) as *const u8), ((b"lim_send_tdls_teardown_frame\0".as_ptr()) as *const u8), nbytes);
        __qdf_mem_free(((teardown) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((frame) as *mut core::ffi::c_void), nbytes);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Reason of TDLS Teardown: %d\0".as_ptr()) as *const u8), ((reason) as i32));
    header_offset = lim_prepare_tdls_frame_header(mac, frame, (((&raw mut (*(teardown)).LinkIdentifier)) as *mut sDot11fIELinkIdentifier), (((if ((((reason) as i32)) == ((25 as i32))) { (0 as i32) } else { (1 as i32) })) as u8), (((if ((((responder) as i32)) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) as u8), (((if ((ac) == ((((1 as i32)) as u32))) { (4 as i32) } else { (1 as i32) })) as u8), pe_session);
    status = dot11f_pack_tdls_teardown(((mac) as *mut core::ffi::c_void), teardown, (frame).wrapping_offset((header_offset) as isize), payload, (((&raw mut (payload))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack a TDLS Teardown frame (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_teardown_frame\0".as_ptr()) as *const u8), status);
        cds_packet_free(packet);
        __qdf_mem_free(((teardown) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while packing TDLS Teardown frame (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_teardown_frame\0".as_ptr()) as *const u8), status);
        }
    }
    lim_cp_stats_cstats_log_tear_down_evt(teardown, pe_session);
    __qdf_mem_free(((teardown) as *mut core::ffi::c_void));
    if ((((addIeLen) as i32)) != ((0 as i32))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Copy Additional Ie Len = %d\0".as_ptr()) as *const u8), ((addIeLen) as i32));
        qdf_mem_copy(((((frame).wrapping_offset((header_offset) as isize)).wrapping_offset((payload) as isize)) as *mut core::ffi::c_void), ((addIe) as *const core::ffi::c_void), ((addIeLen) as u32));
    }
    if ((padlen) != ((0 as u32))) {
        let mut padVendorSpecific: *mut u8 = (((frame).wrapping_offset((header_offset) as isize)).wrapping_offset((payload) as isize)).wrapping_offset((((addIeLen) as i32)) as isize);
        (*(padVendorSpecific).wrapping_offset(((0 as i32)) as isize)) = (((221 as i32)) as u8);
        (*(padVendorSpecific).wrapping_offset(((1 as i32)) as isize)) = ((((padlen).wrapping_sub((((2 as i32)) as u32)))) as u8);
        (*(padVendorSpecific).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
        (*(padVendorSpecific).wrapping_offset(((3 as i32)) as isize)) = (((160 as i32)) as u8);
        (*(padVendorSpecific).wrapping_offset(((4 as i32)) as isize)) = (((198 as i32)) as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Padding Vendor Specific Ie Len = %d\0".as_ptr()) as *const u8), padlen);
        if ((padlen) > ((((5 as i32)) as u32))) {
            qdf_mem_zero(((((((frame).wrapping_offset((header_offset) as isize)).wrapping_offset((payload) as isize)).wrapping_offset((((addIeLen) as i32)) as isize)).wrapping_offset(((5 as i32)) as isize)) as *mut core::ffi::c_void), ((padlen).wrapping_sub((((5 as i32)) as u32))));
        }
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"[TDLS] vdev:%d action: %d (%s) -%s-> OTA peer=%pM\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32), (3 as i32), lim_trace_tdls_action_string((((3 as i32)) as u8)), (if ((((reason) as i32)) == ((25 as i32))) { ((b"AP\0".as_ptr()) as *mut u8) } else { ((b"DIRECT\0".as_ptr()) as *mut u8) }), (((&raw mut (peer_mac).bytes)) as *mut u8));
    ((*(mac)).lim).tdls_frm_session_id = (((*(pe_session)).smeSessionId) as u32);
    vdev_id = lim_get_assoc_link_vdev_id(pe_session);
    lim_diag_mgmt_tx_event_report(mac, ((((frame) as *mut sSirMacMgmtHdr)) as *mut core::ffi::c_void), pe_session, (0 as u16), (0 as u16));
    qdf_status = wma_tx_frame_with_tx_complete_send(mac, packet, ((nbytes) as u16), (((4 as i32)) as u8), frame, vdev_id, ((if ((((reason) as i32)) == ((25 as i32))) { (1 as i32) } else { (0 as i32) })) != 0);
    if (!((((0 as u32)) == (qdf_status)))) {
        ((*(mac)).lim).tdls_frm_session_id = (((255 as i32)) as u32);
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not send TDLS Teardown frame\0".as_ptr()) as *const u8), ((b"lim_send_tdls_teardown_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2530
unsafe extern "C" fn lim_send_tdls_setup_rsp_frame(mut mac: *mut mac_context, mut peer_mac: qdf_mac_addr, mut dialog: u8, mut pe_session: *mut pe_session, mut setupStatus: u32, mut addIe: *mut u8, mut addIeLen: u16, mut ac: u32) -> u32 {
    let mut setup_rsp: *mut sDot11fTDLSSetupRsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fTDLSSetupRsp);
    let mut status: u32 = (0 as u32);
    let mut caps: u16 = (0 as u16);
    let mut nPayload: u32 = (0 as u32);
    let mut header_offset: u32 = (0 as u32);
    let mut nBytes: u32 = (0 as u32);
    let mut pFrame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pPacket: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut qdf_status: u32 = 0 as u32;
    let mut selfDot11Mode: u32 = 0 as u32;
    let mut max_sp_length: u8 = (0 as u8);
    let mut vdev_id: u8 = 0 as u8;
    let mut smeSessionId: u8 = (0 as u8);
    let mut mlo_ie_len: u16 = (0 as u16);
    let mut eht_cap_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut eht_cap_ie_len: u8 = (0 as u8);
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe_session is NULL\0".as_ptr()) as *const u8), ((b"lim_send_tdls_setup_rsp_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    setup_rsp = ((__qdf_mem_malloc((1232u64), ((b"lim_send_tdls_setup_rsp_frame\0".as_ptr()) as *const u8), (((2564 as i32)) as u32))) as *mut sDot11fTDLSSetupRsp);
    if (!(!(setup_rsp).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocation failed for SetupRsp\0".as_ptr()) as *const u8), ((b"lim_send_tdls_setup_rsp_frame\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    smeSessionId = (*(pe_session)).smeSessionId;
    ((*(setup_rsp)).Category).category = (((12 as i32)) as u8);
    ((*(setup_rsp)).Action).action = (((1 as i32)) as u8);
    ((*(setup_rsp)).DialogToken).token = dialog;
    populate_dot11f_link_iden(mac, pe_session, (((&raw mut (*(setup_rsp)).LinkIdentifier)) as *mut sDot11fIELinkIdentifier), peer_mac, (((1 as i32)) as u8));
    if ((lim_get_capability_info(mac, (((&raw mut (caps))) as *mut u16), pe_session)) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not retrieve Capabilities value\0".as_ptr()) as *const u8), ((b"lim_send_tdls_setup_rsp_frame\0".as_ptr()) as *const u8));
    }
    swap_bit_field16(caps, (((((&raw mut (*(setup_rsp)).Capabilities)) as *mut sDot11fFfCapabilities)) as *mut u16));
    if (((((16 as i32)) as u32)) == (populate_dot11f_rates_tdls(mac, (((&raw mut (*(setup_rsp)).SuppRates)) as *mut sDot11fIESuppRates), (((&raw mut (*(setup_rsp)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates), wlan_reg_freq_to_chan((*(mac)).pdev, (*(pe_session)).curr_op_freq)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not populate supported data rates\0".as_ptr()) as *const u8), ((b"lim_send_tdls_setup_rsp_frame\0".as_ptr()) as *const u8));
    }
    populate_dot11f_tdls_ext_capability(mac, pe_session, (((&raw mut (*(setup_rsp)).ExtCap)) as *mut sDot11fIEExtCap));
    if (((1 as i32)) == (((((*(mac)).lim).gLimTDLSWmmMode) as i32))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"populate WMM IE in Setup Response frame\0".as_ptr()) as *const u8));
        max_sp_length = ((*((*(mac)).mlme_cfg)).wmm_params).max_sp_length;
        ((*(setup_rsp)).WMMInfoStation).version = (((1 as i32)) as u8);
        sDot11fIEWMMInfoStation::__bf_set_acvo_uapsd((((&raw mut (*(setup_rsp)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation), ((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((1 as i32)))) as u8));
        sDot11fIEWMMInfoStation::__bf_set_acvi_uapsd((((&raw mut (*(setup_rsp)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation), ((((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) as u8));
        sDot11fIEWMMInfoStation::__bf_set_acbk_uapsd((((&raw mut (*(setup_rsp)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation), ((((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((4 as i32)))) >> (((2 as i32)) as u32))) as u8));
        sDot11fIEWMMInfoStation::__bf_set_acbe_uapsd((((&raw mut (*(setup_rsp)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation), ((((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((8 as i32)))) >> (((3 as i32)) as u32))) as u8));
        sDot11fIEWMMInfoStation::__bf_set_max_sp_length((((&raw mut (*(setup_rsp)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation), max_sp_length);
        ((*(setup_rsp)).WMMInfoStation).present = (((1 as i32)) as u8);
    } else {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"populate QOS IE in Setup Response frame\0".as_ptr()) as *const u8));
        ((*(setup_rsp)).QOSCapsStation).present = (((1 as i32)) as u8);
        sDot11fIEQOSCapsStation::__bf_set_max_sp_length((((&raw mut (*(setup_rsp)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation), (0 as u8));
        sDot11fIEQOSCapsStation::__bf_set_qack((((&raw mut (*(setup_rsp)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation), (0 as u8));
        sDot11fIEQOSCapsStation::__bf_set_acbe_uapsd((((&raw mut (*(setup_rsp)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation), ((((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((8 as i32)))) >> (((3 as i32)) as u32))) as u8));
        sDot11fIEQOSCapsStation::__bf_set_acbk_uapsd((((&raw mut (*(setup_rsp)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation), ((((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((4 as i32)))) >> (((2 as i32)) as u32))) as u8));
        sDot11fIEQOSCapsStation::__bf_set_acvi_uapsd((((&raw mut (*(setup_rsp)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation), ((((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) as u8));
        sDot11fIEQOSCapsStation::__bf_set_acvo_uapsd((((&raw mut (*(setup_rsp)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation), ((((((((*(mac)).lim).gLimTDLSUapsdMask) as i32)) & ((1 as i32)))) as u8));
    }
    selfDot11Mode = ((*((*(mac)).mlme_cfg)).dot11_mode).dot11_mode;
    populate_dot11f_tdls_ht_vht_cap(mac, selfDot11Mode, (((&raw mut (*(setup_rsp)).HTCaps)) as *mut sDot11fIEHTCaps), (((&raw mut (*(setup_rsp)).VHTCaps)) as *mut sDot11fIEVHTCaps), pe_session);
    lim_tdls_fill_setup_rsp_he_cap(mac, selfDot11Mode, setup_rsp, pe_session);
    populate_dotf_tdls_vht_aid(mac, selfDot11Mode, peer_mac, (((&raw mut (*(setup_rsp)).AID)) as *mut sDot11fIEAID), pe_session);
    if wlan_vdev_mlme_is_mlo_vdev((*(pe_session)).vdev) {
        mlo_ie_len = lim_send_tdls_mgmt_frame_mlo(mac, pe_session);
    }
    if lim_is_session_eht_capable(pe_session) {
        eht_cap_ie = lim_ieee80211_pack_ehtcap_tdls(mac, pe_session, (((&raw mut (eht_cap_ie_len))) as *mut u8));
        if (!(!(eht_cap_ie).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for eht_cap_ie\0".as_ptr()) as *const u8), ((b"lim_send_tdls_setup_rsp_frame\0".as_ptr()) as *const u8));
            __qdf_mem_free(((setup_rsp) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
    }
    if (((((1 as i32)) == (((((*(mac)).lim).gLimTDLSOffChannelEnabled) as i32)))) && ((!(mlme_get_tdls_chan_switch_prohibited((*(pe_session)).vdev))))) {
        populate_dot11f_tdls_offchannel_params(mac, pe_session, (((&raw mut (*(setup_rsp)).SuppChannels)) as *mut sDot11fIESuppChannels), (((&raw mut (*(setup_rsp)).SuppOperatingClasses)) as *mut sDot11fIESuppOperatingClasses));
        if ((((((*((*(mac)).mlme_cfg)).gen).band_capability) as u64)) != ((1 as u64))) {
            ((*(setup_rsp)).ht2040_bss_coexistence).present = (((1 as i32)) as u8);
            sDot11fIEht2040_bss_coexistence::__bf_set_info_request((((&raw mut (*(setup_rsp)).ht2040_bss_coexistence)) as *mut sDot11fIEht2040_bss_coexistence), (((1 as i32)) as u8));
        }
    } else {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"TDLS offchan not enabled, or channel switch prohibited by AP, gLimTDLSOffChannelEnabled: %d tdls_chan_swit_prohibited: %d\0".as_ptr()) as *const u8), ((((*(mac)).lim).gLimTDLSOffChannelEnabled) as i32), ((mlme_get_tdls_chan_switch_prohibited((*(pe_session)).vdev)) as i32));
    }
    ((*(setup_rsp)).Status).status = ((setupStatus) as u16);
    status = dot11f_get_packed_tdls_setup_rsp_size(((mac) as *mut core::ffi::c_void), setup_rsp, (((&raw mut (nPayload))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to calculate the packed size for a Setup Response (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_setup_rsp_frame\0".as_ptr()) as *const u8), status);
        nPayload = (((1400u64)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while calculating the packed size for Setup Response (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_setup_rsp_frame\0".as_ptr()) as *const u8), status);
        }
    }
    nBytes = ((((((((((((((((nPayload) as u64)).wrapping_add((if (((((((pe_session::__bf_get_limQosEnabled(((pe_session) as *const pe_session))) as i32)) != 0) && (((((((((*(pe_session)).limCurrentBssCaps) as i32)) & ((512 as i32)))) >> (((9 as i32)) as u32))) != 0))) || ((((((pe_session::__bf_get_limWmeEnabled(((pe_session) as *const pe_session))) as i32)) != 0) && (((((((((*(pe_session)).limCurrentBssQosCaps) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) != 0)))) { (26u64) } else { (24u64) })))).wrapping_add((8u64)))).wrapping_add((((1 as i32)) as u64)))).wrapping_add(((addIeLen) as u64)))).wrapping_add(((eht_cap_ie_len) as u64)))).wrapping_add(((mlo_ie_len) as u64)))) as u32);
    qdf_status = cds_packet_alloc(((nBytes) as u16), (((((&raw mut (pFrame))) as *mut *mut u8)) as *mut *mut core::ffi::c_void), (((&raw mut (pPacket))) as *mut *mut core::ffi::c_void));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate %d bytes for a TDLS Setup Response\0".as_ptr()) as *const u8), ((b"lim_send_tdls_setup_rsp_frame\0".as_ptr()) as *const u8), nBytes);
        __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
        __qdf_mem_free(((setup_rsp) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((pFrame) as *mut core::ffi::c_void), nBytes);
    header_offset = lim_prepare_tdls_frame_header(mac, pFrame, (((&raw mut (*(setup_rsp)).LinkIdentifier)) as *mut sDot11fIELinkIdentifier), (0 as u8), (((1 as i32)) as u8), (((if ((ac) == ((((1 as i32)) as u32))) { (4 as i32) } else { (1 as i32) })) as u8), pe_session);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"SupportedChnlWidth: %x rxMCSMap: %x rxMCSMap: %x txSupDataRate: %x\0".as_ptr()) as *const u8), ((sDot11fIEVHTCaps::__bf_get_supportedChannelWidthSet((((&raw mut (*(setup_rsp)).VHTCaps)) as *const sDot11fIEVHTCaps))) as i32), ((((*(setup_rsp)).VHTCaps).rxMCSMap) as i32), ((((*(setup_rsp)).VHTCaps).txMCSMap) as i32), ((sDot11fIEVHTCaps::__bf_get_txSupDataRate((((&raw mut (*(setup_rsp)).VHTCaps)) as *const sDot11fIEVHTCaps))) as i32));
    status = dot11f_pack_tdls_setup_rsp(((mac) as *mut core::ffi::c_void), setup_rsp, (pFrame).wrapping_offset((header_offset) as isize), nPayload, (((&raw mut (nPayload))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack a TDLS Setup Response (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_setup_rsp_frame\0".as_ptr()) as *const u8), status);
        cds_packet_free(pPacket);
        __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
        __qdf_mem_free(((setup_rsp) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while packing TDLS Setup Response (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_setup_rsp_frame\0".as_ptr()) as *const u8), status);
        }
    }
    lim_cp_stats_cstats_log_setup_resp_evt(setup_rsp, pe_session);
    __qdf_mem_free(((setup_rsp) as *mut core::ffi::c_void));
    if ((((addIeLen) as i32)) != ((0 as i32))) {
        qdf_mem_copy(((((pFrame).wrapping_offset((header_offset) as isize)).wrapping_offset((nPayload) as isize)) as *mut core::ffi::c_void), ((addIe) as *const core::ffi::c_void), ((addIeLen) as u32));
        { let __old = nPayload; let __nv = __old.wrapping_add(((addIeLen) as u32)); nPayload = __nv; __nv };
    }
    if (eht_cap_ie_len) != 0 {
        qdf_mem_copy(((((pFrame).wrapping_offset((header_offset) as isize)).wrapping_offset((nPayload) as isize)) as *mut core::ffi::c_void), ((eht_cap_ie) as *const core::ffi::c_void), ((eht_cap_ie_len) as u32));
        __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
        { let __old = nPayload; let __nv = __old.wrapping_add(((eht_cap_ie_len) as u32)); nPayload = __nv; __nv };
    }
    if (mlo_ie_len) != 0 {
        qdf_status = lim_fill_complete_mlo_ie(pe_session, mlo_ie_len, ((pFrame).wrapping_offset((header_offset) as isize)).wrapping_offset((nPayload) as isize));
        if (((0 as u32)) != (qdf_status)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"assemble ml ie error\0".as_ptr()) as *const u8));
            mlo_ie_len = (0 as u16);
        }
        { let __old = nPayload; let __nv = __old.wrapping_add(((mlo_ie_len) as u32)); nPayload = __nv; __nv };
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"[TDLS] vdev:%d action: %d (%s) -AP-> OTA peer=%pM\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32), (1 as i32), lim_trace_tdls_action_string((((1 as i32)) as u8)), (((&raw mut (peer_mac).bytes)) as *mut u8));
    ((*(mac)).lim).tdls_frm_session_id = (((*(pe_session)).smeSessionId) as u32);
    vdev_id = lim_get_assoc_link_vdev_id(pe_session);
    lim_diag_mgmt_tx_event_report(mac, ((((pFrame) as *mut sSirMacMgmtHdr)) as *mut core::ffi::c_void), pe_session, (0 as u16), (0 as u16));
    qdf_status = wma_tx_frame_with_tx_complete_send(mac, pPacket, ((nBytes) as u16), (((4 as i32)) as u8), pFrame, vdev_id, ((1 as i32)) != 0);
    if (!((((0 as u32)) == (qdf_status)))) {
        ((*(mac)).lim).tdls_frm_session_id = (((255 as i32)) as u32);
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not send TDLS Dis Request frame!\0".as_ptr()) as *const u8), ((b"lim_send_tdls_setup_rsp_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2841
unsafe extern "C" fn lim_send_tdls_link_setup_cnf_frame(mut mac: *mut mac_context, mut peer_mac: qdf_mac_addr, mut dialog: u8, mut peerCapability: u32, mut pe_session: *mut pe_session, mut addIe: *mut u8, mut addIeLen: u16, mut ac: u32) -> u32 {
    let mut setup_cnf: *mut sDot11fTDLSSetupCnf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fTDLSSetupCnf);
    let mut status: u32 = (0 as u32);
    let mut nPayload: u32 = (0 as u32);
    let mut nBytes: u32 = (0 as u32);
    let mut header_offset: u32 = (0 as u32);
    let mut pFrame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pPacket: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut qdf_status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut padLen: u32 = (0 as u32);
    let mut smeSessionId: u8 = (0 as u8);
    let mut mlo_ie_len: u16 = (0 as u16);
    let mut eht_cap_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut eht_cap_ie_len: u8 = (0 as u8);
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe_session is NULL\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_cnf_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    setup_cnf = ((__qdf_mem_malloc((524u64), ((b"lim_send_tdls_link_setup_cnf_frame\0".as_ptr()) as *const u8), (((2871 as i32)) as u32))) as *mut sDot11fTDLSSetupCnf);
    if (!(!(setup_cnf).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocation failed for SetupCnf\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_cnf_frame\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    smeSessionId = (*(pe_session)).smeSessionId;
    ((*(setup_cnf)).Category).category = (((12 as i32)) as u8);
    ((*(setup_cnf)).Action).action = (((2 as i32)) as u8);
    ((*(setup_cnf)).DialogToken).token = dialog;
    populate_dot11f_link_iden(mac, pe_session, (((&raw mut (*(setup_cnf)).LinkIdentifier)) as *mut sDot11fIELinkIdentifier), peer_mac, (0 as u8));
    if (((((1 as i32)) == (((((*(mac)).lim).gLimTDLSWmmMode) as i32)))) && ((((peerCapability) & ((((4 as i32)) as u32)))) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"populate WMM praram in Setup Confirm\0".as_ptr()) as *const u8));
        populate_dot11f_wmm_params(mac, (((&raw mut (*(setup_cnf)).WMMParams)) as *mut sDot11fIEWMMParams), pe_session);
    }
    if (((peerCapability) & ((((2 as i32)) as u32)))) != 0 {
        populate_dot11f_vht_operation(mac, pe_session, (((&raw mut (*(setup_cnf)).VHTOperation)) as *mut sDot11fIEVHTOperation));
        populate_dot11f_ht_info(mac, (((&raw mut (*(setup_cnf)).HTInfo)) as *mut sDot11fIEHTInfo), pe_session);
    } else {
        if (((peerCapability) & ((((1 as i32)) as u32)))) != 0 {
            populate_dot11f_ht_info(mac, (((&raw mut (*(setup_cnf)).HTInfo)) as *mut sDot11fIEHTInfo), pe_session);
        }
    }
    lim_tdls_fill_setup_cnf_he_op(mac, peerCapability, setup_cnf, pe_session);
    if wlan_vdev_mlme_is_mlo_vdev((*(pe_session)).vdev) {
        mlo_ie_len = lim_send_tdls_mgmt_frame_mlo(mac, pe_session);
    }
    if lim_is_session_eht_capable(pe_session) {
        eht_cap_ie = lim_ieee80211_pack_ehtcap_tdls(mac, pe_session, (((&raw mut (eht_cap_ie_len))) as *mut u8));
        if (!(!(eht_cap_ie).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for eht_cap_ie\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_cnf_frame\0".as_ptr()) as *const u8));
            __qdf_mem_free(((setup_cnf) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
    }
    status = dot11f_get_packed_tdls_setup_cnf_size(((mac) as *mut core::ffi::c_void), setup_cnf, (((&raw mut (nPayload))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to calculate the packed size for a Setup Confirm (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_cnf_frame\0".as_ptr()) as *const u8), status);
        nPayload = (((1400u64)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while calculating the packed size for Setup Confirm (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_cnf_frame\0".as_ptr()) as *const u8), status);
        }
    }
    nBytes = ((((((((((((((((nPayload) as u64)).wrapping_add((if (((((((pe_session::__bf_get_limQosEnabled(((pe_session) as *const pe_session))) as i32)) != 0) && (((((((((*(pe_session)).limCurrentBssCaps) as i32)) & ((512 as i32)))) >> (((9 as i32)) as u32))) != 0))) || ((((((pe_session::__bf_get_limWmeEnabled(((pe_session) as *const pe_session))) as i32)) != 0) && (((((((((*(pe_session)).limCurrentBssQosCaps) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) != 0)))) { (26u64) } else { (24u64) })))).wrapping_add((8u64)))).wrapping_add((((1 as i32)) as u64)))).wrapping_add(((addIeLen) as u64)))).wrapping_add(((eht_cap_ie_len) as u64)))).wrapping_add(((mlo_ie_len) as u64)))) as u32);
    if ((((nPayload).wrapping_add((((1 as i32)) as u32)))) < ((((46 as i32)) as u32))) {
        padLen = (((((46 as i32)) as u32)).wrapping_sub(((nPayload).wrapping_add((((1 as i32)) as u32)))));
        if ((padLen) < ((((5 as i32)) as u32))) {
            padLen = (((5 as i32)) as u32);
        }
        { let __old = nBytes; let __nv = __old.wrapping_add(padLen); nBytes = __nv; __nv };
    }
    qdf_status = cds_packet_alloc(((nBytes) as u16), (((((&raw mut (pFrame))) as *mut *mut u8)) as *mut *mut core::ffi::c_void), (((&raw mut (pPacket))) as *mut *mut core::ffi::c_void));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate %d bytes for a TDLS Setup Confirm\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_cnf_frame\0".as_ptr()) as *const u8), nBytes);
        __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
        __qdf_mem_free(((setup_cnf) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((pFrame) as *mut core::ffi::c_void), nBytes);
    header_offset = lim_prepare_tdls_frame_header(mac, pFrame, (((&raw mut (*(setup_cnf)).LinkIdentifier)) as *mut sDot11fIELinkIdentifier), (0 as u8), (0 as u8), (((if ((ac) == ((((1 as i32)) as u32))) { (4 as i32) } else { (1 as i32) })) as u8), pe_session);
    status = dot11f_pack_tdls_setup_cnf(((mac) as *mut core::ffi::c_void), setup_cnf, (pFrame).wrapping_offset((header_offset) as isize), nPayload, (((&raw mut (nPayload))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack a TDLS discovery req (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_cnf_frame\0".as_ptr()) as *const u8), status);
        cds_packet_free(pPacket);
        __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
        __qdf_mem_free(((setup_cnf) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while packing TDLS Discovery Request (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_cnf_frame\0".as_ptr()) as *const u8), status);
        }
    }
    lim_cp_stats_cstats_log_setup_confirm_evt(setup_cnf, pe_session);
    __qdf_mem_free(((setup_cnf) as *mut core::ffi::c_void));
    if ((((addIeLen) as i32)) != ((0 as i32))) {
        qdf_mem_copy(((((pFrame).wrapping_offset((header_offset) as isize)).wrapping_offset((nPayload) as isize)) as *mut core::ffi::c_void), ((addIe) as *const core::ffi::c_void), ((addIeLen) as u32));
        { let __old = nPayload; let __nv = __old.wrapping_add(((addIeLen) as u32)); nPayload = __nv; __nv };
    }
    if (eht_cap_ie_len) != 0 {
        qdf_mem_copy(((((pFrame).wrapping_offset((header_offset) as isize)).wrapping_offset((nPayload) as isize)) as *mut core::ffi::c_void), ((eht_cap_ie) as *const core::ffi::c_void), ((eht_cap_ie_len) as u32));
        __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
        { let __old = nPayload; let __nv = __old.wrapping_add(((eht_cap_ie_len) as u32)); nPayload = __nv; __nv };
    }
    if (mlo_ie_len) != 0 {
        qdf_status = lim_fill_complete_mlo_ie(pe_session, mlo_ie_len, ((pFrame).wrapping_offset((header_offset) as isize)).wrapping_offset((nPayload) as isize));
        if (((0 as u32)) != (qdf_status)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"assemble ml ie error\0".as_ptr()) as *const u8));
            mlo_ie_len = (0 as u16);
        }
        { let __old = nPayload; let __nv = __old.wrapping_add(((mlo_ie_len) as u32)); nPayload = __nv; __nv };
    }
    if ((padLen) != ((0 as u32))) {
        let mut padVendorSpecific: *mut u8 = (((pFrame).wrapping_offset((header_offset) as isize)).wrapping_offset((nPayload) as isize)).wrapping_offset((((addIeLen) as i32)) as isize);
        (*(padVendorSpecific).wrapping_offset(((0 as i32)) as isize)) = (((221 as i32)) as u8);
        (*(padVendorSpecific).wrapping_offset(((1 as i32)) as isize)) = ((((padLen).wrapping_sub((((2 as i32)) as u32)))) as u8);
        (*(padVendorSpecific).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
        (*(padVendorSpecific).wrapping_offset(((3 as i32)) as isize)) = (((160 as i32)) as u8);
        (*(padVendorSpecific).wrapping_offset(((4 as i32)) as isize)) = (((198 as i32)) as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Padding Vendor Specific Ie Len: %d\0".as_ptr()) as *const u8), padLen);
        if ((padLen) > ((((5 as i32)) as u32))) {
            qdf_mem_zero(((((((pFrame).wrapping_offset((header_offset) as isize)).wrapping_offset((nPayload) as isize)).wrapping_offset((((addIeLen) as i32)) as isize)).wrapping_offset(((5 as i32)) as isize)) as *mut core::ffi::c_void), ((padLen).wrapping_sub((((5 as i32)) as u32))));
        }
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"[TDLS] action: %d (%s) -AP-> OTA peer=%pM\0".as_ptr()) as *const u8), (2 as i32), lim_trace_tdls_action_string((((2 as i32)) as u8)), (((&raw mut (peer_mac).bytes)) as *mut u8));
    ((*(mac)).lim).tdls_frm_session_id = (((*(pe_session)).smeSessionId) as u32);
    vdev_id = lim_get_assoc_link_vdev_id(pe_session);
    lim_diag_mgmt_tx_event_report(mac, ((((pFrame) as *mut sSirMacMgmtHdr)) as *mut core::ffi::c_void), pe_session, (0 as u16), (0 as u16));
    qdf_status = wma_tx_frame_with_tx_complete_send(mac, pPacket, ((nBytes) as u16), (((4 as i32)) as u8), pFrame, vdev_id, ((1 as i32)) != 0);
    if (!((((0 as u32)) == (qdf_status)))) {
        ((*(mac)).lim).tdls_frm_session_id = (((255 as i32)) as u32);
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not send TDLS Setup Confirm frame\0".as_ptr()) as *const u8), ((b"lim_send_tdls_link_setup_cnf_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 3110
unsafe extern "C" fn lim_tdls_populate_dot11f_ht_caps(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut add_sta_req: *mut tdls_add_sta_req, mut pDot11f: *mut sDot11fIEHTCaps) -> u32 {
    let mut nCfgValue: u32 = 0 as u32;
    let mut nCfgValue8: u8 = 0 as u8;
    let mut pHTParametersInfo: *mut sSirMacHTParametersInfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacHTParametersInfo);
    let mut uHTCapabilityInfo: __anon_rec_77d2de848c1e = core::mem::zeroed::<__anon_rec_77d2de848c1e>();
    let mut pTxBFCapabilityInfo: *mut sSirMacTxBFCapabilityInfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacTxBFCapabilityInfo);
    let mut pASCapabilityInfo: *mut sSirMacASCapabilityInfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacASCapabilityInfo);
    nCfgValue = ((core::ptr::read_unaligned(((&raw mut ((*(add_sta_req)).ht_cap).hc_cap)) as *const u16)) as u32);
    (uHTCapabilityInfo).nCfgValue16 = ((((nCfgValue) & ((((65535 as i32)) as u32)))) as u16);
    sDot11fIEHTCaps::__bf_set_advCodingCap(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_adv_coding_cap((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_mimoPowerSave(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_mimo_power_save((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_greenField(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_green_field((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_shortGI20MHz(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_short_gi_20_mhz((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_shortGI40MHz(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_short_gi_40_mhz((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_txSTBC(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_tx_stbc((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_rxSTBC(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_rx_stbc((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_delayedBA(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_delayed_ba((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_maximalAMSDUsize(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_maximal_amsdu_size((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_dsssCckMode40MHz(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_dsss_cck_mode_40_mhz((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_psmp(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_psmp((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_stbcControlFrame(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_stbc_control_frame((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_lsigTXOPProtection(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_l_sig_tx_op_protection((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    if (!(!(pe_session).is_null())) {
        sDot11fIEHTCaps::__bf_set_supportedChannelWidthSet(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_supported_channel_width_set((((&raw mut (uHTCapabilityInfo).ht_cap_info)) as *const mlme_ht_capabilities_info)));
    } else {
        sDot11fIEHTCaps::__bf_set_supportedChannelWidthSet(((pDot11f) as *mut sDot11fIEHTCaps), (((*(pe_session)).htSupportedChannelWidthSet) as u16));
    }
    if ((((sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet(((pDot11f) as *const sDot11fIEHTCaps))) as i32)) == ((0 as i32))) {
        sDot11fIEHTCaps::__bf_set_shortGI40MHz(((pDot11f) as *mut sDot11fIEHTCaps), (0 as u16));
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"SupportedChnlWidth: %d, mimoPS: %d, GF: %d, shortGI20:%d, shortGI40: %d, dsssCck: %d\0".as_ptr()) as *const u8), ((sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet(((pDot11f) as *const sDot11fIEHTCaps))) as i32), ((sDot11fIEHTCaps::__bf_get_mimoPowerSave(((pDot11f) as *const sDot11fIEHTCaps))) as i32), ((sDot11fIEHTCaps::__bf_get_greenField(((pDot11f) as *const sDot11fIEHTCaps))) as i32), ((sDot11fIEHTCaps::__bf_get_shortGI20MHz(((pDot11f) as *const sDot11fIEHTCaps))) as i32), ((sDot11fIEHTCaps::__bf_get_shortGI40MHz(((pDot11f) as *const sDot11fIEHTCaps))) as i32), ((sDot11fIEHTCaps::__bf_get_dsssCckMode40MHz(((pDot11f) as *const sDot11fIEHTCaps))) as i32));
    nCfgValue = ((core::ptr::read_unaligned(((&raw mut ((*(add_sta_req)).ht_cap).ampdu_param)) as *const u8)) as u32);
    nCfgValue8 = ((nCfgValue) as u8);
    pHTParametersInfo = (((((&raw mut (nCfgValue8))) as *mut u8)) as *mut sSirMacHTParametersInfo);
    sDot11fIEHTCaps::__bf_set_maxRxAMPDUFactor(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacHTParametersInfo::__bf_get_maxRxAMPDUFactor(((pHTParametersInfo) as *const sSirMacHTParametersInfo)));
    sDot11fIEHTCaps::__bf_set_mpduDensity(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacHTParametersInfo::__bf_get_mpduDensity(((pHTParametersInfo) as *const sSirMacHTParametersInfo)));
    sDot11fIEHTCaps::__bf_set_reserved1(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacHTParametersInfo::__bf_get_reserved(((pHTParametersInfo) as *const sSirMacHTParametersInfo)));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"AMPDU Param: %x\0".as_ptr()) as *const u8), nCfgValue);
    qdf_mem_copy((((((&raw mut (*(pDot11f)).supportedMCSSet)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(add_sta_req)).ht_cap).mcsset)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    nCfgValue = ((core::ptr::read_unaligned(((&raw mut ((*(add_sta_req)).ht_cap).extcap)) as *const u16)) as u32);
    (uHTCapabilityInfo).nCfgValue16 = ((((nCfgValue) & ((((65535 as i32)) as u32)))) as u16);
    sDot11fIEHTCaps::__bf_set_pco(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacExtendedHTCapabilityInfo::__bf_get_pco((((&raw mut (uHTCapabilityInfo).extHtCapInfo)) as *const sSirMacExtendedHTCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_transitionTime(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacExtendedHTCapabilityInfo::__bf_get_transitionTime((((&raw mut (uHTCapabilityInfo).extHtCapInfo)) as *const sSirMacExtendedHTCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_mcsFeedback(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacExtendedHTCapabilityInfo::__bf_get_mcsFeedback((((&raw mut (uHTCapabilityInfo).extHtCapInfo)) as *const sSirMacExtendedHTCapabilityInfo)));
    nCfgValue = core::ptr::read_unaligned(((&raw mut ((*(add_sta_req)).ht_cap).txbf_cap)) as *const u32);
    pTxBFCapabilityInfo = (((((&raw mut (nCfgValue))) as *mut u32)) as *mut sSirMacTxBFCapabilityInfo);
    sDot11fIEHTCaps::__bf_set_txBF(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_txBF(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_rxStaggeredSounding(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_rxStaggeredSounding(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_txStaggeredSounding(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_txStaggeredSounding(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_rxZLF(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_rxZLF(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_txZLF(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_txZLF(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_implicitTxBF(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_implicitTxBF(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_calibration(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_calibration(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitCSITxBF(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_explicitCSITxBF(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitUncompressedSteeringMatrix(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_explicitUncompressedSteeringMatrix(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitBFCSIFeedback(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_explicitBFCSIFeedback(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitUncompressedSteeringMatrixFeedback(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_explicitUncompressedSteeringMatrixFeedback(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitCompressedSteeringMatrixFeedback(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_explicitCompressedSteeringMatrixFeedback(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_csiNumBFAntennae(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_csiNumBFAntennae(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_uncompressedSteeringMatrixBFAntennae(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_uncompressedSteeringMatrixBFAntennae(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_compressedSteeringMatrixBFAntennae(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_compressedSteeringMatrixBFAntennae(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    nCfgValue = ((core::ptr::read_unaligned(((&raw mut ((*(add_sta_req)).ht_cap).antenna)) as *const u8)) as u32);
    nCfgValue8 = ((nCfgValue) as u8);
    pASCapabilityInfo = (((((&raw mut (nCfgValue8))) as *mut u8)) as *mut sSirMacASCapabilityInfo);
    sDot11fIEHTCaps::__bf_set_antennaSelection(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_antennaSelection(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitCSIFeedbackTx(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_explicitCSIFeedbackTx(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_antennaIndicesFeedbackTx(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_antennaIndicesFeedbackTx(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitCSIFeedback(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_explicitCSIFeedback(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_antennaIndicesFeedback(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_antennaIndicesFeedback(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_rxAS(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_rxAS(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_txSoundingPPDUs(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_txSoundingPPDUs(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    (*(pDot11f)).present = (*(add_sta_req)).htcap_present;
    return (0 as u32);
}

// source line 3245
unsafe extern "C" fn lim_tdls_populate_dot11f_vht_caps(mut mac: *mut mac_context, mut add_sta_req: *mut tdls_add_sta_req, mut pDot11f: *mut sDot11fIEVHTCaps) -> u32 {
    let mut nCfgValue: u32 = (0 as u32);
    let mut uVHTCapabilityInfo: __anon_rec_2b8f1f7c3abe = core::mem::zeroed::<__anon_rec_2b8f1f7c3abe>();
    let mut uVHTSupDataRateInfo: __anon_rec_dfea19e1427e = core::mem::zeroed::<__anon_rec_dfea19e1427e>();
    (*(pDot11f)).present = (*(add_sta_req)).vhtcap_present;
    nCfgValue = ((*(add_sta_req)).vht_cap).vht_capinfo;
    (uVHTCapabilityInfo).nCfgValue32 = nCfgValue;
    sDot11fIEVHTCaps::__bf_set_maxMPDULen(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_maxMPDULen((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_supportedChannelWidthSet(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_supportedChannelWidthSet((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_ldpcCodingCap(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_ldpcCodingCap((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_shortGI80MHz(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_shortGI80MHz((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_shortGI160and80plus80MHz(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_shortGI160and80plus80MHz((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_txSTBC(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_txSTBC((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_rxSTBC(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_rxSTBC((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_suBeamFormerCap(((pDot11f) as *mut sDot11fIEVHTCaps), (0 as u32));
    sDot11fIEVHTCaps::__bf_set_suBeamformeeCap(((pDot11f) as *mut sDot11fIEVHTCaps), (0 as u32));
    sDot11fIEVHTCaps::__bf_set_csnofBeamformerAntSup(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_csnofBeamformerAntSup((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_numSoundingDim(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_numSoundingDim((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_muBeamformerCap(((pDot11f) as *mut sDot11fIEVHTCaps), (0 as u32));
    sDot11fIEVHTCaps::__bf_set_muBeamformeeCap(((pDot11f) as *mut sDot11fIEVHTCaps), (0 as u32));
    sDot11fIEVHTCaps::__bf_set_vhtTXOPPS(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_vhtTXOPPS((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_htcVHTCap(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_htcVHTCap((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_maxAMPDULenExp(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_maxAMPDULenExp((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_vhtLinkAdaptCap(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_vhtLinkAdaptCap((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_rxAntPattern(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_rxAntPattern((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_txAntPattern(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_txAntPattern((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    sDot11fIEVHTCaps::__bf_set_extended_nss_bw_supp(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTCapabilityInfo::__bf_get_extended_nss_bw_supp((((&raw mut (uVHTCapabilityInfo).vhtCapInfo)) as *const sSirMacVHTCapabilityInfo)));
    (*(pDot11f)).rxMCSMap = (((*(add_sta_req)).vht_cap).supp_mcs).rx_mcs_map;
    nCfgValue = (((((*(add_sta_req)).vht_cap).supp_mcs).rx_highest) as u32);
    (uVHTSupDataRateInfo).nCfgValue16 = ((((nCfgValue) & ((((65535 as i32)) as u32)))) as u16);
    sDot11fIEVHTCaps::__bf_set_rxHighSupDataRate(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTRxSupDataRateInfo::__bf_get_rxSupDataRate((((&raw mut (uVHTSupDataRateInfo).vhtRxsupDataRateInfo)) as *const sSirMacVHTRxSupDataRateInfo)));
    sDot11fIEVHTCaps::__bf_set_max_nsts_total(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTRxSupDataRateInfo::__bf_get_max_nsts_total((((&raw mut (uVHTSupDataRateInfo).vhtRxsupDataRateInfo)) as *const sSirMacVHTRxSupDataRateInfo)));
    (*(pDot11f)).txMCSMap = (((*(add_sta_req)).vht_cap).supp_mcs).tx_mcs_map;
    nCfgValue = (((((*(add_sta_req)).vht_cap).supp_mcs).tx_highest) as u32);
    (uVHTSupDataRateInfo).nCfgValue16 = ((((nCfgValue) & ((((65535 as i32)) as u32)))) as u16);
    sDot11fIEVHTCaps::__bf_set_txSupDataRate(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTTxSupDataRateInfo::__bf_get_txSupDataRate((((&raw mut (uVHTSupDataRateInfo).vhtTxSupDataRateInfo)) as *const sSirMacVHTTxSupDataRateInfo)));
    sDot11fIEVHTCaps::__bf_set_vht_extended_nss_bw_cap(((pDot11f) as *mut sDot11fIEVHTCaps), sSirMacVHTTxSupDataRateInfo::__bf_get_vht_extended_nss_bw_cap((((&raw mut (uVHTSupDataRateInfo).vhtTxSupDataRateInfo)) as *const sSirMacVHTTxSupDataRateInfo)));
    lim_log_vht_cap(mac, pDot11f);
    return (0 as u32);
}

// source line 3317
unsafe extern "C" fn lim_tdls_populate_eht_mcs(mut mac_ctx: *mut mac_context, mut stads: *mut sDphHashNode, mut session_entry: *mut pe_session) {
    lim_populate_eht_mcs_set(mac_ctx, (((&raw mut (*(stads)).supportedRates)) as *mut supported_rates), (((&raw mut (*(stads)).eht_config)) as *mut sDot11fIEeht_cap), session_entry, (*(session_entry)).ch_width);
}

// source line 3351
unsafe extern "C" fn lim_tdls_populate_matching_rate_set(mut mac_ctx: *mut mac_context, mut stads: *mut sDphHashNode, mut supp_rate_set: *mut u8, mut supp_rates_len: u8, mut supp_mcs_set: *mut u8, mut session_entry: *mut pe_session, mut vht_caps: *mut sDot11fIEVHTCaps) -> u32 {
    let mut temp_rate_set: sSirMacRateSet = core::mem::zeroed::<sSirMacRateSet>();
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut is_a_rate: u32 = 0 as u32;
    let mut phymode: u32 = 0 as u32;
    let mut mcsSet: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut rates: *mut supported_rates = (core::ptr::null_mut::<core::ffi::c_void>() as *mut supported_rates);
    let mut a_rateindex: u8 = (0 as u8);
    let mut b_rateindex: u8 = (0 as u8);
    let mut nss: u8 = 0 as u8;
    let mut val_len: u64 = 0 as u64;
    is_a_rate = (0 as u32);
    lim_get_phy_mode(mac_ctx, (((&raw mut (phymode))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session));
    if ((((supp_rates_len) as i32)) > ((12 as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Supported rates length: %d more than the Max limit, reset to Max\0".as_ptr()) as *const u8), ((b"lim_tdls_populate_matching_rate_set\0".as_ptr()) as *const u8), ((supp_rates_len) as i32));
        supp_rates_len = (((12 as i32)) as u8);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((supp_rates_len) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (temp_rate_set).rate)) as *mut u8)).wrapping_offset((i) as isize)) = (*(supp_rate_set).wrapping_offset((i) as isize));
        }
    }
    core::ptr::write_unaligned(((&raw mut (temp_rate_set).numRates)) as *mut u8, supp_rates_len);
    rates = (((&raw mut (*(stads)).supportedRates)) as *mut supported_rates);
    qdf_mem_zero(((rates) as *mut core::ffi::c_void), (((76u64)) as u32));
    {
        j = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (((core::ptr::read_unaligned(((&raw mut (temp_rate_set).numRates)) as *const u8)) as u32)))) { break '__kf_loop_2; }
            if ((((((b_rateindex) as i32)) > ((4 as i32)))) || (((((a_rateindex) as i32)) > ((8 as i32))))) {
                qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid number of rates (11b->%d, 11a->%d)\0".as_ptr()) as *const u8), ((b"lim_tdls_populate_matching_rate_set\0".as_ptr()) as *const u8), ((b_rateindex) as i32), ((a_rateindex) as i32));
                return (((16 as i32)) as u32);
            }
            if (((((((((((((((((((((*((((&raw mut (temp_rate_set).rate)) as *mut u8)).wrapping_offset((j) as isize))) as i32)) & ((127 as i32)))) == ((12 as i32)))) || ((((((((*((((&raw mut (temp_rate_set).rate)) as *mut u8)).wrapping_offset((j) as isize))) as i32)) & ((127 as i32)))) == ((18 as i32)))))) || ((((((((*((((&raw mut (temp_rate_set).rate)) as *mut u8)).wrapping_offset((j) as isize))) as i32)) & ((127 as i32)))) == ((24 as i32)))))) || ((((((((*((((&raw mut (temp_rate_set).rate)) as *mut u8)).wrapping_offset((j) as isize))) as i32)) & ((127 as i32)))) == ((36 as i32)))))) || ((((((((*((((&raw mut (temp_rate_set).rate)) as *mut u8)).wrapping_offset((j) as isize))) as i32)) & ((127 as i32)))) == ((48 as i32)))))) || ((((((((*((((&raw mut (temp_rate_set).rate)) as *mut u8)).wrapping_offset((j) as isize))) as i32)) & ((127 as i32)))) == ((72 as i32)))))) || ((((((((*((((&raw mut (temp_rate_set).rate)) as *mut u8)).wrapping_offset((j) as isize))) as i32)) & ((127 as i32)))) == ((96 as i32)))))) || ((((((((*((((&raw mut (temp_rate_set).rate)) as *mut u8)).wrapping_offset((j) as isize))) as i32)) & ((127 as i32)))) == ((108 as i32))))) {
                is_a_rate = (((1 as i32)) as u32);
                if ((((a_rateindex) as i32)) < ((8 as i32))) {
                    (*((((&raw mut (*(rates)).llaRates)) as *mut u16)).wrapping_offset(({ let __old = a_rateindex; let __nv = (__old).wrapping_add(1); a_rateindex = __nv; __old }) as isize)) = (((*((((&raw mut (temp_rate_set).rate)) as *mut u8)).wrapping_offset((j) as isize))) as u16);
                }
            } else {
                if ((((b_rateindex) as i32)) < ((4 as i32))) {
                    (*((((&raw mut (*(rates)).llbRates)) as *mut u16)).wrapping_offset(({ let __old = b_rateindex; let __nv = (__old).wrapping_add(1); b_rateindex = __nv; __old }) as isize)) = (((*((((&raw mut (temp_rate_set).rate)) as *mut u8)).wrapping_offset((j) as isize))) as u16);
                }
            }
        }
    }
    if wlan_reg_is_5ghz_ch_freq((*(session_entry)).curr_op_freq) {
        nss = ((*(mac_ctx)).vdev_type_nss_5g).tdls;
    } else {
        nss = ((*(mac_ctx)).vdev_type_nss_2g).tdls;
    }
    nss = (((if ((((nss) as i32)) < ((((*(mac_ctx)).user_configured_nss) as i32))) { ((nss) as i32) } else { (((*(mac_ctx)).user_configured_nss) as i32) })) as u8);
    if (lim_sta_context::__bf_get_htCapability((((&raw mut (*(stads)).mlmStaContext)) as *const lim_sta_context))) != 0 {
        val_len = (((16 as i32)) as u64);
        if ((wlan_mlme_get_cfg_str((((&raw mut (mcsSet))) as *mut u8), (((&raw mut ((*((*(mac_ctx)).mlme_cfg)).rates).supported_mcs_set)) as *mut mlme_cfg_str), (((&raw mut (val_len))) as *mut u64))) != ((0 as u32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not retrieve supportedMCSSet\0".as_ptr()) as *const u8), ((b"lim_tdls_populate_matching_rate_set\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (((1 as i32)) == (((nss) as i32))) {
            (*((((&raw mut (mcsSet))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        }
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < (val_len))) { break '__kf_loop_3; }
                (*((((&raw mut ((*(stads)).supportedRates).supportedMCSSet)) as *mut u8)).wrapping_offset((i) as isize)) = (((((((*((((&raw mut (mcsSet))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) & ((((*(supp_mcs_set).wrapping_offset((i) as isize))) as i32)))) as u8);
            }
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"MCS Rate Set Bitmap from CFG and DPH\0".as_ptr()) as *const u8));
        {
            i = (0 as u32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((16 as i32)) as u32)))) { break '__kf_loop_4; }
                __qdf_trace_noop((((53 as i32)) as u32), ((b"%x %x\0".as_ptr()) as *const u8), (((*((((&raw mut (mcsSet))) as *mut u8)).wrapping_offset((i) as isize))) as i32), (((*((((&raw mut ((*(stads)).supportedRates).supportedMCSSet)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
            }
        }
    }
    lim_populate_vht_mcs_set(mac_ctx, (((&raw mut (*(stads)).supportedRates)) as *mut supported_rates), vht_caps, session_entry, nss, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode));
    lim_tdls_populate_eht_mcs(mac_ctx, stads, session_entry);
    lim_tdls_populate_he_matching_rate_set(mac_ctx, stads, nss, session_entry);
    if ((((phymode) == ((((2 as i32)) as u32)))) && ((is_a_rate) != 0)) {
        sDphHashNode::__bf_set_erpEnabled(((stads) as *mut sDphHashNode), (((1 as i32)) as u8));
    }
    return (0 as u32);
}

// source line 3464
unsafe extern "C" fn lim_tdls_fill_session_vht_width(mut pe_session: *mut pe_session, mut sta: *mut sDphHashNode) {
    if ((*(pe_session)).ch_width) != 0 {
        (*(sta)).vhtSupportedChannelWidthSet = (((((*(pe_session)).ch_width).wrapping_sub((((1 as i32)) as u32)))) as u8);
    } else {
        (*(sta)).vhtSupportedChannelWidthSet = (((*(pe_session)).ch_width) as u8);
    }
}

// source line 3476
#[inline(always)]
unsafe extern "C" fn lim_reg_bw_to_ht_ch_width(mut reg_max_bw: u16) -> u32 {
    return (((if ((((reg_max_bw) as i32)) > ((20 as i32))) { (1 as i32) } else { (0 as i32) })) as u32);
}

// source line 3483
unsafe extern "C" fn lim_tdls_populate_dot11f_eht_caps(mut pe_session: *mut pe_session, mut sta: *mut sDphHashNode, mut add_sta_req: *mut tdls_add_sta_req) {
    if ((*(add_sta_req)).ehtcap_present) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"copy eht config from pe_session\0".as_ptr()) as *const u8));
        qdf_mem_copy((((((&raw mut (*(sta)).eht_config)) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).eht_config)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(sta)).eht_op)) as *mut sDot11fIEeht_op)) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).eht_op)) as *mut sDot11fIEeht_op)) as *const core::ffi::c_void), (((12u64)) as u32));
    }
}

// source line 3507
unsafe extern "C" fn lim_tdls_update_hash_node_info(mut mac: *mut mac_context, mut sta: *mut sDphHashNode, mut add_sta_req: *mut tdls_add_sta_req, mut pe_session: *mut pe_session) {
    let mut htCap: sDot11fIEHTCaps = { let mut __init: sDot11fIEHTCaps = core::mem::zeroed();
__init.present = (0 as u8);
__init };
    let mut htCaps: *mut sDot11fIEHTCaps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEHTCaps);
    let mut pVhtCaps: *mut sDot11fIEVHTCaps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEVHTCaps);
    let mut pVhtCaps_txbf: *mut sDot11fIEVHTCaps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEVHTCaps);
    let mut vhtCap: sDot11fIEVHTCaps = core::mem::zeroed::<sDot11fIEVHTCaps>();
    let mut cbMode: u8 = 0 as u8;
    let mut selfDot11Mode: u8 = 0 as u8;
    let mut wide_band_peer: bool = ((0 as i32)) != 0;
    let mut reg_max_bw: u16 = (0 as u16);
    let mut reg_ch_width: u16 = (0 as u16);
    if (((*(add_sta_req)).tdls_oper) == ((((1 as i32)) as u32))) {
        populate_dot11f_ht_caps(mac, pe_session, (((&raw mut (htCap))) as *mut sDot11fIEHTCaps));
    } else {
        if (((*(add_sta_req)).tdls_oper) == ((((2 as i32)) as u32))) {
            lim_tdls_populate_dot11f_ht_caps(mac, (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session), add_sta_req, (((&raw mut (htCap))) as *mut sDot11fIEHTCaps));
            sDphHashNode::__bf_set_rmfEnabled(((sta) as *mut sDphHashNode), (((*(add_sta_req)).is_pmf) as u8));
        }
    }
    lim_tdls_populate_dot11f_eht_caps(pe_session, sta, add_sta_req);
    reg_max_bw = wlan_reg_get_max_chwidth((*(mac)).pdev, (*(pe_session)).curr_op_freq);
    wide_band_peer = (((((lim_is_wide_band_set((((&raw mut (*(add_sta_req)).extn_capability)) as *mut u8))) as i32)) != 0) && ((((wlan_cfg80211_tdls_is_fw_wideband_capable((*(pe_session)).vdev)) as i32)) != 0));
    selfDot11Mode = ((((*((*(mac)).mlme_cfg)).dot11_mode).dot11_mode) as u8);
    htCaps = (((&raw mut (htCap))) as *mut sDot11fIEHTCaps);
    if ((((((*(htCaps)).present) as i32)) != 0) && (((if ((((((((((((((((((((selfDot11Mode) as i32)) == ((5 as i32)))) || (((((selfDot11Mode) as i32)) == ((7 as i32)))))) || (((((selfDot11Mode) as i32)) == ((8 as i32)))))) || (((((selfDot11Mode) as i32)) == ((9 as i32)))))) || (((((selfDot11Mode) as i32)) == ((10 as i32)))))) || (((((selfDot11Mode) as i32)) == ((11 as i32)))))) || (((((selfDot11Mode) as i32)) == ((12 as i32)))))) || (((((selfDot11Mode) as i32)) == ((13 as i32)))))) || (((((selfDot11Mode) as i32)) == ((0 as i32))))) { (1 as i32) } else { (0 as i32) })) != 0)) {
        lim_sta_context::__bf_set_htCapability((((&raw mut (*(sta)).mlmStaContext)) as *mut lim_sta_context), (((1 as i32)) as u8));
        sDphHashNode::__bf_set_htGreenfield(((sta) as *mut sDphHashNode), ((sDot11fIEHTCaps::__bf_get_greenField(((htCaps) as *const sDot11fIEHTCaps))) as u8));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"peer htSupportedChannelWidthSet: 0x%x pe session htSupportedChannelWidthSet: 0x%x\0".as_ptr()) as *const u8), ((sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet(((htCaps) as *const sDot11fIEHTCaps))) as i32), (((*(pe_session)).htSupportedChannelWidthSet) as i32));
        if (((((!(wide_band_peer))) || ((((wlan_reg_is_dfs_for_freq((*(mac)).pdev, (*(pe_session)).curr_op_freq)) as i32)) != 0))) || ((((wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq)) as i32)) != 0)) {
            sDphHashNode::__bf_set_htSupportedChannelWidthSet(((sta) as *mut sDphHashNode), (((if ((((sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet(((htCaps) as *const sDot11fIEHTCaps))) as i32)) < ((((*(pe_session)).htSupportedChannelWidthSet) as i32))) { ((sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet(((htCaps) as *const sDot11fIEHTCaps))) as i32) } else { (((*(pe_session)).htSupportedChannelWidthSet) as i32) })) as u8));
        } else {
            reg_ch_width = ((lim_reg_bw_to_ht_ch_width(reg_max_bw)) as u16);
            __qdf_trace_noop((((53 as i32)) as u32), ((b"regulatory max bw %d MHz ch_width 0x%x\0".as_ptr()) as *const u8), ((reg_max_bw) as i32), ((reg_ch_width) as i32));
            sDphHashNode::__bf_set_htSupportedChannelWidthSet(((sta) as *mut sDphHashNode), (((if ((((sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet(((htCaps) as *const sDot11fIEHTCaps))) as i32)) < (((reg_ch_width) as i32))) { ((sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet(((htCaps) as *const sDot11fIEHTCaps))) as i32) } else { ((reg_ch_width) as i32) })) as u8));
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"sta->htSupportedChannelWidthSet: 0x%x\0".as_ptr()) as *const u8), ((sDphHashNode::__bf_get_htSupportedChannelWidthSet(((sta) as *const sDphHashNode))) as i32));
        (*(sta)).ch_width = ((sDphHashNode::__bf_get_htSupportedChannelWidthSet(((sta) as *const sDphHashNode))) as u32);
        (*(sta)).htMIMOPSState = ((sDot11fIEHTCaps::__bf_get_mimoPowerSave(((htCaps) as *const sDot11fIEHTCaps))) as u32);
        (*(sta)).htMaxAmsduLength = ((sDot11fIEHTCaps::__bf_get_maximalAMSDUsize(((htCaps) as *const sDot11fIEHTCaps))) as u8);
        sDphHashNode::__bf_set_htAMpduDensity(((sta) as *mut sDphHashNode), sDot11fIEHTCaps::__bf_get_mpduDensity(((htCaps) as *const sDot11fIEHTCaps)));
        sDphHashNode::__bf_set_htDsssCckRate40MHzSupport(((sta) as *mut sDphHashNode), ((sDot11fIEHTCaps::__bf_get_dsssCckMode40MHz(((htCaps) as *const sDot11fIEHTCaps))) as u8));
        sDphHashNode::__bf_set_htShortGI20Mhz(((sta) as *mut sDphHashNode), ((sDot11fIEHTCaps::__bf_get_shortGI20MHz(((htCaps) as *const sDot11fIEHTCaps))) as u8));
        sDphHashNode::__bf_set_htShortGI40Mhz(((sta) as *mut sDphHashNode), ((sDot11fIEHTCaps::__bf_get_shortGI40MHz(((htCaps) as *const sDot11fIEHTCaps))) as u8));
        sDphHashNode::__bf_set_htMaxRxAMpduFactor(((sta) as *mut sDphHashNode), sDot11fIEHTCaps::__bf_get_maxRxAMPDUFactor(((htCaps) as *const sDot11fIEHTCaps)));
        lim_fill_rx_highest_supported_rate(mac, (((&raw mut ((*(sta)).supportedRates).rxHighestDataRate)) as *mut u16), (((&raw mut (*(htCaps)).supportedMCSSet)) as *mut u8));
        (*(sta)).ht_caps = core::ptr::read_unaligned(((&raw mut ((*(add_sta_req)).ht_cap).hc_cap)) as *const u16);
    } else {
        lim_sta_context::__bf_set_htCapability((((&raw mut (*(sta)).mlmStaContext)) as *mut lim_sta_context), (0 as u8));
    }
    lim_tdls_populate_dot11f_vht_caps(mac, add_sta_req, (((&raw mut (vhtCap))) as *mut sDot11fIEVHTCaps));
    pVhtCaps = (((&raw mut (vhtCap))) as *mut sDot11fIEVHTCaps);
    if ((((((*(pVhtCaps)).present) as i32)) != 0) && (((if ((((((((((((((((selfDot11Mode) as i32)) == ((8 as i32)))) || (((((selfDot11Mode) as i32)) == ((9 as i32)))))) || (((((selfDot11Mode) as i32)) == ((10 as i32)))))) || (((((selfDot11Mode) as i32)) == ((11 as i32)))))) || (((((selfDot11Mode) as i32)) == ((12 as i32)))))) || (((((selfDot11Mode) as i32)) == ((13 as i32)))))) || (((((selfDot11Mode) as i32)) == ((0 as i32))))) { (1 as i32) } else { (0 as i32) })) != 0)) {
        lim_sta_context::__bf_set_vhtCapability((((&raw mut (*(sta)).mlmStaContext)) as *mut lim_sta_context), (((1 as i32)) as u8));
        if (((!(wide_band_peer))) || ((((wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq)) as i32)) != 0)) {
            lim_tdls_fill_session_vht_width(pe_session, sta);
        } else {
            if ((((sDot11fIEVHTCaps::__bf_get_supportedChannelWidthSet(((pVhtCaps) as *const sDot11fIEVHTCaps))) as i32)) >= ((0 as i32))) {
                (*(sta)).vhtSupportedChannelWidthSet = (((1 as i32)) as u8);
            }
            if wlan_reg_is_dfs_for_freq((*(mac)).pdev, (*(pe_session)).curr_op_freq) {
                lim_tdls_fill_session_vht_width(pe_session, sta);
            }
        }
        if (sDphHashNode::__bf_get_htSupportedChannelWidthSet(((sta) as *const sDphHashNode))) != 0 {
            if (((((*(sta)).vhtSupportedChannelWidthSet) as i32)) > ((1 as i32))) {
                (*(sta)).ch_width = (((3 as i32)) as u32);
            } else {
                (*(sta)).ch_width = (((((((*(sta)).vhtSupportedChannelWidthSet) as i32)).wrapping_add((1 as i32)))) as u32);
            }
        } else {
            (*(sta)).ch_width = (0 as u32);
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vhtSupportedChannelWidthSet: %hu htSupportedChannelWidthSet: %hu sta_ch_width %d\0".as_ptr()) as *const u8), (((*(sta)).vhtSupportedChannelWidthSet) as i32), ((sDphHashNode::__bf_get_htSupportedChannelWidthSet(((sta) as *const sDphHashNode))) as i32), (*(sta)).ch_width);
        (*(sta)).vhtLdpcCapable = ((sDot11fIEVHTCaps::__bf_get_ldpcCodingCap(((pVhtCaps) as *const sDot11fIEVHTCaps))) as u8);
        (*(sta)).vhtBeamFormerCapable = (0 as u8);
        pVhtCaps_txbf = (((((&raw mut (*(add_sta_req)).vht_cap)) as *mut vhtcap)) as *mut sDot11fIEVHTCaps);
        sDot11fIEVHTCaps::__bf_set_suBeamformeeCap(((pVhtCaps_txbf) as *mut sDot11fIEVHTCaps), (0 as u32));
        sDot11fIEVHTCaps::__bf_set_suBeamFormerCap(((pVhtCaps_txbf) as *mut sDot11fIEVHTCaps), (0 as u32));
        sDot11fIEVHTCaps::__bf_set_muBeamformerCap(((pVhtCaps_txbf) as *mut sDot11fIEVHTCaps), (0 as u32));
        sDot11fIEVHTCaps::__bf_set_muBeamformeeCap(((pVhtCaps_txbf) as *mut sDot11fIEVHTCaps), (0 as u32));
        (*(sta)).vht_caps = ((*(add_sta_req)).vht_cap).vht_capinfo;
    } else {
        lim_sta_context::__bf_set_vhtCapability((((&raw mut (*(sta)).mlmStaContext)) as *mut lim_sta_context), (0 as u8));
        (*(sta)).vhtSupportedChannelWidthSet = (0 as u8);
    }
    if ((if ((((((((((((selfDot11Mode) as i32)) == ((10 as i32)))) || (((((selfDot11Mode) as i32)) == ((11 as i32)))))) || (((((selfDot11Mode) as i32)) == ((12 as i32)))))) || (((((selfDot11Mode) as i32)) == ((13 as i32)))))) || (((((selfDot11Mode) as i32)) == ((0 as i32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        lim_tdls_update_node_he_caps(mac, add_sta_req, sta, pe_session, wide_band_peer);
    } else {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Not populating he cap as SelfDot11Mode not HE %d\0".as_ptr()) as *const u8), ((selfDot11Mode) as i32));
    }
    if ((*(pe_session)).htSupportedChannelWidthSet) != 0 {
        cbMode = ((lim_select_cb_mode(sta, pe_session, wlan_reg_freq_to_chan((*(mac)).pdev, (*(pe_session)).curr_op_freq), (*(sta)).vhtSupportedChannelWidthSet)) as u8);
        if (lim_sta_context::__bf_get_vhtCapability((((&raw mut (*(sta)).mlmStaContext)) as *const lim_sta_context))) != 0 {
            sDphHashNode::__bf_set_htSecondaryChannelOffset(((sta) as *mut sDphHashNode), ((lim_get_htcb_state(((cbMode) as u32))) as u8));
        } else {
            sDphHashNode::__bf_set_htSecondaryChannelOffset(((sta) as *mut sDphHashNode), cbMode);
        }
    }
    sDphHashNode::__bf_set_qosMode(((sta) as *mut sDphHashNode), ((((((((((*(add_sta_req)).capability) as i32)) & ((9 as i32)))) != 0) || (((((*(add_sta_req)).htcap_present) as i32)) != 0))) as u8));
    sDphHashNode::__bf_set_wmeEnabled(((sta) as *mut sDphHashNode), (((1 as i32)) as u8));
    sDphHashNode::__bf_set_lleEnabled(((sta) as *mut sDphHashNode), (0 as u8));
    core::ptr::write_unaligned(((&raw mut (((*(sta)).qos).capability).qosInfo)) as *mut sSirMacQosInfoStation, (*((((((&raw mut (*(add_sta_req)).uapsd_queues)) as *mut u8)) as *mut sSirMacQosInfoStation))));
    lim_tdls_populate_matching_rate_set(mac, sta, (((&raw mut (*(add_sta_req)).supported_rates)) as *mut u8), (*(add_sta_req)).supported_rates_length, (((&raw mut ((*(add_sta_req)).ht_cap).mcsset)) as *mut u8), pe_session, pVhtCaps);
    lim_tdls_check_and_force_he_ldpc_cap(pe_session, sta);
    ((*(sta)).mlmStaContext).capabilityInfo = (*((((((&raw mut (*(add_sta_req)).capability)) as *mut u16)) as *mut sSirMacCapabilityInfo)));
    return;
}

// source line 3711
unsafe extern "C" fn lim_tdls_setup_add_sta(mut mac: *mut mac_context, mut pAddStaReq: *mut tdls_add_sta_req, mut pe_session: *mut pe_session) -> u32 {
    let mut sta: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut status: u32 = (0 as u32);
    let mut aid: u16 = (0 as u16);
    let mut peer_vdev_id: u8 = 0 as u8;
    sta = dph_lookup_hash_entry(mac, (((&raw mut ((*(pAddStaReq)).peermac).bytes)) as *mut u8), (((&raw mut (aid))) as *mut u16), (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table));
    if (((!(!(sta).is_null()))) && ((((*(pAddStaReq)).tdls_oper) == ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d TDLS update peer is given without peer creation\0".as_ptr()) as *const u8), ((b"lim_tdls_setup_add_sta\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32));
        return (((16 as i32)) as u32);
    }
    if ((!(sta).is_null()) && ((((*(pAddStaReq)).tdls_oper) == ((((1 as i32)) as u32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d TDLS entry for peer: %pM already exist, cannot add new entry\0".as_ptr()) as *const u8), ((b"lim_tdls_setup_add_sta\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32), (((&raw mut ((*(pAddStaReq)).peermac).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    peer = wlan_objmgr_get_peer_by_mac((*(mac)).psoc, (((&raw mut ((*(pAddStaReq)).peermac).bytes)) as *mut u8), (((17 as i32)) as u32));
    if !(peer).is_null() {
        peer_vdev_id = wlan_vdev_get_id(wlan_peer_get_vdev(peer));
        wlan_objmgr_peer_release_ref(peer, (((17 as i32)) as u32));
        if (((*(pAddStaReq)).tdls_oper) == ((((1 as i32)) as u32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d peer: %pM already exist on vdev:%d, cannot add new entry\0".as_ptr()) as *const u8), ((b"lim_tdls_setup_add_sta\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32), (((&raw mut ((*(pAddStaReq)).peermac).bytes)) as *mut u8), ((peer_vdev_id) as i32));
            return (((14 as i32)) as u32);
        }
    }
    if ((!(sta).is_null()) && ((((((*(sta)).staType) as i32)) != ((4 as i32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Non TDLS entry for peer: %pM already exist\0".as_ptr()) as *const u8), ((b"lim_tdls_setup_add_sta\0".as_ptr()) as *const u8), (((&raw mut ((*(pAddStaReq)).peermac).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(sta).is_null())) {
        aid = lim_assign_peer_idx(mac, pe_session);
        if (!((aid) != 0)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No more free AID for peer: %pM\0".as_ptr()) as *const u8), ((b"lim_tdls_setup_add_sta\0".as_ptr()) as *const u8), (((&raw mut ((*(pAddStaReq)).peermac).bytes)) as *mut u8));
            return (((16 as i32)) as u32);
        }
        {
            if ((((aid) as u64)) < ((32 as u64))) {
                { let __lp = ((((((&raw mut (*(pe_session)).peerAIDBitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((aid) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            } else {
                if ((((aid) as u64)) < ((64 as u64))) {
                    { let __lp = ((((((&raw mut (*(pe_session)).peerAIDBitmap)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((((aid) as u64)).wrapping_sub((32 as u64)))) as u32))) as u32))); *__lp = __nv; __nv };
                }
            }
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Aid: %d, for peer: %pM\0".as_ptr()) as *const u8), ((aid) as i32), (((&raw mut ((*(pAddStaReq)).peermac).bytes)) as *mut u8));
        sta = dph_get_hash_entry(mac, aid, (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table));
        if !(sta).is_null() {
            lim_del_sta(mac, sta, ((0 as i32)) != 0, pe_session);
            lim_delete_dph_hash_entry(mac, (((&raw mut (*(sta)).staAddr)) as *mut u8), aid, pe_session);
        }
        sta = dph_add_hash_entry(mac, (((&raw mut ((*(pAddStaReq)).peermac).bytes)) as *mut u8), aid, (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table));
        if (!(!(sta).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev::%d add hash entry failed\0".as_ptr()) as *const u8), ((b"lim_tdls_setup_add_sta\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32));
            {
                if ((((aid) as u64)) < ((32 as u64))) {
                    { let __lp = ((((((&raw mut (*(pe_session)).peerAIDBitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((((aid) as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
                } else {
                    if ((((aid) as u64)) < ((64 as u64))) {
                        { let __lp = ((((((&raw mut (*(pe_session)).peerAIDBitmap)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((((((aid) as u64)).wrapping_sub((32 as u64)))) as u32))))) as u32))); *__lp = __nv; __nv };
                    }
                }
            }
            {
                {
                }
            }
            return (((16 as i32)) as u32);
        }
    }
    lim_tdls_update_hash_node_info(mac, sta, pAddStaReq, pe_session);
    (*(sta)).staType = (((4 as i32)) as u8);
    status = lim_add_sta(mac, sta, (((((*(pAddStaReq)).tdls_oper) == ((((2 as i32)) as u32)))) as u8), pe_session);
    if (((0 as u32)) != (status)) {
        {
            if ((((aid) as u64)) < ((32 as u64))) {
                { let __lp = ((((((&raw mut (*(pe_session)).peerAIDBitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((((aid) as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
            } else {
                if ((((aid) as u64)) < ((64 as u64))) {
                    { let __lp = ((((((&raw mut (*(pe_session)).peerAIDBitmap)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((((((aid) as u64)).wrapping_sub((32 as u64)))) as u32))))) as u32))); *__lp = __nv; __nv };
                }
            }
        }
        {
            {
            }
        }
    }
    return status;
}

// source line 3808
unsafe extern "C" fn lim_tdls_del_sta(mut mac: *mut mac_context, mut peerMac: qdf_mac_addr, mut pe_session: *mut pe_session, mut resp_reqd: bool) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut peerIdx: u16 = (0 as u16);
    let mut sta: *mut sDphHashNode = dph_lookup_hash_entry(mac, (((&raw mut (peerMac).bytes)) as *mut u8), (((&raw mut (peerIdx))) as *mut u16), (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table));
    if ((!(sta).is_null()) && ((((((*(sta)).staType) as i32)) == ((4 as i32))))) {
        status = lim_del_sta(mac, sta, resp_reqd, pe_session);
    } else {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"TDLS peer %pM not found\0".as_ptr()) as *const u8), (((&raw mut (peerMac).bytes)) as *mut u8));
    }
    return status;
}

// source line 3829
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_send_sme_tdls_add_sta_rsp(mut mac: *mut mac_context, mut vdev_id: u8, mut peer_mac: *mut u8, mut update: u8, mut sta: *mut sDphHashNode, mut status: u8) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut add_sta_rsp: *mut tdls_add_sta_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_add_sta_rsp);
    let mut ret: u32 = 0 as u32;
    add_sta_rsp = ((__qdf_mem_malloc((32u64), ((b"lim_send_sme_tdls_add_sta_rsp\0".as_ptr()) as *const u8), (((3838 as i32)) as u32))) as *mut tdls_add_sta_rsp);
    if (!(!(add_sta_rsp).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(add_sta_rsp)).session_id = vdev_id;
    (*(add_sta_rsp)).status_code = ((status) as u32);
    if !(peer_mac).is_null() {
        qdf_mem_copy((((((&raw mut ((*(add_sta_rsp)).peermac).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((peer_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    if (update) != 0 {
        (*(add_sta_rsp)).tdls_oper = (((2 as i32)) as u32);
    } else {
        (*(add_sta_rsp)).tdls_oper = (((1 as i32)) as u32);
    }
    (*(add_sta_rsp)).psoc = (*(mac)).psoc;
    (msg).bodyptr = ((add_sta_rsp) as *mut core::ffi::c_void);
    (msg).callback = Some(tgt_tdls_add_peer_rsp);
    ret = scheduler_post_message_debug((((53 as i32)) as u32), (0 as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (3860 as i32), ((b"lim_send_sme_tdls_add_sta_rsp\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post msg fail, %d\0".as_ptr()) as *const u8), ((b"lim_send_sme_tdls_add_sta_rsp\0".as_ptr()) as *const u8), ret);
        __qdf_mem_free(((add_sta_rsp) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 3872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_process_tdls_add_sta_rsp(mut mac: *mut mac_context, mut msg: *mut core::ffi::c_void, mut pe_session: *mut pe_session) -> u32 {
    let mut pAddStaParams: *mut tAddStaParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams);
    let mut status: u8 = 0 as u8;
    let mut sta: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut aid: u16 = 0 as u16;
    '__lbl_add_sta_error: {
        pAddStaParams = ((msg) as *mut tAddStaParams);
        status = (0 as u8);
        sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
        aid = (0 as u16);
        ((*(mac)).lim).gLimProcessDefdMsgs = (((1 as i32)) as u8);
        ((*(mac)).lim).defer_caller = ((b"lim_process_tdls_add_sta_rsp\0".as_ptr()) as *const u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Defer LIM msg %d\0".as_ptr()) as *const u8), (1 as i32));
        lim_post_msg_to_process_deferred_queue(mac);
        sta = dph_lookup_hash_entry(mac, (((&raw mut (*(pAddStaParams)).staMac)) as *mut u8), (((&raw mut (aid))) as *mut u16), (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table));
        if (!(!(sta).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: staMac: %pM\0".as_ptr()) as *const u8), ((b"lim_process_tdls_add_sta_rsp\0".as_ptr()) as *const u8), (((&raw mut (*(pAddStaParams)).staMac)) as *mut u8));
            {
                if (((((*(pAddStaParams)).assocId) as u64)) < ((32 as u64))) {
                    { let __lp = ((((((&raw mut (*(pe_session)).peerAIDBitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << (((((*(pAddStaParams)).assocId) as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
                } else {
                    if (((((*(pAddStaParams)).assocId) as u64)) < ((64 as u64))) {
                        { let __lp = ((((((&raw mut (*(pe_session)).peerAIDBitmap)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << (((((((*(pAddStaParams)).assocId) as u64)).wrapping_sub((32 as u64)))) as u32))))) as u32))); *__lp = __nv; __nv };
                    }
                }
            }
            lim_release_peer_idx(mac, (*(pAddStaParams)).assocId, pe_session);
            status = (((16 as i32)) as u8);
            break '__lbl_add_sta_error;
        }
        if (((*(pAddStaParams)).status) != ((0 as u32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d TDLS add sta failed\0".as_ptr()) as *const u8), ((b"lim_process_tdls_add_sta_rsp\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32));
            {
                if ((((aid) as u64)) < ((32 as u64))) {
                    { let __lp = ((((((&raw mut (*(pe_session)).peerAIDBitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((((aid) as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
                } else {
                    if ((((aid) as u64)) < ((64 as u64))) {
                        { let __lp = ((((((&raw mut (*(pe_session)).peerAIDBitmap)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((((((aid) as u64)).wrapping_sub((32 as u64)))) as u32))))) as u32))); *__lp = __nv; __nv };
                    }
                }
            }
            lim_release_peer_idx(mac, (*(sta)).assocId, pe_session);
            if ((!(sta).is_null()) && ((dph_delete_hash_entry(mac, (((&raw mut (*(pAddStaParams)).staMac)) as *mut u8), (*(sta)).assocId, (((&raw mut ((*(pe_session)).dph).dphHashTable)) as *mut dph_hash_table))) != 0)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to delete Hash entry\0".as_ptr()) as *const u8), ((b"lim_process_tdls_add_sta_rsp\0".as_ptr()) as *const u8));
            }
            status = (((16 as i32)) as u8);
            break '__lbl_add_sta_error;
        }
        ((*(sta)).mlmStaContext).mlmState = (((14 as i32)) as u32);
        sDphHashNode::__bf_set_valid(((sta) as *mut sDphHashNode), (((1 as i32)) as u8));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev:%d sta_mac: %pM\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32), (((&raw mut (*(pAddStaParams)).staMac)) as *mut u8));
    } // label: add_sta_error
    status = ((lim_send_sme_tdls_add_sta_rsp(mac, (*(pe_session)).smeSessionId, (((&raw mut (*(pAddStaParams)).staMac)) as *mut u8), (*(pAddStaParams)).updateSta, sta, status)) as u8);
    __qdf_mem_free(((pAddStaParams) as *mut core::ffi::c_void));
    return ((status) as u32);
    0 as u32
}

// source line 3940
unsafe extern "C" fn lim_send_tdls_comp_mgmt_rsp(mut mac_ctx: *mut mac_context, mut result_code: u32, mut vdev_id: u8) {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut sme_rsp: *mut tdls_send_mgmt_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_send_mgmt_rsp);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev:%d TDLS_SEND_MGMT_RSP reasonCode %s\0".as_ptr()) as *const u8), ((vdev_id) as i32), lim_result_code_str(result_code));
    sme_rsp = ((__qdf_mem_malloc((16u64), ((b"lim_send_tdls_comp_mgmt_rsp\0".as_ptr()) as *const u8), (((3950 as i32)) as u32))) as *mut tdls_send_mgmt_rsp);
    if (!(!(sme_rsp).is_null())) {
        return;
    }
    (*(sme_rsp)).status_code = result_code;
    (*(sme_rsp)).vdev_id = vdev_id;
    (*(sme_rsp)).psoc = (*(mac_ctx)).psoc;
    (msg).bodyptr = ((sme_rsp) as *mut core::ffi::c_void);
    (msg).callback = Some(tgt_tdls_send_mgmt_rsp);
    status = scheduler_post_message_debug((((53 as i32)) as u32), (0 as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (3962 as i32), ((b"lim_send_tdls_comp_mgmt_rsp\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id %d post msg fail, %d\0".as_ptr()) as *const u8), ((b"lim_send_tdls_comp_mgmt_rsp\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
        __qdf_mem_free(((sme_rsp) as *mut core::ffi::c_void));
    }
}

// source line 3969
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_process_sme_tdls_mgmt_send_req(mut mac_ctx: *mut mac_context, mut msg: *mut core::ffi::c_void) -> u32 {
    let mut send_req: *mut tdls_send_mgmt_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_send_mgmt_request);
    let mut session_entry: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut session_id: u8 = 0 as u8;
    let mut ie_len: u16 = 0 as u16;
    let mut result_code: u32 = 0 as u32;
    '__lbl_lim_tdls_send_mgmt_error: {
        send_req = ((msg) as *mut tdls_send_mgmt_request);
        result_code = (((500 as i32)) as u32);
        session_entry = pe_find_session_by_bssid(mac_ctx, (((&raw mut ((*(send_req)).bssid).bytes)) as *mut u8), (((&raw mut (session_id))) as *mut u8));
        if (!(!(session_entry).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PE Session does not exist for given sme session_id %d\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_mgmt_send_req\0".as_ptr()) as *const u8), (((*(send_req)).session_id) as i32));
            break '__lbl_lim_tdls_send_mgmt_error;
        }
        if (!((((*(session_entry)).limSystemRole) == ((((2 as i32)) as u32))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send mgmt received in wrong system Role: %d\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_mgmt_send_req\0".as_ptr()) as *const u8), (*(session_entry)).limSystemRole);
            break '__lbl_lim_tdls_send_mgmt_error;
        }
        if lim_is_roam_synch_in_progress((*(mac_ctx)).psoc, session_entry) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roaming in progress, reject mgmt! for session %d\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_mgmt_send_req\0".as_ptr()) as *const u8), (((*(send_req)).session_id) as i32));
            result_code = (((506 as i32)) as u32);
            break '__lbl_lim_tdls_send_mgmt_error;
        }
        if (((((*(session_entry)).limSmeState) != ((((8 as i32)) as u32)))) && ((((*(session_entry)).limSmeState) != ((((10 as i32)) as u32))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send mgmt received in invalid LIMsme state: %d\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_mgmt_send_req\0".as_ptr()) as *const u8), (*(session_entry)).limSmeState);
            break '__lbl_lim_tdls_send_mgmt_error;
        }
        cds_tdls_tx_rx_mgmt_event((((12 as i32)) as u8), (((1 as i32)) as u8), (((13 as i32)) as u8), (*(send_req)).req_type, (((&raw mut ((*(send_req)).peer_mac).bytes)) as *mut u8));
        ie_len = (((((((*(send_req)).length) as u64)).wrapping_sub((36u64)))) as u16);
        match (((((*(send_req)).req_type) as i32)) as i128) {
            10 => '__kf_sw_1: {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Transmit Discovery Request Frame\0".as_ptr()) as *const u8));
                lim_send_tdls_dis_req_frame(mac_ctx, (*(send_req)).peer_mac, (*(send_req)).dialog, session_entry, (*(send_req)).ac);
                result_code = (0 as u32);
                break '__kf_sw_1;
            },
            14 => '__kf_sw_1: {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Transmit Discovery Response Frame\0".as_ptr()) as *const u8));
                lim_send_tdls_dis_rsp_frame(mac_ctx, (*(send_req)).peer_mac, (*(send_req)).dialog, session_entry, (((&raw mut (*(send_req)).add_ie)) as *mut u8), ie_len);
                result_code = (0 as u32);
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Transmit Setup Request Frame\0".as_ptr()) as *const u8));
                lim_send_tdls_link_setup_req_frame(mac_ctx, (*(send_req)).peer_mac, (*(send_req)).dialog, session_entry, (((&raw mut (*(send_req)).add_ie)) as *mut u8), ie_len, (*(send_req)).ac);
                result_code = (0 as u32);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Transmit Setup Response Frame\0".as_ptr()) as *const u8));
                lim_send_tdls_setup_rsp_frame(mac_ctx, (*(send_req)).peer_mac, (*(send_req)).dialog, session_entry, (((*(send_req)).status_code) as u32), (((&raw mut (*(send_req)).add_ie)) as *mut u8), ie_len, (*(send_req)).ac);
                result_code = (0 as u32);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Transmit Setup Confirm Frame\0".as_ptr()) as *const u8));
                lim_send_tdls_link_setup_cnf_frame(mac_ctx, (*(send_req)).peer_mac, (*(send_req)).dialog, (*(send_req)).peer_capability, session_entry, (((&raw mut (*(send_req)).add_ie)) as *mut u8), ie_len, (*(send_req)).ac);
                result_code = (0 as u32);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Transmit Teardown Frame\0".as_ptr()) as *const u8));
                lim_send_tdls_teardown_frame(mac_ctx, (*(send_req)).peer_mac, (*(send_req)).status_code, (*(send_req)).responder, session_entry, (((&raw mut (*(send_req)).add_ie)) as *mut u8), ie_len, (*(send_req)).ac);
                result_code = (0 as u32);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: lim_tdls_send_mgmt_error
    lim_send_tdls_comp_mgmt_rsp(mac_ctx, result_code, (*(send_req)).session_id);
    return (0 as u32);
    0 as u32
}

// source line 4098
unsafe extern "C" fn lim_send_sme_tdls_del_sta_rsp(mut mac: *mut mac_context, mut sessionId: u8, mut peerMac: qdf_mac_addr, mut sta: *mut sDphHashNode, mut status: u8) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut del_sta_rsp: *mut tdls_del_sta_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_del_sta_rsp);
    let mut ret: u32 = 0 as u32;
    del_sta_rsp = ((__qdf_mem_malloc((24u64), ((b"lim_send_sme_tdls_del_sta_rsp\0".as_ptr()) as *const u8), (((4107 as i32)) as u32))) as *mut tdls_del_sta_rsp);
    if (!(!(del_sta_rsp).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(del_sta_rsp)).session_id = sessionId;
    (*(del_sta_rsp)).status_code = ((status) as u32);
    qdf_copy_macaddr((((&raw mut (*(del_sta_rsp)).peermac)) as *mut qdf_mac_addr), (((((&raw mut (peerMac))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    (*(del_sta_rsp)).psoc = (*(mac)).psoc;
    (msg).bodyptr = ((del_sta_rsp) as *mut core::ffi::c_void);
    (msg).callback = Some(tgt_tdls_del_peer_rsp);
    ret = scheduler_post_message_debug((((53 as i32)) as u32), (0 as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (4121 as i32), ((b"lim_send_sme_tdls_del_sta_rsp\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post msg fail, %d\0".as_ptr()) as *const u8), ((b"lim_send_sme_tdls_del_sta_rsp\0".as_ptr()) as *const u8), ret);
        __qdf_mem_free(((del_sta_rsp) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 4130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_process_sme_tdls_add_sta_req(mut mac: *mut mac_context, mut msg: *mut core::ffi::c_void) -> u32 {
    let mut add_sta_req: *mut tdls_add_sta_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_add_sta_req);
    let mut pe_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut session_id: u8 = 0 as u8;
    '__lbl_lim_tdls_add_sta_error: {
        add_sta_req = ((msg) as *mut tdls_add_sta_req);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev:%d TDLS Add STA Request Received\0".as_ptr()) as *const u8), (((*(add_sta_req)).session_id) as i32));
        pe_session = pe_find_session_by_bssid(mac, (((&raw mut ((*(add_sta_req)).bssid).bytes)) as *mut u8), (((&raw mut (session_id))) as *mut u8));
        if (!(!(pe_session).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PE Session does not exist for given sme sessionId: %d\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_add_sta_req\0".as_ptr()) as *const u8), (((*(add_sta_req)).session_id) as i32));
            break '__lbl_lim_tdls_add_sta_error;
        }
        if (!((((*(pe_session)).limSystemRole) == ((((2 as i32)) as u32))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send mgmt received in wrong system Role: %d\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_add_sta_req\0".as_ptr()) as *const u8), (*(pe_session)).limSystemRole);
            break '__lbl_lim_tdls_add_sta_error;
        }
        if lim_is_roam_synch_in_progress((*(mac)).psoc, pe_session) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roaming in progress, reject add sta! for session %d\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_add_sta_req\0".as_ptr()) as *const u8), (((*(add_sta_req)).session_id) as i32));
            break '__lbl_lim_tdls_add_sta_error;
        }
        if (((((*(pe_session)).limSmeState) != ((((8 as i32)) as u32)))) && ((((*(pe_session)).limSmeState) != ((((10 as i32)) as u32))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send mgmt received in invalid LIMsme state: %d\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_add_sta_req\0".as_ptr()) as *const u8), (*(pe_session)).limSmeState);
            break '__lbl_lim_tdls_add_sta_error;
        }
        if (((((16 as i32)) as u32)) == (lim_tdls_setup_add_sta(mac, add_sta_req, pe_session))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Add TDLS Station request failed\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_add_sta_req\0".as_ptr()) as *const u8));
            break '__lbl_lim_tdls_add_sta_error;
        }
        return (0 as u32);
    } // label: lim_tdls_add_sta_error
    lim_send_sme_tdls_add_sta_rsp(mac, (*(add_sta_req)).session_id, (((&raw mut ((*(add_sta_req)).peermac).bytes)) as *mut u8), (((((*(add_sta_req)).tdls_oper) == ((((2 as i32)) as u32)))) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode), (((16 as i32)) as u8));
    return (0 as u32);
    0 as u32
}

// source line 4189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_process_sme_tdls_del_sta_req(mut mac: *mut mac_context, mut msg: *mut core::ffi::c_void) -> u32 {
    let mut del_sta_req: *mut tdls_del_sta_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_del_sta_req);
    let mut pe_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut session_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    '__lbl_lim_tdls_del_sta_error: {
        del_sta_req = ((msg) as *mut tdls_del_sta_req);
        status = (((16 as i32)) as u32);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"TDLS Delete STA Request Received\0".as_ptr()) as *const u8));
        pe_session = pe_find_session_by_bssid(mac, (((&raw mut ((*(del_sta_req)).bssid).bytes)) as *mut u8), (((&raw mut (session_id))) as *mut u8));
        if (!(!(pe_session).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PE Session does not exist for given vdev id: %d\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_del_sta_req\0".as_ptr()) as *const u8), (((*(del_sta_req)).session_id) as i32));
            lim_send_sme_tdls_del_sta_rsp(mac, (*(del_sta_req)).session_id, (*(del_sta_req)).peermac, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode), (((16 as i32)) as u8));
            return (((16 as i32)) as u32);
        }
        vdev_obj = wlan_vdev_get_tdls_vdev_obj((*(pe_session)).vdev);
        if (!(!(vdev_obj).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_obj: %pK is null\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_del_sta_req\0".as_ptr()) as *const u8), vdev_obj);
            return (((16 as i32)) as u32);
        }
        if (!((((*(pe_session)).limSystemRole) == ((((2 as i32)) as u32))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Del sta received in wrong system Role %d\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_del_sta_req\0".as_ptr()) as *const u8), (*(pe_session)).limSystemRole);
            break '__lbl_lim_tdls_del_sta_error;
        }
        if lim_is_roam_synch_in_progress((*(mac)).psoc, pe_session) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roaming in progress, reject del sta! for session %d\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_del_sta_req\0".as_ptr()) as *const u8), (((*(del_sta_req)).session_id) as i32));
            lim_send_sme_tdls_del_sta_rsp(mac, (*(del_sta_req)).session_id, (*(del_sta_req)).peermac, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode), (((16 as i32)) as u8));
            return (((16 as i32)) as u32);
        }
        if (((((*(pe_session)).limSmeState) != ((((8 as i32)) as u32)))) && ((((*(pe_session)).limSmeState) != ((((10 as i32)) as u32))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Del Sta received in invalid LIMsme state: %d\0".as_ptr()) as *const u8), ((b"lim_process_sme_tdls_del_sta_req\0".as_ptr()) as *const u8), (*(pe_session)).limSmeState);
            break '__lbl_lim_tdls_del_sta_error;
        }
        status = lim_tdls_del_sta(mac, (*(del_sta_req)).peermac, pe_session, ((1 as i32)) != 0);
        if ((status) == ((0 as u32))) {
            return status;
        }
    } // label: lim_tdls_del_sta_error
    lim_send_sme_tdls_del_sta_rsp(mac, (*(pe_session)).smeSessionId, (*(del_sta_req)).peermac, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode), (((16 as i32)) as u8));
    return status;
    0 as u32
}

// source line 4266
unsafe extern "C" fn lim_check_aid_and_delete_peer(mut p_mac: *mut mac_context, mut session_entry: *mut pe_session) {
    let mut stads: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut i: i32 = 0 as i32;
    let mut aid: i32 = 0 as i32;
    let mut aid_bitmap_size: u64 = 0 as u64;
    let mut mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                stads = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
                aid_bitmap_size = (8u64);
                i = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((i) as u64)) < ({ let __a: u64 = aid_bitmap_size; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) {
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                aid = (0 as i32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_1
            2 => {
                if (!(((((aid) as u64)) < ((32 as u64))))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (!(((((*((((&raw mut (*(session_entry)).peerAIDBitmap)) as *mut u32)).wrapping_offset((i) as isize))) & ((((((1 as i32)) << ((aid) as u32))) as u32)))) != 0)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                stads = dph_get_hash_entry(p_mac, ((((((aid) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((32 as u64)))))) as u16), (((&raw mut ((*(session_entry)).dph).dphHashTable)) as *mut dph_hash_table));
                if (!(!(stads).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Deleting %pM\0".as_ptr()) as *const u8), ((b"lim_check_aid_and_delete_peer\0".as_ptr()) as *const u8), (((&raw mut (*(stads)).staAddr)) as *mut u8));
                if (!(lim_is_roam_synch_in_progress((*(p_mac)).psoc, session_entry))) {
                    lim_send_deauth_mgmt_frame(p_mac, (((3 as i32)) as u16), (((&raw mut (*(stads)).staAddr)) as *mut u8), session_entry, ((0 as i32)) != 0);
                }
                qdf_mem_copy((((((&raw mut (mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(stads)).staAddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                status = lim_tdls_del_sta(p_mac, mac_addr, session_entry, ((0 as i32)) != 0);
                dph_delete_hash_entry(p_mac, (((&raw mut (*(stads)).staAddr)) as *mut u8), (*(stads)).assocId, (((&raw mut ((*(session_entry)).dph).dphHashTable)) as *mut dph_hash_table));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: skip
            3 => {
                lim_release_peer_idx(p_mac, ((((((aid) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((32 as u64)))))) as u16), session_entry);
                { let __lp = ((((((&raw mut (*(session_entry)).peerAIDBitmap)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((aid) as u32))))) as u32))); *__lp = __nv; __nv };
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_1
            4 => {
                { let __old = aid; let __nv = (__old).wrapping_add(1); aid = __nv; __old };
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fend_1
            5 => {
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            6 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            7 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 4319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_update_tdls_set_state_for_fw(mut session_entry: *mut pe_session, mut value: bool) {
    (*(session_entry)).tdls_send_set_state_disable = value;
}

// source line 4325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_update_tdls_2g_bw(mut session: *mut pe_session) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(wlan_reg_is_24ghz_ch_freq((*(session)).curr_op_freq))) {
        return;
    }
    psoc = wlan_vdev_get_psoc((*(session)).vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    wlan_tdls_teardown_links(psoc);
}

// source line 4358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_delete_tdls_peers(mut mac_ctx: *mut mac_context, mut session_entry: *mut pe_session, mut reason: u32) -> u32 {
    if (!(!(session_entry).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL session_entry\0".as_ptr()) as *const u8), ((b"lim_delete_tdls_peers\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    lim_check_aid_and_delete_peer(mac_ctx, session_entry);
    tgt_tdls_delete_all_peers_indication((*(mac_ctx)).psoc, ((pe_session::__fld_get_vdev_id(((session_entry) as *const pe_session))) as u32));
    if lim_is_roam_synch_in_progress((*(mac_ctx)).psoc, session_entry) {
        return (0 as u32);
    }
    if mlo_mgr_is_link_switch_in_progress((*(session_entry)).vdev) {
        return (0 as u32);
    }
    if ((reason) == ((((3 as i32)) as u32))) {
        return (0 as u32);
    }
    if (*(session_entry)).tdls_send_set_state_disable {
        tgt_tdls_peers_deleted_notification((*(mac_ctx)).psoc, (((*(session_entry)).smeSessionId) as u32));
    }
    (*(session_entry)).tdls_send_set_state_disable = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 4407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_delete_all_tdls_peers(mut vdev: *mut wlan_objmgr_vdev, mut reason: u32) -> u32 {
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"lim_delete_all_tdls_peers\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    if (!(!(mac).is_null())) {
        return (((16 as i32)) as u32);
    }
    session = pe_find_session_by_vdev_id(mac, wlan_vdev_get_id(vdev));
    if (!(!(session).is_null())) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"No pe_session found for vdev_id:%d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((16 as i32)) as u32);
    }
    return lim_delete_tdls_peers(mac, session, reason);
}

// source line 4427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_process_sme_del_all_tdls_peers(mut p_mac: *mut mac_context, mut msg_buf: *mut u32) -> u32 {
    let mut msg: *mut tdls_del_all_tdls_peers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_del_all_tdls_peers);
    let mut session_entry: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut session_id: u8 = 0 as u8;
    msg = ((msg_buf) as *mut tdls_del_all_tdls_peers);
    if (!(!(msg).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL msg\0".as_ptr()) as *const u8), ((b"lim_process_sme_del_all_tdls_peers\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    session_entry = pe_find_session_by_bssid(p_mac, (((&raw mut ((*(msg)).bssid).bytes)) as *mut u8), (((&raw mut (session_id))) as *mut u8));
    if (!(!(session_entry).is_null())) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"NULL pe_session\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    lim_check_aid_and_delete_peer(p_mac, session_entry);
    tgt_tdls_peers_deleted_notification((*(p_mac)).psoc, (((*(session_entry)).smeSessionId) as u32));
    return (0 as u32);
}

// source line 4462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_process_tdls_del_sta_rsp(mut mac_ctx: *mut mac_context, mut lim_msg: *mut scheduler_msg, mut session_entry: *mut pe_session) {
    let mut del_sta_params: *mut tDeleteStaParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tDeleteStaParams);
    let mut sta_ds: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut peer_idx: u16 = 0 as u16;
    let mut peer_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_skip_event: {
        del_sta_params = (((*(lim_msg)).bodyptr) as *mut tDeleteStaParams);
        peer_idx = (0 as u16);
        if (!(!(del_sta_params).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: del_sta_params is NULL\0".as_ptr()) as *const u8), ((b"lim_process_tdls_del_sta_rsp\0".as_ptr()) as *const u8));
            return;
        }
        qdf_mem_copy((((((&raw mut (peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(del_sta_params)).staMac)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        sta_ds = dph_lookup_hash_entry(mac_ctx, (((&raw mut (*(del_sta_params)).staMac)) as *mut u8), (((&raw mut (peer_idx))) as *mut u16), (((&raw mut ((*(session_entry)).dph).dphHashTable)) as *mut dph_hash_table));
        if (!(!(sta_ds).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DPH Entry for STA: %X is missing release the serialization command\0".as_ptr()) as *const u8), ((b"lim_process_tdls_del_sta_rsp\0".as_ptr()) as *const u8), (1 as i32));
            lim_send_sme_tdls_del_sta_rsp(mac_ctx, (*(session_entry)).smeSessionId, peer_mac, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode), (0 as u8));
            break '__lbl_skip_event;
        }
        if (((0 as u32)) != ((*(del_sta_params)).status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DEL STA failed!\0".as_ptr()) as *const u8), ((b"lim_process_tdls_del_sta_rsp\0".as_ptr()) as *const u8));
            lim_send_sme_tdls_del_sta_rsp(mac_ctx, (*(session_entry)).smeSessionId, peer_mac, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode), (((16 as i32)) as u8));
            break '__lbl_skip_event;
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"DEL STA success\0".as_ptr()) as *const u8));
        lim_send_sme_tdls_del_sta_rsp(mac_ctx, (*(session_entry)).smeSessionId, peer_mac, sta_ds, (0 as u8));
        lim_release_peer_idx(mac_ctx, (*(sta_ds)).assocId, session_entry);
        {
            if (((((*(sta_ds)).assocId) as u64)) < ((32 as u64))) {
                { let __lp = ((((((&raw mut (*(session_entry)).peerAIDBitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << (((((*(sta_ds)).assocId) as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
            } else {
                if (((((*(sta_ds)).assocId) as u64)) < ((64 as u64))) {
                    { let __lp = ((((((&raw mut (*(session_entry)).peerAIDBitmap)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << (((((((*(sta_ds)).assocId) as u64)).wrapping_sub((32 as u64)))) as u32))))) as u32))); *__lp = __nv; __nv };
                }
            }
        }
        lim_delete_dph_hash_entry(mac_ctx, (((&raw mut (*(sta_ds)).staAddr)) as *mut u8), (*(sta_ds)).assocId, session_entry);
    } // label: skip_event
    __qdf_mem_free(((del_sta_params) as *mut core::ffi::c_void));
    (*(lim_msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

