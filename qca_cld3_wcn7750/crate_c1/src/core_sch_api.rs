// ===========================================================================
// LAYER 1: Module Core Logic — sch_api
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/sch/sch_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 103
unsafe extern "C" fn lim_notify_link_info(mut pe_session: *mut pe_session) {
    let mut wlan_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut vdev_count: u16 = (0 as u16);
    let mut link: i32 = 0 as i32;
    if (((!(((*(pe_session)).mlo_link_info).upt_bcn_mlo_ie))) && ((!(mlme_is_notify_co_located_ap_update_rnr((*(pe_session)).vdev))))) {
        return;
    }
    ((*(pe_session)).mlo_link_info).upt_bcn_mlo_ie = ((0 as i32)) != 0;
    mlme_set_notify_co_located_ap_update_rnr((*(pe_session)).vdev, ((0 as i32)) != 0);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d mlo notify beacon change info to partner link\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(pe_session)).vdev)) as i32));
    lim_get_mlo_vdev_list(pe_session, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev));
    {
        link = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
            if !(((link) < (((vdev_count) as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if (((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))) == ((*(pe_session)).vdev)) {
                lim_mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)));
                continue '__kf_loop_1;
            }
            lim_partner_link_info_change((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)));
            lim_mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)));
        }
    }
}

// source line 138
unsafe extern "C" fn lim_update_sch_mlo_partner(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut bcn_param: *mut tSendbeaconParams) {
    let mut link: i32 = 0 as i32;
    let mut sch_info: *mut ml_sch_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_sch_partner_info);
    let mut bcn_info: *mut ml_bcn_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_bcn_partner_info);
    ((*(bcn_param)).mlo_partner).num_links = (((*(mac)).sch).sch_mlo_partner).num_links;
    {
        link = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
            if !(((link) < ((((((*(mac)).sch).sch_mlo_partner).num_links) as i32)))) { break '__kf_loop_1; }
            sch_info = (((((((&raw mut (((*(mac)).sch).sch_mlo_partner).partner_info)) as *mut ml_sch_partner_info)).wrapping_offset((link) as isize))) as *mut ml_sch_partner_info);
            bcn_info = (((((((&raw mut ((*(bcn_param)).mlo_partner).partner_info)) as *mut ml_bcn_partner_info)).wrapping_offset((link) as isize))) as *mut ml_bcn_partner_info);
            (*(bcn_info)).vdev_id = (*(sch_info)).vdev_id;
            (*(bcn_info)).beacon_interval = (*(sch_info)).beacon_interval;
            (*(bcn_info)).csa_switch_count_offset = (*(sch_info)).bcn_csa_cnt_ofst;
            (*(bcn_info)).ext_csa_switch_count_offset = (*(sch_info)).bcn_ext_csa_cnt_ofst;
        }
    }
}

// source line 178
unsafe extern "C" fn lim_fd_cap_channel_width320(mut pe_session: *mut pe_session, mut fd_cap: *mut u8) {
    if (((*(pe_session)).ch_width) == ((((7 as i32)) as u32))) {
        { let __lp = (fd_cap) as *mut u8; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u8))); *__lp = __nv; __nv };
    } else {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel width : %d is not supported\0".as_ptr()) as *const u8), ((b"lim_fd_cap_channel_width320\0".as_ptr()) as *const u8), (*(pe_session)).ch_width);
    }
}

