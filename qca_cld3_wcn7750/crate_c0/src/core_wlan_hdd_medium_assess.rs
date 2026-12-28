// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_medium_assess
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_medium_assess.c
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
    pub static mut hdd_medium_assess_timer: qdf_mc_timer_s = unsafe { core::mem::zeroed() };
    pub static mut ssr_flag: bool = false;
    pub static mut timer_enable: bool = false;
    #[unsafe(no_mangle)]
    pub static mut medium_assess_info: [hdd_medium_assess_info; 2] = [unsafe { core::mem::zeroed() }; 2];
    #[unsafe(no_mangle)]
    pub static mut stime: u64 = 0 as u64;
    #[unsafe(no_mangle)]
    pub static hdd_medium_assess_policy: [nla_policy; 13] = unsafe { { let mut __init: [nla_policy; 13] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[9].r#type = (((1 as i32)) as u8);
__init[10].r#type = (((1 as i32)) as u8);
__init[11].r#type = (((1 as i32)) as u8);
__init } };
}
use __globals::hdd_medium_assess_timer;
use __globals::ssr_flag;
use __globals::timer_enable;
pub use __globals::medium_assess_info;
pub use __globals::stime;
pub use __globals::hdd_medium_assess_policy;

// source line 94
unsafe extern "C" fn get_cca_report_len() -> i32 {
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); data_len = __nv; __nv };
    return ((data_len) as i32);
}

