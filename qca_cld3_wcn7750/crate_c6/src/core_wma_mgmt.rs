// ===========================================================================
// LAYER 1: Module Core Logic — wma_mgmt
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_mgmt.c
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
    pub static wma_mpdu_spacing: [u8; 8] = unsafe { { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((1 as i32)) as u8);
__init[3] = (((1 as i32)) as u8);
__init[4] = (((2 as i32)) as u8);
__init[5] = (((4 as i32)) as u8);
__init[6] = (((8 as i32)) as u8);
__init[7] = (((16 as i32)) as u8);
__init } };
}
use __globals::wma_mpdu_spacing;

// source line 114
unsafe extern "C" fn wma_send_bcn_buf_ll(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut param_buf: *mut WMI_HOST_SWBA_EVENTID_param_tlvs) {
    let mut wh: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut bcn: *mut beacon_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_info);
    let mut tim_info: *mut wmi_tim_info = (*(param_buf)).tim_info;
    let mut bcn_payload: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: u32 = 0 as u32;
    let mut tim_ie: *mut beacon_tim_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_tim_ie);
    let mut p2p_noa_info: *mut wmi_p2p_noa_info = (*(param_buf)).p2p_noa_info;
    let mut noa_ie: p2p_sub_element_noa = core::mem::zeroed::<p2p_sub_element_noa>();
    let mut params: wmi_bcn_send_from_host = core::mem::zeroed::<wmi_bcn_send_from_host>();
    let mut i: u8 = 0 as u8;
    bcn = ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).beacon;
    if (((!(!(bcn).is_null()))) || ((!(!((*(bcn)).buf).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid beacon buffer\0".as_ptr()) as *const u8), ((b"wma_send_bcn_buf_ll\0".as_ptr()) as *const u8));
        return;
    }
    if (((!(!((*(param_buf)).tim_info).is_null()))) || ((!(!((*(param_buf)).p2p_noa_info).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid tim info or p2p noa info\0".as_ptr()) as *const u8), ((b"wma_send_bcn_buf_ll\0".as_ptr()) as *const u8));
        return;
    }
    if (((((((*(p2p_noa_info)).noa_attributes) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) > ((((4 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Too many descriptors %d\0".as_ptr()) as *const u8), ((b"wma_send_bcn_buf_ll\0".as_ptr()) as *const u8), (((((*(p2p_noa_info)).noa_attributes) & ((4278190080 as u32)))) >> (((24 as i32)) as u32)));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(bcn)).lock)) as *mut qdf_spinlock), ((b"wma_send_bcn_buf_ll\0".as_ptr()) as *const u8));
    bcn_payload = qdf_nbuf_data((*(bcn)).buf);
    tim_ie = ((((((bcn_payload).wrapping_offset(((*(bcn)).tim_ie_offset) as isize))) as *mut u8)) as *mut beacon_tim_ie);
    if ((*(tim_info)).tim_changed) != 0 {
        if ((*(tim_info)).tim_num_ps_pending) != 0 {
            qdf_mem_copy((((((&raw mut (*(tim_ie)).tim_bitmap)) as *mut [u8; 0])) as *mut core::ffi::c_void), (((((&raw mut (*(tim_info)).tim_bitmap)) as *mut u32)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        } else {
            qdf_mem_zero((((((&raw mut (*(tim_ie)).tim_bitmap)) as *mut [u8; 0])) as *mut core::ffi::c_void), (((6 as i32)) as u32));
        }
        core::ptr::write_unaligned(((&raw mut (*(tim_ie)).tim_bitctl)) as *mut u8, (0 as u8));
    }
    if ((((core::ptr::read_unaligned(((&raw mut (*(tim_ie)).dtim_count)) as *const u8)) as i32)) == ((0 as i32))) {
        core::ptr::write_unaligned(((&raw mut (*(tim_ie)).dtim_count)) as *mut u8, ((((((core::ptr::read_unaligned(((&raw mut (*(tim_ie)).dtim_period)) as *const u8)) as i32)).wrapping_sub((1 as i32)))) as u8));
    } else {
        { let __up = ((&raw mut (*(tim_ie)).dtim_count)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_sub(1); core::ptr::write_unaligned(__up, __nv); __old };
    }
    (*(bcn)).dtim_count = core::ptr::read_unaligned(((&raw mut (*(tim_ie)).dtim_count)) as *const u8);
    if ((((*(tim_info)).tim_mcast) != 0) && (((((((core::ptr::read_unaligned(((&raw mut (*(tim_ie)).dtim_count)) as *const u8)) as i32)) == ((0 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(tim_ie)).dtim_period)) as *const u8)) as i32)) == ((1 as i32))))))) {
        { let __up = ((&raw mut (*(tim_ie)).tim_bitctl)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    } else {
        { let __up = ((&raw mut (*(tim_ie)).tim_bitctl)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old & ((((!((1 as i32)))) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (((((((*(bcn)).seq_no) as i32)) & ((4095 as i32)))) < ((256 as i32))) {
        (*(bcn)).seq_no = (((256 as i32)) as u16);
    }
    wh = ((bcn_payload) as *mut ieee80211_frame);
    (*((((((((((&raw mut (*(wh)).i_seq)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u16))) = (((((((*(bcn)).seq_no) as i32)) << (((4 as i32)) as u32))) as u16);
    { let __lp = ((&raw mut (*(bcn)).seq_no)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if ((((*(p2p_noa_info)).noa_attributes) & ((((1 as i32)) as u32)))) != 0 {
        qdf_mem_zero((((((&raw mut (noa_ie))) as *mut p2p_sub_element_noa)) as *mut core::ffi::c_void), (((57u64)) as u32));
        (noa_ie).index = (((((((*(p2p_noa_info)).noa_attributes) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
        p2p_sub_element_noa::__bf_set_oppPS((((&raw mut (noa_ie))) as *mut p2p_sub_element_noa), (((((((*(p2p_noa_info)).noa_attributes) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8));
        p2p_sub_element_noa::__bf_set_ctwindow((((&raw mut (noa_ie))) as *mut p2p_sub_element_noa), (((((((*(p2p_noa_info)).noa_attributes) & ((((16646144 as i32)) as u32)))) >> (((17 as i32)) as u32))) as u8));
        (noa_ie).num_descriptors = (((((((*(p2p_noa_info)).noa_attributes) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as u8);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"index %u, oppPs %u, ctwindow %u, num_descriptors = %u\0".as_ptr()) as *const u8), (((noa_ie).index) as i32), ((p2p_sub_element_noa::__bf_get_oppPS((((&raw mut (noa_ie))) as *const p2p_sub_element_noa))) as i32), ((p2p_sub_element_noa::__bf_get_ctwindow((((&raw mut (noa_ie))) as *const p2p_sub_element_noa))) as i32), (((noa_ie).num_descriptors) as i32));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((noa_ie).num_descriptors) as i32)))) { break '__kf_loop_1; }
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (noa_ie).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).type_count)) as *mut u8, ((((*((((&raw mut (*(p2p_noa_info)).noa_descriptors)) as *mut wmi_p2p_noa_descriptor)).wrapping_offset((i) as isize))).type_count) as u8));
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (noa_ie).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).duration)) as *mut u32, ((*((((&raw mut (*(p2p_noa_info)).noa_descriptors)) as *mut wmi_p2p_noa_descriptor)).wrapping_offset((i) as isize))).duration);
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (noa_ie).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).interval)) as *mut u32, ((*((((&raw mut (*(p2p_noa_info)).noa_descriptors)) as *mut wmi_p2p_noa_descriptor)).wrapping_offset((i) as isize))).interval);
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (noa_ie).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).start_time)) as *mut u32, ((*((((&raw mut (*(p2p_noa_info)).noa_descriptors)) as *mut wmi_p2p_noa_descriptor)).wrapping_offset((i) as isize))).start_time);
                __qdf_trace_noop((((54 as i32)) as u32), ((b"NoA descriptor[%d] type_count %u, duration %u, interval %u, start_time = %u\0".as_ptr()) as *const u8), ((i) as i32), ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (noa_ie).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).type_count)) as *const u8)) as i32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (noa_ie).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).duration)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (noa_ie).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).interval)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (noa_ie).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).start_time)) as *const u32));
            }
        }
        wma_update_noa(bcn, (((&raw mut (noa_ie))) as *mut p2p_sub_element_noa));
        wma_update_probe_resp_noa(wma, (((&raw mut (noa_ie))) as *mut p2p_sub_element_noa));
    }
    if ((*(bcn)).dma_mapped) != 0 {
        qdf_nbuf_unmap_single((*(wma)).qdf_dev, (*(bcn)).buf, (((1 as i32)) as u32));
        (*(bcn)).dma_mapped = (0 as u8);
    }
    ret = qdf_nbuf_map_single((*(wma)).qdf_dev, (*(bcn)).buf, (((1 as i32)) as u32));
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed map beacon buf to DMA region\0".as_ptr()) as *const u8), ((b"wma_send_bcn_buf_ll\0".as_ptr()) as *const u8));
        qdf_spin_unlock_bh((((&raw mut (*(bcn)).lock)) as *mut qdf_spinlock));
        return;
    }
    (*(bcn)).dma_mapped = (((1 as i32)) as u8);
    (params).vdev_id = ((vdev_id) as u32);
    (params).data_len = (*(bcn)).len;
    (params).frame_ctrl = (((*((((((&raw mut (*(wh)).i_fc)) as *mut u8)) as *mut u16)))) as u32);
    (params).frag_ptr = ((qdf_nbuf_get_frag_paddr((*(bcn)).buf, (0 as u32))) as u32);
    (params).dtim_flag = (0 as u32);
    if ((((core::ptr::read_unaligned(((&raw mut (*(tim_ie)).dtim_count)) as *const u8)) as i32)) == ((0 as i32))) {
        { let __lp = ((&raw mut (params).dtim_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        if (((((core::ptr::read_unaligned(((&raw mut (*(tim_ie)).tim_bitctl)) as *const u8)) as i32)) & ((1 as i32)))) != 0 {
            { let __lp = ((&raw mut (params).dtim_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
        }
    }
    wmi_unified_bcn_buf_ll_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (params))) as *mut wmi_bcn_send_from_host));
    qdf_spin_unlock_bh((((&raw mut (*(bcn)).lock)) as *mut qdf_spinlock));
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_beacon_swba_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_HOST_SWBA_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_HOST_SWBA_EVENTID_param_tlvs);
    let mut swba_event: *mut wmi_host_swba_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_swba_event_fixed_param);
    let mut vdev_map: u32 = 0 as u32;
    let mut vdev_id: u8 = (0 as u8);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_beacon_swba_handler\0".as_ptr()) as *const u8));
    param_buf = ((event) as *mut WMI_HOST_SWBA_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid swba event buffer\0".as_ptr()) as *const u8), ((b"wma_beacon_swba_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    swba_event = (*(param_buf)).fixed_param;
    vdev_map = (*(swba_event)).vdev_map;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_map = %d\0".as_ptr()) as *const u8), vdev_map);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; { let __old = vdev_map; let __nv = (__old >> (((1 as i32)) as u32)); vdev_map = __nv; __nv } }; }
            if !((((vdev_map) != 0) && (((((vdev_id) as i32)) < ((((*(wma)).max_bssid) as i32)))))) { break '__kf_loop_1; }
            if (!((((vdev_map) & ((((1 as i32)) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            if (!((cdp_cfg_is_high_latency(((soc) as *mut cdp_soc_t), ((__cds_get_context((((65 as i32)) as u32), ((b"wma_beacon_swba_handler\0".as_ptr()) as *const u8))) as *mut cdp_cfg))) != 0)) {
                wma_send_bcn_buf_ll(wma, vdev_id, param_buf);
            }
            break '__kf_loop_1;
        }
    }
    return (0 as i32);
}

// source line 326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_sta_kickout_event(mut kickout_reason: u32, mut vdev_id: u8, mut macaddr: *mut u8) {
    let mut sta_kickout: host_event_wlan_kickout = core::mem::zeroed::<host_event_wlan_kickout>();
    qdf_mem_zero((((((&raw mut (sta_kickout))) as *mut host_event_wlan_kickout)) as *mut core::ffi::c_void), (((12u64)) as u32));
    (sta_kickout).reasoncode = kickout_reason;
    (sta_kickout).vdev_id = vdev_id;
    if !(macaddr).is_null() {
        qdf_mem_copy((((((&raw mut (sta_kickout).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    {
        host_diag_event_report_payload((((2873 as i32)) as u16), (((12u64)) as u16), (((((&raw mut (sta_kickout))) as *mut host_event_wlan_kickout)) as *mut core::ffi::c_void));
    }
}

// source line 340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_peer_sta_kickout_event_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut param_buf: *mut WMI_PEER_STA_KICKOUT_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_STA_KICKOUT_EVENTID_param_tlvs);
    let mut kickout_event: *mut wmi_peer_sta_kickout_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_sta_kickout_event_fixed_param);
    let mut vdev_id: u8 = 0 as u8;
    let mut macaddr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut del_sta_ctx: *mut tDeleteStaContext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tDeleteStaContext);
    let mut addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bssid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit_handler: {
        wma = ((handle) as *mut t_wma_handle);
        param_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_STA_KICKOUT_EVENTID_param_tlvs);
        kickout_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_sta_kickout_event_fixed_param);
        soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_peer_sta_kickout_event_handler\0".as_ptr()) as *const u8));
        param_buf = ((event) as *mut WMI_PEER_STA_KICKOUT_EVENTID_param_tlvs);
        kickout_event = (*(param_buf)).fixed_param;
        {
            (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(kickout_event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(kickout_event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(kickout_event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(kickout_event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(kickout_event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(kickout_event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        }
        if ((cdp_peer_get_vdevid(((soc) as *mut cdp_soc_t), (((&raw mut (macaddr))) as *mut u8), (((&raw mut (vdev_id))) as *mut u8))) != ((0 as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not able to find BSSID for peer [%pM]\0".as_ptr()) as *const u8), ((b"wma_peer_sta_kickout_event_handler\0".as_ptr()) as *const u8), (((&raw mut (macaddr))) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(wma_is_vdev_valid(((vdev_id) as u32)))) {
            return ((22 as i32)).wrapping_neg();
        }
        vdev = ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev;
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not able to find vdev for VDEV_%d\0".as_ptr()) as *const u8), ((b"wma_peer_sta_kickout_event_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return ((22 as i32)).wrapping_neg();
        }
        addr = wlan_vdev_mlme_get_macaddr(vdev);
        qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"STA kickout for %pM, on mac %pM, vdev %d, reason:%d\0".as_ptr()) as *const u8), (((&raw mut (macaddr))) as *mut u8), addr, ((vdev_id) as i32), (*(kickout_event)).reason);
        if wma_is_roam_in_progress(((vdev_id) as u32)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id %d: Ignore STA kick out since roaming is in progress\0".as_ptr()) as *const u8), ((b"wma_peer_sta_kickout_event_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return ((22 as i32)).wrapping_neg();
        }
        bssid = wma_get_vdev_bssid(vdev);
        if (!(!(bssid).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bssid for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_peer_sta_kickout_event_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return ((12 as i32)).wrapping_neg();
        }
        match (((*(kickout_event)).reason) as i128) {
            3 => '__kf_sw_1: {
                break '__lbl_exit_handler;
            },
            4 => '__kf_sw_1: {
                del_sta_ctx = ((__qdf_mem_malloc((20u64), ((b"wma_peer_sta_kickout_event_handler\0".as_ptr()) as *const u8), (((393 as i32)) as u32))) as *mut tDeleteStaContext);
                if (!(!(del_sta_ctx).is_null())) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mem alloc failed for struct del_sta_context for TDLS peer: %pM\0".as_ptr()) as *const u8), ((b"wma_peer_sta_kickout_event_handler\0".as_ptr()) as *const u8), (((&raw mut (macaddr))) as *mut u8));
                    return ((12 as i32)).wrapping_neg();
                }
                (*(del_sta_ctx)).is_tdls = ((1 as i32)) != 0;
                (*(del_sta_ctx)).vdev_id = vdev_id;
                qdf_mem_copy((((((&raw mut (*(del_sta_ctx)).addr2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (macaddr))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(del_sta_ctx)).bssId)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
                (*(del_sta_ctx)).reasonCode = (((1 as i32)) as u16);
                wma_send_msg(wma, (((5057 as i32)) as u16), ((del_sta_ctx) as *mut core::ffi::c_void), (0 as u32));
                break '__lbl_exit_handler;
            },
            0 => '__kf_sw_1: {
                if ((((((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).r#type) == ((((2 as i32)) as u32)))) && (((((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).sub_type) == ((0 as u32)))) || (((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).sub_type) == ((((2 as i32)) as u32)))))))) && ((!((qdf_mem_cmp(((bssid) as *const core::ffi::c_void), (((((&raw mut (macaddr))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
                    wma_sta_kickout_event((((2 as i32)) as u32), vdev_id, (((&raw mut (macaddr))) as *mut u8));
                    qdf_trace_msg((((54 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: WMI_PEER_STA_KICKOUT_REASON_UNSPECIFIED event for STA\0".as_ptr()) as *const u8), ((b"wma_peer_sta_kickout_event_handler\0".as_ptr()) as *const u8));
                    wma_beacon_miss_handler(wma, ((vdev_id) as u32), (((*(kickout_event)).rssi) as i32));
                    break '__lbl_exit_handler;
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        del_sta_ctx = ((__qdf_mem_malloc((20u64), ((b"wma_peer_sta_kickout_event_handler\0".as_ptr()) as *const u8), (((454 as i32)) as u32))) as *mut tDeleteStaContext);
        if (!(!(del_sta_ctx).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QDF MEM Alloc Failed for struct del_sta_context\0".as_ptr()) as *const u8), ((b"wma_peer_sta_kickout_event_handler\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        (*(del_sta_ctx)).is_tdls = ((0 as i32)) != 0;
        (*(del_sta_ctx)).vdev_id = vdev_id;
        qdf_mem_copy((((((&raw mut (*(del_sta_ctx)).addr2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (macaddr))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(del_sta_ctx)).bssId)) as *mut u8)) as *mut core::ffi::c_void), ((addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        if (((*(kickout_event)).reason) == ((((5 as i32)) as u32))) {
            (*(del_sta_ctx)).reasonCode = (((6 as i32)) as u16);
        } else {
            if (((*(kickout_event)).reason) == ((((1 as i32)) as u32))) {
                (*(del_sta_ctx)).reasonCode = (((7 as i32)) as u16);
            } else {
                (*(del_sta_ctx)).reasonCode = (((1 as i32)) as u16);
            }
        }
        if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((171 as i32)) as u32)) {
            (*(del_sta_ctx)).rssi = (((*(kickout_event)).rssi) as i8);
        } else {
            (*(del_sta_ctx)).rssi = (((((*(kickout_event)).rssi).wrapping_add(((((96 as i32)).wrapping_neg()) as u32)))) as i8);
        }
        wma_sta_kickout_event((((*(del_sta_ctx)).reasonCode) as u32), vdev_id, (((&raw mut (macaddr))) as *mut u8));
        wma_send_msg(wma, (((5057 as i32)) as u16), ((del_sta_ctx) as *mut core::ffi::c_void), (0 as u32));
        wma_lost_link_info_handler(wma, ((vdev_id) as u32), (((*(del_sta_ctx)).rssi) as i32));
    } // label: exit_handler
    return (0 as i32);
    0 as i32
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_unified_bcntx_status_event_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_OFFLOAD_BCN_TX_STATUS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_OFFLOAD_BCN_TX_STATUS_EVENTID_param_tlvs);
    let mut resp_event: *mut wmi_offload_bcn_tx_status_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_offload_bcn_tx_status_event_fixed_param);
    let mut beacon_tx_complete_ind: *mut sSirFirstBeaconTxCompleteInd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirFirstBeaconTxCompleteInd);
    param_buf = ((cmd_param_info) as *mut WMI_OFFLOAD_BCN_TX_STATUS_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bcn tx response event buffer\0".as_ptr()) as *const u8), ((b"wma_unified_bcntx_status_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    resp_event = (*(param_buf)).fixed_param;
    if (((*(resp_event)).vdev_id) >= ((((*(wma)).max_bssid) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_unified_bcntx_status_event_handler\0".as_ptr()) as *const u8), (*(resp_event)).vdev_id);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(((*((*(wma)).interfaces).wrapping_offset(((*(resp_event)).vdev_id) as isize))).vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_unified_bcntx_status_event_handler\0".as_ptr()) as *const u8), (*(resp_event)).vdev_id);
        return ((22 as i32)).wrapping_neg();
    }
    if ((((wma_is_vdev_in_ap_mode(wma, (((*(resp_event)).vdev_id) as u8))) as i32)) == ((0 as i32))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Beacon Tx Indication does not support type %d and sub_type %d\0".as_ptr()) as *const u8), ((*((*(wma)).interfaces).wrapping_offset(((*(resp_event)).vdev_id) as isize))).r#type, ((*((*(wma)).interfaces).wrapping_offset(((*(resp_event)).vdev_id) as isize))).sub_type);
        return (0 as i32);
    }
    beacon_tx_complete_ind = ((__qdf_mem_malloc((6u64), ((b"wma_unified_bcntx_status_event_handler\0".as_ptr()) as *const u8), (((528 as i32)) as u32))) as *mut sSirFirstBeaconTxCompleteInd);
    if (!(!(beacon_tx_complete_ind).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to alloc beacon_tx_complete_ind\0".as_ptr()) as *const u8), ((b"wma_unified_bcntx_status_event_handler\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    (*(beacon_tx_complete_ind)).messageType = (((4307 as i32)) as u16);
    (*(beacon_tx_complete_ind)).length = (((6u64)) as u16);
    (*(beacon_tx_complete_ind)).bss_idx = (((*(resp_event)).vdev_id) as u8);
    wma_send_msg(wma, (((4307 as i32)) as u16), ((beacon_tx_complete_ind) as *mut core::ffi::c_void), (0 as u32));
    return (0 as i32);
}

// source line 553
#[inline(always)]
unsafe extern "C" fn wma_get_go_probe_timeout(mut mac: *mut mac_context, mut max_inactive_time: *mut u32, mut max_unresponsive_time: *mut u32) {
    let mut keep_alive: u32 = 0 as u32;
    let mut status: u32 = cfg_p2p_get_go_link_monitor_period((*(mac)).psoc, max_inactive_time);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to go monitor period\0".as_ptr()) as *const u8), ((b"wma_get_go_probe_timeout\0".as_ptr()) as *const u8));
        (*(max_inactive_time)) = (((10 as i32)) as u32);
    }
    status = cfg_p2p_get_go_keepalive_period((*(mac)).psoc, (((&raw mut (keep_alive))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to read go keep alive\0".as_ptr()) as *const u8), ((b"wma_get_go_probe_timeout\0".as_ptr()) as *const u8));
        keep_alive = (((5 as i32)) as u32);
    }
    (*(max_unresponsive_time)) = (((*(max_inactive_time))).wrapping_add(keep_alive));
}

// source line 594
#[inline(always)]
unsafe extern "C" fn wma_get_link_probe_timeout(mut mac: *mut mac_context, mut sub_type: u32, mut max_inactive_time: *mut u32, mut max_unresponsive_time: *mut u32) {
    if ((sub_type) == ((((3 as i32)) as u32))) {
        wma_get_go_probe_timeout(mac, max_inactive_time, max_unresponsive_time);
    } else {
        (*(max_inactive_time)) = ((*((*(mac)).mlme_cfg)).timeouts).ap_link_monitor_timeout;
        (*(max_unresponsive_time)) = (((*(max_inactive_time))).wrapping_add(((*((*(mac)).mlme_cfg)).timeouts).ap_keep_alive_timeout));
    }
}

// source line 617
unsafe extern "C" fn wma_verify_rate_code(mut rate_code: u32, mut band: u32) -> bool {
    let mut preamble: u8 = 0 as u8;
    let mut nss: u8 = 0 as u8;
    let mut rate: u8 = 0 as u8;
    let mut valid: bool = ((1 as i32)) != 0;
    preamble = ((((((rate_code) & ((((192 as i32)) as u32)))) >> (((6 as i32)) as u32))) as u8);
    nss = ((((((rate_code) & ((((48 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    rate = ((((rate_code) & ((((15 as i32)) as u32)))) as u8);
    match ((((preamble) as i32)) as i128) {
        1 => '__kf_sw_1: {
            if ((((((((nss) as i32)) != ((0 as i32)))) || (((((rate) as i32)) > ((3 as i32)))))) || (((band) == ((((2 as i32)) as u32))))) {
                valid = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            if ((((((nss) as i32)) != ((0 as i32)))) || (((((rate) as i32)) > ((7 as i32))))) {
                valid = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((((nss) as i32)) != ((0 as i32)))) || (((((rate) as i32)) > ((7 as i32))))) {
                valid = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((((nss) as i32)) != ((0 as i32)))) || (((((rate) as i32)) > ((9 as i32))))) {
                valid = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return valid;
}

// source line 667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_vdev_mgmt_rate(mut wma: *mut t_wma_handle, mut vdev_id: u8) {
    let mut cfg_val: u32 = 0 as u32;
    let mut per_band_mgmt_tx_rate: u32 = 0 as u32;
    let mut band: u32 = 0 as u32;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut setparam: [dev_set_param; 2] = core::mem::zeroed::<[dev_set_param; 2]>();
    let mut index: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        per_band_mgmt_tx_rate = (0 as u32);
        band = (0 as u32);
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_set_vdev_mgmt_rate\0".as_ptr()) as *const u8))) as *mut mac_context);
        setparam = core::mem::zeroed::<[dev_set_param; 2]>();
        index = (0 as u8);
        status = (((16 as i32)) as u32);
        if (!(!(mac).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mac\0".as_ptr()) as *const u8), ((b"wma_set_vdev_mgmt_rate\0".as_ptr()) as *const u8));
            return;
        }
        cfg_val = ((((*((*(mac)).mlme_cfg)).sap_cfg).rate_tx_mgmt) as u32);
        band = (0 as u32);
        if ((((cfg_val) == ((((255 as i32)) as u32)))) || ((!(wma_verify_rate_code(cfg_val, band))))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"default WNI_CFG_RATE_FOR_TX_MGMT, ignore\0".as_ptr()) as *const u8));
        } else {
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((6 as i32)) as u32), cfg_val, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed at wmi_vdev_param_mgmt_tx_rate\0".as_ptr()) as *const u8), ((b"wma_set_vdev_mgmt_rate\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        }
        cfg_val = ((((*((*(mac)).mlme_cfg)).sap_cfg).rate_tx_mgmt_2g) as u32);
        band = (((1 as i32)) as u32);
        if ((((cfg_val) == ((((255 as i32)) as u32)))) || ((!(wma_verify_rate_code(cfg_val, band))))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"use default 2G MGMT rate.\0".as_ptr()) as *const u8));
            { let __old = per_band_mgmt_tx_rate; let __nv = (__old & ((((!((1073741824 as i32)))) as u32))); per_band_mgmt_tx_rate = __nv; __nv };
        } else {
            { let __old = per_band_mgmt_tx_rate; let __nv = (__old | ((((1073741824 as i32)) as u32))); per_band_mgmt_tx_rate = __nv; __nv };
            { let __old = per_band_mgmt_tx_rate; let __nv = (__old | (((cfg_val) & ((((2047 as i32)) as u32))))); per_band_mgmt_tx_rate = __nv; __nv };
        }
        cfg_val = ((((*((*(mac)).mlme_cfg)).sap_cfg).rate_tx_mgmt) as u32);
        band = (((2 as i32)) as u32);
        if ((((cfg_val) == ((((255 as i32)) as u32)))) || ((!(wma_verify_rate_code(cfg_val, band))))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"use default 5G MGMT rate.\0".as_ptr()) as *const u8));
            { let __old = per_band_mgmt_tx_rate; let __nv = (__old & ((((!(((-2147483648i128) as i32)))) as u32))); per_band_mgmt_tx_rate = __nv; __nv };
        } else {
            { let __old = per_band_mgmt_tx_rate; let __nv = (__old | (((((-2147483648i128) as i32)) as u32))); per_band_mgmt_tx_rate = __nv; __nv };
            { let __old = per_band_mgmt_tx_rate; let __nv = (__old | (((((cfg_val) & ((((2047 as i32)) as u32)))) << (((12 as i32)) as u32)))); per_band_mgmt_tx_rate = __nv; __nv };
        }
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((111 as i32)) as u32), per_band_mgmt_tx_rate, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed at wmi_vdev_param_per_band_mgmt_tx_rate\0".as_ptr()) as *const u8), ((b"wma_set_vdev_mgmt_rate\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = wma_send_multi_pdev_vdev_set_params((((1 as i32)) as u32), vdev_id, (((&raw mut (setparam))) as *mut dev_set_param), index);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send MGMT_TX_RATE vdev set params stat:%d\0".as_ptr()) as *const u8), status);
        }
    } // label: error
    return;
}

// source line 758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_sap_keepalive(mut wma: *mut t_wma_handle, mut vdev_id: u8) {
    let mut min_inactive_time: u32 = 0 as u32;
    let mut max_inactive_time: u32 = 0 as u32;
    let mut max_unresponsive_time: u32 = 0 as u32;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut status: u32 = 0 as u32;
    let mut setparam: [dev_set_param; 3] = core::mem::zeroed::<[dev_set_param; 3]>();
    let mut index: u8 = 0 as u8;
    '__lbl_error: {
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_set_sap_keepalive\0".as_ptr()) as *const u8))) as *mut mac_context);
        setparam = core::mem::zeroed::<[dev_set_param; 3]>();
        index = (0 as u8);
        if (!(!(mac).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mac\0".as_ptr()) as *const u8), ((b"wma_set_sap_keepalive\0".as_ptr()) as *const u8));
            return;
        }
        wma_get_link_probe_timeout(mac, ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).sub_type, (((&raw mut (max_inactive_time))) as *mut u32), (((&raw mut (max_unresponsive_time))) as *mut u32));
        min_inactive_time = { let __a: u32 = max_inactive_time; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((40 as i32)) as u32), min_inactive_time, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((3 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set wmi_vdev_param_ap_keepalive_min_idle_inactive_time_secs\0".as_ptr()) as *const u8), ((b"wma_set_sap_keepalive\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((41 as i32)) as u32), max_inactive_time, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((3 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set wmi_vdev_param_ap_keepalive_max_idle_inactive_time_secs\0".as_ptr()) as *const u8), ((b"wma_set_sap_keepalive\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((42 as i32)) as u32), max_unresponsive_time, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((3 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set wmi_vdev_param_ap_keepalive_max_unresponsive_time_secs\0".as_ptr()) as *const u8), ((b"wma_set_sap_keepalive\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = wma_send_multi_pdev_vdev_set_params((((1 as i32)) as u32), vdev_id, (((&raw mut (setparam))) as *mut dev_set_param), index);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Set AP MIN/MAX IDLE INACTIVE TIME, MAX UNRESPONSIVE TIME:%d\0".as_ptr()) as *const u8), ((b"wma_set_sap_keepalive\0".as_ptr()) as *const u8), status);
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id:%d min_inactive_time: %u max_inactive_time: %u max_unresponsive_time: %u\0".as_ptr()) as *const u8), ((vdev_id) as i32), min_inactive_time, max_inactive_time, max_unresponsive_time);
        }
    } // label: error
    return;
}

// source line 825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_sta_sa_query_param(mut wma: *mut t_wma_handle, mut vdev_id: u8) {
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_set_sta_sa_query_param\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut max_retries: u8 = 0 as u8;
    let mut retry_interval: u16 = 0 as u16;
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac context is NULL\0".as_ptr()) as *const u8), ((b"wma_set_sta_sa_query_param\0".as_ptr()) as *const u8));
        return;
    }
    max_retries = ((*((*(mac)).mlme_cfg)).gen).pmf_sa_query_max_retries;
    retry_interval = ((*((*(mac)).mlme_cfg)).gen).pmf_sa_query_retry_interval;
    wmi_unified_set_sta_sa_query_param_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, ((max_retries) as u32), ((retry_interval) as u32));
}

// source line 860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_sta_keep_alive(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut method: u32, mut timeperiod: u32, mut hostv4addr: *mut u8, mut destv4addr: *mut u8, mut destmac: *mut u8) {
    let mut params: sta_keep_alive_params = { let mut __init: sta_keep_alive_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut intr: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    if (__wma_validate_handle(wma, ((b"wma_set_sta_keep_alive\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    intr = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    if ((timeperiod) > ((((1000 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid period %d Max limit %d\0".as_ptr()) as *const u8), ((b"wma_set_sta_keep_alive\0".as_ptr()) as *const u8), timeperiod, (1000 as i32));
        return;
    }
    (params).vdev_id = vdev_id;
    (params).method = method;
    (params).timeperiod = timeperiod;
    if !(intr).is_null() {
        if ((*(intr)).bss_max_idle_period) != 0 {
            if (((((*(intr)).bss_max_idle_period) as u32)) < (timeperiod)) {
                (params).timeperiod = (((*(intr)).bss_max_idle_period) as u32);
            }
            if ((method) == ((((1 as i32)) as u32))) {
                (params).method = (((5 as i32)) as u32);
            }
        }
        wlan_mlme_set_keepalive_period((*(intr)).vdev, (((params).timeperiod) as u16));
    }
    if !(hostv4addr).is_null() {
        qdf_mem_copy((((((&raw mut (params).hostv4addr)) as *mut u8)) as *mut core::ffi::c_void), ((hostv4addr) as *const core::ffi::c_void), (((4 as i32)) as u32));
    }
    if !(destv4addr).is_null() {
        qdf_mem_copy((((((&raw mut (params).destv4addr)) as *mut u8)) as *mut core::ffi::c_void), ((destv4addr) as *const core::ffi::c_void), (((4 as i32)) as u32));
    }
    if !(destmac).is_null() {
        qdf_mem_copy((((((&raw mut (params).destmac)) as *mut u8)) as *mut core::ffi::c_void), ((destmac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    wmi_unified_set_sta_keep_alive_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (params))) as *mut sta_keep_alive_params));
}

// source line 922
#[inline(always)]
unsafe extern "C" fn wma_parse_mpdudensity(mut mpdudensity: u8) -> u8 {
    if ((((mpdudensity) as u64)) < ((8u64))) {
        return (*((((&raw const (wma_mpdu_spacing))) as *const u8)).wrapping_offset((mpdudensity) as isize));
    } else {
        return (0 as u8);
    }
    0 as u8
}

// source line 940
unsafe extern "C" fn wma_mask_tx_ht_rate(mut wma: *mut t_wma_handle, mut mcs_set: *mut u8) {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut mcs_limit: u16 = 0 as u16;
    let mut rate_pos: *mut u8 = mcs_set;
    let mut mac: *mut mac_context = (*(wma)).mac_context;
    mcs_limit = ((*((*(mac)).mlme_cfg)).rates).max_htmcs_txdata;
    if (((((mcs_limit) as i32)) & ((65280 as i32)))) != 0 {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"set mcs_limit %x\0".as_ptr()) as *const u8), ((mcs_limit) as i32));
        { let __old = mcs_limit; let __nv = (__old & ((((255 as i32)) as u16))); mcs_limit = __nv; __nv };
        {
            { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
            '__kf_loop_1: while ((i) < ((((128 as i32)) as u32))) {
                if ((j) < ((({ let __a: i32 = ((mcs_limit) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32))) {
                    (*(rate_pos).wrapping_offset((j) as isize)) = (((255 as i32)) as u8);
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                    { let __old = i; let __nv = __old.wrapping_add((((8 as i32)) as u32)); i = __nv; __nv };
                } else {
                    if ((j) < ((((({ let __a: i32 = ((mcs_limit) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32)))) as u32))) {
                        if ((i) <= (((mcs_limit) as u32))) {
                            { let __lp = (((rate_pos).wrapping_offset(({ let __a: u32 = i; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (({ let __a: u32 = i; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32))) as u8))); *__lp = __nv; __nv };
                        } else {
                            { let __lp = (((rate_pos).wrapping_offset(({ let __a: u32 = i; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << (({ let __a: u32 = i; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32))))) as u8))); *__lp = __nv; __nv };
                        }
                        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                        if ((i) >= (((((j).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((((8 as i32)) as u32))))) {
                            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                        }
                    } else {
                        (*(rate_pos).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (0 as u8);
                        { let __old = i; let __nv = __old.wrapping_add((((8 as i32)) as u32)); i = __nv; __nv };
                    }
                }
            }
        }
    }
}

// source line 990
unsafe extern "C" fn wma_fw_to_host_phymode_11ax(mut phymode: u32) -> u32 {
    match ((phymode) as i128) {
        16 => '__kf_sw_1: {
            return (((21 as i32)) as u32);
        },
        17 => '__kf_sw_1: {
            return (((23 as i32)) as u32);
        },
        18 => '__kf_sw_1: {
            return (((27 as i32)) as u32);
        },
        19 => '__kf_sw_1: {
            return (((30 as i32)) as u32);
        },
        20 => '__kf_sw_1: {
            return (((29 as i32)) as u32);
        },
        21 => '__kf_sw_1: {
            return (((22 as i32)) as u32);
        },
        22 => '__kf_sw_1: {
            return (((26 as i32)) as u32);
        },
        23 => '__kf_sw_1: {
            return (((28 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    return (0 as u32);
}

// source line 1031
unsafe extern "C" fn wma_fw_to_host_phymode_11be(mut phymode: u32) -> u32 {
    match ((phymode) as i128) {
        24 => '__kf_sw_1: {
            return (((31 as i32)) as u32);
        },
        25 => '__kf_sw_1: {
            return (((33 as i32)) as u32);
        },
        26 => '__kf_sw_1: {
            return (((37 as i32)) as u32);
        },
        28 => '__kf_sw_1: {
            return (((39 as i32)) as u32);
        },
        30 => '__kf_sw_1: {
            return (((40 as i32)) as u32);
        },
        31 => '__kf_sw_1: {
            return (((32 as i32)) as u32);
        },
        32 => '__kf_sw_1: {
            return (((36 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    return (0 as u32);
}

// source line 1054
#[inline(always)]
unsafe extern "C" fn wma_is_phymode_eht(mut phymode: u32) -> bool {
    return ({ let mut mode: u32 = phymode;
((((((((((((((((((((((mode) == ((((31 as i32)) as u32)))) || (((mode) == ((((32 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((37 as i32)) as u32)))))) || (((mode) == ((((38 as i32)) as u32)))))) || (((mode) == ((((39 as i32)) as u32)))))) || (((mode) == ((((40 as i32)) as u32)))))) as i32) }) != 0;
}

// source line 1081
unsafe extern "C" fn wma_fw_to_host_phymode_160(mut phymode: u32) -> u32 {
    match ((phymode) as i128) {
        14 => '__kf_sw_1: {
            return (((20 as i32)) as u32);
        },
        15 => '__kf_sw_1: {
            return (((19 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_fw_to_host_phymode(mut phymode: u32) -> u32 {
    let mut host_phymode: u32 = 0 as u32;
    match ((phymode) as i128) {
        0 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((17 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((18 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            host_phymode = wma_fw_to_host_phymode_160(phymode);
            if ((host_phymode) != ((0 as u32))) {
                return host_phymode;
            }
            host_phymode = wma_fw_to_host_phymode_11ax(phymode);
            if ((host_phymode) != ((0 as u32))) {
                return host_phymode;
            }
            return wma_fw_to_host_phymode_11be(phymode);
        },
    }
    0 as u32
}

// source line 1144
unsafe extern "C" fn wma_populate_peer_puncture(mut peer: *mut peer_assoc_params, mut des_chan: *mut wlan_channel) {
    (*(peer)).puncture_bitmap = (*(des_chan)).puncture_bitmap;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Peer EHT puncture bitmap %d\0".as_ptr()) as *const u8), (((*(peer)).puncture_bitmap) as i32));
}

// source line 1151
unsafe extern "C" fn wma_populate_peer_mlo_cap(mut peer: *mut peer_assoc_params, mut params: *mut tAddStaParams) {
    let mut ml_links: *mut peer_assoc_ml_partner_links = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_assoc_ml_partner_links);
    let mut mlo_params: *mut peer_assoc_mlo_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_assoc_mlo_params);
    let mut ml_info: *mut peer_ml_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_ml_info);
    let mut i: u8 = 0 as u8;
    ml_info = (((&raw mut (*(params)).ml_info)) as *mut peer_ml_info);
    mlo_params = (((&raw mut (*(peer)).mlo_params)) as *mut peer_assoc_mlo_params);
    ml_links = (((&raw mut (*(peer)).ml_links)) as *mut peer_assoc_ml_partner_links);
    (*(mlo_params)).vdev_id = (*(ml_info)).vdev_id;
    qdf_mem_copy((((((&raw mut (*(mlo_params)).chan)) as *mut wlan_channel)) as *mut core::ffi::c_void), (((((&raw mut (*(ml_info)).channel_info)) as *mut wlan_channel)) as *const core::ffi::c_void), (((40u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(mlo_params)).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(ml_info)).link_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(mlo_params)).mac_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(ml_info)).self_mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (*(mlo_params)).rec_max_simultaneous_links = (*(ml_info)).rec_max_simultaneous_links;
    (*(ml_links)).num_links = (*(ml_info)).num_links;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(ml_links)).num_links) as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(ml_links)).partner_info)) as *mut ml_partner_info)).wrapping_offset((i) as isize))).vdev_id = ((((*((((&raw mut (*(ml_info)).partner_info)) as *mut ml_partner_link_info)).wrapping_offset((i) as isize))).vdev_id) as u32);
            ((*((((&raw mut (*(ml_links)).partner_info)) as *mut ml_partner_info)).wrapping_offset((i) as isize))).link_id = ((((*((((&raw mut (*(ml_info)).partner_info)) as *mut ml_partner_link_info)).wrapping_offset((i) as isize))).link_id) as u32);
            qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(ml_links)).partner_info)) as *mut ml_partner_info)).wrapping_offset((i) as isize))).chan)) as *mut wlan_channel)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(ml_info)).partner_info)) as *mut ml_partner_link_info)).wrapping_offset((i) as isize))).channel_info)) as *mut wlan_channel)) as *const core::ffi::c_void), (((40u64)) as u32));
            qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(ml_links)).partner_info)) as *mut ml_partner_info)).wrapping_offset((i) as isize))).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(ml_info)).partner_info)) as *mut ml_partner_link_info)).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(ml_links)).partner_info)) as *mut ml_partner_info)).wrapping_offset((i) as isize))).mac_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(ml_info)).partner_info)) as *mut ml_partner_link_info)).wrapping_offset((i) as isize))).self_mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        }
    }
}

