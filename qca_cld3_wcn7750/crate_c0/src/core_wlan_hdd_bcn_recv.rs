// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_bcn_recv
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_bcn_recv.c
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
    pub static beacon_reporting_params_policy: [nla_policy; 14] = unsafe { { let mut __init: [nla_policy; 14] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((6 as i32)) as u8);
__init[3].r#type = (((1 as i32)) as u8);
__init[13].r#type = (((6 as i32)) as u8);
__init } };
}
pub use __globals::beacon_reporting_params_policy;

// source line 63
unsafe extern "C" fn get_beacon_report_data_len(mut report: *mut wlan_beacon_report) -> i32 {
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size(((((*(report)).ssid).length) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((6 as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((2u64)) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((8u64)) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((8u64)) as i32))) as u32)); data_len = __nv; __nv };
    return ((data_len) as i32);
}

// source line 99
unsafe extern "C" fn get_pause_ind_data_len(mut is_disconnected: bool) -> i32 {
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); data_len = __nv; __nv };
    if (!(is_disconnected)) {
        { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); data_len = __nv; __nv };
    }
    return ((data_len) as i32);
}

// source line 125
unsafe extern "C" fn hdd_send_bcn_recv_info(mut hdd_handle: *mut opaque_hdd_handle, mut beacon_report: *mut wlan_beacon_report) -> u32 {
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut hdd_ctx: *mut hdd_context = hdd_handle_to_context(hdd_handle);
    let mut data_len: u32 = 0 as u32;
    let mut flags: i32 = cds_get_gfp_flags();
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut index: u32 = (((38 as i32)) as u32);
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_send_bcn_recv_info\0".as_ptr()) as *const u8))) != 0 {
        return (((16 as i32)) as u32);
    }
    data_len = ((get_beacon_report_data_len(beacon_report)) as u32);
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (((*(beacon_report)).vdev_id) as u32));
    if (((!(!(link_info).is_null()))) || ((__hdd_validate_adapter((*(link_info)).adapter, ((b"hdd_send_bcn_recv_info\0".as_ptr()) as *const u8))) != 0)) {
        return (((16 as i32)) as u32);
    }
    adapter = (*(link_info)).adapter;
    vendor_event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (((&raw mut (*(adapter)).wdev)) as *mut wireless_dev), ((data_len) as i32), ((index) as i32), ((flags) as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"hdd_send_bcn_recv_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((((((((((nla_put_u32(vendor_event, (1 as i32), (((2 as i32)) as u32))) != 0) || ((nla_put(vendor_event, (4 as i32), ((((*(beacon_report)).ssid).length) as i32), (((((&raw mut ((*(beacon_report)).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put(vendor_event, (5 as i32), (6 as i32), (((((&raw mut ((*(beacon_report)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put_u32(vendor_event, (6 as i32), (*(beacon_report)).frequency)) != 0))) || ((nla_put_u16(vendor_event, (7 as i32), (*(beacon_report)).beacon_interval)) != 0))) || ((wlan_cfg80211_nla_put_u64(vendor_event, (8 as i32), (*(beacon_report)).time_stamp)) != 0))) || ((wlan_cfg80211_nla_put_u64(vendor_event, (9 as i32), (*(beacon_report)).boot_time)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_send_bcn_recv_info\0".as_ptr()) as *const u8));
        kfree_skb(vendor_event);
        return (((16 as i32)) as u32);
    }
    cfg80211_vendor_event(vendor_event, ((flags) as u32));
    return (0 as u32);
}