// source line 130
unsafe extern "C" fn hdd_cca_notification_cb(mut vdev_id: u8, mut stats: *mut wlan_host_dcs_im_user_stats, mut status: i32) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_cca_notification_cb\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_cca_notification_cb\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find adapter of vdev %d\0".as_ptr()) as *const u8), ((b"hdd_cca_notification_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (((&raw mut (*((*(link_info)).adapter)).wdev)) as *mut wireless_dev), get_cca_report_len(), (43 as i32), (3264 as u32));
    if (!(!(event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"hdd_cca_notification_cb\0".as_ptr()) as *const u8));
        return;
    }
    if (((((((((((((nla_put_u8(event, (1 as i32), (0 as u8))) != 0) || ((nla_put_u32(event, (3 as i32), (*(stats)).cycle_count)) != 0))) || ((nla_put_u32(event, (4 as i32), (((*(stats)).cycle_count).wrapping_sub((*(stats)).rxclr_count)))) != 0))) || ((nla_put_u32(event, (5 as i32), (*(stats)).my_bss_rx_cycle_count)) != 0))) || ((nla_put_u32(event, (6 as i32), (((*(stats)).rx_frame_count).wrapping_sub((*(stats)).my_bss_rx_cycle_count)))) != 0))) || ((nla_put_u32(event, (7 as i32), (*(stats)).max_rssi)) != 0))) || ((nla_put_u32(event, (8 as i32), (*(stats)).min_rssi)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put failed\0".as_ptr()) as *const u8), ((b"hdd_cca_notification_cb\0".as_ptr()) as *const u8));
        kfree_skb(event);
        return;
    }
    cfg80211_vendor_event(event, (3264 as u32));
}

// source line 183
unsafe extern "C" fn hdd_medium_assess_cca(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> i32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cca_period: u32 = 0 as u32;
    let mut mac_id: u8 = 0 as u8;
    let mut dcs_enable: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    '__lbl_out: {
        cca_period = (((10 as i32)) as u32);
        errno = (0 as i32);
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((75 as i32)) as u32), ((b"hdd_medium_assess_cca\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        status = policy_mgr_get_mac_id_by_session_id((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (mac_id))) as *mut u8));
        if (((0 as u32)) != (status)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mac_id\0".as_ptr()) as *const u8), ((b"hdd_medium_assess_cca\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            errno = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        dcs_enable = ucfg_get_dcs_enable((*(hdd_ctx)).psoc, mac_id);
        if (!((((((dcs_enable) as i32)) & ((2 as i32)))) != 0)) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DCS_WLANIM is not enabled\0".as_ptr()) as *const u8), ((b"hdd_medium_assess_cca\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            errno = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (qdf_atomic_read((((&raw mut (((*((*(adapter)).deflink)).session).ap).acs_in_progress)) as *mut atomic_t))) != 0 {
            { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ACS is in progress\0".as_ptr()) as *const u8), ((b"hdd_medium_assess_cca\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
            errno = ((16 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if !((*(tb).wrapping_offset(((2 as i32)) as isize))).is_null() {
            cca_period = nla_get_u32((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
        }
        if ((cca_period) == ((0 as u32))) {
            cca_period = (((10 as i32)) as u32);
        }
        ucfg_dcs_reset_user_stats((*(hdd_ctx)).psoc, mac_id);
        ucfg_dcs_register_user_cb((*(hdd_ctx)).psoc, mac_id, (*((*(adapter)).deflink)).vdev_id, Some(hdd_cca_notification_cb));
        ucfg_dcs_set_user_request((*(hdd_ctx)).psoc, mac_id, cca_period);
    } // label: out
    __hdd_objmgr_put_vdev_by_user(vdev, (((75 as i32)) as u32), ((b"hdd_medium_assess_cca\0".as_ptr()) as *const u8));
    return errno;
    0 as i32
}

// source line 244
unsafe extern "C" fn get_congestion_report_len() -> i32 {
    let mut data_len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); data_len = __nv; __nv };
    { let __old = data_len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); data_len = __nv; __nv };
    return ((data_len) as i32);
}

// source line 263
unsafe extern "C" fn hdd_congestion_reset_data(mut pdev_id: u8) {
    let mut mdata: *mut hdd_medium_assess_info = (((((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((pdev_id) as isize))) as *mut hdd_medium_assess_info);
    qdf_mem_zero((((((&raw mut (*(mdata)).data)) as *mut medium_assess_data)) as *mut core::ffi::c_void), (((744u64)) as u32));
}

// source line 279
unsafe extern "C" fn hdd_congestion_notification_cb(mut vdev_id: u8, mut data: *mut medium_assess_data, mut last: bool) {
    let mut mdata: *mut hdd_medium_assess_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_medium_assess_info);
    let mut i: u8 = 0 as u8;
    let mut index: i32 = 0 as i32;
    if qdf_system_time_after(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64), stime) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"medium assess interference data drop\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            mdata = (((((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((i) as isize))) as *mut hdd_medium_assess_info);
            index = (((*(mdata)).index).wrapping_sub((1 as i32)));
            if ((index) < ((0 as i32))) {
                index = (30 as i32);
            }
            if (((((((*(data).wrapping_offset((i) as isize))).part1_valid) as i32)) != 0) && ((((((*((((&raw mut (*(mdata)).data)) as *mut medium_assess_data)).wrapping_offset((index) as isize))).part1_valid) as i32)) != 0)) {
                if (((((6400000 as i32)) as u32)) > (((((*(data).wrapping_offset((i) as isize))).cycle_count).wrapping_sub(((*((((&raw mut (*(mdata)).data)) as *mut medium_assess_data)).wrapping_offset((index) as isize))).cycle_count)))) {
                    continue '__kf_loop_1;
                }
            }
            if ((*(data).wrapping_offset((i) as isize))).part1_valid {
                ((*((((&raw mut (*(mdata)).data)) as *mut medium_assess_data)).wrapping_offset(((*(mdata)).index) as isize))).part1_valid = ((1 as i32)) != 0;
                ((*((((&raw mut (*(mdata)).data)) as *mut medium_assess_data)).wrapping_offset(((*(mdata)).index) as isize))).cycle_count = ((*(data).wrapping_offset((i) as isize))).cycle_count;
                ((*((((&raw mut (*(mdata)).data)) as *mut medium_assess_data)).wrapping_offset(((*(mdata)).index) as isize))).rx_clear_count = ((*(data).wrapping_offset((i) as isize))).rx_clear_count;
                ((*((((&raw mut (*(mdata)).data)) as *mut medium_assess_data)).wrapping_offset(((*(mdata)).index) as isize))).tx_frame_count = ((*(data).wrapping_offset((i) as isize))).tx_frame_count;
            }
            if ((*(data).wrapping_offset((i) as isize))).part2_valid {
                ((*((((&raw mut (*(mdata)).data)) as *mut medium_assess_data)).wrapping_offset(((*(mdata)).index) as isize))).part2_valid = ((1 as i32)) != 0;
                ((*((((&raw mut (*(mdata)).data)) as *mut medium_assess_data)).wrapping_offset(((*(mdata)).index) as isize))).my_rx_count = ((*(data).wrapping_offset((i) as isize))).my_rx_count;
            }
            if last {
                { let __lp = ((&raw mut (*(mdata)).index)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (((*(mdata)).index) >= ((31 as i32))) {
                    (*(mdata)).index = (0 as i32);
                }
                ((*((((&raw mut (*(mdata)).data)) as *mut medium_assess_data)).wrapping_offset(((*(mdata)).index) as isize))).part1_valid = ((0 as i32)) != 0;
                ((*((((&raw mut (*(mdata)).data)) as *mut medium_assess_data)).wrapping_offset(((*(mdata)).index) as isize))).part2_valid = ((0 as i32)) != 0;
            }
        }
    }
}

// source line 339
unsafe extern "C" fn hdd_congestion_notification_report(mut vdev_id: u8, mut congestion: u8) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_congestion_notification_report\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut index: u32 = (((43 as i32)) as u32);
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_congestion_notification_report\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find adapter of vdev %d\0".as_ptr()) as *const u8), ((b"hdd_congestion_notification_report\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (((&raw mut (*((*(link_info)).adapter)).wdev)) as *mut wireless_dev), get_congestion_report_len(), ((index) as i32), (3264 as u32));
    if (!(!(event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"hdd_congestion_notification_report\0".as_ptr()) as *const u8));
        return;
    }
    if (((nla_put_u8(event, (1 as i32), (((1 as i32)) as u8))) != 0) || ((nla_put_u8(event, (12 as i32), congestion)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put failed\0".as_ptr()) as *const u8), ((b"hdd_congestion_notification_report\0".as_ptr()) as *const u8));
        kfree_skb(event);
        return;
    }
    cfg80211_vendor_event(event, (3264 as u32));
}

// source line 377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_medium_assess_ssr_enable_flag() {
    let mut i: u8 = 0 as u8;
    ssr_flag = ((1 as i32)) != 0;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            hdd_congestion_reset_data(i);
        }
    }
    if timer_enable {
        qdf_mc_timer_destroy((((&raw mut (hdd_medium_assess_timer))) as *mut qdf_mc_timer_s));
    }
}

// source line 389
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_medium_assess_stop_timer(mut pdev_id: u8, mut hdd_ctx: *mut hdd_context) {
    let mut info: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut pending: bool = ((0 as i32)) != 0;
    let mut i: u8 = 0 as u8;
    let mut interval: u8 = (0 as u8);
    if ssr_flag {
        return;
    }
    (((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((pdev_id) as isize))).config).threshold = (((100 as i32)) as u8);
    (((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((pdev_id) as isize))).config).interval = (0 as u8);
    ((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((pdev_id) as isize))).index = (0 as i32);
    ((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((pdev_id) as isize))).count = (0 as u32);
    hdd_congestion_reset_data(pdev_id);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            { let __old = interval; let __nv = __old.wrapping_add((((((((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((i) as isize))).config).interval) as i32)) as u8)); interval = __nv; __nv };
        }
    }
    if (((!((interval) != 0))) && ((((timer_enable) as i32)) != 0)) {
        ucfg_mc_cp_stats_reset_pending_req((*(hdd_ctx)).psoc, (((5 as i32)) as u32), (((&raw mut (info))) as *mut request_info), (((&raw mut (pending))) as *mut bool));
        qdf_mc_timer_stop((((&raw mut (hdd_medium_assess_timer))) as *mut qdf_mc_timer_s));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"medium assess atimer stop\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"medium assess timer already disabled\0".as_ptr()) as *const u8));
    }
}