// source line 1208
#[inline(always)]
unsafe extern "C" fn wma_convert_trans_timeout_us(mut timeout: u16) -> u32 {
    let mut us: u32 = (0 as u32);
    if ((((((timeout) as i32)) > ((0 as i32)))) && (((((timeout) as i32)) < ((11 as i32))))) {
        us = (((((1 as i32)) << ((((((timeout) as i32)).wrapping_add((6 as i32)))) as u32))) as u32);
    }
    return us;
}

// source line 1233
unsafe extern "C" fn wma_convert_emlsr_pad_delay(mut emlsr_pad_delay: u8) -> u16 {
    let mut us: u16 = (0 as u16);
    let mut delay_us: [u16; 5] = { let mut __init: [u16; 5] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((32 as u32)) as u16);
__init[2] = (((64 as u32)) as u16);
__init[3] = (((128 as u32)) as u16);
__init[4] = (((256 as u32)) as u16);
__init };
    if ((((emlsr_pad_delay) as i32)) >= ((5 as i32))) {
        return us;
    }
    return (*((((&raw mut (delay_us))) as *mut u16)).wrapping_offset((emlsr_pad_delay) as isize));
}

// source line 1264
unsafe extern "C" fn wma_convert_emlsr_tran_delay(mut emlsr_trans_delay: u8) -> u16 {
    let mut us: u16 = (0 as u16);
    let mut delay_us: [u16; 6] = { let mut __init: [u16; 6] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((16 as u32)) as u16);
__init[2] = (((32 as u32)) as u16);
__init[3] = (((64 as u32)) as u16);
__init[4] = (((128 as u32)) as u16);
__init[5] = (((256 as u32)) as u16);
__init };
    if ((((emlsr_trans_delay) as i32)) >= ((6 as i32))) {
        return us;
    }
    return (*((((&raw mut (delay_us))) as *mut u16)).wrapping_offset((emlsr_trans_delay) as isize));
}

