// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_eht
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_eht.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_tgt_eht_cap(mut hdd_ctx: *mut hdd_context, mut cfg: *mut wma_tgt_cfg) {
    sme_update_tgt_eht_cap((*(hdd_ctx)).mac_handle, cfg);
    ucfg_mlme_update_tgt_eht_cap((*(hdd_ctx)).psoc, cfg);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_mlo_link_id(mut beacon: *mut hdd_beacon_data, mut link_id: *mut u8, mut num_link: *mut u8) {
    let mut mlie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut cmn_info_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut link_info_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut total_len: u8 = 0 as u8;
    let mut cmn_info_len: u8 = 0 as u8;
    let mut link_info_len: u8 = 0 as u8;
    let mut link_len: u8 = 0 as u8;
    mlie = wlan_get_ext_ie_ptr_from_ext_id(((b"k\0".as_ptr()) as *const u8), (((1 as i32)) as u8), (((*(beacon)).tail) as *const u8), (((*(beacon)).tail_len) as u16));
    if !(mlie).is_null() {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"ML IE found in beacon data\0".as_ptr()) as *const u8));
        (*(num_link)) = (((1 as i32)) as u8);
        { let __old = mlie; let __nv = (__old).wrapping_offset(1); mlie = __nv; __old };
        total_len = (*({ let __old = mlie; let __nv = (__old).wrapping_offset(1); mlie = __nv; __old }));
        cmn_info_ie = (mlie).wrapping_offset(((3 as i32)) as isize);
        cmn_info_len = (*(cmn_info_ie));
        (*(link_id)) = (*(((cmn_info_ie).wrapping_offset(((1 as i32)) as isize)).wrapping_offset(((6 as i32)) as isize)));
        link_info_ie = (cmn_info_ie).wrapping_offset((((cmn_info_len) as i32)) as isize);
        link_info_len = ((((((((total_len) as i32)).wrapping_sub(((cmn_info_len) as i32)))).wrapping_sub((3 as i32)))) as u8);
        '__kf_loop_1: while ((((link_info_len) as i32)) > ((0 as i32))) {
            { let __old = link_info_ie; let __nv = (__old).wrapping_offset(1); link_info_ie = __nv; __old };
            { let __old = link_info_len; let __nv = (__old).wrapping_sub(1); link_info_len = __nv; __old };
            link_len = (*({ let __old = link_info_ie; let __nv = (__old).wrapping_offset(1); link_info_ie = __nv; __old }));
            { let __old = link_info_len; let __nv = (__old).wrapping_sub(1); link_info_len = __nv; __old };
            { let __old = link_info_ie; let __nv = __old.wrapping_offset((((link_len) as i32)) as isize); link_info_ie = __nv; __nv };
            { let __old = link_info_len; let __nv = __old.wrapping_sub(((((link_len) as i32)) as u8)); link_info_len = __nv; __nv };
            { let __lp = (num_link) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } else {
        (*(num_link)) = (0 as u8);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"ML IE not found in beacon data\0".as_ptr()) as *const u8));
    }
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_check_11be_support(mut beacon: *mut hdd_beacon_data, mut config: *mut sap_config) {
    let mut ie: *const u8 = wlan_get_ext_ie_ptr_from_ext_id(((b"l\0".as_ptr()) as *const u8), (((1 as i32)) as u8), (((*(beacon)).tail) as *const u8), (((*(beacon)).tail_len) as u16));
    if !(ie).is_null() {
        (*(config)).SapHw_mode = (((8192 as i32)) as u32);
    }
}