// source line 193
unsafe extern "C" fn hdd_handle_beacon_reporting_start_op(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut active_report: bool, mut nth_value: u32, mut do_not_resume: bool) -> i32 {
    let mut qdf_status: u32 = (0 as u32);
    let mut errno: i32 = 0 as i32;
    let mut mask: u32 = (0 as u32);
    if active_report {
        qdf_status = sme_register_bcn_report_pe_cb((*(hdd_ctx)).mac_handle, Some(hdd_send_bcn_recv_info));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bcn recv info cb reg failed = %d\0".as_ptr()) as *const u8), ((b"hdd_handle_beacon_reporting_start_op\0".as_ptr()) as *const u8), qdf_status);
            errno = qdf_status_to_os_return(qdf_status);
            return errno;
        }
        qdf_status = sme_register_bcn_recv_pause_ind_cb((*(hdd_ctx)).mac_handle, Some(hdd_beacon_recv_pause_indication));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pause_ind_cb reg failed = %d\0".as_ptr()) as *const u8), ((b"hdd_handle_beacon_reporting_start_op\0".as_ptr()) as *const u8), qdf_status);
            errno = qdf_status_to_os_return(qdf_status);
            return errno;
        }
        nth_value = (((1 as i32)) as u32);
        mask = (((31 as u64)) as u32);
        { let __old = nth_value; let __nv = (__old | ((((((1 as i32)) << ((mask) as u32))) as u32))); nth_value = __nv; __nv };
    }
    qdf_status = sme_handle_bcn_recv_start((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32), nth_value, do_not_resume);
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bcn rcv start failed with status=%d\0".as_ptr()) as *const u8), ((b"hdd_handle_beacon_reporting_start_op\0".as_ptr()) as *const u8), qdf_status);
        if (sme_register_bcn_report_pe_cb((*(hdd_ctx)).mac_handle, (Option::<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut wlan_beacon_report) -> u32>::None))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bcn report cb deregistration failed\0".as_ptr()) as *const u8), ((b"hdd_handle_beacon_reporting_start_op\0".as_ptr()) as *const u8));
        }
        if (sme_register_bcn_recv_pause_ind_cb((*(hdd_ctx)).mac_handle, (Option::<unsafe extern "C" fn(*mut opaque_hdd_handle, u8, u32, bool)>::None))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bcn pause ind cb deregistration failed\0".as_ptr()) as *const u8), ((b"hdd_handle_beacon_reporting_start_op\0".as_ptr()) as *const u8));
        }
        errno = qdf_status_to_os_return(qdf_status);
        return errno;
    }
    errno = qdf_status_to_os_return(qdf_status);
    return errno;
}

// source line 259
unsafe extern "C" fn hdd_handle_beacon_reporting_stop_op(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) -> i32 {
    let mut qdf_status: u32 = (0 as u32);
    let mut errno: i32 = 0 as i32;
    sme_stop_beacon_report((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32));
    qdf_status = sme_register_bcn_report_pe_cb((*(hdd_ctx)).mac_handle, (Option::<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut wlan_beacon_report) -> u32>::None));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback de-registration failed = %d\0".as_ptr()) as *const u8), ((b"hdd_handle_beacon_reporting_stop_op\0".as_ptr()) as *const u8), qdf_status);
        errno = qdf_status_to_os_return(qdf_status);
        return errno;
    }
    qdf_status = sme_register_bcn_recv_pause_ind_cb((*(hdd_ctx)).mac_handle, (Option::<unsafe extern "C" fn(*mut opaque_hdd_handle, u8, u32, bool)>::None));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan even deregister failed = %d\0".as_ptr()) as *const u8), ((b"hdd_handle_beacon_reporting_stop_op\0".as_ptr()) as *const u8), qdf_status);
        errno = qdf_status_to_os_return(qdf_status);
        return errno;
    }
    if hdd_cm_is_vdev_associated((*(adapter)).deflink) {
        if (hdd_add_beacon_filter(hdd_ctx, (*((*(adapter)).deflink)).vdev_id)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Beacon filter addition failed\0".as_ptr()) as *const u8), ((b"hdd_handle_beacon_reporting_stop_op\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    errno = qdf_status_to_os_return(qdf_status);
    return errno;
}

// source line 310
unsafe extern "C" fn __wlan_hdd_cfg80211_bcn_rcv_op(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut tb: [*mut nlattr; 14] = core::mem::zeroed::<[*mut nlattr; 14]>();
    let mut bcn_report: u32 = 0 as u32;
    let mut nth_value: u32 = (((1 as i32)) as u32);
    let mut errno: i32 = 0 as i32;
    let mut active_report: bool = false;
    let mut do_not_resume: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut scan_req_status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    errno = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    if (((*(adapter)).device_mode) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed as device not in STA mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA not in connected state\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((79 as i32)) as u32), ((b"__wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    scan_req_status = ucfg_scan_get_pdev_status(wlan_vdev_get_pdev(vdev));
    wlan_objmgr_vdev_release_ref(vdev, (((79 as i32)) as u32));
    if ((scan_req_status) != ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Scan in progress: %d, bcn rpt start OP not allowed\0".as_ptr()) as *const u8), scan_req_status);
        return ((16 as i32)).wrapping_neg();
    }
    errno = wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (13 as i32), ((data) as *const nlattr), data_len, (((&raw const (beacon_reporting_params_policy))) as *const nla_policy));
    if (errno) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse the beacon reporting params %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8), errno);
        return errno;
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr beacon report OP type failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    bcn_report = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Bcn Report: OP type:%d\0".as_ptr()) as *const u8), bcn_report);
    match ((bcn_report) as i128) {
        0 => '__kf_sw_1: {
            active_report = (!((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null()))));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"attr active_report %d\0".as_ptr()) as *const u8), ((active_report) as i32));
            do_not_resume = (!((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((13 as i32)) as isize))).is_null()))));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Attr beacon report do not resume %d\0".as_ptr()) as *const u8), ((do_not_resume) as i32));
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
                nth_value = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as u32);
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Beacon Report: Period: %d\0".as_ptr()) as *const u8), nth_value);
            if sme_is_beacon_report_started((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Start cmd already in progress, issue the stop to FW, before new start\0".as_ptr()) as *const u8));
                if (hdd_handle_beacon_reporting_stop_op(hdd_ctx, adapter)) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop the beacon reporting before starting new start\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8));
                    return ((11 as i32)).wrapping_neg();
                }
            }
            errno = hdd_handle_beacon_reporting_start_op(hdd_ctx, adapter, active_report, nth_value, do_not_resume);
            if (errno) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start beacon reporting %d,\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8), errno);
                break '__kf_sw_1;
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if sme_is_beacon_report_started((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32)) {
                errno = hdd_handle_beacon_reporting_stop_op(hdd_ctx, adapter);
                if (errno) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop the beacon report, %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8), errno);
                }
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BCN_RCV_STOP rej as no START CMD active\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                errno = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid bcn report type %d\0".as_ptr()) as *const u8), bcn_report);
        },
    }
    return errno;
}