// source line 426
unsafe extern "C" fn hdd_congestion_notification_calculation(mut info: *mut hdd_medium_assess_info) {
    let mut h_data: *mut medium_assess_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut medium_assess_data);
    let mut t_data: *mut medium_assess_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut medium_assess_data);
    let mut h_index: i32 = 0 as i32;
    let mut t_index: i32 = 0 as i32;
    let mut rx_clear_count_delta: u32 = 0 as u32;
    let mut tx_frame_count_delta: u32 = 0 as u32;
    let mut cycle_count_delta: u32 = 0 as u32;
    let mut my_rx_count_delta: u32 = 0 as u32;
    let mut congestion: u32 = (0 as u32);
    let mut diff: u64 = 0 as u64;
    h_index = (((*(info)).index).wrapping_sub((1 as i32)));
    if ((h_index) < ((0 as i32))) {
        h_index = (30 as i32);
    }
    if ((h_index) >= (((((*(info)).config).interval) as i32))) {
        t_index = ((h_index).wrapping_sub(((((*(info)).config).interval) as i32)));
    } else {
        t_index = (((((31 as i32)).wrapping_sub(((((*(info)).config).interval) as i32)))).wrapping_sub(h_index));
    }
    if ((((((((h_index) < ((0 as i32)))) || (((h_index) >= ((31 as i32)))))) || (((t_index) < ((0 as i32)))))) || (((t_index) >= ((31 as i32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: medium assess index is not valid.\0".as_ptr()) as *const u8), ((b"hdd_congestion_notification_calculation\0".as_ptr()) as *const u8));
        return;
    }
    h_data = (((((((&raw mut (*(info)).data)) as *mut medium_assess_data)).wrapping_offset((h_index) as isize))) as *mut medium_assess_data);
    t_data = (((((((&raw mut (*(info)).data)) as *mut medium_assess_data)).wrapping_offset((t_index) as isize))) as *mut medium_assess_data);
    if (!(((((((((((*(h_data)).part1_valid) as i32)) != 0) || (((((*(h_data)).part2_valid) as i32)) != 0))) || (((((*(t_data)).part1_valid) as i32)) != 0))) || (((((*(t_data)).part2_valid) as i32)) != 0)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: medium assess data is not valid.\0".as_ptr()) as *const u8), ((b"hdd_congestion_notification_calculation\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(h_data)).rx_clear_count) >= ((*(t_data)).rx_clear_count)) {
        rx_clear_count_delta = (((*(h_data)).rx_clear_count).wrapping_sub((*(t_data)).rx_clear_count));
    } else {
        rx_clear_count_delta = (((!((0 as u32)))).wrapping_sub((*(t_data)).rx_clear_count));
        { let __old = rx_clear_count_delta; let __nv = __old.wrapping_add((*(h_data)).rx_clear_count); rx_clear_count_delta = __nv; __nv };
    }
    if (((*(h_data)).tx_frame_count) >= ((*(t_data)).tx_frame_count)) {
        tx_frame_count_delta = (((*(h_data)).tx_frame_count).wrapping_sub((*(t_data)).tx_frame_count));
    } else {
        tx_frame_count_delta = (((!((0 as u32)))).wrapping_sub((*(t_data)).tx_frame_count));
        { let __old = tx_frame_count_delta; let __nv = __old.wrapping_add((*(h_data)).tx_frame_count); tx_frame_count_delta = __nv; __nv };
    }
    if (((*(h_data)).my_rx_count) >= ((*(t_data)).my_rx_count)) {
        my_rx_count_delta = (((*(h_data)).my_rx_count).wrapping_sub((*(t_data)).my_rx_count));
    } else {
        my_rx_count_delta = (((!((0 as u32)))).wrapping_sub((*(t_data)).my_rx_count));
        { let __old = my_rx_count_delta; let __nv = __old.wrapping_add((*(h_data)).my_rx_count); my_rx_count_delta = __nv; __nv };
    }
    if (((*(h_data)).cycle_count) >= ((*(t_data)).cycle_count)) {
        cycle_count_delta = (((*(h_data)).cycle_count).wrapping_sub((*(t_data)).cycle_count));
    } else {
        cycle_count_delta = (((!((0 as u32)))).wrapping_sub((*(t_data)).cycle_count));
        { let __old = cycle_count_delta; let __nv = __old.wrapping_add((*(h_data)).cycle_count); cycle_count_delta = __nv; __nv };
    }
    if ((((rx_clear_count_delta) > (tx_frame_count_delta))) && (((((rx_clear_count_delta).wrapping_sub(tx_frame_count_delta))) > (my_rx_count_delta)))) {
        diff = ((((((rx_clear_count_delta).wrapping_sub(tx_frame_count_delta))).wrapping_sub(my_rx_count_delta))) as u64);
        if (cycle_count_delta) != 0 {
            congestion = ((qdf_do_div(((diff).wrapping_mul((((100 as i32)) as u64))), cycle_count_delta)) as u32);
        }
        if ((congestion) > ((((100 as i32)) as u32))) {
            congestion = (((100 as i32)) as u32);
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"pdev: %d, rx_c %u, tx %u myrx %u cycle %u congestion: %u\0".as_ptr()) as *const u8), (((*(info)).pdev_id) as i32), rx_clear_count_delta, tx_frame_count_delta, my_rx_count_delta, cycle_count_delta, congestion);
    if ((congestion) >= (((((*(info)).config).threshold) as u32))) {
        hdd_congestion_notification_report((*(info)).vdev_id, ((congestion) as u8));
    }
}

// source line 514
unsafe extern "C" fn hdd_congestion_notification_report_multi(mut pdev_id: u8) {
    let mut info: *mut hdd_medium_assess_info = (((((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((pdev_id) as isize))) as *mut hdd_medium_assess_info);
    { let __lp = ((&raw mut (*(info)).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (({ let __a: u32 = (*(info)).count; let __b: u32 = ((((*(info)).config).interval) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
        hdd_congestion_notification_calculation(info);
    }
}

// source line 530
unsafe extern "C" fn hdd_medium_assess_expire_handler(mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut info: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_medium_assess_expire_handler\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut vdev_id: u8 = (((255 as i32)) as u8);
    let mut pdev_id: u8 = 0 as u8;
    let mut index: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_medium_assess_expire_handler\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((i) as isize))).config).interval) as i32)) != ((0 as i32))) {
                vdev_id = ((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((i) as isize))).vdev_id;
                pdev_id = ((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((i) as isize))).pdev_id;
                hdd_congestion_notification_report_multi(pdev_id);
                index = ((((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((i) as isize))).index) as u8);
                ((*((((&raw mut ((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((i) as isize))).data)) as *mut medium_assess_data)).wrapping_offset((index) as isize))).part1_valid = ((0 as i32)) != 0;
                ((*((((&raw mut ((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((i) as isize))).data)) as *mut medium_assess_data)).wrapping_offset((index) as isize))).part2_valid = ((0 as i32)) != 0;
            }
        }
    }
    if ((((vdev_id) as i32)) == ((255 as i32))) {
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find adapter of vdev %d\0".as_ptr()) as *const u8), ((b"hdd_medium_assess_expire_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((38 as i32)) as u32), ((b"hdd_medium_assess_expire_handler\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return;
    }
    (info).vdev_id = ((vdev_id) as u32);
    (info).pdev_id = (((255 as i32)) as u32);
    ((info).u).congestion_notif_cb = Some(hdd_congestion_notification_cb);
    stime = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((40 as i32)) as u32))));
    ucfg_mc_cp_stats_send_stats_request(vdev, (((5 as i32)) as u32), (((&raw mut (info))) as *mut request_info));
    __hdd_objmgr_put_vdev_by_user(vdev, (((38 as i32)) as u32), ((b"hdd_medium_assess_expire_handler\0".as_ptr()) as *const u8));
    qdf_mc_timer_start((((&raw mut (hdd_medium_assess_timer))) as *mut qdf_mc_timer_s), (((1000 as i32)) as u32));
}