// source line 197
unsafe extern "C" fn lim_fd_cap_phymode_EHT(mut phymode: u32, mut fd_cap: *mut u8) {
    match ((phymode) as i128) {
        31 | 32 | 33 | 36 | 34 | 35 | 37 | 39 | 40 => '__kf_sw_1: {
            { let __lp = (fd_cap) as *mut u8; let __old = *__lp; let __nv = (__old | ((((20 as i32)) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { let __lp = (fd_cap) as *mut u8; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
    }
}

// source line 241
unsafe extern "C" fn lim_populate_fd_capability(mut pe_session: *mut pe_session, mut cur_phymode: u32, mut fd_cap: *mut u8) {
    { let __lp = (((fd_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((0 as i32)) | ((((((*(pe_session)).privacy) as i32)) << (((1 as i32)) as u32))))) as u8))); *__lp = __nv; __nv };
    match (((*(pe_session)).ch_width) as i128) {
        0 => '__kf_sw_1: {
            { let __lp = (((fd_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((0 as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = (((fd_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = (((fd_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        3 | 4 => '__kf_sw_1: {
            { let __lp = (((fd_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((12 as i32)) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            lim_fd_cap_channel_width320(pe_session, ((((fd_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            break '__kf_sw_1;
        },
    }
    match (((((*(pe_session)).nss) as i32)) as i128) {
        1 | 2 => '__kf_sw_2: {
            { let __lp = (((fd_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((((((*(pe_session)).nss) as i32)).wrapping_sub((1 as i32)))) << (((5 as i32)) as u32))) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_2;
        },
        3 | 4 | 5 | 6 | 7 | 8 => '__kf_sw_2: {
            { let __lp = (((fd_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NSS value: %d is not supported\0".as_ptr()) as *const u8), ((b"lim_populate_fd_capability\0".as_ptr()) as *const u8), (((*(pe_session)).nss) as i32));
            break '__kf_sw_2;
        },
    }
    match ((cur_phymode) as i128) {
        21 | 22 | 23 | 26 | 24 | 25 | 27 | 29 | 30 => '__kf_sw_3: {
            { let __lp = (((fd_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_3;
        },
        11 | 13 | 17 | 19 | 20 => '__kf_sw_3: {
            { let __lp = (((fd_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((12 as i32)) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_3;
        },
        5 | 6 | 8 | 9 | 10 | 7 => '__kf_sw_3: {
            { let __lp = (((fd_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_3;
        },
        _ => '__kf_sw_3: {
            lim_fd_cap_phymode_EHT(cur_phymode, ((((fd_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u8));
            break '__kf_sw_3;
        },
    }
    { let __lp = (((fd_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((0 as u8))); *__lp = __nv; __nv };
}

// source line 338
unsafe extern "C" fn lim_populate_fd_tmpl_frame(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut frm: *mut u8, mut frame_size: *mut u32) -> u32 {
    let mut fd_cntl_subfield: u16 = (0 as u16);
    let mut fd_header: *mut fd_action_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fd_action_header);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut fd_cap: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut length: u8 = (0 as u8);
    let mut ssid_len: u8 = (0 as u8);
    let mut ssid: [u8; 33] = { let mut __init: [u8; 33] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut shortssid: u32 = 0 as u32;
    let mut chwidth: u16 = (((*(pe_session)).ch_width) as u16);
    let mut cur_chan_freq: u32 = (*(pe_session)).curr_op_freq;
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut cur_phymode: u32 = 0 as u32;
    let mut tpe_num: u16 = (0 as u16);
    let mut tpe: [sDot11fIEtransmit_power_env; 8] = core::mem::zeroed::<[sDot11fIEtransmit_power_env; 8]>();
    let mut tpe_ie: *mut tpe_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tpe_ie);
    let mut i: u8 = 0 as u8;
    let mut idx: u8 = 0 as u8;
    let mut mac_hdr: *mut sSirMacMgmtHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacMgmtHdr);
    let mut broadcast_mac_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
    __qdf_trace_noop((((53 as i32)) as u32), ((b"FD TMPL freq: %d chWidth: %d\0".as_ptr()) as *const u8), cur_chan_freq, ((chwidth) as i32));
    vdev = (*(pe_session)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"lim_populate_fd_tmpl_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    des_chan = wlan_vdev_mlme_get_des_chan(vdev);
    if (!(!(des_chan).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: des_chan is NULL\0".as_ptr()) as *const u8), ((b"lim_populate_fd_tmpl_frame\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cur_phymode = (*(des_chan)).ch_phymode;
    lim_populate_mac_header(mac, frm, (0 as u8), (((13 as i32)) as u8), (((&raw mut (broadcast_mac_addr).bytes)) as *mut u8), (((&raw mut (*(pe_session)).self_mac_addr)) as *mut u8));
    mac_hdr = ((frm) as *mut sSirMacMgmtHdr);
    sir_copy_mac_addr((((&raw mut (*(mac_hdr)).bssId)) as *mut u8), (((&raw mut (*(pe_session)).bssId)) as *mut u8));
    { let __old = frm; let __nv = __old.wrapping_offset(((24u64)) as isize); frm = __nv; __nv };
    (*(frame_size)) = (((24u64)) as u32);
    fd_header = ((frm) as *mut fd_action_header);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(fd_header)).action_header)) as *mut action_frm_hdr)).action_category)) as *mut u8, (((4 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(fd_header)).action_header)) as *mut action_frm_hdr)).action_code)) as *mut u8, (((34 as i32)) as u8));
    fd_cntl_subfield = (((3 as i32)) as u16);
    { let __old = fd_cntl_subfield; let __nv = (__old | ((((64 as i32)) as u16))); fd_cntl_subfield = __nv; __nv };
    if wlan_reg_is_6ghz_chan_freq(((cur_chan_freq) as u16)) {
        { let __old = fd_cntl_subfield; let __nv = (__old | ((((32 as i32)) as u16))); fd_cntl_subfield = __nv; __nv };
        length = (((2 as i32)) as u8);
    }
    if ({ let mut mode: u32 = cur_phymode;
((((((((((((mode) == ((((39 as i32)) as u32)))) || (((mode) == ((((20 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) as i32) }) != 0 {
        { let __old = fd_cntl_subfield; let __nv = (__old | ((((512 as i32)) as u16))); fd_cntl_subfield = __nv; __nv };
        { let __old = length; let __nv = __old.wrapping_add((((1 as i32)) as u8)); length = __nv; __nv };
    }
    if (length) != 0 {
        { let __old = fd_cntl_subfield; let __nv = (__old | ((((4096 as i32)) as u16))); fd_cntl_subfield = __nv; __nv };
    }
    core::ptr::write_unaligned(((&raw mut (*(fd_header)).fd_frame_cntl)) as *mut u16, fd_cntl_subfield);
    qdf_mem_zero((((((&raw mut (*(fd_header)).timestamp)) as *mut u8)) as *mut core::ffi::c_void), (((8u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(fd_header)).bcn_interval)) as *mut u16, ((*(pe_session)).beaconParams).beaconInterval);
    { let __lp = (frame_size) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((14u64)) as u32)); *__lp = __nv; __nv };
    frm = (((((((&raw mut (*(fd_header)).elem)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    wlan_vdev_mlme_get_ssid(vdev, (((&raw mut (ssid))) as *mut u8), (((&raw mut (ssid_len))) as *mut u8));
    shortssid = wlan_construct_shortssid((((&raw mut (ssid))) as *mut u8), ssid_len);
    (*(((frm) as *mut u32))) = shortssid;
    { let __old = frm; let __nv = __old.wrapping_offset(((4 as i32)) as isize); frm = __nv; __nv };
    { let __lp = (frame_size) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((4 as i32)) as u32)); *__lp = __nv; __nv };
    if (length) != 0 {
        (*(frm)) = length;
        __qdf_trace_noop((((53 as i32)) as u32), ((b"length: %d\0".as_ptr()) as *const u8), ((length) as i32));
        { let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old };
        { let __lp = (frame_size) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((((length) as i32)).wrapping_add((1 as i32)))) as u32)); *__lp = __nv; __nv };
    }
    if (((((fd_cntl_subfield) as i32)) & ((32 as i32)))) != 0 {
        lim_populate_fd_capability(pe_session, cur_phymode, (((((((&raw mut (fd_cap))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
        qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((&raw mut (fd_cap))) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u32));
        { let __old = frm; let __nv = __old.wrapping_offset(((2 as i32)) as isize); frm = __nv; __nv };
    }
    if (((((fd_cntl_subfield) as i32)) & ((512 as i32)))) != 0 {
        (*(frm)) = (*(des_chan)).ch_freq_seg1;
        { let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old };
    }
    if (((((wlan_reg_is_6ghz_chan_freq(((cur_chan_freq) as u16))) as i32)) != 0) || (((((*(pe_session)).vhtCapability) as i32)) != 0)) {
        populate_dot11f_tx_power_env(mac, pe_session, (((((((&raw mut (tpe))) as *mut sDot11fIEtransmit_power_env)).wrapping_offset(((0 as i32)) as isize))) as *mut sDot11fIEtransmit_power_env), ((chwidth) as u32), cur_chan_freq, (((&raw mut (tpe_num))) as *mut u16), ((0 as i32)) != 0);
        if ((((tpe_num) as i32)) > ((8 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tpe_num  %d greater than max size\0".as_ptr()) as *const u8), ((b"lim_populate_fd_tmpl_frame\0".as_ptr()) as *const u8), ((tpe_num) as i32));
            return (((16 as i32)) as u32);
        }
        {
            idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as i32)) < (((tpe_num) as i32)))) { break '__kf_loop_1; }
                tpe_ie = ((frm) as *mut tpe_ie);
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(tpe_ie)).tpe_header)) as *mut ie_header)).ie_id)) as *mut u8, (((195 as i32)) as u8));
                if ((((((*((((&raw mut (tpe))) as *mut sDot11fIEtransmit_power_env)).wrapping_offset((idx) as isize))).num_tx_power) as i32)) > ((8 as i32))) {
                    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_tx_power %d greater than max num\0".as_ptr()) as *const u8), ((b"lim_populate_fd_tmpl_frame\0".as_ptr()) as *const u8), ((((*((((&raw mut (tpe))) as *mut sDot11fIEtransmit_power_env)).wrapping_offset((idx) as isize))).num_tx_power) as i32));
                    return (((16 as i32)) as u32);
                }
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(tpe_ie)).tpe_header)) as *mut ie_header)).ie_len)) as *mut u8, ((((((((*((((&raw mut (tpe))) as *mut sDot11fIEtransmit_power_env)).wrapping_offset((idx) as isize))).num_tx_power) as i32)).wrapping_add((1 as i32)))) as u8));
                if ((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tpe_ie)).tpe_header)) as *mut ie_header)).ie_len)) as *const u8)) as i32)) < ((2 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tpe_ie)).tpe_header)) as *mut ie_header)).ie_len)) as *const u8)) as i32)) > ((18 as i32))))) {
                    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tpe length %d less than min len or greater than max len\0".as_ptr()) as *const u8), ((b"lim_populate_fd_tmpl_frame\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tpe_ie)).tpe_header)) as *mut ie_header)).ie_len)) as *const u8)) as i32));
                    return (((16 as i32)) as u32);
                }
                tpe_ie::__bf_set_max_tx_pwr_count(((tpe_ie) as *mut tpe_ie), sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_count((((((((&raw mut (tpe))) as *mut sDot11fIEtransmit_power_env)).wrapping_offset((idx) as isize))) as *const sDot11fIEtransmit_power_env)));
                tpe_ie::__bf_set_max_tx_pwr_interpret(((tpe_ie) as *mut tpe_ie), sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_interpret((((((((&raw mut (tpe))) as *mut sDot11fIEtransmit_power_env)).wrapping_offset((idx) as isize))) as *const sDot11fIEtransmit_power_env)));
                tpe_ie::__bf_set_max_tx_pwr_category(((tpe_ie) as *mut tpe_ie), sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_category((((((((&raw mut (tpe))) as *mut sDot11fIEtransmit_power_env)).wrapping_offset((idx) as isize))) as *const sDot11fIEtransmit_power_env)));
                frm = (((((((&raw mut (*(tpe_ie)).elem)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
                {
                    i = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((((*((((&raw mut (tpe))) as *mut sDot11fIEtransmit_power_env)).wrapping_offset((idx) as isize))).num_tx_power) as i32)))) { break '__kf_loop_2; }
                        (*(frm)) = (*((((&raw mut ((*((((&raw mut (tpe))) as *mut sDot11fIEtransmit_power_env)).wrapping_offset((idx) as isize))).tx_power)) as *mut u8)).wrapping_offset((i) as isize));
                        { let __old = frm; let __nv = (__old).wrapping_offset(1); frm = __nv; __old };
                    }
                }
                { let __lp = (frame_size) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tpe_ie)).tpe_header)) as *mut ie_header)).ie_len)) as *const u8)) as i32)).wrapping_add((2 as i32)))) as u32)); *__lp = __nv; __nv };
            }
        }
    }
    return (0 as u32);
}

