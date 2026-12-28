// ===========================================================================
// LAYER 1: Module Core Logic — host_diag_log
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/utils/host_diag_log/src/host_diag_log.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_diag_log_set_code(mut ptr: *mut core::ffi::c_void, mut code: u16) {
    if !(ptr).is_null() {
        core::ptr::write_unaligned(((&raw mut (*(((ptr) as *mut log_hdr_type))).code)) as *mut u16, code);
    }
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_diag_log_set_length(mut ptr: *mut core::ffi::c_void, mut length: u16) {
    if !(ptr).is_null() {
        core::ptr::write_unaligned(((&raw mut (*(((ptr) as *mut log_hdr_type))).len)) as *mut u16, length);
    }
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_diag_log_submit(mut plog_hdr_ptr: *mut core::ffi::c_void) {
    let mut pHdr: *mut log_hdr_type = ((plog_hdr_ptr) as *mut log_hdr_type);
    let mut wmsg: *mut sAniHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniHdr);
    let mut pBuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_len: u16 = 0 as u16;
    let mut total_len: u16 = 0 as u16;
    if cds_is_load_or_unload_in_progress() {
        return;
    }
    if ((nl_srv_is_initialized()) != ((0 as i32))) {
        return;
    }
    if (cds_is_multicast_logging()) != 0 {
        data_len = core::ptr::read_unaligned(((&raw mut (*(pHdr)).len)) as *const u16);
        total_len = (((((8 as u64)).wrapping_add(((data_len) as u64)))) as u16);
        pBuf = ((__qdf_mem_malloc(((total_len) as u64), ((b"host_diag_log_submit\0".as_ptr()) as *const u8), (((124 as i32)) as u32))) as *mut u8);
        if (!(!(pBuf).is_null())) {
            return;
        }
        wmsg = ((pBuf) as *mut sAniHdr);
        (*(wmsg)).r#type = (((20560 as i32)) as u16);
        (*(wmsg)).length = total_len;
        (*(wmsg)).length = (((((((((((*(wmsg)).length) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32))) | ((((((((*(wmsg)).length) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))))) as u16);
        { let __old = pBuf; let __nv = __old.wrapping_offset(((4u64)) as isize); pBuf = __nv; __nv };
        (*(((pBuf) as *mut u32))) = (((1 as i32)) as u32);
        { let __old = pBuf; let __nv = __old.wrapping_offset(((4u64)) as isize); pBuf = __nv; __nv };
        memcpy(((pBuf) as *mut core::ffi::c_void), ((pHdr) as *const core::ffi::c_void), ((data_len) as u64));
        ptt_sock_send_msg_to_app(wmsg, (0 as i32), (17 as i32), ((1 as i32)).wrapping_neg());
        __qdf_mem_free(((wmsg) as *mut core::ffi::c_void));
    }
    return;
}

// source line 159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_diag_log_wlock(mut reason: u32, mut wake_lock_name: *const u8, mut timeout: u32, mut status: u32) {
    let mut wlan_diag_event: host_event_wlan_wake_lock = core::mem::zeroed::<host_event_wlan_wake_lock>();
    if ((((nl_srv_is_initialized()) != ((0 as i32)))) || (((((cds_is_wakelock_enabled()) as i32)) == ((0 as i32))))) {
        return;
    }
    (wlan_diag_event).status = status;
    (wlan_diag_event).reason = reason;
    (wlan_diag_event).timeout = timeout;
    (wlan_diag_event).name_len = ((strlen(wake_lock_name)) as u32);
    sized_strscpy((((((((&raw mut (wlan_diag_event).name)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), wake_lock_name, (((((wlan_diag_event).name_len).wrapping_add((((1 as i32)) as u32)))) as u64));
    {
        host_diag_event_report_payload((((2722 as i32)) as u16), (((96u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut host_event_wlan_wake_lock)) as *mut core::ffi::c_void));
    }
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_diag_event_report_payload(mut event_Id: u16, mut length: u16, mut pPayload: *mut core::ffi::c_void) {
    let mut wmsg: *mut sAniHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniHdr);
    let mut pBuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pEvent_report: *mut event_report_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut event_report_s);
    let mut total_len: u16 = 0 as u16;
    let mut ret: i32 = 0 as i32;
    if cds_is_load_or_unload_in_progress() {
        return;
    }
    if ((nl_srv_is_initialized()) != ((0 as i32))) {
        return;
    }
    if (cds_is_multicast_logging()) != 0 {
        total_len = (((((12 as u64)).wrapping_add(((length) as u64)))) as u16);
        pBuf = ((__qdf_mem_malloc(((total_len) as u64), ((b"host_diag_event_report_payload\0".as_ptr()) as *const u8), (((211 as i32)) as u32))) as *mut u8);
        if (!(!(pBuf).is_null())) {
            return;
        }
        wmsg = ((pBuf) as *mut sAniHdr);
        (*(wmsg)).r#type = (((20560 as i32)) as u16);
        (*(wmsg)).length = total_len;
        (*(wmsg)).length = (((((((((((*(wmsg)).length) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32))) | ((((((((*(wmsg)).length) as i32)) & ((255 as i32)))) << (((8 as i32)) as u32))))) as u16);
        { let __old = pBuf; let __nv = __old.wrapping_offset(((4u64)) as isize); pBuf = __nv; __nv };
        pEvent_report = ((pBuf) as *mut event_report_s);
        (*(pEvent_report)).diag_type = (((2 as i32)) as u32);
        (*(pEvent_report)).event_id = event_Id;
        (*(pEvent_report)).length = length;
        { let __old = pBuf; let __nv = __old.wrapping_offset(((8u64)) as isize); pBuf = __nv; __nv };
        memcpy(((pBuf) as *mut core::ffi::c_void), ((pPayload) as *const core::ffi::c_void), ((length) as u64));
        ret = ptt_sock_send_msg_to_app(wmsg, (0 as i32), (17 as i32), ((1 as i32)).wrapping_neg());
        if ((((ret) < ((0 as i32)))) && (((ret) != (((3 as i32)).wrapping_neg())))) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"Ptt Socket error sending message to the app!!\0".as_ptr()) as *const u8));
            __qdf_mem_free(((wmsg) as *mut core::ffi::c_void));
            return;
        }
        __qdf_mem_free(((wmsg) as *mut core::ffi::c_void));
    }
    return;
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_log_low_resource_failure(mut event_sub_type: u8) {
    let mut wlan_diag_event: host_event_wlan_low_resource_failure = core::mem::zeroed::<host_event_wlan_low_resource_failure>();
    (wlan_diag_event).event_sub_type = event_sub_type;
    {
        host_diag_event_report_payload((((2747 as i32)) as u16), (((1u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut host_event_wlan_low_resource_failure)) as *mut core::ffi::c_void));
    }
}

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_log_rsn_info(mut ucast_cipher: *mut u8, mut mcast_cipher: *mut u8, mut akm_suite: *mut u8, mut group_mgmt: *mut u8) {
    let mut wlan_diag_event: event_wlan_csr_rsn_info = core::mem::zeroed::<event_wlan_csr_rsn_info>();
    qdf_mem_copy((((((&raw mut (wlan_diag_event).ucast_cipher)) as *mut u8)) as *mut core::ffi::c_void), ((ucast_cipher) as *const core::ffi::c_void), (((4 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (wlan_diag_event).mcast_cipher)) as *mut u8)) as *mut core::ffi::c_void), ((mcast_cipher) as *const core::ffi::c_void), (((4 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (wlan_diag_event).akm_suite)) as *mut u8)) as *mut core::ffi::c_void), ((akm_suite) as *const core::ffi::c_void), (((4 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (wlan_diag_event).group_mgmt)) as *mut u8)) as *mut core::ffi::c_void), ((group_mgmt) as *const core::ffi::c_void), (((4 as i32)) as u32));
    {
        host_diag_event_report_payload((((3163 as i32)) as u16), (((16u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut event_wlan_csr_rsn_info)) as *mut core::ffi::c_void));
    }
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_log_wlan_auth_info(mut auth_algo_num: u16, mut auth_tx_seq_num: u16, mut auth_status_code: u16) {
    let mut wlan_diag_event: event_wlan_lim_auth_info = core::mem::zeroed::<event_wlan_lim_auth_info>();
    (wlan_diag_event).auth_algo_num = auth_algo_num;
    (wlan_diag_event).auth_transaction_seq_num = auth_tx_seq_num;
    (wlan_diag_event).auth_status_code = auth_status_code;
    {
        host_diag_event_report_payload((((3218 as i32)) as u16), (((6u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut event_wlan_lim_auth_info)) as *mut core::ffi::c_void));
    }
}

// source line 311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_wow_wakeup_host_event(mut wow_wakeup_cause: u8) {
    let mut wowRequest: host_event_wlan_powersave_wow_payload_type = core::mem::zeroed::<host_event_wlan_powersave_wow_payload_type>();
    qdf_mem_zero((((((&raw mut (wowRequest))) as *mut host_event_wlan_powersave_wow_payload_type)) as *mut core::ffi::c_void), (((11u64)) as u32));
    (wowRequest).event_subtype = (((3 as i32)) as u8);
    (wowRequest).wow_wakeup_cause = wow_wakeup_cause;
    {
        host_diag_event_report_payload((((1666 as i32)) as u16), (((11u64)) as u16), (((((&raw mut (wowRequest))) as *mut host_event_wlan_powersave_wow_payload_type)) as *mut core::ffi::c_void));
    }
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_log_acs_req_event(mut intf: *mut u8, mut hw_mode: *const u8, mut bw: u16, mut ht: u8, mut vht: u8, mut chan_start: u16, mut chan_end: u16) {
    let mut acs_req: host_event_wlan_acs_req = core::mem::zeroed::<host_event_wlan_acs_req>();
    qdf_str_lcopy((((&raw mut (acs_req).intf)) as *mut u8), ((intf) as *const u8), (((16 as i32)) as u32));
    qdf_str_lcopy((((&raw mut (acs_req).hw_mode)) as *mut u8), hw_mode, (((12 as i32)) as u32));
    (acs_req).bw = bw;
    (acs_req).ht = ht;
    (acs_req).vht = vht;
    (acs_req).chan_start = chan_start;
    (acs_req).chan_end = chan_end;
    {
        host_diag_event_report_payload((((3146 as i32)) as u16), (((36u64)) as u16), (((((&raw mut (acs_req))) as *mut host_event_wlan_acs_req)) as *mut core::ffi::c_void));
    }
}

// source line 340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_log_acs_scan_start(mut scan_id: u32, mut vdev_id: u8) {
    let mut acs_scan_start: host_event_wlan_acs_scan_start = core::mem::zeroed::<host_event_wlan_acs_scan_start>();
    (acs_scan_start).scan_id = scan_id;
    (acs_scan_start).vdev_id = vdev_id;
    {
        host_diag_event_report_payload((((3147 as i32)) as u16), (((8u64)) as u16), (((((&raw mut (acs_scan_start))) as *mut host_event_wlan_acs_scan_start)) as *mut core::ffi::c_void));
    }
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_log_acs_scan_done(mut status: *const u8, mut vdev_id: u8, mut scan_id: u32) {
    let mut acs_scan_done: host_event_wlan_acs_scan_done = core::mem::zeroed::<host_event_wlan_acs_scan_done>();
    qdf_str_lcopy((((&raw mut (acs_scan_done).status)) as *mut u8), status, (((24 as i32)) as u32));
    (acs_scan_done).vdev_id = vdev_id;
    (acs_scan_done).scan_id = scan_id;
    {
        host_diag_event_report_payload((((3148 as i32)) as u16), (((32u64)) as u16), (((((&raw mut (acs_scan_done))) as *mut host_event_wlan_acs_scan_done)) as *mut core::ffi::c_void));
    }
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_log_acs_chan_spect_weight(mut chan: u16, mut weight: u16, mut rssi: i32, mut bss_count: u16) {
    let mut acs_chan_spect_weight: host_event_wlan_acs_chan_spectral_weight = core::mem::zeroed::<host_event_wlan_acs_chan_spectral_weight>();
    (acs_chan_spect_weight).chan = chan;
    (acs_chan_spect_weight).weight = weight;
    (acs_chan_spect_weight).rssi = rssi;
    (acs_chan_spect_weight).bss_count = bss_count;
    {
        host_diag_event_report_payload((((3149 as i32)) as u16), (((12u64)) as u16), (((((&raw mut (acs_chan_spect_weight))) as *mut host_event_wlan_acs_chan_spectral_weight)) as *mut core::ffi::c_void));
    }
}

// source line 381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_log_acs_best_chan(mut chan: u16, mut weight: u16) {
    let mut acs_best_chan: host_event_wlan_acs_best_chan = core::mem::zeroed::<host_event_wlan_acs_best_chan>();
    (acs_best_chan).chan = chan;
    (acs_best_chan).weight = weight;
    {
        host_diag_event_report_payload((((3150 as i32)) as u16), (((4u64)) as u16), (((((&raw mut (acs_best_chan))) as *mut host_event_wlan_acs_best_chan)) as *mut core::ffi::c_void));
    }
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_log_device_status(mut status_code: u16) {
    let mut driver_status: host_event_wlan_bringup_status_payload_type = core::mem::zeroed::<host_event_wlan_bringup_status_payload_type>();
    (driver_status).wlan_status = status_code;
    qdf_mem_zero((((((&raw mut (driver_status).driver_version)) as *mut u8)) as *mut core::ffi::c_void), (((10u64)) as u32));
    {
        host_diag_event_report_payload((((1664 as i32)) as u16), (((12u64)) as u16), (((((&raw mut (driver_status))) as *mut host_event_wlan_bringup_status_payload_type)) as *mut core::ffi::c_void));
    }
}