// source line 587
unsafe extern "C" fn hdd_medium_assess_congestion_report(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut enable: u8 = 0 as u8;
    let mut threshold: u8 = 0 as u8;
    let mut interval: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    let mut errno: i32 = 0 as i32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    '__lbl_out: {
        interval = (0 as u8);
        errno = (0 as i32);
        if (!(!((*(tb).wrapping_offset(((9 as i32)) as isize))).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Congestion report enable is not present\0".as_ptr()) as *const u8), ((b"hdd_medium_assess_congestion_report\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        }
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((38 as i32)) as u32), ((b"hdd_medium_assess_congestion_report\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        vdev_id = (*((*(adapter)).deflink)).vdev_id;
        status = policy_mgr_get_mac_id_by_session_id((*(hdd_ctx)).psoc, vdev_id, (((&raw mut (pdev_id))) as *mut u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get mac id failed\0".as_ptr()) as *const u8), ((b"hdd_medium_assess_congestion_report\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        ((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((pdev_id) as isize))).vdev_id = vdev_id;
        ((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((pdev_id) as isize))).pdev_id = pdev_id;
        enable = nla_get_u8((((*(tb).wrapping_offset(((9 as i32)) as isize))) as *const nlattr));
        match ((((enable) as i32)) as i128) {
            0 => '__kf_sw_1: {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"medium assess disable: pdev_id %d, vdev_id: %d\0".as_ptr()) as *const u8), ((pdev_id) as i32), ((vdev_id) as i32));
                hdd_medium_assess_stop_timer(pdev_id, hdd_ctx);
                if (((((timer_enable) as i32)) != 0) && (((qdf_mc_timer_get_current_state((((&raw mut (hdd_medium_assess_timer))) as *mut qdf_mc_timer_s))) == ((((19 as i32)) as u32))))) {
                    qdf_mc_timer_destroy((((&raw mut (hdd_medium_assess_timer))) as *mut qdf_mc_timer_s));
                    timer_enable = ((0 as i32)) != 0;
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                if (!(!((*(tb).wrapping_offset(((10 as i32)) as isize))).is_null())) {
                    { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Congestion threshold is not present\0".as_ptr()) as *const u8), ((b"hdd_medium_assess_congestion_report\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                    errno = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                threshold = nla_get_u8((((*(tb).wrapping_offset(((10 as i32)) as isize))) as *const nlattr));
                if ((((threshold) as i32)) > ((100 as i32))) {
                    { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid threshold %d\0".as_ptr()) as *const u8), ((b"hdd_medium_assess_congestion_report\0".as_ptr()) as *const u8), ((threshold) as i32));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                    errno = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                if !((*(tb).wrapping_offset(((11 as i32)) as isize))).is_null() {
                    interval = nla_get_u8((((*(tb).wrapping_offset(((11 as i32)) as isize))) as *const nlattr));
                    if ((((interval) as i32)) >= ((31 as i32))) {
                        interval = (((30 as i32)) as u8);
                    }
                } else {
                    interval = (((1 as i32)) as u8);
                }
                (((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((pdev_id) as isize))).config).threshold = threshold;
                (((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((pdev_id) as isize))).config).interval = interval;
                ((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((pdev_id) as isize))).index = (0 as i32);
                ((*((((&raw mut (medium_assess_info))) as *mut hdd_medium_assess_info)).wrapping_offset((pdev_id) as isize))).count = (0 as u32);
                hdd_congestion_reset_data(pdev_id);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"medium assess enable: pdev_id %d, vdev_id: %d\0".as_ptr()) as *const u8), ((pdev_id) as i32), ((vdev_id) as i32));
                if (!(timer_enable)) {
                    status = qdf_mc_timer_init((((&raw mut (hdd_medium_assess_timer))) as *mut qdf_mc_timer_s), (0 as u32), Some(hdd_medium_assess_expire_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (((0 as u32)) != (status)) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"medium assess init timer failed\0".as_ptr()) as *const u8));
                        errno = ((22 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                    timer_enable = ((1 as i32)) != 0;
                }
                if ((qdf_mc_timer_get_current_state((((&raw mut (hdd_medium_assess_timer))) as *mut qdf_mc_timer_s))) != ((((21 as i32)) as u32))) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"medium assess atimer start\0".as_ptr()) as *const u8));
                    qdf_mc_timer_start((((&raw mut (hdd_medium_assess_timer))) as *mut qdf_mc_timer_s), (((1000 as i32)) as u32));
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid enable: %d\0".as_ptr()) as *const u8), ((b"hdd_medium_assess_congestion_report\0".as_ptr()) as *const u8), ((enable) as i32));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
                errno = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
    } // label: out
    __hdd_objmgr_put_vdev_by_user(vdev, (((38 as i32)) as u32), ((b"hdd_medium_assess_congestion_report\0".as_ptr()) as *const u8));
    return errno;
    0 as i32
}

// source line 699
unsafe extern "C" fn __hdd_cfg80211_medium_assess(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut driver_mode: u32 = hdd_get_conparam();
    let mut tb: [*mut nlattr; 13] = core::mem::zeroed::<[*mut nlattr; 13]>();
    let mut r#type: u8 = 0 as u8;
    let mut errno: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if ((((driver_mode) == ((((5 as i32)) as u32)))) || (((driver_mode) == ((((4 as i32)) as u32))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM / Monitor mode\0".as_ptr()) as *const u8), ((b"__hdd_cfg80211_medium_assess\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((1 as i32)).wrapping_neg();
    }
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_cfg80211_medium_assess\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (12 as i32), ((data) as *const nlattr), data_len, (((&raw const (hdd_medium_assess_policy))) as *const nla_policy));
    if (errno) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__hdd_cfg80211_medium_assess\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return errno;
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Medium assess type is not present\0".as_ptr()) as *const u8), ((b"__hdd_cfg80211_medium_assess\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    r#type = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    match ((((r#type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            errno = hdd_medium_assess_cca(hdd_ctx, adapter, (((&raw mut (tb))) as *mut *mut nlattr));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            errno = hdd_medium_assess_congestion_report(hdd_ctx, adapter, (((&raw mut (tb))) as *mut *mut nlattr));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid medium assess type: %d\0".as_ptr()) as *const u8), ((b"__hdd_cfg80211_medium_assess\0".as_ptr()) as *const u8), ((r#type) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        },
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return errno;
}

// source line 755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cfg80211_medium_assess(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_cfg80211_medium_assess\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __hdd_cfg80211_medium_assess(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_cfg80211_medium_assess\0".as_ptr()) as *const u8));
    return errno;
}

// source line 774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_medium_assess_ssr_reinit() {
    let mut status: u32 = 0 as u32;
    if (((((timer_enable) as i32)) != 0) && ((((ssr_flag) as i32)) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"medium assess init timer in ssr\0".as_ptr()) as *const u8));
        status = qdf_mc_timer_init((((&raw mut (hdd_medium_assess_timer))) as *mut qdf_mc_timer_s), (0 as u32), Some(hdd_medium_assess_expire_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"medium assess init timer failed in ssr\0".as_ptr()) as *const u8));
            return;
        }
        ssr_flag = ((0 as i32)) != 0;
        qdf_mc_timer_start((((&raw mut (hdd_medium_assess_timer))) as *mut qdf_mc_timer_s), (((1000 as i32)) as u32));
    }
}