// source line 1292
unsafe extern "C" fn wma_populate_peer_mlo_common_info_sap(mut wma: *mut t_wma_handle, mut peer: *mut peer_assoc_params, mut params: *mut tAddStaParams) {
    let mut mlo_params: *mut peer_assoc_mlo_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_assoc_mlo_params);
    let mut eml_info: *mut wlan_mlo_eml_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_eml_cap);
    let mut emlsr: bool = ((0 as i32)) != 0;
    let mut obj_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut mld_dev: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut assoc_peer: bool = ((0 as i32)) != 0;
    let mut mld_info: *mut wlan_mlo_mld_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_mld_cap);
    mlo_params = (((&raw mut (*(peer)).mlo_params)) as *mut peer_assoc_mlo_params);
    if (!(!(mlo_params).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo parameter is null\0".as_ptr()) as *const u8), ((b"wma_populate_peer_mlo_common_info_sap\0".as_ptr()) as *const u8));
        return;
    }
    obj_peer = wlan_objmgr_get_peer_by_mac((*(wma)).psoc, (((&raw mut (*(peer)).peer_mac)) as *mut u8), (((8 as i32)) as u32));
    if (!(!(obj_peer).is_null())) {
        return;
    }
    assoc_peer = wlan_peer_mlme_is_assoc_peer(obj_peer);
    wlan_objmgr_peer_release_ref(obj_peer, (((8 as i32)) as u32));
    if assoc_peer {
        eml_info = (((&raw mut (*(params)).eml_info)) as *mut wlan_mlo_eml_cap);
        mld_info = (((&raw mut (*(params)).mld_info)) as *mut wlan_mlo_mld_cap);
    } else {
        ml_peer = wlan_mlo_get_mlpeer_by_peer_mladdr((((((&raw mut ((*(peer)).mlo_params).mld_mac)) as *mut [u8; 6])) as *mut qdf_mac_addr), (((&raw mut (mld_dev))) as *mut *mut wlan_mlo_dev_context));
        if (((!(!(mld_dev).is_null()))) || ((!(!(ml_peer).is_null())))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD context  or ML peer is NULL\0".as_ptr()) as *const u8), ((b"wma_populate_peer_mlo_common_info_sap\0".as_ptr()) as *const u8));
            return;
        }
        eml_info = (((&raw mut (*(ml_peer)).mlpeer_emlcap)) as *mut wlan_mlo_eml_cap);
        mld_info = (((&raw mut (*(ml_peer)).mlpeer_mldcap)) as *mut wlan_mlo_mld_cap);
    }
    (*(mlo_params)).max_num_simultaneous_links = ((((((wlan_mlo_mld_cap::__bf_get_max_simult_link(((mld_info) as *const wlan_mlo_mld_cap))) as i32)).wrapping_add((1 as i32)))) as u16);
    wlan_mlme_get_sap_emlsr_mode_enabled((*(wma)).psoc, (((&raw mut (emlsr))) as *mut bool));
    if (!(emlsr)) {
        return;
    }
    peer_assoc_mlo_params::__bf_set_emlsr_support(((mlo_params) as *mut peer_assoc_mlo_params), ((wlan_mlo_eml_cap::__bf_get_emlsr_supp(((eml_info) as *const wlan_mlo_eml_cap))) as u32));
    (*(mlo_params)).emlsr_pad_delay_us = wma_convert_emlsr_pad_delay(((wlan_mlo_eml_cap::__bf_get_emlsr_pad_delay(((eml_info) as *const wlan_mlo_eml_cap))) as u8));
    (*(mlo_params)).emlsr_trans_delay_us = wma_convert_emlsr_tran_delay(((wlan_mlo_eml_cap::__bf_get_emlsr_trans_delay(((eml_info) as *const wlan_mlo_eml_cap))) as u8));
    (*(mlo_params)).trans_timeout_us = wma_convert_trans_timeout_us(wlan_mlo_eml_cap::__bf_get_trans_timeout(((eml_info) as *const wlan_mlo_eml_cap)));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"is assoc %d emlsr supp %d pad delay %d trans delay %d tran timeout %d link num %d\0".as_ptr()) as *const u8), ((assoc_peer) as i32), ((peer_assoc_mlo_params::__bf_get_emlsr_support(((mlo_params) as *const peer_assoc_mlo_params))) as i32), (((*(mlo_params)).emlsr_pad_delay_us) as i32), (((*(mlo_params)).emlsr_trans_delay_us) as i32), (*(mlo_params)).trans_timeout_us, (((*(mlo_params)).max_num_simultaneous_links) as i32));
}

// source line 1375
unsafe extern "C" fn wma_populate_peer_mlo_common_info_sta(mut wma: *mut t_wma_handle, mut vdev: *mut wlan_objmgr_vdev, mut params: *mut tAddStaParams, mut req: *mut peer_assoc_params) {
    let mut pdev_id: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = (*(wma)).psoc;
    let mut link_id_bitmap: u16 = 0 as u16;
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev);
    peer = wlan_objmgr_get_peer(psoc, pdev_id, (((((&raw mut (*(req)).peer_mac)) as *mut u8)) as *const u8), (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer not valid\0".as_ptr()) as *const u8), ((b"wma_populate_peer_mlo_common_info_sta\0".as_ptr()) as *const u8));
        return;
    }
    if (((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != 0) && ((((((policy_mgr_ml_link_vdev_need_to_be_disabled(psoc, vdev, ((1 as i32)) != 0)) as i32)) != 0) || ((((policy_mgr_is_emlsr_sta_concurrency_present(psoc)) as i32)) != 0)))) {
        peer_assoc_mlo_params::__bf_set_mlo_force_link_inactive((((&raw mut (*(req)).mlo_params)) as *mut peer_assoc_mlo_params), (((1 as i32)) as u32));
        link_id_bitmap = (((((1 as i32)) << (((((*(params)).link_id) as i32)) as u32))) as u16);
        ml_nlink_set_curr_force_inactive_state(psoc, vdev, link_id_bitmap, (((2 as i32)) as u32));
        ml_nlink_init_concurrency_link_request(psoc, vdev);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"assoc_link %d%pM, force inactive %d link id %d\0".as_ptr()) as *const u8), ((peer_assoc_mlo_params::__bf_get_mlo_assoc_link((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params))) as i32), (((&raw mut (*(peer)).mldaddr)) as *mut u8), ((peer_assoc_mlo_params::__bf_get_mlo_force_link_inactive((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params))) as i32), (((*(params)).link_id) as i32));
    peer_assoc_mlo_params::__bf_set_emlsr_support((((&raw mut (*(req)).mlo_params)) as *mut peer_assoc_mlo_params), (((*(params)).emlsr_support) as u32));
    if (peer_assoc_mlo_params::__bf_get_emlsr_support((((&raw mut (*(req)).mlo_params)) as *const peer_assoc_mlo_params))) != 0 {
        ((*(req)).mlo_params).trans_timeout_us = wma_convert_trans_timeout_us((*(params)).emlsr_trans_timeout);
    }
    peer_assoc_mlo_params::__bf_set_msd_cap_support((((&raw mut (*(req)).mlo_params)) as *mut peer_assoc_mlo_params), (((*(params)).msd_caps_present) as u32));
    ((*(req)).mlo_params).medium_sync_duration = med_sync_delay::__bf_get_med_sync_duration((((&raw mut (*(params)).msd_caps)) as *const med_sync_delay));
    ((*(req)).mlo_params).medium_sync_ofdm_ed_thresh = med_sync_delay::__bf_get_med_sync_ofdm_ed_thresh((((&raw mut (*(params)).msd_caps)) as *const med_sync_delay));
    ((*(req)).mlo_params).medium_sync_max_txop_num = med_sync_delay::__bf_get_med_sync_max_txop_num((((&raw mut (*(params)).msd_caps)) as *const med_sync_delay));
    peer_assoc_mlo_params::__bf_set_link_switch_in_progress((((&raw mut (*(req)).mlo_params)) as *mut peer_assoc_mlo_params), ((wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev)) as u32));
    ((*(req)).mlo_params).max_num_simultaneous_links = ((((((wlan_mlme_get_sta_mlo_simultaneous_links(psoc)) as i32)).wrapping_add((1 as i32)))) as u16);
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
}

// source line 1448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_objmgr_set_peer_mlme_nss(mut wma: *mut t_wma_handle, mut mac_addr: *mut u8, mut nss: u8) {
    let mut pdev_id: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (*(wma)).psoc;
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev);
    peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
        return;
    }
    (*(peer_priv)).nss = nss;
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
}

// source line 1473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_objmgr_get_peer_mlme_nss(mut wma: *mut t_wma_handle, mut mac_addr: *mut u8) -> u8 {
    let mut pdev_id: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (*(wma)).psoc;
    let mut nss: u8 = 0 as u8;
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev);
    peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return (0 as u8);
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
        return (0 as u8);
    }
    nss = (*(peer_priv)).nss;
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
    return nss;
}

// source line 1499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_objmgr_set_peer_mlme_phymode(mut wma: *mut t_wma_handle, mut mac_addr: *mut u8, mut phymode: u32) {
    let mut pdev_id: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = (*(wma)).psoc;
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev);
    peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return;
    }
    wlan_peer_obj_lock(peer);
    wlan_peer_set_phymode(peer, phymode);
    wlan_peer_obj_unlock(peer);
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
}

// source line 1526
unsafe extern "C" fn wma_objmgr_set_peer_mlme_type(mut wma: *mut t_wma_handle, mut mac_addr: *mut u8, mut peer_type: u32) {
    let mut pdev_id: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = (*(wma)).psoc;
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev);
    peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return;
    }
    wlan_peer_obj_lock(peer);
    wlan_peer_set_peer_type(peer, peer_type);
    wlan_peer_obj_unlock(peer);
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
}