// source line 517
unsafe extern "C" fn lim_send_fils_discovery_template(mut mac: *mut mac_context, mut pe_session: *mut pe_session) -> u32 {
    let mut fd_params: *mut fils_discovery_tmpl_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fils_discovery_tmpl_params);
    let mut status: u32 = 0 as u32;
    let mut n_bytes: u32 = 0 as u32;
    let mut __y: u64 = 0 as u64;
    '__lbl_memfree: {
        status = (((16 as i32)) as u32);
        n_bytes = (((24u64)) as u32);
        fd_params = ((__qdf_mem_malloc(((n_bytes) as u64), ((b"lim_send_fils_discovery_template\0".as_ptr()) as *const u8), (((524 as i32)) as u32))) as *mut fils_discovery_tmpl_params);
        if (!(!(fd_params).is_null())) {
            return (((2 as i32)) as u32);
        }
        (*(fd_params)).vdev_id = pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session));
        (*(fd_params)).frm = ((__qdf_mem_malloc((((512 as i32)) as u64), ((b"lim_send_fils_discovery_template\0".as_ptr()) as *const u8), (((531 as i32)) as u32))) as *mut u8);
        if (!(!((*(fd_params)).frm).is_null())) {
            __qdf_mem_free(((fd_params) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        status = lim_populate_fd_tmpl_frame(mac, pe_session, (*(fd_params)).frm, (((&raw mut (n_bytes))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FAIL bytes %d retcode[%X]\0".as_ptr()) as *const u8), ((b"lim_send_fils_discovery_template\0".as_ptr()) as *const u8), n_bytes, status);
            break '__lbl_memfree;
        }
        (*(fd_params)).tmpl_len = n_bytes;
        (*(fd_params)).tmpl_len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = (((((*(fd_params)).tmpl_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u32);
        status = target_if_vdev_mgr_send_fd_tmpl((*(pe_session)).vdev, fd_params);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FAIL bytes %d retcode[%X]\0".as_ptr()) as *const u8), ((b"lim_send_fils_discovery_template\0".as_ptr()) as *const u8), n_bytes, status);
        }
    } // label: memfree
    __qdf_mem_free((((*(fd_params)).frm) as *mut core::ffi::c_void));
    __qdf_mem_free(((fd_params) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 571
unsafe extern "C" fn lim_get_concurrent_ap_vdevid(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session) -> u8 {
    let mut i: u8 = 0 as u8;
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_num: u8 = ((policy_mgr_get_sap_mode_info((*(mac_ctx)).psoc, (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8))) as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((vdev_num) as i32)))) { break '__kf_loop_1; }
            if (((((wlan_reg_is_24ghz_ch_freq((*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0) || ((((wlan_reg_is_5ghz_ch_freq((*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                return (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize));
            }
        }
    }
    return (((255 as i32)) as u8);
}

// source line 590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_send_beacon_req(mut mac: *mut mac_context, mut beaconPayload: *mut u8, mut size: u16, mut pe_session: *mut pe_session, mut reason: u32) -> u32 {
    let mut msgQ: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut beaconParams: *mut tSendbeaconParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSendbeaconParams);
    let mut retCode: u32 = 0 as u32;
    let mut vdev_id: u8 = (((255 as i32)) as u8);
    let mut is_curr_ap_6g: bool = ((0 as i32)) != 0;
    if (((((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32)))) && ((((((*(mac)).sch).beacon_changed) as i32)) != 0)) {
        retCode = lim_send_probe_rsp_template_to_hal(mac, pe_session, (((((((&raw mut (*(pe_session)).DefProbeRspIeBitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
        if (((0 as u32)) != (retCode)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FAILED to send probe response template with retCode %d\0".as_ptr()) as *const u8), ((b"sch_send_beacon_req\0".as_ptr()) as *const u8), retCode);
        }
        vdev_id = lim_get_concurrent_ap_vdevid(mac, pe_session);
        is_curr_ap_6g = wlan_reg_is_6ghz_chan_freq((((*(pe_session)).curr_op_freq) as u16));
        if ((((((vdev_id) as i32)) == ((255 as i32)))) && ((((is_curr_ap_6g) as i32)) != 0)) {
            retCode = lim_send_fils_discovery_template(mac, pe_session);
            if ((retCode) != ((0 as u32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FAILED to send fils discovery template retCode %d\0".as_ptr()) as *const u8), ((b"sch_send_beacon_req\0".as_ptr()) as *const u8), retCode);
            }
        }
    }
    beaconParams = ((__qdf_mem_malloc((616u64), ((b"sch_send_beacon_req\0".as_ptr()) as *const u8), (((625 as i32)) as u32))) as *mut tSendbeaconParams);
    if (!(!(beaconParams).is_null())) {
        return (((2 as i32)) as u32);
    }
    (msgQ).r#type = (((4145 as i32)) as u16);
    (msgQ).reserved = (0 as u16);
    qdf_mem_copy((((((&raw mut (*(beaconParams)).bssId)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pe_session)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    (*(beaconParams)).timIeOffset = (((*(pe_session)).schBeaconOffsetBegin) as u32);
    if ((*(pe_session)).dfsIncludeChanSwIe) != 0 {
        (*(beaconParams)).csa_count_offset = ((*(mac)).sch).csa_count_offset;
        (*(beaconParams)).ecsa_count_offset = ((*(mac)).sch).ecsa_count_offset;
    }
    lim_update_sch_mlo_partner(mac, pe_session, beaconParams);
    (*(beaconParams)).vdev_id = (*(pe_session)).smeSessionId;
    (*(beaconParams)).reason = reason;
    if ((((((((*(mac)).sch).p2p_ie_offset) as i32)) != ((0 as i32)))) && (((((((*(mac)).sch).p2p_ie_offset) as i32)) < ((((*(pe_session)).schBeaconOffsetBegin) as i32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid p2pIeOffset:[%d]\0".as_ptr()) as *const u8), ((b"sch_send_beacon_req\0".as_ptr()) as *const u8), ((((*(mac)).sch).p2p_ie_offset) as i32));
        {
            {
            }
        }
        __qdf_mem_free(((beaconParams) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    (*(beaconParams)).p2pIeOffset = ((*(mac)).sch).p2p_ie_offset;
    if ((((size) as i32)) > ((512 as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: beacon size (%d) exceed host limit %d\0".as_ptr()) as *const u8), ((b"sch_send_beacon_req\0".as_ptr()) as *const u8), ((size) as i32), (512 as i32));
        {
            {
            }
        }
        __qdf_mem_free(((beaconParams) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(beaconParams)).beacon)) as *mut u8)) as *mut core::ffi::c_void), ((beaconPayload) as *const core::ffi::c_void), ((size) as u32));
    (*(beaconParams)).beaconLength = ((size) as u32);
    (msgQ).bodyptr = ((beaconParams) as *mut core::ffi::c_void);
    (msgQ).bodyval = (0 as u32);
    {
    }
    retCode = wma_post_ctrl_msg(mac, (((&raw mut (msgQ))) as *mut scheduler_msg));
    if (((0 as u32)) != (retCode)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Posting SEND_BEACON_REQ to HAL failed, reason=%X\0".as_ptr()) as *const u8), ((b"sch_send_beacon_req\0".as_ptr()) as *const u8), retCode);
    }
    if (((0 as u32)) == (retCode)) {
        if wlan_vdev_mlme_is_mlo_ap((*(pe_session)).vdev) {
            lim_notify_link_info(pe_session);
        } else {
            lim_ap_mlme_vdev_rnr_notify(pe_session);
        }
    }
    return retCode;
}

// source line 689
unsafe extern "C" fn lim_remove_p2p_ie_from_add_ie(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut addIeWoP2pIe: *mut u8, mut addnIELenWoP2pIe: *mut u32) -> u32 {
    let mut left: u32 = ((((*(pe_session)).add_ie_params).probeRespDataLen) as u32);
    let mut ptr: *mut u8 = ((*(pe_session)).add_ie_params).probeRespData_buff;
    let mut elem_id: u8 = 0 as u8;
    let mut elem_len: u8 = 0 as u8;
    let mut offset: u32 = (0 as u32);
    let mut eid: u8 = (((221 as i32)) as u8);
    qdf_mem_copy(((addIeWoP2pIe) as *mut core::ffi::c_void), ((ptr) as *const core::ffi::c_void), left);
    (*(addnIELenWoP2pIe)) = left;
    if !(addIeWoP2pIe).is_null() {
        '__kf_loop_1: while ((left) >= ((((2 as i32)) as u32))) {
            elem_id = (*(ptr).wrapping_offset(((0 as i32)) as isize));
            elem_len = (*(ptr).wrapping_offset(((1 as i32)) as isize));
            { let __old = left; let __nv = __old.wrapping_sub((((2 as i32)) as u32)); left = __nv; __nv };
            if ((((elem_len) as u32)) > (left)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid IEs\0".as_ptr()) as *const u8), ((b"lim_remove_p2p_ie_from_add_ie\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            if ((((((elem_id) as i32)) == (((eid) as i32)))) && ((!((qdf_mem_cmp(((((((ptr).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"Po\xef\xbf\xbd\t\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)))) {
                { let __old = left; let __nv = __old.wrapping_sub(((elem_len) as u32)); left = __nv; __nv };
                { let __old = ptr; let __nv = __old.wrapping_offset((((((elem_len) as i32)).wrapping_add((2 as i32)))) as isize); ptr = __nv; __nv };
                qdf_mem_copy(((((((addIeWoP2pIe).wrapping_offset((offset) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((ptr) as *const core::ffi::c_void), left);
                { let __lp = (addnIELenWoP2pIe) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((((2 as i32)).wrapping_add(((elem_len) as i32)))) as u32)); *__lp = __nv; __nv };
            } else {
                { let __old = left; let __nv = __old.wrapping_sub(((elem_len) as u32)); left = __nv; __nv };
                { let __old = ptr; let __nv = __old.wrapping_offset((((((elem_len) as i32)).wrapping_add((2 as i32)))) as isize); ptr = __nv; __nv };
                { let __old = offset; let __nv = __old.wrapping_add((((((2 as i32)).wrapping_add(((elem_len) as i32)))) as u32)); offset = __nv; __nv };
            }
        }
    }
    return (0 as u32);
}

// source line 730
unsafe extern "C" fn lim_populate_prb_rsp_eht_ies_from_beacon(mut mac: *mut mac_context, mut session: *mut pe_session, mut prb_rsp_ie_ptr: *mut u8, mut prb_rsp_ie_len: *mut u16, mut max_ie_len: u16) {
    let mut status: u32 = 0 as u32;
    let mut cur_ie_len: u16 = 0 as u16;
    let mut eht_op_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut eht_cap_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    status = lim_strip_eht_op_ie(mac, prb_rsp_ie_ptr, prb_rsp_ie_len, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    eht_op_ptr = wlan_get_ext_ie_ptr_from_ext_id(((b"j\0".as_ptr()) as *const u8), (((1 as i32)) as u8), (((*(session)).pSchBeaconFrameEnd) as *const u8), (*(session)).schBeaconOffsetEnd);
    if (!(!(eht_op_ptr).is_null())) {
        return;
    }
    cur_ie_len = (((((((*(eht_op_ptr).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16);
    if (((((((*(prb_rsp_ie_len))) as i32)).wrapping_add(((cur_ie_len) as i32)))) > (((max_ie_len) as i32))) {
        return;
    }
    qdf_mem_copy((((prb_rsp_ie_ptr).wrapping_offset(((((*(prb_rsp_ie_len))) as i32)) as isize)) as *mut core::ffi::c_void), ((eht_op_ptr) as *const core::ffi::c_void), ((cur_ie_len) as u32));
    (*(prb_rsp_ie_len)) = (((((((*(prb_rsp_ie_len))) as i32)).wrapping_add(((cur_ie_len) as i32)))) as u16);
    status = lim_strip_eht_cap_ie(mac, prb_rsp_ie_ptr, prb_rsp_ie_len, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    eht_cap_ptr = wlan_get_ext_ie_ptr_from_ext_id(((b"l\0".as_ptr()) as *const u8), (((1 as i32)) as u8), (((*(session)).pSchBeaconFrameEnd) as *const u8), (*(session)).schBeaconOffsetEnd);
    if (!(!(eht_cap_ptr).is_null())) {
        return;
    }
    cur_ie_len = (((((((*(eht_cap_ptr).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16);
    if (((((((*(prb_rsp_ie_len))) as i32)).wrapping_add(((cur_ie_len) as i32)))) > (((max_ie_len) as i32))) {
        return;
    }
    qdf_mem_copy((((prb_rsp_ie_ptr).wrapping_offset(((((*(prb_rsp_ie_len))) as i32)) as isize)) as *mut core::ffi::c_void), ((eht_cap_ptr) as *const core::ffi::c_void), ((cur_ie_len) as u32));
    (*(prb_rsp_ie_len)) = (((((((*(prb_rsp_ie_len))) as i32)).wrapping_add(((cur_ie_len) as i32)))) as u16);
}

// source line 788
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_send_probe_rsp_template_to_hal(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut IeBitmap: *mut u32) -> u32 {
    let mut msgQ: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut pFrame2Hal: *mut u8 = (*(pe_session)).pSchProbeRspTemplate;
    let mut pprobeRespParams: *mut sSendProbeRespParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSendProbeRespParams);
    let mut retCode: u32 = (((16 as i32)) as u32);
    let mut nPayload: u32 = 0 as u32;
    let mut nBytes: u32 = (0 as u32);
    let mut nStatus: u32 = 0 as u32;
    let mut pMacHdr: *mut sSirMacMgmtHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacMgmtHdr);
    let mut addnIEPresent: u32 = (0 as u32);
    let mut addIE: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tpe_ie_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut prb_rsp_ie_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tpe_ie_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut next_tpe_ie_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut addIeWoP2pIe: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut addnIELenWoP2pIe: u32 = (0 as u32);
    let mut retStatus: u32 = 0 as u32;
    let mut extracted_extcap: sDot11fIEExtCap = core::mem::zeroed::<sDot11fIEExtCap>();
    let mut extcap_present: bool = ((0 as i32)) != 0;
    let mut prb_rsp_frm: *mut sDot11fProbeResponse = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fProbeResponse);
    let mut status: u32 = 0 as u32;
    let mut tpe_ie_buf_max_size: u16 = 0 as u16;
    let mut tpe_ie_buf_cons: u16 = 0 as u16;
    let mut next_tpe_offset: u16 = 0 as u16;
    let mut next_tpe_ie_len_rem: u16 = 0 as u16;
    let mut addn_ielen: u16 = (0 as u16);
    let mut mlo_ie_len: u16 = 0 as u16;
    let mut cur_ie_len: u16 = 0 as u16;
    let mut prb_rsp_ie_len: u16 = 0 as u16;
    let mut prb_rsp_ie_max_len: u16 = 0 as u16;
    addnIEPresent = ((((((((*(pe_session)).add_ie_params).probeRespDataLen) as i32)) != ((0 as i32)))) as u32);
    if (addnIEPresent) != 0 {
        addIeWoP2pIe = ((__qdf_mem_malloc(((((*(pe_session)).add_ie_params).probeRespDataLen) as u64), ((b"lim_send_probe_rsp_template_to_hal\0".as_ptr()) as *const u8), (((827 as i32)) as u32))) as *mut u8);
        if (!(!(addIeWoP2pIe).is_null())) {
            return (((2 as i32)) as u32);
        }
        retStatus = lim_remove_p2p_ie_from_add_ie(mac, pe_session, addIeWoP2pIe, (((&raw mut (addnIELenWoP2pIe))) as *mut u32));
        if ((retStatus) != ((0 as u32))) {
            __qdf_mem_free(((addIeWoP2pIe) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
        addIE = ((__qdf_mem_malloc(((addnIELenWoP2pIe) as u64), ((b"lim_send_probe_rsp_template_to_hal\0".as_ptr()) as *const u8), (((840 as i32)) as u32))) as *mut u8);
        if (!(!(addIE).is_null())) {
            __qdf_mem_free(((addIeWoP2pIe) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        addn_ielen = ((addnIELenWoP2pIe) as u16);
        if ((((((((addn_ielen) as i32)) <= ((255 as i32)))) && ((((addn_ielen) as i32)) != 0))) && (((((nBytes).wrapping_add(((addn_ielen) as u32)))) <= ((((512 as i32)) as u32))))) {
            qdf_mem_copy(((addIE) as *mut core::ffi::c_void), ((addIeWoP2pIe) as *const core::ffi::c_void), addnIELenWoP2pIe);
        }
        __qdf_mem_free(((addIeWoP2pIe) as *mut core::ffi::c_void));
        qdf_mem_zero((((((((&raw mut (extracted_extcap))) as *mut sDot11fIEExtCap)) as *mut u8)) as *mut core::ffi::c_void), (((257u64)) as u32));
        status = lim_strip_extcap_update_struct(mac, addIE, (((&raw mut (addn_ielen))) as *mut u16), (((&raw mut (extracted_extcap))) as *mut sDot11fIEExtCap));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"extcap not extracted\0".as_ptr()) as *const u8));
        } else {
            extcap_present = ((1 as i32)) != 0;
        }
    }
    prb_rsp_frm = (((&raw mut (*(pe_session)).probeRespFrame)) as *mut sDot11fProbeResponse);
    if extcap_present {
        lim_merge_extcap_struct((((&raw mut (*(prb_rsp_frm)).ExtCap)) as *mut sDot11fIEExtCap), (((&raw mut (extracted_extcap))) as *mut sDot11fIEExtCap), ((1 as i32)) != 0);
        populate_dot11f_bcn_prot_extcaps(mac, pe_session, (((&raw mut (*(prb_rsp_frm)).ExtCap)) as *mut sDot11fIEExtCap));
    }
    nStatus = dot11f_get_packed_probe_response_size(((mac) as *mut core::ffi::c_void), (((&raw mut (*(pe_session)).probeRespFrame)) as *mut sDot11fProbeResponse), (((&raw mut (nPayload))) as *mut u32));
    if (((nStatus) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to calculate the packed size for a Probe Response (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_probe_rsp_template_to_hal\0".as_ptr()) as *const u8), nStatus);
        nPayload = (((5272u64)) as u32);
    } else {
        if (((!(((nStatus) == ((0 as u32)))))) && ((!((((nStatus) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: There were warnings while calculating the packed size for a Probe Response (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_probe_rsp_template_to_hal\0".as_ptr()) as *const u8), nStatus);
        }
    }
    tpe_ie_buf_max_size = (((216 as u64)) as u16);
    tpe_ie_buf = ((__qdf_mem_malloc(((tpe_ie_buf_max_size) as u64), ((b"lim_send_probe_rsp_template_to_hal\0".as_ptr()) as *const u8), (((892 as i32)) as u32))) as *mut u8);
    if (!(!(tpe_ie_buf).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Malloc failed for TPE IE\0".as_ptr()) as *const u8), ((b"lim_send_probe_rsp_template_to_hal\0".as_ptr()) as *const u8));
        __qdf_mem_free(((addIE) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    next_tpe_offset = (0 as u16);
    tpe_ie_buf_cons = (0 as u16);
    '__kf_loop_1: while ((((tpe_ie_buf_cons) as i32)) < (((tpe_ie_buf_max_size) as i32))) {
        next_tpe_ie_ptr = ((((*(pe_session)).pSchBeaconFrameEnd).wrapping_offset((((next_tpe_offset) as i32)) as isize)) as *const u8);
        next_tpe_ie_len_rem = (((((((*(pe_session)).schBeaconOffsetEnd) as i32)).wrapping_sub(((next_tpe_offset) as i32)))) as u16);
        tpe_ie_ptr = wlan_get_ie_ptr_from_eid((((195 as i32)) as u8), next_tpe_ie_ptr, ((next_tpe_ie_len_rem) as i32));
        if (!(!(tpe_ie_ptr).is_null())) {
            break '__kf_loop_1;
        }
        cur_ie_len = (((((((*(tpe_ie_ptr).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16);
        if ((((cur_ie_len) as i32)) > (((((tpe_ie_buf_max_size) as i32)).wrapping_sub(((tpe_ie_buf_cons) as i32))))) {
            break '__kf_loop_1;
        }
        qdf_mem_copy((((tpe_ie_buf).wrapping_offset((((tpe_ie_buf_cons) as i32)) as isize)) as *mut core::ffi::c_void), ((tpe_ie_ptr) as *const core::ffi::c_void), ((cur_ie_len) as u32));
        { let __old = tpe_ie_buf_cons; let __nv = __old.wrapping_add(((((cur_ie_len) as i32)) as u16)); tpe_ie_buf_cons = __nv; __nv };
        next_tpe_offset = ((((((((((tpe_ie_ptr) as usize as isize).wrapping_sub(((*(pe_session)).pSchBeaconFrameEnd) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_add(((cur_ie_len) as i64)))) as u16);
    }
    mlo_ie_len = lim_get_frame_mlo_ie_len(pe_session);
    { let __old = nBytes; let __nv = __old.wrapping_add(((((((((((nPayload) as u64)).wrapping_add((24u64)))).wrapping_add(((mlo_ie_len) as u64)))).wrapping_add(((tpe_ie_buf_cons) as u64)))) as u32)); nBytes = __nv; __nv };
    if (addnIEPresent) != 0 {
        if ((((nBytes).wrapping_add(((addn_ielen) as u32)))) <= ((((512 as i32)) as u32))) {
            { let __old = nBytes; let __nv = __old.wrapping_add(((addn_ielen) as u32)); nBytes = __nv; __nv };
        } else {
            addnIEPresent = (0 as u32);
        }
    }
    if ((nBytes) > ((((512 as i32)) as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nBytes %d greater than max size\0".as_ptr()) as *const u8), ((b"lim_send_probe_rsp_template_to_hal\0".as_ptr()) as *const u8), nBytes);
        __qdf_mem_free(((addIE) as *mut core::ffi::c_void));
        __qdf_mem_free(((tpe_ie_buf) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero(((pFrame2Hal) as *mut core::ffi::c_void), nBytes);
    lim_populate_mac_header(mac, pFrame2Hal, (0 as u8), (((5 as i32)) as u8), (((&raw mut (*(pe_session)).self_mac_addr)) as *mut u8), (((&raw mut (*(pe_session)).self_mac_addr)) as *mut u8));
    pMacHdr = ((pFrame2Hal) as *mut sSirMacMgmtHdr);
    sir_copy_mac_addr((((&raw mut (*(pMacHdr)).bssId)) as *mut u8), (((&raw mut (*(pe_session)).bssId)) as *mut u8));
    nStatus = dot11f_pack_probe_response(((mac) as *mut core::ffi::c_void), (((&raw mut (*(pe_session)).probeRespFrame)) as *mut sDot11fProbeResponse), (pFrame2Hal).wrapping_offset(((24u64)) as isize), nPayload, (((&raw mut (nPayload))) as *mut u32));
    if (((nStatus) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to pack a Probe Response (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_probe_rsp_template_to_hal\0".as_ptr()) as *const u8), nStatus);
        __qdf_mem_free(((addIE) as *mut core::ffi::c_void));
        __qdf_mem_free(((tpe_ie_buf) as *mut core::ffi::c_void));
        return retCode;
    } else {
        if (((!(((nStatus) == ((0 as u32)))))) && ((!((((nStatus) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: There were warnings while packing a Probe Response (0x%08x)\0".as_ptr()) as *const u8), ((b"lim_send_probe_rsp_template_to_hal\0".as_ptr()) as *const u8), nStatus);
        }
    }
    prb_rsp_ie_ptr = ((pFrame2Hal).wrapping_offset(((24u64)) as isize)).wrapping_offset(((12 as i32)) as isize);
    prb_rsp_ie_len = ((((nPayload).wrapping_sub((((12 as i32)) as u32)))) as u16);
    prb_rsp_ie_max_len = ((((((((nBytes) as u64)).wrapping_sub((24u64)))).wrapping_sub((((12 as i32)) as u64)))) as u16);
    if lim_is_session_eht_capable(pe_session) {
        lim_populate_prb_rsp_eht_ies_from_beacon(mac, pe_session, prb_rsp_ie_ptr, (((&raw mut (prb_rsp_ie_len))) as *mut u16), prb_rsp_ie_max_len);
    }
    if (((((mlo_ie_len) as i32)) != 0) && (((((((prb_rsp_ie_len) as i32)).wrapping_add(((mlo_ie_len) as i32)))) <= (((prb_rsp_ie_max_len) as i32))))) {
        status = lim_fill_complete_mlo_ie(pe_session, mlo_ie_len, (prb_rsp_ie_ptr).wrapping_offset((((prb_rsp_ie_len) as i32)) as isize));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"assemble ml ie error\0".as_ptr()) as *const u8));
            mlo_ie_len = (0 as u16);
        }
        { let __old = prb_rsp_ie_len; let __nv = __old.wrapping_add(((((mlo_ie_len) as i32)) as u16)); prb_rsp_ie_len = __nv; __nv };
    }
    if (((((tpe_ie_buf_cons) as i32)) != 0) && (((((((prb_rsp_ie_len) as i32)).wrapping_add(((tpe_ie_buf_cons) as i32)))) <= (((prb_rsp_ie_max_len) as i32))))) {
        qdf_mem_copy((((prb_rsp_ie_ptr).wrapping_offset((((prb_rsp_ie_len) as i32)) as isize)) as *mut core::ffi::c_void), ((tpe_ie_buf) as *const core::ffi::c_void), ((tpe_ie_buf_cons) as u32));
        { let __old = prb_rsp_ie_len; let __nv = __old.wrapping_add(((((tpe_ie_buf_cons) as i32)) as u16)); prb_rsp_ie_len = __nv; __nv };
    }
    __qdf_mem_free(((tpe_ie_buf) as *mut core::ffi::c_void));
    if (((addnIEPresent) != 0) && (((((((prb_rsp_ie_len) as i32)).wrapping_add(((addn_ielen) as i32)))) <= (((prb_rsp_ie_max_len) as i32))))) {
        qdf_mem_copy((((prb_rsp_ie_ptr).wrapping_offset((((prb_rsp_ie_len) as i32)) as isize)) as *mut core::ffi::c_void), ((((((addIE).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((addn_ielen) as u32));
        { let __old = prb_rsp_ie_len; let __nv = __old.wrapping_add(((((addn_ielen) as i32)) as u16)); prb_rsp_ie_len = __nv; __nv };
    }
    __qdf_mem_free(((addIE) as *mut core::ffi::c_void));
    lim_reorder_vendor_ies(mac, prb_rsp_ie_ptr, prb_rsp_ie_len);
    nBytes = (((((36 as u64)).wrapping_add(((prb_rsp_ie_len) as u64)))) as u32);
    pprobeRespParams = ((__qdf_mem_malloc((560u64), ((b"lim_send_probe_rsp_template_to_hal\0".as_ptr()) as *const u8), (((1024 as i32)) as u32))) as *mut sSendProbeRespParams);
    if (!(!(pprobeRespParams).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for bytes %d\0".as_ptr()) as *const u8), ((b"lim_send_probe_rsp_template_to_hal\0".as_ptr()) as *const u8), nBytes);
        return retCode;
    }
    sir_copy_mac_addr((((&raw mut (*(pprobeRespParams)).bssId)) as *mut u8), (((&raw mut (*(pe_session)).bssId)) as *mut u8));
    qdf_mem_copy((((((&raw mut (*(pprobeRespParams)).probeRespTemplate)) as *mut u8)) as *mut core::ffi::c_void), ((pFrame2Hal) as *const core::ffi::c_void), nBytes);
    (*(pprobeRespParams)).probeRespTemplateLen = nBytes;
    qdf_mem_copy((((((&raw mut (*(pprobeRespParams)).ucProxyProbeReqValidIEBmap)) as *mut u32)) as *mut core::ffi::c_void), ((IeBitmap) as *const core::ffi::c_void), (((32 as u64)) as u32));
    if (((((*(pe_session)).opmode) == ((((3 as i32)) as u32)))) && ((((cfg_p2p_is_go_ignore_non_p2p_probe_req((*(mac)).psoc)) as i32)) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"GO ignore non-P2P probe req\0".as_ptr()) as *const u8));
        (*(pprobeRespParams)).go_ignore_non_p2p_probe_req = ((1 as i32)) != 0;
    }
    (msgQ).r#type = (((4222 as i32)) as u16);
    (msgQ).reserved = (0 as u16);
    (msgQ).bodyptr = ((pprobeRespParams) as *mut core::ffi::c_void);
    (msgQ).bodyval = (0 as u32);
    retCode = wma_post_ctrl_msg(mac, (((&raw mut (msgQ))) as *mut scheduler_msg));
    if (((0 as u32)) != (retCode)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FAIL bytes %d retcode[%X]\0".as_ptr()) as *const u8), ((b"lim_send_probe_rsp_template_to_hal\0".as_ptr()) as *const u8), nBytes, retCode);
        __qdf_mem_free(((pprobeRespParams) as *mut core::ffi::c_void));
    }
    return retCode;
}

// source line 1067
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_gen_timing_advert_frame(mut mac_ctx: *mut mac_context, mut self_addr: *mut u8, mut buf: *mut *mut u8, mut timestamp_offset: *mut u32, mut time_value_offset: *mut u32) -> i32 {
    let mut frame: sDot11fTimingAdvertisementFrame = core::mem::zeroed::<sDot11fTimingAdvertisementFrame>();
    let mut payload_size: u32 = 0 as u32;
    let mut buf_size: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut wildcard_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_fail: {
        frame = core::mem::zeroed::<sDot11fTimingAdvertisementFrame>();
        wildcard_bssid = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
        status = populate_dot11f_timing_advert_frame(mac_ctx, (((&raw mut (frame))) as *mut sDot11fTimingAdvertisementFrame));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error populating TA frame %x\0".as_ptr()) as *const u8), ((b"sch_gen_timing_advert_frame\0".as_ptr()) as *const u8), status);
            return qdf_status_to_os_return(status);
        }
        ret = dot11f_get_packed_timing_advertisement_frame_size(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (frame))) as *mut sDot11fTimingAdvertisementFrame), (((&raw mut (payload_size))) as *mut u32));
        if (((ret) & ((((268435456 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error getting packed frame size %x\0".as_ptr()) as *const u8), ((b"sch_gen_timing_advert_frame\0".as_ptr()) as *const u8), ret);
            return ((22 as i32)).wrapping_neg();
        }
        if (((!(((ret) == ((0 as u32)))))) && ((!((((ret) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Warning getting packed frame size\0".as_ptr()) as *const u8), ((b"sch_gen_timing_advert_frame\0".as_ptr()) as *const u8));
        }
        buf_size = (((((24u64)).wrapping_add(((payload_size) as u64)))) as u32);
        (*(buf)) = ((__qdf_mem_malloc(((buf_size) as u64), ((b"sch_gen_timing_advert_frame\0".as_ptr()) as *const u8), (((1095 as i32)) as u32))) as *mut u8);
        if (!(!((*(buf))).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        payload_size = (0 as u32);
        ret = dot11f_pack_timing_advertisement_frame(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (frame))) as *mut sDot11fTimingAdvertisementFrame), ((*(buf))).wrapping_offset(((24u64)) as isize), ((((((buf_size) as u64)).wrapping_sub((24u64)))) as u32), (((&raw mut (payload_size))) as *mut u32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"TA payload size2 = %d\0".as_ptr()) as *const u8), payload_size);
        if (((ret) & ((((268435456 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error packing frame %x\0".as_ptr()) as *const u8), ((b"sch_gen_timing_advert_frame\0".as_ptr()) as *const u8), ret);
            break '__lbl_fail;
        }
        if (((!(((ret) == ((0 as u32)))))) && ((!((((ret) & ((((268435456 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Warning packing frame\0".as_ptr()) as *const u8), ((b"sch_gen_timing_advert_frame\0".as_ptr()) as *const u8));
        }
        lim_populate_mac_header(mac_ctx, (*(buf)), (0 as u8), (((6 as i32)) as u8), (((&raw mut (wildcard_bssid).bytes)) as *mut u8), self_addr);
        (*(timestamp_offset)) = (((24u64)) as u32);
        (*(time_value_offset)) = (((34 as u64)) as u32);
        dot11f_get_packed_ie_country(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (frame).Country)) as *mut sDot11fIECountry), time_value_offset);
        { let __lp = (time_value_offset) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u32)); *__lp = __nv; __nv };
        if ((((((frame).Country).present) as i32)) == ((1 as i32))) {
            { let __lp = (time_value_offset) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((3 as i32)) as u32)); *__lp = __nv; __nv };
        }
        { let __lp = (time_value_offset) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((3 as i32)) as u32)); *__lp = __nv; __nv };
        return ((((((payload_size) as u64)).wrapping_add((24u64)))) as i32);
    } // label: fail
    __qdf_mem_free((((*(buf))) as *mut core::ffi::c_void));
    (*(buf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

