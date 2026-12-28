// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_cfr
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_cfr.c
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
    #[unsafe(no_mangle)]
    pub static cfr_config_policy: [nla_policy; 29] = unsafe { { let mut __init: [nla_policy; 29] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[1].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[1], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[1], (((6 as i32)) as i16));
__init[2].r#type = (((6 as i32)) as u8);
__init[3].r#type = (((1 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((1 as i32)) as u8);
__init[7].r#type = (((1 as i32)) as u8);
__init[6].r#type = (((6 as i32)) as u8);
__init[8].r#type = (((3 as i32)) as u8);
__init[9].r#type = (((3 as i32)) as u8);
__init[10].r#type = (((3 as i32)) as u8);
__init[11].r#type = (((3 as i32)) as u8);
__init[12].r#type = (((4 as i32)) as u8);
__init[13].r#type = (((3 as i32)) as u8);
__init[14].r#type = (((8 as i32)) as u8);
__init[15].r#type = (((8 as i32)) as u8);
__init[16].r#type = (((3 as i32)) as u8);
__init[17].r#type = (((11 as i32)) as u8);
__init[17].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[17], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[17], (((6 as i32)) as i16));
__init[18].r#type = (((11 as i32)) as u8);
__init[18].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[18], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[18], (((6 as i32)) as i16));
__init[19].r#type = (((11 as i32)) as u8);
__init[19].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[19], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[19], (((6 as i32)) as i16));
__init[20].r#type = (((11 as i32)) as u8);
__init[20].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[20], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[20], (((6 as i32)) as i16));
__init[21].r#type = (((3 as i32)) as u8);
__init[22].r#type = (((3 as i32)) as u8);
__init[23].r#type = (((3 as i32)) as u8);
__init[24].r#type = (((3 as i32)) as u8);
__init[25].r#type = (((3 as i32)) as u8);
__init[26].r#type = (((1 as i32)) as u8);
__init[27].r#type = (((3 as i32)) as u8);
__init } };
}
pub use __globals::cfr_config_policy;

// source line 84
unsafe extern "C" fn wlan_hdd_transport_mode_cfg(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut pid: u32, mut tx_mode: u32) {
    let mut pa: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to %s transport mode cb for cfr, pdev is NULL for vdev id %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_transport_mode_cfg\0".as_ptr()) as *const u8), (if (tx_mode) != 0 { ((b"register\0".as_ptr()) as *mut u8) } else { ((b"deregister\0".as_ptr()) as *mut u8) }), ((vdev_id) as i32));
        return;
    }
    pa = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pa).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr private obj is NULL for vdev id %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_transport_mode_cfg\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    ((*(pa)).nl_cb).vdev_id = vdev_id;
    ((*(pa)).nl_cb).pid = pid;
    if ((tx_mode) == ((((1 as i32)) as u32))) {
        ((*(pa)).nl_cb).cfr_nl_cb = Some(hdd_cfr_data_send_nl_event);
    } else {
        ((*(pa)).nl_cb).cfr_nl_cb = (Option::<unsafe extern "C" fn(u8, u32, *const core::ffi::c_void, u32)>::None);
    }
}

