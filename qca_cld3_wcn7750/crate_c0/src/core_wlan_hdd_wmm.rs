// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_wmm
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_wmm.c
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
    pub static hdd_wmm_up_to_ac_map: [u8; 8] = unsafe { { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (((1 as i32)) as u8);
__init[4] = (((2 as i32)) as u8);
__init[5] = (((2 as i32)) as u8);
__init[6] = (((3 as i32)) as u8);
__init[7] = (((3 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static config_tspec_policy: [nla_policy; 19] = unsafe { { let mut __init: [nla_policy; 19] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((1 as i32)) as u8);
__init[3].r#type = (((1 as i32)) as u8);
__init[4].r#type = (((6 as i32)) as u8);
__init[5].r#type = (((1 as i32)) as u8);
__init[6].r#type = (((1 as i32)) as u8);
__init[7].r#type = (((2 as i32)) as u8);
__init[8].r#type = (((2 as i32)) as u8);
__init[9].r#type = (((3 as i32)) as u8);
__init[10].r#type = (((3 as i32)) as u8);
__init[11].r#type = (((3 as i32)) as u8);
__init[12].r#type = (((3 as i32)) as u8);
__init[13].r#type = (((3 as i32)) as u8);
__init[14].r#type = (((3 as i32)) as u8);
__init[15].r#type = (((3 as i32)) as u8);
__init[16].r#type = (((3 as i32)) as u8);
__init[17].r#type = (((3 as i32)) as u8);
__init[18].r#type = (((2 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static hdd_linux_up_to_ac_map: [u8; 8] = unsafe { { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (((2 as i32)) as u8);
__init[1] = (((3 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((2 as i32)) as u8);
__init[4] = (((1 as i32)) as u8);
__init[5] = (((1 as i32)) as u8);
__init[6] = (0 as u8);
__init[7] = (0 as u8);
__init } };
}
pub use __globals::hdd_wmm_up_to_ac_map;
pub use __globals::config_tspec_policy;
pub use __globals::hdd_linux_up_to_ac_map;

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_process_peer_unauthorised_pause(mut adapter: *mut hdd_adapter) {
    let mut i: u8 = 0 as u8;
    netif_wake_subqueue((*(adapter)).dev, (((16 as i32)) as u16));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            netif_stop_subqueue((*(adapter)).dev, (((((0 as i32)).wrapping_add(((i) as i32)))) as u16));
            netif_stop_subqueue((*(adapter)).dev, (((((4 as i32)).wrapping_add(((i) as i32)))) as u16));
            netif_stop_subqueue((*(adapter)).dev, (((((8 as i32)).wrapping_add(((i) as i32)))) as u16));
            netif_stop_subqueue((*(adapter)).dev, (((((12 as i32)).wrapping_add(((i) as i32)))) as u16));
        }
    }
}

// source line 186
unsafe extern "C" fn hdd_wmm_enable_tl_uapsd(mut qos_context: *mut hdd_wmm_qos_context) {
    let mut adapter: *mut hdd_adapter = (*(qos_context)).adapter;
    let mut ac_type: u32 = (*(qos_context)).ac_type;
    let mut ac: *mut hdd_wmm_ac_status = (((((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))) as *mut hdd_wmm_ac_status);
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut status: u32 = 0 as u32;
    let mut service_interval: u32 = 0 as u32;
    let mut suspension_interval: u32 = 0 as u32;
    let mut direction: u32 = 0 as u32;
    let mut psb: bool = false;
    let mut delayed_trgr_frm_int: u32 = 0 as u32;
    if (((((*(ac)).is_tspec_valid) as i32)) == ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invoked with invalid TSPEC\0".as_ptr()) as *const u8), ((b"hdd_wmm_enable_tl_uapsd\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(ac)).tspec).min_service_interval) != 0 {
        service_interval = ((*(ac)).tspec).min_service_interval;
    } else {
        if (((*(ac)).tspec).max_service_interval) != 0 {
            service_interval = ((*(ac)).tspec).max_service_interval;
        } else {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"No service interval supplied\0".as_ptr()) as *const u8));
            service_interval = (0 as u32);
        }
    }
    suspension_interval = ((*(ac)).tspec).suspension_interval;
    direction = (((*(ac)).tspec).ts_info).direction;
    psb = ((((*(ac)).tspec).ts_info).psb) != 0;
    if ((((((((((((*(ac)).is_uapsd_info_valid) as i32)) != 0) && ((((*(ac)).uapsd_service_interval) == (service_interval))))) && ((((*(ac)).uapsd_suspension_interval) == (suspension_interval))))) && ((((*(ac)).uapsd_direction) == (direction))))) && ((((((*(ac)).is_uapsd_enabled) as i32)) == (((psb) as i32))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"No change in U-APSD parameters\0".as_ptr()) as *const u8));
        return;
    }
    ucfg_mlme_get_tl_delayed_trgr_frm_int((*(hdd_ctx)).psoc, (((&raw mut (delayed_trgr_frm_int))) as *mut u32));
    status = sme_enable_uapsd_for_ac(ac_type, (((*(ac)).tspec).ts_info).tid, (((((*(ac)).tspec).ts_info).up) as u8), service_interval, suspension_interval, direction, ((psb) as u8), (((*((*(adapter)).deflink)).vdev_id) as u32), delayed_trgr_frm_int);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable U-APSD for AC=%d\0".as_ptr()) as *const u8), ((b"hdd_wmm_enable_tl_uapsd\0".as_ptr()) as *const u8), ac_type);
        return;
    }
    (*(ac)).is_uapsd_info_valid = ((1 as i32)) != 0;
    (*(ac)).uapsd_service_interval = service_interval;
    (*(ac)).uapsd_suspension_interval = suspension_interval;
    (*(ac)).uapsd_direction = direction;
    (*(ac)).is_uapsd_enabled = psb;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Enabled UAPSD in TL srv_int=%d susp_int=%d dir=%d AC=%d\0".as_ptr()) as *const u8), service_interval, suspension_interval, direction, ac_type);
}

// source line 266
unsafe extern "C" fn hdd_wmm_disable_tl_uapsd(mut qos_context: *mut hdd_wmm_qos_context) {
    let mut adapter: *mut hdd_adapter = (*(qos_context)).adapter;
    let mut ac_type: u32 = (*(qos_context)).ac_type;
    let mut ac: *mut hdd_wmm_ac_status = (((((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))) as *mut hdd_wmm_ac_status);
    let mut status: u32 = 0 as u32;
    if (((((*(ac)).is_uapsd_info_valid) as i32)) == ((1 as i32))) {
        status = sme_disable_uapsd_for_ac(ac_type, (((*((*(adapter)).deflink)).vdev_id) as u32));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to disable U-APSD for AC=%d\0".as_ptr()) as *const u8), ((b"hdd_wmm_disable_tl_uapsd\0".as_ptr()) as *const u8), ac_type);
        } else {
            (*(ac)).is_uapsd_info_valid = ((0 as i32)) != 0;
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Disabled UAPSD in TL for AC=%d\0".as_ptr()) as *const u8), ac_type);
        }
    }
}

// source line 297
unsafe extern "C" fn hdd_wmm_free_context(mut qos_context: *mut hdd_wmm_qos_context) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Entered, context %pK\0".as_ptr()) as *const u8), qos_context);
    if core::hint::unlikely((((!(!(qos_context).is_null()))) || ((((((1464683864 as i32)) as u32)) != ((*(qos_context)).magic))))) {
        return;
    }
    adapter = (*(qos_context)).adapter;
    mutex_lock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    (*(qos_context)).magic = (0 as u32);
    list_del((((&raw mut (*(qos_context)).node)) as *mut list_head));
    mutex_unlock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    __qdf_mem_free(((qos_context) as *mut core::ffi::c_void));
}

