// ===========================================================================
// LAYER 1: Module Core Logic — dp_wdi_event
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_wdi_event.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dp_wdi_event_handler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dp_wdi_event_handler ; .previous");

// source line 39
#[inline(always)]
unsafe extern "C" fn dp_wdi_event_next_sub(mut wdi_sub: *mut wdi_event_subscribe_t) -> *mut wdi_event_subscribe_t {
    if (!(!(wdi_sub).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid subscriber in %s\0".as_ptr()) as *const u8), ((b"dp_wdi_event_next_sub\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    }
    return ((*(wdi_sub)).r#priv).next;
}

// source line 60
#[inline(always)]
unsafe extern "C" fn dp_wdi_event_del_subs(mut wdi_sub: *mut wdi_event_subscribe_t, mut event_index: i32) {
}

// source line 80
#[inline(always)]
unsafe extern "C" fn dp_wdi_event_iter_sub(mut pdev: *mut dp_pdev, mut event_index: u32, mut wdi_sub: *mut wdi_event_subscribe_t, mut data: *mut core::ffi::c_void, mut peer_id: u16, mut status: i32) {
    let mut event: u32 = ((event_index).wrapping_add((((256 as i32)) as u32)));
    if !(wdi_sub).is_null() {
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                (((*(wdi_sub)).callback).unwrap_unchecked())((*(wdi_sub)).context, event, data, peer_id, ((status) as u32));
            }
            if !(!({ let __v: *mut wdi_event_subscribe_t = dp_wdi_event_next_sub(wdi_sub); wdi_sub = __v; __v }).is_null()) { break '__kf_loop_1; }
        }
    }
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wdi_event_handler(mut event: u32, mut soc: *mut dp_soc, mut data: *mut core::ffi::c_void, mut peer_id: u16, mut status: i32, mut pdev_id: u8) {
    let mut event_index: u32 = 0 as u32;
    let mut wdi_sub: *mut wdi_event_subscribe_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    let mut txrx_pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut soc_t: *mut dp_soc = soc;
    txrx_pdev = ((dp_get_pdev_for_mac_id(soc_t, ((pdev_id) as u32))) as *mut dp_pdev);
    if (!((event) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid WDI event in %s\0".as_ptr()) as *const u8), ((b"dp_wdi_event_handler\0".as_ptr()) as *const u8));
        return;
    }
    if (((!(!(txrx_pdev).is_null()))) || (((((*(txrx_pdev)).pdev_deinit) as i32)) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid pdev in WDI event handler\0".as_ptr()) as *const u8));
        return;
    }
    event_index = ((event).wrapping_sub((((256 as i32)) as u32)));
    {
        if core::hint::likely(!(txrx_pdev).is_null()) {
            { let __lp = ((((((&raw mut ((*(txrx_pdev)).stats).wdi_event)) as *mut u32)).wrapping_offset((event_index) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    wdi_sub = (*((*(txrx_pdev)).wdi_event_list).wrapping_offset((event_index) as isize));
    dp_wdi_event_iter_sub(txrx_pdev, event_index, wdi_sub, data, peer_id, status);
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wdi_event_sub(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut event_cb_sub_handle: *mut wdi_event_subscribe_t, mut event: u32) -> i32 {
    let mut event_index: u32 = 0 as u32;
    let mut wdi_sub: *mut wdi_event_subscribe_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    let mut wdi_sub_itr: *mut wdi_event_subscribe_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    let mut txrx_pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    let mut event_cb_sub: *mut wdi_event_subscribe_t = event_cb_sub_handle;
    if (!(!(txrx_pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid txrx_pdev in %s\0".as_ptr()) as *const u8), ((b"dp_wdi_event_sub\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(event_cb_sub).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid callback in %s\0".as_ptr()) as *const u8), ((b"dp_wdi_event_sub\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((!((event) != 0))) || (((event) >= ((((307 as i32)) as u32)))))) || (((event) < ((((256 as i32)) as u32))))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid event in %s\0".as_ptr()) as *const u8), ((b"dp_wdi_event_sub\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    dp_monitor_set_pktlog_wifi3(txrx_pdev, event, ((1 as i32)) != 0);
    event_index = ((event).wrapping_sub((((256 as i32)) as u32)));
    wdi_sub = (*((*(txrx_pdev)).wdi_event_list).wrapping_offset((event_index) as isize));
    if (!(!(wdi_sub).is_null())) {
        wdi_sub = event_cb_sub;
        ((*(wdi_sub)).r#priv).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
        ((*(wdi_sub)).r#priv).prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
        (*((*(txrx_pdev)).wdi_event_list).wrapping_offset((event_index) as isize)) = wdi_sub;
        return (0 as i32);
    }
    wdi_sub_itr = wdi_sub;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if ((wdi_sub_itr) == (event_cb_sub)) {
                qdf_trace_msg((((69 as i32)) as u32), (((4 as i32)) as u32), ((b"Duplicate wdi subscribe event detected %s\0".as_ptr()) as *const u8), ((b"dp_wdi_event_sub\0".as_ptr()) as *const u8));
                return (0 as i32);
            }
        }
        if !(!({ let __v: *mut wdi_event_subscribe_t = dp_wdi_event_next_sub(wdi_sub_itr); wdi_sub_itr = __v; __v }).is_null()) { break '__kf_loop_1; }
    }
    ((*(event_cb_sub)).r#priv).next = wdi_sub;
    ((*(event_cb_sub)).r#priv).prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    ((*(wdi_sub)).r#priv).prev = event_cb_sub;
    (*((*(txrx_pdev)).wdi_event_list).wrapping_offset((event_index) as isize)) = event_cb_sub;
    return (0 as i32);
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wdi_event_unsub(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut event_cb_sub_handle: *mut wdi_event_subscribe_t, mut event: u32) -> i32 {
    let mut event_index: u32 = ((event).wrapping_sub((((256 as i32)) as u32)));
    let mut txrx_pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    let mut event_cb_sub: *mut wdi_event_subscribe_t = event_cb_sub_handle;
    if (((!(!(txrx_pdev).is_null()))) || ((!(!(event_cb_sub).is_null())))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid callback or pdev in %s\0".as_ptr()) as *const u8), ((b"dp_wdi_event_unsub\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    dp_monitor_set_pktlog_wifi3(txrx_pdev, event, ((0 as i32)) != 0);
    if (!(!(((*(event_cb_sub)).r#priv).prev).is_null())) {
        (*((*(txrx_pdev)).wdi_event_list).wrapping_offset((event_index) as isize)) = ((*(event_cb_sub)).r#priv).next;
    } else {
        ((*(((*(event_cb_sub)).r#priv).prev)).r#priv).next = ((*(event_cb_sub)).r#priv).next;
    }
    if !(((*(event_cb_sub)).r#priv).next).is_null() {
        ((*(((*(event_cb_sub)).r#priv).next)).r#priv).prev = ((*(event_cb_sub)).r#priv).prev;
    }
    ((*(event_cb_sub)).r#priv).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    ((*(event_cb_sub)).r#priv).prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    return (0 as i32);
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wdi_event_attach(mut txrx_pdev: *mut dp_pdev) -> i32 {
    if (!(!(txrx_pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid device in %s\nWDI event attach failed\0".as_ptr()) as *const u8), ((b"dp_wdi_event_attach\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(txrx_pdev)).wdi_event_list = ((__qdf_mem_malloc((2200 as u64), ((b"dp_wdi_event_attach\0".as_ptr()) as *const u8), (((254 as i32)) as u32))) as *mut *mut wdi_event_subscribe_t);
    if (!(!((*(txrx_pdev)).wdi_event_list).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Insufficient memory for the WDI event lists\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_wdi_event_detach(mut txrx_pdev: *mut dp_pdev) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut wdi_sub: *mut wdi_event_subscribe_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    if (!(!(txrx_pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid device in %s\nWDI attach failed\0".as_ptr()) as *const u8), ((b"dp_wdi_event_detach\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(txrx_pdev)).wdi_event_list).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((51 as i32)))) { break '__kf_loop_1; }
            wdi_sub = (*((*(txrx_pdev)).wdi_event_list).wrapping_offset((i) as isize));
            dp_wdi_event_del_subs(wdi_sub, i);
        }
    }
    __qdf_mem_free((((*(txrx_pdev)).wdi_event_list) as *mut core::ffi::c_void));
    return (0 as i32);
}

