// ===========================================================================
// LAYER 1: Module Core Logic — dp_rx_mon_status_1.0
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/1.0/dp_rx_mon_status_1.0.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_handle_status_buf_done(mut pdev: *mut dp_pdev, mut mon_status_srng: *mut core::ffi::c_void, mut mac_id: u8) -> u32 {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut ring_entry: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hbi: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
    let mut status_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut rx_tlv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut buf_status: u32 = 0 as u32;
    let mut mon_mac: *mut dp_mon_mac = dp_get_mon_mac(pdev, mac_id);
    hal_soc = (*(soc)).hal_soc;
    ring_entry = hal_srng_src_peek_n_get_next_next(hal_soc, ((mon_status_srng) as *mut hal_ring_handle));
    if (!(!(ring_entry).is_null())) {
        __qdf_trace_noop((((132 as i32)) as u32), ((b"%pK: Monitor status ring entry is NULL for SRNG: %pK\0".as_ptr()) as *const u8), soc, mon_status_srng);
        return (0 as u32);
    }
    hal_rx_buf_cookie_rbm_get((*(soc)).hal_soc, ((ring_entry) as *mut u32), (((&raw mut (hbi))) as *mut hal_buf_info));
    rx_desc = dp_rx_cookie_2_va_mon_status(soc, (hbi).sw_cookie);
    {
        if core::hint::unlikely((!(!(rx_desc).is_null()))) {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"rx_desc\0".as_ptr()) as *mut u8), ((b"dp_rx_mon_handle_status_buf_done\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/1.0/dp_rx_mon_status_1.0.c\0".as_ptr()) as *mut u8), (91 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    status_nbuf = (*(rx_desc)).nbuf;
    qdf_nbuf_sync_for_cpu((*(soc)).osdev, status_nbuf, (((2 as i32)) as u32));
    rx_tlv = ((qdf_nbuf_data(status_nbuf)) as *mut core::ffi::c_void);
    buf_status = hal_get_rx_status_done(((rx_tlv) as *mut u8));
    if ((buf_status) != ((0 as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Monitor status ring: DMA is not done for nbuf: %pK\0".as_ptr()) as *const u8), ((b"dp_rx_mon_handle_status_buf_done\0".as_ptr()) as *const u8), status_nbuf);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        { let __lp = ((&raw mut ((*(mon_mac)).rx_mon_stats).tlv_tag_status_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (((4 as i32)) as u32);
    }
    { let __lp = ((&raw mut ((*(mon_mac)).rx_mon_stats).status_buf_done_war)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (((4 as i32)) as u32);
}

// source line 123
unsafe extern "C" fn dp_rx_handle_enh_capture(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut ppdu_info: *mut hal_rx_ppdu_info) -> u32 {
    return (0 as u32);
}

// source line 130
unsafe extern "C" fn dp_rx_mon_enh_capture_process(mut pdev: *mut dp_pdev, mut tlv_status: u32, mut status_nbuf: *mut sk_buff, mut ppdu_info: *mut hal_rx_ppdu_info, mut nbuf_used: *mut bool) {
}

// source line 142
unsafe extern "C" fn dp_send_ack_frame_to_stack(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut ppdu_info: *mut hal_rx_ppdu_info) -> u32 {
    return (0 as u32);
}

// source line 152
#[inline(always)]
unsafe extern "C" fn dp_rx_ul_ofdma_ru_size_to_width(mut ru_size: u32, mut ru_width: *mut u32) {
    let mut width: u32 = (0 as u32);
    match ((ru_size) as i128) {
        0 => '__kf_sw_1: {
            width = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            width = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            width = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            width = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            width = (((18 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            width = (((37 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            width = (((74 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((132 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RU size to width convert err\0".as_ptr()) as *const u8), ((b"dp_rx_ul_ofdma_ru_size_to_width\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    (*(ru_width)) = width;
}

// source line 189
#[inline(always)]
unsafe extern "C" fn dp_rx_mon_handle_mu_ul_info(mut ppdu_info: *mut hal_rx_ppdu_info) {
    let mut mon_rx_user_status: *mut mon_rx_user_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mon_rx_user_status);
    let mut num_users: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut mu_ul_user_v0_word0: u32 = 0 as u32;
    let mut mu_ul_user_v0_word1: u32 = 0 as u32;
    let mut ru_width: u32 = 0 as u32;
    let mut ru_size: u32 = 0 as u32;
    if (!(((((((mon_rx_status::__bf_get_reception_type((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status))) as i32)) == ((2 as i32)))) || (((((mon_rx_status::__bf_get_reception_type((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status))) as i32)) == ((1 as i32))))))) {
        return;
    }
    num_users = ((((*(ppdu_info)).com_info).num_users) as u32);
    if ((num_users) > ((((37 as i32)) as u32))) {
        num_users = (((37 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_users))) { break '__kf_loop_1; }
            mon_rx_user_status = (((((((&raw mut (*(ppdu_info)).rx_user_status)) as *mut mon_rx_user_status)).wrapping_offset((i) as isize))) as *mut mon_rx_user_status);
            mu_ul_user_v0_word0 = (*(mon_rx_user_status)).mu_ul_user_v0_word0;
            mu_ul_user_v0_word1 = (*(mon_rx_user_status)).mu_ul_user_v0_word1;
            if (((((((mu_ul_user_v0_word0) & ((((1073741824 as i32)) as u32)))) >> (((30 as i32)) as u32))) != 0) && ((!((((((mu_ul_user_v0_word0) & ((2147483648 as u32)))) >> (((31 as i32)) as u32))) != 0)))) {
                mon_rx_user_status::__bf_set_mcs(((mon_rx_user_status) as *mut mon_rx_user_status), ((((mu_ul_user_v0_word1) & ((((120 as i32)) as u32)))) >> (((3 as i32)) as u32)));
                mon_rx_user_status::__bf_set_nss(((mon_rx_user_status) as *mut mon_rx_user_status), ((((mu_ul_user_v0_word1) & ((((7 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32))));
                mon_rx_user_status::__bf_set_mu_ul_info_valid(((mon_rx_user_status) as *mut mon_rx_user_status), (((1 as i32)) as u32));
                mon_rx_user_status::__bf_set_ofdma_ru_start_index(((mon_rx_user_status) as *mut mon_rx_user_status), ((((mu_ul_user_v0_word1) & ((((65024 as i32)) as u32)))) >> (((9 as i32)) as u32)));
                ru_size = ((((mu_ul_user_v0_word1) & ((((458752 as i32)) as u32)))) >> (((16 as i32)) as u32));
                dp_rx_ul_ofdma_ru_size_to_width(ru_size, (((&raw mut (ru_width))) as *mut u32));
                mon_rx_user_status::__bf_set_ofdma_ru_width(((mon_rx_user_status) as *mut mon_rx_user_status), ru_width);
                mon_rx_user_status::__bf_set_ofdma_ru_size(((mon_rx_user_status) as *mut mon_rx_user_status), ru_size);
            }
        }
    }
}

// source line 268
#[inline(always)]
unsafe extern "C" fn dp_rx_mon_check_phyrx_abort(mut pdev: *mut dp_pdev, mut ppdu_info: *mut hal_rx_ppdu_info) -> bool {
    return ((0 as i32)) != 0;
}

// source line 275
#[inline(always)]
unsafe extern "C" fn dp_rx_mon_handle_ppdu_undecoded_metadata(mut soc: *mut dp_soc, mut pdev: *mut dp_pdev, mut ppdu_info: *mut hal_rx_ppdu_info, mut mon_mac: *mut dp_mon_mac) {
}

// source line 338
#[inline(always)]
unsafe extern "C" fn dp_rx_mon_update_scan_spcl_vap_stats(mut pdev: *mut dp_pdev, mut ppdu_info: *mut hal_rx_ppdu_info, mut mac_id: u8) {
}

// source line 415
unsafe extern "C" fn dp_rx_mon_status_ring_record_entry(mut soc: *mut dp_soc, mut event: u32, mut ring_desc: *mut hal_ring_desc, mut rx_desc: *mut dp_rx_desc, mut nbuf: *mut sk_buff) {
}

// source line 435
#[inline(always)]
unsafe extern "C" fn dp_rx_mon_status_process_tlv(mut soc: *mut dp_soc, mut int_ctx: *mut dp_intr, mut mac_id: u32, mut quota: u32) {
    let mut pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(soc, mac_id);
    let mut ppdu_info: *mut hal_rx_ppdu_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_rx_ppdu_info);
    let mut status_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut rx_tlv: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_tlv_start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tlv_status: u32 = (((2 as i32)) as u32);
    let mut rx_mon_stats: *mut cdp_pdev_mon_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_pdev_mon_stats);
    let mut smart_mesh_status: i32 = 0 as i32;
    let mut pktlog_mode: u32 = ((((1 as i32)).wrapping_neg()) as u32);
    let mut nbuf_used: bool = false;
    let mut rx_enh_capture_mode: u32 = 0 as u32;
    let mut mon_soc: *mut dp_mon_soc = (*(soc)).monitor_soc;
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    if core::hint::unlikely((!(!(pdev).is_null()))) {
        __qdf_trace_noop((((132 as i32)) as u32), ((b"%pK: pdev is null for mac_id = %d\0".as_ptr()) as *const u8), soc, mac_id);
        return;
    }
    mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
    mon_pdev = (*(pdev)).monitor_pdev;
    ppdu_info = (((&raw mut (*(mon_mac)).ppdu_info)) as *mut hal_rx_ppdu_info);
    rx_mon_stats = (((&raw mut (*(mon_mac)).rx_mon_stats)) as *mut cdp_pdev_mon_stats);
    if core::hint::unlikely((((*(mon_mac)).mon_ppdu_status) != ((0 as u32)))) {
        return;
    }
    rx_enh_capture_mode = (((*(mon_pdev)).rx_enh_capture_mode) as u32);
    '__kf_loop_1: while (!(qdf_nbuf_is_queue_empty((((&raw mut (*(mon_mac)).rx_status_q)) as *mut __qdf_nbuf_qhead)))) {
        status_nbuf = qdf_nbuf_queue_remove((((&raw mut (*(mon_mac)).rx_status_q)) as *mut __qdf_nbuf_qhead));
        dp_rx_mon_status_ring_record_entry(soc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc), status_nbuf);
        if core::hint::unlikely((!(!(status_nbuf).is_null()))) {
            return;
        }
        rx_tlv = qdf_nbuf_data(status_nbuf);
        rx_tlv_start = rx_tlv;
        nbuf_used = ((0 as i32)) != 0;
        if ((((((((((!((*(mon_mac)).mvdev).is_null()) || (((((*(mon_pdev)).enhanced_stats_en) as i32)) != 0))) || (((*(mon_pdev)).mcopy_mode) != 0))) || ((((dp_cfr_rcc_mode_status(pdev)) as i32)) != 0))) || (((((*(mon_pdev)).undecoded_metadata_capture) as i32)) != 0))) || (((rx_enh_capture_mode) != ((0 as u32))))) {
            '__kf_loop_2: loop {
                '__kf_dw_2: {
                    tlv_status = hal_rx_status_get_tlv_info(((rx_tlv) as *mut core::ffi::c_void), ((ppdu_info) as *mut core::ffi::c_void), (*((*(pdev)).soc)).hal_soc, status_nbuf);
                    dp_rx_mon_update_dbg_ppdu_stats(ppdu_info, rx_mon_stats);
                    dp_rx_mon_enh_capture_process(pdev, tlv_status, status_nbuf, ppdu_info, (((&raw mut (nbuf_used))) as *mut bool));
                    dp_rx_mcopy_process_ppdu_info(pdev, ppdu_info, tlv_status);
                    rx_tlv = hal_rx_status_get_next_tlv(rx_tlv, (*(mon_pdev)).is_tlv_hdr_64_bit);
                    if core::hint::unlikely(((((((((((((rx_tlv) as usize as isize).wrapping_sub((rx_tlv_start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)) >= ((1472 as u64)))) || ((((((1472 as u64)).wrapping_sub(((((((((rx_tlv) as usize as isize).wrapping_sub((rx_tlv_start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)))) < ((((*(mon_pdev)).tlv_hdr_size) as u64)))))) {
                        break '__kf_loop_2;
                    }
                }
                if !(((((((((((tlv_status) == ((0 as u32)))) || (((tlv_status) == ((((5 as i32)) as u32)))))) || (((tlv_status) == ((((6 as i32)) as u32)))))) || (((tlv_status) == ((((10 as i32)) as u32)))))) || (((tlv_status) == ((((8 as i32)) as u32)))))) { break '__kf_loop_2; }
            }
        }
        dp_convert_enc_to_cdp_enc((((&raw mut (*(ppdu_info)).rx_user_status)) as *mut mon_rx_user_status), (*(ppdu_info)).user_id, (0 as u8));
        dp_mon_rx_stats_update_rssi_dbm_params(mon_pdev, ppdu_info);
        if core::hint::unlikely(((*(mon_pdev)).dp_peer_based_pktlog) != 0) {
            dp_rx_process_peer_based_pktlog(soc, ppdu_info, status_nbuf, (((*(pdev)).pdev_id) as u32));
        } else {
            if core::hint::unlikely((((((*(mon_pdev)).rx_pktlog_mode) as i32)) == ((1 as i32)))) {
                pktlog_mode = (((265 as i32)) as u32);
            } else {
                if core::hint::unlikely((((((*(mon_pdev)).rx_pktlog_mode) as i32)) == ((2 as i32)))) {
                    pktlog_mode = (((267 as i32)) as u32);
                }
            }
            if core::hint::unlikely(((pktlog_mode) != (((((1 as i32)).wrapping_neg()) as u32)))) {
                dp_wdi_event_handler(pktlog_mode, soc, ((status_nbuf) as *mut core::ffi::c_void), (((65535 as i32)) as u16), ((1 as i32)).wrapping_neg(), (*(pdev)).pdev_id);
            }
        }
        if core::hint::unlikely((((((((mon_rx_status::__bf_get_monitor_direct_used((((&raw mut (*(ppdu_info)).rx_status)) as *const mon_rx_status))) as i32)) != 0) && (((((*(mon_pdev)).neighbour_peers_added) as i32)) != 0))) && (!((*(mon_mac)).mvdev).is_null()))) {
            smart_mesh_status = dp_rx_handle_smart_mesh_mode(soc, pdev, ppdu_info, status_nbuf, ((mac_id) as u8));
            if (smart_mesh_status) != 0 {
                qdf_nbuf_free(status_nbuf);
            }
        } else {
            if core::hint::unlikely(((*(mon_pdev)).mcopy_mode) != 0) {
                dp_rx_process_mcopy_mode(soc, pdev, ppdu_info, tlv_status, status_nbuf);
            } else {
                if core::hint::unlikely(((rx_enh_capture_mode) != ((0 as u32)))) {
                    if (!(nbuf_used)) {
                        qdf_nbuf_free(status_nbuf);
                    }
                    if ((tlv_status) == ((((1 as i32)) as u32))) {
                        dp_rx_handle_enh_capture(soc, pdev, ppdu_info);
                    }
                } else {
                    qdf_nbuf_free(status_nbuf);
                }
            }
        }
        if core::hint::unlikely(((tlv_status) == ((((3 as i32)) as u32)))) {
            dp_rx_mon_deliver_non_std(soc, mac_id);
            dp_mon_rx_ppdu_status_reset(mon_mac);
        } else {
            if ((core::hint::likely(((tlv_status) == ((((1 as i32)) as u32))))) && (core::hint::likely((!(dp_rx_mon_check_phyrx_abort(pdev, ppdu_info)))))) {
                { let __lp = ((&raw mut (*(rx_mon_stats)).status_ppdu_done)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                dp_rx_mon_handle_mu_ul_info(ppdu_info);
                if core::hint::unlikely((((*(mon_pdev)).tx_capture_enabled) != ((0 as u32)))) {
                    dp_send_ack_frame_to_stack(soc, pdev, ppdu_info);
                }
                if core::hint::likely(((((((((*(mon_pdev)).enhanced_stats_en) as i32)) != 0) || (((*(mon_pdev)).mcopy_mode) != 0))) || (((((*(mon_pdev)).neighbour_peers_added) as i32)) != 0))) {
                    dp_rx_handle_ppdu_stats(soc, pdev, ppdu_info);
                } else {
                    if dp_cfr_rcc_mode_status(pdev) {
                        dp_rx_handle_cfr(soc, pdev, ppdu_info);
                    }
                }
                (*(mon_mac)).mon_ppdu_status = (((1 as i32)) as u32);
                if core::hint::unlikely((*(mon_pdev)).scan_spcl_vap_configured) {
                    dp_rx_mon_update_scan_spcl_vap_stats(pdev, ppdu_info, ((mac_id) as u8));
                }
                dp_rx_mon_update_user_ctrl_frame_stats(pdev, ppdu_info);
                if core::hint::unlikely((((((((*(mon_mac)).ppdu_info).rx_status).chan_num) as i32)) == ((0 as i32)))) {
                    (((*(mon_mac)).ppdu_info).rx_status).chan_num = (((*(mon_mac)).mon_chan_num) as u16);
                }
                if core::hint::unlikely((((((*(mon_mac)).ppdu_info).rx_status).chan_freq) == ((0 as u32)))) {
                    (((*(mon_mac)).ppdu_info).rx_status).chan_freq = (*(mon_mac)).mon_chan_freq;
                }
                if (!((*(mon_soc)).full_mon_mode)) {
                    dp_rx_mon_dest_process(soc, int_ctx, mac_id, quota);
                    dp_mon_rx_ppdu_status_reset(mon_mac);
                } else {
                    (*(mon_mac)).mon_ppdu_status = (0 as u32);
                }
            } else {
                dp_rx_mon_handle_ppdu_undecoded_metadata(soc, pdev, ppdu_info, mon_mac);
            }
        }
    }
    return;
}

// source line 649
#[inline(always)]
unsafe extern "C" fn dp_rx_mon_status_srng_process(mut soc: *mut dp_soc, mut int_ctx: *mut dp_intr, mut mac_id: u32, mut quota: u32) -> u32 {
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut mon_status_srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rxdma_mon_status_ring_entry: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut reap_status: u32 = 0 as u32;
    let mut work_done: u32 = 0 as u32;
    let mut mon_pdev: *mut dp_mon_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_pdev);
    let mut mon_mac: *mut dp_mon_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mon_mac);
    let mut hbi: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
    let mut status_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
    let mut status_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut paddr: u64 = 0 as u64;
    let mut buf_addr: u64 = 0 as u64;
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut hp: u32 = 0 as u32;
    let mut tp: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut desc_list: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut tail: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut num_alloc_desc: u32 = 0 as u32;
    let mut desc_list__1: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut tail__2: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut rx_desc_pool__3: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                pdev = dp_get_pdev_for_lmac_id(soc, mac_id);
                work_done = (0 as u32);
                if core::hint::unlikely((!(!(pdev).is_null()))) {
                    __qdf_trace_noop((((132 as i32)) as u32), ((b"%pK: pdev is null for mac_id = %d\0".as_ptr()) as *const u8), soc, mac_id);
                    return work_done;
                }
                mon_pdev = (*(pdev)).monitor_pdev;
                mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
                mon_status_srng = ((((*((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng) as *mut core::ffi::c_void);
                if core::hint::unlikely((((!(!(mon_status_srng).is_null()))) || ((!(hal_srng_initialized(((mon_status_srng) as *mut hal_ring_handle))))))) {
                    qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s %d : HAL Monitor Status Ring Init Failed -- %pK\0".as_ptr()) as *const u8), ((b"dp_rx_mon_status_srng_process\0".as_ptr()) as *const u8), (679 as i32), mon_status_srng);
                    return work_done;
                }
                hal_soc = (*(soc)).hal_soc;
                if core::hint::unlikely((dp_srng_access_start(int_ctx, soc, ((mon_status_srng) as *mut hal_ring_handle))) != 0) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(core::hint::likely(((!({ let __v: *mut core::ffi::c_void = hal_srng_src_peek_n_get_next(hal_soc, ((mon_status_srng) as *mut hal_ring_handle)); rxdma_mon_status_ring_entry = __v; __v }).is_null()) && (({ let __old = quota; let __nv = (__old).wrapping_sub(1); quota = __nv; __old }) != 0))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_status)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
                buf_addr = (((((((*((((rxdma_mon_status_ring_entry) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((4294967295 as u32)))) as u64)) | ((((((((*((((rxdma_mon_status_ring_entry) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((((255 as i32)) as u32)))) as u64)) << (((32 as i32)) as u32))));
                if core::hint::likely((buf_addr) != 0) {
                    hal_rx_buf_cookie_rbm_get((*(soc)).hal_soc, ((rxdma_mon_status_ring_entry) as *mut u32), (((&raw mut (hbi))) as *mut hal_buf_info));
                    rx_desc = dp_rx_cookie_2_va_mon_status(soc, (hbi).sw_cookie);
                    dp_rx_mon_status_ring_record_entry(soc, (0 as u32), ((rxdma_mon_status_ring_entry) as *mut hal_ring_desc), rx_desc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                    {
                        if core::hint::unlikely((!(!(rx_desc).is_null()))) {
                            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"rx_desc\0".as_ptr()) as *mut u8), ((b"dp_rx_mon_status_srng_process\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/1.0/dp_rx_mon_status_1.0.c\0".as_ptr()) as *mut u8), (722 as i32)) };
                            dump_stack();
                            {
                                {
                                }
                            }
                        }
                    }
                    if core::hint::unlikely((!(dp_rx_desc_paddr_sanity_check(rx_desc, buf_addr)))) {
                        {
                            if core::hint::likely(!(soc).is_null()) {
                                { let __lp = ((&raw mut ((((*(soc)).stats).rx).err).nbuf_sanity_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        hal_srng_src_get_next(((hal_soc) as *mut core::ffi::c_void), ((mon_status_srng) as *mut hal_ring_handle));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    status_nbuf = (*(rx_desc)).nbuf;
                    qdf_nbuf_sync_for_cpu((*(soc)).osdev, status_nbuf, (((2 as i32)) as u32));
                    status_buf = qdf_nbuf_data(status_nbuf);
                    status = hal_get_rx_status_done(status_buf);
                    if core::hint::unlikely(((status) != ((0 as u32)))) {
                        hal_get_sw_hptp(((hal_soc) as *mut core::ffi::c_void), ((mon_status_srng) as *mut hal_ring_handle), (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: tlv tag status error hp:%u, tp:%u\0".as_ptr()) as *const u8), ((b"dp_rx_mon_status_srng_process\0".as_ptr()) as *const u8), hp, tp);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        reap_status = dp_rx_mon_handle_status_buf_done(pdev, mon_status_srng, ((mac_id) as u8));
                        if core::hint::unlikely(((reap_status) == ((0 as u32)))) {
                            __kforge_lbl = 1; continue '__kforge_sm;
                        } else {
                            if core::hint::unlikely(((reap_status) == ((((4 as i32)) as u32)))) {
                                if (!((dp_rx_desc::__bf_get_unmapped(((rx_desc) as *const dp_rx_desc))) != 0)) {
                                    qdf_nbuf_unmap_nbytes_single((*(soc)).osdev, status_nbuf, (((2 as i32)) as u32), (((*(rx_desc_pool)).buf_size) as i32));
                                    dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                                }
                                qdf_nbuf_free(status_nbuf);
                                __kforge_lbl = 2; continue '__kforge_sm;
                            }
                        }
                    }
                    qdf_nbuf_set_pktlen(status_nbuf, (((1472 as u64)) as u32));
                    if core::hint::likely((!((dp_rx_desc::__bf_get_unmapped(((rx_desc) as *const dp_rx_desc))) != 0))) {
                        qdf_nbuf_unmap_nbytes_single((*(soc)).osdev, status_nbuf, (((2 as i32)) as u32), (((*(rx_desc_pool)).buf_size) as i32));
                        dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                    }
                    qdf_nbuf_queue_add((((&raw mut (*(mon_mac)).rx_status_q)) as *mut __qdf_nbuf_qhead), status_nbuf);
                    dp_rx_mon_status_ring_record_entry(soc, (((1 as i32)) as u32), ((rxdma_mon_status_ring_entry) as *mut hal_ring_desc), rx_desc, status_nbuf);
                } else {
                    desc_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
                    tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
                    num_alloc_desc = ((dp_rx_get_free_desc_list(soc, mac_id, rx_desc_pool, (((1 as i32)) as u16), (((&raw mut (desc_list))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t))) as u32);
                    if core::hint::unlikely(((num_alloc_desc) == ((0 as u32)))) {
                        { let __old = work_done; let __nv = (__old).wrapping_add(1); work_done = __nv; __old };
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    rx_desc = (((&raw mut (*(desc_list)).rx_desc)) as *mut dp_rx_desc);
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: buf_replenish
            2 => {
                status_nbuf = dp_rx_nbuf_prepare(soc, pdev);
                if core::hint::unlikely((!(!(status_nbuf).is_null()))) {
                    desc_list__1 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
                    tail__2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
                    rx_desc_pool__3 = (((((((&raw mut (*(soc)).rx_desc_status)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
                    { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: fail to allocate or map qdf_nbuf\0".as_ptr()) as *const u8), ((b"dp_rx_mon_status_srng_process\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                    __dp_rx_add_to_free_desc_list((((&raw mut (desc_list__1))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail__2))) as *mut *mut dp_rx_desc_list_elem_t), rx_desc, ((b"dp_rx_mon_status_srng_process\0".as_ptr()) as *const u8));
                    dp_rx_add_desc_list_to_free_list(soc, (((&raw mut (desc_list__1))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail__2))) as *mut *mut dp_rx_desc_list_elem_t), ((mac_id) as u16), rx_desc_pool__3);
                    hal_rxdma_buff_addr_info_set(hal_soc, rxdma_mon_status_ring_entry, (0 as u64), (0 as u32), (((((*(soc)).wbm_sw0_bm_id).wrapping_add((((3 as i32)) as u32)))) as u8));
                    { let __old = work_done; let __nv = (__old).wrapping_add(1); work_done = __nv; __old };
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                paddr = qdf_nbuf_get_frag_paddr(status_nbuf, (0 as u32));
                (*(rx_desc)).nbuf = status_nbuf;
                dp_rx_desc::__bf_set_in_use(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
                dp_rx_desc::__bf_set_unmapped(((rx_desc) as *mut dp_rx_desc), (0 as u8));
                hal_rxdma_buff_addr_info_set(hal_soc, rxdma_mon_status_ring_entry, paddr, (*(rx_desc)).cookie, (((((*(soc)).wbm_sw0_bm_id).wrapping_add((((3 as i32)) as u32)))) as u8));
                hal_srng_src_get_next(((hal_soc) as *mut core::ffi::c_void), ((mon_status_srng) as *mut hal_ring_handle));
                { let __old = work_done; let __nv = (__old).wrapping_add(1); work_done = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: done
            4 => {
                dp_srng_access_end(int_ctx, soc, ((mon_status_srng) as *mut hal_ring_handle));
                return work_done;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_mon_status_process(mut soc: *mut dp_soc, mut int_ctx: *mut dp_intr, mut mac_id: u32, mut quota: u32) -> u32 {
    let mut work_done: u32 = dp_rx_mon_status_srng_process(soc, int_ctx, mac_id, quota);
    { let __old = quota; let __nv = __old.wrapping_sub(work_done); quota = __nv; __nv };
    dp_rx_mon_status_process_tlv(soc, int_ctx, mac_id, quota);
    return work_done;
}

// source line 884
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_status_buffers_alloc(mut pdev: *mut dp_pdev, mut mac_id: u32) -> u32 {
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mon_status_ring: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut num_entries: u32 = 0 as u32;
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut desc_list: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut tail: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    mon_status_ring = (((((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng);
    num_entries = (*(mon_status_ring)).num_entries;
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_status)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Mon RX Desc Pool[%d] entries=%u\0".as_ptr()) as *const u8), ((pdev_id) as i32), num_entries);
    return dp_rx_mon_status_buffers_replenish(soc, mac_id, mon_status_ring, rx_desc_pool, num_entries, (((&raw mut (desc_list))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), (((((*(soc)).wbm_sw0_bm_id).wrapping_add((((3 as i32)) as u32)))) as u8));
}

// source line 910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_status_desc_pool_alloc(mut pdev: *mut dp_pdev, mut mac_id: u32) -> u32 {
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mon_status_ring: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut num_entries: u32 = 0 as u32;
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    mon_status_ring = (((((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng);
    num_entries = (*(mon_status_ring)).num_entries;
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_status)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Mon RX Desc Pool[%d] entries=%u\0".as_ptr()) as *const u8), ((pdev_id) as i32), num_entries);
    (*(rx_desc_pool)).desc_type = (((8 as i32)) as u32);
    return dp_rx_desc_pool_alloc(soc, ((num_entries).wrapping_add((((1 as i32)) as u32))), rx_desc_pool);
}

// source line 931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_status_desc_pool_init(mut pdev: *mut dp_pdev, mut mac_id: u32) {
    let mut i: u32 = 0 as u32;
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mon_status_ring: *mut dp_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_srng);
    let mut num_entries: u32 = 0 as u32;
    let mut rx_desc_pool: *mut rx_desc_pool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_desc_pool);
    let mut mon_pdev: *mut dp_mon_pdev = (*(pdev)).monitor_pdev;
    let mut mon_mac: *mut dp_mon_mac = dp_get_mon_mac(pdev, ((mac_id) as u8));
    mon_status_ring = (((((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))) as *mut dp_srng);
    num_entries = (*(mon_status_ring)).num_entries;
    rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_status)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Mon RX Desc status Pool[%d] init entries=%u\0".as_ptr()) as *const u8), ((pdev_id) as i32), num_entries);
    (*(rx_desc_pool)).owner = (((((*(soc)).wbm_sw0_bm_id).wrapping_add((((3 as i32)) as u32)))) as u8);
    (*(rx_desc_pool)).buf_size = (((1472 as u64)) as u16);
    (*(rx_desc_pool)).buf_alignment = (((128 as i32)) as u8);
    dp_rx_enable_mon_dest_frag(rx_desc_pool, ((0 as i32)) != 0);
    dp_rx_desc_pool_init(soc, mac_id, ((num_entries).wrapping_add((((1 as i32)) as u32))), rx_desc_pool);
    qdf_nbuf_queue_init((((&raw mut (*(mon_mac)).rx_status_q)) as *mut __qdf_nbuf_qhead));
    (*(mon_mac)).mon_ppdu_status = (0 as u32);
    qdf_mem_zero((((((&raw mut (*(mon_mac)).ppdu_info)) as *mut hal_rx_ppdu_info)) as *mut core::ffi::c_void), (((15168u64)) as u32));
    (((*(mon_mac)).ppdu_info).com_info).last_ppdu_id = (4294967295 as u32);
    qdf_mem_zero((((((&raw mut (*(mon_mac)).rx_mon_stats)) as *mut cdp_pdev_mon_stats)) as *mut core::ffi::c_void), (((3052u64)) as u32));
    dp_rx_mon_init_dbg_ppdu_stats((((&raw mut (*(mon_mac)).ppdu_info)) as *mut hal_rx_ppdu_info), (((&raw mut (*(mon_mac)).rx_mon_stats)) as *mut cdp_pdev_mon_stats));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((37 as i32)) as u32)))) { break '__kf_loop_1; }
            qdf_nbuf_queue_init((((((((&raw mut (*(mon_pdev)).mpdu_q)) as *mut __qdf_nbuf_qhead)).wrapping_offset((i) as isize))) as *mut __qdf_nbuf_qhead));
            (*((((&raw mut (*(mon_pdev)).is_mpdu_hdr)) as *mut bool)).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
        }
    }
    qdf_mem_zero((((((&raw mut (*(mon_pdev)).msdu_list)) as *mut msdu_list)) as *mut core::ffi::c_void), (((24u64)) as u32));
    (*(mon_pdev)).rx_enh_capture_mode = (0 as u8);
}

// source line 988
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_status_desc_pool_deinit(mut pdev: *mut dp_pdev, mut mac_id: u32) {
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_status)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Mon RX Desc status Pool[%d] deinit\0".as_ptr()) as *const u8), ((pdev_id) as i32));
    dp_rx_desc_pool_deinit(soc, rx_desc_pool, mac_id);
}

// source line 1001
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_status_desc_pool_free(mut pdev: *mut dp_pdev, mut mac_id: u32) {
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_status)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Mon RX Status Desc Pool Free pdev[%d]\0".as_ptr()) as *const u8), ((pdev_id) as i32));
    dp_rx_desc_pool_free(soc, rx_desc_pool);
}

// source line 1014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_pdev_mon_status_buffers_free(mut pdev: *mut dp_pdev, mut mac_id: u32) {
    let mut pdev_id: u8 = (*(pdev)).pdev_id;
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_status)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Mon RX Status Desc Pool Free pdev[%d]\0".as_ptr()) as *const u8), ((pdev_id) as i32));
    dp_rx_desc_nbuf_free(soc, rx_desc_pool, ((1 as i32)) != 0);
}

// source line 1045
#[inline(always)]
unsafe extern "C" fn dp_rx_mon_status_buffers_replenish(mut dp_soc: *mut dp_soc, mut mac_id: u32, mut dp_rxdma_srng: *mut dp_srng, mut rx_desc_pool: *mut rx_desc_pool, mut num_req_buffers: u32, mut desc_list: *mut *mut dp_rx_desc_list_elem_t, mut tail: *mut *mut dp_rx_desc_list_elem_t, mut owner: u8) -> u32 {
    let mut num_alloc_desc: u32 = 0 as u32;
    let mut num_desc_to_free: u16 = (0 as u16);
    let mut num_entries_avail: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    let mut sync_hw_ptr: i32 = (1 as i32);
    let mut paddr: u64 = 0 as u64;
    let mut rx_netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut rxdma_ring_entry: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut next: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
    let mut rxdma_srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dp_pdev: *mut dp_pdev = dp_get_pdev_for_lmac_id(dp_soc, mac_id);
    let mut hp: u32 = 0 as u32;
    let mut tp: u32 = 0 as u32;
    if (!(!(dp_pdev).is_null())) {
        __qdf_trace_noop((((132 as i32)) as u32), ((b"%pK: pdev is null for mac_id = %d\0".as_ptr()) as *const u8), dp_soc, mac_id);
        return (((16 as i32)) as u32);
    }
    rxdma_srng = (((*(dp_rxdma_srng)).hal_srng) as *mut core::ffi::c_void);
    __qdf_trace_noop((((132 as i32)) as u32), ((b"%pK: requested %d buffers for replenish\0".as_ptr()) as *const u8), dp_soc, num_req_buffers);
    if (!(!((*(desc_list))).is_null())) {
        num_alloc_desc = ((dp_rx_get_free_desc_list(dp_soc, mac_id, rx_desc_pool, ((num_req_buffers) as u16), desc_list, tail)) as u32);
        if (!((num_alloc_desc) != 0)) {
            qdf_trace_msg((((132 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: no free rx_descs in freelist\0".as_ptr()) as *const u8), ((b"dp_rx_mon_status_buffers_replenish\0".as_ptr()) as *const u8), dp_soc);
            return (((2 as i32)) as u32);
        }
        __qdf_trace_noop((((132 as i32)) as u32), ((b"%pK: %d rx desc allocated\0".as_ptr()) as *const u8), dp_soc, num_alloc_desc);
        num_req_buffers = num_alloc_desc;
    }
    hal_srng_access_start((*(dp_soc)).hal_soc, ((rxdma_srng) as *mut hal_ring_handle));
    num_entries_avail = hal_srng_src_num_avail((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), ((rxdma_srng) as *mut hal_ring_handle), sync_hw_ptr);
    __qdf_trace_noop((((132 as i32)) as u32), ((b"%pK: no of available entries in rxdma ring: %d\0".as_ptr()) as *const u8), dp_soc, num_entries_avail);
    if ((num_entries_avail) < (num_req_buffers)) {
        num_desc_to_free = ((((num_req_buffers).wrapping_sub(num_entries_avail))) as u16);
        num_req_buffers = num_entries_avail;
    }
    '__kf_loop_1: while ((count) <= (num_req_buffers)) {
        rx_netbuf = dp_rx_nbuf_prepare(dp_soc, dp_pdev);
        if core::hint::unlikely((!(!(rx_netbuf).is_null()))) {
            hal_get_sw_hptp((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), ((rxdma_srng) as *mut hal_ring_handle), (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: qdf_nbuf allocate or map fail, count %d hp:%u tp:%u\0".as_ptr()) as *const u8), ((b"dp_rx_mon_status_buffers_replenish\0".as_ptr()) as *const u8), dp_soc, count, hp, tp);
            hal_srng_src_dec_hp((*(dp_soc)).hal_soc, ((rxdma_srng) as *mut hal_ring_handle));
            hal_get_sw_hptp((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), ((rxdma_srng) as *mut hal_ring_handle), (((&raw mut (tp))) as *mut u32), (((&raw mut (hp))) as *mut u32));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HP adjusted to proper buffer index, hp:%u tp:%u\0".as_ptr()) as *const u8), ((b"dp_rx_mon_status_buffers_replenish\0".as_ptr()) as *const u8), hp, tp);
            break '__kf_loop_1;
        }
        paddr = qdf_nbuf_get_frag_paddr(rx_netbuf, (0 as u32));
        next = (*((*(desc_list)))).next;
        rxdma_ring_entry = hal_srng_src_get_cur_hp_n_move_next((*(dp_soc)).hal_soc, ((rxdma_srng) as *mut hal_ring_handle));
        if core::hint::unlikely((!(!(rxdma_ring_entry).is_null()))) {
            qdf_trace_msg((((132 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pK: rxdma_ring_entry is NULL, count - %d\0".as_ptr()) as *const u8), ((b"dp_rx_mon_status_buffers_replenish\0".as_ptr()) as *const u8), dp_soc, count);
            qdf_nbuf_unmap_nbytes_single((*(dp_soc)).osdev, rx_netbuf, (((2 as i32)) as u32), (((*(rx_desc_pool)).buf_size) as i32));
            qdf_nbuf_free(rx_netbuf);
            break '__kf_loop_1;
        }
        ((*((*(desc_list)))).rx_desc).nbuf = rx_netbuf;
        dp_rx_desc::__bf_set_in_use((((&raw mut (*((*(desc_list)))).rx_desc)) as *mut dp_rx_desc), (((1 as i32)) as u8));
        dp_rx_desc::__bf_set_unmapped((((&raw mut (*((*(desc_list)))).rx_desc)) as *mut dp_rx_desc), (0 as u8));
        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        hal_rxdma_buff_addr_info_set((*(dp_soc)).hal_soc, rxdma_ring_entry, paddr, ((*((*(desc_list)))).rx_desc).cookie, owner);
        __qdf_trace_noop((((132 as i32)) as u32), ((b"%pK: rx_desc=%pK, cookie=%d, nbuf=%pK, paddr=%pK\0".as_ptr()) as *const u8), dp_soc, (((&raw mut (*((*(desc_list)))).rx_desc)) as *mut dp_rx_desc), ((*((*(desc_list)))).rx_desc).cookie, rx_netbuf, ((paddr) as *mut core::ffi::c_void));
        (*(desc_list)) = next;
    }
    hal_srng_access_end((((*(dp_soc)).hal_soc) as *mut core::ffi::c_void), ((rxdma_srng) as *mut hal_ring_handle));
    __qdf_trace_noop((((132 as i32)) as u32), ((b"%pK: successfully replenished %d buffers\0".as_ptr()) as *const u8), dp_soc, num_req_buffers);
    __qdf_trace_noop((((132 as i32)) as u32), ((b"%pK: %d rx desc added back to free list\0".as_ptr()) as *const u8), dp_soc, ((num_desc_to_free) as i32));
    if !((*(desc_list))).is_null() {
        dp_rx_add_desc_list_to_free_list(dp_soc, desc_list, tail, ((mac_id) as u16), rx_desc_pool);
    }
    return (0 as u32);
}

// source line 1206
unsafe extern "C" fn dp_mon_status_srng_drop_for_mac(mut pdev: *mut dp_pdev, mut mac_id: u32, mut quota: u32) -> u32 {
    let mut soc: *mut dp_soc = (*(pdev)).soc;
    let mut mon_status_srng: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hal_soc: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut ring_desc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut reap_cnt: u32 = (0 as u32);
    if core::hint::unlikely((((!(!(soc).is_null()))) || ((!(!((*(soc)).hal_soc).is_null()))))) {
        return reap_cnt;
    }
    mon_status_srng = ((((*((((&raw mut (*(soc)).rxdma_mon_status_ring)) as *mut dp_srng)).wrapping_offset((mac_id) as isize))).hal_srng) as *mut core::ffi::c_void);
    if core::hint::unlikely((((!(!(mon_status_srng).is_null()))) || ((!(hal_srng_initialized(((mon_status_srng) as *mut hal_ring_handle))))))) {
        return reap_cnt;
    }
    hal_soc = (*(soc)).hal_soc;
    if core::hint::unlikely((hal_srng_access_start(hal_soc, ((mon_status_srng) as *mut hal_ring_handle))) != 0) {
        return reap_cnt;
    }
    '__kf_loop_1: while ((((!({ let __v: *mut core::ffi::c_void = hal_srng_src_peek_n_get_next(hal_soc, ((mon_status_srng) as *mut hal_ring_handle)); ring_desc = __v; __v }).is_null()) && (((reap_cnt) < ((((64 as i32)) as u32)))))) && (({ let __old = quota; let __nv = (__old).wrapping_sub(1); quota = __nv; __old }) != 0)) {
        let mut buf_addr: u64 = 0 as u64;
        let mut hbi: hal_buf_info = core::mem::zeroed::<hal_buf_info>();
        let mut rx_desc: *mut dp_rx_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc);
        let mut status_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        let mut status_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        let mut reap_status: u32 = 0 as u32;
        let mut iova: u64 = 0 as u64;
        let mut rx_desc_pool: *mut rx_desc_pool = (((((((&raw mut (*(soc)).rx_desc_status)) as *mut rx_desc_pool)).wrapping_offset((mac_id) as isize))) as *mut rx_desc_pool);
        buf_addr = (((((((*((((ring_desc) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) & ((4294967295 as u32)))) as u64)) | ((((((((*((((ring_desc) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) & ((((255 as i32)) as u32)))) as u64)) << (((32 as i32)) as u32))));
        if core::hint::likely((buf_addr) != 0) {
            hal_rx_buf_cookie_rbm_get((*(soc)).hal_soc, ((ring_desc) as *mut u32), (((&raw mut (hbi))) as *mut hal_buf_info));
            rx_desc = dp_rx_cookie_2_va_mon_status(soc, (hbi).sw_cookie);
            {
                if core::hint::unlikely((!(!(rx_desc).is_null()))) {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"rx_desc\0".as_ptr()) as *mut u8), ((b"dp_mon_status_srng_drop_for_mac\0".as_ptr()) as *const u8), ((b"cmn/dp/wifi3.0/monitor/1.0/dp_rx_mon_status_1.0.c\0".as_ptr()) as *mut u8), (1253 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            status_nbuf = (*(rx_desc)).nbuf;
            qdf_nbuf_sync_for_cpu((*(soc)).osdev, status_nbuf, (((2 as i32)) as u32));
            status_buf = qdf_nbuf_data(status_nbuf);
            if ((hal_get_rx_status_done(status_buf)) != ((0 as u32))) {
                reap_status = dp_rx_mon_handle_status_buf_done(pdev, mon_status_srng, ((mac_id) as u8));
                if ((reap_status) == ((0 as u32))) {
                    break '__kf_loop_1;
                }
            }
            qdf_nbuf_unmap_nbytes_single((*(soc)).osdev, status_nbuf, (((2 as i32)) as u32), (((*(rx_desc_pool)).buf_size) as i32));
            qdf_nbuf_free(status_nbuf);
        } else {
            let mut rx_desc_elem: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
            qdf_spin_lock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock), ((b"dp_mon_status_srng_drop_for_mac\0".as_ptr()) as *const u8));
            if (!(!((*(rx_desc_pool)).freelist).is_null())) {
                qdf_spin_unlock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock));
                break '__kf_loop_1;
            }
            rx_desc_elem = (*(rx_desc_pool)).freelist;
            (*(rx_desc_pool)).freelist = (*((*(rx_desc_pool)).freelist)).next;
            qdf_spin_unlock_bh((((&raw mut (*(rx_desc_pool)).lock)) as *mut qdf_spinlock));
            rx_desc = (((&raw mut (*(rx_desc_elem)).rx_desc)) as *mut dp_rx_desc);
        }
        status_nbuf = dp_rx_nbuf_prepare(soc, pdev);
        if core::hint::unlikely((!(!(status_nbuf).is_null()))) {
            let mut desc_list: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
            let mut tail: *mut dp_rx_desc_list_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_desc_list_elem_t);
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: fail to allocate or map nbuf\0".as_ptr()) as *const u8), ((b"dp_mon_status_srng_drop_for_mac\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            __dp_rx_add_to_free_desc_list((((&raw mut (desc_list))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), rx_desc, ((b"dp_mon_status_srng_drop_for_mac\0".as_ptr()) as *const u8));
            dp_rx_add_desc_list_to_free_list(soc, (((&raw mut (desc_list))) as *mut *mut dp_rx_desc_list_elem_t), (((&raw mut (tail))) as *mut *mut dp_rx_desc_list_elem_t), ((mac_id) as u16), rx_desc_pool);
            hal_rxdma_buff_addr_info_set(hal_soc, ring_desc, (0 as u64), (0 as u32), (((((*(soc)).wbm_sw0_bm_id).wrapping_add((((3 as i32)) as u32)))) as u8));
            break '__kf_loop_1;
        }
        iova = qdf_nbuf_get_frag_paddr(status_nbuf, (0 as u32));
        (*(rx_desc)).nbuf = status_nbuf;
        dp_rx_desc::__bf_set_in_use(((rx_desc) as *mut dp_rx_desc), (((1 as i32)) as u8));
        hal_rxdma_buff_addr_info_set(hal_soc, ring_desc, iova, (*(rx_desc)).cookie, (((((*(soc)).wbm_sw0_bm_id).wrapping_add((((3 as i32)) as u32)))) as u8));
        { let __old = reap_cnt; let __nv = (__old).wrapping_add(1); reap_cnt = __nv; __old };
        hal_srng_src_get_next(((hal_soc) as *mut core::ffi::c_void), ((mon_status_srng) as *mut hal_ring_handle));
    }
    hal_srng_access_end(((hal_soc) as *mut core::ffi::c_void), ((mon_status_srng) as *mut hal_ring_handle));
    return reap_cnt;
}

// source line 1338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_mon_drop_packets_for_mac(mut pdev: *mut dp_pdev, mut mac_id: u32, mut quota: u32, mut force_flush: bool) -> u32 {
    let mut work_done: u32 = dp_mon_status_srng_drop_for_mac(pdev, mac_id, quota);
    dp_mon_dest_srng_drop_for_mac(pdev, mac_id, force_flush);
    return work_done;
}