// source line 433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_beacon_recv_pause_indication(mut hdd_handle: *mut opaque_hdd_handle, mut vdev_id: u8, mut r#type: u32, mut is_disconnected: bool) {
    let mut hdd_ctx: *mut hdd_context = hdd_handle_to_context(hdd_handle);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut data_len: u32 = 0 as u32;
    let mut flags: i32 = 0 as i32;
    let mut abort_reason: u32 = 0 as u32;
    let mut do_not_resume: bool = false;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_beacon_recv_pause_indication\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (((!(!(link_info).is_null()))) || ((__hdd_validate_adapter((*(link_info)).adapter, ((b"hdd_beacon_recv_pause_indication\0".as_ptr()) as *const u8))) != 0)) {
        return;
    }
    adapter = (*(link_info)).adapter;
    data_len = ((get_pause_ind_data_len(is_disconnected)) as u32);
    flags = cds_get_gfp_flags();
    vendor_event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (((&raw mut (*(adapter)).wdev)) as *mut wireless_dev), ((data_len) as i32), (38 as i32), ((flags) as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"hdd_beacon_recv_pause_indication\0".as_ptr()) as *const u8));
        return;
    }
    do_not_resume = sme_is_beacon_reporting_do_not_resume((*(hdd_ctx)).mac_handle, (((*(link_info)).vdev_id) as u32));
    if is_disconnected {
        abort_reason = (((2 as i32)) as u32);
        if sme_is_beacon_report_started((*(hdd_ctx)).mac_handle, (((*(link_info)).vdev_id) as u32)) {
            hdd_handle_beacon_reporting_stop_op(hdd_ctx, adapter);
        }
    } else {
        if do_not_resume {
            hdd_handle_beacon_reporting_stop_op(hdd_ctx, adapter);
        }
        match ((r#type) as i128) {
            0 => '__kf_sw_1: {
                abort_reason = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                abort_reason = (0 as u32);
            },
        }
    }
    if (((nla_put_u32(vendor_event, (1 as i32), (((3 as i32)) as u32))) != 0) || ((nla_put_u32(vendor_event, (11 as i32), abort_reason)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_beacon_recv_pause_indication\0".as_ptr()) as *const u8));
        kfree_skb(vendor_event);
        return;
    }
    if (((!(is_disconnected))) && ((!(do_not_resume)))) {
        if (nla_put_flag(vendor_event, (12 as i32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_beacon_recv_pause_indication\0".as_ptr()) as *const u8));
            kfree_skb(vendor_event);
            return;
        }
    }
    cfg80211_vendor_event(vendor_event, ((flags) as u32));
}

// source line 538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_bcn_rcv_op(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_bcn_rcv_op(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_bcn_rcv_op\0".as_ptr()) as *const u8));
    return errno;
}