// source line 124
unsafe extern "C" fn hdd_update_wiphy_eht_caps_6ghz(mut hdd_ctx: *mut hdd_context, mut eht_cap: sDot11fIEeht_cap) {
    let mut band_6g: *mut ieee80211_supported_band = (*((((&raw mut (*((*(hdd_ctx)).wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset(((3 as i32)) as isize));
    let mut phy_info: *mut u8 = (((&raw mut (((*((*(hdd_ctx)).iftype_data_6g)).eht_cap).eht_cap_elem).phy_cap_info)) as *mut u8);
    let mut iftype_sta: *mut ieee80211_sband_iftype_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_sband_iftype_data);
    let mut iftype_ap: *mut ieee80211_sband_iftype_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_sband_iftype_data);
    if (((!(!(band_6g).is_null()))) || ((!(!(phy_info).is_null())))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"6ghz not supported in wiphy\0".as_ptr()) as *const u8));
        return;
    }
    (*((*(hdd_ctx)).iftype_data_6g)).types_mask = (((12 as u64)) as u16);
    (*(band_6g)).n_iftype_data = (((2 as i32)) as u16);
    (*(band_6g)).iftype_data = (((*(hdd_ctx)).iftype_data_6g) as *const ieee80211_sband_iftype_data);
    iftype_sta = (*(hdd_ctx)).iftype_data_6g;
    iftype_ap = ((*(hdd_ctx)).iftype_data_6g).wrapping_offset(((1 as i32)) as isize);
    ((*((*(hdd_ctx)).iftype_data_6g)).eht_cap).has_eht = ((eht_cap).present) != 0;
    if (((((((*((*(hdd_ctx)).iftype_data_6g)).eht_cap).has_eht) as i32)) != 0) && ((!(((*((*(hdd_ctx)).iftype_data_6g)).he_cap).has_he)))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"6 GHz HE caps not present\0".as_ptr()) as *const u8));
        ((*((*(hdd_ctx)).iftype_data_6g)).eht_cap).has_eht = ((0 as i32)) != 0;
        (*(band_6g)).n_iftype_data = (((1 as i32)) as u16);
        return;
    }
    if (sDot11fIEeht_cap::__bf_get_support_320mhz_6ghz((((&raw mut (eht_cap))) as *const sDot11fIEeht_cap))) != 0 {
        { let __lp = (((phy_info).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u8))); *__lp = __nv; __nv };
    }
    if (sDot11fIEeht_cap::__bf_get_su_beamformer((((&raw mut (eht_cap))) as *const sDot11fIEeht_cap))) != 0 {
        { let __lp = (((phy_info).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u8))); *__lp = __nv; __nv };
    }
    if (sDot11fIEeht_cap::__bf_get_su_beamformee((((&raw mut (eht_cap))) as *const sDot11fIEeht_cap))) != 0 {
        { let __lp = (((phy_info).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u8))); *__lp = __nv; __nv };
    }
    qdf_mem_copy(((iftype_ap) as *mut core::ffi::c_void), (((*(hdd_ctx)).iftype_data_6g) as *const core::ffi::c_void), (((104u64)) as u32));
    (*(iftype_sta)).types_mask = (((4 as u64)) as u16);
    (*(iftype_ap)).types_mask = (((8 as u64)) as u16);
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_wiphy_eht_cap(mut hdd_ctx: *mut hdd_context) {
    let mut eht_cap_cfg: sDot11fIEeht_cap = core::mem::zeroed::<sDot11fIEeht_cap>();
    let mut band_2g: *mut ieee80211_supported_band = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_supported_band);
    let mut band_5g: *mut ieee80211_supported_band = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_supported_band);
    let mut status: u32 = 0 as u32;
    let mut phy_info_5g: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut phy_info_2g: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut eht_capab: bool = false;
    let mut iftype_sta: *mut ieee80211_sband_iftype_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_sband_iftype_data);
    let mut iftype_ap: *mut ieee80211_sband_iftype_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_sband_iftype_data);
    '__lbl_band_6ghz: {
        '__lbl_band_5ghz: {
            band_2g = (*((((&raw mut (*((*(hdd_ctx)).wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset(((0 as i32)) as isize));
            band_5g = (*((((&raw mut (*((*(hdd_ctx)).wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset(((1 as i32)) as isize));
            phy_info_5g = (((&raw mut (((*((*(hdd_ctx)).iftype_data_5g)).eht_cap).eht_cap_elem).phy_cap_info)) as *mut u8);
            phy_info_2g = (((&raw mut (((*((*(hdd_ctx)).iftype_data_2g)).eht_cap).eht_cap_elem).phy_cap_info)) as *mut u8);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            ucfg_psoc_mlme_get_11be_capab((*(hdd_ctx)).psoc, (((&raw mut (eht_capab))) as *mut bool));
            if (!(eht_capab)) {
                return;
            }
            status = ucfg_mlme_cfg_get_eht_caps((*(hdd_ctx)).psoc, (((&raw mut (eht_cap_cfg))) as *mut sDot11fIEeht_cap));
            if (((0 as u32)) != (status)) {
                return;
            }
            if !(band_2g).is_null() {
                iftype_sta = (*(hdd_ctx)).iftype_data_2g;
                iftype_ap = ((*(hdd_ctx)).iftype_data_2g).wrapping_offset(((1 as i32)) as isize);
                (*((*(hdd_ctx)).iftype_data_2g)).types_mask = (((12 as u64)) as u16);
                (*(band_2g)).n_iftype_data = (((2 as i32)) as u16);
                (*(band_2g)).iftype_data = (((*(hdd_ctx)).iftype_data_2g) as *const ieee80211_sband_iftype_data);
                ((*((*(hdd_ctx)).iftype_data_2g)).eht_cap).has_eht = ((eht_cap_cfg).present) != 0;
                if (((((((*((*(hdd_ctx)).iftype_data_2g)).eht_cap).has_eht) as i32)) != 0) && ((!(((*((*(hdd_ctx)).iftype_data_2g)).he_cap).has_he)))) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"2.4 GHz HE caps not present\0".as_ptr()) as *const u8));
                    ((*((*(hdd_ctx)).iftype_data_2g)).eht_cap).has_eht = ((0 as i32)) != 0;
                    (*(band_2g)).n_iftype_data = (((1 as i32)) as u16);
                    break '__lbl_band_5ghz;
                }
                if (sDot11fIEeht_cap::__bf_get_su_beamformer((((&raw mut (eht_cap_cfg))) as *const sDot11fIEeht_cap))) != 0 {
                    { let __lp = (((phy_info_2g).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u8))); *__lp = __nv; __nv };
                }
                if (sDot11fIEeht_cap::__bf_get_su_beamformee((((&raw mut (eht_cap_cfg))) as *const sDot11fIEeht_cap))) != 0 {
                    { let __lp = (((phy_info_2g).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u8))); *__lp = __nv; __nv };
                }
                qdf_mem_copy(((iftype_ap) as *mut core::ffi::c_void), (((*(hdd_ctx)).iftype_data_2g) as *const core::ffi::c_void), (((104u64)) as u32));
                (*(iftype_sta)).types_mask = (((4 as u64)) as u16);
                (*(iftype_ap)).types_mask = (((8 as u64)) as u16);
            }
        } // label: band_5ghz
        if !(band_5g).is_null() {
            iftype_sta = (*(hdd_ctx)).iftype_data_5g;
            iftype_ap = ((*(hdd_ctx)).iftype_data_5g).wrapping_offset(((1 as i32)) as isize);
            (*((*(hdd_ctx)).iftype_data_5g)).types_mask = (((12 as u64)) as u16);
            (*(band_5g)).n_iftype_data = (((2 as i32)) as u16);
            (*(band_5g)).iftype_data = (((*(hdd_ctx)).iftype_data_5g) as *const ieee80211_sband_iftype_data);
            ((*((*(hdd_ctx)).iftype_data_5g)).eht_cap).has_eht = ((eht_cap_cfg).present) != 0;
            if (((((((*((*(hdd_ctx)).iftype_data_5g)).eht_cap).has_eht) as i32)) != 0) && ((!(((*((*(hdd_ctx)).iftype_data_5g)).he_cap).has_he)))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"5 GHz HE caps not present\0".as_ptr()) as *const u8));
                ((*((*(hdd_ctx)).iftype_data_5g)).eht_cap).has_eht = ((0 as i32)) != 0;
                (*(band_5g)).n_iftype_data = (((1 as i32)) as u16);
                break '__lbl_band_6ghz;
            }
            if (sDot11fIEeht_cap::__bf_get_su_beamformer((((&raw mut (eht_cap_cfg))) as *const sDot11fIEeht_cap))) != 0 {
                { let __lp = (((phy_info_5g).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u8))); *__lp = __nv; __nv };
            }
            if (sDot11fIEeht_cap::__bf_get_su_beamformee((((&raw mut (eht_cap_cfg))) as *const sDot11fIEeht_cap))) != 0 {
                { let __lp = (((phy_info_5g).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u8))); *__lp = __nv; __nv };
            }
            qdf_mem_copy(((iftype_ap) as *mut core::ffi::c_void), (((*(hdd_ctx)).iftype_data_5g) as *const core::ffi::c_void), (((104u64)) as u32));
            (*(iftype_sta)).types_mask = (((4 as u64)) as u16);
            (*(iftype_ap)).types_mask = (((8 as u64)) as u16);
        }
    } // label: band_6ghz
    hdd_update_wiphy_eht_caps_6ghz(hdd_ctx, eht_cap_cfg);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_11be_rate_code(mut adapter: *mut hdd_adapter, mut rate_code: u16) -> i32 {
    let mut preamble: u8 = (0 as u8);
    let mut nss: u8 = (0 as u8);
    let mut rix: u8 = (0 as u8);
    let mut ret: i32 = 0 as i32;
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    if (((*(adapter)).device_mode) == ((((1 as i32)) as u32))) {
        sap_config = (((&raw mut (((*((*(adapter)).deflink)).session).ap).sap_config)) as *mut sap_config);
    }
    if (!(!(sap_config).is_null())) {
        if (!(sme_is_feature_supported_by_fw((((14 as i32)) as u32)))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target does not support 11be\0".as_ptr()) as *const u8), ((b"hdd_set_11be_rate_code\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((5 as i32)).wrapping_neg();
        }
    } else {
        if (((((*(sap_config)).SapHw_mode) != ((((8192 as i32)) as u32)))) && ((((*(sap_config)).SapHw_mode) != ((((16384 as i32)) as u32))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hw mode, SAP hw_mode= 0x%x, ch_freq = %d\0".as_ptr()) as *const u8), ((b"hdd_set_11be_rate_code\0".as_ptr()) as *const u8), (*(sap_config)).SapHw_mode, (*(sap_config)).chan_freq);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((5 as i32)).wrapping_neg();
        }
    }
    if ((((((rate_code) as i32)) >> (((8 as i32)) as u32))) != ((5 as i32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input: %x\0".as_ptr()) as *const u8), ((b"hdd_set_11be_rate_code\0".as_ptr()) as *const u8), ((rate_code) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((5 as i32)).wrapping_neg();
    }
    rix = ((((((rate_code) as i32)) & ((31 as i32)))) as u8);
    preamble = ((((((rate_code) as i32)) >> (((8 as i32)) as u32))) as u8);
    nss = ((((((((((rate_code) as i32)) >> (((5 as i32)) as u32))) & ((7 as i32)))).wrapping_add((1 as i32)))) as u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"SET_11BE_RATE rate_code %d rix %d preamble %x nss %d\0".as_ptr()) as *const u8), ((rate_code) as i32), ((rix) as i32), ((preamble) as i32), ((nss) as i32));
    ret = wma_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (27 as i32), ((rate_code) as u32), (1 as i32));
    return ret;
}

// source line 334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_fill_os_eht_rateflags(mut os_rate: *mut rate_info, mut rate_flags: u32, mut dcm: u8, mut guard_interval: u32) {
    if (((rate_flags) & ((((253952 as i32)) as u32)))) != 0 {
        if (((rate_flags) & ((((131072 as i32)) as u32)))) != 0 {
            hdd_set_rate_bw(os_rate, (((6 as i32)) as u32));
        } else {
            if (((rate_flags) & ((((65536 as i32)) as u32)))) != 0 {
                hdd_set_rate_bw(os_rate, (((5 as i32)) as u32));
            } else {
                if (((rate_flags) & ((((32768 as i32)) as u32)))) != 0 {
                    hdd_set_rate_bw(os_rate, (((4 as i32)) as u32));
                } else {
                    if (((rate_flags) & ((((16384 as i32)) as u32)))) != 0 {
                        hdd_set_rate_bw(os_rate, (((3 as i32)) as u32));
                    }
                }
            }
        }
        { let __lp = ((&raw mut (*(os_rate)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u16))); *__lp = __nv; __nv };
    }
}

// source line 358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_refill_os_eht_rateflags(mut os_rate: *mut rate_info, mut preamble: u8) {
    if ((((preamble) as i32)) == ((5 as i32))) {
        { let __lp = ((&raw mut (*(os_rate)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u16))); *__lp = __nv; __nv };
    }
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_refill_os_eht_bw(mut os_rate: *mut rate_info, mut bw: u32) {
    if ((bw) == ((((4 as i32)) as u32))) {
        (*(os_rate)).bw = (((7 as i32)) as u8);
    } else {
        (*(os_rate)).bw = (0 as u8);
    }
}