// source line 1557
unsafe extern "C" fn wma_set_mlo_capability(mut wma: *mut t_wma_handle, mut vdev: *mut wlan_objmgr_vdev, mut params: *mut tAddStaParams, mut req: *mut peer_assoc_params) {
    let mut pdev_id: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = (*(wma)).psoc;
    let mut link_id: u8 = 0 as u8;
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev);
    peer = wlan_objmgr_get_peer(psoc, pdev_id, (((((&raw mut (*(req)).peer_mac)) as *mut u8)) as *const u8), (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer not valid\0".as_ptr()) as *const u8), ((b"wma_set_mlo_capability\0".as_ptr()) as *const u8));
        return;
    }
    if qdf_is_macaddr_zero((((((((&raw mut (*(peer)).mldaddr)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Peer MLO context is NULL\0".as_ptr()) as *const u8));
        peer_assoc_mlo_params::__bf_set_mlo_enabled((((&raw mut (*(req)).mlo_params)) as *mut peer_assoc_mlo_params), (0 as u32));
        peer_assoc_mlo_params::__bf_set_emlsr_support((((&raw mut (*(req)).mlo_params)) as *mut peer_assoc_mlo_params), (0 as u32));
        wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
        return;
    }
    peer_assoc_mlo_params::__bf_set_mlo_enabled((((&raw mut (*(req)).mlo_params)) as *mut peer_assoc_mlo_params), (((1 as i32)) as u32));
    peer_assoc_mlo_params::__bf_set_mlo_assoc_link((((&raw mut (*(req)).mlo_params)) as *mut peer_assoc_mlo_params), ((wlan_peer_mlme_is_assoc_peer(peer)) as u32));
    qdf_mem_copy((((((&raw mut ((*(req)).mlo_params).mld_mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer)).mldaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
    if wma_is_vdev_in_ap_mode(wma, (*(params)).smesessionId) {
        link_id = wlan_vdev_get_link_id(vdev);
        ((*(req)).mlo_params).ieee_link_id = ((link_id) as u32);
        wma_populate_peer_mlo_common_info_sap(wma, req, params);
    } else {
        ((*(req)).mlo_params).ieee_link_id = (((*(params)).link_id) as u32);
        wma_populate_peer_mlo_common_info_sta(wma, vdev, params, req);
    }
}

// source line 1603
unsafe extern "C" fn wma_set_mlo_assoc_vdev(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut peer_assoc_params) {
    if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))))) {
        (*(req)).is_assoc_vdev = ((1 as i32)) != 0;
    }
}

// source line 1635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_peer_assoc(mut wma: *mut t_wma_handle, mut nw_type: u32, mut params: *mut tAddStaParams) -> u32 {
    let mut cmd: *mut peer_assoc_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_assoc_params);
    let mut ret: i32 = 0 as i32;
    let mut max_rates: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rate_pos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer_legacy_rates: wmi_rate_set = core::mem::zeroed::<wmi_rate_set>();
    let mut peer_ht_rates: wmi_rate_set = core::mem::zeroed::<wmi_rate_set>();
    let mut num_peer_11b_rates: u32 = (0 as u32);
    let mut num_peer_11a_rates: u32 = (0 as u32);
    let mut phymode: u32 = 0 as u32;
    let mut vdev_phymode: u32 = 0 as u32;
    let mut peer_nss: u32 = (((1 as i32)) as u32);
    let mut intr: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut is_he: bool = false;
    let mut is_eht: bool = false;
    let mut status: u32 = 0 as u32;
    let mut mac: *mut mac_context = (*(wma)).mac_context;
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut keymgmt: i32 = 0 as i32;
    let mut uccipher: i32 = 0 as i32;
    let mut authmode: i32 = 0 as i32;
    cmd = ((__qdf_mem_malloc((960u64), ((b"wma_send_peer_assoc\0".as_ptr()) as *const u8), (((1655 as i32)) as u32))) as *mut peer_assoc_params);
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate peer_assoc_params param\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    intr = (((((*(wma)).interfaces).wrapping_offset(((*(params)).smesessionId) as isize))) as *mut wma_txrx_node);
    wma_mask_tx_ht_rate(wma, (((&raw mut ((*(params)).supportedRates).supportedMCSSet)) as *mut u8));
    qdf_mem_zero((((((&raw mut (peer_legacy_rates))) as *mut wmi_rate_set)) as *mut core::ffi::c_void), (((136u64)) as u32));
    qdf_mem_zero((((((&raw mut (peer_ht_rates))) as *mut wmi_rate_set)) as *mut core::ffi::c_void), (((136u64)) as u32));
    qdf_mem_zero(((cmd) as *mut core::ffi::c_void), (((960u64)) as u32));
    is_he = wma_is_peer_he_capable(params);
    is_eht = wma_is_peer_eht_capable(params);
    if (((((*(params)).ch_width) > ((((1 as i32)) as u32)))) && (((((nw_type) == ((((2 as i32)) as u32)))) || (((nw_type) == ((((1 as i32)) as u32))))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ch_width %d sent in 11G, configure to 40MHz\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc\0".as_ptr()) as *const u8), (*(params)).ch_width);
        (*(params)).ch_width = (((1 as i32)) as u32);
    }
    phymode = wma_peer_phymode(nw_type, (*(params)).staType, (*(params)).htCapable, (((*(params)).ch_width) as u8), (*(params)).vhtCapable, is_he, is_eht);
    des_chan = wlan_vdev_mlme_get_des_chan((*(intr)).vdev);
    vdev_phymode = (*(des_chan)).ch_phymode;
    if (((((*(intr)).r#type) == ((((1 as i32)) as u32)))) && (((phymode) > (vdev_phymode)))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Peer phymode %d is not allowed. Set it equal to sap/go phymode %d\0".as_ptr()) as *const u8), phymode, vdev_phymode);
        phymode = vdev_phymode;
    }
    if (((!(((*((*(mac)).mlme_cfg)).rates).disable_abg_rate_txdata))) && ((!(wlan_reg_is_6ghz_chan_freq((*(des_chan)).ch_freq))))) {
        rate_pos = (((((&raw mut (peer_legacy_rates).rates)) as *mut u32)) as *mut u8);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut ((*(params)).supportedRates).llbRates)) as *mut u16)).wrapping_offset((i) as isize))) != 0)) {
                    continue '__kf_loop_1;
                }
                (*(rate_pos).wrapping_offset(({ let __lp = ((&raw mut (peer_legacy_rates).num_rates)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (((*((((&raw mut ((*(params)).supportedRates).llbRates)) as *mut u16)).wrapping_offset((i) as isize))) as u8);
                { let __old = num_peer_11b_rates; let __nv = (__old).wrapping_add(1); num_peer_11b_rates = __nv; __old };
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                if (!(((*((((&raw mut ((*(params)).supportedRates).llaRates)) as *mut u16)).wrapping_offset((i) as isize))) != 0)) {
                    continue '__kf_loop_2;
                }
                (*(rate_pos).wrapping_offset(({ let __lp = ((&raw mut (peer_legacy_rates).num_rates)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (((*((((&raw mut ((*(params)).supportedRates).llaRates)) as *mut u16)).wrapping_offset((i) as isize))) as u8);
                { let __old = num_peer_11a_rates; let __nv = (__old).wrapping_add(1); num_peer_11a_rates = __nv; __old };
            }
        }
    }
    if ((((((phymode) == ((((1 as i32)) as u32)))) && (((num_peer_11a_rates) == ((0 as u32)))))) || (((((phymode) == ((((2 as i32)) as u32)))) && (((num_peer_11b_rates) == ((0 as u32))))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid phy rates. phymode 0x%x, 11b_rates %d, 11a_rates %d\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc\0".as_ptr()) as *const u8), phymode, num_peer_11b_rates, num_peer_11a_rates);
        __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    max_rates = (((33 as u64)) as i32);
    rate_pos = (((((&raw mut (peer_ht_rates).rates)) as *mut u32)) as *mut u8);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((128 as i32)))) { break '__kf_loop_3; }
            if ((((((*((((&raw mut ((*(params)).supportedRates).supportedMCSSet)) as *mut u8)).wrapping_offset(({ let __a: i32 = i; let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as i32)) & ((((1 as i32)) << (({ let __a: i32 = i; let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u32))))) != 0 {
                (*(rate_pos).wrapping_offset(({ let __lp = ((&raw mut (peer_ht_rates).num_rates)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((i) as u8);
                if ((i) >= ((8 as i32))) {
                    peer_nss = (((2 as i32)) as u32);
                }
            }
            if (((peer_ht_rates).num_rates) == (((max_rates) as u32))) {
                break '__kf_loop_3;
            }
        }
    }
    if ((((((*(params)).htCapable) as i32)) != 0) && ((!(((peer_ht_rates).num_rates) != 0)))) {
        let mut temp_ni_rates: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init[6] = (((6 as i32)) as u8);
__init[7] = (((7 as i32)) as u8);
__init };
        qdf_trace_msg((((54 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Peer is marked as HT capable but supported mcs rate is 0\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc\0".as_ptr()) as *const u8));
        (peer_ht_rates).num_rates = (((8u64)) as u32);
        qdf_mem_copy((((((((&raw mut (peer_ht_rates).rates)) as *mut u32)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (temp_ni_rates))) as *mut u8)) as *const core::ffi::c_void), (peer_ht_rates).num_rates);
    }
    if (((((((wma_is_vdev_in_ap_mode(wma, (*(params)).smesessionId)) as i32)) != 0) || ((((4 as i32)) == ((((*(params)).staType) as i32)))))) || (((0 as i32)) != 0)) {
        qdf_mem_copy((((((&raw mut (*(cmd)).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).staMac)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    } else {
        qdf_mem_copy((((((&raw mut (*(cmd)).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    wma_objmgr_set_peer_mlme_phymode(wma, (((&raw mut (*(cmd)).peer_mac)) as *mut u8), phymode);
    (*(cmd)).vdev_id = (((*(params)).smesessionId) as u32);
    (*(cmd)).peer_new_assoc = (((1 as i32)) as u32);
    (*(cmd)).peer_associd = (((*(params)).assocId) as u32);
    peer_assoc_params::__bf_set_is_wme_set(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
    if ((*(params)).wmmEnabled) != 0 {
        peer_assoc_params::__bf_set_qos_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
    }
    if ((*(params)).uAPSD) != 0 {
        peer_assoc_params::__bf_set_apsd_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Set WMI_PEER_APSD: uapsd Mask %d\0".as_ptr()) as *const u8), (((*(params)).uAPSD) as i32));
    }
    if ((*(params)).htCapable) != 0 {
        peer_assoc_params::__bf_set_ht_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
        peer_assoc_params::__bf_set_qos_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
        { let __lp = ((&raw mut (*(cmd)).peer_rate_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((*(params)).vhtCapable) != 0 {
        peer_assoc_params::__bf_set_ht_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
        peer_assoc_params::__bf_set_qos_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
        peer_assoc_params::__bf_set_vht_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
        { let __lp = ((&raw mut (*(cmd)).peer_rate_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((*(params)).ch_width) != 0 {
        { let __lp = ((&raw mut (*(cmd)).peer_rate_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
        if ((*(params)).fShortGI40Mhz) != 0 {
            { let __lp = ((&raw mut (*(cmd)).peer_rate_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
        }
    } else {
        if ((*(params)).fShortGI20Mhz) != 0 {
            { let __lp = ((&raw mut (*(cmd)).peer_rate_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
        }
    }
    let __kf_sw_s_4: usize = match (((*(params)).ch_width) as i128) {
        7 => 0,
        4 => 1,
        3 => 2,
        2 => 3,
        1 => 4,
        _ => 5,
    };
    '__kf_sw_4: {
        if __kf_sw_s_4 <= 0 {
            wma_set_peer_assoc_params_bw_320(cmd, (*(params)).ch_width);
        }
        if __kf_sw_s_4 <= 2 {
            peer_assoc_params::__bf_set_bw_160(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
        }
        if __kf_sw_s_4 <= 3 {
            peer_assoc_params::__bf_set_bw_80(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
        }
        if __kf_sw_s_4 <= 4 {
            peer_assoc_params::__bf_set_bw_40(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
        }
        if __kf_sw_s_4 <= 5 {
            break '__kf_sw_4;
        }
    }
    (*(cmd)).peer_vht_caps = (*(params)).vht_caps;
    if ((*(params)).p2pCapableSta) != 0 {
        peer_assoc_params::__bf_set_p2p_capable_sta(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
        wma_objmgr_set_peer_mlme_type(wma, (((&raw mut (*(params)).staMac)) as *mut u8), (((5 as i32)) as u32));
    }
    if ((*(params)).rmfEnabled) != 0 {
        peer_assoc_params::__bf_set_is_pmf_enabled(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
    }
    if ((*(params)).stbc_capable) != 0 {
        peer_assoc_params::__bf_set_stbc_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
    }
    if ((((((*(params)).htLdpcCapable) as i32)) != 0) || (((((*(params)).vhtLdpcCapable) as i32)) != 0)) {
        peer_assoc_params::__bf_set_ldpc_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
    }
    match (((*(params)).mimoPS) as i128) {
        0 => '__kf_sw_5: {
            peer_assoc_params::__bf_set_static_mimops_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
            break '__kf_sw_5;
        },
        1 => '__kf_sw_5: {
            peer_assoc_params::__bf_set_dynamic_mimops_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
            break '__kf_sw_5;
        },
        3 => '__kf_sw_5: {
            peer_assoc_params::__bf_set_spatial_mux_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
            break '__kf_sw_5;
        },
        _ => '__kf_sw_5: {
            break '__kf_sw_5;
        },
    }
    wma_set_twt_peer_caps(params, cmd);
    if (((4 as i32)) == ((((*(params)).staType) as i32))) {
        peer_assoc_params::__bf_set_auth_flag(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
    }
    if ((((((*(params)).wpa_rsn) as i32)) != 0) || ((((*(params)).encryptType) == ((((5 as i32)) as u32))))) {
        if (!((*(params)).no_ptk_4_way)) {
            peer_assoc_params::__bf_set_need_ptk_4_way(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
            wlan_acquire_peer_key_wakelock((*(intr)).vdev, (((&raw mut (*(cmd)).peer_mac)) as *mut u8));
        }
    }
    if ((((((*(params)).wpa_rsn) as i32)) >> (((1 as i32)) as u32))) != 0 {
        peer_assoc_params::__bf_set_need_gtk_2_way(((cmd) as *mut peer_assoc_params), (((1 as i32)) as u32));
    }
    if (((*(params)).encryptType) == ((((5 as i32)) as u32))) {
        ret = ((wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), (((*(params)).smesessionId) as u32), (((47 as i32)) as u32), (0 as u32))) as i32);
        if (ret) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set wmi_vdev_param_drop_unencry Param status:%d\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc\0".as_ptr()) as *const u8), ret);
            __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
            return ((ret) as u32);
        }
    }
    (*(cmd)).peer_caps = (((*(params)).capab_info) as u32);
    (*(cmd)).peer_listen_intval = (((*(params)).listenInterval) as u32);
    (*(cmd)).peer_ht_caps = (((*(params)).ht_caps) as u32);
    (*(cmd)).peer_max_mpdu = (((((((1 as i32)) << (((((13 as i32)).wrapping_add((((*(params)).maxAmpduSize) as i32)))) as u32))).wrapping_sub((1 as i32)))) as u32);
    (*(cmd)).peer_mpdu_density = ((wma_parse_mpdudensity((*(params)).maxAmpduDensity)) as u32);
    if ((((((*((((&raw mut ((*(params)).supportedRates).supportedMCSSet)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0) && (((((*((((&raw mut ((*(params)).supportedRates).supportedMCSSet)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) != 0)) {
        { let __lp = ((&raw mut (*(cmd)).peer_rate_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        if ((*((((&raw mut ((*(params)).supportedRates).supportedMCSSet)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) != 0 {
            { let __lp = ((&raw mut (*(cmd)).peer_rate_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        }
    }
    ((*(cmd)).peer_legacy_rates).num_rates = (peer_legacy_rates).num_rates;
    qdf_mem_copy((((((&raw mut ((*(cmd)).peer_legacy_rates).rates)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (peer_legacy_rates).rates)) as *mut u32)) as *const core::ffi::c_void), (peer_legacy_rates).num_rates);
    ((*(cmd)).peer_ht_rates).num_rates = (peer_ht_rates).num_rates;
    qdf_mem_copy((((((&raw mut ((*(cmd)).peer_ht_rates).rates)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (peer_ht_rates).rates)) as *mut u32)) as *const core::ffi::c_void), (peer_ht_rates).num_rates);
    (*(cmd)).peer_nss = peer_nss;
    if (((*(intr)).tx_streams) < ((((2 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(cmd)).peer_vht_caps)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((128 as i32)))) as u32))); *__lp = __nv; __nv };
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Num tx_streams: %d, Disabled txSTBC\0".as_ptr()) as *const u8), (*(intr)).tx_streams);
    }
    (*(cmd)).vht_capable = (*(params)).vhtCapable;
    if ((*(params)).vhtCapable) != 0 {
        (*(cmd)).rx_max_rate = ((((*(params)).supportedRates).vhtRxHighestDataRate) as u32);
        (*(cmd)).rx_mcs_set = ((((*(params)).supportedRates).vhtRxMCSMap) as u32);
        (*(cmd)).tx_max_rate = ((((*(params)).supportedRates).vhtTxHighestDataRate) as u32);
        (*(cmd)).tx_mcs_set = ((((*(params)).supportedRates).vhtTxMCSMap) as u32);
        if ((*(params)).vhtSupportedRxNss) != 0 {
            (*(cmd)).peer_nss = (((*(params)).vhtSupportedRxNss) as u32);
        } else {
            (*(cmd)).peer_nss = (((if (((((*(cmd)).tx_mcs_set) & ((((12 as i32)) as u32)))) == ((((12 as i32)) as u32))) { (1 as i32) } else { (2 as i32) })) as u32);
        }
        if ((*(params)).vht_mcs_10_11_supp) != 0 {
            {
                { let __lp = ((&raw mut (*(cmd)).tx_mcs_set)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((((((((((1 as i32)) as u32)) << (((*(cmd)).peer_nss) as u32))).wrapping_sub((((1 as i32)) as u32)))) << (((16 as i32)) as u32)))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(cmd)).tx_mcs_set)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((((1 as i32)) << (((*(cmd)).peer_nss) as u32))).wrapping_sub((1 as i32)))) as u32)) & ((((((((1 as i32)) as u32)) << (((*(cmd)).peer_nss) as u32))).wrapping_sub((((1 as i32)) as u32)))))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((&raw mut (*(cmd)).tx_mcs_set)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16777216 as u32))))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(cmd)).tx_mcs_set)) as *mut u32; let __old = *__lp; let __nv = (__old | ((16777216 as u32))); *__lp = __nv; __nv };
            }
        }
        if ((((((*(params)).vht_extended_nss_bw_cap) as i32)) != 0) && (((((((*(params)).vht_160mhz_nss) as i32)) != 0) || (((((*(params)).vht_80p80mhz_nss) as i32)) != 0)))) {
            { let __lp = ((&raw mut (*(cmd)).peer_bw_rxnss_override)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((-2147483648i128) as i32)) as u32))); *__lp = __nv; __nv };
            if ((*(params)).vht_160mhz_nss) != 0 {
                { let __lp = ((&raw mut (*(cmd)).peer_bw_rxnss_override)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(params)).vht_160mhz_nss) as i32)).wrapping_sub((1 as i32)))) as u32))); *__lp = __nv; __nv };
            }
            if ((*(params)).vht_80p80mhz_nss) != 0 {
                { let __lp = ((&raw mut (*(cmd)).peer_bw_rxnss_override)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(params)).vht_80p80mhz_nss) as i32)).wrapping_sub((1 as i32)))) << (((3 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"peer_bw_rxnss_override %0X\0".as_ptr()) as *const u8), (*(cmd)).peer_bw_rxnss_override);
        }
    }
    wma_set_mlo_capability(wma, (*(intr)).vdev, params, cmd);
    wma_set_mlo_assoc_vdev((*(intr)).vdev, cmd);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"rx_max_rate %d, rx_mcs %x, tx_max_rate %d, tx_mcs: %x num rates %d need 4 way %d\0".as_ptr()) as *const u8), (*(cmd)).rx_max_rate, (*(cmd)).rx_mcs_set, (*(cmd)).tx_max_rate, (*(cmd)).tx_mcs_set, (peer_ht_rates).num_rates, ((peer_assoc_params::__bf_get_need_ptk_4_way(((cmd) as *const peer_assoc_params))) as i32));
    if (((*(cmd)).peer_nss) > ((((2 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer Nss %d is more than supported\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc\0".as_ptr()) as *const u8), (*(cmd)).peer_nss);
        (*(cmd)).peer_nss = (((2 as i32)) as u32);
    }
    wma_populate_peer_he_cap(cmd, params, (*(mac)).pdev);
    wma_populate_peer_eht_cap(cmd, params, (*(mac)).pdev);
    wma_populate_peer_puncture(cmd, des_chan);
    wma_populate_peer_mlo_cap(cmd, params);
    if (!(wma_is_vdev_in_ap_mode(wma, (*(params)).smesessionId))) {
        (*(intr)).nss = (((*(cmd)).peer_nss) as u8);
    }
    wma_objmgr_set_peer_mlme_nss(wma, (((&raw mut (*(cmd)).peer_mac)) as *mut u8), (((*(cmd)).peer_nss) as u8));
    (*(cmd)).peer_phymode = wmi_host_to_fw_phymode(phymode);
    if (((!(wma_is_vdev_in_ap_mode(wma, (*(params)).smesessionId)))) || ((!((((*(params)).sec_info).key_mgmt) != 0)))) {
        keymgmt = wlan_crypto_get_param((*(intr)).vdev, (((7 as i32)) as u32));
    } else {
        keymgmt = ((((*(params)).sec_info).key_mgmt) as i32);
    }
    authmode = wlan_crypto_get_param((*(intr)).vdev, (0 as u32));
    uccipher = wlan_crypto_get_param((*(intr)).vdev, (((1 as i32)) as u32));
    (*(cmd)).akm = ((cm_crypto_authmode_to_wmi_authmode(authmode, keymgmt, uccipher)) as u16);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev:%d AKM: 0x%x auth_mode:0x%x uc_cipher:0x%x\0".as_ptr()) as *const u8), (((*(params)).smesessionId) as i32), (((*(cmd)).akm) as i32), authmode, uccipher);
    status = wmi_unified_peer_assoc_send((((*(wma)).wmi_handle) as *mut wmi_unified), cmd);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to send peer assoc command status = %d\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc\0".as_ptr()) as *const u8), status);
    }
    __qdf_mem_free(((cmd) as *mut core::ffi::c_void));
    return status;
}

// source line 2047
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_unified_vdev_set_gtx_cfg_send(mut wmi_handle: *mut wmi_unified, mut if_id: u32, mut gtx_info: *mut gtx_config_t) -> u32 {
    let mut params: wmi_gtx_config = core::mem::zeroed::<wmi_gtx_config>();
    (*((((&raw mut (params).gtx_rt_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(gtx_info)).gtxRTMask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (params).gtx_rt_mask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(gtx_info)).gtxRTMask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    (params).gtx_usrcfg = (*(gtx_info)).gtxUsrcfg;
    (params).gtx_threshold = (*(gtx_info)).gtxPERThreshold;
    (params).gtx_margin = (*(gtx_info)).gtxPERMargin;
    (params).gtx_tpcstep = (*(gtx_info)).gtxTPCstep;
    (params).gtx_tpcmin = (*(gtx_info)).gtxTPCMin;
    (params).gtx_bwmask = (*(gtx_info)).gtxBWMask;
    return wmi_unified_vdev_set_gtx_cfg_cmd(wmi_handle, if_id, (((&raw mut (params))) as *mut wmi_gtx_config));
}

// source line 2077
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_protection_mode(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut llbcoexist: u8) {
    let mut ret: u32 = 0 as u32;
    let mut prot_mode: u32 = (((if (((llbcoexist) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((26 as i32)) as u32), prot_mode);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send wmi protection mode cmd\0".as_ptr()) as *const u8), ((b"wma_update_protection_mode\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Updated protection mode %d to target\0".as_ptr()) as *const u8), prot_mode);
    }
}

// source line 2097
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_beacon_interval(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut beaconInterval: u16) {
    let mut ret: u32 = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((3 as i32)) as u32), ((beaconInterval) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update beacon interval\0".as_ptr()) as *const u8), ((b"wma_update_beacon_interval\0".as_ptr()) as *const u8));
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Updated beacon interval %d for vdev %d\0".as_ptr()) as *const u8), ((b"wma_update_beacon_interval\0".as_ptr()) as *const u8), ((beaconInterval) as i32), ((vdev_id) as i32));
    }
}

// source line 2124
unsafe extern "C" fn wma_update_bss_color(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut bcn_params: *mut tUpdateBeaconParams) {
    let mut ret: u32 = 0 as u32;
    let mut dword_he_ops: u32 = (0 as u32);
    {
        { let __old = dword_he_ops; let __nv = (__old & ((!((1056964608 as u32))))); dword_he_ops = __nv; __nv };
        { let __old = dword_he_ops; let __nv = (__old | ((((((*(bcn_params)).bss_color) & ((63 as u32)))) << (((24 as i32)) as u32)))); dword_he_ops = __nv; __nv };
    }
    {
        { let __old = dword_he_ops; let __nv = (__old & ((!((2147483648 as u32))))); dword_he_ops = __nv; __nv };
        { let __old = dword_he_ops; let __nv = (__old | ((((((((*(bcn_params)).bss_color_disabled) as u32)) & ((1 as u32)))) << (((31 as i32)) as u32)))); dword_he_ops = __nv; __nv };
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev: %d, update bss color, HE_OPS: 0x%x\0".as_ptr()) as *const u8), ((vdev_id) as i32), dword_he_ops);
    ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((32769 as i32)) as u32), dword_he_ops);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update HE operations\0".as_ptr()) as *const u8), ((b"wma_update_bss_color\0".as_ptr()) as *const u8));
    }
}

// source line 2155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_update_beacon_params(mut wma: *mut t_wma_handle, mut bcn_params: *mut tUpdateBeaconParams) {
    if (!(!(bcn_params).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bcn_params NULL\0".as_ptr()) as *const u8), ((b"wma_process_update_beacon_params\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(bcn_params)).vdev_id) as i32)) >= ((((*(wma)).max_bssid) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id %d\0".as_ptr()) as *const u8), ((b"wma_process_update_beacon_params\0".as_ptr()) as *const u8), (((*(bcn_params)).vdev_id) as i32));
        return;
    }
    if ((((((*(bcn_params)).paramChangeBitmap) as i32)) & ((1 as i32)))) != 0 {
        wma_update_beacon_interval(wma, (*(bcn_params)).vdev_id, (*(bcn_params)).beaconInterval);
    }
    if ((((((*(bcn_params)).paramChangeBitmap) as i32)) & ((16 as i32)))) != 0 {
        wma_update_protection_mode(wma, (*(bcn_params)).vdev_id, (*(bcn_params)).llbCoexist);
    }
    if ((((((*(bcn_params)).paramChangeBitmap) as i32)) & ((2048 as i32)))) != 0 {
        wma_update_bss_color(wma, (*(bcn_params)).vdev_id, bcn_params);
    }
}

// source line 2182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_rts_params(mut wma: *mut t_wma_handle, mut value: u32) {
    let mut vdev_id: u8 = 0 as u8;
    let mut ret: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    {
        vdev_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((((vdev_id) as i32)) < ((((*(wma)).max_bssid) as i32)))) { break '__kf_loop_1; }
            vdev = ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev;
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((1 as i32)) as u32), value);
            if (((0 as u32)) != (ret)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Update cfg param fail for vdevId %d\0".as_ptr()) as *const u8), ((b"wma_update_rts_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            }
        }
    }
}

// source line 2201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_frag_params(mut wma: *mut t_wma_handle, mut value: u32) {
    let mut vdev_id: u8 = 0 as u8;
    let mut ret: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    {
        vdev_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((((vdev_id) as i32)) < ((((*(wma)).max_bssid) as i32)))) { break '__kf_loop_1; }
            vdev = ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev;
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((2 as i32)) as u32), value);
            if (((0 as u32)) != (ret)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Update cfg params failed for vdevId %d\0".as_ptr()) as *const u8), ((b"wma_update_frag_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            }
        }
    }
}

// source line 2229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_update_edca_param_req(mut handle: *mut core::ffi::c_void, mut edca_params: *mut tEdcaParams) -> u32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut wmm_param: [wmi_host_wme_vparams; 4] = core::mem::zeroed::<[wmi_host_wme_vparams; 4]>();
    let mut edca_record: *mut sSirMacEdcaParamRecord = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacEdcaParamRecord);
    let mut ac: i32 = 0 as i32;
    let mut ol_tx_wmm_param: ol_tx_wmm_param_t = core::mem::zeroed::<ol_tx_wmm_param_t>();
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut debug_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    '__lbl_fail: {
        wma_handle = ((handle) as *mut t_wma_handle);
        soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_process_update_edca_param_req\0".as_ptr()) as *const u8));
        len = (0 as u32);
        vdev_id = (((*(edca_params)).vdev_id) as u8);
        if (!(wma_is_vdev_valid(((vdev_id) as u32)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id:%d is not active \0".as_ptr()) as *const u8), ((b"wma_process_update_edca_param_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_fail;
        }
        debug_str = ((__qdf_mem_malloc((((512 as i32)) as u64), ((b"wma_process_update_edca_param_req\0".as_ptr()) as *const u8), (((2249 as i32)) as u32))) as *mut u8);
        if (!(!(debug_str).is_null())) {
            break '__lbl_fail;
        }
        {
            ac = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ac; let __nv = (__old).wrapping_add(1); ac = __nv; __old }; }
                if !(((ac) < ((4 as i32)))) { break '__kf_loop_1; }
                match ((ac) as i128) {
                    0 => '__kf_sw_2: {
                        edca_record = (((&raw mut (*(edca_params)).acbe)) as *mut sSirMacEdcaParamRecord);
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        edca_record = (((&raw mut (*(edca_params)).acbk)) as *mut sSirMacEdcaParamRecord);
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        edca_record = (((&raw mut (*(edca_params)).acvi)) as *mut sSirMacEdcaParamRecord);
                        break '__kf_sw_2;
                    },
                    3 => '__kf_sw_2: {
                        edca_record = (((&raw mut (*(edca_params)).acvo)) as *mut sSirMacEdcaParamRecord);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        __qdf_mem_free(((debug_str) as *mut core::ffi::c_void));
                        break '__lbl_fail;
                    },
                }
                wma_update_edca_params_for_ac(edca_record, (((((((&raw mut (wmm_param))) as *mut wmi_host_wme_vparams)).wrapping_offset((ac) as isize))) as *mut wmi_host_wme_vparams), ac, (*(edca_params)).mu_edca_params, debug_str, (((512 as i32)) as u32), (((&raw mut (len))) as *mut u32));
                ((*((((&raw mut (ol_tx_wmm_param).ac)) as *mut ol_tx_ac_param_t)).wrapping_offset((ac) as isize))).aifs = ((*((((&raw mut (wmm_param))) as *mut wmi_host_wme_vparams)).wrapping_offset((ac) as isize))).aifs;
                ((*((((&raw mut (ol_tx_wmm_param).ac)) as *mut ol_tx_ac_param_t)).wrapping_offset((ac) as isize))).cwmin = ((*((((&raw mut (wmm_param))) as *mut wmi_host_wme_vparams)).wrapping_offset((ac) as isize))).cwmin;
                ((*((((&raw mut (ol_tx_wmm_param).ac)) as *mut ol_tx_ac_param_t)).wrapping_offset((ac) as isize))).cwmax = ((*((((&raw mut (wmm_param))) as *mut wmi_host_wme_vparams)).wrapping_offset((ac) as isize))).cwmax;
            }
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"WMM params: %s\0".as_ptr()) as *const u8), debug_str);
        __qdf_mem_free(((debug_str) as *mut core::ffi::c_void));
        status = wmi_unified_process_update_edca_param((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, (*(edca_params)).mu_edca_params, (((&raw mut (wmm_param))) as *mut wmi_host_wme_vparams));
        if ((status) == ((((2 as i32)) as u32))) {
            return status;
        } else {
            if ((status) == ((((16 as i32)) as u32))) {
                break '__lbl_fail;
            }
        }
        cdp_set_wmm_param(((soc) as *mut cdp_soc_t), (0 as u8), ol_tx_wmm_param);
        return (0 as u32);
    } // label: fail
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set WMM Parameters\0".as_ptr()) as *const u8), ((b"wma_process_update_edca_param_req\0".as_ptr()) as *const u8));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 2316
unsafe extern "C" fn wmi_unified_probe_rsp_tmpl_send(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut probe_rsp_info: *mut sSendProbeRespParams) -> i32 {
    let mut adjusted_tsf_le: u64 = 0 as u64;
    let mut wh: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut params: wmi_probe_resp_params = core::mem::zeroed::<wmi_probe_resp_params>();
    adjusted_tsf_le = (((0 as u64)).wrapping_sub(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).tsfadjust));
    wh = (((((&raw mut (*(probe_rsp_info)).probeRespTemplate)) as *mut u8)) as *mut ieee80211_frame);
    memcpy(((((((((wh).wrapping_offset(((1 as i32)) as isize))) as *mut ieee80211_frame)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (adjusted_tsf_le))) as *mut u64)) as *const core::ffi::c_void), (8u64));
    (params).prb_rsp_template_len = (*(probe_rsp_info)).probeRespTemplateLen;
    (params).prb_rsp_template_frm = (((&raw mut (*(probe_rsp_info)).probeRespTemplate)) as *mut u8);
    (params).go_ignore_non_p2p_probe_req = (*(probe_rsp_info)).go_ignore_non_p2p_probe_req;
    wma_critical_update_set_notify_probe_rsp_tmpl((*(wma)).pdev, vdev_id, (((&raw mut (params))) as *mut wmi_probe_resp_params));
    return ((wmi_unified_probe_rsp_tmpl_send_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (((&raw mut (params))) as *mut wmi_probe_resp_params))) as i32);
}

// source line 2357
unsafe extern "C" fn wma_upt_mlo_partner_info(mut params: *mut beacon_tmpl_params, mut bcn_param: *mut tSendbeaconParams, mut bytes_to_strip: u8) {
    let mut bcn_info: *mut ml_bcn_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_bcn_partner_info);
    let mut info: *mut ml_bcn_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_bcn_partner_info);
    let mut link: i32 = 0 as i32;
    ((*(params)).mlo_partner).num_links = ((*(bcn_param)).mlo_partner).num_links;
    {
        link = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
            if !(((link) < (((((*(params)).mlo_partner).num_links) as i32)))) { break '__kf_loop_1; }
            bcn_info = (((((((&raw mut ((*(bcn_param)).mlo_partner).partner_info)) as *mut ml_bcn_partner_info)).wrapping_offset((link) as isize))) as *mut ml_bcn_partner_info);
            info = (((((((&raw mut ((*(params)).mlo_partner).partner_info)) as *mut ml_bcn_partner_info)).wrapping_offset((link) as isize))) as *mut ml_bcn_partner_info);
            (*(info)).vdev_id = (*(bcn_info)).vdev_id;
            (*(info)).beacon_interval = (*(bcn_info)).beacon_interval;
            if ((((*(bcn_info)).csa_switch_count_offset) != 0) && ((((*(bcn_info)).csa_switch_count_offset) > (((bytes_to_strip) as u32))))) {
                (*(info)).csa_switch_count_offset = (((*(bcn_info)).csa_switch_count_offset).wrapping_sub(((bytes_to_strip) as u32)));
            }
            if ((((*(bcn_info)).ext_csa_switch_count_offset) != 0) && ((((*(bcn_info)).ext_csa_switch_count_offset) > (((bytes_to_strip) as u32))))) {
                (*(info)).ext_csa_switch_count_offset = (((*(bcn_info)).ext_csa_switch_count_offset).wrapping_sub(((bytes_to_strip) as u32)));
            }
        }
    }
}

// source line 2407
unsafe extern "C" fn wma_cu_bitmap_set(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut vdev_bmap_cu_cat1: *mut u64, mut vdev_bmap_cu_cat2: *mut u64) {
    let mut tmp_vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((2 as i32)) as u32));
    if (!(!(tmp_vdev).is_null())) {
        return;
    }
    if wlan_vdev_mlme_is_mlo_ap(tmp_vdev) {
        if (wlan_vdev_mlme_op_flags_get(tmp_vdev, (((524288 as i32)) as u32))) != 0 {
            __qdf_set_bit(((vdev_id) as u32), vdev_bmap_cu_cat1);
        }
        if (wlan_vdev_mlme_op_flags_get(tmp_vdev, (((1048576 as i32)) as u32))) != 0 {
            __qdf_set_bit(((vdev_id) as u32), vdev_bmap_cu_cat2);
        }
    }
    wlan_objmgr_vdev_release_ref(tmp_vdev, (((2 as i32)) as u32));
}

// source line 2438
unsafe extern "C" fn wma_cu_bitmap_clear(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) {
    let mut tmp_vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((2 as i32)) as u32));
    if (!(!(tmp_vdev).is_null())) {
        return;
    }
    if wlan_vdev_mlme_is_mlo_ap(tmp_vdev) {
        wlan_vdev_mlme_op_flags_clear(tmp_vdev, (((524288 as i32)) as u32));
        wlan_vdev_mlme_op_flags_clear(tmp_vdev, (((1048576 as i32)) as u32));
    }
    wlan_objmgr_vdev_release_ref(tmp_vdev, (((2 as i32)) as u32));
}

// source line 2465
unsafe extern "C" fn wma_critical_update_set_notify_bcn_tmpl(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut bcn_tmpl_param: *mut beacon_tmpl_params) {
    let mut vdev_bmap_cu_cat1: u64 = (0 as u64);
    let mut vdev_bmap_cu_cat2: u64 = (0 as u64);
    wma_cu_bitmap_set(pdev, vdev_id, (((&raw mut (vdev_bmap_cu_cat1))) as *mut u64), (((&raw mut (vdev_bmap_cu_cat2))) as *mut u64));
    if (((vdev_bmap_cu_cat1) != 0) || ((vdev_bmap_cu_cat2) != 0)) {
        ((*(bcn_tmpl_param)).cu_ml_info).cu_vdev_map_cat1_lo = ((((vdev_bmap_cu_cat1) & ((((4294967295 as i64)) as u64)))) as u32);
        ((*(bcn_tmpl_param)).cu_ml_info).cu_vdev_map_cat1_hi = ((((((vdev_bmap_cu_cat1) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
        ((*(bcn_tmpl_param)).cu_ml_info).cu_vdev_map_cat2_lo = ((((vdev_bmap_cu_cat2) & ((((4294967295 as i64)) as u64)))) as u32);
        ((*(bcn_tmpl_param)).cu_ml_info).cu_vdev_map_cat2_hi = ((((((vdev_bmap_cu_cat2) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"hw_link_id:%d cat1 lo:0x%x hi:0x%x cat2 lo:0x%x hi:0x%x\0".as_ptr()) as *const u8), ((*(bcn_tmpl_param)).cu_ml_info).hw_link_id, ((*(bcn_tmpl_param)).cu_ml_info).cu_vdev_map_cat1_lo, ((*(bcn_tmpl_param)).cu_ml_info).cu_vdev_map_cat1_hi, ((*(bcn_tmpl_param)).cu_ml_info).cu_vdev_map_cat2_lo, ((*(bcn_tmpl_param)).cu_ml_info).cu_vdev_map_cat2_hi);
    }
}

// source line 2505
unsafe extern "C" fn wma_critical_update_set_notify_probe_rsp_tmpl(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut prb_tmpl_param: *mut wmi_probe_resp_params) {
    let mut vdev_bmap_cu_cat1: u64 = (0 as u64);
    let mut vdev_bmap_cu_cat2: u64 = (0 as u64);
    wma_cu_bitmap_set(pdev, vdev_id, (((&raw mut (vdev_bmap_cu_cat1))) as *mut u64), (((&raw mut (vdev_bmap_cu_cat2))) as *mut u64));
    if (((vdev_bmap_cu_cat1) != 0) || ((vdev_bmap_cu_cat2) != 0)) {
        ((*(prb_tmpl_param)).cu_ml_info).cu_vdev_map_cat1_lo = ((((vdev_bmap_cu_cat1) & ((((4294967295 as i64)) as u64)))) as u32);
        ((*(prb_tmpl_param)).cu_ml_info).cu_vdev_map_cat1_hi = ((((((vdev_bmap_cu_cat1) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
        ((*(prb_tmpl_param)).cu_ml_info).cu_vdev_map_cat2_lo = ((((vdev_bmap_cu_cat2) & ((((4294967295 as i64)) as u64)))) as u32);
        ((*(prb_tmpl_param)).cu_ml_info).cu_vdev_map_cat2_hi = ((((((vdev_bmap_cu_cat2) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"hw_link_id:%d cat1 lo:0x%x hi:0x%x cat2 lo:0x%x hi:0x%x\0".as_ptr()) as *const u8), ((*(prb_tmpl_param)).cu_ml_info).hw_link_id, ((*(prb_tmpl_param)).cu_ml_info).cu_vdev_map_cat1_lo, ((*(prb_tmpl_param)).cu_ml_info).cu_vdev_map_cat1_hi, ((*(prb_tmpl_param)).cu_ml_info).cu_vdev_map_cat2_lo, ((*(prb_tmpl_param)).cu_ml_info).cu_vdev_map_cat2_hi);
    }
}

// source line 2565
unsafe extern "C" fn wma_unified_bcn_tmpl_send(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut bcn_info: *mut tSendbeaconParams, mut bytes_to_strip: u8) -> u32 {
    let mut params: beacon_tmpl_params = { let mut __init: beacon_tmpl_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut tmpl_len: u32 = 0 as u32;
    let mut tmpl_len_aligned: u32 = 0 as u32;
    let mut frm: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: u32 = 0 as u32;
    let mut p2p_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut p2p_ie_len: u16 = (0 as u16);
    let mut adjusted_tsf_le: u64 = 0 as u64;
    let mut wh: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    if (!(wma_is_vdev_valid(((vdev_id) as u32)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id:%d is not active \0".as_ptr()) as *const u8), ((b"wma_unified_bcn_tmpl_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev %d: bcn update reason %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(bcn_info)).reason);
    if ((*(bcn_info)).p2pIeOffset) != 0 {
        p2p_ie = ((((&raw mut (*(bcn_info)).beacon)) as *mut u8)).wrapping_offset(((((*(bcn_info)).p2pIeOffset) as i32)) as isize);
        p2p_ie_len = (((((((((*(p2p_ie).wrapping_offset(((1 as i32)) as isize))) as u16)) as i32)).wrapping_add((2 as i32)))) as u16);
    }
    if (bytes_to_strip) != 0 {
        tmpl_len = (*((((((((((&raw mut (*(bcn_info)).beacon)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u32)));
    } else {
        tmpl_len = (*(bcn_info)).beaconLength;
    }
    if ((tmpl_len) > ((((512 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tmpl_len: %d > %d. Invalid tmpl len\0".as_ptr()) as *const u8), ((b"wma_unified_bcn_tmpl_send\0".as_ptr()) as *const u8), tmpl_len, (512 as i32));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if (p2p_ie_len) != 0 {
        if ((tmpl_len) <= (((p2p_ie_len) as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tmpl_len %d <= p2p_ie_len %d, Invalid\0".as_ptr()) as *const u8), ((b"wma_unified_bcn_tmpl_send\0".as_ptr()) as *const u8), tmpl_len, ((p2p_ie_len) as i32));
            return ((((22 as i32)).wrapping_neg()) as u32);
        }
        { let __old = tmpl_len; let __nv = __old.wrapping_sub(((p2p_ie_len) as u32)); tmpl_len = __nv; __nv };
    }
    frm = ((((&raw mut (*(bcn_info)).beacon)) as *mut u8)).wrapping_offset((((bytes_to_strip) as i32)) as isize);
    tmpl_len_aligned = (({ let mut __y: u64 = (4u64);
(({ let __a: u64 = ((((tmpl_len) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u32);
    adjusted_tsf_le = (((0 as u64)).wrapping_sub(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).tsfadjust));
    wh = ((frm) as *mut ieee80211_frame);
    memcpy(((((((((wh).wrapping_offset(((1 as i32)) as isize))) as *mut ieee80211_frame)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (adjusted_tsf_le))) as *mut u64)) as *const core::ffi::c_void), (8u64));
    (params).vdev_id = vdev_id;
    (params).tim_ie_offset = (((*(bcn_info)).timIeOffset).wrapping_sub(((bytes_to_strip) as u32)));
    (params).tmpl_len = tmpl_len;
    (params).frm = frm;
    (params).tmpl_len_aligned = tmpl_len_aligned;
    (params).enable_bigtk = mlme_get_bigtk_support(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev);
    if ((((*(bcn_info)).csa_count_offset) != 0) && ((((*(bcn_info)).csa_count_offset) > (((bytes_to_strip) as u32))))) {
        (params).csa_switch_count_offset = (((*(bcn_info)).csa_count_offset).wrapping_sub(((bytes_to_strip) as u32)));
    }
    if ((((*(bcn_info)).ecsa_count_offset) != 0) && ((((*(bcn_info)).ecsa_count_offset) > (((bytes_to_strip) as u32))))) {
        (params).ext_csa_switch_count_offset = (((*(bcn_info)).ecsa_count_offset).wrapping_sub(((bytes_to_strip) as u32)));
    }
    wma_upt_mlo_partner_info((((&raw mut (params))) as *mut beacon_tmpl_params), bcn_info, bytes_to_strip);
    wma_critical_update_set_notify_bcn_tmpl((*(wma)).pdev, vdev_id, (((&raw mut (params))) as *mut beacon_tmpl_params));
    ret = wmi_unified_beacon_tmpl_send_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (params))) as *mut beacon_tmpl_params));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send bcn tmpl: %d\0".as_ptr()) as *const u8), ((b"wma_unified_bcn_tmpl_send\0".as_ptr()) as *const u8), ret);
    } else {
        wma_cu_bitmap_clear((*(wma)).pdev, vdev_id);
    }
    return ret;
}

// source line 2672
unsafe extern "C" fn wma_store_bcn_tmpl(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut bcn_info: *mut tSendbeaconParams) -> u32 {
    let mut bcn: *mut beacon_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_info);
    let mut len: u32 = 0 as u32;
    let mut bcn_payload: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tim_ie: *mut beacon_tim_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_tim_ie);
    bcn = ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).beacon;
    if (((!(!(bcn).is_null()))) || ((!(!((*(bcn)).buf).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Memory is not allocated to hold bcn template\0".as_ptr()) as *const u8), ((b"wma_store_bcn_tmpl\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    len = (*((((((((((&raw mut (*(bcn_info)).beacon)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u32)));
    if ((((len) as u64)) > ((508 as u64))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received beacon len %u exceeding max limit %lu\0".as_ptr()) as *const u8), ((b"wma_store_bcn_tmpl\0".as_ptr()) as *const u8), len, (508 as u64));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(bcn)).lock)) as *mut qdf_spinlock), ((b"wma_store_bcn_tmpl\0".as_ptr()) as *const u8));
    qdf_nbuf_trim_tail((*(bcn)).buf, qdf_nbuf_len((*(bcn)).buf));
    memcpy(((qdf_nbuf_data((*(bcn)).buf)) as *mut core::ffi::c_void), ((((((&raw mut (*(bcn_info)).beacon)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *const core::ffi::c_void), ((len) as u64));
    if (((*(bcn_info)).timIeOffset) > ((((3 as i32)) as u32))) {
        (*(bcn)).tim_ie_offset = (((*(bcn_info)).timIeOffset).wrapping_sub((((4 as i32)) as u32)));
    } else {
        (*(bcn)).tim_ie_offset = (*(bcn_info)).timIeOffset;
    }
    if (((((*(bcn_info)).p2pIeOffset) as i32)) > ((3 as i32))) {
        (*(bcn)).p2p_ie_offset = (((((((*(bcn_info)).p2pIeOffset) as i32)).wrapping_sub((4 as i32)))) as u16);
    } else {
        (*(bcn)).p2p_ie_offset = (*(bcn_info)).p2pIeOffset;
    }
    if (((*(bcn_info)).csa_count_offset) > ((((3 as i32)) as u32))) {
        (*(bcn)).csa_count_offset = (((((*(bcn_info)).csa_count_offset).wrapping_sub((((4 as i32)) as u32)))) as u16);
    } else {
        (*(bcn)).csa_count_offset = (((*(bcn_info)).csa_count_offset) as u16);
    }
    if (((*(bcn_info)).ecsa_count_offset) > ((((3 as i32)) as u32))) {
        (*(bcn)).ecsa_count_offset = (((((*(bcn_info)).ecsa_count_offset).wrapping_sub((((4 as i32)) as u32)))) as u16);
    } else {
        (*(bcn)).ecsa_count_offset = (((*(bcn_info)).ecsa_count_offset) as u16);
    }
    bcn_payload = qdf_nbuf_data((*(bcn)).buf);
    if ((*(bcn)).tim_ie_offset) != 0 {
        tim_ie = ((((((bcn_payload).wrapping_offset(((*(bcn)).tim_ie_offset) as isize))) as *mut u8)) as *mut beacon_tim_ie);
        core::ptr::write_unaligned(((&raw mut (*(tim_ie)).dtim_count)) as *mut u8, (*(bcn)).dtim_count);
        core::ptr::write_unaligned(((&raw mut (*(tim_ie)).tim_bitctl)) as *mut u8, (0 as u8));
    }
    qdf_nbuf_put_tail((*(bcn)).buf, ((len) as u64));
    (*(bcn)).len = len;
    qdf_spin_unlock_bh((((&raw mut (*(bcn)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 2745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_tbttoffset_update_event_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_TBTTOFFSET_UPDATE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_TBTTOFFSET_UPDATE_EVENTID_param_tlvs);
    let mut tbtt_offset_event: *mut wmi_tbtt_offset_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tbtt_offset_event_fixed_param);
    let mut intf: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut bcn: *mut beacon_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_info);
    let mut bcn_info: tSendbeaconParams = core::mem::zeroed::<tSendbeaconParams>();
    let mut adjusted_tsf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut if_id: u32 = (0 as u32);
    let mut vdev_map: u32 = 0 as u32;
    if (__wma_validate_handle(wma, ((b"wma_tbttoffset_update_event_handler\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((event) as *mut WMI_TBTTOFFSET_UPDATE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid tbtt update event buffer\0".as_ptr()) as *const u8), ((b"wma_tbttoffset_update_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    tbtt_offset_event = (*(param_buf)).fixed_param;
    intf = (*(wma)).interfaces;
    vdev_map = (*(tbtt_offset_event)).vdev_map;
    adjusted_tsf = (*(param_buf)).tbttoffset_list;
    if (!(!(adjusted_tsf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adjusted_tsf\0".as_ptr()) as *const u8), ((b"wma_tbttoffset_update_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = vdev_map; let __nv = (__old >> (((1 as i32)) as u32)); vdev_map = __nv; __nv }; { let __old = if_id; let __nv = (__old).wrapping_add(1); if_id = __nv; __old } }; }
            if !(((((if_id) < ((((*(wma)).max_bssid) as u32)))) && ((vdev_map) != 0))) { break '__kf_loop_1; }
            if (!(!(((*(intf).wrapping_offset((if_id) as isize))).vdev).is_null())) {
                continue '__kf_loop_1;
            }
            if (!((((vdev_map) & ((((1 as i32)) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            bcn = ((*(intf).wrapping_offset((if_id) as isize))).beacon;
            if (!(!(bcn).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid beacon\0".as_ptr()) as *const u8), ((b"wma_tbttoffset_update_event_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!((*(bcn)).buf).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid beacon buffer\0".as_ptr()) as *const u8), ((b"wma_tbttoffset_update_event_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            ((*(intf).wrapping_offset((if_id) as isize))).tsfadjust = (((*(adjusted_tsf).wrapping_offset((if_id) as isize))) as u64);
            qdf_spin_lock_bh((((&raw mut (*(bcn)).lock)) as *mut qdf_spinlock), ((b"wma_tbttoffset_update_event_handler\0".as_ptr()) as *const u8));
            qdf_mem_zero((((((&raw mut (bcn_info))) as *mut tSendbeaconParams)) as *mut core::ffi::c_void), (((616u64)) as u32));
            qdf_mem_copy((((((&raw mut (bcn_info).beacon)) as *mut u8)) as *mut core::ffi::c_void), ((qdf_nbuf_data((*(bcn)).buf)) as *const core::ffi::c_void), (*(bcn)).len);
            (bcn_info).p2pIeOffset = (*(bcn)).p2p_ie_offset;
            (bcn_info).beaconLength = (*(bcn)).len;
            (bcn_info).timIeOffset = (*(bcn)).tim_ie_offset;
            (bcn_info).csa_count_offset = (((*(bcn)).csa_count_offset) as u32);
            (bcn_info).ecsa_count_offset = (((*(bcn)).ecsa_count_offset) as u32);
            qdf_spin_unlock_bh((((&raw mut (*(bcn)).lock)) as *mut qdf_spinlock));
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Update beacon template for vdev %d due to TBTT offset update\0".as_ptr()) as *const u8), ((b"wma_tbttoffset_update_event_handler\0".as_ptr()) as *const u8), if_id);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            wma_unified_bcn_tmpl_send(wma, ((if_id) as u8), (((&raw mut (bcn_info))) as *mut tSendbeaconParams), (0 as u8));
        }
    }
    return (0 as i32);
}

// source line 2821
unsafe extern "C" fn wma_p2p_go_set_beacon_ie(mut wma_handle: *mut t_wma_handle, mut vdev_id: u32, mut p2pIe: *mut u8) -> i32 {
    if (__wma_validate_handle(wma_handle, ((b"wma_p2p_go_set_beacon_ie\0".as_ptr()) as *const u8))) != 0 {
        return (16 as i32);
    }
    return ((wmi_unified_p2p_go_set_beacon_ie_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, p2pIe)) as i32);
}

// source line 2841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_probe_rsp_tmpl(mut wma: *mut t_wma_handle, mut probe_rsp_info: *mut sSendProbeRespParams) {
    let mut vdev_id: u8 = 0 as u8;
    let mut probe_rsp: *mut sAniProbeRspStruct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniProbeRspStruct);
    if (!(!(probe_rsp_info).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: probe_rsp_info is NULL\0".as_ptr()) as *const u8), ((b"wma_send_probe_rsp_tmpl\0".as_ptr()) as *const u8));
        return;
    }
    probe_rsp = (((((&raw mut (*(probe_rsp_info)).probeRespTemplate)) as *mut u8)) as *mut sAniProbeRspStruct);
    if (!(!(probe_rsp).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: probe_rsp is NULL\0".as_ptr()) as *const u8), ((b"wma_send_probe_rsp_tmpl\0".as_ptr()) as *const u8));
        return;
    }
    if (wma_find_vdev_id_by_addr(wma, (((&raw mut (*(((&raw mut (*(probe_rsp)).macHdr)) as *mut sSirMacMgmtHdr)).sa)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8))) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get vdev id\0".as_ptr()) as *const u8), ((b"wma_send_probe_rsp_tmpl\0".as_ptr()) as *const u8));
        return;
    }
    if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (0 as u32)) {
        if ((wmi_unified_probe_rsp_tmpl_send(wma, vdev_id, probe_rsp_info)) < ((0 as i32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_unified_probe_rsp_tmpl_send Failed\0".as_ptr()) as *const u8), ((b"wma_send_probe_rsp_tmpl\0".as_ptr()) as *const u8));
            return;
        }
    }
}

// source line 2874
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_ap_vdev_up(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    vdev = (*(iface)).vdev;
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get mlme_obj\0".as_ptr()) as *const u8), ((b"wma_set_ap_vdev_up\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).proto).sta).assoc_id = (0 as u16);
    status = vdev_mgr_up_send(mlme_obj);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send vdev up\0".as_ptr()) as *const u8), ((b"wma_set_ap_vdev_up\0".as_ptr()) as *const u8));
        return status;
    }
    wma_set_sap_keepalive(wma, vdev_id);
    wma_set_vdev_mgmt_rate(wma, vdev_id);
    wma_vdev_set_he_bss_params(wma, vdev_id, (((&raw mut ((*(mlme_obj)).proto).he_ops_info)) as *mut vdev_mlme_he_ops_info));
    mlme_sr_update(vdev, ((1 as i32)) != 0);
    return status;
}

// source line 2913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_beacon(mut wma: *mut t_wma_handle, mut bcn_info: *mut tSendbeaconParams) {
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut p2p_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut beacon: *mut sAniBeaconStruct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniBeaconStruct);
    '__lbl_send_rsp: {
        beacon = (((((&raw mut (*(bcn_info)).beacon)) as *mut u8)) as *mut sAniBeaconStruct);
        if (wma_find_vdev_id_by_addr(wma, (((&raw mut (*(((&raw mut (*(beacon)).macHdr)) as *mut sSirMacMgmtHdr)).sa)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8))) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get vdev id\0".as_ptr()) as *const u8), ((b"wma_send_beacon\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_send_rsp;
        }
        if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (0 as u32)) {
            status = wma_unified_bcn_tmpl_send(wma, vdev_id, bcn_info, (((4 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_unified_bcn_tmpl_send Failed\0".as_ptr()) as *const u8), ((b"wma_send_beacon\0".as_ptr()) as *const u8));
                break '__lbl_send_rsp;
            }
            if ((*(bcn_info)).p2pIeOffset) != 0 {
                p2p_ie = ((((&raw mut (*(bcn_info)).beacon)) as *mut u8)).wrapping_offset(((((*(bcn_info)).p2pIeOffset) as i32)) as isize);
                __qdf_trace_noop((((54 as i32)) as u32), ((b"p2pIe is present - vdev_id %hu, p2p_ie = %pK, p2p ie len = %hu\0".as_ptr()) as *const u8), ((vdev_id) as i32), p2p_ie, (((*(p2p_ie).wrapping_offset(((1 as i32)) as isize))) as i32));
                if ((wma_p2p_go_set_beacon_ie(wma, ((vdev_id) as u32), p2p_ie)) < ((0 as i32))) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_unified_bcn_tmpl_send Failed\0".as_ptr()) as *const u8), ((b"wma_send_beacon\0".as_ptr()) as *const u8));
                    status = (((4 as i32)) as u32);
                    break '__lbl_send_rsp;
                }
            }
        }
        status = wma_store_bcn_tmpl(wma, vdev_id, bcn_info);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_store_bcn_tmpl Failed\0".as_ptr()) as *const u8), ((b"wma_send_beacon\0".as_ptr()) as *const u8));
            break '__lbl_send_rsp;
        }
    } // label: send_rsp
    (*(bcn_info)).status = status;
    wma_send_msg(wma, (((4529 as i32)) as u16), ((bcn_info) as *mut core::ffi::c_void), (0 as u32));
}

// source line 2965
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_keepalive_req(mut wma: *mut t_wma_handle, mut keepalive: *mut keep_alive_req) {
    __qdf_trace_noop((((54 as i32)) as u32), ((b"KEEPALIVE:PacketType:%d\0".as_ptr()) as *const u8), (((*(keepalive)).packetType) as i32));
    wma_set_sta_keep_alive(wma, (*(keepalive)).sessionId, (((*(keepalive)).packetType) as u32), (*(keepalive)).timePeriod, (((&raw mut (*(keepalive)).hostIpv4Addr)) as *mut u8), (((&raw mut (*(keepalive)).destIpv4Addr)) as *mut u8), (((&raw mut ((*(keepalive)).dest_macaddr).bytes)) as *mut u8));
    __qdf_mem_free(((keepalive) as *mut core::ffi::c_void));
}

// source line 2989
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_beacon_miss_handler(mut wma: *mut t_wma_handle, mut vdev_id: u32, mut rssi: i32) {
    let mut beacon_miss_ind: *mut missed_beacon_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut missed_beacon_ind);
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_beacon_miss_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    beacon_miss_ind = ((__qdf_mem_malloc((12u64), ((b"wma_beacon_miss_handler\0".as_ptr()) as *const u8), (((2994 as i32)) as u32))) as *mut missed_beacon_ind);
    if (!(!(beacon_miss_ind).is_null())) {
        return;
    }
    if ((!(mac).is_null()) && ((((*(mac)).sme).tx_queue_cb).is_some())) {
        ((((*(mac)).sme).tx_queue_cb).unwrap_unchecked())((*(mac)).hdd_handle, vdev_id, (((1 as i32)) as u32), (((1 as i32)) as u32));
    }
    (*(beacon_miss_ind)).messageType = (((4162 as i32)) as u16);
    (*(beacon_miss_ind)).length = (((12u64)) as u16);
    (*(beacon_miss_ind)).bss_idx = ((vdev_id) as u8);
    (*(beacon_miss_ind)).rssi = rssi;
    wma_send_msg(wma, (((4162 as i32)) as u16), ((beacon_miss_ind) as *mut core::ffi::c_void), (0 as u32));
    if (!(wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((171 as i32)) as u32)))) {
        { let __old = rssi; let __nv = __old.wrapping_add(((96 as i32)).wrapping_neg()); rssi = __nv; __nv };
    }
    wma_lost_link_info_handler(wma, vdev_id, rssi);
}

// source line 3014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_send_beacon_miss(mut vdev_id: u8, mut rssi: i32) {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wlan_cm_send_beacon_miss\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    wma_beacon_miss_handler(wma, ((vdev_id) as u32), rssi);
}

// source line 3031
unsafe extern "C" fn wma_get_status_str(mut status: u32) -> *const u8 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return ((b"WMI_MGMT_TX_COMP_TYPE_COMPLETE_OK\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"WMI_MGMT_TX_COMP_TYPE_DISCARD\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"WMI_MGMT_TX_COMP_TYPE_INSPECT\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"WMI_MGMT_TX_COMP_TYPE_COMPLETE_NO_ACK\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"WMI_MGMT_TX_COMP_TYPE_MAX\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 3049
#[inline(always)]
unsafe extern "C" fn wma_mgmt_unmap_buf(mut wma_handle: *mut t_wma_handle, mut buf: *mut sk_buff) {
    qdf_nbuf_unmap_single((*(wma_handle)).qdf_dev, buf, (((1 as i32)) as u32));
}

// source line 3064
#[inline(always)]
unsafe extern "C" fn wma_mgmt_qdf_status_map(mut status: u32) -> u32 {
    let mut pktdump_status: u32 = 0 as u32;
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            pktdump_status = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            pktdump_status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            pktdump_status = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            pktdump_status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return pktdump_status;
}

// source line 3095
#[inline(always)]
unsafe extern "C" fn wma_mgmt_pktdump_tx_handler(mut wma_handle: *mut t_wma_handle, mut buf: *mut sk_buff, mut vdev_id: u8, mut status: u32) {
    let mut packetdump_cb: Option<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)> = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>::None);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_mgmt_pktdump_tx_handler\0".as_ptr()) as *const u8));
    let mut pktdump_status: u32 = 0 as u32;
    packetdump_cb = (*(wma_handle)).wma_mgmt_tx_packetdump_cb;
    pktdump_status = wma_mgmt_qdf_status_map(status);
    if (packetdump_cb).is_some() {
        ((packetdump_cb).unwrap_unchecked())(((soc) as *mut cdp_soc_t), (0 as u8), vdev_id, buf, pktdump_status, (0 as u32));
    }
}

// source line 3121
#[inline(always)]
unsafe extern "C" fn wma_mgmt_pktdump_rx_handler(mut mgmt_rx_params: *mut mgmt_rx_event_params, mut rx_pkt: *mut cds_pkt_t, mut wma_handle: *mut t_wma_handle, mut mgt_type: u8, mut mgt_subtype: u8) {
    let mut packetdump_cb: Option<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)> = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>::None);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_mgmt_pktdump_rx_handler\0".as_ptr()) as *const u8));
    packetdump_cb = (*(wma_handle)).wma_mgmt_rx_packetdump_cb;
    if ((((((((mgt_type) as i32)) == ((0 as i32)))) && (((((mgt_subtype) as i32)) != ((128 as i32)))))) && ((packetdump_cb).is_some())) {
        ((packetdump_cb).unwrap_unchecked())(((soc) as *mut cdp_soc_t), (*(mgmt_rx_params)).pdev_id, ((*(rx_pkt)).pkt_meta).session_id, (((*(rx_pkt)).pkt_buf) as *mut sk_buff), (((1 as i32)) as u32), (((2 as i32)) as u32));
    }
}

// source line 3162
unsafe extern "C" fn wma_process_mgmt_tx_completion(mut wma_handle: *mut t_wma_handle, mut desc_id: u32, mut status: u32, mut vdev_id: u32, mut peer_rssi: i32) -> i32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: u32 = 0 as u32;
    let mut mgmt_params: wmi_mgmt_params = core::mem::zeroed::<wmi_mgmt_params>();
    if (__wma_validate_handle(wma_handle, ((b"wma_process_mgmt_tx_completion\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"status: %s wmi_desc_id: %d\0".as_ptr()) as *const u8), wma_get_status_str(status), desc_id);
    pdev = (*(wma_handle)).pdev;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ptr is NULL\0".as_ptr()) as *const u8), ((b"wma_process_mgmt_tx_completion\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    buf = mgmt_txrx_get_nbuf(pdev, desc_id);
    if !(buf).is_null() {
        wma_mgmt_unmap_buf(wma_handle, buf);
    }
    if ((vdev_id) == ((((255 as i32)) as u32))) {
        (mgmt_params).vdev_id = mgmt_txrx_get_vdev_id(pdev, desc_id);
    } else {
        (mgmt_params).vdev_id = ((vdev_id) as u8);
    }
    (mgmt_params).peer_rssi = ((peer_rssi) as i8);
    wma_mgmt_pktdump_tx_handler(wma_handle, buf, (mgmt_params).vdev_id, status);
    ret = mgmt_txrx_tx_completion_handler(pdev, desc_id, status, (((((&raw mut (mgmt_params))) as *mut wmi_mgmt_params)) as *mut core::ffi::c_void));
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to process mgmt tx completion\0".as_ptr()) as *const u8), ((b"wma_process_mgmt_tx_completion\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3216
unsafe extern "C" fn wma_extract_mgmt_offload_event_params(mut params: *mut mgmt_offload_event_params, mut hdr: *mut wmi_mgmt_hdr) {
    (*(params)).tsf_l32 = (*(hdr)).tsf_l32;
    (*(params)).chan_freq = (*(hdr)).chan_freq;
    (*(params)).rate_kbps = (((*(hdr)).rate_kbps) as u16);
    (*(params)).rssi = (((*(hdr)).rssi) as u32);
    (*(params)).buf_len = (*(hdr)).buf_len;
    (*(params)).tx_status = (*(hdr)).tx_status;
    (*(params)).tx_retry_cnt = ((wmi_mgmt_hdr::__bf_get_tx_retry_cnt(((hdr) as *const wmi_mgmt_hdr))) as u8);
}

// source line 3238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mgmt_tx_completion_handler(mut handle: *mut core::ffi::c_void, mut cmpl_event_params: *mut u8, mut len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_MGMT_TX_COMPLETION_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_MGMT_TX_COMPLETION_EVENTID_param_tlvs);
    let mut cmpl_params: *mut wmi_mgmt_tx_compl_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mgmt_tx_compl_event_fixed_param);
    let mut vdev_id: u32 = (((255 as i32)) as u32);
    param_buf = ((cmpl_event_params) as *mut WMI_MGMT_TX_COMPLETION_EVENTID_param_tlvs);
    if (((!(!(param_buf).is_null()))) || ((!(!(wma_handle).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mgmt Tx completion event\0".as_ptr()) as *const u8), ((b"wma_mgmt_tx_completion_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    cmpl_params = (*(param_buf)).fixed_param;
    if (((((ucfg_pkt_capture_get_pktcap_mode((*(wma_handle)).psoc)) & ((((1 as i32)) as u32)))) != 0) && (!((*(param_buf)).mgmt_hdr).is_null())) {
        let mut params: mgmt_offload_event_params = { let mut __init: mgmt_offload_event_params = core::mem::zeroed();
__init.tsf_l32 = (0 as u32);
__init };
        wma_extract_mgmt_offload_event_params((((&raw mut (params))) as *mut mgmt_offload_event_params), (*(param_buf)).mgmt_hdr);
        ucfg_pkt_capture_mgmt_tx_completion((*(wma_handle)).pdev, (*(cmpl_params)).desc_id, (*(cmpl_params)).status, (((&raw mut (params))) as *mut mgmt_offload_event_params));
    }
    if ((((((*(cmpl_params)).info) >> (((3 as i32)) as u32))) & ((1 as u32)))) != 0 {
        vdev_id = (((((*(cmpl_params)).info) >> (((4 as i32)) as u32))) & ((255 as u32)));
    }
    wma_process_mgmt_tx_completion(wma_handle, (*(cmpl_params)).desc_id, (*(cmpl_params)).status, vdev_id, (((*(cmpl_params)).ack_rssi) as i32));
    return (0 as i32);
}

// source line 3284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mgmt_tx_bundle_completion_handler(mut handle: *mut core::ffi::c_void, mut buf: *mut u8, mut len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_MGMT_TX_BUNDLE_COMPLETION_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_MGMT_TX_BUNDLE_COMPLETION_EVENTID_param_tlvs);
    let mut cmpl_params: *mut wmi_mgmt_tx_compl_bundle_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_mgmt_tx_compl_bundle_event_fixed_param);
    let mut num_reports: u32 = 0 as u32;
    let mut desc_ids: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut status: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut buf_len: u32 = 0 as u32;
    let mut excess_data: bool = ((0 as i32)) != 0;
    param_buf = ((buf) as *mut WMI_MGMT_TX_BUNDLE_COMPLETION_EVENTID_param_tlvs);
    if (((!(!(param_buf).is_null()))) || ((!(!(wma_handle).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mgmt Tx completion event\0".as_ptr()) as *const u8), ((b"wma_mgmt_tx_bundle_completion_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    cmpl_params = (*(param_buf)).fixed_param;
    num_reports = (*(cmpl_params)).num_reports;
    desc_ids = (*(param_buf)).desc_ids;
    status = (*(param_buf)).status;
    if (((((*(cmpl_params)).num_reports) as u64)) > ((192 as u64))) {
        excess_data = ((1 as i32)) != 0;
    } else {
        buf_len = (((((((*(cmpl_params)).num_reports) as u64)).wrapping_mul((8 as u64)))) as u32);
    }
    if (((((excess_data) as i32)) != 0) || ((((8u64)) > ((((((((1536 as i32)) as u32)).wrapping_sub(buf_len))) as u64))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess wmi buffer: num_reports %d\0".as_ptr()) as *const u8), ((b"wma_mgmt_tx_bundle_completion_handler\0".as_ptr()) as *const u8), (*(cmpl_params)).num_reports);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(cmpl_params)).num_reports) > ((*(param_buf)).num_desc_ids))) || ((((*(cmpl_params)).num_reports) > ((*(param_buf)).num_status)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid num_reports %d, num_desc_ids %d, num_status %d\0".as_ptr()) as *const u8), ((b"wma_mgmt_tx_bundle_completion_handler\0".as_ptr()) as *const u8), (*(cmpl_params)).num_reports, (*(param_buf)).num_desc_ids, (*(param_buf)).num_status);
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_reports))) { break '__kf_loop_1; }
            if (((((ucfg_pkt_capture_get_pktcap_mode((*(wma_handle)).psoc)) & ((((1 as i32)) as u32)))) != 0) && (!((*(param_buf)).mgmt_hdr).is_null())) {
                let mut params: mgmt_offload_event_params = { let mut __init: mgmt_offload_event_params = core::mem::zeroed();
__init.tsf_l32 = (0 as u32);
__init };
                wma_extract_mgmt_offload_event_params((((&raw mut (params))) as *mut mgmt_offload_event_params), (((((*(param_buf)).mgmt_hdr).wrapping_offset((i) as isize))) as *mut wmi_mgmt_hdr));
                ucfg_pkt_capture_mgmt_tx_completion((*(wma_handle)).pdev, (*(desc_ids).wrapping_offset((i) as isize)), (*(status).wrapping_offset((i) as isize)), (((&raw mut (params))) as *mut mgmt_offload_event_params));
            }
            wma_process_mgmt_tx_completion(wma_handle, (*(desc_ids).wrapping_offset((i) as isize)), (*(status).wrapping_offset((i) as isize)), (((255 as i32)) as u32), (0 as i32));
        }
    }
    return (0 as i32);
}

// source line 3352
unsafe extern "C" fn wma_update_peer_phymode(mut pdev: *mut wlan_objmgr_pdev, mut peer: *mut wlan_objmgr_peer, mut old_ch_width: u32, mut new_ch_width: u32, mut peer_phymode: *mut u32) -> u32 {
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut nw_type: u32 = 0 as u32;
    let mut old_phymode: u32 = 0 as u32;
    let mut peer_type: u32 = 0 as u32;
    if (((((!(!(pdev).is_null()))) || ((!(!(peer).is_null()))))) || ((!(!(peer_phymode).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null param\0".as_ptr()) as *const u8), ((b"wma_update_peer_phymode\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    peer_type = wlan_peer_get_peer_type(peer);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"peer type %d bw old %d new %d\0".as_ptr()) as *const u8), peer_type, old_ch_width, new_ch_width);
    if ((((peer_type) != ((((4 as i32)) as u32)))) && (((peer_type) != ((((5 as i32)) as u32))))) {
        return (((11 as i32)) as u32);
    }
    des_chan = wlan_vdev_mlme_get_des_chan(wlan_peer_get_vdev(peer));
    if (!(wlan_is_valid_dnw(pdev, (((*(des_chan)).ch_freq) as u32), old_ch_width, new_ch_width))) {
        return (((11 as i32)) as u32);
    }
    wlan_peer_obj_lock(peer);
    old_phymode = wlan_peer_get_phymode(peer);
    wlan_peer_obj_unlock(peer);
    if wlan_reg_is_24ghz_ch_freq((((*(des_chan)).ch_freq) as u32)) {
        if (((((*(des_chan)).ch_phymode) == ((((2 as i32)) as u32)))) || (((old_phymode) == ((((2 as i32)) as u32))))) {
            nw_type = (((1 as i32)) as u32);
        } else {
            nw_type = (((2 as i32)) as u32);
        }
    } else {
        nw_type = (0 as u32);
    }
    (*(peer_phymode)) = wma_peer_phymode(nw_type, (((1 as i32)) as u8), (({ let mut mode: u32 = old_phymode;
((((((((((((((mode) == ((((5 as i32)) as u32)))) || (((mode) == ((((6 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((10 as i32)) as u32)))))) as i32) }) as u8), ((new_ch_width) as u8), (({ let mut mode: u32 = old_phymode;
((((((((((((((((((((((mode) == ((((11 as i32)) as u32)))) || (((mode) == ((((12 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((20 as i32)) as u32)))))) as i32) }) as u8), ({ let mut mode: u32 = old_phymode;
((((((((((((((((((((((mode) == ((((21 as i32)) as u32)))) || (((mode) == ((((22 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) as i32) }) != 0, ({ let mut mode: u32 = old_phymode;
((((((((((((((((((((((mode) == ((((31 as i32)) as u32)))) || (((mode) == ((((32 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((37 as i32)) as u32)))))) || (((mode) == ((((38 as i32)) as u32)))))) || (((mode) == ((((39 as i32)) as u32)))))) || (((mode) == ((((40 as i32)) as u32)))))) as i32) }) != 0);
    return (0 as u32);
}

// source line 3410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_update_opmode(mut wma_handle: *mut t_wma_handle, mut update_vht_opmode: *mut tUpdateVHTOpMode) {
    let mut ch_width: u32 = 0 as u32;
    let mut wmi_opmode_chwidth: u32 = 0 as u32;
    let mut pdev_id: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = (*(wma_handle)).psoc;
    let mut peer_phymode: u32 = 0 as u32;
    let mut fw_phymode: u32 = 0 as u32;
    let mut peer_type: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut peer_chwidth: u32 = 0 as u32;
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*(wma_handle)).pdev);
    peer = wlan_objmgr_get_peer(psoc, pdev_id, (((((&raw mut (*(update_vht_opmode)).peer_mac)) as *mut u8)) as *const u8), (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer object invalid\0".as_ptr()) as *const u8), ((b"wma_process_update_opmode\0".as_ptr()) as *const u8));
        return;
    }
    peer_type = wlan_peer_get_peer_type(peer);
    if ((peer_type) == ((((1 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: self peer wrongly used\0".as_ptr()) as *const u8), ((b"wma_process_update_opmode\0".as_ptr()) as *const u8));
        wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
        return;
    }
    wlan_peer_obj_lock(peer);
    peer_phymode = wlan_peer_get_phymode(peer);
    wlan_peer_obj_unlock(peer);
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
    fw_phymode = wmi_host_to_fw_phymode(peer_phymode);
    ch_width = wmi_get_ch_width_from_phy_mode((((*(wma_handle)).wmi_handle) as *mut wmi_unified), fw_phymode);
    wmi_opmode_chwidth = target_if_phy_ch_width_to_wmi_chan_width((*(update_vht_opmode)).chwidth);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"ch_width: %d, fw phymode: %d peer_phymode: %d, op_mode chwidth: %d, wmi opmode chwidth %d\0".as_ptr()) as *const u8), ch_width, fw_phymode, peer_phymode, (*(update_vht_opmode)).chwidth, wmi_opmode_chwidth);
    if ((ch_width) < (wmi_opmode_chwidth)) {
        peer_chwidth = target_if_wmi_chan_width_to_phy_ch_width(ch_width);
        status = wma_update_peer_phymode((*(wma_handle)).pdev, peer, peer_chwidth, (*(update_vht_opmode)).chwidth, (((&raw mut (peer_phymode))) as *mut u32));
        if (((0 as u32)) == (status)) {
            fw_phymode = wmi_host_to_fw_phymode(peer_phymode);
            __qdf_trace_noop((((54 as i32)) as u32), ((b"BW update from 80 to 160MHz, fw_phymode %d\0".as_ptr()) as *const u8), fw_phymode);
        } else {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer bw update %d, self bw %d\0".as_ptr()) as *const u8), ((b"wma_process_update_opmode\0".as_ptr()) as *const u8), (*(update_vht_opmode)).chwidth, ch_width);
            return;
        }
    }
    wma_set_peer_param(((wma_handle) as *mut core::ffi::c_void), (((&raw mut (*(update_vht_opmode)).peer_mac)) as *mut u8), (((4 as i32)) as u32), wmi_opmode_chwidth, (((*(update_vht_opmode)).smesessionId) as u32));
    wma_set_peer_param(((wma_handle) as *mut core::ffi::c_void), (((&raw mut (*(update_vht_opmode)).peer_mac)) as *mut u8), (((13 as i32)) as u32), fw_phymode, (((*(update_vht_opmode)).smesessionId) as u32));
}

// source line 3494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_update_rx_nss(mut wma_handle: *mut t_wma_handle, mut update_rx_nss: *mut tUpdateRxNss) {
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut intr: *mut wma_txrx_node = (((((*(wma_handle)).interfaces).wrapping_offset(((*(update_rx_nss)).smesessionId) as isize))) as *mut wma_txrx_node);
    let mut rx_nss: i32 = (((*(update_rx_nss)).rxNss) as i32);
    let mut num_rf_chains: i32 = 0 as i32;
    tgt_hdl = wlan_psoc_get_tgt_if_handle((*(wma_handle)).psoc);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target psoc info is NULL\0".as_ptr()) as *const u8), ((b"wma_process_update_rx_nss\0".as_ptr()) as *const u8));
        return;
    }
    num_rf_chains = target_if_get_num_rf_chains(tgt_hdl);
    if ((((rx_nss) > (num_rf_chains))) || (((rx_nss) > ((2 as i32))))) {
        rx_nss = (if ((num_rf_chains) < ((2 as i32))) { num_rf_chains } else { (2 as i32) });
    }
    (*(intr)).nss = ((rx_nss) as u8);
    (*(update_rx_nss)).rxNss = ((((rx_nss) as u32)) as u16);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Rx Nss = %d\0".as_ptr()) as *const u8), (((*(update_rx_nss)).rxNss) as i32));
    wma_set_peer_param(((wma_handle) as *mut core::ffi::c_void), (((&raw mut (*(update_rx_nss)).peer_mac)) as *mut u8), (((5 as i32)) as u32), (((*(update_rx_nss)).rxNss) as u32), (((*(update_rx_nss)).smesessionId) as u32));
}

// source line 3530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_update_membership(mut wma_handle: *mut t_wma_handle, mut membership: *mut tUpdateMembership) {
    __qdf_trace_noop((((54 as i32)) as u32), ((b"membership = %x \0".as_ptr()) as *const u8), (*(membership)).membership);
    wma_set_peer_param(((wma_handle) as *mut core::ffi::c_void), (((&raw mut (*(membership)).peer_mac)) as *mut u8), (((7 as i32)) as u32), (*(membership)).membership, (((*(membership)).smesessionId) as u32));
}

// source line 3547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_update_userpos(mut wma_handle: *mut t_wma_handle, mut userpos: *mut tUpdateUserPos) {
    __qdf_trace_noop((((54 as i32)) as u32), ((b"userPos = %x \0".as_ptr()) as *const u8), (*(userpos)).userPos);
    wma_set_peer_param(((wma_handle) as *mut core::ffi::c_void), (((&raw mut (*(userpos)).peer_mac)) as *mut u8), (((8 as i32)) as u32), (*(userpos)).userPos, (((*(userpos)).smesessionId) as u32));
    wma_set_ppsconfig((((*(userpos)).smesessionId) as u8), (((2 as i32)) as u16), (1 as i32));
}

// source line 3563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_cts2self_for_p2p_go(mut wma_handle: *mut core::ffi::c_void, mut cts2self_for_p2p_go: u32) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut wma: *mut t_wma_handle = ((wma_handle) as *mut t_wma_handle);
    let mut pdevparam: pdev_params = core::mem::zeroed::<pdev_params>();
    (pdevparam).param_id = (((78 as i32)) as u32);
    (pdevparam).param_value = cts2self_for_p2p_go;
    ret = ((wmi_unified_pdev_param_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (pdevparam))) as *mut pdev_params), (0 as u8))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to Set CTS2SELF for p2p GO %d\0".as_ptr()) as *const u8), ((b"wma_set_cts2self_for_p2p_go\0".as_ptr()) as *const u8), cts2self_for_p2p_go);
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Successfully Set CTS2SELF for p2p GO %d\0".as_ptr()) as *const u8), cts2self_for_p2p_go);
    return (0 as u32);
}

// source line 3597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_htconfig(mut vdev_id: u8, mut ht_capab: u16, mut value: i32) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_htconfig\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut ret: u32 = (((16 as i32)) as u32);
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    match ((((ht_capab) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((29 as i32)) as u32), ((value) as u32));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((30 as i32)) as u32), ((value) as u32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((31 as i32)) as u32), ((value) as u32));
            break '__kf_sw_1;
        },
        5 | 6 => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ht_capab = %d, value = %d\0".as_ptr()) as *const u8), ((b"wma_set_htconfig\0".as_ptr()) as *const u8), ((ht_capab) as i32), value);
            ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((28 as i32)) as u32), ((value) as u32));
            if ((ret) == ((0 as u32))) {
                (((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).config).shortgi = ((value) as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: INVALID HT CONFIG\0".as_ptr()) as *const u8), ((b"wma_set_htconfig\0".as_ptr()) as *const u8));
        },
    }
    return ret;
}

// source line 3643
unsafe extern "C" fn wma_extract_ccmp_pn(mut ccmp_ptr: *mut u8) -> u64 {
    let mut rsvd: u8 = 0 as u8;
    let mut key: u8 = 0 as u8;
    let mut pn: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut new_pn: u64 = 0 as u64;
    (*((((&raw mut (pn))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*(ccmp_ptr));
    (*((((&raw mut (pn))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((ccmp_ptr).wrapping_offset(((1 as i32)) as isize)));
    rsvd = (*((ccmp_ptr).wrapping_offset(((2 as i32)) as isize)));
    key = (*((ccmp_ptr).wrapping_offset(((3 as i32)) as isize)));
    (*((((&raw mut (pn))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((ccmp_ptr).wrapping_offset(((4 as i32)) as isize)));
    (*((((&raw mut (pn))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((ccmp_ptr).wrapping_offset(((5 as i32)) as isize)));
    (*((((&raw mut (pn))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (*((ccmp_ptr).wrapping_offset(((6 as i32)) as isize)));
    (*((((&raw mut (pn))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (*((ccmp_ptr).wrapping_offset(((7 as i32)) as isize)));
    new_pn = (((((((((((((((*((((&raw mut (pn))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as u64)) << (((40 as i32)) as u32))) | ((((((*((((&raw mut (pn))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as u64)) << (((32 as i32)) as u32))))) | ((((((*((((&raw mut (pn))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u64)) << (((24 as i32)) as u32))))) | ((((((*((((&raw mut (pn))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u64)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (pn))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u64)) << (((8 as i32)) as u32))))) | ((((*((((&raw mut (pn))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u64)));
    return new_pn;
}

// source line 3684
unsafe extern "C" fn wma_is_ccmp_pn_replay_attack(mut wma: *mut t_wma_handle, mut wh: *mut ieee80211_frame, mut ccmp_ptr: *mut u8) -> bool {
    let mut new_pn: u64 = 0 as u64;
    let mut ret: bool = ((0 as i32)) != 0;
    let mut peer_priv: *mut peer_mlme_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mlme_priv_obj);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    new_pn = wma_extract_ccmp_pn(ccmp_ptr);
    peer = wlan_objmgr_get_peer_by_mac((*(wma)).psoc, (((&raw mut (*(wh)).i_addr2)) as *mut u8), (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return ret;
    }
    peer_priv = ((wlan_objmgr_peer_get_comp_private_obj(peer, (0 as u32))) as *mut peer_mlme_priv_obj);
    if (!(!(peer_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
        return ret;
    }
    if ((*(peer_priv)).last_pn_valid) != 0 {
        if ((new_pn) > ((*(peer_priv)).last_pn)) {
            (*(peer_priv)).last_pn = new_pn;
        } else {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PN Replay attack detected\0".as_ptr()) as *const u8), ((b"wma_is_ccmp_pn_replay_attack\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            { let __lp = ((&raw mut (*(peer_priv)).rmf_pn_replays)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            ret = ((1 as i32)) != 0;
        }
    } else {
        (*(peer_priv)).last_pn_valid = (((1 as i32)) as u8);
        (*(peer_priv)).last_pn = new_pn;
    }
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
    return ret;
}

// source line 3735
unsafe extern "C" fn wma_process_bip(mut wma_handle: *mut t_wma_handle, mut iface: *mut wma_txrx_node, mut wh: *mut ieee80211_frame, mut wbuf: *mut sk_buff) -> i32 {
    let mut mmie_size: u16 = 0 as u16;
    let mut efrm: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mgmtcipherset: i32 = 0 as i32;
    let mut key_cipher: u32 = 0 as u32;
    efrm = (qdf_nbuf_data(wbuf)).wrapping_offset((qdf_nbuf_len(wbuf)) as isize);
    mgmtcipherset = wlan_crypto_get_param((*(iface)).vdev, (((3 as i32)) as u32));
    if ((mgmtcipherset) <= ((0 as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key cipher %d\0".as_ptr()) as *const u8), ((b"wma_process_bip\0".as_ptr()) as *const u8), mgmtcipherset);
        return ((22 as i32)).wrapping_neg();
    }
    if (((mgmtcipherset) & ((64 as i32)))) != 0 {
        key_cipher = (((6 as i32)) as u32);
        mmie_size = ((cds_get_mmie_size()) as u16);
    } else {
        if (((mgmtcipherset) & ((2048 as i32)))) != 0 {
            key_cipher = (((11 as i32)) as u32);
            mmie_size = ((cds_get_gmac_mmie_size()) as u16);
        } else {
            if (((mgmtcipherset) & ((4096 as i32)))) != 0 {
                key_cipher = (((12 as i32)) as u32);
                mmie_size = ((cds_get_gmac_mmie_size()) as u16);
            } else {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key cipher %d\0".as_ptr()) as *const u8), ((b"wma_process_bip\0".as_ptr()) as *const u8), mgmtcipherset);
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    if ((((((((((efrm) as usize as isize).wrapping_sub((((wh) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)) < ((((24u64)).wrapping_add(((mmie_size) as u64))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid frame length\0".as_ptr()) as *const u8), ((b"wma_process_bip\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    match ((key_cipher) as i128) {
        6 => '__kf_sw_1: {
            if (!(wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((106 as i32)) as u32)))) {
                if (!(wlan_crypto_is_mmie_valid((*(iface)).vdev, ((wh) as *mut u8), efrm))) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"BC/MC MIC error or MMIE not present, dropping the frame\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        11 | 12 => '__kf_sw_1: {
            if (!(wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((150 as i32)) as u32)))) {
                if (!(wlan_crypto_is_mmie_valid((*(iface)).vdev, ((wh) as *mut u8), efrm))) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"BC/MC GMAC MIC error or MMIE not present, dropping the frame\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key_type %d\0".as_ptr()) as *const u8), ((b"wma_process_bip\0".as_ptr()) as *const u8), key_cipher);
            return ((22 as i32)).wrapping_neg();
        },
    }
    qdf_nbuf_trim_tail(wbuf, ((mmie_size) as u64));
    return (0 as i32);
}

// source line 3815
unsafe extern "C" fn wma_process_rmf_frame(mut wma_handle: *mut t_wma_handle, mut iface: *mut wma_txrx_node, mut wh: *mut ieee80211_frame, mut rx_pkt: *mut cds_pkt_t, mut wbuf: *mut sk_buff) -> i32 {
    let mut orig_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ccmp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mic_len: u8 = 0 as u8;
    let mut hdr_len: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    if ((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((64 as i32)))) != 0 {
        if (((((((((((((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))))) || (((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)))) as i32)) & ((1 as i32)))) != 0)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Encrypted BC/MC frame dropping the frame\0".as_ptr()) as *const u8), ((b"wma_process_rmf_frame\0".as_ptr()) as *const u8));
            cds_pkt_return_packet(rx_pkt);
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(iface)).r#type) == ((((7 as i32)) as u32)))) || ((((*(iface)).r#type) == ((((5 as i32)) as u32))))) {
            key = wlan_crypto_get_key((*(iface)).vdev, (((((&raw mut (*(wh)).i_addr2)) as *mut u8)) as *const u8), (0 as u8));
            hdr_len = (((8 as i32)) as u8);
            if ((!(key).is_null()) && ((((((*(key)).keylen) as i32)) == ((32 as i32))))) {
                mic_len = (((16 as i32)) as u8);
            } else {
                mic_len = (((8 as i32)) as u8);
            }
        } else {
            pdev_id = wlan_objmgr_pdev_get_pdev_id((*(wma_handle)).pdev);
            status = mlme_get_peer_mic_len((*(wma_handle)).psoc, pdev_id, (((&raw mut (*(wh)).i_addr2)) as *mut u8), (((&raw mut (mic_len))) as *mut u8), (((&raw mut (hdr_len))) as *mut u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mic hdr and length\0".as_ptr()) as *const u8), ((b"wma_process_rmf_frame\0".as_ptr()) as *const u8));
                cds_pkt_return_packet(rx_pkt);
                return ((22 as i32)).wrapping_neg();
            }
        }
        if ((qdf_nbuf_len(wbuf)) < ((((((24u64)).wrapping_add(((hdr_len) as u64)))).wrapping_add(((mic_len) as u64))))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Buffer length less than expected %d\0".as_ptr()) as *const u8), ((b"wma_process_rmf_frame\0".as_ptr()) as *const u8), ((qdf_nbuf_len(wbuf)) as i32));
            cds_pkt_return_packet(rx_pkt);
            return ((22 as i32)).wrapping_neg();
        }
        orig_hdr = qdf_nbuf_data(wbuf);
        ccmp = (orig_hdr).wrapping_offset(((24u64)) as isize);
        if wma_is_ccmp_pn_replay_attack(wma_handle, wh, ccmp) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Dropping the frame\0".as_ptr()) as *const u8), ((b"wma_process_rmf_frame\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            cds_pkt_return_packet(rx_pkt);
            return ((22 as i32)).wrapping_neg();
        }
        qdf_mem_move((((orig_hdr).wrapping_offset((((hdr_len) as i32)) as isize)) as *mut core::ffi::c_void), ((wh) as *const core::ffi::c_void), (((24u64)) as u32));
        qdf_nbuf_pull_head(wbuf, ((hdr_len) as u64));
        qdf_nbuf_trim_tail(wbuf, ((mic_len) as u64));
        wh = ((qdf_nbuf_data(wbuf)) as *mut ieee80211_frame);
        ((*(rx_pkt)).pkt_meta).mpdu_hdr_ptr = qdf_nbuf_data(wbuf);
        ((*(rx_pkt)).pkt_meta).mpdu_len = ((qdf_nbuf_len(wbuf)) as u32);
        (*(rx_pkt)).pkt_buf = ((wbuf) as *mut core::ffi::c_void);
        if ((((*(rx_pkt)).pkt_meta).mpdu_len) >= (((*(rx_pkt)).pkt_meta).mpdu_hdr_len)) {
            ((*(rx_pkt)).pkt_meta).mpdu_data_len = ((((*(rx_pkt)).pkt_meta).mpdu_len).wrapping_sub(((*(rx_pkt)).pkt_meta).mpdu_hdr_len));
        } else {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mpdu len %d less than hdr %d, dropping frame\0".as_ptr()) as *const u8), ((b"wma_process_rmf_frame\0".as_ptr()) as *const u8), ((*(rx_pkt)).pkt_meta).mpdu_len, ((*(rx_pkt)).pkt_meta).mpdu_hdr_len);
            cds_pkt_return_packet(rx_pkt);
            return ((22 as i32)).wrapping_neg();
        }
        if ((((*(rx_pkt)).pkt_meta).mpdu_data_len) > ((((2304 as i32)) as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data Len %d greater than max, dropping frame\0".as_ptr()) as *const u8), ((b"wma_process_rmf_frame\0".as_ptr()) as *const u8), ((*(rx_pkt)).pkt_meta).mpdu_data_len);
            cds_pkt_return_packet(rx_pkt);
            return ((22 as i32)).wrapping_neg();
        }
        ((*(rx_pkt)).pkt_meta).mpdu_data_ptr = (((*(rx_pkt)).pkt_meta).mpdu_hdr_ptr).wrapping_offset((((*(rx_pkt)).pkt_meta).mpdu_hdr_len) as isize);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"BSSID: %pM tsf_delta: %u\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8), ((*(rx_pkt)).pkt_meta).tsf_delta);
    } else {
        if (((((((((((((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))))) || (((((((*((((&raw mut (*(wh)).i_addr1)) as *mut u8)))) as i32)) & ((1 as i32)))) != 0)) {
            if (((0 as i32)) != (wma_process_bip(wma_handle, iface, wh, wbuf))) {
                cds_pkt_return_packet(rx_pkt);
                return ((22 as i32)).wrapping_neg();
            }
        } else {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Rx unprotected unicast mgmt frame\0".as_ptr()) as *const u8), ((b"wma_process_rmf_frame\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            ((*(rx_pkt)).pkt_meta).dpuFeedback = (((15 as i32)) as u8);
        }
    }
    return (0 as i32);
}

// source line 3941
unsafe extern "C" fn wma_get_peer_pmf_status(mut wma: *mut t_wma_handle, mut peer_mac: *mut u8) -> bool {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut is_pmf_enabled: bool = false;
    if (!(!(peer_mac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer_mac is NULL\0".as_ptr()) as *const u8), ((b"wma_get_peer_pmf_status\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    peer = wlan_objmgr_get_peer((*(wma)).psoc, wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev), ((peer_mac) as *const u8), (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Peer of peer_mac %pM not found\0".as_ptr()) as *const u8), peer_mac);
        return ((0 as i32)) != 0;
    }
    is_pmf_enabled = mlme_get_peer_pmf_status(peer);
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"get is_pmf_enabled %d for %pM\0".as_ptr()) as *const u8), ((is_pmf_enabled) as i32), peer_mac);
    return is_pmf_enabled;
}

// source line 3981
unsafe extern "C" fn wma_check_and_process_rmf_frame(mut wma_handle: *mut t_wma_handle, mut vdev_id: u8, mut wh: *mut *mut ieee80211_frame, mut rx_pkt: *mut cds_pkt_t, mut buf: *mut sk_buff) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut hdr: *mut ieee80211_frame = (*(wh));
    iface = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    if (((((((*(iface)).r#type) != ((((7 as i32)) as u32)))) && ((((*(iface)).r#type) != ((((5 as i32)) as u32)))))) && ((!(((*(iface)).rmfEnabled) != 0)))) {
        return (0 as i32);
    }
    if (((((((((qdf_is_macaddr_group((((((&raw mut (*(hdr)).i_addr1)) as *mut u8)) as *mut qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_broadcast((((((((&raw mut (*(hdr)).i_addr1)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0))) || ((((wma_get_peer_pmf_status(wma_handle, (((&raw mut (*(hdr)).i_addr2)) as *mut u8))) as i32)) != 0))) || ((((((((*(iface)).r#type) == ((((7 as i32)) as u32)))) || ((((*(iface)).r#type) == ((((5 as i32)) as u32)))))) && (((((((*((((&raw mut (*(hdr)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((64 as i32)))) != 0)))) {
        status = wma_process_rmf_frame(wma_handle, iface, hdr, rx_pkt, buf);
        if (status) != 0 {
            return status;
        }
        (*(wh)) = ((qdf_nbuf_data(buf)) as *mut ieee80211_frame);
    }
    return (0 as i32);
}

// source line 4028
unsafe extern "C" fn wma_is_pkt_drop_candidate(mut wma_handle: *mut t_wma_handle, mut peer_addr: *mut u8, mut bssid: *mut u8, mut subtype: u8) -> bool {
    let mut should_drop: bool = false;
    let mut nan_addr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    '__lbl_end: {
        should_drop = ((0 as i32)) != 0;
        nan_addr = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((80 as i32)) as u8);
__init[1] = (((111 as i32)) as u8);
__init[2] = (((154 as i32)) as u8);
__init[3] = (((1 as i32)) as u8);
__init[4] = (0 as u8);
__init[5] = (0 as u8);
__init };
        if ((((((subtype) as i32)) == ((128 as i32)))) && ((!((qdf_mem_cmp((((((&raw mut (nan_addr))) as *mut u8)) as *const core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)))) {
            should_drop = ((1 as i32)) != 0;
            break '__lbl_end;
        }
    } // label: end
    return should_drop;
    false
}

// source line 4047
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_form_rx_packet(mut buf: *mut sk_buff, mut mgmt_rx_params: *mut mgmt_rx_event_params, mut rx_pkt: *mut cds_pkt_t) -> i32 {
    let mut vdev_id: u8 = (((255 as i32)) as u8);
    let mut wh: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut mgt_type: u8 = 0 as u8;
    let mut mgt_subtype: u8 = 0 as u8;
    let mut status: i32 = 0 as i32;
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_form_rx_packet\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    static mut limit_prints_invalid_len: u8 = (((15 as i32)) as u8);
    static mut limit_prints_load_unload: u8 = (((15 as i32)) as u8);
    static mut limit_prints_recovery: u8 = (((15 as i32)) as u8);
    if (!(!(wma_handle).is_null())) {
        qdf_nbuf_free(buf);
        __qdf_mem_free(((rx_pkt) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(mgmt_rx_params).is_null())) {
        { let __old = limit_prints_invalid_len; let __nv = (__old).wrapping_add(1); limit_prints_invalid_len = __nv; __old };
        if ((((limit_prints_invalid_len) as i32)) == ((16 as i32))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"mgmt rx params is NULL\0".as_ptr()) as *const u8));
            limit_prints_invalid_len = (0 as u8);
        }
        qdf_nbuf_free(buf);
        __qdf_mem_free(((rx_pkt) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    if cds_is_load_or_unload_in_progress() {
        { let __old = limit_prints_load_unload; let __nv = (__old).wrapping_add(1); limit_prints_load_unload = __nv; __old };
        if ((((limit_prints_load_unload) as i32)) == ((16 as i32))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Load/Unload in progress\0".as_ptr()) as *const u8));
            limit_prints_load_unload = (0 as u8);
        }
        qdf_nbuf_free(buf);
        __qdf_mem_free(((rx_pkt) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    if cds_is_driver_recovering() {
        { let __old = limit_prints_recovery; let __nv = (__old).wrapping_add(1); limit_prints_recovery = __nv; __old };
        if ((((limit_prints_recovery) as i32)) == ((16 as i32))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Recovery in progress\0".as_ptr()) as *const u8));
            limit_prints_recovery = (0 as u8);
        }
        qdf_nbuf_free(buf);
        __qdf_mem_free(((rx_pkt) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    if cds_is_driver_in_bad_state() {
        { let __old = limit_prints_recovery; let __nv = (__old).wrapping_add(1); limit_prints_recovery = __nv; __old };
        if ((((limit_prints_recovery) as i32)) == ((16 as i32))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Driver in bad state\0".as_ptr()) as *const u8));
            limit_prints_recovery = (0 as u8);
        }
        qdf_nbuf_free(buf);
        __qdf_mem_free(((rx_pkt) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    ((*(rx_pkt)).pkt_meta).frequency = (*(mgmt_rx_params)).chan_freq;
    ((*(rx_pkt)).pkt_meta).scan_src = (((*(mgmt_rx_params)).flags) as u8);
    ((*(rx_pkt)).pkt_meta).rssi = (((*(mgmt_rx_params)).snr).wrapping_add(((((96 as i32)).wrapping_neg()) as u32)));
    ((*(rx_pkt)).pkt_meta).snr = (((*(mgmt_rx_params)).snr) as u8);
    if (((*(mgmt_rx_params)).rssi) != ((0 as i32))) {
        ((*(rx_pkt)).pkt_meta).rssi_raw = (((*(mgmt_rx_params)).rssi) as u32);
    } else {
        ((*(rx_pkt)).pkt_meta).rssi_raw = ((*(rx_pkt)).pkt_meta).rssi;
    }
    ((*(rx_pkt)).pkt_meta).timestamp = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)) as u32);
    ((*(rx_pkt)).pkt_meta).mpdu_hdr_len = (((24u64)) as u32);
    ((*(rx_pkt)).pkt_meta).mpdu_len = (*(mgmt_rx_params)).buf_len;
    if (((*(mgmt_rx_params)).buf_len) < (((*(rx_pkt)).pkt_meta).mpdu_hdr_len)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MPDU Len %d lesser than header len %d\0".as_ptr()) as *const u8), ((b"wma_form_rx_packet\0".as_ptr()) as *const u8), (*(mgmt_rx_params)).buf_len, ((*(rx_pkt)).pkt_meta).mpdu_hdr_len);
        qdf_nbuf_free(buf);
        __qdf_mem_free(((rx_pkt) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    ((*(rx_pkt)).pkt_meta).mpdu_data_len = (((*(mgmt_rx_params)).buf_len).wrapping_sub(((*(rx_pkt)).pkt_meta).mpdu_hdr_len));
    packetmeta::__bf_set_roamCandidateInd((((&raw mut (*(rx_pkt)).pkt_meta)) as *mut packetmeta), (0 as u8));
    wh = ((qdf_nbuf_data(buf)) as *mut ieee80211_frame);
    if ((((*(rx_pkt)).pkt_meta).mpdu_data_len) > ((((2304 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data Len %d greater than max, dropping frame from %pM\0".as_ptr()) as *const u8), ((b"wma_form_rx_packet\0".as_ptr()) as *const u8), ((*(rx_pkt)).pkt_meta).mpdu_data_len, (((&raw mut (*(wh)).i_addr3)) as *mut u8));
        qdf_nbuf_free(buf);
        __qdf_mem_free(((rx_pkt) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    ((*(rx_pkt)).pkt_meta).mpdu_hdr_ptr = qdf_nbuf_data(buf);
    ((*(rx_pkt)).pkt_meta).mpdu_data_ptr = (((*(rx_pkt)).pkt_meta).mpdu_hdr_ptr).wrapping_offset((((*(rx_pkt)).pkt_meta).mpdu_hdr_len) as isize);
    ((*(rx_pkt)).pkt_meta).tsf_delta = (*(mgmt_rx_params)).tsf_delta;
    (*(rx_pkt)).pkt_buf = ((buf) as *mut core::ffi::c_void);
    ((*(rx_pkt)).pkt_meta).pkt_qdf_buf = ((buf) as *mut core::ffi::c_void);
    mgt_type = (((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((12 as i32)))) as u8);
    mgt_subtype = (((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) as u8);
    if ((((((mgt_type) as i32)) == ((0 as i32)))) && (((((((((mgt_subtype) as i32)) == ((160 as i32)))) || (((((mgt_subtype) as i32)) == ((192 as i32)))))) || (((((mgt_subtype) as i32)) == ((208 as i32))))))) {
        if ((wma_find_vdev_id_by_bssid(wma_handle, (((&raw mut (*(wh)).i_addr3)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8))) == ((0 as u32))) {
            status = wma_check_and_process_rmf_frame(wma_handle, vdev_id, (((&raw mut (wh))) as *mut *mut ieee80211_frame), rx_pkt, buf);
            if (status) != 0 {
                return status;
            }
        } else {
            if ((wma_find_vdev_id_by_addr(wma_handle, (((&raw mut (*(wh)).i_addr1)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8))) == ((0 as u32))) {
                status = wma_check_and_process_rmf_frame(wma_handle, vdev_id, (((&raw mut (wh))) as *mut *mut ieee80211_frame), rx_pkt, buf);
                if (status) != 0 {
                    return status;
                }
            } else {
                if ((((mgt_subtype) as i32)) == ((208 as i32))) {
                    vdev_id = wlan_nan_get_vdev_id_from_bssid((*(wma_handle)).pdev, (((&raw mut (*(wh)).i_addr3)) as *mut u8), (((43 as i32)) as u32));
                    if ((((vdev_id) as i32)) != ((255 as i32))) {
                        status = wma_check_and_process_rmf_frame(wma_handle, vdev_id, (((&raw mut (wh))) as *mut *mut ieee80211_frame), rx_pkt, buf);
                        if (status) != 0 {
                            return status;
                        }
                    }
                }
            }
        }
    }
    ((*(rx_pkt)).pkt_meta).session_id = (((if ((((vdev_id) as i32)) == ((255 as i32))) { (0 as i32) } else { ((vdev_id) as i32) })) as u8);
    if ((((((mgt_type) as i32)) == ((0 as i32)))) && (((((((mgt_subtype) as i32)) == ((128 as i32)))) || (((((mgt_subtype) as i32)) == ((80 as i32))))))) {
        if (((((*(mgmt_rx_params)).buf_len) as u64)) <= ((36 as u64))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Dropping frame from %pM\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8));
            cds_pkt_return_packet(rx_pkt);
            return ((22 as i32)).wrapping_neg();
        }
    }
    if wma_is_pkt_drop_candidate(wma_handle, (((&raw mut (*(wh)).i_addr2)) as *mut u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8), mgt_subtype) {
        cds_pkt_return_packet(rx_pkt);
        return ((22 as i32)).wrapping_neg();
    }
    wma_mgmt_pktdump_rx_handler(mgmt_rx_params, rx_pkt, wma_handle, mgt_type, mgt_subtype);
    return (0 as i32);
}

// source line 4285
unsafe extern "C" fn wma_mem_endianness_based_copy(mut dst: *mut u8, mut src: *mut u8, mut size: u32) {
    qdf_mem_copy(((dst) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), size);
}

// source line 4301
unsafe extern "C" fn wma_mgmt_rx_process(mut handle: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut mgmt_rx_params: *mut mgmt_rx_event_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_event_params);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut bufp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    if (__wma_validate_handle(wma_handle, ((b"wma_mgmt_rx_process\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    mgmt_rx_params = ((__qdf_mem_malloc((296u64), ((b"wma_mgmt_rx_process\0".as_ptr()) as *const u8), (((4314 as i32)) as u32))) as *mut mgmt_rx_event_params);
    if (!(!(mgmt_rx_params).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if ((wmi_extract_mgmt_rx_params((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((data) as *mut core::ffi::c_void), mgmt_rx_params, (((&raw mut (bufp))) as *mut *mut u8))) != ((0 as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of mgmt rx params failed\0".as_ptr()) as *const u8), ((b"wma_mgmt_rx_process\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        __qdf_mem_free(((mgmt_rx_params) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(mgmt_rx_params)).buf_len) > (data_len))) || ((!(((*(mgmt_rx_params)).buf_len) != 0))))) || ((!(!(bufp).is_null())))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid data_len %u, buf_len %u bufp %pK\0".as_ptr()) as *const u8), ((b"wma_mgmt_rx_process\0".as_ptr()) as *const u8), data_len, (*(mgmt_rx_params)).buf_len, bufp);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        __qdf_mem_free(((mgmt_rx_params) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(mgmt_rx_params)).chan_freq) != 0)) {
        (*(mgmt_rx_params)).chan_freq = wlan_reg_legacy_chan_to_freq((*(wma_handle)).pdev, (((*(mgmt_rx_params)).channel) as u8));
    }
    (*(mgmt_rx_params)).pdev_id = (0 as u8);
    (*(mgmt_rx_params)).rx_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    wbuf = qdf_nbuf_alloc_fl((core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device), (({ let mut __y: i32 = (4 as i32);
(({ let __a: u32 = (((((*(mgmt_rx_params)).buf_len).wrapping_add((((100 as i32)) as u32)))).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) }) as u64), (0 as i32), (4 as i32), (0 as i32), ((b"wma_mgmt_rx_process\0".as_ptr()) as *const u8), (((4372 as i32)) as u32));
    if (!(!(wbuf).is_null())) {
        __qdf_mem_free(((mgmt_rx_params) as *mut core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    qdf_nbuf_put_tail(wbuf, (((*(mgmt_rx_params)).buf_len) as u64));
    qdf_nbuf_set_protocol(wbuf, (((22 as i32)) as u16));
    qdf_mem_zero((((qdf_nbuf_data(wbuf)).wrapping_offset(((*(mgmt_rx_params)).buf_len) as isize)) as *mut core::ffi::c_void), (({ let mut __y: i32 = (4 as i32);
(({ let __a: u32 = (((((*(mgmt_rx_params)).buf_len).wrapping_add((((100 as i32)) as u32)))).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) }).wrapping_sub((*(mgmt_rx_params)).buf_len)));
    wma_mem_endianness_based_copy(qdf_nbuf_data(wbuf), bufp, (*(mgmt_rx_params)).buf_len);
    psoc = (*(wma_handle)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ctx is NULL\0".as_ptr()) as *const u8), ((b"wma_mgmt_rx_process\0".as_ptr()) as *const u8));
        qdf_nbuf_free(wbuf);
        __qdf_mem_free(((mgmt_rx_params) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    status = mgmt_txrx_rx_handler(psoc, wbuf, ((mgmt_rx_params) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        __qdf_mem_free(((mgmt_rx_params) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_mem_free(((mgmt_rx_params) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 4417
unsafe extern "C" fn wma_mlo_link_info_sync_rx_process(mut handle: *mut core::ffi::c_void, mut data: *mut u8, mut data_len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut mgmt_mlo_rx_params: *mut mgmt_mlo_link_info_sync_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_mlo_link_info_sync_params);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (__wma_validate_handle(wma_handle, ((b"wma_mlo_link_info_sync_rx_process\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    mgmt_mlo_rx_params = ((__qdf_mem_malloc((208u64), ((b"wma_mlo_link_info_sync_rx_process\0".as_ptr()) as *const u8), (((4427 as i32)) as u32))) as *mut mgmt_mlo_link_info_sync_params);
    if (!(!(mgmt_mlo_rx_params).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    psoc = (*(wma_handle)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc ctx is NULL\0".as_ptr()) as *const u8), ((b"wma_mlo_link_info_sync_rx_process\0".as_ptr()) as *const u8));
        __qdf_mem_free(((mgmt_mlo_rx_params) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    if (wmi_extract_mgmt_rx_ml_cu_params((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((data) as *mut core::ffi::c_void), (((&raw mut (*(mgmt_mlo_rx_params)).cu_params)) as *mut mlo_mgmt_ml_info))) != 0 {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Failed to extract CU Params\0".as_ptr()) as *const u8));
        __qdf_mem_free(((mgmt_mlo_rx_params) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    lim_update_cuflag_bpcc_each_link((((&raw mut (*(mgmt_mlo_rx_params)).cu_params)) as *mut mlo_mgmt_ml_info));
    __qdf_mem_free(((mgmt_mlo_rx_params) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 4461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_de_register_mgmt_frm_client() -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_de_register_mgmt_frm_client\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((29 as i32)) as u32);
    }
    if ((cds_get_conparam()) == ((((5 as i32)) as u32))) {
        return (0 as u32);
    }
    if ((wmi_unified_unregister_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((14 as i32)) as u32))) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Unregister rx mgmt handler with wmi\0".as_ptr()) as *const u8), ((b"wma_de_register_mgmt_frm_client\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((wmi_unified_unregister_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((245 as i32)) as u32))) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Unregister rx mgmt mlo handler\0".as_ptr()) as *const u8), ((b"wma_de_register_mgmt_frm_client\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_register_roaming_callbacks(mut csr_roam_auth_event_handle_cb: Option<unsafe extern "C" fn(*mut mac_context, u8, qdf_mac_addr, u32) -> u32>, mut pe_roam_synch_cb: Option<unsafe extern "C" fn(*mut mac_context, u8, *mut roam_offload_synch_ind, u16, u32) -> u32>, mut pe_disconnect_cb: Option<unsafe extern "C" fn(*mut mac_context, u8, *mut u8, u16, u16) -> u32>, mut pe_roam_set_ie_cb: Option<unsafe extern "C" fn(*mut mac_context, u8, u16, u32) -> u32>) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_register_roaming_callbacks\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(wma)).csr_roam_auth_event_handle_cb = csr_roam_auth_event_handle_cb;
    (*(wma)).pe_roam_synch_cb = pe_roam_synch_cb;
    (*(wma)).pe_disconnect_cb = pe_disconnect_cb;
    (*(wma)).pe_roam_set_ie_cb = pe_roam_set_ie_cb;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Registered roam synch callbacks with WMA successfully\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 4537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_register_mgmt_frm_client() -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_register_mgmt_frm_client\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((29 as i32)) as u32);
    }
    if ((wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((14 as i32)) as u32), Some(wma_mgmt_rx_process), (0 as u8))) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register rx mgmt handler with wmi\0".as_ptr()) as *const u8), ((b"wma_register_mgmt_frm_client\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((245 as i32)) as u32), Some(wma_mlo_link_info_sync_rx_process), (0 as u8))) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register rx mgmt mlo handler with wmi\0".as_ptr()) as *const u8), ((b"wma_register_mgmt_frm_client\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_register_packetdump_callback(mut tx_cb: Option<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>, mut rx_cb: Option<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>) {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_register_packetdump_callback\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return;
    }
    (*(wma_handle)).wma_mgmt_tx_packetdump_cb = tx_cb;
    (*(wma_handle)).wma_mgmt_rx_packetdump_cb = rx_cb;
}

// source line 4598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_deregister_packetdump_callback() {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_deregister_packetdump_callback\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return;
    }
    (*(wma_handle)).wma_mgmt_tx_packetdump_cb = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>::None);
    (*(wma_handle)).wma_mgmt_rx_packetdump_cb = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8, *mut sk_buff, u32, u32)>::None);
}

// source line 4609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mgmt_unified_cmd_send(mut vdev: *mut wlan_objmgr_vdev, mut buf: *mut sk_buff, mut desc_id: u32, mut mgmt_tx_params: *mut core::ffi::c_void) -> u32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = (((4 as i32)) as u32);
    let mut mgmt_params: *mut wmi_mgmt_params = ((mgmt_tx_params) as *mut wmi_mgmt_params);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_mgmt_unified_cmd_send\0".as_ptr()) as *const u8));
    if (!(!(mgmt_params).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mgmt_params ptr passed is NULL\0".as_ptr()) as *const u8), ((b"wma_mgmt_unified_cmd_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(mgmt_params)).desc_id = ((desc_id) as u16);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev ptr passed is NULL\0".as_ptr()) as *const u8), ((b"wma_mgmt_unified_cmd_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_mgmt_unified_cmd_send\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((91 as i32)) as u32)) {
        status = wmi_mgmt_unified_cmd_send((((*(wma_handle)).wmi_handle) as *mut wmi_unified), mgmt_params);
    } else {
        (((((*((((((&raw mut (*(buf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).dev).priv_cb_m).mgmt_desc_id = (*(mgmt_params)).desc_id;
        ret = cdp_mgmt_send_ext(((soc) as *mut cdp_soc_t), (*(mgmt_params)).vdev_id, buf, (*(mgmt_params)).tx_type, (*(mgmt_params)).use_6mbps, (*(mgmt_params)).chanfreq);
        status = qdf_status_from_os_return(ret);
    }
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mgmt tx failed\0".as_ptr()) as *const u8), ((b"wma_mgmt_unified_cmd_send\0".as_ptr()) as *const u8));
        return status;
    }
    return (0 as u32);
}

// source line 4659
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mgmt_nbuf_unmap_cb(mut pdev: *mut wlan_objmgr_pdev, mut buf: *mut sk_buff) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    if (!(!(buf).is_null())) {
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Psoc handle NULL\0".as_ptr()) as *const u8), ((b"wma_mgmt_nbuf_unmap_cb\0".as_ptr()) as *const u8));
        return;
    }
    dev = wlan_psoc_get_qdf_dev(psoc);
    qdf_nbuf_unmap_single(dev, buf, (((1 as i32)) as u32));
}

// source line 4678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mgmt_frame_fill_peer_cb(mut peer: *mut wlan_objmgr_peer, mut buf: *mut sk_buff) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    psoc = wlan_peer_get_psoc(peer);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Psoc handle NULL\0".as_ptr()) as *const u8), ((b"wma_mgmt_frame_fill_peer_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, wlan_peer_get_pdev_id(peer), (((8 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pdev handle NULL\0".as_ptr()) as *const u8), ((b"wma_mgmt_frame_fill_peer_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wma_mgmt_nbuf_unmap_cb(pdev, buf);
    wlan_objmgr_pdev_release_ref(pdev, (((8 as i32)) as u32));
    return (0 as u32);
}

// source line 4704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_edca_pifs_param(mut handle: *mut core::ffi::c_void, mut edca_pifs_param: *mut edca_pifs_vparam) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut status: u32 = wmi_unified_update_edca_pifs_param((((*(wma_handle)).wmi_handle) as *mut wmi_unified), edca_pifs_param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set EDCA/PIFS Parameters\0".as_ptr()) as *const u8), ((b"wma_update_edca_pifs_param\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 4721
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_bss_peer_phy_mode(mut des_chan: *mut wlan_channel, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut bss_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut old_peer_phymode: u32 = 0 as u32;
    let mut new_phymode: u32 = 0 as u32;
    let mut nw_type: u32 = 0 as u32;
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    bss_peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((8 as i32)) as u32));
    if (!(!(bss_peer).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: not able to find bss peer for vdev %d\0".as_ptr()) as *const u8), ((b"wma_update_bss_peer_phy_mode\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    old_peer_phymode = wlan_peer_get_phymode(bss_peer);
    if wlan_reg_is_24ghz_ch_freq((((*(des_chan)).ch_freq) as u32)) {
        if (((((*(des_chan)).ch_phymode) == ((((2 as i32)) as u32)))) || (((old_peer_phymode) == ((((2 as i32)) as u32))))) {
            nw_type = (((1 as i32)) as u32);
        } else {
            nw_type = (((2 as i32)) as u32);
        }
    } else {
        nw_type = (0 as u32);
    }
    new_phymode = wma_peer_phymode(nw_type, (((1 as i32)) as u8), (({ let mut mode: u32 = old_peer_phymode;
((((((((((((((mode) == ((((5 as i32)) as u32)))) || (((mode) == ((((6 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((10 as i32)) as u32)))))) as i32) }) as u8), (((*(des_chan)).ch_width) as u8), (({ let mut mode: u32 = old_peer_phymode;
((((((((((((((((((((((mode) == ((((11 as i32)) as u32)))) || (((mode) == ((((12 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((20 as i32)) as u32)))))) as i32) }) as u8), ({ let mut mode: u32 = old_peer_phymode;
((((((((((((((((((((((mode) == ((((21 as i32)) as u32)))) || (((mode) == ((((22 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) as i32) }) != 0, wma_is_phymode_eht(old_peer_phymode));
    if ((new_phymode) == (old_peer_phymode)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Ignore update, old %d and new %d phymode are same, vdev_id : %d\0".as_ptr()) as *const u8), old_peer_phymode, new_phymode, ((wlan_vdev_get_id(vdev)) as i32));
        wlan_objmgr_peer_release_ref(bss_peer, (((8 as i32)) as u32));
        return (0 as u32);
    }
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: not able to get mlme_obj\0".as_ptr()) as *const u8), ((b"wma_update_bss_peer_phy_mode\0".as_ptr()) as *const u8));
        wlan_objmgr_peer_release_ref(bss_peer, (((8 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    wlan_peer_obj_lock(bss_peer);
    wlan_peer_set_phymode(bss_peer, new_phymode);
    wlan_peer_obj_unlock(bss_peer);
    wlan_objmgr_peer_release_ref(bss_peer, (((8 as i32)) as u32));
    (((*(mlme_obj)).mgmt).generic).phy_mode = wmi_host_to_fw_phymode(new_phymode);
    (*(des_chan)).ch_phymode = new_phymode;
    return (0 as u32);
}

// source line 4783
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_send_ies_for_roam_invoke(mut vdev: *mut wlan_objmgr_vdev, mut dot11_mode: u16) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cm_send_ies_for_roam_invoke\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut op_mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(wma).is_null())) {
        return (((16 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    status = (((*(wma)).pe_roam_set_ie_cb).unwrap_unchecked())((*(wma)).mac_context, vdev_id, dot11_mode, op_mode);
    return status;
}

