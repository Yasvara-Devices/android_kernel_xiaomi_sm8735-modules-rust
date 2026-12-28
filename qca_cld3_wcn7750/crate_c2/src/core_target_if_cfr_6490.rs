// ===========================================================================
// LAYER 1: Module Core Logic — target_if_cfr_6490
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cfr/src/target_if_cfr_6490.c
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
    pub static mut g_cfr_subscribe: wdi_event_subscribe_t = unsafe { core::mem::zeroed() };
}
use __globals::g_cfr_subscribe;

// source line 41
unsafe extern "C" fn target_cfr_callback(mut pdev_obj: *mut core::ffi::c_void, mut event: u32, mut data: *mut core::ffi::c_void, mut peer_id: u16, mut status: u32) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut nbuf: *mut sk_buff = ((data) as *mut sk_buff);
    let mut data_clone: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    pdev = ((pdev_obj) as *mut wlan_objmgr_pdev);
    if core::hint::unlikely((((!(!(pdev).is_null()))) || ((!(!(data).is_null()))))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev %pK or data %pK for event %d\0".as_ptr()) as *const u8), ((b"target_cfr_callback\0".as_ptr()) as *const u8), pdev, data, event);
        qdf_nbuf_free(nbuf);
        return;
    }
    if ((event) != ((((268 as i32)) as u32))) {
        __qdf_trace_noop((((106 as i32)) as u32), ((b"event is %d\0".as_ptr()) as *const u8), event);
        qdf_nbuf_free(nbuf);
        return;
    }
    data_clone = qdf_nbuf_clone(nbuf);
    if !(data_clone).is_null() {
        wlan_cfr_rx_tlv_process(pdev, ((data_clone) as *mut core::ffi::c_void));
    }
    qdf_nbuf_free(nbuf);
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_subscribe_ppdu_desc(mut pdev: *mut wlan_objmgr_pdev, mut is_subscribe: bool) -> u32 {
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null pdev\0".as_ptr()) as *const u8), ((b"target_if_cfr_subscribe_ppdu_desc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pcfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pcfr).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pcfr is NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_subscribe_ppdu_desc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null psoc\0".as_ptr()) as *const u8), ((b"target_if_cfr_subscribe_ppdu_desc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    soc = ((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null soc\0".as_ptr()) as *const u8), ((b"target_if_cfr_subscribe_ppdu_desc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (g_cfr_subscribe).callback = Some(target_cfr_callback);
    (g_cfr_subscribe).context = ((pdev) as *mut core::ffi::c_void);
    cdp_set_cfr_rcc(soc, (0 as u8), is_subscribe);
    cdp_enable_mon_reap_timer(soc, (((1 as i32)) as u32), is_subscribe);
    if is_subscribe {
        if (cdp_wdi_event_sub(soc, (0 as u8), (((&raw mut (g_cfr_subscribe))) as *mut wdi_event_subscribe_t), (((268 as i32)) as u32))) != 0 {
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wdi event sub fail\0".as_ptr()) as *const u8), ((b"target_if_cfr_subscribe_ppdu_desc\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    } else {
        if (cdp_wdi_event_unsub(soc, (0 as u8), (((&raw mut (g_cfr_subscribe))) as *mut wdi_event_subscribe_t), (((268 as i32)) as u32))) != 0 {
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wdi event unsub fail\0".as_ptr()) as *const u8), ((b"target_if_cfr_subscribe_ppdu_desc\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