// source line 337
unsafe extern "C" fn hdd_wmm_notify_app(mut qos_context: *mut hdd_wmm_qos_context) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut wrqu: iwreq_data = core::mem::zeroed::<iwreq_data>();
    let mut buf: [u8; 51] = core::mem::zeroed::<[u8; 51]>();
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Entered, context %pK\0".as_ptr()) as *const u8), qos_context);
    if core::hint::unlikely((((!(!(qos_context).is_null()))) || ((((((1464683864 as i32)) as u32)) != ((*(qos_context)).magic))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid QoS Context\0".as_ptr()) as *const u8), ((b"hdd_wmm_notify_app\0".as_ptr()) as *const u8));
        return;
    }
    memset((((((&raw mut (wrqu))) as *mut iwreq_data)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    memset((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (51u64));
    snprintf((((&raw mut (buf))) as *mut u8), (((50 as i32)) as u64), ((b"QCOM: TS change[%u: %u]\0".as_ptr()) as *const u8), (*(qos_context)).handle, (*(qos_context)).status);
    ((wrqu).data).pointer = (((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void);
    ((wrqu).data).length = ((strlen((((((&raw mut (buf))) as *mut u8)) as *const u8))) as u16);
    adapter = (*(qos_context)).adapter;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending [%s]\0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
    hdd_wext_send_event((*(adapter)).dev, (((35842 as i32)) as u32), (((&raw mut (wrqu))) as *mut iwreq_data), (((((&raw mut (buf))) as *mut u8)) as *const u8));
}

// source line 386
unsafe extern "C" fn hdd_wmm_inactivity_timer_cb(mut user_data: *mut core::ffi::c_void) {
    let mut qos_context: *mut hdd_wmm_qos_context = ((user_data) as *mut hdd_wmm_qos_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ac: *mut hdd_wmm_ac_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_ac_status);
    let mut status: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    let mut traffic_count: u32 = (0 as u32);
    let mut ac_type: u32 = 0 as u32;
    let mut cpu: u32 = 0 as u32;
    let mut tx_rx_stats: *mut hdd_tx_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_tx_rx_stats);
    if (!(!(qos_context).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid user data\0".as_ptr()) as *const u8), ((b"hdd_wmm_inactivity_timer_cb\0".as_ptr()) as *const u8));
        return;
    }
    ac_type = (*(qos_context)).ac_type;
    adapter = (*(qos_context)).adapter;
    if (((!(!(adapter).is_null()))) || ((((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32)) != ((*(adapter)).magic)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid adapter: %pK\0".as_ptr()) as *const u8), ((b"hdd_wmm_inactivity_timer_cb\0".as_ptr()) as *const u8), adapter);
        return;
    }
    ac = (((((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))) as *mut hdd_wmm_ac_status);
    tx_rx_stats = (((&raw mut ((*((*(adapter)).deflink)).hdd_stats).tx_rx_stats)) as *mut hdd_tx_rx_stats);
    {
        cpu = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !(((cpu) < ((((32 as i32)) as u32)))) { break '__kf_loop_1; }
            { let __old = traffic_count; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut (*(tx_rx_stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((cpu) as isize))).tx_classified_ac)) as *mut u32)).wrapping_offset(((*(qos_context)).ac_type) as isize))); traffic_count = __nv; __nv };
        }
    }
    qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: WMM inactivity check for AC=%d, count=%u, last=%u\0".as_ptr()) as *const u8), ((b"hdd_wmm_inactivity_timer_cb\0".as_ptr()) as *const u8), ac_type, traffic_count, (*(ac)).last_traffic_count);
    if (((*(ac)).last_traffic_count) == (traffic_count)) {
        status = hdd_wmm_delts(adapter, (*(qos_context)).handle);
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Deleted TS on AC %d, due to inactivity with status = %d!!!\0".as_ptr()) as *const u8), ((b"hdd_wmm_inactivity_timer_cb\0".as_ptr()) as *const u8), ac_type, status);
    } else {
        (*(ac)).last_traffic_count = traffic_count;
        if ((((*(ac)).inactivity_timer).state) == ((((19 as i32)) as u32))) {
            qdf_status = qdf_mc_timer_start((((&raw mut (*(ac)).inactivity_timer)) as *mut qdf_mc_timer_s), (*(ac)).inactivity_time);
            if (!((((0 as u32)) == (qdf_status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Restarting inactivity timer failed on AC %d\0".as_ptr()) as *const u8), ((b"hdd_wmm_inactivity_timer_cb\0".as_ptr()) as *const u8), ac_type);
            }
        } else {
            {
                if (!(((qdf_mc_timer_get_current_state((((&raw mut (*(ac)).inactivity_timer)) as *mut qdf_mc_timer_s))) == ((((19 as i32)) as u32))))) {
                }
            }
        }
    }
}

// source line 458
unsafe extern "C" fn hdd_wmm_enable_inactivity_timer(mut qos_context: *mut hdd_wmm_qos_context, mut inactivity_time: u32) -> u32 {
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut adapter: *mut hdd_adapter = (*(qos_context)).adapter;
    let mut ac_type: u32 = (*(qos_context)).ac_type;
    let mut ac: *mut hdd_wmm_ac_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_ac_status);
    let mut cpu: u32 = 0 as u32;
    let mut tx_rx_stats: *mut hdd_tx_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_tx_rx_stats);
    adapter = (*(qos_context)).adapter;
    ac = (((((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))) as *mut hdd_wmm_ac_status);
    qdf_status = qdf_mc_timer_init((((&raw mut (*(ac)).inactivity_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(hdd_wmm_inactivity_timer_cb), ((qos_context) as *mut core::ffi::c_void));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Initializing inactivity timer failed on AC %d\0".as_ptr()) as *const u8), ((b"hdd_wmm_enable_inactivity_timer\0".as_ptr()) as *const u8), ac_type);
        return qdf_status;
    }
    qdf_status = qdf_mc_timer_start((((&raw mut (*(ac)).inactivity_timer)) as *mut qdf_mc_timer_s), inactivity_time);
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Starting inactivity timer failed on AC %d\0".as_ptr()) as *const u8), ((b"hdd_wmm_enable_inactivity_timer\0".as_ptr()) as *const u8), ac_type);
        qdf_status = qdf_mc_timer_destroy((((&raw mut (*(ac)).inactivity_timer)) as *mut qdf_mc_timer_s));
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy inactivity timer\0".as_ptr()) as *const u8), ((b"hdd_wmm_enable_inactivity_timer\0".as_ptr()) as *const u8));
        }
        return qdf_status;
    }
    (*(ac)).inactivity_time = inactivity_time;
    (*(ac)).last_traffic_count = (0 as u32);
    tx_rx_stats = (((&raw mut ((*((*(adapter)).deflink)).hdd_stats).tx_rx_stats)) as *mut hdd_tx_rx_stats);
    {
        cpu = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !(((cpu) < ((((32 as i32)) as u32)))) { break '__kf_loop_1; }
            { let __lp = ((&raw mut (*(ac)).last_traffic_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut ((*((((&raw mut (*(tx_rx_stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((cpu) as isize))).tx_classified_ac)) as *mut u32)).wrapping_offset(((*(qos_context)).ac_type) as isize))); *__lp = __nv; __nv };
        }
    }
    (*(qos_context)).is_inactivity_timer_running = ((1 as i32)) != 0;
    return qdf_status;
}

// source line 517
unsafe extern "C" fn hdd_wmm_disable_inactivity_timer(mut qos_context: *mut hdd_wmm_qos_context) -> u32 {
    let mut adapter: *mut hdd_adapter = (*(qos_context)).adapter;
    let mut ac_type: u32 = (*(qos_context)).ac_type;
    let mut ac: *mut hdd_wmm_ac_status = (((((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))) as *mut hdd_wmm_ac_status);
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    (*(ac)).inactivity_time = (0 as u32);
    (*(ac)).last_traffic_count = (0 as u32);
    if (((((*(qos_context)).is_inactivity_timer_running) as i32)) == ((1 as i32))) {
        (*(qos_context)).is_inactivity_timer_running = ((0 as i32)) != 0;
        qdf_status = qdf_mc_timer_stop((((&raw mut (*(ac)).inactivity_timer)) as *mut qdf_mc_timer_s));
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop inactivity timer\0".as_ptr()) as *const u8), ((b"hdd_wmm_disable_inactivity_timer\0".as_ptr()) as *const u8));
            return qdf_status;
        }
        qdf_status = qdf_mc_timer_destroy((((&raw mut (*(ac)).inactivity_timer)) as *mut qdf_mc_timer_s));
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy inactivity timer:Timer started\0".as_ptr()) as *const u8), ((b"hdd_wmm_disable_inactivity_timer\0".as_ptr()) as *const u8));
        }
    }
    return qdf_status;
}

// source line 567
unsafe extern "C" fn hdd_wmm_sme_callback(mut mac_handle: *mut opaque_mac_handle, mut context: *mut core::ffi::c_void, mut tspec_info: *mut sme_qos_wmmtspecinfo, mut sme_status: u32, mut flow_id: u32) -> u32 {
    let mut qos_context: *mut hdd_wmm_qos_context = ((context) as *mut hdd_wmm_qos_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ac_type: u32 = 0 as u32;
    let mut ac: *mut hdd_wmm_ac_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_ac_status);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Entered, context %pK\0".as_ptr()) as *const u8), qos_context);
    if core::hint::unlikely((((!(!(qos_context).is_null()))) || ((((((1464683864 as i32)) as u32)) != ((*(qos_context)).magic))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid QoS Context\0".as_ptr()) as *const u8), ((b"hdd_wmm_sme_callback\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    adapter = (*(qos_context)).adapter;
    ac_type = (*(qos_context)).ac_type;
    ac = (((((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))) as *mut hdd_wmm_ac_status);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"status %d flowid %d info %pK\0".as_ptr()) as *const u8), sme_status, flow_id, tspec_info);
    match ((sme_status) as i128) {
        0 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Setup is complete\0".as_ptr()) as *const u8));
            if !(tspec_info).is_null() {
                (*(ac)).is_tspec_valid = ((1 as i32)) != 0;
                memcpy((((((&raw mut (*(ac)).tspec)) as *mut sme_qos_wmmtspecinfo)) as *mut core::ffi::c_void), ((tspec_info) as *const core::ffi::c_void), (76u64));
            }
            (*(ac)).is_access_allowed = ((1 as i32)) != 0;
            (*(ac)).was_access_granted = ((1 as i32)) != 0;
            (*(ac)).is_access_pending = ((0 as i32)) != 0;
            (*(ac)).has_access_failed = ((0 as i32)) != 0;
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Explicit Qos, notifying user space\0".as_ptr()) as *const u8));
                (*(qos_context)).status = (0 as u32);
                hdd_wmm_notify_app(qos_context);
            }
            if ((!(tspec_info).is_null()) && (((*(tspec_info)).inactivity_interval) != 0)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Inactivity timer value = %d for AC=%d\0".as_ptr()) as *const u8), (*(tspec_info)).inactivity_interval, ac_type);
                hdd_wmm_enable_inactivity_timer(qos_context, (*(tspec_info)).inactivity_interval);
            }
            hdd_wmm_enable_tl_uapsd(qos_context);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Setup is complete (U-APSD set previously)\0".as_ptr()) as *const u8));
            (*(ac)).is_access_allowed = ((1 as i32)) != 0;
            (*(ac)).was_access_granted = ((1 as i32)) != 0;
            (*(ac)).is_access_pending = ((0 as i32)) != 0;
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Explicit Qos, notifying user space\0".as_ptr()) as *const u8));
                (*(qos_context)).status = (((2 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setup failed\0".as_ptr()) as *const u8), ((b"hdd_wmm_sme_callback\0".as_ptr()) as *const u8));
            (*(ac)).is_access_pending = ((0 as i32)) != 0;
            (*(ac)).has_access_failed = ((1 as i32)) != 0;
            (*(ac)).is_access_allowed = ((0 as i32)) != 0;
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Explicit Qos, notifying user space\0".as_ptr()) as *const u8));
                (*(qos_context)).status = (((4 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            hdd_wmm_disable_inactivity_timer(qos_context);
            hdd_wmm_free_context(qos_context);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setup Invalid Params, notify TL\0".as_ptr()) as *const u8), ((b"hdd_wmm_sme_callback\0".as_ptr()) as *const u8));
            (*(ac)).is_access_allowed = ((0 as i32)) != 0;
            if (((4294967295 as u32)) == ((*(qos_context)).handle)) {
                (*(ac)).is_access_pending = ((0 as i32)) != 0;
                (*(ac)).has_access_failed = ((1 as i32)) != 0;
                (*(ac)).is_access_allowed = ((1 as i32)) != 0;
            } else {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Explicit Qos, notifying user space\0".as_ptr()) as *const u8));
                (*(qos_context)).status = (((5 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setup failed, not a QoS AP\0".as_ptr()) as *const u8), ((b"hdd_wmm_sme_callback\0".as_ptr()) as *const u8));
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Explicit Qos, notifying user space\0".as_ptr()) as *const u8), ((b"hdd_wmm_sme_callback\0".as_ptr()) as *const u8));
                (*(qos_context)).status = (((6 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Setup pending\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Setup modified\0".as_ptr()) as *const u8));
            if !(tspec_info).is_null() {
                (*(ac)).is_tspec_valid = ((1 as i32)) != 0;
                memcpy((((((&raw mut (*(ac)).tspec)) as *mut sme_qos_wmmtspecinfo)) as *mut core::ffi::c_void), ((tspec_info) as *const core::ffi::c_void), (76u64));
                if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Explicit Qos, notifying user space\0".as_ptr()) as *const u8));
                    (*(qos_context)).status = (((17 as i32)) as u32);
                    hdd_wmm_notify_app(qos_context);
                }
                hdd_wmm_enable_tl_uapsd(qos_context);
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if (((4294967295 as u32)) == ((*(qos_context)).handle)) {
                (*(ac)).is_access_pending = ((0 as i32)) != 0;
                (*(ac)).was_access_granted = ((1 as i32)) != 0;
                (*(ac)).is_access_allowed = ((1 as i32)) != 0;
            } else {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Explicit Qos, notifying user space\0".as_ptr()) as *const u8));
                (*(qos_context)).status = (((1 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setup successful but U-APSD failed\0".as_ptr()) as *const u8), ((b"hdd_wmm_sme_callback\0".as_ptr()) as *const u8));
            if (((4294967295 as u32)) == ((*(qos_context)).handle)) {
                (*(ac)).was_access_granted = ((1 as i32)) != 0;
                (*(ac)).is_access_allowed = ((1 as i32)) != 0;
                (*(ac)).has_access_failed = ((0 as i32)) != 0;
                (*(ac)).is_access_pending = ((0 as i32)) != 0;
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Explicit Qos, notifying user space\0".as_ptr()) as *const u8), ((b"hdd_wmm_sme_callback\0".as_ptr()) as *const u8));
                (*(qos_context)).status = (((20 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            hdd_wmm_disable_tl_uapsd(qos_context);
            break '__kf_sw_1;
        },
        100 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Release is complete\0".as_ptr()) as *const u8));
            if !(tspec_info).is_null() {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"flows still active\0".as_ptr()) as *const u8));
                memcpy((((((&raw mut (*(ac)).tspec)) as *mut sme_qos_wmmtspecinfo)) as *mut core::ffi::c_void), ((tspec_info) as *const core::ffi::c_void), (76u64));
                hdd_wmm_enable_tl_uapsd(qos_context);
            } else {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"last flow\0".as_ptr()) as *const u8));
                (*(ac)).is_tspec_valid = ((0 as i32)) != 0;
                (*(ac)).is_access_allowed = ((0 as i32)) != 0;
                hdd_wmm_disable_tl_uapsd(qos_context);
            }
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Explicit Qos, notifying user space\0".as_ptr()) as *const u8));
                (*(qos_context)).status = (((13 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            hdd_wmm_disable_inactivity_timer(qos_context);
            hdd_wmm_free_context(qos_context);
            break '__kf_sw_1;
        },
        101 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Release failure\0".as_ptr()) as *const u8));
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Explicit Qos, notifying user space\0".as_ptr()) as *const u8));
                (*(qos_context)).status = (((15 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            break '__kf_sw_1;
        },
        102 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"QOS Lost indication received\0".as_ptr()) as *const u8));
            (*(ac)).is_tspec_valid = ((0 as i32)) != 0;
            (*(ac)).is_access_allowed = ((0 as i32)) != 0;
            hdd_wmm_disable_tl_uapsd(qos_context);
            if (((4294967295 as u32)) == ((*(qos_context)).handle)) {
                (*(ac)).was_access_granted = ((0 as i32)) != 0;
                (*(ac)).has_access_failed = ((0 as i32)) != 0;
            } else {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Explicit Qos, notifying user space\0".as_ptr()) as *const u8));
                (*(qos_context)).status = (((18 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            hdd_wmm_disable_inactivity_timer(qos_context);
            hdd_wmm_free_context(qos_context);
            break '__kf_sw_1;
        },
        103 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Release pending\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        104 => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Release Invalid Params\0".as_ptr()) as *const u8), ((b"hdd_wmm_sme_callback\0".as_ptr()) as *const u8));
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                (*(qos_context)).status = (((16 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            break '__kf_sw_1;
        },
        200 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Modification is complete, notify TL\0".as_ptr()) as *const u8));
            if !(tspec_info).is_null() {
                (*(ac)).is_tspec_valid = ((1 as i32)) != 0;
                memcpy((((((&raw mut (*(ac)).tspec)) as *mut sme_qos_wmmtspecinfo)) as *mut core::ffi::c_void), ((tspec_info) as *const core::ffi::c_void), (76u64));
            }
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                (*(qos_context)).status = (((7 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            hdd_wmm_enable_tl_uapsd(qos_context);
            break '__kf_sw_1;
        },
        201 => '__kf_sw_1: {
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                (*(qos_context)).status = (((9 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            break '__kf_sw_1;
        },
        202 => '__kf_sw_1: {
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                (*(qos_context)).status = (((11 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            break '__kf_sw_1;
        },
        203 => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"modification pending\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        204 => '__kf_sw_1: {
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                (*(qos_context)).status = (((8 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            break '__kf_sw_1;
        },
        205 => '__kf_sw_1: {
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                (*(qos_context)).status = (((12 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            break '__kf_sw_1;
        },
        206 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        207 => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Modify successful but U-APSD failed\0".as_ptr()) as *const u8), ((b"hdd_wmm_sme_callback\0".as_ptr()) as *const u8));
            if (((4294967295 as u32)) != ((*(qos_context)).handle)) {
                (*(qos_context)).status = (((21 as i32)) as u32);
                hdd_wmm_notify_app(qos_context);
            }
            hdd_wmm_disable_tl_uapsd(qos_context);
            break '__kf_sw_1;
        },
        300 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        400 => '__kf_sw_1: {
            hdd_wmm_disable_tl_uapsd(qos_context);
            break '__kf_sw_1;
        },
        401 => '__kf_sw_1: {
            hdd_wmm_enable_tl_uapsd(qos_context);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected SME Status=%d\0".as_ptr()) as *const u8), ((b"hdd_wmm_sme_callback\0".as_ptr()) as *const u8), sme_status);
            {
                {
                }
            }
        },
    }
    if ((((((*(ac)).is_tspec_valid) as i32)) != 0) && ((((((*(ac)).tspec).ts_info).direction) == ((((1 as i32)) as u32))))) {
        (*(ac)).is_access_allowed = ((0 as i32)) != 0;
    }
    if ((((((((*(ac)).is_tspec_valid) as i32)) != 0) && ((((((*(ac)).tspec).ts_info).direction) != ((((1 as i32)) as u32)))))) || ((!((*(ac)).is_access_required)))) {
        (*(ac)).is_access_allowed = ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"complete, access for TL AC %d is%sallowed\0".as_ptr()) as *const u8), ac_type, (if ((((*(ac)).is_access_allowed) as i32)) != 0 { ((b" \0".as_ptr()) as *mut u8) } else { ((b" not \0".as_ptr()) as *mut u8) }));
    return (0 as u32);
}

// source line 1061
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmmps_helper(mut adapter: *mut hdd_adapter, mut ptr: *mut u8) -> i32 {
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL\0".as_ptr()) as *const u8), ((b"hdd_wmmps_helper\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(ptr).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ptr is NULL\0".as_ptr()) as *const u8), ((b"hdd_wmmps_helper\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(adapter)).configured_psb = (((((((*(ptr).wrapping_offset(((9 as i32)) as isize))) as i32)).wrapping_sub((48 as i32)))) as u8);
    (*(adapter)).psb_changed = (((255 as i32)) as u8);
    return (0 as i32);
}

// source line 1085
unsafe extern "C" fn __hdd_wmm_do_implicit_qos(mut qos_context: *mut hdd_wmm_qos_context) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ac_type: u32 = 0 as u32;
    let mut ac: *mut hdd_wmm_ac_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_ac_status);
    let mut sme_status: u32 = 0 as u32;
    let mut tspec: sme_qos_wmmtspecinfo = core::mem::zeroed::<sme_qos_wmmtspecinfo>();
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut status: u32 = (0 as u32);
    let mut dir_ac: u8 = 0 as u8;
    let mut mask: u8 = (0 as u8);
    let mut nom_msdu_size_ac: u16 = (0 as u16);
    let mut rate_ac: u32 = (0 as u32);
    let mut sba_ac: u16 = (0 as u16);
    let mut uapsd_value: u32 = (0 as u32);
    let mut is_ts_burst_enable: bool = false;
    let mut ack_policy: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Entered, context %pK\0".as_ptr()) as *const u8), qos_context);
    adapter = (*(qos_context)).adapter;
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    mac_handle = (*(hdd_ctx)).mac_handle;
    ac_type = (*(qos_context)).ac_type;
    ac = (((((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))) as *mut hdd_wmm_ac_status);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"adapter %pK ac_type %d\0".as_ptr()) as *const u8), adapter, ac_type);
    if (!((*(ac)).is_access_needed)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AC %d doesn't need service\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8), ac_type);
        (*(qos_context)).magic = (0 as u32);
        __qdf_mem_free(((qos_context) as *mut core::ffi::c_void));
        return;
    }
    (*(ac)).is_access_pending = ((1 as i32)) != 0;
    (*(ac)).is_access_needed = ((0 as i32)) != 0;
    memset((((((&raw mut (tspec))) as *mut sme_qos_wmmtspecinfo)) as *mut core::ffi::c_void), (0 as i32), (76u64));
    ((tspec).ts_info).psb = (*(adapter)).configured_psb;
    match ((ac_type) as i128) {
        3 => '__kf_sw_1: {
            ((tspec).ts_info).up = (((6 as i32)) as u32);
            if (((255 as i32)) == ((((*(adapter)).configured_psb) as i32))) {
                status = ucfg_mlme_get_wmm_uapsd_mask((*(hdd_ctx)).psoc, (((&raw mut (mask))) as *mut u8));
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_mask failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                    return;
                }
                ((tspec).ts_info).psb = (((if (((((mask) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
            }
            status = ucfg_mlme_get_wmm_dir_ac_vo((*(hdd_ctx)).psoc, (((&raw mut (dir_ac))) as *mut u8));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get infra_dir_ac_vo failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            ((tspec).ts_info).direction = ((dir_ac) as u32);
            ((tspec).ts_info).tid = (((255 as i32)) as u8);
            status = ucfg_mlme_get_wmm_uapsd_vo_srv_intv((*(hdd_ctx)).psoc, (((&raw mut (uapsd_value))) as *mut u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_srv_intv failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).min_service_interval = uapsd_value;
            status = ucfg_mlme_get_wmm_uapsd_vo_sus_intv((*(hdd_ctx)).psoc, (((&raw mut (uapsd_value))) as *mut u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_vo_sus_intv failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).suspension_interval = uapsd_value;
            status = ucfg_mlme_get_wmm_mean_data_rate_ac_vo((*(hdd_ctx)).psoc, (((&raw mut (rate_ac))) as *mut u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get mean_data_rate_ac_vo failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).mean_data_rate = rate_ac;
            status = ucfg_mlme_get_wmm_min_phy_rate_ac_vo((*(hdd_ctx)).psoc, (((&raw mut (rate_ac))) as *mut u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get min_phy_rate_ac_vo failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).min_phy_rate = rate_ac;
            status = ucfg_mlme_get_wmm_nom_msdu_size_ac_vo((*(hdd_ctx)).psoc, (((&raw mut (nom_msdu_size_ac))) as *mut u16));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get nom_msdu_size_ac_vo failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).nominal_msdu_size = nom_msdu_size_ac;
            status = ucfg_mlme_get_wmm_sba_ac_vo((*(hdd_ctx)).psoc, (((&raw mut (sba_ac))) as *mut u16));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get sba_ac_vo failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).surplus_bw_allowance = sba_ac;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((tspec).ts_info).up = (((5 as i32)) as u32);
            if (((255 as i32)) == ((((*(adapter)).configured_psb) as i32))) {
                status = ucfg_mlme_get_wmm_uapsd_mask((*(hdd_ctx)).psoc, (((&raw mut (mask))) as *mut u8));
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_mask failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                    return;
                }
                ((tspec).ts_info).psb = (((if (((((mask) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
            }
            status = ucfg_mlme_get_wmm_dir_ac_vi((*(hdd_ctx)).psoc, (((&raw mut (dir_ac))) as *mut u8));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get infra_dir_ac_vi failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            ((tspec).ts_info).direction = ((dir_ac) as u32);
            ((tspec).ts_info).tid = (((255 as i32)) as u8);
            status = ucfg_mlme_get_wmm_uapsd_vi_srv_intv((*(hdd_ctx)).psoc, (((&raw mut (uapsd_value))) as *mut u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_vi_srv_intv failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).min_service_interval = uapsd_value;
            status = ucfg_mlme_get_wmm_uapsd_vi_sus_intv((*(hdd_ctx)).psoc, (((&raw mut (uapsd_value))) as *mut u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_vi_sus_intv failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).suspension_interval = uapsd_value;
            status = ucfg_mlme_get_wmm_mean_data_rate_ac_vi((*(hdd_ctx)).psoc, (((&raw mut (rate_ac))) as *mut u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get mean_data_rate_ac_vi failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).mean_data_rate = rate_ac;
            status = ucfg_mlme_get_wmm_min_phy_rate_ac_vi((*(hdd_ctx)).psoc, (((&raw mut (rate_ac))) as *mut u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get min_phy_rate_ac_vi failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).min_phy_rate = rate_ac;
            status = ucfg_mlme_get_wmm_nom_msdu_size_ac_vi((*(hdd_ctx)).psoc, (((&raw mut (nom_msdu_size_ac))) as *mut u16));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get nom_msdu_size_ac_vi failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).nominal_msdu_size = nom_msdu_size_ac;
            status = ucfg_mlme_get_wmm_sba_ac_vi((*(hdd_ctx)).psoc, (((&raw mut (sba_ac))) as *mut u16));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get sba_ac_vi failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).surplus_bw_allowance = sba_ac;
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            ((tspec).ts_info).up = (((1 as i32)) as u32);
            if (((255 as i32)) == ((((*(adapter)).configured_psb) as i32))) {
                status = ucfg_mlme_get_wmm_uapsd_mask((*(hdd_ctx)).psoc, (((&raw mut (mask))) as *mut u8));
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_mask failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                    return;
                }
                ((tspec).ts_info).psb = (((if (((((mask) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
            }
            status = ucfg_mlme_get_wmm_dir_ac_bk((*(hdd_ctx)).psoc, (((&raw mut (dir_ac))) as *mut u8));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get infra_dir_ac_bk failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            ((tspec).ts_info).direction = ((dir_ac) as u32);
            ((tspec).ts_info).tid = (((255 as i32)) as u8);
            status = ucfg_mlme_get_wmm_uapsd_bk_srv_intv((*(hdd_ctx)).psoc, (((&raw mut (uapsd_value))) as *mut u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_bk_srv_intv failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).min_service_interval = uapsd_value;
            status = ucfg_mlme_get_wmm_uapsd_bk_sus_intv((*(hdd_ctx)).psoc, (((&raw mut (uapsd_value))) as *mut u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_bk_sus_intv failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).suspension_interval = uapsd_value;
            status = ucfg_mlme_get_wmm_mean_data_rate_ac_bk((*(hdd_ctx)).psoc, (((&raw mut (rate_ac))) as *mut u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get mean_data_rate_ac_bk failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).mean_data_rate = rate_ac;
            status = ucfg_mlme_get_wmm_min_phy_rate_ac_bk((*(hdd_ctx)).psoc, (((&raw mut (rate_ac))) as *mut u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get min_phy_rate_ac_bk failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).min_phy_rate = rate_ac;
            status = ucfg_mlme_get_wmm_nom_msdu_size_ac_bk((*(hdd_ctx)).psoc, (((&raw mut (nom_msdu_size_ac))) as *mut u16));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get nom_msdu_size_ac_bk failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).nominal_msdu_size = nom_msdu_size_ac;
            status = ucfg_mlme_get_wmm_sba_ac_bk((*(hdd_ctx)).psoc, (((&raw mut (sba_ac))) as *mut u16));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get sba_ac_bk failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).surplus_bw_allowance = sba_ac;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ((tspec).ts_info).up = (0 as u32);
            if (((255 as i32)) == ((((*(adapter)).configured_psb) as i32))) {
                status = ucfg_mlme_get_wmm_uapsd_mask((*(hdd_ctx)).psoc, (((&raw mut (mask))) as *mut u8));
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_mask failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                    return;
                }
                ((tspec).ts_info).psb = (((if (((((mask) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
            }
            status = ucfg_mlme_get_wmm_dir_ac_be((*(hdd_ctx)).psoc, (((&raw mut (dir_ac))) as *mut u8));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get infra_dir_ac_be failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            ((tspec).ts_info).direction = ((dir_ac) as u32);
            ((tspec).ts_info).tid = (((255 as i32)) as u8);
            status = ucfg_mlme_get_wmm_uapsd_be_srv_intv((*(hdd_ctx)).psoc, (((&raw mut (uapsd_value))) as *mut u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_vi_srv_intv failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).min_service_interval = uapsd_value;
            status = ucfg_mlme_get_wmm_uapsd_be_sus_intv((*(hdd_ctx)).psoc, (((&raw mut (uapsd_value))) as *mut u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_vi_sus_intv failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).suspension_interval = uapsd_value;
            status = ucfg_mlme_get_wmm_mean_data_rate_ac_be((*(hdd_ctx)).psoc, (((&raw mut (rate_ac))) as *mut u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get mean_data_rate_ac_be failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).mean_data_rate = rate_ac;
            status = ucfg_mlme_get_wmm_min_phy_rate_ac_be((*(hdd_ctx)).psoc, (((&raw mut (rate_ac))) as *mut u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get min_phy_rate_ac_be failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).min_phy_rate = rate_ac;
            status = ucfg_mlme_get_wmm_nom_msdu_size_ac_be((*(hdd_ctx)).psoc, (((&raw mut (nom_msdu_size_ac))) as *mut u16));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get nom_msdu_size_ac_be failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).nominal_msdu_size = nom_msdu_size_ac;
            status = ucfg_mlme_get_wmm_sba_ac_be((*(hdd_ctx)).psoc, (((&raw mut (sba_ac))) as *mut u16));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get sba_ac_be failed\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
                return;
            }
            (tspec).surplus_bw_allowance = sba_ac;
            break '__kf_sw_1;
        },
    }
    ucfg_mlme_get_inactivity_interval((*(hdd_ctx)).psoc, (((&raw mut (uapsd_value))) as *mut u32));
    (tspec).inactivity_interval = uapsd_value;
    ucfg_mlme_get_is_ts_burst_size_enable((*(hdd_ctx)).psoc, (((&raw mut (is_ts_burst_enable))) as *mut bool));
    ((tspec).ts_info).burst_size_defn = ((is_ts_burst_enable) as u8);
    ucfg_mlme_get_ts_info_ack_policy((*(hdd_ctx)).psoc, (((&raw mut (ack_policy))) as *mut u32));
    match ((ack_policy) as i128) {
        0 => '__kf_sw_2: {
            ((tspec).ts_info).ack_policy = (0 as u32);
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            ((tspec).ts_info).ack_policy = (((3 as i32)) as u32);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            ((tspec).ts_info).ack_policy = (0 as u32);
        },
    }
    if ((((tspec).ts_info).ack_policy) == ((((3 as i32)) as u32))) {
        if (!(sme_qos_is_ts_info_ack_policy_valid(mac_handle, (((&raw mut (tspec))) as *mut sme_qos_wmmtspecinfo), (*((*(adapter)).deflink)).vdev_id))) {
            ((tspec).ts_info).ack_policy = (0 as u32);
        }
    }
    mutex_lock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    list_add((((&raw mut (*(qos_context)).node)) as *mut list_head), (((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head));
    mutex_unlock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    sme_status = sme_qos_setup_req(mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32), (((&raw mut (tspec))) as *mut sme_qos_wmmtspecinfo), Some(hdd_wmm_sme_callback), ((qos_context) as *mut core::ffi::c_void), ((tspec).ts_info).up, (((&raw mut (*(qos_context)).flow_id)) as *mut u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"sme_qos_setup_req returned %d flowid %d\0".as_ptr()) as *const u8), sme_status, (*(qos_context)).flow_id);
    let __kf_sw_s_3: usize = match ((sme_status) as i128) {
        5 => 0,
        8 => 1,
        2 => 2,
        7 => 3,
        1 => 4,
        _ => 5,
    };
    '__kf_sw_3: {
        if __kf_sw_s_3 <= 1 {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Setup is pending, no further work\0".as_ptr()) as *const u8));
            break '__kf_sw_3;
        }
        if __kf_sw_s_3 <= 2 {
            hdd_wmm_disable_inactivity_timer(qos_context);
            hdd_wmm_free_context(qos_context);
        }
        if __kf_sw_s_3 <= 4 {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Setup is complete, notify TL\0".as_ptr()) as *const u8));
            (*(ac)).is_access_allowed = ((1 as i32)) != 0;
            (*(ac)).was_access_granted = ((1 as i32)) != 0;
            (*(ac)).is_access_pending = ((0 as i32)) != 0;
            break '__kf_sw_3;
        }
        if __kf_sw_s_3 <= 5 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected SME Status=%d\0".as_ptr()) as *const u8), ((b"__hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8), sme_status);
            {
                {
                }
            }
        }
    }
}

// source line 1522
unsafe extern "C" fn hdd_wmm_do_implicit_qos(mut work: *mut work_struct) {
    let mut qos_ctx: *mut hdd_wmm_qos_context = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_wmm_qos_context) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    if (((*(qos_ctx)).magic) != ((((1464683864 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid QoS Context\0".as_ptr()) as *const u8), ((b"hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
        return;
    }
    if (__osif_vdev_sync_op_start((*((*(qos_ctx)).adapter)).dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    __hdd_wmm_do_implicit_qos(qos_ctx);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_wmm_do_implicit_qos\0".as_ptr()) as *const u8));
}

// source line 1542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_send_dscp_up_map_to_fw(mut adapter: *mut hdd_adapter) -> u32 {
    let mut dscp_to_up_map: *mut u32 = (((&raw mut (*(adapter)).dscp_to_up_map)) as *mut u32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret: i32 = 0 as i32;
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((70 as i32)) as u32), ((b"hdd_send_dscp_up_map_to_fw\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        ret = os_if_fwol_send_dscp_up_map_to_fw(vdev, dscp_to_up_map);
        __hdd_objmgr_put_vdev_by_user(vdev, (((70 as i32)) as u32), ((b"hdd_send_dscp_up_map_to_fw\0".as_ptr()) as *const u8));
        if (((ret) != 0) && (((ret) != (((95 as i32)).wrapping_neg())))) {
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 1569
#[inline(always)]
unsafe extern "C" fn hdd_fill_dscp_to_up_map(mut dscp_to_up_map: *mut u32) {
    let mut dscp: u8 = 0 as u8;
    {
        dscp = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dscp; let __nv = (__old).wrapping_add(1); dscp = __nv; __old }; }
            if !(((((dscp) as i32)) <= ((63 as i32)))) { break '__kf_loop_1; }
            (*(dscp_to_up_map).wrapping_offset((dscp) as isize)) = ((((((dscp) as i32)) >> (((3 as i32)) as u32))) as u32);
        }
    }
    (*(dscp_to_up_map).wrapping_offset(((46 as i32)) as isize)) = (((6 as i32)) as u32);
}

// source line 1597
#[inline(always)]
unsafe extern "C" fn hdd_custom_dscp_up_map(mut dscp_to_up_map: *mut u32) -> u32 {
    (*(dscp_to_up_map).wrapping_offset(((10 as i32)) as isize)) = (0 as u32);
    (*(dscp_to_up_map).wrapping_offset(((12 as i32)) as isize)) = (0 as u32);
    (*(dscp_to_up_map).wrapping_offset(((14 as i32)) as isize)) = (0 as u32);
    (*(dscp_to_up_map).wrapping_offset(((16 as i32)) as isize)) = (0 as u32);
    (*(dscp_to_up_map).wrapping_offset(((18 as i32)) as isize)) = (((3 as i32)) as u32);
    (*(dscp_to_up_map).wrapping_offset(((20 as i32)) as isize)) = (((3 as i32)) as u32);
    (*(dscp_to_up_map).wrapping_offset(((22 as i32)) as isize)) = (((3 as i32)) as u32);
    (*(dscp_to_up_map).wrapping_offset(((24 as i32)) as isize)) = (((4 as i32)) as u32);
    (*(dscp_to_up_map).wrapping_offset(((26 as i32)) as isize)) = (((4 as i32)) as u32);
    (*(dscp_to_up_map).wrapping_offset(((28 as i32)) as isize)) = (((4 as i32)) as u32);
    (*(dscp_to_up_map).wrapping_offset(((30 as i32)) as isize)) = (((4 as i32)) as u32);
    (*(dscp_to_up_map).wrapping_offset(((44 as i32)) as isize)) = (((6 as i32)) as u32);
    (*(dscp_to_up_map).wrapping_offset(((48 as i32)) as isize)) = (((7 as i32)) as u32);
    return (0 as u32);
}

// source line 1643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_dscp_initial_state(mut adapter: *mut hdd_adapter) -> u32 {
    let mut dscp_to_up_map: *mut u32 = (((&raw mut (*(adapter)).dscp_to_up_map)) as *mut u32);
    let mut psoc: *mut wlan_objmgr_psoc = (*((*(adapter)).hdd_ctx)).psoc;
    let mut status: u32 = (0 as u32);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc handle\0".as_ptr()) as *const u8), ((b"hdd_wmm_dscp_initial_state\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    hdd_fill_dscp_to_up_map(dscp_to_up_map);
    if ((hdd_custom_dscp_up_map(dscp_to_up_map)) == ((0 as u32))) {
        status = hdd_send_dscp_up_map_to_fw(adapter);
    }
    return status;
}

// source line 1674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_adapter_init(mut adapter: *mut hdd_adapter) -> u32 {
    let mut ac_status: *mut hdd_wmm_ac_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_ac_status);
    let mut ac_type: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    hdd_wmm_dscp_initial_state(adapter);
    ((*(adapter)).hdd_wmm_status).qap = ((0 as i32)) != 0;
    INIT_LIST_HEAD((((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex), ((b"&adapter->hdd_wmm_status.mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        ac_type = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ac_type; let __nv = (__old).wrapping_add(1); ac_type = __nv; __old }; }
            if !(((ac_type) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            ac_status = (((((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))) as *mut hdd_wmm_ac_status);
            (*(ac_status)).is_access_required = ((0 as i32)) != 0;
            (*(ac_status)).is_access_needed = ((0 as i32)) != 0;
            (*(ac_status)).is_access_pending = ((0 as i32)) != 0;
            (*(ac_status)).has_access_failed = ((0 as i32)) != 0;
            (*(ac_status)).was_access_granted = ((0 as i32)) != 0;
            (*(ac_status)).is_access_allowed = ((0 as i32)) != 0;
            (*(ac_status)).is_tspec_valid = ((0 as i32)) != 0;
            (*(ac_status)).is_uapsd_info_valid = ((0 as i32)) != 0;
        }
    }
    (*(adapter)).configured_psb = (((255 as i32)) as u8);
    return (0 as u32);
}

// source line 1714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_adapter_clear(mut adapter: *mut hdd_adapter) -> u32 {
    let mut ac_status: *mut hdd_wmm_ac_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_ac_status);
    let mut ac_type: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    {
        ac_type = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ac_type; let __nv = (__old).wrapping_add(1); ac_type = __nv; __old }; }
            if !(((ac_type) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            ac_status = (((((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))) as *mut hdd_wmm_ac_status);
            (*(ac_status)).is_access_required = ((0 as i32)) != 0;
            (*(ac_status)).is_access_needed = ((0 as i32)) != 0;
            (*(ac_status)).is_access_pending = ((0 as i32)) != 0;
            (*(ac_status)).has_access_failed = ((0 as i32)) != 0;
            (*(ac_status)).was_access_granted = ((0 as i32)) != 0;
            (*(ac_status)).is_access_allowed = ((0 as i32)) != 0;
            (*(ac_status)).is_tspec_valid = ((0 as i32)) != 0;
            (*(ac_status)).is_uapsd_info_valid = ((0 as i32)) != 0;
        }
    }
    return (0 as u32);
}

// source line 1743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_adapter_close(mut adapter: *mut hdd_adapter) -> u32 {
    let mut qos_context: *mut hdd_wmm_qos_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_qos_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    '__kf_loop_1: while (!((list_empty((((((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head)) as *const list_head))) != 0)) {
        qos_context = { {
}
((((((((*((((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_wmm_qos_context) };
        hdd_wmm_disable_inactivity_timer(qos_context);
        if (((((*(qos_context)).handle) == ((4294967295 as u32)))) && ((((*(qos_context)).magic) == ((((1464683864 as i32)) as u32))))) {
            cds_flush_work((((((&raw mut (*(qos_context)).implicit_qos_work)) as *mut work_struct)) as *mut core::ffi::c_void));
        }
        hdd_wmm_free_context(qos_context);
    }
    return (0 as u32);
}

// source line 1782
#[inline(always)]
unsafe extern "C" fn hdd_check_upgrade_vo_vi_qos(mut adapter: *mut hdd_adapter, mut user_pri: *mut u32) {
    match (((*(adapter)).udp_qos_upgrade_type) as i128) {
        2 => '__kf_sw_1: {
            if (((*(user_pri))) < (qca_wlan_ac_to_sme_qos((*(adapter)).upgrade_udp_qos_threshold))) {
                (*(user_pri)) = qca_wlan_ac_to_sme_qos((*(adapter)).upgrade_udp_qos_threshold);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (((*(user_pri))) < (qca_wlan_ac_to_sme_qos((((2 as i32)) as u8)))) {
                (*(user_pri)) = qca_wlan_ac_to_sme_qos((*(adapter)).upgrade_udp_qos_threshold);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1818
#[inline(always)]
unsafe extern "C" fn hdd_check_and_upgrade_udp_qos(mut adapter: *mut hdd_adapter, mut skb: *mut sk_buff, mut user_pri: *mut u32) {
    if (!((((((qdf_nbuf_is_ipv4_udp_pkt(skb)) as i32)) != 0) || ((((qdf_nbuf_is_ipv6_udp_pkt(skb)) as i32)) != 0)))) {
        return;
    }
    match (((((*(adapter)).upgrade_udp_qos_threshold) as i32)) as i128) {
        1 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            if (((*(user_pri))) == (qca_wlan_ac_to_sme_qos((((1 as i32)) as u8)))) {
                (*(user_pri)) = qca_wlan_ac_to_sme_qos((0 as u8));
            }
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            hdd_check_upgrade_vo_vi_qos(adapter, user_pri);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1860
unsafe extern "C" fn hdd_wmm_classify_critical_pkt(mut skb: *mut sk_buff, mut user_pri: *mut u32, mut is_critical: *mut bool) {
    let mut proto_subtype: u32 = 0 as u32;
    if qdf_nbuf_is_ipv4_eapol_pkt(skb) {
        (*(is_critical)) = ((1 as i32)) != 0;
        (*(user_pri)) = (((6 as i32)) as u32);
    } else {
        if qdf_nbuf_is_ipv4_arp_pkt(skb) {
            (*(is_critical)) = ((1 as i32)) != 0;
            (*(user_pri)) = (0 as u32);
        } else {
            if qdf_nbuf_is_ipv4_dhcp_pkt(skb) {
                (*(is_critical)) = ((1 as i32)) != 0;
                (*(user_pri)) = (0 as u32);
            } else {
                if qdf_nbuf_is_ipv6_dhcp_pkt(skb) {
                    (*(is_critical)) = ((1 as i32)) != 0;
                    (*(user_pri)) = (0 as u32);
                } else {
                    if qdf_nbuf_is_icmpv6_pkt(skb) {
                        proto_subtype = qdf_nbuf_get_icmpv6_subtype(skb);
                        match ((proto_subtype) as i128) {
                            22 | 21 => '__kf_sw_1: {
                                (*(is_critical)) = ((1 as i32)) != 0;
                                (*(user_pri)) = (0 as u32);
                                break '__kf_sw_1;
                            },
                            _ => '__kf_sw_1: {
                                break '__kf_sw_1;
                            },
                        }
                    }
                }
            }
        }
    }
}

// source line 1903
#[inline(always)]
unsafe extern "C" fn hdd_wmm_traffic_end_indication_is_enable(mut adapter: *mut hdd_adapter) -> bool {
    return core::hint::unlikely((*(adapter)).traffic_end_ind_en);
}

// source line 1916
unsafe extern "C" fn hdd_wmm_get_user_priority_from_ip_tos(mut adapter: *mut hdd_adapter, mut skb: *mut sk_buff, mut user_pri: *mut u32) {
    let mut dscp: u8 = 0 as u8;
    let mut tos: u8 = 0 as u8;
    let mut eth_hdr: *mut generic_ethhdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut generic_ethhdr);
    let mut ip_hdr: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut ipv6hdr: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut pkt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    pkt = (*(skb)).data;
    eth_hdr = ((pkt) as *mut generic_ethhdr);
    if ((((core::ptr::read_unaligned(((&raw mut ((*(eth_hdr)).eth_II).h_proto)) as *const u16)) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        ip_hdr = ((((((pkt).wrapping_offset(((14u64)) as isize))) as *mut u8)) as *mut iphdr);
        tos = (*(ip_hdr)).tos;
    } else {
        if ((((core::ptr::read_unaligned(((&raw mut ((*(eth_hdr)).eth_II).h_proto)) as *const u16)) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            ipv6hdr = ipv6_hdr(((skb) as *const sk_buff));
            tos = ((((((((((__fswab16((*(((ipv6hdr) as *const u16))))) as i32)) as u16)) as i32)) >> (((4 as i32)) as u32))) as u8);
        } else {
            if ((((((((((((((((__fswab16(core::ptr::read_unaligned(((&raw mut ((*(eth_hdr)).eth_II).h_proto)) as *const u16))) as i32)) as u16)) as i32)) < ((1536 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(eth_hdr)).eth_8023).h_snap)) as *mut wlan_snap_hdr)).dsap)) as *const u8)) as u32)) == ((170 as u32)))))) && (((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(eth_hdr)).eth_8023).h_snap)) as *mut wlan_snap_hdr)).ssap)) as *const u8)) as u32)) == ((170 as u32)))))) && (((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(eth_hdr)).eth_8023).h_snap)) as *mut wlan_snap_hdr)).ctrl)) as *const u8)) as i32)) == ((3 as i32)))))) && (((((core::ptr::read_unaligned(((&raw mut ((*(eth_hdr)).eth_8023).h_proto)) as *const u16)) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))))) {
                ip_hdr = ((((((pkt).wrapping_offset(((22u64)) as isize))) as *mut u8)) as *mut iphdr);
                tos = (*(ip_hdr)).tos;
            } else {
                if ((((core::ptr::read_unaligned(((&raw mut ((*(eth_hdr)).eth_II).h_proto)) as *const u16)) as i32)) == ((((((((((129 as i32)) as u16)) as i32)) as u16)) as i32))) {
                    if ((((((*(eth_hdr)).eth_IIv).h_vlan_encapsulated_proto) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
                        ip_hdr = ((((((pkt).wrapping_offset(((18u64)) as isize))) as *mut u8)) as *mut iphdr);
                        tos = (*(ip_hdr)).tos;
                    } else {
                        if ((((((((((((((((__fswab16(((*(eth_hdr)).eth_IIv).h_vlan_encapsulated_proto)) as i32)) as u16)) as i32)) < ((1536 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(eth_hdr)).eth_8023v).h_snap)) as *mut wlan_snap_hdr)).dsap)) as *const u8)) as u32)) == ((170 as u32)))))) && (((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(eth_hdr)).eth_8023v).h_snap)) as *mut wlan_snap_hdr)).ssap)) as *const u8)) as u32)) == ((170 as u32)))))) && (((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(eth_hdr)).eth_8023v).h_snap)) as *mut wlan_snap_hdr)).ctrl)) as *const u8)) as i32)) == ((3 as i32)))))) && (((((core::ptr::read_unaligned(((&raw mut ((*(eth_hdr)).eth_8023v).h_proto)) as *const u16)) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))))) {
                            ip_hdr = ((((((pkt).wrapping_offset(((26u64)) as isize))) as *mut u8)) as *mut iphdr);
                            tos = (*(ip_hdr)).tos;
                        } else {
                            tos = (0 as u8);
                        }
                    }
                } else {
                    if ((((core::ptr::read_unaligned(((&raw mut ((*(eth_hdr)).eth_II).h_proto)) as *const u16)) as i32)) == ((((((((((36488 as i32)) as u16)) as i32)) as u16)) as i32))) {
                        tos = (((192 as i32)) as u8);
                    } else {
                        tos = (0 as u8);
                    }
                }
            }
        }
    }
    dscp = ((((((((tos) as i32)) >> (((2 as i32)) as u32))) & ((63 as i32)))) as u8);
    if hdd_wmm_traffic_end_indication_is_enable(adapter) {
        psoc = (*((*(adapter)).hdd_ctx)).psoc;
        ucfg_dp_traffic_end_indication_update_dscp(psoc, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (dscp))) as *mut u8));
    }
    (*(user_pri)) = (*((((&raw mut (*(adapter)).dscp_to_up_map)) as *mut u32)).wrapping_offset((dscp) as isize));
}

// source line 2049
unsafe extern "C" fn hdd_wmm_classify_pkt(mut adapter: *mut hdd_adapter, mut skb: *mut sk_buff, mut user_pri: *mut u32, mut is_critical: *mut bool) {
    hdd_wmm_classify_critical_pkt(skb, user_pri, is_critical);
    if (((0 as i32)) == ((((*(is_critical))) as i32))) {
        ucfg_dp_fim_update_metadata(skb, (*((*(adapter)).deflink)).vdev);
        if (!(ucfg_dp_fpm_check_tid_override_tagged(skb))) {
            hdd_wmm_get_user_priority_from_ip_tos(adapter, skb, user_pri);
            hdd_check_and_upgrade_udp_qos(adapter, skb, user_pri);
        }
    }
}

// source line 2070
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_classify_pkt_cb(mut adapter: *mut core::ffi::c_void, mut skb: *mut sk_buff) {
    let mut user_pri: u32 = (0 as u32);
    let mut is_critical: bool = ((0 as i32)) != 0;
    hdd_wmm_classify_critical_pkt(skb, (((&raw mut (user_pri))) as *mut u32), (((&raw mut (is_critical))) as *mut bool));
    if is_critical {
        (*(skb)).priority = user_pri;
        __anon_rec_099dc4e4abc5::__bf_set_is_critical((((&raw mut ((((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).flags).bits)) as *mut __anon_rec_099dc4e4abc5), (((1 as i32)) as u8));
    }
}

// source line 2096
unsafe extern "C" fn hdd_get_tx_queue_for_ac(mut adapter: *mut hdd_adapter, mut skb: *mut sk_buff, mut ac: u16) -> u16 {
    let mut sk: *mut sock = (*(skb)).sk;
    let mut new_index: i32 = 0 as i32;
    let mut cpu: i32 = qdf_get_smp_processor_id();
    let mut stats: *mut hdd_tx_rx_stats = (((&raw mut ((*((*(adapter)).deflink)).hdd_stats).tx_rx_stats)) as *mut hdd_tx_rx_stats);
    if core::hint::unlikely(((((ac) as i32)) == ((4 as i32)))) {
        return (((16 as i32)) as u16);
    }
    if (!(!(sk).is_null())) {
        if core::hint::unlikely((((!((sk_buff::__bf_get_sw_hash(((skb) as *const sk_buff))) != 0))) && ((!((sk_buff::__bf_get_l4_hash(((skb) as *const sk_buff))) != 0))))) {
            { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((cpu) as isize))).inv_sk_and_skb_hash)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            return ((((((ac) as i32)).wrapping_mul((4 as i32)))) as u16);
        }
        { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((cpu) as isize))).qselect_existing_skb_hash)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        return ((((((((((ac) as i32)).wrapping_mul((4 as i32)))) as u32)).wrapping_add(reciprocal_scale((*(skb)).hash, (((4 as i32)) as u32))))) as u16);
    }
    if ((((((((*(sk)).__sk_common).skc_tx_queue_mapping) as i32)) != ((((((!((0 as u32)))) as u16)) as i32)))) && (((((((*(sk)).__sk_common).skc_tx_queue_mapping) as i32)) < ((17 as i32))))) {
        { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((cpu) as isize))).qselect_sk_tx_map)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        return ((*(sk)).__sk_common).skc_tx_queue_mapping;
    }
    { let __lp = ((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((cpu) as isize))).qselect_skb_hash_calc)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    new_index = ((((((((((ac) as i32)).wrapping_mul((4 as i32)))) as u32)).wrapping_add(reciprocal_scale(skb_get_hash(skb), (((4 as i32)) as u32))))) as i32);
    if (((((sk_fullsock(((sk) as *const sock))) as i32)) != 0) && (!({ { let mut __UNIQUE_ID_rcu_1203: *mut dst_entry = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(sk)).sk_dst_cache)) as *mut *mut dst_entry)) as *const *mut dst_entry)) as *const *mut dst_entry) };
__UNIQUE_ID_rcu_1203 } }).is_null())) {
        sk_tx_queue_set(sk, new_index);
    }
    return ((new_index) as u16);
}

