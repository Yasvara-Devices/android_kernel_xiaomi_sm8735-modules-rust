// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_debugfs_roam
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_debugfs_roam.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 41
unsafe extern "C" fn hdd_roam_scan_stats_debugfs_dealloc(mut r#priv: *mut core::ffi::c_void) {
    let mut local_priv: *mut hdd_roam_scan_stats_debugfs_priv = ((r#priv) as *mut hdd_roam_scan_stats_debugfs_priv);
    let mut roam_scan_stats_res: *mut wmi_roam_scan_stats_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res);
    if (!(!(local_priv).is_null())) {
        return;
    }
    roam_scan_stats_res = (*(local_priv)).roam_scan_stats_res;
    (*(local_priv)).roam_scan_stats_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res);
    __qdf_mem_free(((roam_scan_stats_res) as *mut core::ffi::c_void));
}

// source line 63
unsafe extern "C" fn hdd_roam_scan_stats_cb(mut context: *mut core::ffi::c_void, mut res: *mut wmi_roam_scan_stats_res) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut hdd_roam_scan_stats_debugfs_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_roam_scan_stats_debugfs_priv);
    let mut stats_res: *mut wmi_roam_scan_stats_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res);
    let mut total_len: u32 = 0 as u32;
    '__lbl_end: {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        request = osif_request_get(context);
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete roam scan stats request\0".as_ptr()) as *const u8), ((b"hdd_roam_scan_stats_cb\0".as_ptr()) as *const u8));
            return;
        }
        if (!(!(res).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid response\0".as_ptr()) as *const u8), ((b"hdd_roam_scan_stats_cb\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        r#priv = ((osif_request_priv(request)) as *mut hdd_roam_scan_stats_debugfs_priv);
        total_len = (((((8u64)).wrapping_add((((((*(res)).num_roam_scans) as u64)).wrapping_mul((328u64)))))) as u32);
        stats_res = ((__qdf_mem_malloc(((total_len) as u64), ((b"hdd_roam_scan_stats_cb\0".as_ptr()) as *const u8), (((88 as i32)) as u32))) as *mut wmi_roam_scan_stats_res);
        if (!(!(stats_res).is_null())) {
            break '__lbl_end;
        }
        qdf_mem_copy(((stats_res) as *mut core::ffi::c_void), ((res) as *const core::ffi::c_void), total_len);
        (*(r#priv)).roam_scan_stats_res = stats_res;
    } // label: end
    osif_request_complete(request);
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 111
unsafe extern "C" fn hdd_get_roam_scan_stats(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) -> *mut wmi_roam_scan_stats_res {
    let mut res: *mut wmi_roam_scan_stats_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res);
    let mut stats_res: *mut wmi_roam_scan_stats_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut hdd_roam_scan_stats_debugfs_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_roam_scan_stats_debugfs_priv);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut total_len: u32 = 0 as u32;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((8u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init.dealloc = Some(hdd_roam_scan_stats_debugfs_dealloc);
__init } };
    '__lbl_cleanup: {
        stats_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"hdd_get_roam_scan_stats\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res);
        }
        context = osif_request_cookie(request);
        status = sme_get_roam_scan_stats((*(hdd_ctx)).mac_handle, Some(hdd_roam_scan_stats_cb), context, (((*((*(adapter)).deflink)).vdev_id) as u32));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam scan stats request failed\0".as_ptr()) as *const u8), ((b"hdd_get_roam_scan_stats\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam scan stats response time out\0".as_ptr()) as *const u8), ((b"hdd_get_roam_scan_stats\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        r#priv = ((osif_request_priv(request)) as *mut hdd_roam_scan_stats_debugfs_priv);
        res = (*(r#priv)).roam_scan_stats_res;
        if (!(!(res).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failure of roam scan stats response retrieval\0".as_ptr()) as *const u8), ((b"hdd_get_roam_scan_stats\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        total_len = (((((8u64)).wrapping_add((((((*(res)).num_roam_scans) as u64)).wrapping_mul((328u64)))))) as u32);
        stats_res = ((__qdf_mem_malloc(((total_len) as u64), ((b"hdd_get_roam_scan_stats\0".as_ptr()) as *const u8), (((165 as i32)) as u32))) as *mut wmi_roam_scan_stats_res);
        if (!(!(stats_res).is_null())) {
            break '__lbl_cleanup;
        }
        qdf_mem_copy(((stats_res) as *mut core::ffi::c_void), ((res) as *const core::ffi::c_void), total_len);
    } // label: cleanup
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return stats_res;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res)
}

// source line 185
unsafe extern "C" fn hdd_roam_scan_trigger_to_str(mut roam_scan_trigger: u32) -> *mut u8 {
    match ((roam_scan_trigger) as i128) {
        1 => '__kf_sw_1: {
            return ((b"PER\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"BEACON MISS\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"LOW RSSI\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"HIGH RSSI\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"PERIODIC SCAN\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"WMI_ROAM_TRIGGER_REASON_MAWC\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"DENSE ENVIRONMENT\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"BACKGROUND SCAN\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"FORCED SCAN\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"BTM TRIGGER\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"TEST COMMAND\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN REASON\0".as_ptr()) as *mut u8);
        },
    }
    return ((b"UNKNOWN REASON\0".as_ptr()) as *mut u8);
}

// source line 224
unsafe extern "C" fn hdd_roam_scan_trigger_value(mut roam_scan_trigger: u32, mut print: *mut bool) -> *mut u8 {
    (*(print)) = ((1 as i32)) != 0;
    match ((roam_scan_trigger) as i128) {
        1 => '__kf_sw_1: {
            return ((b"percentage\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"dB\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"dB\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"ms\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"(1 - Rx, 2 - Tx)\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            (*(print)) = ((0 as i32)) != 0;
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 252
unsafe extern "C" fn hdd_client_id_to_str(mut client_id: u32) -> *mut u8 {
    match ((client_id) as i128) {
        1 => '__kf_sw_1: {
            return ((b"PNO\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"GSCAN\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"ROAM\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"P2P\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"LPI\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"NAN\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"ANQP\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"OBSS\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"PLM\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"HOST\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
}

// source line 290
unsafe extern "C" fn hdd_roam_scan_trigger(mut scan: *mut wmi_roam_scan_stats_params, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut length: i64 = (0 as i64);
    let mut ret: i32 = 0 as i32;
    let mut str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut print_trigger_value: bool = false;
    ret = scnprintf(buf, ((buf_avail_len) as u64), ((b"Trigger reason is %s\n\0".as_ptr()) as *const u8), hdd_roam_scan_trigger_to_str((*(scan)).trigger_id));
    if ((ret) <= ((0 as i32))) {
        return length;
    }
    length = ((ret) as i64);
    str = hdd_roam_scan_trigger_value((*(scan)).trigger_id, (((&raw mut (print_trigger_value))) as *mut bool));
    if (((!(print_trigger_value))) || ((!(!(str).is_null())))) {
        return length;
    }
    if ((length) >= (buf_avail_len)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"hdd_roam_scan_trigger\0".as_ptr()) as *const u8));
        length = buf_avail_len;
        return length;
    }
    ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"Trigger value is: %u %s\n\0".as_ptr()) as *const u8), (*(scan)).trigger_value, str);
    if ((ret) <= ((0 as i32))) {
        return length;
    }
    { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
    return length;
}

// source line 336
unsafe extern "C" fn hdd_roam_scan_chan(mut scan: *mut wmi_roam_scan_stats_params, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut length: i64 = (0 as i64);
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = scnprintf(buf, ((buf_avail_len) as u64), ((b"Num of scan channels: %u\nscan channel list:\0".as_ptr()) as *const u8), (*(scan)).num_scan_chans);
    if ((ret) <= ((0 as i32))) {
        return length;
    }
    length = ((ret) as i64);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(scan)).num_scan_chans))) { break '__kf_loop_1; }
            if ((length) >= (buf_avail_len)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"hdd_roam_scan_chan\0".as_ptr()) as *const u8));
                length = buf_avail_len;
                return length;
            }
            ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"%u \0".as_ptr()) as *const u8), (*((((&raw mut (*(scan)).scan_freqs)) as *mut u32)).wrapping_offset((i) as isize)));
            if ((ret) <= ((0 as i32))) {
                return length;
            }
            { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
        }
    }
    return length;
}

