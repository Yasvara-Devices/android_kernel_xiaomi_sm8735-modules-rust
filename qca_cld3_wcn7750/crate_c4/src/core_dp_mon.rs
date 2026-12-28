// ===========================================================================
// LAYER 1: Module Core Logic — dp_mon
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.c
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
    pub static mut dp_preamble_type_str: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"preamble OFDMA     \0".as_ptr()) as *const u8);
__init[1] = ((b"preamble CCK       \0".as_ptr()) as *const u8);
__init[2] = ((b"preamble HT        \0".as_ptr()) as *const u8);
__init[3] = ((b"preamble VHT       \0".as_ptr()) as *const u8);
__init[4] = ((b"preamble HE        \0".as_ptr()) as *const u8);
__init[5] = ((b"preamble EHT       \0".as_ptr()) as *const u8);
__init[6] = ((b"preamble NO SUPPORT\0".as_ptr()) as *const u8);
__init } };
    pub static mut dp_reception_type_str: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"reception su        \0".as_ptr()) as *const u8);
__init[1] = ((b"reception mu_mimo   \0".as_ptr()) as *const u8);
__init[2] = ((b"reception ofdma     \0".as_ptr()) as *const u8);
__init[3] = ((b"reception ofdma mimo\0".as_ptr()) as *const u8);
__init } };
    pub static mut dp_mu_dl_ul_str: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"MU DL\0".as_ptr()) as *const u8);
__init[1] = ((b"MU UL\0".as_ptr()) as *const u8);
__init } };
}
use __globals::dp_preamble_type_str;
use __globals::dp_reception_type_str;
use __globals::dp_mu_dl_ul_str;

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_cal_client_attach(mut cal_client_ctx: *mut *mut cdp_cal_client, mut pdev: *mut cdp_pdev, mut osdev: *mut __qdf_device, mut iterate_peer_list: Option<unsafe extern "C" fn(*mut cdp_pdev)>) {
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_cal_client_detach(mut cal_client_ctx: *mut *mut cdp_cal_client) {
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_cal_client_timer_start(mut ctx: *mut core::ffi::c_void) {
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_cal_client_timer_stop(mut ctx: *mut core::ffi::c_void) {
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_cal_client_stats_timer_fn(mut pdev_hdl: *mut core::ffi::c_void) {
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_cal_client_update_peer_stats(mut peer_stats: *mut cdp_peer_stats) {
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_cal_client_update_peer_stats_wifi3(mut stats_intf: *mut cdp_calibr_stats_intf, mut calibr_stats: *mut cdp_calibr_stats) {
}

// source line 218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_reset_monitor_mode(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut special_monitor: u8) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    let mut status: u32 = (0 as u32);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    let mut mac_id: u8 = (0 as u8);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    mon_mac = dp_get_mon_mac(pdev, mac_id);
    qdf_spin_lock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock), ((b"dp_reset_monitor_mode\0".as_ptr()) as *const u8));
    status = dp_reset_monitor_mode_unlock(soc_hdl, pdev_id, special_monitor);
    qdf_spin_unlock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock));
    return status;
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_reset_monitor_mode_unlock(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut special_monitor: u8) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    let mut status: u32 = (0 as u32);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut cdp_ops: *mut cdp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_mon_ops);
    let mut num_dst_rings: u8 = (*((*(soc)).wlan_cfg_ctx)).num_rxdma_dst_rings_per_pdev;
    let mut mac_id: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    cdp_ops = dp_mon_cdp_ops_get(soc);
    if ((!(cdp_ops).is_null()) && (((*(cdp_ops)).soc_config_full_mon_mode).is_some())) {
        (((*(cdp_ops)).soc_config_full_mon_mode).unwrap_unchecked())(((pdev) as *mut cdp_pdev), (0 as u8));
        (*(mon_pdev)).hold_mon_dest_ring = ((0 as i32)) != 0;
        (*(mon_pdev)).is_bkpressure = ((0 as i32)) != 0;
        (*(mon_pdev)).set_reset_mon = ((0 as i32)) != 0;
    }
    if ((*(mon_pdev)).mcopy_mode) != 0 {
    } else {
        if (special_monitor) != 0 {
            dp_monitor_lite_mon_disable_rx(pdev);
        } else {
            if (*(mon_pdev)).undecoded_metadata_capture {
            } else {
                dp_mon_filter_reset_mon_mode(pdev);
            }
        }
    }
    status = dp_mon_filter_update(pdev);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((133 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Failed to reset monitor filters\0".as_ptr()) as *const u8), ((b"dp_reset_monitor_mode_unlock\0".as_ptr()) as *const u8), soc);
    }
    {
        mac_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((((mac_id) as i32)) < (((num_dst_rings) as i32)))) { break '__kf_loop_1; }
            mon_mac = dp_get_mon_mac(pdev, mac_id);
            (*(mon_mac)).mvdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
            (*(mon_mac)).vdev_id = (((255 as i32)) as u8);
        }
    }
    (*(mon_pdev)).monitor_configured = ((0 as i32)) != 0;
    return (0 as u32);
}

// source line 318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_set_mu_sniffer(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut mode: u32) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    if (((!(!(pdev).is_null()))) || ((!(!((*(pdev)).monitor_pdev).is_null())))) {
        return (((16 as i32)) as u32);
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    (*(mon_pdev)).mu_sniffer_enabled = ((mode) as u8);
    return (0 as u32);
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_deliver_tx_mgmt(mut cdp_soc: *mut cdp_soc_t, mut pdev_id: u8, mut nbuf: *mut sk_buff) -> u32 {
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((cdp_soc) as *mut dp_soc), pdev_id);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    dp_deliver_mgmt_frm(pdev, nbuf);
    return (0 as u32);
}

// source line 501
#[inline(always)]
unsafe extern "C" fn dp_reset_scan_spcl_vap_stats(mut vdev: *mut dp_vdev) {
}

// source line 506
#[inline(always)]
unsafe extern "C" fn dp_scan_spcl_vap_stats_attach(mut mon_vdev: *mut dp_mon_vdev) -> u32 {
    return (0 as u32);
}

// source line 512
#[inline(always)]
unsafe extern "C" fn dp_scan_spcl_vap_stats_detach(mut mon_vdev: *mut dp_mon_vdev) {
}

// source line 525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_vdev_set_monitor_mode(mut dp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut special_monitor: u8) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut vdev: *mut dp_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
    let mut status: u32 = 0 as u32;
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut cdp_ops: *mut cdp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_mon_ops);
    let mut mac_id: i8 = 0 as i8;
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    '__lbl_fail: {
        soc = ((dp_soc) as *mut dp_soc);
        vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
        status = (0 as u32);
        mac_id = (((1 as i32)) as i8);
        if (!(!(vdev).is_null())) {
            return (((16 as i32)) as u32);
        }
        pdev = (*(vdev)).pdev;
        if (((!(!(pdev).is_null()))) || ((!(!((*(pdev)).monitor_pdev).is_null())))) {
            dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
            return (((16 as i32)) as u32);
        }
        mon_pdev = (*(pdev)).monitor_pdev;
        '__kf_loop_1: while ((((mac_id) as i32)) >= ((0 as i32))) {
            mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
            (*(mon_mac)).mon_chan_num = (65535 as i32);
            { let __old = mac_id; let __nv = (__old).wrapping_sub(1); mac_id = __nv; __old };
        }
        (*(mon_mac)).mvdev = vdev;
        (*(mon_mac)).vdev_id = (*(vdev)).vdev_id;
        qdf_trace_msg((((63 as i32)) as u32), (((3 as i32)) as u32), ((b"pdev=%pK, pdev_id=%d, soc=%pK vdev=%pK\n\0".as_ptr()) as *const u8), pdev, (((*(pdev)).pdev_id) as i32), (*(pdev)).soc, vdev);
        if (special_monitor) != 0 {
            status = (0 as u32);
            break '__lbl_fail;
        }
        if (*(mon_pdev)).scan_spcl_vap_configured {
            dp_reset_scan_spcl_vap_stats(vdev);
        }
        if (*(mon_pdev)).monitor_configured {
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"monitor vap already created vdev=%pK\n\0".as_ptr()) as *const u8), vdev);
            status = (((1 as i32)) as u32);
            break '__lbl_fail;
        }
        (*(mon_pdev)).monitor_configured = ((1 as i32)) != 0;
        (*(mon_pdev)).phy_ppdu_id_size = hal_rx_get_phy_ppdu_id_size((*(soc)).hal_soc);
        if dp_monitor_lite_mon_is_rx_adv_filter_enable(pdev) {
            status = (0 as u32);
            break '__lbl_fail;
        }
        dp_monitor_lite_mon_disable_rx(pdev);
        cdp_ops = dp_mon_cdp_ops_get(soc);
        if ((!(cdp_ops).is_null()) && (((*(cdp_ops)).soc_config_full_mon_mode).is_some())) {
            (((*(cdp_ops)).soc_config_full_mon_mode).unwrap_unchecked())(((pdev) as *mut cdp_pdev), (((1 as i32)) as u8));
        }
        if (!(dp_mon_mode_local_pkt_capture(soc))) {
            dp_mon_filter_setup_mon_mode(pdev);
            status = dp_mon_filter_update(pdev);
        }
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Failed to reset monitor filters\0".as_ptr()) as *const u8), ((b"dp_vdev_set_monitor_mode\0".as_ptr()) as *const u8), soc);
            dp_mon_filter_reset_mon_mode(pdev);
            (*(mon_pdev)).monitor_configured = ((0 as i32)) != 0;
            (*(mon_mac)).mvdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
            (*(mon_mac)).vdev_id = (((255 as i32)) as u8);
        }
    } // label: fail
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return status;
    0 as u32
}

// source line 784
unsafe extern "C" fn dp_get_mon_vdev_from_pdev_wifi3(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) -> u8 {
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    let mut mac_id: u8 = (0 as u8);
    if core::hint::unlikely((((!(!(pdev).is_null()))) || ((!(!((*(pdev)).monitor_pdev).is_null()))))) {
        return ((((22 as i32)).wrapping_neg()) as u8);
    }
    mon_mac = dp_get_mon_mac(pdev, mac_id);
    if core::hint::unlikely((!(!((*(mon_mac)).mvdev).is_null()))) {
        return ((((22 as i32)).wrapping_neg()) as u8);
    }
    return (*((*(mon_mac)).mvdev)).vdev_id;
}