// source line 112
unsafe extern "C" fn wlan_cfg80211_cfr_set_group_config(mut vdev: *mut wlan_objmgr_vdev, mut tb: *mut *mut nlattr) -> u32 {
    let mut params: cfr_wlanconfig_param = { let mut __init: cfr_wlanconfig_param = core::mem::zeroed();
__init.bandwidth = (0 as u32);
__init };
    if !((*(tb).wrapping_offset(((16 as i32)) as isize))).is_null() {
        cfr_wlanconfig_param::__bf_set_grp_id((((&raw mut (params))) as *mut cfr_wlanconfig_param), nla_get_u32((((*(tb).wrapping_offset(((16 as i32)) as isize))) as *const nlattr)));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"group_id %d\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_grp_id((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32));
    }
    if ((((cfr_wlanconfig_param::__bf_get_grp_id((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32)) >= ((16 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid group id\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_cfr_set_group_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if !((*(tb).wrapping_offset(((17 as i32)) as isize))).is_null() {
        nla_memcpy((((((((((&raw mut (params).ta)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(tb).wrapping_offset(((17 as i32)) as isize))) as *const nlattr), (6 as i32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"ta %pM\0".as_ptr()) as *const u8), (((((((&raw mut (params).ta)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    }
    if !((*(tb).wrapping_offset(((19 as i32)) as isize))).is_null() {
        nla_memcpy((((((((((&raw mut (params).ta_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(tb).wrapping_offset(((19 as i32)) as isize))) as *const nlattr), (6 as i32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"ta_mask %pM\0".as_ptr()) as *const u8), (((((((&raw mut (params).ta_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    }
    if !((*(tb).wrapping_offset(((18 as i32)) as isize))).is_null() {
        nla_memcpy((((((((((&raw mut (params).ra)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(tb).wrapping_offset(((18 as i32)) as isize))) as *const nlattr), (6 as i32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"ra %pM\0".as_ptr()) as *const u8), (((((((&raw mut (params).ra)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    }
    if !((*(tb).wrapping_offset(((20 as i32)) as isize))).is_null() {
        nla_memcpy((((((((((&raw mut (params).ra_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(tb).wrapping_offset(((20 as i32)) as isize))) as *const nlattr), (6 as i32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"ra_mask %pM\0".as_ptr()) as *const u8), (((((((&raw mut (params).ra_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    }
    if (((((((!(qdf_is_macaddr_zero((((((((&raw mut (params).ta)) as *mut [u8; 6])) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))) || ((!(qdf_is_macaddr_zero((((((((&raw mut (params).ra)) as *mut [u8; 6])) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))))) || ((!(qdf_is_macaddr_zero((((((((&raw mut (params).ta_mask)) as *mut [u8; 6])) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))))) || ((!(qdf_is_macaddr_zero((((((((&raw mut (params).ra_mask)) as *mut [u8; 6])) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"set tara config\0".as_ptr()) as *const u8));
        ucfg_cfr_set_tara_config(vdev, (((&raw mut (params))) as *mut cfr_wlanconfig_param));
    }
    cfr_wlanconfig_param::__bf_set_nss((((&raw mut (params))) as *mut cfr_wlanconfig_param), (((255 as i32)) as u32));
    if !((*(tb).wrapping_offset(((21 as i32)) as isize))).is_null() {
        cfr_wlanconfig_param::__bf_set_nss((((&raw mut (params))) as *mut cfr_wlanconfig_param), nla_get_u32((((*(tb).wrapping_offset(((21 as i32)) as isize))) as *const nlattr)));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"nss %d\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_nss((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32));
    }
    cfr_wlanconfig_param::__bf_set_bw((((&raw mut (params))) as *mut cfr_wlanconfig_param), (((15 as i32)) as u32));
    if !((*(tb).wrapping_offset(((22 as i32)) as isize))).is_null() {
        cfr_wlanconfig_param::__bf_set_bw((((&raw mut (params))) as *mut cfr_wlanconfig_param), nla_get_u32((((*(tb).wrapping_offset(((22 as i32)) as isize))) as *const nlattr)));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"bw %d\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_bw((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32));
    }
    if (((((cfr_wlanconfig_param::__bf_get_nss((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32)) != 0) || ((((cfr_wlanconfig_param::__bf_get_bw((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32)) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"set bw nss\0".as_ptr()) as *const u8));
        ucfg_cfr_set_bw_nss(vdev, (((&raw mut (params))) as *mut cfr_wlanconfig_param));
    }
    if !((*(tb).wrapping_offset(((23 as i32)) as isize))).is_null() {
        cfr_wlanconfig_param::__bf_set_expected_mgmt_subtype((((&raw mut (params))) as *mut cfr_wlanconfig_param), nla_get_u32((((*(tb).wrapping_offset(((23 as i32)) as isize))) as *const nlattr)));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"expected_mgmt_subtype %d(%x)\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_expected_mgmt_subtype((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32), ((cfr_wlanconfig_param::__bf_get_expected_mgmt_subtype((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32));
    }
    if !((*(tb).wrapping_offset(((24 as i32)) as isize))).is_null() {
        cfr_wlanconfig_param::__bf_set_expected_ctrl_subtype((((&raw mut (params))) as *mut cfr_wlanconfig_param), nla_get_u32((((*(tb).wrapping_offset(((24 as i32)) as isize))) as *const nlattr)));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"expected_mgmt_subtype %d(%x)\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_expected_ctrl_subtype((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32), ((cfr_wlanconfig_param::__bf_get_expected_ctrl_subtype((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32));
    }
    if !((*(tb).wrapping_offset(((25 as i32)) as isize))).is_null() {
        cfr_wlanconfig_param::__bf_set_expected_data_subtype((((&raw mut (params))) as *mut cfr_wlanconfig_param), nla_get_u32((((*(tb).wrapping_offset(((25 as i32)) as isize))) as *const nlattr)));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"expected_mgmt_subtype %d(%x)\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_expected_data_subtype((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32), ((cfr_wlanconfig_param::__bf_get_expected_data_subtype((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32));
    }
    if (((((!((cfr_wlanconfig_param::__bf_get_expected_mgmt_subtype((((&raw mut (params))) as *const cfr_wlanconfig_param))) != 0))) || ((!((cfr_wlanconfig_param::__bf_get_expected_ctrl_subtype((((&raw mut (params))) as *const cfr_wlanconfig_param))) != 0))))) || ((!((cfr_wlanconfig_param::__bf_get_expected_data_subtype((((&raw mut (params))) as *const cfr_wlanconfig_param))) != 0)))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"set frame type\0".as_ptr()) as *const u8));
        ucfg_cfr_set_frame_type_subtype(vdev, (((&raw mut (params))) as *mut cfr_wlanconfig_param));
    }
    return (0 as u32);
}

// source line 221
unsafe extern "C" fn convert_vendor_cfr_capture_type(mut r#type: u32) -> u32 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid capture type\0".as_ptr()) as *const u8), ((b"convert_vendor_cfr_capture_type\0".as_ptr()) as *const u8));
            return (((6 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 242
unsafe extern "C" fn wlan_cfg80211_cfr_set_config(mut vdev: *mut wlan_objmgr_vdev, mut tb: *mut *mut nlattr) -> i32 {
    let mut group: [*mut nlattr; 29] = core::mem::zeroed::<[*mut nlattr; 29]>();
    let mut group_list: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut params: cfr_wlanconfig_param = { let mut __init: cfr_wlanconfig_param = core::mem::zeroed();
__init.bandwidth = (0 as u32);
__init };
    let mut r#type: u32 = 0 as u32;
    let mut vendor_capture_type: u32 = 0 as u32;
    let mut rem: i32 = (0 as i32);
    let mut maxtype: i32 = 0 as i32;
    let mut attr: i32 = 0 as i32;
    let mut ul_mu_user_mask: u64 = (0 as u64);
    if !((*(tb).wrapping_offset(((9 as i32)) as isize))).is_null() {
        cfr_wlanconfig_param::__bf_set_cap_dur((((&raw mut (params))) as *mut cfr_wlanconfig_param), nla_get_u32((((*(tb).wrapping_offset(((9 as i32)) as isize))) as *const nlattr)));
        ucfg_cfr_set_capture_duration(vdev, (((&raw mut (params))) as *mut cfr_wlanconfig_param));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"params.cap_dur %d\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_cap_dur((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32));
    }
    if !((*(tb).wrapping_offset(((10 as i32)) as isize))).is_null() {
        cfr_wlanconfig_param::__bf_set_cap_intvl((((&raw mut (params))) as *mut cfr_wlanconfig_param), nla_get_u32((((*(tb).wrapping_offset(((10 as i32)) as isize))) as *const nlattr)));
        ucfg_cfr_set_capture_interval(vdev, (((&raw mut (params))) as *mut cfr_wlanconfig_param));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"params.cap_intvl %d\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_cap_intvl((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32));
    }
    if !((*(tb).wrapping_offset(((11 as i32)) as isize))).is_null() {
        vendor_capture_type = nla_get_u32((((*(tb).wrapping_offset(((11 as i32)) as isize))) as *const nlattr));
        if ((((vendor_capture_type) < ((0 as u32)))) || (((vendor_capture_type) > ((((4 as i32)) as u32))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid capture type %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_cfr_set_config\0".as_ptr()) as *const u8), vendor_capture_type);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        }
        r#type = convert_vendor_cfr_capture_type(vendor_capture_type);
        ucfg_cfr_set_rcc_mode(vdev, r#type, (((1 as i32)) as u8));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"type %d\0".as_ptr()) as *const u8), r#type);
    }
    if !((*(tb).wrapping_offset(((12 as i32)) as isize))).is_null() {
        ul_mu_user_mask = nla_get_u64((((*(tb).wrapping_offset(((12 as i32)) as isize))) as *const nlattr));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"ul_mu_user_mask_lower %d\0".as_ptr()) as *const u8), (params).ul_mu_user_mask_lower);
    }
    if (ul_mu_user_mask) != 0 {
        (params).ul_mu_user_mask_lower = ((((ul_mu_user_mask) & ((((4294967295 as u32)) as u64)))) as u32);
        (params).ul_mu_user_mask_lower = ((((ul_mu_user_mask) >> (((32 as i32)) as u32))) as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"set ul mu user mask\0".as_ptr()) as *const u8));
        ucfg_cfr_set_ul_mu_user_mask(vdev, (((&raw mut (params))) as *mut cfr_wlanconfig_param));
    }
    if !((*(tb).wrapping_offset(((13 as i32)) as isize))).is_null() {
        cfr_wlanconfig_param::__bf_set_freeze_tlv_delay_cnt_thr((((&raw mut (params))) as *mut cfr_wlanconfig_param), nla_get_u32((((*(tb).wrapping_offset(((13 as i32)) as isize))) as *const nlattr)));
        if (cfr_wlanconfig_param::__bf_get_freeze_tlv_delay_cnt_thr((((&raw mut (params))) as *const cfr_wlanconfig_param))) != 0 {
            cfr_wlanconfig_param::__bf_set_freeze_tlv_delay_cnt_en((((&raw mut (params))) as *mut cfr_wlanconfig_param), (((1 as i32)) as u32));
            ucfg_cfr_set_freeze_tlv_delay_cnt(vdev, (((&raw mut (params))) as *mut cfr_wlanconfig_param));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"freeze_tlv_delay_cnt_thr %d\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_freeze_tlv_delay_cnt_thr((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32));
        }
    }
    if !((*(tb).wrapping_offset(((14 as i32)) as isize))).is_null() {
        maxtype = (28 as i32);
        attr = (14 as i32);
        {
            { { let __v: *mut nlattr = ((nla_data((((*(tb).wrapping_offset((attr) as isize))) as *const nlattr))) as *mut nlattr); group_list = __v; __v }; { let __v: i32 = ((nla_len((((*(tb).wrapping_offset((attr) as isize))) as *const nlattr))) as i32); rem = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut nlattr = nla_next(((group_list) as *const nlattr), (((&raw mut (rem))) as *mut i32)); group_list = __v; __v }; }
                if !((nla_ok(((group_list) as *const nlattr), rem)) != 0) { break '__kf_loop_1; }
                if (wlan_cfg80211_nla_parse((((&raw mut (group))) as *mut *mut nlattr), maxtype, ((nla_data(((group_list) as *const nlattr))) as *const nlattr), ((nla_len(((group_list) as *const nlattr))) as i32), (((&raw const (cfr_config_policy))) as *const nla_policy))) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_parse failed for cfr config group\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_cfr_set_config\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                wlan_cfg80211_cfr_set_group_config(vdev, (((&raw mut (group))) as *mut *mut nlattr));
            }
        }
    }
    if !((*(tb).wrapping_offset(((26 as i32)) as isize))).is_null() {
        let mut transport_mode: u8 = (((255 as i32)) as u8);
        let mut pid: u32 = (0 as u32);
        if !((*(tb).wrapping_offset(((27 as i32)) as isize))).is_null() {
            pid = nla_get_u32((((*(tb).wrapping_offset(((27 as i32)) as isize))) as *const nlattr));
        } else {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"No PID received\0".as_ptr()) as *const u8));
        }
        transport_mode = nla_get_u8((((*(tb).wrapping_offset(((26 as i32)) as isize))) as *const nlattr));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"tx mode attr %d, pid %d\0".as_ptr()) as *const u8), ((transport_mode) as i32), pid);
        if ((((((transport_mode) as i32)) == ((0 as i32)))) || (((((transport_mode) as i32)) == ((1 as i32))))) {
            wlan_hdd_transport_mode_cfg(((*(vdev)).vdev_objmgr).wlan_pdev, ((*(vdev)).vdev_objmgr).vdev_id, pid, ((transport_mode) as u32));
        } else {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"invalid transport mode %d for vdev id %d\0".as_ptr()) as *const u8), ((transport_mode) as i32), ((((*(vdev)).vdev_objmgr).vdev_id) as i32));
        }
    }
    return (0 as i32);
}

// source line 353
unsafe extern "C" fn hdd_stop_enh_cfr(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    if (!(ucfg_cfr_get_rcc_enabled(vdev))) {
        return (0 as u32);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"cleanup rcc mode\0".as_ptr()) as *const u8));
    wlan_objmgr_vdev_try_get_ref(vdev, (((48 as i32)) as u32));
    ucfg_cfr_set_rcc_mode(vdev, (((6 as i32)) as u32), (0 as u8));
    ucfg_cfr_subscribe_ppdu_desc(wlan_vdev_get_pdev(vdev), ((0 as i32)) != 0);
    ucfg_cfr_committed_rcc_config(vdev);
    ucfg_cfr_stop_indication(vdev);
    ucfg_cfr_suspend(wlan_vdev_get_pdev(vdev));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"stop indication done\0".as_ptr()) as *const u8));
    wlan_objmgr_vdev_release_ref(vdev, (((48 as i32)) as u32));
    return (0 as u32);
}

// source line 372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cfr_disconnect(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return hdd_stop_enh_cfr(vdev);
}

// source line 378
unsafe extern "C" fn wlan_cfg80211_peer_enh_cfr_capture(mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> i32 {
    let mut params: cfr_wlanconfig_param = core::mem::zeroed::<cfr_wlanconfig_param>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_start_capture: bool = false;
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        params = { let mut __init: cfr_wlanconfig_param = core::mem::zeroed();
__init.bandwidth = (0 as u32);
__init };
        is_start_capture = ((0 as i32)) != 0;
        ret = (0 as i32);
        if !((*(tb).wrapping_offset(((2 as i32)) as isize))).is_null() {
            is_start_capture = (nla_get_flag((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) != 0;
        }
        if (((((is_start_capture) as i32)) != 0) && ((!(!((*(tb).wrapping_offset(((8 as i32)) as isize))).is_null())))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid group bitmap\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_peer_enh_cfr_capture\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((48 as i32)) as u32), ((b"wlan_cfg80211_peer_enh_cfr_capture\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_peer_enh_cfr_capture\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if is_start_capture {
            ret = wlan_cfg80211_cfr_set_config(vdev, tb);
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set config failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_peer_enh_cfr_capture\0".as_ptr()) as *const u8));
                break '__lbl_out;
            }
            cfr_wlanconfig_param::__bf_set_en_cfg((((&raw mut (params))) as *mut cfr_wlanconfig_param), nla_get_u32((((*(tb).wrapping_offset(((8 as i32)) as isize))) as *const nlattr)));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"params.en_cfg %d\0".as_ptr()) as *const u8), ((cfr_wlanconfig_param::__bf_get_en_cfg((((&raw mut (params))) as *const cfr_wlanconfig_param))) as i32));
            ucfg_cfr_set_en_bitmap(vdev, (((&raw mut (params))) as *mut cfr_wlanconfig_param));
            ucfg_cfr_resume(wlan_vdev_get_pdev(vdev));
            ucfg_cfr_subscribe_ppdu_desc(wlan_vdev_get_pdev(vdev), ((1 as i32)) != 0);
            ucfg_cfr_committed_rcc_config(vdev);
        } else {
            hdd_stop_enh_cfr(vdev);
        }
    } // label: out
    __hdd_objmgr_put_vdev_by_user(vdev, (((48 as i32)) as u32), ((b"wlan_cfg80211_peer_enh_cfr_capture\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 667
unsafe extern "C" fn wlan_cfg80211_peer_cfr_capture_cfg_adrastea(mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> u32 {
    return (((11 as i32)) as u32);
}

// source line 675
unsafe extern "C" fn wlan_cfg80211_peer_cfr_capture_cfg(mut wiphy: *mut wiphy, mut adapter: *mut hdd_adapter, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 29] = core::mem::zeroed::<[*mut nlattr; 29]>();
    let mut version: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (28 as i32), ((data) as *const nlattr), data_len, (((&raw const (cfr_config_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_peer_cfr_capture_cfg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))).is_null() {
        version = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))) as *const nlattr));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"version %d\0".as_ptr()) as *const u8), ((version) as i32));
        if ((((version) as i32)) == ((1 as i32))) {
            status = wlan_cfg80211_peer_cfr_capture_cfg_adrastea(adapter, (((&raw mut (tb))) as *mut *mut nlattr));
            return qdf_status_to_os_return(status);
        } else {
            if ((((version) as i32)) != ((2 as i32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unsupported version\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_peer_cfr_capture_cfg\0".as_ptr()) as *const u8));
                return ((14 as i32)).wrapping_neg();
            }
        }
    }
    return wlan_cfg80211_peer_enh_cfr_capture(adapter, (((&raw mut (tb))) as *mut *mut nlattr));
}

// source line 711
unsafe extern "C" fn __wlan_hdd_cfg80211_peer_cfr_capture_cfg(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ll_lt_sap_vdev_id: u8 = 0 as u8;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_peer_cfr_capture_cfg\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_peer_cfr_capture_cfg\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_peer_cfr_capture_cfg\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    ll_lt_sap_vdev_id = wlan_policy_mgr_get_ll_lt_sap_vdev_id((*(hdd_ctx)).psoc);
    if ((((ll_lt_sap_vdev_id) as i32)) != ((255 as i32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: LL_LT_SAP vdev %d present, cfr cmd not allowed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_peer_cfr_capture_cfg\0".as_ptr()) as *const u8), ((ll_lt_sap_vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    wlan_cfg80211_peer_cfr_capture_cfg(wiphy, adapter, data, data_len);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_peer_cfr_capture_cfg(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_peer_cfr_capture_cfg\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_peer_cfr_capture_cfg(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_peer_cfr_capture_cfg\0".as_ptr()) as *const u8));
    return errno;
}

