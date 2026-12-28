// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_fips
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_fips.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 57
unsafe extern "C" fn hdd_fips_event_dup(mut dest: *mut wmi_host_fips_event_param, mut src: *const wmi_host_fips_event_param) -> i32 {
    (*(dest)) = (*(src));
    if ((*(dest)).data_len) != 0 {
        (*(dest)).data = ((__qdf_mem_malloc((((*(dest)).data_len) as u64), ((b"hdd_fips_event_dup\0".as_ptr()) as *const u8), (((62 as i32)) as u32))) as *mut u32);
        if (!(!((*(dest)).data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        qdf_mem_copy((((*(dest)).data) as *mut core::ffi::c_void), (((*(src)).data) as *const core::ffi::c_void), (*(src)).data_len);
    } else {
        (*(dest)).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    }
    return (0 as i32);
}

// source line 82
unsafe extern "C" fn hdd_fips_cb(mut cookie: *mut core::ffi::c_void, mut response: *mut wmi_host_fips_event_param) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut context: *mut hdd_fips_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_fips_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(response).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: response is NULL\0".as_ptr()) as *const u8), ((b"hdd_fips_cb\0".as_ptr()) as *const u8));
        return;
    }
    request = osif_request_get(cookie);
    if (!(!(request).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Obsolete request\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"pdev_id %u, status %u, data_len %u\0".as_ptr()) as *const u8), (*(response)).pdev_id, (*(response)).error_status, (*(response)).data_len);
    qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((*(response)).data) as *mut core::ffi::c_void), (((*(response)).data_len) as i32));
    context = ((osif_request_priv(request)) as *mut hdd_fips_context);
    if ((*(response)).error_status) != 0 {
        (*(context)).status = ((110 as i32)).wrapping_neg();
    } else {
        (*(context)).status = hdd_fips_event_dup((((&raw mut (*(context)).response)) as *mut wmi_host_fips_event_param), ((response) as *const wmi_host_fips_event_param));
    }
    osif_request_complete(request);
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 121
unsafe extern "C" fn hdd_fips_context_dealloc(mut r#priv: *mut core::ffi::c_void) {
    let mut context: *mut hdd_fips_context = ((r#priv) as *mut hdd_fips_context);
    __qdf_mem_free(((((*(context)).response).data) as *mut core::ffi::c_void));
}

// source line 129
unsafe extern "C" fn hdd_fips_validate_request(mut user_request: *mut iw_fips_test_request, mut request_len: u32) -> i32 {
    let mut expected_data_len: u32 = 0 as u32;
    if ((((request_len) as u64)) < ((48u64))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Request len %u is too small\0".as_ptr()) as *const u8), request_len);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(user_request)).key_len) != ((((16 as i32)) as u32)))) && ((((*(user_request)).key_len) != ((((32 as i32)) as u32))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid key len %u\0".as_ptr()) as *const u8), (*(user_request)).key_len);
        return ((22 as i32)).wrapping_neg();
    }
    expected_data_len = ((((((request_len) as u64)).wrapping_sub((48u64)))) as u32);
    if ((expected_data_len) != ((*(user_request)).data_len)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Unexpected data_len %u for request_len %u\0".as_ptr()) as *const u8), (*(user_request)).data_len, request_len);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(user_request)).mode) != ((0 as u32)))) && ((((*(user_request)).mode) != ((((1 as i32)) as u32))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid mode %u\0".as_ptr()) as *const u8), (*(user_request)).mode);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(user_request)).operation) != ((0 as u32)))) && ((((*(user_request)).operation) != ((((1 as i32)) as u32))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid operation %u\0".as_ptr()) as *const u8), (*(user_request)).operation);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 167
unsafe extern "C" fn __hdd_fips_test(mut dev: *mut net_device, mut info: *mut iw_request_info, mut wrqu: *mut iwreq_data, mut extra: *mut u8) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut user_request: *mut iw_fips_test_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iw_fips_test_request);
    let mut user_response: *mut iw_fips_test_response = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iw_fips_test_response);
    let mut request_len: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut context: *mut hdd_fips_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_fips_context);
    let mut fips_request: *mut fips_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fips_params);
    let mut fips_response: *mut wmi_host_fips_event_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_fips_event_param);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((72u64)) as u32);
__init.timeout_ms = (((5000 as i32)) as u32);
__init.dealloc = Some(hdd_fips_context_dealloc);
__init } };
    '__lbl_cleanup: {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        hdd_ctx = (*(adapter)).hdd_ctx;
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_fips_test\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            return ret;
        }
        user_request = ((extra) as *mut iw_fips_test_request);
        request_len = ((((*(wrqu)).data).length) as u32);
        ret = hdd_fips_validate_request(user_request, request_len);
        if (ret) != 0 {
            return ret;
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"__hdd_fips_test\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        context = ((osif_request_priv(request)) as *mut hdd_fips_context);
        fips_request = (((&raw mut (*(context)).request)) as *mut fips_params);
        (*(fips_request)).key = (((((((&raw mut (*(user_request)).key)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        (*(fips_request)).key_len = (*(user_request)).key_len;
        (*(fips_request)).data = (((((((&raw mut (*(user_request)).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        (*(fips_request)).data_len = (*(user_request)).data_len;
        (*(fips_request)).mode = (*(user_request)).mode;
        (*(fips_request)).op = (*(user_request)).operation;
        (*(fips_request)).pdev_id = (((1 as i32)) as u32);
        cookie = osif_request_cookie(request);
        qdf_status = sme_fips_request((*(hdd_ctx)).mac_handle, (((&raw mut (*(context)).request)) as *mut fips_params), Some(hdd_fips_cb), cookie);
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to post fips message\0".as_ptr()) as *const u8), ((b"__hdd_fips_test\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_cleanup;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out\0".as_ptr()) as *const u8), ((b"__hdd_fips_test\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        ret = (*(context)).status;
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response processing failed\0".as_ptr()) as *const u8), ((b"__hdd_fips_test\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        fips_response = (((&raw mut (*(context)).response)) as *mut wmi_host_fips_event_param);
        if (((*(fips_response)).data_len) != ((*(fips_request)).data_len)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data length mismatch, got %u, expected %u\0".as_ptr()) as *const u8), ((b"__hdd_fips_test\0".as_ptr()) as *const u8), (*(fips_response)).data_len, (*(fips_request)).data_len);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_cleanup;
        }
        user_response = ((extra) as *mut iw_fips_test_response);
        (*(user_response)).status = (((*(context)).status) as u32);
        if ((*(user_response)).status) != 0 {
            (*(user_response)).data_len = (0 as u32);
        } else {
            (*(user_response)).data_len = (*(fips_response)).data_len;
            qdf_mem_copy((((((&raw mut (*(user_response)).data)) as *mut u8)) as *mut core::ffi::c_void), (((*(fips_response)).data) as *const core::ffi::c_void), (*(fips_response)).data_len);
        }
        ((*(wrqu)).data).length = (((((8u64)).wrapping_add((((*(user_response)).data_len) as u64)))) as u16);
        if (copy_to_user(((*(wrqu)).data).pointer, ((user_response) as *const core::ffi::c_void), ((((*(wrqu)).data).length) as u64))) != 0 {
            ret = ((14 as i32)).wrapping_neg();
        }
    } // label: cleanup
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_fips_test(mut dev: *mut net_device, mut info: *mut iw_request_info, mut wrqu: *mut iwreq_data, mut extra: *mut u8) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_fips_test\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __hdd_fips_test(dev, info, wrqu, extra);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_fips_test\0".as_ptr()) as *const u8));
    return errno;
}