// source line 821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_htt_ppdu_stats_attach(mut pdev: *mut dp_pdev) -> u32 {
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    (*(mon_pdev)).ppdu_tlv_buf = ((__qdf_mem_malloc((((2048 as i32)) as u64), ((b"dp_htt_ppdu_stats_attach\0".as_ptr()) as *const u8), (((825 as i32)) as u32))) as *mut u32);
    if (!(!((*(mon_pdev)).ppdu_tlv_buf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ppdu_tlv_buf alloc fail\0".as_ptr()) as *const u8), ((b"dp_htt_ppdu_stats_attach\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_htt_ppdu_stats_detach(mut pdev: *mut dp_pdev) {
    let mut ppdu_info: *mut ppdu_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ppdu_info);
    let mut ppdu_info_next: *mut ppdu_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ppdu_info);
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    {
        ppdu_info = (*((((&raw mut (*(mon_pdev)).ppdu_info_list)) as *mut __anon_rec_d1cbc4a17445))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ppdu_info = ppdu_info_next; ppdu_info = __v; __v }; }
            if !(((!(ppdu_info).is_null()) && (({ { let __v: *mut ppdu_info = ((*(ppdu_info)).ppdu_info_list_elem).tqe_next; ppdu_info_next = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
            if (!(!(ppdu_info).is_null())) {
                break '__kf_loop_1;
            }
            {
                if ((((*(ppdu_info)).ppdu_info_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ppdu_info))) {
                    ((*(((*(ppdu_info)).ppdu_info_list_elem).tqe_next)).ppdu_info_list_elem).tqe_prev = ((*(ppdu_info)).ppdu_info_list_elem).tqe_prev;
                } else {
                    (*((((&raw mut (*(mon_pdev)).ppdu_info_list)) as *mut __anon_rec_d1cbc4a17445))).tqh_last = ((*(ppdu_info)).ppdu_info_list_elem).tqe_prev;
                }
                (*(((*(ppdu_info)).ppdu_info_list_elem).tqe_prev)) = ((*(ppdu_info)).ppdu_info_list_elem).tqe_next;
                {
                    ((*(ppdu_info)).ppdu_info_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ppdu_info);
                }
                {
                    ((*(ppdu_info)).ppdu_info_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut ppdu_info);
                }
            }
            { let __lp = ((&raw mut (*(mon_pdev)).list_depth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            {
                if core::hint::unlikely((!(!((*(ppdu_info)).nbuf).is_null()))) {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"ppdu_info->nbuf\0".as_ptr()) as *mut u8), ((b"dp_htt_ppdu_stats_detach\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_mon.c\0".as_ptr()) as *mut u8), (848 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            qdf_nbuf_free((*(ppdu_info)).nbuf);
            __qdf_mem_free(((ppdu_info) as *mut core::ffi::c_void));
        }
    }
    {
        ppdu_info = (*((((&raw mut (*(mon_pdev)).sched_comp_ppdu_list)) as *mut __anon_rec_d1cbc4a55d1c))).tqh_first;
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut ppdu_info = ppdu_info_next; ppdu_info = __v; __v }; }
            if !(((!(ppdu_info).is_null()) && (({ { let __v: *mut ppdu_info = ((*(ppdu_info)).ppdu_info_list_elem).tqe_next; ppdu_info_next = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_2; }
            if (!(!(ppdu_info).is_null())) {
                break '__kf_loop_2;
            }
            {
                if ((((*(ppdu_info)).ppdu_info_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ppdu_info))) {
                    ((*(((*(ppdu_info)).ppdu_info_list_elem).tqe_next)).ppdu_info_list_elem).tqe_prev = ((*(ppdu_info)).ppdu_info_list_elem).tqe_prev;
                } else {
                    (*((((&raw mut (*(mon_pdev)).sched_comp_ppdu_list)) as *mut __anon_rec_d1cbc4a55d1c))).tqh_last = ((*(ppdu_info)).ppdu_info_list_elem).tqe_prev;
                }
                (*(((*(ppdu_info)).ppdu_info_list_elem).tqe_prev)) = ((*(ppdu_info)).ppdu_info_list_elem).tqe_next;
                {
                    ((*(ppdu_info)).ppdu_info_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ppdu_info);
                }
                {
                    ((*(ppdu_info)).ppdu_info_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut ppdu_info);
                }
            }
            { let __lp = ((&raw mut (*(mon_pdev)).sched_comp_list_depth)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            {
                if core::hint::unlikely((!(!((*(ppdu_info)).nbuf).is_null()))) {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"ppdu_info->nbuf\0".as_ptr()) as *mut u8), ((b"dp_htt_ppdu_stats_detach\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_mon.c\0".as_ptr()) as *mut u8), (860 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            qdf_nbuf_free((*(ppdu_info)).nbuf);
            __qdf_mem_free(((ppdu_info) as *mut core::ffi::c_void));
        }
    }
    if !((*(mon_pdev)).ppdu_tlv_buf).is_null() {
        __qdf_mem_free((((*(mon_pdev)).ppdu_tlv_buf) as *mut core::ffi::c_void));
    }
}

// source line 869
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_get_rx_mon_stats(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut stats: *mut cdp_pdev_mon_stats) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(soc, pdev_id);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    let mut mac_id: u8 = (0 as u8);
    if (!(!(pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(!((*(pdev)).monitor_pdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    mon_mac = dp_get_mon_mac(pdev, mac_id);
    qdf_mem_copy(((stats) as *mut core::ffi::c_void), (((((&raw mut (*(mon_mac)).rx_mon_stats)) as *mut cdp_pdev_mon_stats)) as *const core::ffi::c_void), (((3052u64)) as u32));
    return (0 as u32);
}

// source line 918
#[inline(always)]
unsafe extern "C" fn dp_pdev_get_undecoded_capture_stats(mut mon_pdev: *mut dp_mon_pdev, mut rx_mon_stats: *mut cdp_pdev_mon_stats) {
}

// source line 950
#[inline(always)]
unsafe extern "C" fn dp_print_pdev_mpdu_fcs_ok_cnt(mut rx_mon_sts: *mut cdp_pdev_mon_stats, mut pkt_t: u32, mut rx_t: u32, mut dl_ul: u32, mut user: u32) {
    DP_PRINT_STATS(((b"%s, %s, %s, user=%d, mpdu_fcs_ok=%d\0".as_ptr()) as *const u8), (*((((&raw mut (dp_preamble_type_str))) as *mut *const u8)).wrapping_offset((pkt_t) as isize)), (*((((&raw mut (dp_reception_type_str))) as *mut *const u8)).wrapping_offset((rx_t) as isize)), (*((((&raw mut (dp_mu_dl_ul_str))) as *mut *const u8)).wrapping_offset((dl_ul) as isize)), user, (*((((((((((((((((&raw mut (*(rx_mon_sts)).mpdu_cnt_fcs_ok)) as *mut [[[u32; 4]; 2]; 4])).wrapping_offset((pkt_t) as isize))) as *mut [[u32; 4]; 2])).wrapping_offset((rx_t) as isize))) as *mut [u32; 4])).wrapping_offset((dl_ul) as isize))) as *mut u32)).wrapping_offset((user) as isize)));
}

// source line 963
#[inline(always)]
unsafe extern "C" fn dp_print_pdev_mpdu_fcs_err_cnt(mut rx_mon_sts: *mut cdp_pdev_mon_stats, mut pkt_t: u32, mut rx_t: u32, mut dl_ul: u32, mut user: u32) {
    DP_PRINT_STATS(((b"%s, %s, %s, user=%d, mpdu_fcs_err=%d\0".as_ptr()) as *const u8), (*((((&raw mut (dp_preamble_type_str))) as *mut *const u8)).wrapping_offset((pkt_t) as isize)), (*((((&raw mut (dp_reception_type_str))) as *mut *const u8)).wrapping_offset((rx_t) as isize)), (*((((&raw mut (dp_mu_dl_ul_str))) as *mut *const u8)).wrapping_offset((dl_ul) as isize)), user, (*((((((((((((((((&raw mut (*(rx_mon_sts)).mpdu_cnt_fcs_err)) as *mut [[[u32; 4]; 2]; 4])).wrapping_offset((pkt_t) as isize))) as *mut [[u32; 4]; 2])).wrapping_offset((rx_t) as isize))) as *mut [u32; 4])).wrapping_offset((dl_ul) as isize))) as *mut u32)).wrapping_offset((user) as isize)));
}

// source line 976
#[inline(always)]
unsafe extern "C" fn dp_print_pdev_mpdu_cnt(mut rx_mon_sts: *mut cdp_pdev_mon_stats, mut pkt_t: u32, mut rx_t: u32, mut dl_ul: u32, mut user: u32) {
    if ((*((((((((((((((((&raw mut (*(rx_mon_sts)).mpdu_cnt_fcs_ok)) as *mut [[[u32; 4]; 2]; 4])).wrapping_offset((pkt_t) as isize))) as *mut [[u32; 4]; 2])).wrapping_offset((rx_t) as isize))) as *mut [u32; 4])).wrapping_offset((dl_ul) as isize))) as *mut u32)).wrapping_offset((user) as isize))) != 0 {
        dp_print_pdev_mpdu_fcs_ok_cnt(rx_mon_sts, pkt_t, rx_t, dl_ul, user);
    }
    if ((*((((((((((((((((&raw mut (*(rx_mon_sts)).mpdu_cnt_fcs_err)) as *mut [[[u32; 4]; 2]; 4])).wrapping_offset((pkt_t) as isize))) as *mut [[u32; 4]; 2])).wrapping_offset((rx_t) as isize))) as *mut [u32; 4])).wrapping_offset((dl_ul) as isize))) as *mut u32)).wrapping_offset((user) as isize))) != 0 {
        dp_print_pdev_mpdu_fcs_err_cnt(rx_mon_sts, pkt_t, rx_t, dl_ul, user);
    }
}

// source line 990
#[inline(always)]
unsafe extern "C" fn dp_print_pdev_mpdu_user(mut rx_mon_sts: *mut cdp_pdev_mon_stats, mut pkt_t: u32, mut rx_t: u32, mut dl_ul: u32) {
    let mut user: u32 = 0 as u32;
    {
        user = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = user; let __nv = (__old).wrapping_add(1); user = __nv; __old }; }
            if !(((user) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            dp_print_pdev_mpdu_cnt(rx_mon_sts, pkt_t, rx_t, dl_ul, user);
        }
    }
}

// source line 1002
#[inline(always)]
unsafe extern "C" fn dp_print_pdev_mpdu_dl_ul(mut rx_mon_sts: *mut cdp_pdev_mon_stats, mut pkt_t: u32, mut rx_t: u32) {
    let mut dl_ul: u32 = 0 as u32;
    {
        dl_ul = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dl_ul; let __nv = (__old).wrapping_add(1); dl_ul = __nv; __old }; }
            if !(((dl_ul) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            dp_print_pdev_mpdu_user(rx_mon_sts, pkt_t, rx_t, dl_ul);
        }
    }
}

// source line 1013
#[inline(always)]
unsafe extern "C" fn dp_print_pdev_mpdu_rx_type(mut rx_mon_sts: *mut cdp_pdev_mon_stats, mut pkt_t: u32) {
    let mut rx_t: u32 = 0 as u32;
    {
        rx_t = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rx_t; let __nv = (__old).wrapping_add(1); rx_t = __nv; __old }; }
            if !(((rx_t) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            dp_print_pdev_mpdu_dl_ul(rx_mon_sts, pkt_t, rx_t);
        }
    }
}

// source line 1023
#[inline(always)]
unsafe extern "C" fn dp_print_pdev_mpdu_pkt_type(mut rx_mon_sts: *mut cdp_pdev_mon_stats) {
    let mut pkt_t: u32 = 0 as u32;
    {
        pkt_t = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pkt_t; let __nv = (__old).wrapping_add(1); pkt_t = __nv; __old }; }
            if !(((pkt_t) < ((((7 as i32)) as u32)))) { break '__kf_loop_1; }
            dp_print_pdev_mpdu_rx_type(rx_mon_sts, pkt_t);
        }
    }
}

// source line 1032
#[inline(always)]
unsafe extern "C" fn print_ppdu_eht_type_mode(mut rx_mon_stats: *mut cdp_pdev_mon_stats, mut ppdu_type_mode: u32, mut dl_ul: u32) {
    DP_PRINT_STATS(((b"type_mode=%d, dl_ul=%d, cnt=%d\0".as_ptr()) as *const u8), ppdu_type_mode, dl_ul, (*((((((((&raw mut (*(rx_mon_stats)).ppdu_eht_type_mode)) as *mut [u32; 2])).wrapping_offset((ppdu_type_mode) as isize))) as *mut u32)).wrapping_offset((dl_ul) as isize)));
}

// source line 1044
#[inline(always)]
unsafe extern "C" fn print_ppdu_eth_type_mode_dl_ul(mut rx_mon_stats: *mut cdp_pdev_mon_stats, mut ppdu_type_mode: u32) {
    let mut dl_ul: u32 = 0 as u32;
    {
        dl_ul = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dl_ul; let __nv = (__old).wrapping_add(1); dl_ul = __nv; __old }; }
            if !(((dl_ul) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((*((((((((&raw mut (*(rx_mon_stats)).ppdu_eht_type_mode)) as *mut [u32; 2])).wrapping_offset((ppdu_type_mode) as isize))) as *mut u32)).wrapping_offset((dl_ul) as isize))) != 0 {
                print_ppdu_eht_type_mode(rx_mon_stats, ppdu_type_mode, dl_ul);
            }
        }
    }
}

// source line 1059
#[inline(always)]
unsafe extern "C" fn dp_print_pdev_eht_ppdu_cnt(mut mon_mac: *mut dp_mon_mac) {
    let mut rx_mon_stats: *mut cdp_pdev_mon_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_pdev_mon_stats);
    let mut ppdu_type_mode: u32 = 0 as u32;
    rx_mon_stats = (((&raw mut (*(mon_mac)).rx_mon_stats)) as *mut cdp_pdev_mon_stats);
    DP_PRINT_STATS(((b"Monitor EHT PPDU  Count\0".as_ptr()) as *const u8));
    {
        ppdu_type_mode = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ppdu_type_mode; let __nv = (__old).wrapping_add(1); ppdu_type_mode = __nv; __old }; }
            if !(((ppdu_type_mode) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            print_ppdu_eth_type_mode_dl_ul(rx_mon_stats, ppdu_type_mode);
        }
    }
}

// source line 1074
#[inline(always)]
unsafe extern "C" fn dp_print_pdev_mpdu_stats(mut mon_mac: *mut dp_mon_mac) {
    let mut rx_mon_stats: *mut cdp_pdev_mon_stats = (((&raw mut (*(mon_mac)).rx_mon_stats)) as *mut cdp_pdev_mon_stats);
    DP_PRINT_STATS(((b"Monitor MPDU Count\0".as_ptr()) as *const u8));
    dp_print_pdev_mpdu_pkt_type(rx_mon_stats);
}

// source line 1084
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_pdev_rx_mon_stats(mut pdev: *mut dp_pdev) {
    let mut rx_mon_stats: *mut cdp_pdev_mon_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_pdev_mon_stats);
    let mut stat_ring_ppdu_ids: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut dest_ring_ppdu_ids: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    let mut mac_id: u8 = (0 as u8);
    let mut num_rxdma_dst_rings: u8 = (*((*((*(pdev)).soc)).wlan_cfg_ctx)).num_rxdma_dst_rings_per_pdev;
    {
        mac_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((((mac_id) as i32)) < (((num_rxdma_dst_rings) as i32)))) { break '__kf_loop_1; }
            mon_mac = dp_get_mon_mac(pdev, mac_id);
            rx_mon_stats = (((&raw mut (*(mon_mac)).rx_mon_stats)) as *mut cdp_pdev_mon_stats);
            DP_PRINT_STATS(((b"MAC %u PDEV Rx Monitor Stats:\n\0".as_ptr()) as *const u8), ((mac_id) as i32));
            DP_PRINT_STATS(((b"status_ppdu_compl_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).status_ppdu_compl);
            DP_PRINT_STATS(((b"status_ppdu_start_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).status_ppdu_start);
            DP_PRINT_STATS(((b"status_ppdu_end_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).status_ppdu_end);
            DP_PRINT_STATS(((b"status_ppdu_start_mis_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).status_ppdu_start_mis);
            DP_PRINT_STATS(((b"status_ppdu_end_mis_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).status_ppdu_end_mis);
            DP_PRINT_STATS(((b"start_user_info_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).start_user_info_cnt);
            DP_PRINT_STATS(((b"end_user_stats_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).end_user_stats_cnt);
            DP_PRINT_STATS(((b"status_ppdu_done_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).status_ppdu_done);
            DP_PRINT_STATS(((b"dest_ppdu_done_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).dest_ppdu_done);
            DP_PRINT_STATS(((b"dest_mpdu_done_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).dest_mpdu_done);
            DP_PRINT_STATS(((b"tlv_tag_status_err_cnt = %u\0".as_ptr()) as *const u8), (*(rx_mon_stats)).tlv_tag_status_err);
            DP_PRINT_STATS(((b"mon status DMA not done WAR count= %u\0".as_ptr()) as *const u8), (*(rx_mon_stats)).status_buf_done_war);
            DP_PRINT_STATS(((b"dest_mpdu_drop_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).dest_mpdu_drop);
            DP_PRINT_STATS(((b"dup_mon_linkdesc_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).dup_mon_linkdesc_cnt);
            DP_PRINT_STATS(((b"dup_mon_buf_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).dup_mon_buf_cnt);
            DP_PRINT_STATS(((b"mon_rx_buf_reaped = %u\0".as_ptr()) as *const u8), (*(rx_mon_stats)).mon_rx_bufs_reaped_dest);
            DP_PRINT_STATS(((b"mon_rx_buf_replenished = %u\0".as_ptr()) as *const u8), (*(rx_mon_stats)).mon_rx_bufs_replenished_dest);
            DP_PRINT_STATS(((b"ppdu_id_mismatch = %u\0".as_ptr()) as *const u8), (*(rx_mon_stats)).ppdu_id_mismatch);
            DP_PRINT_STATS(((b"mpdu_ppdu_id_match_cnt = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).ppdu_id_match);
            DP_PRINT_STATS(((b"ppdus dropped frm status ring = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).status_ppdu_drop);
            DP_PRINT_STATS(((b"ppdus dropped frm dest ring = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).dest_ppdu_drop);
            DP_PRINT_STATS(((b"mpdu_ppdu_id_mismatch_drop = %u\0".as_ptr()) as *const u8), (*(rx_mon_stats)).mpdu_ppdu_id_mismatch_drop);
            DP_PRINT_STATS(((b"mpdu_decap_type_invalid = %u\0".as_ptr()) as *const u8), (*(rx_mon_stats)).mpdu_decap_type_invalid);
            DP_PRINT_STATS(((b"pending_desc_count = %u\0".as_ptr()) as *const u8), (*(rx_mon_stats)).pending_desc_count);
            stat_ring_ppdu_ids = ((__qdf_mem_malloc((512 as u64), ((b"dp_print_pdev_rx_mon_stats\0".as_ptr()) as *const u8), (((1151 as i32)) as u32))) as *mut u32);
            dest_ring_ppdu_ids = ((__qdf_mem_malloc((512 as u64), ((b"dp_print_pdev_rx_mon_stats\0".as_ptr()) as *const u8), (((1154 as i32)) as u32))) as *mut u32);
            if (((!(!(stat_ring_ppdu_ids).is_null()))) || ((!(!(dest_ring_ppdu_ids).is_null())))) {
                DP_PRINT_STATS(((b"Unable to allocate ppdu id hist mem\n\0".as_ptr()) as *const u8));
            }
            qdf_spin_lock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock), ((b"dp_print_pdev_rx_mon_stats\0".as_ptr()) as *const u8));
            idx = (((*(rx_mon_stats)).ppdu_id_hist_idx) as i32);
            qdf_mem_copy(((stat_ring_ppdu_ids) as *mut core::ffi::c_void), (((((&raw mut (*(rx_mon_stats)).stat_ring_ppdu_id_hist)) as *mut u32)) as *const core::ffi::c_void), (((512 as u64)) as u32));
            qdf_mem_copy(((dest_ring_ppdu_ids) as *mut core::ffi::c_void), (((((&raw mut (*(rx_mon_stats)).dest_ring_ppdu_id_hist)) as *mut u32)) as *const core::ffi::c_void), (((512 as u64)) as u32));
            qdf_spin_unlock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock));
            DP_PRINT_STATS(((b"PPDU Id history:\0".as_ptr()) as *const u8));
            DP_PRINT_STATS(((b"stat_ring_ppdu_ids\t dest_ring_ppdu_ids\0".as_ptr()) as *const u8));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((128 as i32)))) { break '__kf_loop_2; }
                    idx = ((((idx).wrapping_add((1 as i32)))) & ((127 as i32)));
                    DP_PRINT_STATS(((b"%*u\t%*u\0".as_ptr()) as *const u8), (16 as i32), (*((((&raw mut (*(rx_mon_stats)).stat_ring_ppdu_id_hist)) as *mut u32)).wrapping_offset((idx) as isize)), (16 as i32), (*((((&raw mut (*(rx_mon_stats)).dest_ring_ppdu_id_hist)) as *mut u32)).wrapping_offset((idx) as isize)));
                }
            }
            __qdf_mem_free(((stat_ring_ppdu_ids) as *mut core::ffi::c_void));
            __qdf_mem_free(((dest_ring_ppdu_ids) as *mut core::ffi::c_void));
            DP_PRINT_STATS(((b"mon_rx_dest_stuck = %d\0".as_ptr()) as *const u8), (*(rx_mon_stats)).mon_rx_dest_stuck);
            dp_pdev_get_undecoded_capture_stats(mon_pdev, rx_mon_stats);
            dp_print_pdev_mpdu_stats(mon_mac);
            dp_print_pdev_eht_ppdu_cnt(mon_mac);
        }
    }
    dp_mon_rx_print_advanced_stats((*(pdev)).soc, pdev);
}

// source line 1261
unsafe extern "C" fn dp_set_hybrid_pktlog_disable(mut mon_pdev: *mut dp_mon_pdev) {
}

// source line 1266
unsafe extern "C" fn dp_set_hybrid_pktlog_enable(mut pdev: *mut dp_pdev, mut mon_pdev: *mut dp_mon_pdev, mut soc: *mut dp_soc) -> bool {
    qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Hybrid mode is supported only on beryllium\0".as_ptr()) as *const u8), ((b"dp_set_hybrid_pktlog_enable\0".as_ptr()) as *const u8));
    return ((1 as i32)) != 0;
}

// source line 1274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_pktlog_wifi3(mut pdev: *mut dp_pdev, mut event: u32, mut enable: bool) -> i32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut max_mac_rings: i32 = wlan_cfg_get_num_mac_rings((*(pdev)).wlan_cfg_ctx);
    let mut mac_id: u8 = (0 as u8);
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    let mut mon_mac: *mut dp_mon_mac = dp_get_mon_mac(pdev, mac_id);
    soc = (*(pdev)).soc;
    mon_ops = dp_mon_ops_get(soc);
    if (!(!(mon_ops).is_null())) {
        return (0 as i32);
    }
    dp_update_num_mac_rings_for_dbs(soc, (((&raw mut (max_mac_rings))) as *mut i32));
    qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Max_mac_rings %d \0".as_ptr()) as *const u8), ((b"dp_set_pktlog_wifi3\0".as_ptr()) as *const u8), max_mac_rings);
    if enable {
        match ((event) as i128) {
            265 => '__kf_sw_1: {
                if !((*(mon_mac)).mvdev).is_null() {
                    return (0 as i32);
                }
                if (((((*(mon_pdev)).rx_pktlog_mode) as i32)) == ((1 as i32))) {
                    break '__kf_sw_1;
                }
                (*(mon_pdev)).rx_pktlog_mode = (((1 as i32)) as u8);
                dp_mon_filter_setup_rx_pkt_log_full(pdev);
                if ((dp_mon_filter_update(pdev)) != ((0 as u32))) {
                    qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Pktlog full filters set failed\0".as_ptr()) as *const u8), ((b"dp_set_pktlog_wifi3\0".as_ptr()) as *const u8), soc);
                    dp_mon_filter_reset_rx_pkt_log_full(pdev);
                    (*(mon_pdev)).rx_pktlog_mode = (0 as u8);
                    return (0 as i32);
                }
                dp_monitor_reap_timer_start(soc, (0 as u32));
                break '__kf_sw_1;
            },
            267 => '__kf_sw_1: {
                if !((*(mon_mac)).mvdev).is_null() {
                    return (0 as i32);
                }
                if (((((*(mon_pdev)).rx_pktlog_mode) as i32)) == ((2 as i32))) {
                    break '__kf_sw_1;
                }
                (*(mon_pdev)).rx_pktlog_mode = (((2 as i32)) as u8);
                dp_mon_filter_setup_rx_pkt_log_lite(pdev);
                if ((dp_mon_filter_update(pdev)) != ((0 as u32))) {
                    qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Pktlog lite filters set failed\0".as_ptr()) as *const u8), ((b"dp_set_pktlog_wifi3\0".as_ptr()) as *const u8), soc);
                    dp_mon_filter_reset_rx_pkt_log_lite(pdev);
                    (*(mon_pdev)).rx_pktlog_mode = (0 as u8);
                    return (0 as i32);
                }
                dp_monitor_reap_timer_start(soc, (0 as u32));
                break '__kf_sw_1;
            },
            266 => '__kf_sw_1: {
                {
                    mac_id = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                        if !(((((mac_id) as i32)) < (max_mac_rings))) { break '__kf_loop_2; }
                        let mut mac_for_pdev: i32 = dp_get_mac_id_for_pdev(((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
                        (*(mon_pdev)).pktlog_ppdu_stats = ((1 as i32)) != 0;
                        dp_h2t_cfg_stats_msg_send(pdev, (((16383 as i32)) as u32), ((mac_for_pdev) as u8));
                    }
                }
                break '__kf_sw_1;
            },
            292 => '__kf_sw_1: {
                if !((*(mon_mac)).mvdev).is_null() {
                    return (0 as i32);
                }
                if (*(mon_pdev)).rx_pktlog_cbf {
                    break '__kf_sw_1;
                }
                (*(mon_pdev)).rx_pktlog_cbf = ((1 as i32)) != 0;
                (*(mon_pdev)).monitor_configured = ((1 as i32)) != 0;
                if ((*(mon_ops)).mon_vdev_set_monitor_mode_buf_rings).is_some() {
                    (((*(mon_ops)).mon_vdev_set_monitor_mode_buf_rings).unwrap_unchecked())(pdev);
                }
                qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Non mon mode: Enable destination ring\0".as_ptr()) as *const u8), ((b"dp_set_pktlog_wifi3\0".as_ptr()) as *const u8));
                dp_mon_filter_setup_rx_pkt_log_cbf(pdev);
                if ((dp_mon_filter_update(pdev)) != ((0 as u32))) {
                    qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pktlog set CBF filters failed\0".as_ptr()) as *const u8), ((b"dp_set_pktlog_wifi3\0".as_ptr()) as *const u8));
                    dp_mon_filter_reset_rx_pktlog_cbf(pdev);
                    (*(mon_pdev)).rx_pktlog_mode = (0 as u8);
                    (*(mon_pdev)).monitor_configured = ((0 as i32)) != 0;
                    return (0 as i32);
                }
                dp_monitor_reap_timer_start(soc, (0 as u32));
                break '__kf_sw_1;
            },
            295 => '__kf_sw_1: {
                if (!(dp_set_hybrid_pktlog_enable(pdev, mon_pdev, soc))) {
                    return (0 as i32);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } else {
        match ((event) as i128) {
            265 | 267 => '__kf_sw_3: {
                if !((*(mon_mac)).mvdev).is_null() {
                    return (0 as i32);
                }
                if (((((*(mon_pdev)).rx_pktlog_mode) as i32)) == ((0 as i32))) {
                    break '__kf_sw_3;
                }
                (*(mon_pdev)).rx_pktlog_mode = (0 as u8);
                dp_mon_filter_reset_rx_pkt_log_full(pdev);
                if ((dp_mon_filter_update(pdev)) != ((0 as u32))) {
                    qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Pktlog filters reset failed\0".as_ptr()) as *const u8), ((b"dp_set_pktlog_wifi3\0".as_ptr()) as *const u8), soc);
                    return (0 as i32);
                }
                dp_mon_filter_reset_rx_pkt_log_lite(pdev);
                if ((dp_mon_filter_update(pdev)) != ((0 as u32))) {
                    qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Pktlog filters reset failed\0".as_ptr()) as *const u8), ((b"dp_set_pktlog_wifi3\0".as_ptr()) as *const u8), soc);
                    return (0 as i32);
                }
                dp_monitor_reap_timer_stop(soc, (0 as u32));
                break '__kf_sw_3;
            },
            266 => '__kf_sw_3: {
                {
                    mac_id = (0 as u8);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
                        if !(((((mac_id) as i32)) < (max_mac_rings))) { break '__kf_loop_4; }
                        let mut mac_for_pdev: i32 = dp_get_mac_id_for_pdev(((mac_id) as u32), (((*(pdev)).pdev_id) as u32));
                        (*(mon_pdev)).pktlog_ppdu_stats = ((0 as i32)) != 0;
                        if (((((!(((*(mon_pdev)).enhanced_stats_en) != 0))) && ((!((*(mon_pdev)).tx_sniffer_enable))))) && ((!(((*(mon_pdev)).mcopy_mode) != 0)))) {
                            dp_h2t_cfg_stats_msg_send(pdev, (0 as u32), ((mac_for_pdev) as u8));
                        } else {
                            if ((((((*(mon_pdev)).tx_sniffer_enable) as i32)) != 0) || (((*(mon_pdev)).mcopy_mode) != 0)) {
                                dp_h2t_cfg_stats_msg_send(pdev, (((28671 as i32)) as u32), ((mac_for_pdev) as u8));
                            } else {
                                if ((*(mon_pdev)).enhanced_stats_en) != 0 {
                                    dp_h2t_cfg_stats_msg_send(pdev, (((20071 as i32)) as u32), ((mac_for_pdev) as u8));
                                }
                            }
                        }
                    }
                }
                break '__kf_sw_3;
            },
            292 => '__kf_sw_3: {
                (*(mon_pdev)).rx_pktlog_cbf = ((0 as i32)) != 0;
                break '__kf_sw_3;
            },
            295 => '__kf_sw_3: {
                dp_set_hybrid_pktlog_disable(mon_pdev);
                break '__kf_sw_3;
            },
            _ => '__kf_sw_3: {
                break '__kf_sw_3;
            },
        }
    }
    return (0 as i32);
}

// source line 1730
unsafe extern "C" fn dp_update_mon_mac_filter(mut soc_hdl: *mut cdp_soc_t, mut vdev_id: u8, mut cmd: u32) -> u32 {
    let mut soc: *mut dp_soc = ((soc_hdl) as *mut dp_soc);
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut vdev: *mut dp_vdev = dp_vdev_get_ref_by_id(soc, vdev_id, (((7 as i32)) as u32));
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut status: u32 = (((16 as i32)) as u32);
    if (!(!(vdev).is_null())) {
        return status;
    }
    pdev = (*(vdev)).pdev;
    if (!(!(pdev).is_null())) {
        dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
        return status;
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    if ((cmd) == ((((1 as i32)) as u32))) {
        dp_mon_filter_set_reset_mon_mac_filter(pdev, ((1 as i32)) != 0);
        status = dp_mon_filter_update(pdev);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Mon mac filter set failed\0".as_ptr()) as *const u8), ((b"dp_update_mon_mac_filter\0".as_ptr()) as *const u8), soc);
            dp_mon_filter_set_reset_mon_mac_filter(pdev, ((0 as i32)) != 0);
        }
    } else {
        if ((cmd) == ((((2 as i32)) as u32))) {
            dp_mon_filter_set_reset_mon_mac_filter(pdev, ((0 as i32)) != 0);
            status = dp_mon_filter_update(pdev);
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((137 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Mon mac filter reset failed\0".as_ptr()) as *const u8), ((b"dp_update_mon_mac_filter\0".as_ptr()) as *const u8), soc);
            }
        }
    }
    dp_vdev_unref_delete(soc, vdev, (((7 as i32)) as u32));
    return status;
}

// source line 1772
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_enable_mon_reap_timer(mut soc_hdl: *mut cdp_soc_t, mut source: u32, mut enable: bool) -> bool {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc(soc_hdl);
    if enable {
        return dp_monitor_reap_timer_start(soc, source);
    } else {
        return dp_monitor_reap_timer_stop(soc, source);
    }
    false
}

// source line 1855
unsafe extern "C" fn dp_pkt_log_con_service(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8, mut scn: *mut core::ffi::c_void) {
}

// source line 1860
unsafe extern "C" fn dp_pkt_log_exit(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) {
}

// source line 1866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_neighbour_peers_detach(mut pdev: *mut dp_pdev) {
    let mut peer: *mut dp_neighbour_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_neighbour_peer);
    let mut temp_peer: *mut dp_neighbour_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_neighbour_peer);
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    {
        peer = (*((((&raw mut (*(mon_pdev)).neighbour_peers_list)) as *mut __anon_rec_5bc2d1b98ce3))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_neighbour_peer = temp_peer; peer = __v; __v }; }
            if !(((!(peer).is_null()) && (({ { let __v: *mut dp_neighbour_peer = ((*(peer)).neighbour_peer_list_elem).tqe_next; temp_peer = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
            {
                if ((((*(peer)).neighbour_peer_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_neighbour_peer))) {
                    ((*(((*(peer)).neighbour_peer_list_elem).tqe_next)).neighbour_peer_list_elem).tqe_prev = ((*(peer)).neighbour_peer_list_elem).tqe_prev;
                } else {
                    (*((((&raw mut (*(mon_pdev)).neighbour_peers_list)) as *mut __anon_rec_5bc2d1b98ce3))).tqh_last = ((*(peer)).neighbour_peer_list_elem).tqe_prev;
                }
                (*(((*(peer)).neighbour_peer_list_elem).tqe_prev)) = ((*(peer)).neighbour_peer_list_elem).tqe_next;
                {
                    ((*(peer)).neighbour_peer_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_neighbour_peer);
                }
                {
                    ((*(peer)).neighbour_peer_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_neighbour_peer);
                }
            }
            __qdf_mem_free(((peer) as *mut core::ffi::c_void));
        }
    }
    qdf_spinlock_destroy((((&raw mut (*(mon_pdev)).neighbour_peer_mutex)) as *mut qdf_spinlock));
}

// source line 2064
unsafe extern "C" fn dp_enable_peer_based_pktlog(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut mac_addr: *mut u8, mut enb_dsb: u8) -> i32 {
    let mut peer: *mut dp_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_peer);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut pdev: *mut dp_pdev = dp_get_pdev_from_soc_pdev_id_wifi3(((soc) as *mut dp_soc), pdev_id);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    if (!(!(pdev).is_null())) {
        return (16 as i32);
    }
    mon_pdev = (*(pdev)).monitor_pdev;
    peer = dp_peer_find_hash_find(((soc) as *mut dp_soc), mac_addr, (0 as i32), (((255 as i32)) as u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer is NULL\0".as_ptr()) as *const u8), ((b"dp_enable_peer_based_pktlog\0".as_ptr()) as *const u8));
        return (16 as i32);
    }
    if (((!((((*(peer)).peer_type) == ((((2 as i32)) as u32)))))) && (!((*(peer)).monitor_peer).is_null())) {
        (*((*(peer)).monitor_peer)).peer_based_pktlog_filter = enb_dsb;
        (*(mon_pdev)).dp_peer_based_pktlog = enb_dsb;
        status = (0 as u32);
    }
    dp_peer_unref_delete(peer, (((7 as i32)) as u32));
    return ((status) as i32);
}

// source line 2188
unsafe extern "C" fn dp_get_pldev(mut soc_hdl: *mut cdp_soc_t, mut pdev_id: u8) -> *mut core::ffi::c_void {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 2195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_populate_cbf_hdr(mut soc: *mut dp_soc, mut mac_id: u32, mut event: u32, mut mpdu: *mut sk_buff, mut msdu_timestamp: u32) -> u32 {
    let mut data_size: u32 = 0 as u32;
    let mut hdr_size: u32 = 0 as u32;
    let mut ppdu_id: u32 = 0 as u32;
    let mut align4byte: u32 = 0 as u32;
    let mut pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(soc, mac_id);
    let mut msg_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
    ppdu_id = (((*(mon_mac)).ppdu_info).com_info).ppdu_id;
    hdr_size = (((32 as u64)) as u32);
    data_size = ((qdf_nbuf_len(mpdu)) as u32);
    qdf_nbuf_push_head(mpdu, ((hdr_size) as u64));
    msg_word = ((qdf_nbuf_data(mpdu)) as *mut u32);
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((29 as i32)) as u32))); *__lp = __nv; __nv };
    }
    {
        if (!((!((((mac_id) & ((((!((3 as i32)))) as u32)))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_mon.c\0".as_ptr()) as *mut u8), (2225 as i32), ((b"!((mac_id) & ~((HTT_T2H_PPDU_STATS_MAC_ID_M) >> (HTT_T2H_PPDU_STATS_MAC_ID_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((mac_id) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        if (!((!(((((((*(pdev)).pdev_id) as i32)) & ((!((3 as i32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_mon.c\0".as_ptr()) as *mut u8), (2226 as i32), ((b"!((pdev->pdev_id) & ~((HTT_T2H_PPDU_STATS_PDEV_ID_M) >> (HTT_T2H_PPDU_STATS_PDEV_ID_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(pdev)).pdev_id) as i32)) << (((10 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    }
    align4byte = ((((((((((((data_size) as u64)).wrapping_add((16 as u64)))).wrapping_add((((3 as i32)) as u64)))) >> (((2 as i32)) as u32))) << (((2 as i32)) as u32))) as u32);
    {
        if (!((!((((align4byte) & ((!((65535 as u32)))))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_mon.c\0".as_ptr()) as *mut u8), (2230 as i32), ((b"!((align4byte) & ~((HTT_T2H_PPDU_STATS_PAYLOAD_SIZE_M) >> (HTT_T2H_PPDU_STATS_PAYLOAD_SIZE_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((align4byte) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (ppdu_id)); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    (*(msg_word)) = msdu_timestamp;
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | ((((17 as i32)) as u32))); *__lp = __nv; __nv };
    }
    align4byte = ((((((((((((((data_size) as u64)).wrapping_sub((4u64)))).wrapping_add((16 as u64)))).wrapping_add((((3 as i32)) as u64)))) >> (((2 as i32)) as u32))) << (((2 as i32)) as u32))) as u32);
    {
        if (!((!((((align4byte) & ((((!((4095 as i32)))) as u32)))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_mon.c\0".as_ptr()) as *mut u8), (2248 as i32), ((b"!((align4byte) & ~((HTT_STATS_TLV_LENGTH_M) >> (HTT_STATS_TLV_LENGTH_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (((align4byte) << (((12 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    {
        if (!((!((((data_size) & ((((!((65535 as i32)))) as u32)))) != 0)))) {
            { {
}
_printk(((b"\x011Debug Assert Caught, File %s, Line: %d, Test:%s\n\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_mon.c\0".as_ptr()) as *mut u8), (2252 as i32), ((b"!((data_size) & ~((HTT_PPDU_STATS_RX_MGMTCTRL_TLV_FRAME_LENGTH_M) >> (HTT_PPDU_STATS_RX_MGMTCTRL_TLV_FRAME_LENGTH_S)))\0".as_ptr()) as *mut u8)) };
        }
        { let __lp = (msg_word) as *mut u32; let __old = *__lp; let __nv = (__old | (data_size)); *__lp = __nv; __nv };
    }
    { let __old = msg_word; let __nv = (__old).wrapping_offset(1); msg_word = __nv; __old };
    dp_wdi_event_handler(event, soc, ((mpdu) as *mut core::ffi::c_void), (((65535 as i32)) as u16), ((1 as i32)).wrapping_neg(), (*(pdev)).pdev_id);
    qdf_nbuf_pull_head(mpdu, ((hdr_size) as u64));
    return (0 as u32);
}

// source line 2470
unsafe extern "C" fn dp_iterate_update_peer_list(mut pdev_hdl: *mut cdp_pdev) {
}

// source line 5708
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_set_bsscolor(mut pdev: *mut dp_pdev, mut bsscolor: u8) {
    let mut mac_id: u8 = (0 as u8);
    let mut mon_mac: *mut dp_mon_mac = dp_get_mon_mac(pdev, mac_id);
    ((*(mon_mac)).rx_mon_recv_status).bsscolor = bsscolor;
}

// source line 5720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_get_filter_ucast_data(mut pdev_handle: *mut cdp_pdev) -> bool {
    let mut pdev: *mut dp_pdev = ((pdev_handle) as *mut dp_pdev);
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    if ((((((((*(mon_pdev)).fp_data_filter) as i32)) & ((32768 as i32)))) != 0) || (((((((*(mon_pdev)).mo_data_filter) as i32)) & ((32768 as i32)))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 5732
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_get_filter_mcast_data(mut pdev_handle: *mut cdp_pdev) -> bool {
    let mut pdev: *mut dp_pdev = ((pdev_handle) as *mut dp_pdev);
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    if ((((((((*(mon_pdev)).fp_data_filter) as i32)) & ((16384 as i32)))) != 0) || (((((((*(mon_pdev)).mo_data_filter) as i32)) & ((16384 as i32)))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 5744
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_pdev_get_filter_non_data(mut pdev_handle: *mut cdp_pdev) -> bool {
    let mut pdev: *mut dp_pdev = ((pdev_handle) as *mut dp_pdev);
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    if ((((((((*(mon_pdev)).fp_mgmt_filter) as i32)) & ((65535 as i32)))) != 0) || (((((((*(mon_pdev)).mo_mgmt_filter) as i32)) & ((65535 as i32)))) != 0)) {
        if ((((((((*(mon_pdev)).fp_ctrl_filter) as i32)) & ((65535 as i32)))) != 0) || (((((((*(mon_pdev)).mo_ctrl_filter) as i32)) & ((65535 as i32)))) != 0)) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 5760
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_soc_cfg_init(mut soc: *mut dp_soc) -> u32 {
    let mut target_type: i32 = 0 as i32;
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    let mut cdp_ops: *mut cdp_mon_ops = dp_mon_cdp_ops_get(soc);
    target_type = ((hal_get_target_type((*(soc)).hal_soc)) as i32);
    match ((target_type) as i128) {
        21 | 23 | 27 | 28 | 31 | 34 | 37 | 38 | 40 | 42 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            wlan_cfg_set_mon_delayed_replenish_entries((*(soc)).wlan_cfg_ctx, (((64 as i32)) as u32));
            break '__kf_sw_1;
        },
        24 | 25 | 33 => '__kf_sw_1: {
            wlan_cfg_set_mon_delayed_replenish_entries((*(soc)).wlan_cfg_ctx, (((64 as i32)) as u32));
            (*(mon_soc)).hw_nac_monitor_support = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            wlan_cfg_set_mon_delayed_replenish_entries((*(soc)).wlan_cfg_ctx, (((64 as i32)) as u32));
            (*(mon_soc)).hw_nac_monitor_support = (((1 as i32)) as u8);
            if (*(cfg_psoc_get_values((((*(soc)).ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_FULL_MON_MODE_internal {
                if ((!(cdp_ops).is_null()) && (((*(cdp_ops)).config_full_mon_mode).is_some())) {
                    (((*(cdp_ops)).config_full_mon_mode).unwrap_unchecked())(((soc) as *mut cdp_soc_t), (((1 as i32)) as u8));
                }
            }
            break '__kf_sw_1;
        },
        29 | 30 | 36 => '__kf_sw_1: {
            wlan_cfg_set_mon_delayed_replenish_entries((*(soc)).wlan_cfg_ctx, (((64 as i32)) as u32));
            (*(mon_soc)).hw_nac_monitor_support = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        32 | 41 | 35 | 39 => '__kf_sw_1: {
            wlan_cfg_set_mon_delayed_replenish_entries((*(soc)).wlan_cfg_ctx, (((64 as i32)) as u32));
            (*(mon_soc)).hw_nac_monitor_support = (((1 as i32)) as u8);
            (*(mon_soc)).monitor_mode_v2 = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((146 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %s: Unknown tgt type %d\n\0".as_ptr()) as *const u8), ((b"dp_mon_soc_cfg_init\0".as_ptr()) as *const u8), ((b"dp_mon_soc_cfg_init\0".as_ptr()) as *const u8), target_type);
            {
                {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_mon_soc_cfg_init\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_mon.c\0".as_ptr()) as *mut u8), (5819 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
    qdf_trace_msg((((146 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: hw_nac_monitor_support = %d\0".as_ptr()) as *const u8), ((b"dp_mon_soc_cfg_init\0".as_ptr()) as *const u8), (((*(mon_soc)).hw_nac_monitor_support) as i32));
    return (0 as u32);
}

// source line 5835
unsafe extern "C" fn dp_mon_pdev_per_target_config(mut pdev: *mut dp_pdev) {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    let mut target_type: i32 = ((hal_get_target_type((*(soc)).hal_soc)) as i32);
    match ((target_type) as i128) {
        31 | 32 | 35 | 39 | 41 | 34 => '__kf_sw_1: {
            (*(mon_pdev)).is_tlv_hdr_64_bit = ((1 as i32)) != 0;
            (*(mon_pdev)).tlv_hdr_size = (((8 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(mon_pdev)).is_tlv_hdr_64_bit = ((0 as i32)) != 0;
            (*(mon_pdev)).tlv_hdr_size = (((4 as i32)) as u8);
            break '__kf_sw_1;
        },
    }
}

// source line 5863
unsafe extern "C" fn dp_mon_rings_alloc(mut pdev: *mut dp_pdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    '__lbl_error: {
        status = (0 as u32);
        mon_ops = dp_mon_ops_get((*(pdev)).soc);
        if (!(!(mon_ops).is_null())) {
            qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mon_ops is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_rings_alloc\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if ((*((((&raw mut (*(mon_ops)).mon_rings_alloc)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev) -> u32>)).wrapping_offset(((0 as i32)) as isize))).is_some() {
            status = (((*((((&raw mut (*(mon_ops)).mon_rings_alloc)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev) -> u32>)).wrapping_offset(((0 as i32)) as isize))).unwrap_unchecked())(pdev);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error: %d\0".as_ptr()) as *const u8), ((b"dp_mon_rings_alloc\0".as_ptr()) as *const u8), status);
                break '__lbl_error;
            }
        }
        if ((*((((&raw mut (*(mon_ops)).mon_rings_alloc)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev) -> u32>)).wrapping_offset(((1 as i32)) as isize))).is_some() {
            status = (((*((((&raw mut (*(mon_ops)).mon_rings_alloc)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev) -> u32>)).wrapping_offset(((1 as i32)) as isize))).unwrap_unchecked())(pdev);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error: %d\0".as_ptr()) as *const u8), ((b"dp_mon_rings_alloc\0".as_ptr()) as *const u8), status);
                break '__lbl_error;
            }
        }
    } // label: error
    return status;
    0 as u32
}

// source line 5895
unsafe extern "C" fn dp_mon_rings_free(mut pdev: *mut dp_pdev) {
    let mut mon_ops: *mut dp_mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if (!(!(mon_ops).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mon_ops is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_rings_free\0".as_ptr()) as *const u8));
        return;
    }
    if ((*((((&raw mut (*(mon_ops)).mon_rings_free)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev)>)).wrapping_offset(((0 as i32)) as isize))).is_some() {
        (((*((((&raw mut (*(mon_ops)).mon_rings_free)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev)>)).wrapping_offset(((0 as i32)) as isize))).unwrap_unchecked())(pdev);
    }
    if ((*((((&raw mut (*(mon_ops)).mon_rings_free)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev)>)).wrapping_offset(((1 as i32)) as isize))).is_some() {
        (((*((((&raw mut (*(mon_ops)).mon_rings_free)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev)>)).wrapping_offset(((1 as i32)) as isize))).unwrap_unchecked())(pdev);
    }
}

// source line 5913
unsafe extern "C" fn dp_mon_rings_init(mut pdev: *mut dp_pdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    '__lbl_error: {
        status = (0 as u32);
        mon_ops = dp_mon_ops_get((*(pdev)).soc);
        if (!(!(mon_ops).is_null())) {
            qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mon_ops is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_rings_init\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if ((*((((&raw mut (*(mon_ops)).mon_rings_init)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev) -> u32>)).wrapping_offset(((0 as i32)) as isize))).is_some() {
            status = (((*((((&raw mut (*(mon_ops)).mon_rings_init)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev) -> u32>)).wrapping_offset(((0 as i32)) as isize))).unwrap_unchecked())(pdev);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error: %d\0".as_ptr()) as *const u8), ((b"dp_mon_rings_init\0".as_ptr()) as *const u8), status);
                break '__lbl_error;
            }
        }
        if ((*((((&raw mut (*(mon_ops)).mon_rings_init)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev) -> u32>)).wrapping_offset(((1 as i32)) as isize))).is_some() {
            status = (((*((((&raw mut (*(mon_ops)).mon_rings_init)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev) -> u32>)).wrapping_offset(((1 as i32)) as isize))).unwrap_unchecked())(pdev);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error: %d\0".as_ptr()) as *const u8), ((b"dp_mon_rings_init\0".as_ptr()) as *const u8), status);
                break '__lbl_error;
            }
        }
    } // label: error
    return status;
    0 as u32
}

// source line 5945
unsafe extern "C" fn dp_mon_rings_deinit(mut pdev: *mut dp_pdev) {
    let mut mon_ops: *mut dp_mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if (!(!(mon_ops).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mon_ops is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_rings_deinit\0".as_ptr()) as *const u8));
        return;
    }
    if ((*((((&raw mut (*(mon_ops)).mon_rings_deinit)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev)>)).wrapping_offset(((0 as i32)) as isize))).is_some() {
        (((*((((&raw mut (*(mon_ops)).mon_rings_deinit)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev)>)).wrapping_offset(((0 as i32)) as isize))).unwrap_unchecked())(pdev);
    }
    if ((*((((&raw mut (*(mon_ops)).mon_rings_deinit)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev)>)).wrapping_offset(((1 as i32)) as isize))).is_some() {
        (((*((((&raw mut (*(mon_ops)).mon_rings_deinit)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev)>)).wrapping_offset(((1 as i32)) as isize))).unwrap_unchecked())(pdev);
    }
}

// source line 5962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_pdev_attach(mut pdev: *mut dp_pdev) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    let mut mon_pdev_context_size: u64 = 0 as u64;
    '__lbl_fail0: {
        '__lbl_fail1: {
            '__lbl_fail2: {
                '__lbl_fail3: {
                    '__lbl_fail4: {
                        if (!(!(pdev).is_null())) {
                            qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_attach\0".as_ptr()) as *const u8));
                            break '__lbl_fail0;
                        }
                        soc = (*(pdev)).soc;
                        mon_pdev_context_size = ((((*(soc)).arch_ops).txrx_get_mon_context_size).unwrap_unchecked())((((5 as i32)) as u32));
                        mon_pdev = ((dp_context_alloc_mem(soc, (((10 as i32)) as u32), mon_pdev_context_size)) as *mut dp_mon_pdev);
                        if (!(!(mon_pdev).is_null())) {
                            qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: MONITOR pdev allocation failed\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_attach\0".as_ptr()) as *const u8), pdev);
                            break '__lbl_fail0;
                        }
                        wlan_minidump_log(((mon_pdev) as *mut core::ffi::c_void), (20696u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((14 as i32)) as u32), ((b"dp_mon_pdev\0".as_ptr()) as *const u8));
                        wlan_minidump_log((((*(soc)).monitor_soc) as *mut core::ffi::c_void), (456u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((13 as i32)) as u32), ((b"dp_mon_soc\0".as_ptr()) as *const u8));
                        (*(pdev)).monitor_pdev = mon_pdev;
                        mon_ops = dp_mon_ops_get((*(pdev)).soc);
                        if (!(!(mon_ops).is_null())) {
                            qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Invalid monitor ops\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_attach\0".as_ptr()) as *const u8), pdev);
                            break '__lbl_fail1;
                        }
                        if ((*(mon_ops)).mon_pdev_alloc).is_some() {
                            if ((((*(mon_ops)).mon_pdev_alloc).unwrap_unchecked())(pdev)) != 0 {
                                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: MONITOR pdev alloc failed\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_attach\0".as_ptr()) as *const u8), pdev);
                                break '__lbl_fail1;
                            }
                        }
                        if (dp_mon_rings_alloc(pdev)) != 0 {
                            qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: MONITOR rings setup failed\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_attach\0".as_ptr()) as *const u8), pdev);
                            break '__lbl_fail2;
                        }
                        if ((*(mon_ops)).rx_mon_desc_pool_alloc).is_some() {
                            if ((((*(mon_ops)).rx_mon_desc_pool_alloc).unwrap_unchecked())(pdev)) != 0 {
                                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_rx_pdev_mon_attach failed\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_attach\0".as_ptr()) as *const u8), pdev);
                                break '__lbl_fail3;
                            }
                        }
                        if ((*(mon_ops)).mon_rx_ppdu_info_cache_create).is_some() {
                            if ((((*(mon_ops)).mon_rx_ppdu_info_cache_create).unwrap_unchecked())(pdev)) != 0 {
                                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: dp_rx_pdev_mon_attach failed\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_attach\0".as_ptr()) as *const u8), pdev);
                                break '__lbl_fail4;
                            }
                        }
                        (*(pdev)).monitor_pdev = mon_pdev;
                        dp_mon_pdev_per_target_config(pdev);
                        return (0 as u32);
                    } // label: fail4
                    if ((*(mon_ops)).rx_mon_desc_pool_free).is_some() {
                        (((*(mon_ops)).rx_mon_desc_pool_free).unwrap_unchecked())(pdev);
                    }
                } // label: fail3
                dp_mon_rings_free(pdev);
            } // label: fail2
            if ((*(mon_ops)).mon_pdev_free).is_some() {
                (((*(mon_ops)).mon_pdev_free).unwrap_unchecked())(pdev);
            }
        } // label: fail1
        (*(pdev)).monitor_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
        dp_context_free_mem(soc, (((10 as i32)) as u32), ((mon_pdev) as *mut core::ffi::c_void));
    } // label: fail0
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 6040
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_pdev_detach(mut pdev: *mut dp_pdev) -> u32 {
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_detach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    soc = (*(pdev)).soc;
    mon_pdev = (*(pdev)).monitor_pdev;
    if (!(!(mon_pdev).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Monitor pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_detach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if (!(!(mon_ops).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Monitor ops is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_detach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_minidump_remove(((mon_pdev) as *mut core::ffi::c_void), (20696u64), (((*((*(pdev)).soc)).ctrl_psoc) as *mut core::ffi::c_void), (((14 as i32)) as u32), ((b"dp_mon_pdev\0".as_ptr()) as *const u8));
    wlan_minidump_remove((((*(soc)).monitor_soc) as *mut core::ffi::c_void), (456u64), (((*(soc)).ctrl_psoc) as *mut core::ffi::c_void), (((13 as i32)) as u32), ((b"dp_mon_soc\0".as_ptr()) as *const u8));
    if ((*(mon_ops)).mon_rx_ppdu_info_cache_destroy).is_some() {
        (((*(mon_ops)).mon_rx_ppdu_info_cache_destroy).unwrap_unchecked())(pdev);
    }
    if ((*(mon_ops)).rx_mon_desc_pool_free).is_some() {
        (((*(mon_ops)).rx_mon_desc_pool_free).unwrap_unchecked())(pdev);
    }
    dp_mon_rings_free(pdev);
    if ((*(mon_ops)).mon_pdev_free).is_some() {
        (((*(mon_ops)).mon_pdev_free).unwrap_unchecked())(pdev);
    }
    dp_context_free_mem((*(pdev)).soc, (((10 as i32)) as u32), ((mon_pdev) as *mut core::ffi::c_void));
    (*(pdev)).monitor_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    return (0 as u32);
}

// source line 6098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_register_tx_pkt_enh_ops_1_0(mut mon_ops: *mut dp_mon_ops) {
    (*(mon_ops)).mon_tx_ppdu_stats_attach = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).mon_tx_ppdu_stats_detach = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).mon_peer_tx_capture_filter_check = (Option::<unsafe extern "C" fn(*mut dp_pdev, *mut dp_peer)>::None);
}

// source line 6153
#[inline(always)]
unsafe extern "C" fn dp_mon_config_register_ops(mut mon_ops: *mut dp_mon_ops) {
    (*((((&raw mut (*(mon_ops)).mon_pdev_htt_srng_setup)) as *mut Option<unsafe extern "C" fn(*mut dp_soc, *mut dp_pdev, i32, i32) -> u32>)).wrapping_offset(((0 as i32)) as isize)) = Some(dp_mon_htt_srng_setup_1_0);
    (*((((&raw mut (*(mon_ops)).mon_pdev_htt_srng_setup)) as *mut Option<unsafe extern "C" fn(*mut dp_soc, *mut dp_pdev, i32, i32) -> u32>)).wrapping_offset(((1 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_soc, *mut dp_pdev, i32, i32) -> u32>::None);
    (*(mon_ops)).mon_soc_htt_srng_setup = (Option::<unsafe extern "C" fn(*mut dp_soc) -> u32>::None);
}

// source line 6165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_register_lpc_ops_1_0(mut mon_ops: *mut dp_mon_ops) {
    (*((((&raw mut (*(mon_ops)).mon_soc_attach)) as *mut Option<unsafe extern "C" fn(*mut dp_soc) -> u32>)).wrapping_offset(((0 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_soc) -> u32>::None);
    (*((((&raw mut (*(mon_ops)).mon_soc_detach)) as *mut Option<unsafe extern "C" fn(*mut dp_soc) -> u32>)).wrapping_offset(((0 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_soc) -> u32>::None);
    (*((((&raw mut (*(mon_ops)).mon_soc_init)) as *mut Option<unsafe extern "C" fn(*mut dp_soc) -> u32>)).wrapping_offset(((0 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_soc) -> u32>::None);
    (*((((&raw mut (*(mon_ops)).mon_soc_deinit)) as *mut Option<unsafe extern "C" fn(*mut dp_soc)>)).wrapping_offset(((0 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_soc)>::None);
    (*((((&raw mut (*(mon_ops)).mon_soc_attach)) as *mut Option<unsafe extern "C" fn(*mut dp_soc) -> u32>)).wrapping_offset(((1 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_soc) -> u32>::None);
    (*((((&raw mut (*(mon_ops)).mon_soc_detach)) as *mut Option<unsafe extern "C" fn(*mut dp_soc) -> u32>)).wrapping_offset(((1 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_soc) -> u32>::None);
    (*((((&raw mut (*(mon_ops)).mon_soc_init)) as *mut Option<unsafe extern "C" fn(*mut dp_soc) -> u32>)).wrapping_offset(((1 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_soc) -> u32>::None);
    (*((((&raw mut (*(mon_ops)).mon_soc_deinit)) as *mut Option<unsafe extern "C" fn(*mut dp_soc)>)).wrapping_offset(((1 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_soc)>::None);
    dp_mon_config_register_ops(mon_ops);
    (*((((&raw mut (*(mon_ops)).mon_rings_alloc)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev) -> u32>)).wrapping_offset(((0 as i32)) as isize)) = Some(dp_mon_rings_alloc_1_0);
    (*((((&raw mut (*(mon_ops)).mon_rings_free)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev)>)).wrapping_offset(((0 as i32)) as isize)) = Some(dp_mon_rings_free_1_0);
    (*((((&raw mut (*(mon_ops)).mon_rings_init)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev) -> u32>)).wrapping_offset(((0 as i32)) as isize)) = Some(dp_mon_rings_init_1_0);
    (*((((&raw mut (*(mon_ops)).mon_rings_deinit)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev)>)).wrapping_offset(((0 as i32)) as isize)) = Some(dp_mon_rings_deinit_1_0);
    (*((((&raw mut (*(mon_ops)).mon_rings_alloc)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev) -> u32>)).wrapping_offset(((1 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_pdev) -> u32>::None);
    (*((((&raw mut (*(mon_ops)).mon_rings_free)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev)>)).wrapping_offset(((1 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*((((&raw mut (*(mon_ops)).mon_rings_init)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev) -> u32>)).wrapping_offset(((1 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_pdev) -> u32>::None);
    (*((((&raw mut (*(mon_ops)).mon_rings_deinit)) as *mut Option<unsafe extern "C" fn(*mut dp_pdev)>)).wrapping_offset(((1 as i32)) as isize)) = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).mon_filter_setup_tx_mon_mode = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).mon_filter_reset_tx_mon_mode = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).tx_mon_filter_update = (Option::<unsafe extern "C" fn(*mut dp_pdev) -> u32>::None);
    (*(mon_ops)).rx_hdr_length_set = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter)>::None);
    dp_mon_register_tx_pkt_enh_ops_1_0(mon_ops);
}

// source line 6204
#[inline(always)]
unsafe extern "C" fn dp_ch_band_lmac_id_mapping_init(mut pdev: *mut dp_pdev) {
    let mut target_type: i32 = ((hal_get_target_type((*((*(pdev)).soc)).hal_soc)) as i32);
    match ((target_type) as i128) {
        28 | 38 | 40 | 42 => '__kf_sw_1: {
            (*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
            (*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
            (*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (0 as i32);
            break '__kf_sw_1;
        },
        31 | 34 | 37 => '__kf_sw_1: {
            (*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
            (*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
            (*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (1 as i32);
            (*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
            (*((((&raw mut (*(pdev)).ch_band_lmac_id_mapping)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (0 as i32);
            break '__kf_sw_1;
        },
    }
}

// source line 6244
#[inline(always)]
unsafe extern "C" fn dp_init_mon_chan_band(mut mon_pdev: *mut dp_mon_pdev) {
    ((*(mon_pdev)).mon_mac).mon_chan_band = (((3 as i32)) as u32);
}

// source line 6250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_pdev_init(mut pdev: *mut dp_pdev) -> u32 {
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    '__lbl_fail0: {
        '__lbl_fail1: {
            '__lbl_fail2: {
                '__lbl_fail3: {
                    '__lbl_fail4: {
                        '__lbl_fail5: {
                            mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
                            if (!(!(pdev).is_null())) {
                                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_init\0".as_ptr()) as *const u8));
                                return (((16 as i32)) as u32);
                            }
                            mon_pdev = (*(pdev)).monitor_pdev;
                            (*(mon_pdev)).invalid_mon_peer = ((__qdf_mem_malloc((16u64), ((b"dp_mon_pdev_init\0".as_ptr()) as *const u8), (((6262 as i32)) as u32))) as *mut dp_mon_peer);
                            if (!(!((*(mon_pdev)).invalid_mon_peer).is_null())) {
                                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Memory allocation failed for invalid monitor peer\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_init\0".as_ptr()) as *const u8), pdev);
                                return (((2 as i32)) as u32);
                            }
                            mon_ops = dp_mon_ops_get((*(pdev)).soc);
                            if (!(!(mon_ops).is_null())) {
                                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Monitor ops is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_init\0".as_ptr()) as *const u8));
                                break '__lbl_fail0;
                            }
                            (*(mon_pdev)).filter = dp_mon_filter_alloc(mon_pdev);
                            if (!(!((*(mon_pdev)).filter).is_null())) {
                                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Memory allocation failed for monitor filter\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_init\0".as_ptr()) as *const u8), pdev);
                                break '__lbl_fail0;
                            }
                            if ((*(mon_ops)).tx_mon_filter_alloc).is_some() {
                                if ((((*(mon_ops)).tx_mon_filter_alloc).unwrap_unchecked())(pdev)) != 0 {
                                    qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Memory allocation failed for tx monitor filter\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_init\0".as_ptr()) as *const u8), pdev);
                                    break '__lbl_fail1;
                                }
                            }
                            qdf_spinlock_create((((&raw mut (*(mon_pdev)).ppdu_stats_lock)) as *mut qdf_spinlock), ((b"dp_mon_pdev_init\0".as_ptr()) as *const u8), (6290 as i32));
                            qdf_spinlock_create((((&raw mut (*(mon_pdev)).neighbour_peer_mutex)) as *mut qdf_spinlock), ((b"dp_mon_pdev_init\0".as_ptr()) as *const u8), (6291 as i32));
                            (*(mon_pdev)).monitor_configured = ((0 as i32)) != 0;
                            dp_init_mon_chan_band(mon_pdev);
                            {
                                (*((((&raw mut (*(mon_pdev)).neighbour_peers_list)) as *mut __anon_rec_5bc2d1b98ce3))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_neighbour_peer);
                                (*((((&raw mut (*(mon_pdev)).neighbour_peers_list)) as *mut __anon_rec_5bc2d1b98ce3))).tqh_last = (((&raw mut (*((((&raw mut (*(mon_pdev)).neighbour_peers_list)) as *mut __anon_rec_5bc2d1b98ce3))).tqh_first)) as *mut *mut dp_neighbour_peer);
                            }
                            (*(mon_pdev)).neighbour_peers_added = ((0 as i32)) != 0;
                            (*(mon_pdev)).monitor_configured = ((0 as i32)) != 0;
                            dp_mon_pdev_filter_init(mon_pdev);
                            {
                                (*((((&raw mut (*(mon_pdev)).ppdu_info_list)) as *mut __anon_rec_d1cbc4a17445))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ppdu_info);
                                (*((((&raw mut (*(mon_pdev)).ppdu_info_list)) as *mut __anon_rec_d1cbc4a17445))).tqh_last = (((&raw mut (*((((&raw mut (*(mon_pdev)).ppdu_info_list)) as *mut __anon_rec_d1cbc4a17445))).tqh_first)) as *mut *mut ppdu_info);
                            }
                            {
                                (*((((&raw mut (*(mon_pdev)).sched_comp_ppdu_list)) as *mut __anon_rec_d1cbc4a55d1c))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ppdu_info);
                                (*((((&raw mut (*(mon_pdev)).sched_comp_ppdu_list)) as *mut __anon_rec_d1cbc4a55d1c))).tqh_last = (((&raw mut (*((((&raw mut (*(mon_pdev)).sched_comp_ppdu_list)) as *mut __anon_rec_d1cbc4a55d1c))).tqh_first)) as *mut *mut ppdu_info);
                            }
                            (*(mon_pdev)).list_depth = (0 as u32);
                            (*(mon_pdev)).tlv_count = (0 as u32);
                            dp_cal_client_attach((((&raw mut (*(mon_pdev)).cal_client_ctx)) as *mut *mut cdp_cal_client), dp_pdev_to_cdp_pdev(pdev), (*((*(pdev)).soc)).osdev, Some(dp_iterate_update_peer_list));
                            if ((dp_htt_ppdu_stats_attach(pdev)) != ((0 as u32))) {
                                break '__lbl_fail2;
                            }
                            if ((*(mon_ops)).mon_lite_mon_alloc).is_some() {
                                if (((((*(mon_ops)).mon_lite_mon_alloc).unwrap_unchecked())(pdev)) != ((0 as u32))) {
                                    qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: lite mon alloc failed\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_init\0".as_ptr()) as *const u8), pdev);
                                    break '__lbl_fail3;
                                }
                            }
                            if (dp_mon_rings_init(pdev)) != 0 {
                                qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: MONITOR rings setup failed\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_init\0".as_ptr()) as *const u8), pdev);
                                break '__lbl_fail4;
                            }
                            if ((*(mon_ops)).rx_mon_desc_pool_init).is_some() {
                                (((*(mon_ops)).rx_mon_desc_pool_init).unwrap_unchecked())(pdev);
                            }
                            if ((*(mon_ops)).rx_mon_buffers_alloc).is_some() {
                                if ((((*(mon_ops)).rx_mon_buffers_alloc).unwrap_unchecked())(pdev)) != 0 {
                                    qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: rx mon buffers alloc failed\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_init\0".as_ptr()) as *const u8), pdev);
                                    break '__lbl_fail5;
                                }
                            }
                            dp_monitor_tx_ppdu_stats_attach(pdev);
                            if ((*(mon_ops)).mon_pdev_ext_init).is_some() {
                                (((*(mon_ops)).mon_pdev_ext_init).unwrap_unchecked())(pdev);
                            }
                            if ((*(mon_ops)).mon_rx_pdev_tlv_logger_init).is_some() {
                                (((*(mon_ops)).mon_rx_pdev_tlv_logger_init).unwrap_unchecked())(pdev);
                            }
                            (*(mon_pdev)).is_dp_mon_pdev_initialized = ((1 as i32)) != 0;
                            dp_mon_set_local_pkt_capture_running(mon_pdev, ((0 as i32)) != 0);
                            dp_ch_band_lmac_id_mapping_init(pdev);
                            return (0 as u32);
                        } // label: fail5
                        if ((*(mon_ops)).rx_mon_desc_pool_deinit).is_some() {
                            (((*(mon_ops)).rx_mon_desc_pool_deinit).unwrap_unchecked())(pdev);
                        }
                        dp_mon_rings_deinit(pdev);
                    } // label: fail4
                    if ((*(mon_ops)).mon_lite_mon_dealloc).is_some() {
                        (((*(mon_ops)).mon_lite_mon_dealloc).unwrap_unchecked())(pdev);
                    }
                } // label: fail3
                dp_htt_ppdu_stats_detach(pdev);
            } // label: fail2
            qdf_spinlock_destroy((((&raw mut (*(mon_pdev)).neighbour_peer_mutex)) as *mut qdf_spinlock));
            qdf_spinlock_destroy((((&raw mut (*(mon_pdev)).ppdu_stats_lock)) as *mut qdf_spinlock));
            if ((*(mon_ops)).tx_mon_filter_dealloc).is_some() {
                (((*(mon_ops)).tx_mon_filter_dealloc).unwrap_unchecked())(pdev);
            }
        } // label: fail1
        dp_mon_filter_dealloc(mon_pdev);
    } // label: fail0
    __qdf_mem_free((((*(mon_pdev)).invalid_mon_peer) as *mut core::ffi::c_void));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 6378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_pdev_deinit(mut pdev: *mut dp_pdev) -> u32 {
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get((*(pdev)).soc);
    if (!(!(mon_ops).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Monitor ops is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_pdev_deinit\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((*(mon_pdev)).is_dp_mon_pdev_initialized)) {
        return (0 as u32);
    }
    dp_mon_filters_reset(pdev);
    if ((*(mon_ops)).mon_pdev_ext_deinit).is_some() {
        (((*(mon_ops)).mon_pdev_ext_deinit).unwrap_unchecked())(pdev);
    }
    if ((*(mon_ops)).mon_rx_pdev_tlv_logger_deinit).is_some() {
        (((*(mon_ops)).mon_rx_pdev_tlv_logger_deinit).unwrap_unchecked())(pdev);
    }
    dp_monitor_tx_ppdu_stats_detach(pdev);
    if ((*(mon_ops)).mon_lite_mon_dealloc).is_some() {
        (((*(mon_ops)).mon_lite_mon_dealloc).unwrap_unchecked())(pdev);
    }
    if ((*(mon_ops)).rx_mon_buffers_free).is_some() {
        (((*(mon_ops)).rx_mon_buffers_free).unwrap_unchecked())(pdev);
    }
    if ((*(mon_ops)).rx_mon_desc_pool_deinit).is_some() {
        (((*(mon_ops)).rx_mon_desc_pool_deinit).unwrap_unchecked())(pdev);
    }
    dp_mon_rings_deinit(pdev);
    dp_cal_client_detach((((&raw mut (*(mon_pdev)).cal_client_ctx)) as *mut *mut cdp_cal_client));
    dp_htt_ppdu_stats_detach(pdev);
    qdf_spinlock_destroy((((&raw mut (*(mon_pdev)).ppdu_stats_lock)) as *mut qdf_spinlock));
    dp_neighbour_peers_detach(pdev);
    dp_pktlogmod_exit(pdev);
    if ((*(mon_ops)).tx_mon_filter_dealloc).is_some() {
        (((*(mon_ops)).tx_mon_filter_dealloc).unwrap_unchecked())(pdev);
    }
    if !((*(mon_pdev)).filter).is_null() {
        dp_mon_filter_dealloc(mon_pdev);
    }
    if !((*(mon_pdev)).invalid_mon_peer).is_null() {
        __qdf_mem_free((((*(mon_pdev)).invalid_mon_peer) as *mut core::ffi::c_void));
    }
    (*(mon_pdev)).is_dp_mon_pdev_initialized = ((0 as i32)) != 0;
    dp_mon_set_local_pkt_capture_running(mon_pdev, ((0 as i32)) != 0);
    return (0 as u32);
}

// source line 6429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_vdev_attach(mut vdev: *mut dp_vdev) -> u32 {
    let mut mon_vdev: *mut dp_mon_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_vdev);
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    mon_vdev = ((__qdf_mem_malloc((24u64), ((b"dp_mon_vdev_attach\0".as_ptr()) as *const u8), (((6434 as i32)) as u32))) as *mut dp_mon_vdev);
    if (!(!(mon_vdev).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: Monitor vdev allocation failed\0".as_ptr()) as *const u8), ((b"dp_mon_vdev_attach\0".as_ptr()) as *const u8), vdev);
        return (((2 as i32)) as u32);
    }
    if !(pdev).is_null() {
        if ((!((*(pdev)).monitor_pdev).is_null()) && (((((*((*(pdev)).monitor_pdev)).scan_spcl_vap_configured) as i32)) != 0)) {
            dp_scan_spcl_vap_stats_attach(mon_vdev);
        }
        wlan_minidump_log(((mon_vdev) as *mut core::ffi::c_void), (24u64), (((*((*(pdev)).soc)).ctrl_psoc) as *mut core::ffi::c_void), (((15 as i32)) as u32), ((b"dp_mon_vdev\0".as_ptr()) as *const u8));
    }
    (*(vdev)).monitor_vdev = mon_vdev;
    return (0 as u32);
}

// source line 6455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_vdev_detach(mut vdev: *mut dp_vdev) -> u32 {
    let mut mon_vdev: *mut dp_mon_vdev = (*(vdev)).monitor_vdev;
    let mut pdev: *mut dp_pdev = (*(vdev)).pdev;
    let mut mon_ops: *mut dp_mon_ops = dp_mon_ops_get((*(pdev)).soc);
    let mut mac_id: u8 = 0 as u8;
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    if (!(!(mon_ops).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(!(mon_vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (*((*(pdev)).monitor_pdev)).scan_spcl_vap_configured {
        dp_scan_spcl_vap_stats_detach(mon_vdev);
    }
    wlan_minidump_remove(((mon_vdev) as *mut core::ffi::c_void), (24u64), (((*((*(pdev)).soc)).ctrl_psoc) as *mut core::ffi::c_void), (((15 as i32)) as u32), ((b"dp_mon_vdev\0".as_ptr()) as *const u8));
    __qdf_mem_free(((mon_vdev) as *mut core::ffi::c_void));
    (*(vdev)).monitor_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_vdev);
    (*((*(pdev)).monitor_pdev)).mon_fcs_cap = ((0 as i32)) != 0;
    {
        mac_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((((mac_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            mon_mac = dp_get_mon_mac(pdev, mac_id);
            if (((*(mon_mac)).mvdev) == (vdev)) {
                (*(mon_mac)).mvdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_vdev);
                (*(mon_mac)).vdev_id = (((255 as i32)) as u8);
            }
        }
    }
    if ((*(mon_ops)).mon_lite_mon_vdev_delete).is_some() {
        (((*(mon_ops)).mon_lite_mon_vdev_delete).unwrap_unchecked())(pdev, vdev);
    }
    return (0 as u32);
}

// source line 6577
#[inline(always)]
unsafe extern "C" fn dp_mon_peer_detach_notify(mut peer: *mut dp_peer) {
    (*((*(peer)).monitor_peer)).peerstats_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_rate_stats_ctx);
}

// source line 6618
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_peer_detach(mut peer: *mut dp_peer) -> u32 {
    let mut mon_peer: *mut dp_mon_peer = (*(peer)).monitor_peer;
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    if (!(!(mon_peer).is_null())) {
        return (0 as u32);
    }
    pdev = (*((*(peer)).vdev)).pdev;
    dp_mon_peer_detach_notify(peer);
    wlan_minidump_remove(((mon_peer) as *mut core::ffi::c_void), (16u64), (((*((*(pdev)).soc)).ctrl_psoc) as *mut core::ffi::c_void), (((16 as i32)) as u32), ((b"dp_mon_peer\0".as_ptr()) as *const u8));
    __qdf_mem_free(((mon_peer) as *mut core::ffi::c_void));
    (*(peer)).monitor_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_peer);
    return (0 as u32);
}

// source line 6637
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_register_intr_ops(mut soc: *mut dp_soc) {
    let mut mon_ops: *mut dp_mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_ops);
    mon_ops = dp_mon_ops_get(soc);
    if (!(!(mon_ops).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Monitor ops is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_register_intr_ops\0".as_ptr()) as *const u8));
        return;
    }
    if ((*(mon_ops)).mon_register_intr_ops).is_some() {
        (((*(mon_ops)).mon_register_intr_ops).unwrap_unchecked())(soc);
    }
}

// source line 6651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_peer_get_peerstats_ctx(mut peer: *mut dp_peer) -> *mut cdp_peer_rate_stats_ctx {
    let mut mon_peer: *mut dp_mon_peer = (*(peer)).monitor_peer;
    if !(mon_peer).is_null() {
        return (*(mon_peer)).peerstats_ctx;
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_rate_stats_ctx);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_rate_stats_ctx)
}

// source line 6802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_ops_register(mut soc: *mut dp_soc) {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    let mut target_type: u32 = hal_get_target_type((*(soc)).hal_soc);
    match ((target_type) as i128) {
        21 | 23 | 27 | 28 | 31 | 34 | 37 | 20 | 24 | 25 | 33 | 36 | 26 | 29 | 30 | 38 | 40 | 42 => '__kf_sw_1: {
            dp_mon_ops_register_1_0(mon_soc);
            dp_mon_ops_register_cmn_2_0(mon_soc);
            dp_mon_ops_register_tx_2_0(mon_soc);
            break '__kf_sw_1;
        },
        32 | 35 | 39 | 41 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: Unknown tgt type %d\0".as_ptr()) as *const u8), ((b"dp_mon_ops_register\0".as_ptr()) as *const u8), ((b"dp_mon_ops_register\0".as_ptr()) as *const u8), target_type);
            {
                {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_mon_ops_register\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_mon.c\0".as_ptr()) as *mut u8), (6841 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
}

// source line 6861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_ops_free(mut soc: *mut dp_soc) {
}

// source line 6866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_cdp_ops_register(mut soc: *mut dp_soc) {
    let mut ops: *mut cdp_ops = ((*(soc)).cdp_soc).ops;
    let mut target_type: u32 = 0 as u32;
    if (!(!(ops).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cdp_ops is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_cdp_ops_register\0".as_ptr()) as *const u8));
        return;
    }
    target_type = hal_get_target_type((*(soc)).hal_soc);
    match ((target_type) as i128) {
        21 | 23 | 27 | 28 | 31 | 34 | 37 | 20 | 24 | 25 | 33 | 36 | 26 | 29 | 30 | 38 | 40 | 42 => '__kf_sw_1: {
            dp_mon_cdp_ops_register_1_0(ops);
            dp_cfr_filter_register_1_0(ops);
            if ((((target_type) == ((((26 as i32)) as u32)))) || (((target_type) == ((((36 as i32)) as u32))))) {
                (*((*(ops)).mon_ops)).txrx_update_mon_mac_filter = Some(dp_update_mon_mac_filter);
            }
            break '__kf_sw_1;
        },
        32 | 35 | 39 | 41 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: Unknown tgt type %d\0".as_ptr()) as *const u8), ((b"dp_mon_cdp_ops_register\0".as_ptr()) as *const u8), ((b"dp_mon_cdp_ops_register\0".as_ptr()) as *const u8), target_type);
            {
                {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"dp_mon_cdp_ops_register\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/dp_mon.c\0".as_ptr()) as *mut u8), (6918 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
    (*((*(ops)).cmn_drv_ops)).txrx_set_monitor_mode = Some(dp_vdev_set_monitor_mode);
    (*((*(ops)).cmn_drv_ops)).txrx_get_mon_vdev_from_pdev = Some(dp_get_mon_vdev_from_pdev_wifi3);
    (*((*(ops)).misc_ops)).pkt_log_init = Some(dp_pkt_log_init);
    (*((*(ops)).misc_ops)).pkt_log_con_service = Some(dp_pkt_log_con_service);
    (*((*(ops)).misc_ops)).pkt_log_exit = Some(dp_pkt_log_exit);
    (*((*(ops)).ctrl_ops)).enable_peer_based_pktlog = Some(dp_enable_peer_based_pktlog);
    (*((*(ops)).ctrl_ops)).txrx_get_pldev = Some(dp_get_pldev);
    return;
}

// source line 6957
#[inline(always)]
unsafe extern "C" fn dp_mon_cdp_mon_ops_deregister(mut ops: *mut cdp_ops) {
    (*(ops)).mon_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_mon_ops);
}

// source line 6963
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_cdp_ops_deregister(mut soc: *mut dp_soc) {
    let mut ops: *mut cdp_ops = ((*(soc)).cdp_soc).ops;
    if (!(!(ops).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cdp_ops is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_cdp_ops_deregister\0".as_ptr()) as *const u8));
        return;
    }
    dp_mon_cdp_mon_ops_deregister(ops);
    (*((*(ops)).cmn_drv_ops)).txrx_set_monitor_mode = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, u8) -> u32>::None);
    (*((*(ops)).cmn_drv_ops)).txrx_get_mon_vdev_from_pdev = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8) -> u8>::None);
    (*((*(ops)).misc_ops)).pkt_log_init = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, *mut core::ffi::c_void)>::None);
    (*((*(ops)).misc_ops)).pkt_log_con_service = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, *mut core::ffi::c_void)>::None);
    (*((*(ops)).misc_ops)).pkt_log_exit = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8)>::None);
    (*((*(ops)).ctrl_ops)).enable_peer_based_pktlog = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8, *mut u8, u8) -> i32>::None);
    (*((*(ops)).ctrl_ops)).txrx_get_pldev = (Option::<unsafe extern "C" fn(*mut cdp_soc_t, u8) -> *mut core::ffi::c_void>::None);
    return;
}

// source line 7000
#[inline(always)]
unsafe extern "C" fn dp_mon_ppdu_stats_handler_deregister(mut mon_soc: *mut dp_mon_soc) {
}

// source line 7136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_intr_ops_deregister(mut soc: *mut dp_soc) {
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    (*(mon_soc)).mon_rx_process = (Option::<unsafe extern "C" fn(*mut dp_soc, *mut dp_intr, u32, u32) -> u32>::None);
    dp_mon_ppdu_stats_handler_deregister(mon_soc);
}

// source line 7144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_feature_ops_deregister(mut soc: *mut dp_soc) {
    let mut mon_ops: *mut dp_mon_ops = dp_mon_ops_get(soc);
    if (!(!(mon_ops).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mon_ops is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_feature_ops_deregister\0".as_ptr()) as *const u8));
        return;
    }
    (*(mon_ops)).mon_config_debug_sniffer = (Option::<unsafe extern "C" fn(*mut dp_pdev, i32) -> u32>::None);
    (*(mon_ops)).mon_peer_tx_init = (Option::<unsafe extern "C" fn(*mut dp_pdev, *mut dp_peer)>::None);
    (*(mon_ops)).mon_peer_tx_cleanup = (Option::<unsafe extern "C" fn(*mut dp_vdev, *mut dp_peer)>::None);
    (*(mon_ops)).mon_htt_ppdu_stats_attach = (Option::<unsafe extern "C" fn(*mut dp_pdev) -> u32>::None);
    (*(mon_ops)).mon_htt_ppdu_stats_detach = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).mon_print_pdev_rx_mon_stats = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).mon_set_bsscolor = (Option::<unsafe extern "C" fn(*mut dp_pdev, u8)>::None);
    (*(mon_ops)).mon_pdev_get_filter_ucast_data = (Option::<unsafe extern "C" fn(*mut cdp_pdev) -> bool>::None);
    (*(mon_ops)).mon_pdev_get_filter_mcast_data = (Option::<unsafe extern "C" fn(*mut cdp_pdev) -> bool>::None);
    (*(mon_ops)).mon_pdev_get_filter_non_data = (Option::<unsafe extern "C" fn(*mut cdp_pdev) -> bool>::None);
    (*(mon_ops)).mon_neighbour_peer_add_ast = (Option::<unsafe extern "C" fn(*mut dp_pdev, *mut dp_peer, *mut u8, *mut sk_buff, u32)>::None);
    (*(mon_ops)).mon_filter_set_reset_mon_mac_filter = (Option::<unsafe extern "C" fn(*mut dp_pdev, bool)>::None);
    (*(mon_ops)).mon_set_pktlog_wifi3 = (Option::<unsafe extern "C" fn(*mut dp_pdev, u32, bool) -> i32>::None);
    (*(mon_ops)).mon_filter_setup_rx_pkt_log_full = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).mon_filter_reset_rx_pkt_log_full = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).mon_filter_setup_rx_pkt_log_lite = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).mon_filter_reset_rx_pkt_log_lite = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).mon_filter_setup_rx_pkt_log_cbf = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).mon_filter_reset_rx_pkt_log_cbf = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).rx_hdr_length_set = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter)>::None);
    (*(mon_ops)).rx_packet_length_set = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter)>::None);
    (*(mon_ops)).rx_wmask_subscribe = (Option::<unsafe extern "C" fn(*mut dp_soc, *mut u32, i32, *mut htt_rx_ring_tlv_filter)>::None);
    (*(mon_ops)).rx_pkt_tlv_offset = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter)>::None);
    (*(mon_ops)).rx_enable_mpdu_logging = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter)>::None);
    (*(mon_ops)).rx_enable_fpmo = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter)>::None);
    (*(mon_ops)).mon_neighbour_peers_detach = (Option::<unsafe extern "C" fn(*mut dp_pdev)>::None);
    (*(mon_ops)).rx_config_packet_type_subtype = (Option::<unsafe extern "C" fn(*mut u32, *mut htt_rx_ring_tlv_filter, u32)>::None);
    (*(mon_ops)).mon_vdev_set_monitor_mode_buf_rings = (Option::<unsafe extern "C" fn(*mut dp_pdev) -> u32>::None);
    (*(mon_ops)).mon_vdev_set_monitor_mode_rings = (Option::<unsafe extern "C" fn(*mut dp_pdev, u8) -> u32>::None);
}

// source line 7245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_soc_attach(mut soc: *mut dp_soc) -> u32 {
    let mut mon_soc: *mut dp_mon_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_soc);
    let mut soc_context_size: u64 = 0 as u64;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_soc is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_soc_attach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(soc)).arch_ops).txrx_get_mon_context_size).is_some() {
        soc_context_size = ((((*(soc)).arch_ops).txrx_get_mon_context_size).unwrap_unchecked())((((4 as i32)) as u32));
        mon_soc = ((dp_context_alloc_mem(soc, (((9 as i32)) as u32), soc_context_size)) as *mut dp_mon_soc);
    } else {
        mon_soc = ((__qdf_mem_malloc((456u64), ((b"dp_mon_soc_attach\0".as_ptr()) as *const u8), (((7260 as i32)) as u32))) as *mut dp_mon_soc);
    }
    if (!(!(mon_soc).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: mem allocation failed\0".as_ptr()) as *const u8), ((b"dp_mon_soc_attach\0".as_ptr()) as *const u8), soc);
        return (((2 as i32)) as u32);
    }
    (*(soc)).monitor_soc = mon_soc;
    dp_mon_ops_register(soc);
    dp_mon_register_intr_ops(soc);
    dp_mon_cdp_ops_register(soc);
    dp_monitor_soc_attach(soc);
    dp_mon_register_feature_ops(soc);
    return (0 as u32);
}

// source line 7277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_soc_detach(mut soc: *mut dp_soc) -> u32 {
    let mut mon_soc: *mut dp_mon_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_soc);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((146 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_soc is NULL\0".as_ptr()) as *const u8), ((b"dp_mon_soc_detach\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mon_soc = (*(soc)).monitor_soc;
    dp_monitor_vdev_timer_deinit(soc);
    dp_mon_cdp_ops_deregister(soc);
    dp_monitor_soc_detach(soc);
    (*(soc)).monitor_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_soc);
    __qdf_mem_free(((mon_soc) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 7327
unsafe extern "C" fn print_ring_tracker_stats(mut mon_pdev: *mut dp_mon_pdev, mut target: u8) {
}

// source line 7334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_check_and_dump_full_mon_info(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut mac_id: i32, mut war: i32) {
    let mut mon_soc: *mut dp_mon_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_soc);
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut buf_addr: u64 = 0 as u64;
    let mut mon_status_srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rxdma_mon_status_ring_entry: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hbi: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
    let mut mon_dest_srng: *mut hal_ring_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_handle);
    let mut ring_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut desc_info: hal_rx_mon_desc_info = core::mem::zeroed::<hal_rx_mon_desc_info>();
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut ppdu_id: u64 = 0 as u64;
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    '__lbl_unlock_monitor: {
        '__lbl_dump_mon_destination_ring: {
            mon_soc = (*(soc)).monitor_soc;
            desc_info = { let mut __init: hal_rx_mon_desc_info = core::mem::zeroed();
__init.ppdu_id = (0 as u16);
__init };
            ppdu_id = (0 as u64);
            mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
            if (!(!(mon_soc).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Monitor soc is NULL\n\0".as_ptr()) as *const u8), ((b"dp_check_and_dump_full_mon_info\0".as_ptr()) as *const u8));
                return;
            }
            if (!((*(mon_soc)).full_mon_mode)) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Full monitor mode is disable\n\0".as_ptr()) as *const u8), ((b"dp_check_and_dump_full_mon_info\0".as_ptr()) as *const u8));
                return;
            }
            mon_pdev = (*(pdev)).monitor_pdev;
            if (!(!(mon_pdev).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mon_pdev is NULL\n\0".as_ptr()) as *const u8), ((b"dp_check_and_dump_full_mon_info\0".as_ptr()) as *const u8));
                return;
            }
            hal_soc = (*(soc)).hal_soc;
            if (!((war) != 0)) {
                qdf_spin_lock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock), ((b"dp_check_and_dump_full_mon_info\0".as_ptr()) as *const u8));
            }
            mon_status_srng = ((((*((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng) as *mut core::ffi::c_void);
            if (!(!(mon_status_srng).is_null())) {
                break '__lbl_unlock_monitor;
            }
            dp_print_ring_stat_from_hal(soc, (((((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng), (((17 as i32)) as u32));
            rxdma_mon_status_ring_entry = hal_srng_src_peek_n_get_next(hal_soc, ((mon_status_srng) as *mut hal_ring_handle));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"hold_mon_dest_ring: %d\n\0".as_ptr()) as *const u8), (((*(mon_pdev)).hold_mon_dest_ring) as i32));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"mon_pdev last_ppdu_id: %d\n\0".as_ptr()) as *const u8), (*(mon_pdev)).last_ppdu_id);
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"soc: %d\n\0".as_ptr()) as *const u8), hal_get_target_type(hal_soc));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"reap_status:\n\0".as_ptr()) as *const u8));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"\t DP_MON_STATUS_NO_DMA : %lld\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(mon_pdev)).reap_status)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"\t DP_MON_STATUS_MATCH : %lld\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(mon_pdev)).reap_status)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"\t DP_MON_STATUS_LAG : %lld\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(mon_pdev)).reap_status)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"\t DP_MON_STATUS_LEAD : %lld\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(mon_pdev)).reap_status)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"\t DP_MON_STATUS_REPLENISH : %lld\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(mon_pdev)).reap_status)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"prev_status:\n\0".as_ptr()) as *const u8));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"\t DP_MON_STATUS_NO_DMA : %lld\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(mon_pdev)).prev_status)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"\t DP_MON_STATUS_MATCH : %lld\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(mon_pdev)).prev_status)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"\t DP_MON_STATUS_LAG : %lld\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(mon_pdev)).prev_status)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"\t DP_MON_STATUS_LEAD : %lld\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(mon_pdev)).prev_status)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"\t DP_MON_STATUS_REPLENISH : %lld\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(mon_pdev)).prev_status)) as *mut u64)).wrapping_offset(((4 as i32)) as isize)));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"match_stats:\n\0".as_ptr()) as *const u8));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"\t DP_MON_STATUS_LAG : %lld\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(mon_pdev)).status_match)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"\t DP_MON_STATUS_LEAD : %lld\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(mon_pdev)).status_match)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"mismatch: %d\n\0".as_ptr()) as *const u8), ((*(mon_mac)).rx_mon_stats).ppdu_id_mismatch);
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"status_ppdu_drop: %d\n\0".as_ptr()) as *const u8), ((*(mon_mac)).rx_mon_stats).status_ppdu_drop);
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"dest_ppdu_drop: %d\n\0".as_ptr()) as *const u8), ((*(mon_mac)).rx_mon_stats).dest_ppdu_drop);
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"tlv_tag_status_err: %d\n\0".as_ptr()) as *const u8), ((*(mon_mac)).rx_mon_stats).tlv_tag_status_err);
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"status_buf_done_war: %d\n\0".as_ptr()) as *const u8), ((*(mon_mac)).rx_mon_stats).status_buf_done_war);
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"soc[%pK] pdev[%pK] mac_id[%d]\n\0".as_ptr()) as *const u8), soc, pdev, mac_id);
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"MON DEST TRACKER STATS:\n\0".as_ptr()) as *const u8));
            print_ring_tracker_stats(mon_pdev, (0 as u8));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"MON STA TRACKER STATS:\n\0".as_ptr()) as *const u8));
            print_ring_tracker_stats(mon_pdev, (((1 as i32)) as u8));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"rxdma_mon_status_ring:\n\0".as_ptr()) as *const u8));
            if (!(!(rxdma_mon_status_ring_entry).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rxdma_mon_status_ring_entry NULL\n\0".as_ptr()) as *const u8), ((b"dp_check_and_dump_full_mon_info\0".as_ptr()) as *const u8));
                break '__lbl_dump_mon_destination_ring;
            }
            buf_addr = (((((((*((((rxdma_mon_status_ring_entry) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((4294967295 as u32)))) as u64)) | ((((((((*((((rxdma_mon_status_ring_entry) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((((255 as i32)) as u32)))) as u64)) << (((32 as i32)) as u32))));
            qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"Buffer address : %llx\n\0".as_ptr()) as *const u8), buf_addr);
            if (!((buf_addr) != 0)) {
                break '__lbl_dump_mon_destination_ring;
            }
            hal_rx_buf_cookie_rbm_get((*(soc)).hal_soc, ((rxdma_mon_status_ring_entry) as *mut u32), (((&raw mut (hbi))) as *mut hal_buf_info));
            print_hex_dump(((b"\x013\0".as_ptr()) as *const u8), ((b"\tHAL_BUF_INFO: \0".as_ptr()) as *const u8), (0 as i32), (32 as i32), (4 as i32), (((((&raw mut (hbi))) as *mut hal_buf_info)) as *const core::ffi::c_void), (16u64), ((0 as i32)) != 0);
            rx_desc = dp_rx_cookie_2_va_mon_status(soc, (hbi).sw_cookie);
            if (!(!(rx_desc).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_desc is NULL\n\0".as_ptr()) as *const u8), ((b"dp_check_and_dump_full_mon_info\0".as_ptr()) as *const u8));
                break '__lbl_dump_mon_destination_ring;
            }
            print_hex_dump(((b"\x013\0".as_ptr()) as *const u8), ((b"\tRX_DESC: \0".as_ptr()) as *const u8), (0 as i32), (32 as i32), (4 as i32), ((rx_desc) as *const core::ffi::c_void), (32u64), ((0 as i32)) != 0);
        } // label: dump_mon_destination_ring
        qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"rxdma_mon_destination_ring:\n\0".as_ptr()) as *const u8));
        mon_dest_srng = ((*((((&raw mut (*((*(pdev)).soc)).rxdma_mon_dst_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng;
        if (!(!(mon_dest_srng).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rxdma_mon_dst_ring hal_srng is NULL\n\0".as_ptr()) as *const u8), ((b"dp_check_and_dump_full_mon_info\0".as_ptr()) as *const u8));
            break '__lbl_unlock_monitor;
        }
        dp_print_ring_stat_from_hal(soc, (((((((&raw mut (*(soc)).rxdma_mon_dst_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng), (((18 as i32)) as u32));
        ring_desc = hal_srng_dst_peek(hal_soc, mon_dest_srng);
        if (!(!(ring_desc).is_null())) {
            break '__lbl_unlock_monitor;
        }
        ppdu_id = ((hal_rx_hw_desc_get_ppduid_get(hal_soc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ring_desc)) as u64);
        qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"Next dest ring ppdu id: %lld\n\0".as_ptr()) as *const u8), ppdu_id);
        hal_rx_sw_mon_desc_info_get((((*(soc)).hal_soc) as *mut hal_soc), ((ring_desc) as *mut hal_ring_desc), (((&raw mut (desc_info))) as *mut hal_rx_mon_desc_info));
        qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"Next desc_info ppdu_id: %d\n\0".as_ptr()) as *const u8), (((desc_info).ppdu_id) as i32));
        print_hex_dump(((b"\x013\0".as_ptr()) as *const u8), ((b"\tDESC_INFO: \0".as_ptr()) as *const u8), (0 as i32), (32 as i32), (4 as i32), (((((&raw mut (desc_info))) as *mut hal_rx_mon_desc_info)) as *const core::ffi::c_void), (56u64), ((0 as i32)) != 0);
    } // label: unlock_monitor
    if (!((war) != 0)) {
        qdf_spin_unlock_bh((((&raw mut (*(mon_mac)).mon_lock)) as *mut qdf_spinlock));
    }
}

// source line 7534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_config_fcs_cap(mut pdev: *mut dp_pdev, mut value: u8) -> u32 {
    let mut mac_id: u8 = (0 as u8);
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    let mut mon_mac: *mut dp_mon_mac = dp_get_mon_mac(pdev, mac_id);
    if (!(!((*(mon_mac)).mvdev).is_null())) {
        return (((11 as i32)) as u32);
    }
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mon_fcs_cap: %d \0".as_ptr()) as *const u8), ((b"dp_rx_mon_config_fcs_cap\0".as_ptr()) as *const u8), ((value) as i32));
    (*(mon_pdev)).mon_fcs_cap = (value) != 0;
    return (0 as u32);
}