// source line 2155
unsafe extern "C" fn __hdd_get_queue_index(mut up: u16) -> u16 {
    if core::hint::unlikely(((((up) as u64)) >= ((8 as u64)))) {
        return (((2 as i32)) as u16);
    }
    return (((*((((&raw const (hdd_linux_up_to_ac_map))) as *const u8)).wrapping_offset((up) as isize))) as u16);
}

// source line 2173
unsafe extern "C" fn hdd_get_queue_index(mut up: u16, mut is_critical: bool) -> u16 {
    if core::hint::unlikely(is_critical) {
        return (((4 as i32)) as u16);
    }
    return __hdd_get_queue_index(up);
}

// source line 2197
#[inline(always)]
unsafe extern "C" fn hdd_update_pkt_pure_ack_info(mut skb: *mut sk_buff) {
    if core::hint::unlikely(qdf_nbuf_is_ipv4_v6_pure_tcp_ack(skb)) {
        __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((9 as i32)) as u8));
    }
}

// source line 2233
#[inline(always)]
unsafe extern "C" fn hdd_update_pkt_priority_with_inspection(mut skb: *mut sk_buff, mut up: u32) {
    (*(skb)).priority = up;
}

// source line 2240
unsafe extern "C" fn __hdd_wmm_select_queue(mut dev: *mut net_device, mut skb: *mut sk_buff) -> u16 {
    let mut up: u32 = (0 as u32);
    let mut index: u16 = 0 as u16;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut is_critical: bool = ((0 as i32)) != 0;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    if core::hint::unlikely((((!(!(hdd_ctx).is_null()))) || ((((cds_is_driver_transitioning()) as i32)) != 0))) {
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"driver is transitioning! Using default(BE) queue.\0".as_ptr()) as *const u8));
        (*(skb)).priority = (0 as u32);
        return (((8 as i32)) as u16);
    }
    hdd_update_pkt_pure_ack_info(skb);
    hdd_wmm_classify_pkt(adapter, skb, (((&raw mut (up))) as *mut u32), (((&raw mut (is_critical))) as *mut bool));
    hdd_update_pkt_priority_with_inspection(skb, up);
    index = hdd_get_queue_index(((up) as u16), is_critical);
    return hdd_get_tx_queue_for_ac(adapter, skb, index);
}

