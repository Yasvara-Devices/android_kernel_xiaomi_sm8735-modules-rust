// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_twt
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_twt.c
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
    pub static wlan_hdd_wifi_twt_config_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((8 as i32)) as u8);
__init } };
}
pub use __globals::wlan_hdd_wifi_twt_config_policy;

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_twt_requestor(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return ucfg_twt_cfg_get_requestor(psoc, val);
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_twt_responder(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    return ucfg_twt_cfg_get_responder(psoc, val);
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_tgt_twt_cap(mut hdd_ctx: *mut hdd_context, mut cfg: *mut wma_tgt_cfg) {
    ucfg_twt_update_psoc_config((*(hdd_ctx)).psoc);
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_send_twt_responder_enable_cmd(mut hdd_ctx: *mut hdd_context, mut vdev_id: u8) -> u32 {
    let mut mac_id: u8 = ((policy_mgr_mode_get_macid_by_vdev_id((*(hdd_ctx)).psoc, ((vdev_id) as u32))) as u8);
    osif_twt_send_responder_enable_cmd((*(hdd_ctx)).psoc, mac_id);
    return (0 as u32);
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_concurrency_update(mut hdd_ctx: *mut hdd_context) {
    if wlan_hdd_is_twt_pmo_allowed(hdd_ctx) {
        qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(hdd_ctx)).twt_en_dis_work)) as *mut __qdf_work_t));
    }
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_twt_update_work_handler(mut data: *mut core::ffi::c_void) {
    let mut hdd_ctx: *mut hdd_context = ((data) as *mut hdd_context);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut ret: i32 = __osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_twt_update_work_handler\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return;
    }
    osif_twt_concurrency_update_handler((*(hdd_ctx)).psoc, (*(hdd_ctx)).pdev);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_twt_update_work_handler\0".as_ptr()) as *const u8));
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_send_twt_requestor_enable_cmd(mut hdd_ctx: *mut hdd_context, mut vdev_id: u8) -> u32 {
    let mut mac_id: u8 = ((policy_mgr_mode_get_macid_by_vdev_id((*(hdd_ctx)).psoc, ((vdev_id) as u32))) as u8);
    osif_twt_send_requestor_enable_cmd((*(hdd_ctx)).psoc, mac_id);
    return (0 as u32);
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_twt_del_dialog_in_ps_disable(mut hdd_ctx: *mut hdd_context, mut mac_addr: *mut qdf_mac_addr, mut vdev_id: u8) {
    osif_twt_teardown_in_ps_disable((*(hdd_ctx)).psoc, mac_addr, vdev_id);
    return;
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_send_twt_role_disable_cmd(mut hdd_ctx: *mut hdd_context, mut role: u32, mut vdev_id: u8) {
    let mut reason: u32 = 0 as u32;
    let mut mac_id: u8 = ((policy_mgr_mode_get_macid_by_vdev_id((*(hdd_ctx)).psoc, ((vdev_id) as u32))) as u8);
    reason = (0 as u32);
    osif_twt_send_responder_disable_cmd((*(hdd_ctx)).psoc, mac_id, reason);
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_test_config_twt_setup_session(mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> i32 {
    return (0 as i32);
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_twt_deinit(mut hdd_ctx: *mut hdd_context) {
    qdf_flush_work((((&raw mut (*(hdd_ctx)).twt_en_dis_work)) as *mut __qdf_work_t));
    qdf_destroy_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(hdd_ctx)).twt_en_dis_work)) as *mut __qdf_work_t));
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_send_twt_del_all_sessions_to_userspace(mut link_info: *mut wlan_hdd_link_info) {
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_test_config_twt_terminate_session(mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> i32 {
    return (0 as i32);
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_send_twt_responder_disable_cmd(mut hdd_ctx: *mut hdd_context, mut reason: u32, mut vdev_id: u8) -> u32 {
    let mut mac_id: u8 = ((policy_mgr_mode_get_macid_by_vdev_id((*(hdd_ctx)).psoc, ((vdev_id) as u32))) as u8);
    osif_twt_send_responder_disable_cmd((*(hdd_ctx)).psoc, mac_id, reason);
    return (0 as u32);
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_twt_init(mut hdd_ctx: *mut hdd_context) {
    osif_twt_send_requestor_enable_cmd((*(hdd_ctx)).psoc, (0 as u8));
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(hdd_ctx)).twt_en_dis_work)) as *mut __qdf_work_t), Some(hdd_twt_update_work_handler), ((hdd_ctx) as *mut core::ffi::c_void));
}