// source line 380
unsafe extern "C" fn wlan_hdd_update_roam_stats(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut length: i64 = 0 as i64;
    let mut roam_stats: *mut wmi_roam_scan_stats_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res);
    let mut scan: *mut wmi_roam_scan_stats_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_params);
    let mut ret: i32 = 0 as i32;
    let mut rsi: i32 = 0 as i32;
    let mut rci: i32 = 0 as i32;
    let mut bssid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_free_mem: {
        length = (0 as i64);
        roam_stats = hdd_get_roam_scan_stats(hdd_ctx, adapter);
        if (!(!(roam_stats).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't get roam stats\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_roam_stats\0".as_ptr()) as *const u8));
            ret = scnprintf(buf, ((buf_avail_len) as u64), ((b"Failed to fetch roam stats\n\0".as_ptr()) as *const u8));
            if ((ret) <= ((0 as i32))) {
                return length;
            }
            { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
            return length;
        }
        ret = scnprintf(buf, ((buf_avail_len) as u64), ((b"\n\nStats of last %u roam scans\n\0".as_ptr()) as *const u8), (*(roam_stats)).num_roam_scans);
        if ((ret) <= ((0 as i32))) {
            break '__lbl_free_mem;
        }
        { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
        {
            rsi = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rsi; let __nv = (__old).wrapping_add(1); rsi = __nv; __old }; }
                if !(((((rsi) as u32)) < ((*(roam_stats)).num_roam_scans))) { break '__kf_loop_1; }
                if ((length) >= (buf_avail_len)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_roam_stats\0".as_ptr()) as *const u8));
                    length = buf_avail_len;
                    break '__lbl_free_mem;
                }
                scan = (((((((&raw mut (*(roam_stats)).roam_scan)) as *mut wmi_roam_scan_stats_params)).wrapping_offset((rsi) as isize))) as *mut wmi_roam_scan_stats_params);
                ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"\nRoam scan[%u] details\n\0".as_ptr()) as *const u8), rsi);
                if ((ret) <= ((0 as i32))) {
                    break '__lbl_free_mem;
                }
                { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
                if ((length) >= (buf_avail_len)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_roam_stats\0".as_ptr()) as *const u8));
                    length = buf_avail_len;
                    break '__lbl_free_mem;
                }
                ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"This scan is triggered by \"%s\" scan client\n\0".as_ptr()) as *const u8), hdd_client_id_to_str((*(scan)).client_id));
                if ((ret) <= ((0 as i32))) {
                    break '__lbl_free_mem;
                }
                { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
                if ((length) >= (buf_avail_len)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_roam_stats\0".as_ptr()) as *const u8));
                    length = buf_avail_len;
                    break '__lbl_free_mem;
                }
                { let __old = length; let __nv = __old.wrapping_add(hdd_roam_scan_trigger(scan, (buf).wrapping_offset((length) as isize), ((buf_avail_len).wrapping_sub(length)))); length = __nv; __nv };
                if ((length) >= (buf_avail_len)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_roam_stats\0".as_ptr()) as *const u8));
                    length = buf_avail_len;
                    break '__lbl_free_mem;
                }
                { let __old = length; let __nv = __old.wrapping_add(hdd_roam_scan_chan(scan, (buf).wrapping_offset((length) as isize), ((buf_avail_len).wrapping_sub(length)))); length = __nv; __nv };
                if ((length) >= (buf_avail_len)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_roam_stats\0".as_ptr()) as *const u8));
                    length = buf_avail_len;
                    break '__lbl_free_mem;
                }
                ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"\nRoam Scan time: 0x%llx\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(roam_stats)).roam_scan)) as *mut wmi_roam_scan_stats_params)).wrapping_offset((rsi) as isize))).time_stamp);
                if ((ret) <= ((0 as i32))) {
                    break '__lbl_free_mem;
                }
                { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
                if ((length) >= (buf_avail_len)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_roam_stats\0".as_ptr()) as *const u8));
                    length = buf_avail_len;
                    break '__lbl_free_mem;
                }
                if ((*(scan)).is_roam_successful) != 0 {
                    ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"\nSTA roamed from %pM to %pM\n\0".as_ptr()) as *const u8), (((&raw mut (*(scan)).old_bssid)) as *mut u8), (((&raw mut (*(scan)).new_bssid)) as *mut u8));
                } else {
                    ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"\nSTA is connected to %pM before and after scan, not roamed\n\0".as_ptr()) as *const u8), (((&raw mut (*(scan)).old_bssid)) as *mut u8));
                }
                if ((ret) <= ((0 as i32))) {
                    break '__lbl_free_mem;
                }
                { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
                if ((length) >= (buf_avail_len)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_roam_stats\0".as_ptr()) as *const u8));
                    length = buf_avail_len;
                    break '__lbl_free_mem;
                }
                ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"Roam candidate details\n\0".as_ptr()) as *const u8));
                if ((ret) <= ((0 as i32))) {
                    break '__lbl_free_mem;
                }
                { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
                if ((length) >= (buf_avail_len)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_roam_stats\0".as_ptr()) as *const u8));
                    length = buf_avail_len;
                    break '__lbl_free_mem;
                }
                ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"      BSSID     FREQ   SCORE  RSSI\n\0".as_ptr()) as *const u8));
                if ((ret) <= ((0 as i32))) {
                    break '__lbl_free_mem;
                }
                { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
                {
                    rci = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = rci; let __nv = (__old).wrapping_add(1); rci = __nv; __old }; }
                        if !(((((rci) as u32)) < ((*(scan)).num_roam_candidates))) { break '__kf_loop_2; }
                        bssid = (((&raw mut ((*((((&raw mut (*(scan)).cand)) as *mut wmi_roam_scan_cand)).wrapping_offset((rci) as isize))).bssid)) as *mut u8);
                        if ((length) >= (buf_avail_len)) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_roam_stats\0".as_ptr()) as *const u8));
                            length = buf_avail_len;
                            break '__lbl_free_mem;
                        }
                        ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"%pM %4u  %3u   %3u\n\0".as_ptr()) as *const u8), bssid, ((*((((&raw mut (*(scan)).cand)) as *mut wmi_roam_scan_cand)).wrapping_offset((rci) as isize))).freq, ((*((((&raw mut (*(scan)).cand)) as *mut wmi_roam_scan_cand)).wrapping_offset((rci) as isize))).score, ((*((((&raw mut (*(scan)).cand)) as *mut wmi_roam_scan_cand)).wrapping_offset((rci) as isize))).rssi);
                        if ((ret) <= ((0 as i32))) {
                            break '__lbl_free_mem;
                        }
                        { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
                    }
                }
            }
        }
    } // label: free_mem
    __qdf_mem_free(((roam_stats) as *mut core::ffi::c_void));
    return length;
    0 as i64
}