// source line 2267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_select_queue(mut dev: *mut net_device, mut skb: *mut sk_buff) -> u16 {
    let mut q_index: u16 = __hdd_wmm_select_queue(dev, skb);
    return q_index;
}

// source line 2278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_select_queue(mut dev: *mut net_device, mut skb: *mut sk_buff, mut sb_dev: *mut net_device) -> u16 {
    return hdd_wmm_select_queue(dev, skb);
}

// source line 2320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_acquire_access_required(mut adapter: *mut hdd_adapter, mut ac_type: u32) {
    match ((ac_type) as i128) {
        0 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(adapter)).psb_changed)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((241 as i32)))) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(adapter)).psb_changed)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((242 as i32)))) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(adapter)).psb_changed)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((244 as i32)))) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(adapter)).psb_changed)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((248 as i32)))) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid AC Type\0".as_ptr()) as *const u8), ((b"hdd_wmm_acquire_access_required\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
}

// source line 2361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_acquire_access(mut adapter: *mut hdd_adapter, mut ac_type: u32, mut granted: *mut bool) -> u32 {
    let mut qos_context: *mut hdd_wmm_qos_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_qos_context);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut is_implicit_qos_enabled: bool = ((0 as i32)) != 0;
    hdd_ctx = (*(adapter)).hdd_ctx;
    qdf_trace_msg((((59 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Entered for AC %d\0".as_ptr()) as *const u8), ((b"hdd_wmm_acquire_access\0".as_ptr()) as *const u8), ac_type);
    if (((((!(hdd_wmm_is_active(adapter)))) || ((!(is_implicit_qos_enabled))))) || ((!(((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))).is_access_required)))) {
        qdf_trace_msg((((59 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: QoS not configured on both ends \0".as_ptr()) as *const u8), ((b"hdd_wmm_acquire_access\0".as_ptr()) as *const u8));
        (*(granted)) = ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))).is_access_allowed;
        return (0 as u32);
    }
    if (((((((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))).is_access_needed) as i32)) != 0) || ((((((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))).is_access_pending) as i32)) != 0)) {
        qdf_trace_msg((((59 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Implicit QoS for TL AC %d already scheduled\0".as_ptr()) as *const u8), ((b"hdd_wmm_acquire_access\0".as_ptr()) as *const u8), ac_type);
        (*(granted)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    if ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))).has_access_failed {
        qdf_trace_msg((((59 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Implicit QoS for TL AC %d previously failed\0".as_ptr()) as *const u8), ((b"hdd_wmm_acquire_access\0".as_ptr()) as *const u8), ac_type);
        if (!(((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))).is_access_required)) {
            ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))).is_access_allowed = ((1 as i32)) != 0;
            (*(granted)) = ((1 as i32)) != 0;
        } else {
            ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))).is_access_allowed = ((0 as i32)) != 0;
            (*(granted)) = ((0 as i32)) != 0;
        }
        return (0 as u32);
    }
    qdf_trace_msg((((59 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Need to schedule implicit QoS for TL AC %d, adapter is %pK\0".as_ptr()) as *const u8), ((b"hdd_wmm_acquire_access\0".as_ptr()) as *const u8), ac_type, adapter);
    ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))).is_access_needed = ((1 as i32)) != 0;
    qos_context = ((__qdf_mem_malloc((80u64), ((b"hdd_wmm_acquire_access\0".as_ptr()) as *const u8), (((2436 as i32)) as u32))) as *mut hdd_wmm_qos_context);
    if (!(!(qos_context).is_null())) {
        ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))).is_access_allowed = ((1 as i32)) != 0;
        (*(granted)) = ((1 as i32)) != 0;
        return (0 as u32);
    }
    (*(qos_context)).ac_type = ac_type;
    (*(qos_context)).adapter = adapter;
    (*(qos_context)).flow_id = (0 as u32);
    (*(qos_context)).handle = (4294967295 as u32);
    (*(qos_context)).magic = (((1464683864 as i32)) as u32);
    (*(qos_context)).is_inactivity_timer_running = ((0 as i32)) != 0;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(qos_context)).implicit_qos_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(qos_context)).implicit_qos_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(qos_context)).implicit_qos_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(qos_context)).implicit_qos_work)) as *mut work_struct))).func = Some(hdd_wmm_do_implicit_qos);
        }
    }
    qdf_trace_msg((((59 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Scheduling work for AC %d, context %pK\0".as_ptr()) as *const u8), ((b"hdd_wmm_acquire_access\0".as_ptr()) as *const u8), ac_type, qos_context);
    schedule_work((((&raw mut (*(qos_context)).implicit_qos_work)) as *mut work_struct));
    (*(granted)) = ((0 as i32)) != 0;
    return (0 as u32);
}

// source line 2469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_assoc(mut adapter: *mut hdd_adapter, mut is_reassoc: bool, mut uapsd_mask: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut srv_value: u32 = (0 as u32);
    let mut sus_value: u32 = (0 as u32);
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut delayed_trgr_frm_int: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if is_reassoc {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Reassoc so no work, Exiting\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"U-APSD mask is 0x%02x\0".as_ptr()) as *const u8), ((uapsd_mask) as i32));
    ucfg_mlme_get_tl_delayed_trgr_frm_int((*(hdd_ctx)).psoc, (((&raw mut (delayed_trgr_frm_int))) as *mut u32));
    if (((((uapsd_mask) as i32)) & ((1 as i32)))) != 0 {
        status = ucfg_mlme_get_wmm_uapsd_vo_srv_intv((*(hdd_ctx)).psoc, (((&raw mut (srv_value))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_srv_intv failed\0".as_ptr()) as *const u8), ((b"hdd_wmm_assoc\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        status = ucfg_mlme_get_wmm_uapsd_vo_sus_intv((*(hdd_ctx)).psoc, (((&raw mut (sus_value))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_vo_sus_intv failed\0".as_ptr()) as *const u8), ((b"hdd_wmm_assoc\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        status = sme_enable_uapsd_for_ac((((3 as i32)) as u32), (((7 as i32)) as u8), (((7 as i32)) as u8), srv_value, sus_value, (((3 as i32)) as u32), (((1 as i32)) as u8), (((*((*(adapter)).deflink)).vdev_id) as u32), delayed_trgr_frm_int);
        {
            if (!((((0 as u32)) == (status)))) {
            }
        }
    }
    if (((((uapsd_mask) as i32)) & ((2 as i32)))) != 0 {
        status = ucfg_mlme_get_wmm_uapsd_vi_srv_intv((*(hdd_ctx)).psoc, (((&raw mut (srv_value))) as *mut u32));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_vi_srv_intv failed\0".as_ptr()) as *const u8), ((b"hdd_wmm_assoc\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        status = ucfg_mlme_get_wmm_uapsd_vi_sus_intv((*(hdd_ctx)).psoc, (((&raw mut (sus_value))) as *mut u32));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_vi_sus_intv failed\0".as_ptr()) as *const u8), ((b"hdd_wmm_assoc\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        status = sme_enable_uapsd_for_ac((((2 as i32)) as u32), (((5 as i32)) as u8), (((5 as i32)) as u8), srv_value, sus_value, (((3 as i32)) as u32), (((1 as i32)) as u8), (((*((*(adapter)).deflink)).vdev_id) as u32), delayed_trgr_frm_int);
        {
            if (!((((0 as u32)) == (status)))) {
            }
        }
    }
    if (((((uapsd_mask) as i32)) & ((4 as i32)))) != 0 {
        status = ucfg_mlme_get_wmm_uapsd_bk_srv_intv((*(hdd_ctx)).psoc, (((&raw mut (srv_value))) as *mut u32));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_bk_srv_intv failed\0".as_ptr()) as *const u8), ((b"hdd_wmm_assoc\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        status = ucfg_mlme_get_wmm_uapsd_bk_sus_intv((*(hdd_ctx)).psoc, (((&raw mut (sus_value))) as *mut u32));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_bk_sus_intv failed\0".as_ptr()) as *const u8), ((b"hdd_wmm_assoc\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        status = sme_enable_uapsd_for_ac((0 as u32), (((2 as i32)) as u8), (((2 as i32)) as u8), srv_value, sus_value, (((3 as i32)) as u32), (((1 as i32)) as u8), (((*((*(adapter)).deflink)).vdev_id) as u32), delayed_trgr_frm_int);
        {
            if (!((((0 as u32)) == (status)))) {
            }
        }
    }
    if (((((uapsd_mask) as i32)) & ((8 as i32)))) != 0 {
        status = ucfg_mlme_get_wmm_uapsd_be_srv_intv((*(hdd_ctx)).psoc, (((&raw mut (srv_value))) as *mut u32));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_be_srv_intv failed\0".as_ptr()) as *const u8), ((b"hdd_wmm_assoc\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        status = ucfg_mlme_get_wmm_uapsd_be_sus_intv((*(hdd_ctx)).psoc, (((&raw mut (sus_value))) as *mut u32));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get uapsd_be_sus_intv failed\0".as_ptr()) as *const u8), ((b"hdd_wmm_assoc\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        status = sme_enable_uapsd_for_ac((((1 as i32)) as u32), (((3 as i32)) as u8), (((3 as i32)) as u8), srv_value, sus_value, (((3 as i32)) as u32), (((1 as i32)) as u8), (((*((*(adapter)).deflink)).vdev_id) as u32), delayed_trgr_frm_int);
        {
            if (!((((0 as u32)) == (status)))) {
            }
        }
    }
    status = sme_update_dsc_pto_up_mapping((*(hdd_ctx)).mac_handle, (((&raw mut (*(adapter)).dscp_to_up_map)) as *mut u32), (*((*(adapter)).deflink)).vdev_id);
    if (!((((0 as u32)) == (status)))) {
        hdd_wmm_dscp_initial_state(adapter);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 2618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_connect(mut adapter: *mut hdd_adapter, mut roam_info: *mut csr_roam_info, mut bss_type: u32) -> u32 {
    let mut ac: i32 = 0 as i32;
    let mut qap: bool = ((1 as i32)) != 0;
    let mut qos_connection: bool = ((1 as i32)) != 0;
    let mut acm_mask: u8 = (0 as u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"qap is %d, qos_connection is %d, acm_mask is 0x%x\0".as_ptr()) as *const u8), ((qap) as i32), ((qos_connection) as i32), ((acm_mask) as i32));
    ((*(adapter)).hdd_wmm_status).qap = qap;
    ((*(adapter)).hdd_wmm_status).qos_connection = qos_connection;
    {
        ac = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ac; let __nv = (__old).wrapping_add(1); ac = __nv; __old }; }
            if !(((ac) < ((4 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).is_access_required = ((0 as i32)) != 0;
            ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).is_access_allowed = ((1 as i32)) != 0;
        }
    }
    return (0 as u32);
}

// source line 2650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_is_active(mut adapter: *mut hdd_adapter) -> bool {
    if (((!(((*(adapter)).hdd_wmm_status).qos_connection))) || ((!(((*(adapter)).hdd_wmm_status).qap)))) {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 2660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_is_acm_allowed(mut vdev_id: u8) -> bool {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut wmm_ac_status: *mut hdd_wmm_ac_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_ac_status);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_wmm_is_acm_allowed\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (((!(!(link_info).is_null()))) || ((__hdd_validate_adapter((*(link_info)).adapter, ((b"hdd_wmm_is_acm_allowed\0".as_ptr()) as *const u8))) != 0)) {
        return ((0 as i32)) != 0;
    }
    adapter = (*(link_info)).adapter;
    wmm_ac_status = (((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status);
    if (((((hdd_wmm_is_active(adapter)) as i32)) != 0) && ((!(((*(wmm_ac_status).wrapping_offset(((2 as i32)) as isize))).is_access_allowed)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 2684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_addts(mut adapter: *mut hdd_adapter, mut handle: u32, mut tspec: *mut sme_qos_wmmtspecinfo) -> u32 {
    let mut qos_context: *mut hdd_wmm_qos_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_qos_context);
    let mut cur_entry: *mut hdd_wmm_qos_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_qos_context);
    let mut status: u32 = (0 as u32);
    let mut sme_status: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = hdd_adapter_get_mac_handle(adapter);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Entered with handle 0x%x\0".as_ptr()) as *const u8), handle);
    mutex_lock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    {
        cur_entry = { {
}
((((((((*((((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_wmm_qos_context) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut hdd_wmm_qos_context = { {
}
(((((((((*(cur_entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_wmm_qos_context) }; cur_entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cur_entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(cur_entry)).handle) == (handle)) {
                qos_context = cur_entry;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    if !(qos_context).is_null() {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Record already exists with handle 0x%x\0".as_ptr()) as *const u8), ((b"hdd_wmm_addts\0".as_ptr()) as *const u8), handle);
        sme_status = sme_qos_modify_req(mac_handle, tspec, (*(qos_context)).flow_id);
        match ((sme_status) as i128) {
            203 => '__kf_sw_2: {
                status = (((10 as i32)) as u32);
                break '__kf_sw_2;
            },
            204 => '__kf_sw_2: {
                status = (((8 as i32)) as u32);
                break '__kf_sw_2;
            },
            201 => '__kf_sw_2: {
                status = (((9 as i32)) as u32);
                break '__kf_sw_2;
            },
            205 => '__kf_sw_2: {
                status = (((12 as i32)) as u32);
                break '__kf_sw_2;
            },
            202 => '__kf_sw_2: {
                status = (((11 as i32)) as u32);
                break '__kf_sw_2;
            },
            4 => '__kf_sw_2: {
                status = (((6 as i32)) as u32);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected SME Status=%d\0".as_ptr()) as *const u8), ((b"hdd_wmm_addts\0".as_ptr()) as *const u8), sme_status);
                {
                    {
                    }
                }
                return (((11 as i32)) as u32);
            },
        }
        mutex_lock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
        if (((*(qos_context)).magic) == ((((1464683864 as i32)) as u32))) {
            (*(qos_context)).status = status;
        }
        mutex_unlock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
        return status;
    }
    qos_context = ((__qdf_mem_malloc((80u64), ((b"hdd_wmm_addts\0".as_ptr()) as *const u8), (((2759 as i32)) as u32))) as *mut hdd_wmm_qos_context);
    if (!(!(qos_context).is_null())) {
        return (((19 as i32)) as u32);
    }
    (*(qos_context)).handle = handle;
    if ((((*(tspec)).ts_info).up) < ((((8 as i32)) as u32))) {
        (*(qos_context)).ac_type = (((*((((&raw const (hdd_wmm_up_to_ac_map))) as *const u8)).wrapping_offset((((*(tspec)).ts_info).up) as isize))) as u32);
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ts_info.up (%d) larger than max value (%d), use default ac_type (%d)\0".as_ptr()) as *const u8), ((b"hdd_wmm_addts\0".as_ptr()) as *const u8), ((*(tspec)).ts_info).up, (7 as i32), (((*((((&raw const (hdd_wmm_up_to_ac_map))) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
        (*(qos_context)).ac_type = (((*((((&raw const (hdd_wmm_up_to_ac_map))) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as u32);
    }
    (*(qos_context)).adapter = adapter;
    (*(qos_context)).flow_id = (0 as u32);
    (*(qos_context)).ts_id = ((*(tspec)).ts_info).tid;
    (*(qos_context)).magic = (((1464683864 as i32)) as u32);
    (*(qos_context)).is_inactivity_timer_running = ((0 as i32)) != 0;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Setting up QoS, context %pK\0".as_ptr()) as *const u8), qos_context);
    mutex_lock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    list_add((((&raw mut (*(qos_context)).node)) as *mut list_head), (((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head));
    mutex_unlock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    sme_status = sme_qos_setup_req(mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32), tspec, Some(hdd_wmm_sme_callback), ((qos_context) as *mut core::ffi::c_void), ((*(tspec)).ts_info).up, (((&raw mut (*(qos_context)).flow_id)) as *mut u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"sme_qos_setup_req returned %d flowid %d\0".as_ptr()) as *const u8), sme_status, (*(qos_context)).flow_id);
    match ((sme_status) as i128) {
        5 => '__kf_sw_3: {
            status = (((3 as i32)) as u32);
            break '__kf_sw_3;
        },
        7 => '__kf_sw_3: {
            status = (((1 as i32)) as u32);
            break '__kf_sw_3;
        },
        1 => '__kf_sw_3: {
            status = (((2 as i32)) as u32);
            break '__kf_sw_3;
        },
        8 => '__kf_sw_3: {
            status = (((3 as i32)) as u32);
            break '__kf_sw_3;
        },
        3 => '__kf_sw_3: {
            hdd_wmm_disable_inactivity_timer(qos_context);
            hdd_wmm_free_context(qos_context);
            return (((5 as i32)) as u32);
        },
        2 => '__kf_sw_3: {
            hdd_wmm_disable_inactivity_timer(qos_context);
            hdd_wmm_free_context(qos_context);
            return (((4 as i32)) as u32);
        },
        4 => '__kf_sw_3: {
            hdd_wmm_disable_inactivity_timer(qos_context);
            hdd_wmm_free_context(qos_context);
            return (((6 as i32)) as u32);
        },
        _ => '__kf_sw_3: {
            hdd_wmm_disable_inactivity_timer(qos_context);
            hdd_wmm_free_context(qos_context);
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected SME Status=%d\0".as_ptr()) as *const u8), ((b"hdd_wmm_addts\0".as_ptr()) as *const u8), sme_status);
            {
                {
                }
            }
            return (((4 as i32)) as u32);
        },
    }
    mutex_lock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    if (((*(qos_context)).magic) == ((((1464683864 as i32)) as u32))) {
        (*(qos_context)).status = status;
    }
    mutex_unlock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    return status;
}

// source line 2864
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_delts(mut adapter: *mut hdd_adapter, mut handle: u32) -> u32 {
    let mut qos_context: *mut hdd_wmm_qos_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_qos_context);
    let mut cur_entry: *mut hdd_wmm_qos_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_qos_context);
    let mut ac_type: u32 = (0 as u32);
    let mut flow_id: u32 = (0 as u32);
    let mut status: u32 = (0 as u32);
    let mut sme_status: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = hdd_adapter_get_mac_handle(adapter);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Entered with handle 0x%x\0".as_ptr()) as *const u8), handle);
    mutex_lock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    {
        cur_entry = { {
}
((((((((*((((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_wmm_qos_context) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut hdd_wmm_qos_context = { {
}
(((((((((*(cur_entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_wmm_qos_context) }; cur_entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cur_entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(cur_entry)).handle) == (handle)) {
                qos_context = cur_entry;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    if (!(!(qos_context).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: tid already freed for handle 0x%x\0".as_ptr()) as *const u8), ((b"hdd_wmm_delts\0".as_ptr()) as *const u8), handle);
        return (((13 as i32)) as u32);
    }
    ac_type = (*(qos_context)).ac_type;
    flow_id = (*(qos_context)).flow_id;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"found handle 0x%x, flow %d, AC %d\0".as_ptr()) as *const u8), handle, flow_id, ac_type);
    sme_status = sme_qos_release_req(mac_handle, (*((*(adapter)).deflink)).vdev_id, flow_id);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"SME flow %d released, SME status %d\0".as_ptr()) as *const u8), flow_id, sme_status);
    match ((sme_status) as i128) {
        100 => '__kf_sw_2: {
            ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))).is_tspec_valid = ((0 as i32)) != 0;
            ((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac_type) as isize))).is_access_allowed = ((0 as i32)) != 0;
            hdd_wmm_disable_tl_uapsd(qos_context);
            hdd_wmm_disable_inactivity_timer(qos_context);
            hdd_wmm_free_context(qos_context);
            return (((13 as i32)) as u32);
        },
        103 => '__kf_sw_2: {
            status = (((14 as i32)) as u32);
            break '__kf_sw_2;
        },
        104 => '__kf_sw_2: {
            status = (((16 as i32)) as u32);
            break '__kf_sw_2;
        },
        101 => '__kf_sw_2: {
            status = (((15 as i32)) as u32);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected SME Status=%d\0".as_ptr()) as *const u8), ((b"hdd_wmm_delts\0".as_ptr()) as *const u8), sme_status);
            {
                {
                }
            }
            status = (((15 as i32)) as u32);
        },
    }
    mutex_lock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    if (((*(qos_context)).magic) == ((((1464683864 as i32)) as u32))) {
        (*(qos_context)).status = status;
    }
    mutex_unlock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    return status;
}

// source line 2975
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wmm_checkts(mut adapter: *mut hdd_adapter, mut handle: u32) -> u32 {
    let mut qos_context: *mut hdd_wmm_qos_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_qos_context);
    let mut status: u32 = (((18 as i32)) as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Entered with handle 0x%x\0".as_ptr()) as *const u8), handle);
    mutex_lock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    {
        qos_context = { {
}
((((((((*((((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_wmm_qos_context) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut hdd_wmm_qos_context = { {
}
(((((((((*(qos_context)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_wmm_qos_context) }; qos_context = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(qos_context)).node)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(qos_context)).handle) == (handle)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"found handle 0x%x, context %pK\0".as_ptr()) as *const u8), handle, qos_context);
                status = (*(qos_context)).status;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    return status;
}

// source line 3007
unsafe extern "C" fn hdd_get_handle_from_ts_id(mut adapter: *mut hdd_adapter, mut ts_id: u8, mut del_tspec_handle: *mut u32) {
    let mut cur_entry: *mut hdd_wmm_qos_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_wmm_qos_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Entered with ts_id 0x%x\0".as_ptr()) as *const u8), ((ts_id) as i32));
    mutex_lock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
    {
        cur_entry = { {
}
((((((((*((((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_wmm_qos_context) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut hdd_wmm_qos_context = { {
}
(((((((((*(cur_entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_wmm_qos_context) }; cur_entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cur_entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(adapter)).hdd_wmm_status).context_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(cur_entry)).ts_id) as i32)) == (((ts_id) as i32))) {
                (*(del_tspec_handle)) = (*(cur_entry)).handle;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut ((*(adapter)).hdd_wmm_status).mutex)) as *mut mutex));
}

// source line 3034
unsafe extern "C" fn __wlan_hdd_cfg80211_config_tspec(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv((((*(wdev)).netdev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut tspec: sme_qos_wmmtspecinfo = core::mem::zeroed::<sme_qos_wmmtspecinfo>();
    let mut tb: [*mut nlattr; 19] = core::mem::zeroed::<[*mut nlattr; 19]>();
    let mut oper: u8 = 0 as u8;
    let mut ts_id: u8 = 0 as u8;
    static mut add_tspec_handle: u32 = (((5000 as i32)) as u32);
    let mut del_tspec_handle: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ret;
    }
    ret = wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (18 as i32), ((data) as *const nlattr), data_len, (((&raw const (config_tspec_policy))) as *const nla_policy));
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null()))) || ((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mandatory attributes are not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (tspec))) as *mut sme_qos_wmmtspecinfo)) as *mut core::ffi::c_void), (0 as i32), (76u64));
    oper = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    ts_id = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    match ((((oper) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ((tspec).ts_info).tid = ts_id;
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
                let mut direction: u8 = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr));
                match ((((direction) as i32)) as i128) {
                    0 => '__kf_sw_2: {
                        ((tspec).ts_info).direction = (0 as u32);
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        ((tspec).ts_info).direction = (((1 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    3 => '__kf_sw_2: {
                        ((tspec).ts_info).direction = (((3 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid direction %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8), ((direction) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        return ((22 as i32)).wrapping_neg();
                    },
                }
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Direction is not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))).is_null() {
                ((tspec).ts_info).psb = (((1 as i32)) as u8);
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))).is_null() {
                let mut ack_policy: u8 = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))) as *const nlattr));
                match ((((ack_policy) as i32)) as i128) {
                    0 => '__kf_sw_3: {
                        ((tspec).ts_info).ack_policy = (0 as u32);
                        break '__kf_sw_3;
                    },
                    3 => '__kf_sw_3: {
                        ((tspec).ts_info).ack_policy = (((3 as i32)) as u32);
                        break '__kf_sw_3;
                    },
                    _ => '__kf_sw_3: {
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ack policy %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8), ((ack_policy) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        return ((22 as i32)).wrapping_neg();
                    },
                }
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ACK policy is not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))).is_null() {
                (tspec).nominal_msdu_size = nla_get_u16((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))) as *const nlattr));
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Nominal msdu size is not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((8 as i32)) as isize))).is_null() {
                (tspec).maximum_msdu_size = nla_get_u16((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((8 as i32)) as isize))) as *const nlattr));
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Maximum msdu size is not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((9 as i32)) as isize))).is_null() {
                (tspec).min_service_interval = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((9 as i32)) as isize))) as *const nlattr));
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Min service interval is not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((10 as i32)) as isize))).is_null() {
                (tspec).max_service_interval = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((10 as i32)) as isize))) as *const nlattr));
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Max service interval is not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((11 as i32)) as isize))).is_null() {
                (tspec).inactivity_interval = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((11 as i32)) as isize))) as *const nlattr));
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Inactivity interval is not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((12 as i32)) as isize))).is_null() {
                (tspec).suspension_interval = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((12 as i32)) as isize))) as *const nlattr));
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Suspension interval is not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((18 as i32)) as isize))).is_null() {
                (tspec).surplus_bw_allowance = nla_get_u16((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((18 as i32)) as isize))) as *const nlattr));
            } else {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Surplus bw allowance is not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))).is_null() {
                ((tspec).ts_info).up = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as u32);
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((13 as i32)) as isize))).is_null() {
                (tspec).min_data_rate = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((13 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((14 as i32)) as isize))).is_null() {
                (tspec).mean_data_rate = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((14 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((15 as i32)) as isize))).is_null() {
                (tspec).peak_data_rate = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((15 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((16 as i32)) as isize))).is_null() {
                (tspec).max_burst_size = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((16 as i32)) as isize))) as *const nlattr));
            }
            if ((tspec).max_burst_size) != 0 {
                ((tspec).ts_info).burst_size_defn = (((1 as i32)) as u8);
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((17 as i32)) as isize))).is_null() {
                (tspec).min_phy_rate = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((17 as i32)) as isize))) as *const nlattr));
            }
            status = hdd_wmm_addts(adapter, add_tspec_handle, (((&raw mut (tspec))) as *mut sme_qos_wmmtspecinfo));
            if ((((((((((((((((status) == ((((4 as i32)) as u32)))) || (((status) == ((((5 as i32)) as u32)))))) || (((status) == ((((6 as i32)) as u32)))))) || (((status) == ((((11 as i32)) as u32)))))) || (((status) == ((((12 as i32)) as u32)))))) || (((status) == ((((20 as i32)) as u32)))))) || (((status) == ((((21 as i32)) as u32)))))) || (((status) == ((((19 as i32)) as u32))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_wmm_addts failed %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            { let __old = add_tspec_handle; let __nv = (__old).wrapping_add(1); add_tspec_handle = __nv; __old };
            if ((add_tspec_handle) >= ((((6000 as i32)) as u32))) {
                add_tspec_handle = (((5000 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            hdd_get_handle_from_ts_id(adapter, ts_id, (((&raw mut (del_tspec_handle))) as *mut u32));
            if (!((del_tspec_handle) != 0)) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ts_id is already freed %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8), ((ts_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                break '__kf_sw_1;
            }
            status = hdd_wmm_delts(adapter, del_tspec_handle);
            if ((((((status) == ((((15 as i32)) as u32)))) || (((status) == ((((16 as i32)) as u32)))))) || (((status) == ((((19 as i32)) as u32))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_wmm_delts failed %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = hdd_wmm_checkts(adapter, ((ts_id) as u32));
            if ((((status) == ((((18 as i32)) as u32)))) || (((status) == ((((19 as i32)) as u32))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_wmm_checkts failed %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid operation %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8), ((oper) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        },
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 3279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_config_tspec(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_config_tspec(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_config_tspec\0".as_ptr()) as *const u8));
    return errno;
}