// source line 187
unsafe extern "C" fn hdd_twt_terminate_session(mut adapter: *mut hdd_adapter, mut vdev: *mut wlan_objmgr_vdev, mut twt_param_attr: *mut nlattr) -> i32 {
    let mut device_mode: u32 = (*(adapter)).device_mode;
    match ((device_mode) as i128) {
        0 => '__kf_sw_1: {
            return osif_twt_sta_teardown_req(vdev, twt_param_attr);
        },
        1 => '__kf_sw_1: {
            return osif_twt_sap_teardown_req(vdev, twt_param_attr);
        },
        _ => '__kf_sw_1: {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT terminate is not supported on %s\0".as_ptr()) as *const u8), ((b"hdd_twt_terminate_session\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((95 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 205
unsafe extern "C" fn hdd_twt_configure(mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> i32 {
    let mut twt_oper: u32 = 0 as u32;
    let mut twt_oper_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut twt_param_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut id: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    id = (((1 as i32)) as u32);
    twt_oper_attr = (*(tb).wrapping_offset((id) as isize));
    if (!(!(twt_oper_attr).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT operation NOT specified\0".as_ptr()) as *const u8), ((b"hdd_twt_configure\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    twt_oper = ((nla_get_u8(((twt_oper_attr) as *const nlattr))) as u32);
    id = (((2 as i32)) as u32);
    twt_param_attr = (*(tb).wrapping_offset((id) as isize));
    if (((((!(!(twt_param_attr).is_null()))) && (((twt_oper) != ((((8 as i32)) as u32)))))) && (((twt_oper) != ((((3 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TWT parameters NOT specified\0".as_ptr()) as *const u8), ((b"hdd_twt_configure\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((94 as i32)) as u32), ((b"hdd_twt_configure\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_twt_configure\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev:%d TWT_Operation: 0x%x\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), twt_oper);
    match ((twt_oper) as i128) {
        0 => '__kf_sw_1: {
            ret = osif_twt_setup_req(vdev, twt_param_attr);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = osif_twt_get_session_req(vdev, twt_param_attr);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = hdd_twt_terminate_session(adapter, vdev, twt_param_attr);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = osif_twt_pause_req(vdev, twt_param_attr);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = osif_twt_resume_req(vdev, twt_param_attr);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ret = osif_twt_nudge_req(vdev, twt_param_attr);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            ret = osif_twt_get_capabilities(vdev);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = osif_twt_get_session_traffic_stats(vdev, twt_param_attr);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ret = osif_twt_clear_session_traffic_stats(vdev, twt_param_attr);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            ret = osif_twt_set_param(vdev, twt_param_attr);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid TWT Operation\0".as_ptr()) as *const u8), ((b"hdd_twt_configure\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((94 as i32)) as u32), ((b"hdd_twt_configure\0".as_ptr()) as *const u8));
    return ret;
}

// source line 5042
unsafe extern "C" fn __wlan_hdd_cfg80211_wifi_twt_config(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut errno: i32 = 0 as i32;
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_wifi_twt_config\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_wifi_twt_config\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_wifi_twt_config\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_hdd_wifi_twt_config_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid twt attr\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_wifi_twt_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    errno = hdd_twt_configure(adapter, (((&raw mut (tb))) as *mut *mut nlattr));
    return errno;
}

// source line 5079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_wifi_twt_config(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_wifi_twt_config\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_wifi_twt_config(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_wifi_twt_config\0".as_ptr()) as *const u8));
    return errno;
}

// source line 5099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_resume_pmo_twt(mut hdd_ctx: *mut hdd_context) {
    wlan_twt_concurrency_update(hdd_ctx);
}

// source line 5104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_suspend_pmo_twt(mut hdd_ctx: *mut hdd_context) {
    qdf_flush_work((((&raw mut (*(hdd_ctx)).twt_en_dis_work)) as *mut __qdf_work_t));
}

// source line 5109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_is_twt_pmo_allowed(mut hdd_ctx: *mut hdd_context) -> bool {
    let mut twt_pmo_allowed: bool = ((0 as i32)) != 0;
    twt_pmo_allowed = ucfg_twt_get_pmo_allowed((*(hdd_ctx)).psoc);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"twt_disabled_allowed %d \0".as_ptr()) as *const u8), ((twt_pmo_allowed) as i32));
    return twt_pmo_allowed;
}

