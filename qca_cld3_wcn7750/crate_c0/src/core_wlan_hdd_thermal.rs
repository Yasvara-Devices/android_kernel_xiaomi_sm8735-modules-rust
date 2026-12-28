// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_thermal
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_thermal.c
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
    pub static wlan_hdd_thermal_mitigation_policy: [nla_policy; 5] = unsafe { { let mut __init: [nla_policy; 5] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((8 as i32)) as u8);
__init } };
}
pub use __globals::wlan_hdd_thermal_mitigation_policy;

// source line 67
unsafe extern "C" fn hdd_convert_monitor_id_to_wmi_monitor_id(mut monitor_id: u32) -> u32 {
    match ((monitor_id) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_thermal_fill_clientid_priority(mut hdd_ctx: *mut hdd_context, mut mon_id: u8, mut priority_apps: u8, mut priority_wpps: u8, mut params: *mut thermal_mitigation_params) {
    if (*(hdd_ctx)).multi_client_thermal_mitigation {
        if ((((mon_id) as i32)) == ((1 as i32))) {
            (*(params)).priority = priority_apps;
            (*(params)).client_id = hdd_convert_monitor_id_to_wmi_monitor_id((((1 as i32)) as u32));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Thermal client:%d priority_apps: %d\0".as_ptr()) as *const u8), ((mon_id) as i32), ((priority_apps) as i32));
        } else {
            if ((((mon_id) as i32)) == ((2 as i32))) {
                (*(params)).priority = priority_wpps;
                (*(params)).client_id = hdd_convert_monitor_id_to_wmi_monitor_id((((2 as i32)) as u32));
                ((*((((&raw mut (*(params)).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).dcoffpercent = (((50 as i32)) as u32);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Thermal client:%d priority_wpps: %d\0".as_ptr()) as *const u8), ((mon_id) as i32), ((priority_wpps) as i32));
            }
        }
    }
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_send_thermal_mitigation_val(mut hdd_ctx: *mut hdd_context, mut level: u32, mut mon_id: u8) -> u32 {
    let mut dc: u32 = 0 as u32;
    let mut dc_off_percent: u32 = 0 as u32;
    let mut prio: u32 = (0 as u32);
    let mut target_temp: u32 = (0 as u32);
    let mut thermal_temp: wlan_fwol_thermal_temp = { let mut __init: wlan_fwol_thermal_temp = core::mem::zeroed();
__init.thermal_mitigation_enable = ((0 as i32)) != 0;
__init };
    let mut status: u32 = (0 as u32);
    let mut enable: bool = ((1 as i32)) != 0;
    let mut therm_cfg_params: thermal_mitigation_params = { let mut __init: thermal_mitigation_params = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    status = ucfg_fwol_get_thermal_temp((*(hdd_ctx)).psoc, (((&raw mut (thermal_temp))) as *mut wlan_fwol_thermal_temp));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol thermal obj\0".as_ptr()) as *const u8), ((b"hdd_send_thermal_mitigation_val\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return status;
    }
    match ((level) as i128) {
        5 => '__kf_sw_1: {
            dc_off_percent = (*((((&raw mut (thermal_temp).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((5 as i32)) as isize));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dc_off_percent = (*((((&raw mut (thermal_temp).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((4 as i32)) as isize));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dc_off_percent = (*((((&raw mut (thermal_temp).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dc_off_percent = (*((((&raw mut (thermal_temp).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            dc_off_percent = (*((((&raw mut (thermal_temp).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            enable = ((0 as i32)) != 0;
            dc_off_percent = (*((((&raw mut (thermal_temp).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid thermal state\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        },
    }
    dc = (((thermal_temp).thermal_sampling_time) as u32);
    (therm_cfg_params).enable = ((enable) as u32);
    (therm_cfg_params).dc = dc;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).dcoffpercent = dc_off_percent;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).priority = prio;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).tmplwm = target_temp;
    (therm_cfg_params).num_thermal_conf = (((1 as i32)) as u8);
    (therm_cfg_params).pdev_id = (0 as u32);
    hdd_thermal_fill_clientid_priority(hdd_ctx, mon_id, (thermal_temp).priority_apps, (thermal_temp).priority_wpps, (((&raw mut (therm_cfg_params))) as *mut thermal_mitigation_params));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"dc %d dc_off_per %d\0".as_ptr()) as *const u8), dc, dc_off_percent);
    status = sme_set_thermal_throttle_cfg((*(hdd_ctx)).mac_handle, (((&raw mut (therm_cfg_params))) as *mut thermal_mitigation_params));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set throttle configuration %d\0".as_ptr()) as *const u8), ((b"hdd_send_thermal_mitigation_val\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    } else {
        (*(hdd_ctx)).dutycycle_off_percent = ((dc_off_percent) as u8);
    }
    return status;
}

// source line 200
unsafe extern "C" fn wlan_hdd_send_ddr_bw_mitigation_level(mut hdd_ctx: *mut hdd_context, mut level: u32, mut mon_id: u8) -> u32 {
    let mut dc_off_percent: u32 = 0 as u32;
    let mut prio: u32 = (0 as u32);
    let mut target_temp: u32 = (0 as u32);
    let mut bwm_config: wlan_fwol_bwm_params = { let mut __init: wlan_fwol_bwm_params = core::mem::zeroed();
__init.bw_mitigation_enable = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    let mut enable: bool = ((1 as i32)) != 0;
    let mut therm_cfg_params: thermal_mitigation_params = { let mut __init: thermal_mitigation_params = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    status = ucfg_fwol_get_ddr_bwm_config((*(hdd_ctx)).psoc, (((&raw mut (bwm_config))) as *mut wlan_fwol_bwm_params));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol thermal obj\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_ddr_bw_mitigation_level\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return status;
    }
    if (!((bwm_config).bw_mitigation_enable)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"BW Mitigation feature is disabled via INI\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    match ((level) as i128) {
        5 => '__kf_sw_1: {
            dc_off_percent = (*((((&raw mut (bwm_config).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((5 as i32)) as isize));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            dc_off_percent = (*((((&raw mut (bwm_config).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((4 as i32)) as isize));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dc_off_percent = (*((((&raw mut (bwm_config).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dc_off_percent = (*((((&raw mut (bwm_config).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            dc_off_percent = (*((((&raw mut (bwm_config).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            enable = ((0 as i32)) != 0;
            dc_off_percent = (*((((&raw mut (bwm_config).throttle_dutycycle_level)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid bw mitigation state\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        },
    }
    (therm_cfg_params).enable = ((enable) as u32);
    (therm_cfg_params).dc = (((bwm_config).bw_sampling_time) as u32);
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).dcoffpercent = dc_off_percent;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).priority = prio;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).tmplwm = target_temp;
    (therm_cfg_params).num_thermal_conf = (((1 as i32)) as u8);
    (therm_cfg_params).pdev_id = (0 as u32);
    (therm_cfg_params).priority = (bwm_config).priority_bwm;
    (therm_cfg_params).client_id = hdd_convert_monitor_id_to_wmi_monitor_id((((3 as i32)) as u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"sampling_time %d dc_off_per %d\0".as_ptr()) as *const u8), (((bwm_config).bw_sampling_time) as i32), dc_off_percent);
    status = sme_set_thermal_throttle_cfg((*(hdd_ctx)).mac_handle, (((&raw mut (therm_cfg_params))) as *mut thermal_mitigation_params));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set throttle configuration %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_ddr_bw_mitigation_level\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    } else {
        (*(hdd_ctx)).bwm_dutycycle_off_percent = ((dc_off_percent) as u8);
    }
    return (0 as u32);
}

// source line 286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_send_ddr_bw_mitigation_level(mut hdd_ctx: *mut hdd_context, mut level: u32, mut mon_id: u8) -> u32 {
    return wlan_hdd_send_ddr_bw_mitigation_level(hdd_ctx, level, mon_id);
}

// source line 301
unsafe extern "C" fn convert_level_to_vendor_thermal_level(mut level: u32) -> u32 {
    if ((level) == ((0 as u32))) {
        return (0 as u32);
    } else {
        if ((level) == ((((1 as i32)) as u32))) {
            return (((2 as i32)) as u32);
        } else {
            if ((level) == ((((2 as i32)) as u32))) {
                return (((4 as i32)) as u32);
            } else {
                return (((5 as i32)) as u32);
            }
        }
    }
    0 as u32
}

// source line 321
unsafe extern "C" fn hdd_get_curr_thermal_throttle_level_val(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut reply_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut data_len: u32 = 0 as u32;
    let mut level: u32 = (0 as u32);
    let mut vendor_level: u32 = 0 as u32;
    let mut status: u32 = ucfg_fwol_thermal_get_target_level((*(hdd_ctx)).psoc, (((&raw mut (level))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_thermal level: fail get target level\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_throttle_level_val\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vendor_level = convert_level_to_vendor_thermal_level(level);
    data_len = (((((((16 as u64)) as i32)).wrapping_add(nla_total_size((((4u64)) as i32))))) as u32);
    reply_skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((data_len) as i32));
    if (!(!(reply_skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_thermal level: buffer alloc fail\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_throttle_level_val\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    if (nla_put_u32(reply_skb, (2 as i32), vendor_level)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_thermal level: nla put fail\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_throttle_level_val\0".as_ptr()) as *const u8));
        kfree_skb(reply_skb);
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"get_thermal level: %d vendor level %d\0".as_ptr()) as *const u8), level, vendor_level);
    return cfg80211_vendor_cmd_reply(reply_skb);
}

// source line 364
unsafe extern "C" fn hdd_get_curr_thermal_temperature_val(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) -> i32 {
    let mut reply_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: i32 = 0 as i32;
    let mut data_len: u32 = 0 as u32;
    let mut temperature: i32 = (0 as i32);
    ret = wlan_hdd_get_temperature(adapter, (((&raw mut (temperature))) as *mut i32));
    if (ret) != 0 {
        return ret;
    }
    data_len = (((((((16 as u64)) as i32)).wrapping_add(nla_total_size((((4u64)) as i32))))) as u32);
    reply_skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((data_len) as i32));
    if (!(!(reply_skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_thermal temperature: buffer alloc fail\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_temperature_val\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    if (nla_put_u32(reply_skb, (1 as i32), ((temperature) as u32))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_thermal temperature: nla put fail\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_temperature_val\0".as_ptr()) as *const u8));
        kfree_skb(reply_skb);
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"get_thermal temperature: %d\0".as_ptr()) as *const u8), temperature);
    return cfg80211_vendor_cmd_reply(reply_skb);
}

// source line 396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_send_get_thermal_stats_cmd(mut hdd_ctx: *mut hdd_context, mut request_type: u32, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut thermal_throttle_info)>, mut context: *mut core::ffi::c_void) -> u32 {
    let mut ret: i32 = 0 as i32;
    if (!(!((*(hdd_ctx)).psoc).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL pointer for psoc\0".as_ptr()) as *const u8), ((b"hdd_send_get_thermal_stats_cmd\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    ret = os_if_fwol_get_thermal_stats_req((*(hdd_ctx)).psoc, request_type, callback, context);
    if (ret) != 0 {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 427
unsafe extern "C" fn hdd_get_thermal_stats_cb(mut context: *mut core::ffi::c_void, mut response: *mut thermal_throttle_info) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut thermal_throttle_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut thermal_throttle_info);
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_get_thermal_stats_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut thermal_throttle_info);
    qdf_mem_copy(((r#priv) as *mut core::ffi::c_void), ((response) as *const core::ffi::c_void), (((116u64)) as u32));
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 460
unsafe extern "C" fn hdd_get_curr_thermal_stats_val(mut wiphy: *mut wiphy, mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: u8 = 0 as u8;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut skb_len: i32 = 0 as i32;
    let mut r#priv: *mut thermal_throttle_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut thermal_throttle_info);
    let mut get_tt_stats: *mut thermal_throttle_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut thermal_throttle_info);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut therm_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut tt_levels: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((116u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init.dealloc = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
__init } };
    '__lbl_completed: {
        '__lbl_nla_failed: {
            ret = (0 as i32);
            i = (0 as u8);
            request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
            skb_len = (0 as i32);
            get_tt_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut thermal_throttle_info);
            skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            if (*(hdd_ctx)).is_therm_stats_in_progress {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: request already in progress\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_stats_val\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
            if (!(!(request).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: request allocation failure\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_stats_val\0".as_ptr()) as *const u8));
                return ((12 as i32)).wrapping_neg();
            }
            cookie = osif_request_cookie(request);
            (*(hdd_ctx)).is_therm_stats_in_progress = ((1 as i32)) != 0;
            ret = ((hdd_send_get_thermal_stats_cmd(hdd_ctx, (((2 as i32)) as u32), Some(hdd_get_thermal_stats_cb), cookie)) as i32);
            if (((0 as i32)) != (ret)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failure while sending command to fw\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_stats_val\0".as_ptr()) as *const u8));
                ret = ((11 as i32)).wrapping_neg();
                break '__lbl_completed;
            }
            ret = osif_request_wait_for_response(request);
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Timed out while retrieving thermal stats\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_stats_val\0".as_ptr()) as *const u8));
                ret = ((11 as i32)).wrapping_neg();
                break '__lbl_completed;
            }
            get_tt_stats = ((osif_request_priv(request)) as *mut thermal_throttle_info);
            if (!(!(get_tt_stats).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid get_tt_stats\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_stats_val\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_completed;
            }
            skb_len = (((((((((16 as u64)) as i32)) as u64)).wrapping_add((((((*(get_tt_stats)).therm_throt_levels) as u64)).wrapping_mul((36 as u64)))))) as i32);
            skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, skb_len);
            if (!(!(skb).is_null())) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_stats_val\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_completed;
            }
            therm_attr = nla_nest_start(skb, (4 as i32));
            if (!(!(therm_attr).is_null())) {
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed for attr failed\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_stats_val\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_nla_failed;
            }
            {
                i = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(get_tt_stats)).therm_throt_levels))) { break '__kf_loop_1; }
                    tt_levels = nla_nest_start(skb, ((i) as i32));
                    if (!(!(tt_levels).is_null())) {
                        { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed for thermal level %d\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_stats_val\0".as_ptr()) as *const u8), ((i) as i32));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_nla_failed;
                    }
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"level %d, Temp Range: %d - %d, Dwell time %d, Counter %d\0".as_ptr()) as *const u8), ((i) as i32), ((*((((&raw mut (*(get_tt_stats)).level_info)) as *mut thermal_throt_level_stats)).wrapping_offset((i) as isize))).start_temp_level, ((*((((&raw mut (*(get_tt_stats)).level_info)) as *mut thermal_throt_level_stats)).wrapping_offset((i) as isize))).end_temp_level, ((*((((&raw mut (*(get_tt_stats)).level_info)) as *mut thermal_throt_level_stats)).wrapping_offset((i) as isize))).total_time_ms_lo, ((*((((&raw mut (*(get_tt_stats)).level_info)) as *mut thermal_throt_level_stats)).wrapping_offset((i) as isize))).num_entry);
                    if (((((((nla_put_u32(skb, (1 as i32), ((*((((&raw mut (*(get_tt_stats)).level_info)) as *mut thermal_throt_level_stats)).wrapping_offset((i) as isize))).start_temp_level)) != 0) || ((nla_put_u32(skb, (2 as i32), ((*((((&raw mut (*(get_tt_stats)).level_info)) as *mut thermal_throt_level_stats)).wrapping_offset((i) as isize))).end_temp_level)) != 0))) || ((nla_put_u32(skb, (3 as i32), ((*((((&raw mut (*(get_tt_stats)).level_info)) as *mut thermal_throt_level_stats)).wrapping_offset((i) as isize))).total_time_ms_lo)) != 0))) || ((nla_put_u32(skb, (4 as i32), ((*((((&raw mut (*(get_tt_stats)).level_info)) as *mut thermal_throt_level_stats)).wrapping_offset((i) as isize))).num_entry)) != 0)) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put failure\0".as_ptr()) as *const u8), ((b"hdd_get_curr_thermal_stats_val\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_nla_failed;
                    }
                    nla_nest_end(skb, tt_levels);
                }
            }
            nla_nest_end(skb, therm_attr);
            cfg80211_vendor_cmd_reply(skb);
            break '__lbl_completed;
        } // label: nla_failed
        kfree_skb(skb);
    } // label: completed
    (*(hdd_ctx)).is_therm_stats_in_progress = ((0 as i32)) != 0;
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 587
unsafe extern "C" fn hdd_send_thermal_stats_clear_cmd(mut hdd_ctx: *mut hdd_context) -> u32 {
    let mut status: u32 = hdd_send_get_thermal_stats_cmd(hdd_ctx, (((3 as i32)) as u32), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut thermal_throttle_info)>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return status;
}

// source line 622
unsafe extern "C" fn __wlan_hdd_cfg80211_set_thermal_mitigation_policy(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut tb: [*mut nlattr; 5] = core::mem::zeroed::<[*mut nlattr; 5]>();
    let mut level: u32 = 0 as u32;
    let mut cmd_type: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_set_thermal_mitigation_policy\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_thermal_mitigation_policy\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((1 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (4 as i32), ((((data) as *mut nlattr)) as *const nlattr), data_len, (((&raw const (wlan_hdd_thermal_mitigation_policy))) as *const nla_policy))) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid attribute\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_thermal_mitigation_policy\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr thermal cmd value failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_thermal_mitigation_policy\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    cmd_type = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    match ((cmd_type) as i128) {
        4 => '__kf_sw_1: {
            if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr thermal throttle set failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_thermal_mitigation_policy\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            level = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"thermal mitigation level from userspace %d\0".as_ptr()) as *const u8), level);
            status = hdd_send_thermal_mitigation_val(hdd_ctx, level, (((1 as i32)) as u8));
            ret = qdf_status_to_os_return(status);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ret = hdd_get_curr_thermal_throttle_level_val(hdd_ctx);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = hdd_get_curr_thermal_temperature_val(hdd_ctx, adapter);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = hdd_get_curr_thermal_stats_val(wiphy, hdd_ctx);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            status = hdd_send_thermal_stats_clear_cmd(hdd_ctx);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failure while sending command to fw\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_thermal_mitigation_policy\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_set_thermal_mitigation_policy(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_set_thermal_mitigation_policy\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_set_thermal_mitigation_policy(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_set_thermal_mitigation_policy\0".as_ptr()) as *const u8));
    return errno;
}

// source line 729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_thermal_config_support() -> bool {
    return ((1 as i32)) != 0;
}

// source line 734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_restore_thermal_mitigation_config(mut hdd_ctx: *mut hdd_context) -> u32 {
    let mut enable: bool = ((1 as i32)) != 0;
    let mut dc: u32 = 0 as u32;
    let mut dc_off_percent: u32 = (0 as u32);
    let mut prio: u32 = (0 as u32);
    let mut target_temp: u32 = (0 as u32);
    let mut thermal_temp: wlan_fwol_thermal_temp = { let mut __init: wlan_fwol_thermal_temp = core::mem::zeroed();
__init.thermal_mitigation_enable = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    let mut therm_cfg_params: thermal_mitigation_params = { let mut __init: thermal_mitigation_params = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    status = ucfg_fwol_get_thermal_temp((*(hdd_ctx)).psoc, (((&raw mut (thermal_temp))) as *mut wlan_fwol_thermal_temp));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol thermal obj\0".as_ptr()) as *const u8), ((b"hdd_restore_thermal_mitigation_config\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return status;
    }
    dc_off_percent = (((*(hdd_ctx)).dutycycle_off_percent) as u32);
    dc = (((thermal_temp).thermal_sampling_time) as u32);
    if (!((dc_off_percent) != 0)) {
        enable = ((0 as i32)) != 0;
    }
    (therm_cfg_params).enable = ((enable) as u32);
    (therm_cfg_params).dc = dc;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).dcoffpercent = dc_off_percent;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).priority = prio;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).tmplwm = target_temp;
    (therm_cfg_params).num_thermal_conf = (((1 as i32)) as u8);
    (therm_cfg_params).client_id = hdd_convert_monitor_id_to_wmi_monitor_id((((1 as i32)) as u32));
    (therm_cfg_params).priority = (0 as u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"dc %d dc_off_per %d enable %d\0".as_ptr()) as *const u8), dc, dc_off_percent, ((enable) as i32));
    status = sme_set_thermal_throttle_cfg((*(hdd_ctx)).mac_handle, (((&raw mut (therm_cfg_params))) as *mut thermal_mitigation_params));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set throttle configuration %d\0".as_ptr()) as *const u8), ((b"hdd_restore_thermal_mitigation_config\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    }
    return status;
}

// source line 785
unsafe extern "C" fn wlan_hdd_restore_ddr_bw_mitigation_config(mut hdd_ctx: *mut hdd_context) -> u32 {
    let mut enable: bool = ((1 as i32)) != 0;
    let mut dc: u32 = 0 as u32;
    let mut dc_off_percent: u32 = (0 as u32);
    let mut prio: u32 = (0 as u32);
    let mut target_temp: u32 = (0 as u32);
    let mut thermal_temp: wlan_fwol_bwm_params = { let mut __init: wlan_fwol_bwm_params = core::mem::zeroed();
__init.bw_mitigation_enable = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    let mut therm_cfg_params: thermal_mitigation_params = { let mut __init: thermal_mitigation_params = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    status = ucfg_fwol_get_ddr_bwm_config((*(hdd_ctx)).psoc, (((&raw mut (thermal_temp))) as *mut wlan_fwol_bwm_params));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fwol thermal obj\0".as_ptr()) as *const u8), ((b"wlan_hdd_restore_ddr_bw_mitigation_config\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return status;
    }
    dc_off_percent = (((*(hdd_ctx)).bwm_dutycycle_off_percent) as u32);
    dc = (((thermal_temp).bw_sampling_time) as u32);
    if (!((dc_off_percent) != 0)) {
        enable = ((0 as i32)) != 0;
    }
    (therm_cfg_params).enable = ((enable) as u32);
    (therm_cfg_params).dc = dc;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).dcoffpercent = dc_off_percent;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).priority = prio;
    ((*((((&raw mut (therm_cfg_params).levelconf)) as *mut tt_level_config)).wrapping_offset(((0 as i32)) as isize))).tmplwm = target_temp;
    (therm_cfg_params).num_thermal_conf = (((1 as i32)) as u8);
    (therm_cfg_params).client_id = hdd_convert_monitor_id_to_wmi_monitor_id((((3 as i32)) as u32));
    (therm_cfg_params).priority = (0 as u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"dc %d dc_off_per %d enable %d\0".as_ptr()) as *const u8), dc, dc_off_percent, ((enable) as i32));
    status = sme_set_thermal_throttle_cfg((*(hdd_ctx)).mac_handle, (((&raw mut (therm_cfg_params))) as *mut thermal_mitigation_params));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set throttle configuration %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_restore_ddr_bw_mitigation_config\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    }
    return status;
}

// source line 833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_restore_ddr_bw_mitigation_config(mut hdd_ctx: *mut hdd_context) -> u32 {
    return wlan_hdd_restore_ddr_bw_mitigation_config(hdd_ctx);
}

// source line 848
unsafe extern "C" fn __wlan_hdd_pld_set_thermal_mitigation(mut dev: *mut device, mut state: u64, mut monitor_id: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"__wlan_hdd_pld_set_thermal_mitigation\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut status: u32 = (((4 as i32)) as u32);
    let mut ret: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_pld_set_thermal_mitigation\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (((*(hdd_ctx)).driver_status) == ((((2 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"PDL_SET for monitor_id: %d, state: %lu\0".as_ptr()) as *const u8), monitor_id, state);
    match ((monitor_id) as i128) {
        1 | 2 => '__kf_sw_1: {
            status = hdd_send_thermal_mitigation_val(hdd_ctx, ((state) as u32), ((monitor_id) as u8));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = hdd_send_ddr_bw_mitigation_level(hdd_ctx, ((state) as u32), ((monitor_id) as u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid monitor ID\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        },
    }
    return qdf_status_to_os_return(status);
}

// source line 881
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_pld_set_thermal_mitigation(mut dev: *mut device, mut state: u64, mut monitor_id: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __osif_psoc_sync_op_start(dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_pld_set_thermal_mitigation\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    ret = __wlan_hdd_pld_set_thermal_mitigation(dev, state, monitor_id);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_pld_set_thermal_mitigation\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_thermal_mitigation_register_wpps(mut hdd_ctx: *mut hdd_context, mut dev: *mut device) {
    if (*(hdd_ctx)).multi_client_thermal_mitigation {
        pld_thermal_register(dev, (((1 as i32)) as u64), (2 as i32));
    }
}

// source line 910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_thermal_mitigation_unregister_wpps(mut hdd_ctx: *mut hdd_context, mut dev: *mut device) {
    if (*(hdd_ctx)).multi_client_thermal_mitigation {
        pld_thermal_unregister(dev, (2 as i32));
    }
}

// source line 930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_thermal_mitigation_register(mut hdd_ctx: *mut hdd_context, mut dev: *mut device) {
    pld_thermal_register(dev, (((5 as i32)) as u64), (1 as i32));
    hdd_thermal_mitigation_register_wpps(hdd_ctx, dev);
}

// source line 938
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_thermal_mitigation_unregister(mut hdd_ctx: *mut hdd_context, mut dev: *mut device) {
    hdd_thermal_mitigation_unregister_wpps(hdd_ctx, dev);
    pld_thermal_unregister(dev, (1 as i32));
}

// source line 954
unsafe extern "C" fn hdd_ddr_bw_mitigation_register_bwm(mut hdd_ctx: *mut hdd_context, mut dev: *mut device) {
    if (*(hdd_ctx)).multi_client_thermal_mitigation {
        pld_thermal_register(dev, (((5 as i32)) as u64), (3 as i32));
    }
}

// source line 970
unsafe extern "C" fn hdd_ddr_bw_mitigation_unregister_bwm(mut hdd_ctx: *mut hdd_context, mut dev: *mut device) {
    if (*(hdd_ctx)).multi_client_thermal_mitigation {
        pld_thermal_unregister(dev, (3 as i32));
    }
}

// source line 990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ddr_bw_mitigation_register(mut hdd_ctx: *mut hdd_context, mut dev: *mut device) {
    hdd_ddr_bw_mitigation_register_bwm(hdd_ctx, dev);
}

// source line 996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ddr_bw_mitigation_unregister(mut hdd_ctx: *mut hdd_context, mut dev: *mut device) {
    hdd_ddr_bw_mitigation_unregister_bwm(hdd_ctx, dev);
}

// source line 1011
unsafe extern "C" fn hdd_notify_thermal_throttle_handler(mut psoc: *mut wlan_objmgr_psoc, mut info: *mut thermal_throttle_info) -> u32 {
    let mut data_len: u32 = 0 as u32;
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_notify_thermal_throttle_handler\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut level: u32 = 0 as u32;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_notify_thermal_throttle_handler\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return (((16 as i32)) as u32);
    }
    if (((((*(info)).level) == ((((2 as i32)) as u32)))) || ((((*(info)).level) == ((((3 as i32)) as u32))))) {
        host_log_device_status((((9 as i32)) as u16));
    }
    data_len = (((((((16 as u64)) as i32)).wrapping_add(nla_total_size((((4u64)) as i32))))) as u32);
    vendor_event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((data_len) as i32), (47 as i32), (3264 as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"hdd_notify_thermal_throttle_handler\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    level = convert_level_to_vendor_thermal_level((*(info)).level);
    if (nla_put_u32(vendor_event, (3 as i32), level)) != 0 {
        kfree_skb(vendor_event);
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"thermal_throttle:level %d vendor level %d\0".as_ptr()) as *const u8), (*(info)).level, level);
    cfg80211_vendor_event(vendor_event, (3264 as u32));
    return (0 as u32);
}

// source line 1054
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_thermal_register_callbacks(mut hdd_ctx: *mut hdd_context) {
    let mut cb_obj: fwol_thermal_callbacks = { let mut __init: fwol_thermal_callbacks = core::mem::zeroed();
__init.notify_thermal_throttle_handler = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut thermal_throttle_info) -> u32>::None);
__init };
    (cb_obj).notify_thermal_throttle_handler = Some(hdd_notify_thermal_throttle_handler);
    ucfg_fwol_thermal_register_callbacks((*(hdd_ctx)).psoc, (((&raw mut (cb_obj))) as *mut fwol_thermal_callbacks));
}

// source line 1063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_thermal_unregister_callbacks(mut hdd_ctx: *mut hdd_context) {
    ucfg_fwol_thermal_unregister_callbacks((*(hdd_ctx)).psoc);
}