// source line 543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_debugfs_update_roam_stats(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut len: i64 = (0 as i64);
    let mut ret_val: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    len = wlan_hdd_current_time_info_debugfs(buf, ((buf_avail_len).wrapping_sub(len)));
    if ((len) >= (buf_avail_len)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_debugfs_update_roam_stats\0".as_ptr()) as *const u8));
        return buf_avail_len;
    }
    if (((*(adapter)).device_mode) != ((0 as u32))) {
        ret_val = scnprintf((buf).wrapping_offset((len) as isize), ((((buf_avail_len).wrapping_sub(len))) as u64), ((b"Interface is not in STA Mode\n\0".as_ptr()) as *const u8));
        if ((ret_val) <= ((0 as i32))) {
            return len;
        }
        { let __old = len; let __nv = __old.wrapping_add(((ret_val) as i64)); len = __nv; __nv };
        return len;
    }
    if ((len) >= (buf_avail_len)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_debugfs_update_roam_stats\0".as_ptr()) as *const u8));
        return buf_avail_len;
    }
    { let __old = len; let __nv = __old.wrapping_add(wlan_hdd_update_roam_stats(hdd_ctx, adapter, (buf).wrapping_offset((len) as isize), ((buf_avail_len).wrapping_sub(len)))); len = __nv; __nv };
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return len;
}

