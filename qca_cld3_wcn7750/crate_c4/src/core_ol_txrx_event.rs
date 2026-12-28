// ===========================================================================
// LAYER 1: Module Core Logic — ol_txrx_event
// Source: qcom/opensource/wlan/qcacld-3.0/core/dp/txrx/ol_txrx_event.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 22
#[inline(always)]
unsafe extern "C" fn wdi_event_next_sub(mut wdi_sub: *mut wdi_event_subscribe_t) -> *mut wdi_event_subscribe_t {
    if (!(!(wdi_sub).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid subscriber in %s\n\0".as_ptr()) as *const u8), ((b"wdi_event_next_sub\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    }
    return ((*(wdi_sub)).r#priv).next;
}

// source line 34
#[inline(always)]
unsafe extern "C" fn wdi_event_del_subs(mut wdi_sub: *mut wdi_event_subscribe_t, mut event_index: i32) {
    let mut deallocate_sub: Option<unsafe extern "C" fn(u32, u32)> = (Option::<unsafe extern "C" fn(u32, u32)>::None);
    '__kf_loop_1: while !(wdi_sub).is_null() {
        let mut next: *mut wdi_event_subscribe_t = wdi_event_next_sub(wdi_sub);
        if !((*(wdi_sub)).context).is_null() {
            deallocate_sub = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(u32, u32)>>(((*(wdi_sub)).context) as *const ());
            ((deallocate_sub).unwrap_unchecked())((((512 as i32)) as u32), (((((256 as i32)).wrapping_add(event_index))) as u32));
        }
        wdi_sub = next;
    }
}

// source line 55
#[inline(always)]
unsafe extern "C" fn wdi_event_iter_sub(mut pdev: *mut ol_txrx_pdev_t, mut event_index: u32, mut wdi_sub: *mut wdi_event_subscribe_t, mut data: *mut core::ffi::c_void) {
    let mut event: u32 = ((event_index).wrapping_add((((256 as i32)) as u32)));
    if !(wdi_sub).is_null() {
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                (((*(wdi_sub)).callback).unwrap_unchecked())(((pdev) as *mut core::ffi::c_void), event, data, (0 as u16), (0 as u32));
            }
            if !(!({ let __v: *mut wdi_event_subscribe_t = wdi_event_next_sub(wdi_sub); wdi_sub = __v; __v }).is_null()) { break '__kf_loop_1; }
        }
    }
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wdi_event_handler(mut event: u32, mut pdev_id: u8, mut data: *mut core::ffi::c_void) {
    let mut event_index: u32 = 0 as u32;
    let mut wdi_sub: *mut wdi_event_subscribe_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    let mut soc: *mut ol_txrx_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"wdi_event_handler\0".as_ptr()) as *const u8))) as *mut ol_txrx_soc_t);
    let mut txrx_pdev: *mut ol_txrx_pdev_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_txrx_pdev_t);
    if (!((event) != 0)) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WDI event\0".as_ptr()) as *const u8), ((b"wdi_event_handler\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(soc).is_null())) {
        return;
    }
    txrx_pdev = ol_txrx_get_pdev_from_pdev_id(soc, pdev_id);
    if (!(!(txrx_pdev).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"wdi_event_handler\0".as_ptr()) as *const u8));
        return;
    }
    event_index = ((event).wrapping_sub((((256 as i32)) as u32)));
    wdi_sub = (*((*(txrx_pdev)).wdi_event_list).wrapping_offset((event_index) as isize));
    wdi_event_iter_sub(txrx_pdev, event_index, wdi_sub, data);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wdi_event_sub(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut pevent_cb_sub: *mut wdi_event_subscribe_t, mut event: u32) -> i32 {
    let mut event_index: u32 = 0 as u32;
    let mut wdi_sub: *mut wdi_event_subscribe_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    let mut soc: *mut ol_txrx_soc_t = cdp_soc_t_to_ol_txrx_soc_t(soc_hdl);
    let mut txrx_pdev: *mut ol_txrx_pdev_t = ol_txrx_get_pdev_from_pdev_id(soc, pdev_id);
    let mut event_cb_sub: *mut wdi_event_subscribe_t = pevent_cb_sub;
    if (((!(!(txrx_pdev).is_null()))) || ((!(!((*(txrx_pdev)).wdi_event_list).is_null())))) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid txrx_pdev or wdi_event_list in %s\0".as_ptr()) as *const u8), ((b"wdi_event_sub\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(event_cb_sub).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid callback in %s\0".as_ptr()) as *const u8), ((b"wdi_event_sub\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((!((event) != 0))) || (((event) >= ((((307 as i32)) as u32)))))) || (((event) < ((((256 as i32)) as u32))))) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid event in %s\0".as_ptr()) as *const u8), ((b"wdi_event_sub\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event_index = ((event).wrapping_sub((((256 as i32)) as u32)));
    wdi_sub = (*((*(txrx_pdev)).wdi_event_list).wrapping_offset((event_index) as isize));
    if (!(!(wdi_sub).is_null())) {
        wdi_sub = event_cb_sub;
        ((*(wdi_sub)).r#priv).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
        ((*(wdi_sub)).r#priv).prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
        (*((*(txrx_pdev)).wdi_event_list).wrapping_offset((event_index) as isize)) = wdi_sub;
        return (0 as i32);
    }
    ((*(event_cb_sub)).r#priv).next = wdi_sub;
    ((*(event_cb_sub)).r#priv).prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    ((*(wdi_sub)).r#priv).prev = event_cb_sub;
    (*((*(txrx_pdev)).wdi_event_list).wrapping_offset((event_index) as isize)) = event_cb_sub;
    return (0 as i32);
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wdi_event_unsub(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut pevent_cb_sub: *mut wdi_event_subscribe_t, mut event: u32) -> i32 {
    let mut event_index: u32 = ((event).wrapping_sub((((256 as i32)) as u32)));
    let mut soc: *mut ol_txrx_soc_t = cdp_soc_t_to_ol_txrx_soc_t(soc_hdl);
    let mut txrx_pdev: *mut ol_txrx_pdev_t = ol_txrx_get_pdev_from_pdev_id(soc, pdev_id);
    let mut event_cb_sub: *mut wdi_event_subscribe_t = pevent_cb_sub;
    if (!(!(txrx_pdev).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid txrx_pdev in %s\0".as_ptr()) as *const u8), ((b"wdi_event_unsub\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(event_cb_sub).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid callback in %s\0".as_ptr()) as *const u8), ((b"wdi_event_unsub\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(((*(event_cb_sub)).r#priv).prev).is_null())) {
        (*((*(txrx_pdev)).wdi_event_list).wrapping_offset((event_index) as isize)) = ((*(event_cb_sub)).r#priv).next;
    } else {
        ((*(((*(event_cb_sub)).r#priv).prev)).r#priv).next = ((*(event_cb_sub)).r#priv).next;
    }
    if !(((*(event_cb_sub)).r#priv).next).is_null() {
        ((*(((*(event_cb_sub)).r#priv).next)).r#priv).prev = ((*(event_cb_sub)).r#priv).prev;
    }
    return (0 as i32);
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wdi_event_attach(mut txrx_pdev: *mut ol_txrx_pdev_t) -> i32 {
    if (!(!(txrx_pdev).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid device in %s\nWDI event attach failed\0".as_ptr()) as *const u8), ((b"wdi_event_attach\0".as_ptr()) as *const u8));
        return ((-1i128) as i32);
    }
    (*(txrx_pdev)).wdi_event_list = ((__qdf_mem_malloc((2200 as u64), ((b"wdi_event_attach\0".as_ptr()) as *const u8), (((205 as i32)) as u32))) as *mut *mut wdi_event_subscribe_t);
    if (!(!((*(txrx_pdev)).wdi_event_list).is_null())) {
        return (2 as i32);
    }
    return (0 as i32);
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wdi_event_detach(mut txrx_pdev: *mut ol_txrx_pdev_t) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut wdi_sub: *mut wdi_event_subscribe_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wdi_event_subscribe_t);
    if (!(!(txrx_pdev).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid device in %s\nWDI detach failed\0".as_ptr()) as *const u8), ((b"wdi_event_detach\0".as_ptr()) as *const u8));
        return ((-1i128) as i32);
    }
    if (!(!((*(txrx_pdev)).wdi_event_list).is_null())) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wdi_event_list is NULL\0".as_ptr()) as *const u8), ((b"wdi_event_detach\0".as_ptr()) as *const u8));
        return ((-1i128) as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((51 as i32)))) { break '__kf_loop_1; }
            wdi_sub = (*((*(txrx_pdev)).wdi_event_list).wrapping_offset((i) as isize));
            if !(wdi_sub).is_null() {
                wdi_event_del_subs(wdi_sub, i);
            }
        }
    }
    __qdf_mem_free((((*(txrx_pdev)).wdi_event_list) as *mut core::ffi::c_void));
    (*(txrx_pdev)).wdi_event_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut wdi_event_subscribe_t);
    return (0 as i32);
}

