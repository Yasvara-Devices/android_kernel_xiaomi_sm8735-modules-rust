// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_resource_mgr
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_resource_mgr.c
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
    pub static mut dp_resource_map: [wlan_dp_resource_map; 2] = unsafe { { let mut __init: [wlan_dp_resource_map; 2] = core::mem::zeroed();
__init[0].resource_level = (0 as u32);
__init[0].max_tput = (((2400 as i32)) as u16);
__init[0].num_rx_buffers = (((6144 as i32)) as u16);
__init[1].resource_level = (((1 as i32)) as u32);
__init[1].max_tput = (((5900 as i32)) as u16);
__init[1].num_rx_buffers = (((16383 as i32)) as u16);
__init } };
}
use __globals::dp_resource_map;

// source line 20
unsafe extern "C" fn wlan_dp_resource_mgr_phymode_to_tput(mut phymode: u32) -> u64 {
    match ((phymode) as i128) {
        1 => '__kf_sw_1: {
            return (((54 as i32)) as u64);
        },
        2 => '__kf_sw_1: {
            return (((12 as i32)) as u64);
        },
        3 => '__kf_sw_1: {
            return (((54 as i32)) as u64);
        },
        4 => '__kf_sw_1: {
            return (((54 as i32)) as u64);
        },
        5 => '__kf_sw_1: {
            return (((150 as i32)) as u64);
        },
        6 => '__kf_sw_1: {
            return (((150 as i32)) as u64);
        },
        7 => '__kf_sw_1: {
            return (((300 as i32)) as u64);
        },
        8 => '__kf_sw_1: {
            return (((300 as i32)) as u64);
        },
        9 => '__kf_sw_1: {
            return (((300 as i32)) as u64);
        },
        10 => '__kf_sw_1: {
            return (((300 as i32)) as u64);
        },
        11 => '__kf_sw_1: {
            return (((275 as i32)) as u64);
        },
        12 => '__kf_sw_1: {
            return (((275 as i32)) as u64);
        },
        13 => '__kf_sw_1: {
            return (((550 as i32)) as u64);
        },
        14 => '__kf_sw_1: {
            return (((550 as i32)) as u64);
        },
        15 => '__kf_sw_1: {
            return (((550 as i32)) as u64);
        },
        16 => '__kf_sw_1: {
            return (((550 as i32)) as u64);
        },
        17 => '__kf_sw_1: {
            return (((1100 as i32)) as u64);
        },
        18 => '__kf_sw_1: {
            return (((1100 as i32)) as u64);
        },
        19 => '__kf_sw_1: {
            return (((2200 as i32)) as u64);
        },
        20 => '__kf_sw_1: {
            return (((2200 as i32)) as u64);
        },
        21 => '__kf_sw_1: {
            return (((300 as i32)) as u64);
        },
        22 => '__kf_sw_1: {
            return (((300 as i32)) as u64);
        },
        23 => '__kf_sw_1: {
            return (((600 as i32)) as u64);
        },
        24 => '__kf_sw_1: {
            return (((600 as i32)) as u64);
        },
        25 => '__kf_sw_1: {
            return (((600 as i32)) as u64);
        },
        26 => '__kf_sw_1: {
            return (((600 as i32)) as u64);
        },
        27 => '__kf_sw_1: {
            return (((1200 as i32)) as u64);
        },
        28 => '__kf_sw_1: {
            return (((1200 as i32)) as u64);
        },
        29 => '__kf_sw_1: {
            return (((2400 as i32)) as u64);
        },
        30 => '__kf_sw_1: {
            return (((2400 as i32)) as u64);
        },
        31 => '__kf_sw_1: {
            return (((368 as i32)) as u64);
        },
        32 => '__kf_sw_1: {
            return (((368 as i32)) as u64);
        },
        33 => '__kf_sw_1: {
            return (((737 as i32)) as u64);
        },
        34 => '__kf_sw_1: {
            return (((737 as i32)) as u64);
        },
        35 => '__kf_sw_1: {
            return (((737 as i32)) as u64);
        },
        36 => '__kf_sw_1: {
            return (((737 as i32)) as u64);
        },
        37 => '__kf_sw_1: {
            return (((1475 as i32)) as u64);
        },
        38 => '__kf_sw_1: {
            return (((1475 as i32)) as u64);
        },
        39 => '__kf_sw_1: {
            return (((2950 as i32)) as u64);
        },
        40 => '__kf_sw_1: {
            return (((5900 as i32)) as u64);
        },
        _ => '__kf_sw_1: {
            return (((2400 as i32)) as u64);
        },
    }
    0 as u64
}

// source line 111
unsafe extern "C" fn wlan_dp_resource_mgr_post_upscale_resource_req(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx) {
    let mut cdp_soc: *mut cdp_soc_t = (*((*(rsrc_ctx)).dp_ctx)).cdp_soc;
    let mut refill_thread: *mut dp_rx_refill_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_refill_thread);
    let mut dp_ext_hdl: *mut dp_txrx_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_handle);
    dp_ext_hdl = ((cdp_soc_get_dp_txrx_handle(cdp_soc)) as *mut dp_txrx_handle);
    refill_thread = (((&raw mut (*(dp_ext_hdl)).refill_thread)) as *mut dp_rx_refill_thread);
    qdf_atomic_clear_bit((32 as i32), (((((&raw mut (*(refill_thread)).event_flag)) as *mut u64)) as *mut u64));
    __qdf_set_bit((((16 as i32)) as u32), (((&raw mut (*(refill_thread)).event_flag)) as *mut u64));
    __qdf_set_bit((((1 as i32)) as u32), (((&raw mut (*(refill_thread)).event_flag)) as *mut u64));
    __wake_up((((&raw mut (*(refill_thread)).wait_q)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 133
unsafe extern "C" fn wlan_dp_resource_mgr_post_downscale_resource_req(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx, mut delay_req: bool) {
    let mut cdp_soc: *mut cdp_soc_t = (*((*(rsrc_ctx)).dp_ctx)).cdp_soc;
    let mut refill_thread: *mut dp_rx_refill_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_refill_thread);
    let mut dp_ext_hdl: *mut dp_txrx_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_handle);
    if (*(rsrc_ctx)).refill_thread_deinit {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Downscale not required as refill de-init done\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_post_downscale_resource_req\0".as_ptr()) as *const u8));
        return;
    }
    if delay_req {
        qdf_timer_mod((((&raw mut (*(rsrc_ctx)).timer)) as *mut __qdf_timer_t), (1000 as i32));
        return;
    }
    dp_ext_hdl = ((cdp_soc_get_dp_txrx_handle(cdp_soc)) as *mut dp_txrx_handle);
    refill_thread = (((&raw mut (*(dp_ext_hdl)).refill_thread)) as *mut dp_rx_refill_thread);
    qdf_atomic_clear_bit((16 as i32), (((((&raw mut (*(refill_thread)).event_flag)) as *mut u64)) as *mut u64));
    __qdf_set_bit((((32 as i32)) as u32), (((&raw mut (*(refill_thread)).event_flag)) as *mut u64));
    __qdf_set_bit((((1 as i32)) as u32), (((&raw mut (*(refill_thread)).event_flag)) as *mut u64));
    __wake_up((((&raw mut (*(refill_thread)).wait_q)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 172
unsafe extern "C" fn wlan_dp_resource_mgr_timer_handler(mut arg: *mut core::ffi::c_void) {
    let mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx = ((arg) as *mut wlan_dp_resource_mgr_ctx);
    let mut cdp_soc: *mut cdp_soc_t = (*((*(rsrc_ctx)).dp_ctx)).cdp_soc;
    let mut rsrc_level: u32 = 0 as u32;
    let mut cur_req_rx_buff_descs: u64 = 0 as u64;
    let mut req_rx_buff_descs: u64 = 0 as u64;
    let mut in_use_rx_buff_descs: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    status = cdp_get_num_buff_descs_info(cdp_soc, (((&raw mut (cur_req_rx_buff_descs))) as *mut u64), (((&raw mut (in_use_rx_buff_descs))) as *mut u64), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to fetch DP rx desc info\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_timer_handler\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock), ((b"wlan_dp_resource_mgr_timer_handler\0".as_ptr()) as *const u8));
    rsrc_level = (*(rsrc_ctx)).cur_resource_level;
    req_rx_buff_descs = ((((*((((&raw mut (*(rsrc_ctx)).cur_rsrc_map)) as *mut wlan_dp_resource_map)).wrapping_offset((rsrc_level) as isize))).num_rx_buffers) as u64);
    if ((cur_req_rx_buff_descs) > (req_rx_buff_descs)) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Downscale required cur_rx_buf:%llu to req_rx_buf:%llu\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_timer_handler\0".as_ptr()) as *const u8), cur_req_rx_buff_descs, req_rx_buff_descs);
        wlan_dp_resource_mgr_post_downscale_resource_req(rsrc_ctx, ((0 as i32)) != 0);
    }
    qdf_spin_unlock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock));
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_resource_mgr_downscale_resources() {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    let mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx = (*(dp_ctx)).rsrc_mgr_ctx;
    let mut cdp_soc: *mut cdp_soc_t = (*(dp_ctx)).cdp_soc;
    let mut rsrc_level: u32 = 0 as u32;
    let mut cur_req_rx_buff_descs: u64 = 0 as u64;
    let mut req_rx_buff_descs: u64 = 0 as u64;
    let mut in_use_rx_buff_descs: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    if (!(!(rsrc_ctx).is_null())) {
        return;
    }
    status = cdp_get_num_buff_descs_info(cdp_soc, (((&raw mut (cur_req_rx_buff_descs))) as *mut u64), (((&raw mut (in_use_rx_buff_descs))) as *mut u64), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to fetch DP rx desc info\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_downscale_resources\0".as_ptr()) as *const u8));
        return;
    }
    rsrc_level = (*(rsrc_ctx)).cur_resource_level;
    req_rx_buff_descs = ((((*((((&raw mut (*(rsrc_ctx)).cur_rsrc_map)) as *mut wlan_dp_resource_map)).wrapping_offset((rsrc_level) as isize))).num_rx_buffers) as u64);
    if ((cur_req_rx_buff_descs) > (req_rx_buff_descs)) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Downscaling cur_rx_buf:%llu to req_rx_buf:%llu\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_downscale_resources\0".as_ptr()) as *const u8), cur_req_rx_buff_descs, req_rx_buff_descs);
        status = cdp_set_req_buff_descs(cdp_soc, req_rx_buff_descs, (0 as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set req DP rx desc\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_downscale_resources\0".as_ptr()) as *const u8));
        }
    }
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_resource_mgr_upscale_resources(mut refill_thread: *mut dp_rx_refill_thread) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    let mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx = (*(dp_ctx)).rsrc_mgr_ctx;
    let mut cdp_soc: *mut cdp_soc_t = (*(dp_ctx)).cdp_soc;
    let mut rsrc_level: u32 = 0 as u32;
    let mut cur_req_rx_buff_descs: u64 = 0 as u64;
    let mut req_rx_buff_descs: u64 = 0 as u64;
    let mut in_use_rx_buff_descs: u64 = 0 as u64;
    let mut additional_rx_buffers: u64 = (0 as u64);
    let mut batch_count: u64 = (0 as u64);
    let mut num_alloc_buff: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (!(!(rsrc_ctx).is_null())) {
        return;
    }
    status = cdp_get_num_buff_descs_info(cdp_soc, (((&raw mut (cur_req_rx_buff_descs))) as *mut u64), (((&raw mut (in_use_rx_buff_descs))) as *mut u64), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to fetch DP rx desc info\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_upscale_resources\0".as_ptr()) as *const u8));
        return;
    }
    rsrc_level = (*(rsrc_ctx)).cur_resource_level;
    req_rx_buff_descs = ((((*((((&raw mut (*(rsrc_ctx)).cur_rsrc_map)) as *mut wlan_dp_resource_map)).wrapping_offset((rsrc_level) as isize))).num_rx_buffers) as u64);
    if ((cur_req_rx_buff_descs) != (req_rx_buff_descs)) {
        cdp_set_req_buff_descs(cdp_soc, req_rx_buff_descs, (0 as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set REQ DP rx desc\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_upscale_resources\0".as_ptr()) as *const u8));
            return;
        }
        if ((((req_rx_buff_descs) > (cur_req_rx_buff_descs))) && (((req_rx_buff_descs) > (in_use_rx_buff_descs)))) {
            additional_rx_buffers = ((req_rx_buff_descs).wrapping_sub(in_use_rx_buff_descs));
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Upscaling cur_rx_buf:%llu req_rx_buf:%llu additional:%llu\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_upscale_resources\0".as_ptr()) as *const u8), cur_req_rx_buff_descs, req_rx_buff_descs, additional_rx_buffers);
    }
    batch_count = (((64 as i32)) as u64);
    '__kf_loop_1: while (additional_rx_buffers) != 0 {
        if ((additional_rx_buffers) < ((((64 as i32)) as u64))) {
            batch_count = additional_rx_buffers;
        }
        num_alloc_buff = cdp_buffers_replenish_on_demand(cdp_soc, ((batch_count) as u32), (0 as u32));
        if (!((num_alloc_buff) != 0)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate rx buffers, count:%llu\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_upscale_resources\0".as_ptr()) as *const u8), batch_count);
            break '__kf_loop_1;
        }
        if (qdf_atomic_test_and_clear_bit((32 as i32), (((((&raw mut (*(refill_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DOWNSCALE request posted, stopping uspcale\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_upscale_resources\0".as_ptr()) as *const u8));
            wlan_dp_resource_mgr_downscale_resources();
            break '__kf_loop_1;
        }
        { let __old = additional_rx_buffers; let __nv = __old.wrapping_sub(((num_alloc_buff) as u64)); additional_rx_buffers = __nv; __nv };
    }
    if (additional_rx_buffers) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Upscale request deficit:%llu\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_upscale_resources\0".as_ptr()) as *const u8), additional_rx_buffers);
    }
}

// source line 318
unsafe extern "C" fn wlan_dp_resource_mgr_get_mac_id(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut mac_id: u32 = (0 as u32);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get mlme priv\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_get_mac_id\0".as_ptr()) as *const u8));
        return mac_id;
    }
    if (((*(mlme_priv)).mac_id) < ((((1 as i32)) as u32))) {
        mac_id = (*(mlme_priv)).mac_id;
    }
    return mac_id;
}

// source line 336
unsafe extern "C" fn wlan_dp_resource_mgr_find_nan_max_phymodes(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx, mut nan_max_vote_node: *mut *mut wlan_dp_resource_vote_node) {
    let mut nan_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut first_max_node: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut second_max_node: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut first_max_mac0_node: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut second_max_mac0_node: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut vote_node_cur: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut ndi_dbs_support: bool = false;
    let mut status: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                nan_list = (((&raw mut (*(rsrc_ctx)).nan_list)) as *mut qdf_list_s);
                first_max_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
                second_max_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
                first_max_mac0_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
                second_max_mac0_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
                cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                if qdf_list_empty(nan_list) {
                    return;
                }
                ndi_dbs_support = ucfg_is_ndi_dbs_supported((*((*(rsrc_ctx)).dp_ctx)).psoc);
                status = qdf_list_peek_front(nan_list, (((&raw mut (cur_node))) as *mut *mut list_head));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!((((0 as u32)) == (status)))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                vote_node_cur = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_dp_resource_vote_node) };
                if (!(!(first_max_node).is_null())) {
                    first_max_mac0_node = vote_node_cur;
                    if (!(ndi_dbs_support)) {
                        (*(first_max_mac0_node)).tput = (*(first_max_mac0_node)).tput0;
                        (*(first_max_mac0_node)).phymode = (*(first_max_mac0_node)).phymode0;
                        (*(nan_max_vote_node).wrapping_offset(((0 as i32)) as isize)) = first_max_mac0_node;
                        return;
                    }
                    first_max_node = vote_node_cur;
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!(!(second_max_node).is_null())) {
                    second_max_node = vote_node_cur;
                    second_max_mac0_node = vote_node_cur;
                    if (((*(first_max_node)).tput1) < ((*(second_max_node)).tput1)) {
                        second_max_node = first_max_node;
                        first_max_node = vote_node_cur;
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((*(vote_node_cur)).tput1) > ((*(first_max_node)).tput1)) {
                    second_max_node = first_max_node;
                    first_max_node = vote_node_cur;
                } else {
                    if (((*(vote_node_cur)).tput1) > ((*(second_max_node)).tput1)) {
                        second_max_node = vote_node_cur;
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: get_next_node
            2 => {
                status = qdf_list_peek_next(nan_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                if (!(!(second_max_node).is_null())) {
                    if (((*(first_max_node)).tput1) > ((*(first_max_node)).tput0)) {
                        (*(first_max_node)).tput = (*(first_max_node)).tput1;
                        (*(first_max_node)).phymode = (*(first_max_node)).phymode1;
                        (*(nan_max_vote_node).wrapping_offset(((1 as i32)) as isize)) = first_max_node;
                    } else {
                        (*(first_max_node)).tput = (*(first_max_node)).tput0;
                        (*(first_max_node)).phymode = (*(first_max_node)).phymode0;
                        (*(nan_max_vote_node).wrapping_offset(((0 as i32)) as isize)) = first_max_node;
                    }
                    return;
                }
                if ((first_max_mac0_node) == (first_max_node)) {
                    if (((((*(first_max_node)).tput0).wrapping_add((*(second_max_node)).tput1))) > ((((*(first_max_node)).tput1).wrapping_add((*(second_max_mac0_node)).tput0)))) {
                        (*(first_max_node)).tput = (*(first_max_node)).tput0;
                        (*(first_max_node)).phymode = (*(first_max_node)).phymode0;
                        (*(second_max_node)).tput = (*(second_max_node)).tput1;
                        (*(second_max_node)).phymode = (*(second_max_node)).phymode1;
                        (*(nan_max_vote_node).wrapping_offset(((0 as i32)) as isize)) = first_max_node;
                        (*(nan_max_vote_node).wrapping_offset(((1 as i32)) as isize)) = second_max_node;
                    } else {
                        (*(first_max_node)).tput = (*(first_max_node)).tput1;
                        (*(first_max_node)).phymode = (*(first_max_node)).phymode1;
                        (*(second_max_mac0_node)).tput = (*(second_max_mac0_node)).tput0;
                        (*(second_max_mac0_node)).phymode = (*(second_max_mac0_node)).phymode0;
                        (*(nan_max_vote_node).wrapping_offset(((0 as i32)) as isize)) = second_max_mac0_node;
                        (*(nan_max_vote_node).wrapping_offset(((1 as i32)) as isize)) = first_max_node;
                    }
                    return;
                }
                (*(first_max_mac0_node)).tput = (*(first_max_mac0_node)).tput0;
                (*(first_max_mac0_node)).phymode = (*(first_max_mac0_node)).phymode0;
                (*(first_max_node)).tput = (*(second_max_node)).tput1;
                (*(first_max_node)).phymode = (*(second_max_node)).phymode1;
                (*(nan_max_vote_node).wrapping_offset(((0 as i32)) as isize)) = first_max_mac0_node;
                (*(nan_max_vote_node).wrapping_offset(((1 as i32)) as isize)) = second_max_node;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 461
unsafe extern "C" fn wlan_dp_resource_mgr_find_max_mac_n_phymodes(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx, mut max_mac_n_phymodes: *mut *mut wlan_dp_resource_vote_node) {
    let mut vote_node_cur: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    status = qdf_list_peek_front((((&raw mut (*(rsrc_ctx)).mac_n_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_ctx)).mac_count))) { break '__kf_loop_1; }
            if (((0 as u32)) != (status)) {
                break '__kf_loop_1;
            }
            vote_node_cur = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_dp_resource_vote_node) };
            (*(max_mac_n_phymodes).wrapping_offset((i) as isize)) = vote_node_cur;
            status = qdf_list_peek_next((((&raw mut (*(rsrc_ctx)).mac_n_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
            cur_node = next_node;
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        }
    }
}

// source line 486
unsafe extern "C" fn wlan_dp_resource_mgr_find_max_mac_phymodes(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx, mut max_mac_phymodes: *mut *mut wlan_dp_resource_vote_node) {
    let mut vote_node_cur: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_ctx)).mac_count))) { break '__kf_loop_1; }
            status = qdf_list_peek_front((((((((&raw mut (*(rsrc_ctx)).mac_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
            if (((0 as u32)) == (status)) {
                vote_node_cur = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_dp_resource_vote_node) };
                (*(max_mac_phymodes).wrapping_offset((i) as isize)) = vote_node_cur;
            }
        }
    }
}

// source line 506
unsafe extern "C" fn wlan_dp_resource_mgr_sort_phymodes(mut phymodes: *mut *mut wlan_dp_resource_vote_node, mut mac_count: u32) {
    let mut vote_node: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (mac_count))) { break '__kf_loop_1; }
            {
                j = ((i).wrapping_add((1 as i32)));
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (mac_count))) { break '__kf_loop_2; }
                    if ((!((*(phymodes).wrapping_offset((i) as isize))).is_null()) && (!((*(phymodes).wrapping_offset((j) as isize))).is_null())) {
                        if (((*((*(phymodes).wrapping_offset((i) as isize)))).tput) > ((*((*(phymodes).wrapping_offset((j) as isize)))).tput)) {
                            vote_node = (*(phymodes).wrapping_offset((i) as isize));
                            (*(phymodes).wrapping_offset((i) as isize)) = (*(phymodes).wrapping_offset((j) as isize));
                            (*(phymodes).wrapping_offset((j) as isize)) = vote_node;
                        }
                    } else {
                        if (!(!((*(phymodes).wrapping_offset((i) as isize))).is_null())) {
                            (*(phymodes).wrapping_offset((i) as isize)) = (*(phymodes).wrapping_offset((j) as isize));
                            (*(phymodes).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
                        }
                    }
                }
            }
        }
    }
}

// source line 531
unsafe extern "C" fn wlan_dp_resource_mgr_select_resource_level(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx) {
    let mut vote_node: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut total_tput: u64 = (0 as u64);
    let mut prev_level: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (*(rsrc_ctx)).monitor_vdev_vote {
        total_tput = ((((*((((&raw mut (*(rsrc_ctx)).cur_rsrc_map)) as *mut wlan_dp_resource_map)).wrapping_offset(((1 as i32)) as isize))).max_tput) as u64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_ctx)).mac_count))) { break '__kf_loop_1; }
            vote_node = (*((((&raw mut (*(rsrc_ctx)).max_phymode_nodes)) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((i) as isize));
            if !(vote_node).is_null() {
                { let __old = total_tput; let __nv = __old.wrapping_add((*(vote_node)).tput); total_tput = __nv; __nv };
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
            if ((total_tput) <= (((((*((((&raw mut (*(rsrc_ctx)).cur_rsrc_map)) as *mut wlan_dp_resource_map)).wrapping_offset((i) as isize))).max_tput) as u64))) {
                break '__kf_loop_2;
            }
        }
    }
    if ((i) >= ((2 as i32))) {
        i = (1 as i32);
    }
    prev_level = (*(rsrc_ctx)).cur_resource_level;
    (*(rsrc_ctx)).cur_resource_level = ((i) as u32);
    (*(rsrc_ctx)).cur_max_tput = total_tput;
    if ((prev_level) < ((*(rsrc_ctx)).cur_resource_level)) {
        wlan_dp_resource_mgr_post_upscale_resource_req(rsrc_ctx);
    } else {
        if ((prev_level) > ((*(rsrc_ctx)).cur_resource_level)) {
            wlan_dp_resource_mgr_post_downscale_resource_req(rsrc_ctx, ((1 as i32)) != 0);
        } else {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Resource level change not required\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_select_resource_level\0".as_ptr()) as *const u8));
        }
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Resource level:%u selected for tput:%llu req_tput:%llu\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_select_resource_level\0".as_ptr()) as *const u8), (*(rsrc_ctx)).cur_resource_level, (*(rsrc_ctx)).cur_max_tput, total_tput);
}

// source line 575
unsafe extern "C" fn wlan_dp_resource_mgr_select_max_phymodes(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx) {
    let mut max_mac_phymodes: [*mut wlan_dp_resource_vote_node; 1] = core::mem::zeroed::<[*mut wlan_dp_resource_vote_node; 1]>();
    let mut max_mac_n_phymodes: [*mut wlan_dp_resource_vote_node; 1] = core::mem::zeroed::<[*mut wlan_dp_resource_vote_node; 1]>();
    let mut max_nan_phymodes: [*mut wlan_dp_resource_vote_node; 1] = core::mem::zeroed::<[*mut wlan_dp_resource_vote_node; 1]>();
    let mut mac_count: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    '__lbl_select_resource_level: {
        max_mac_phymodes = { let mut __init: [*mut wlan_dp_resource_vote_node; 1] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
__init };
        max_mac_n_phymodes = { let mut __init: [*mut wlan_dp_resource_vote_node; 1] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
__init };
        max_nan_phymodes = { let mut __init: [*mut wlan_dp_resource_vote_node; 1] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
__init };
        mac_count = (*(rsrc_ctx)).mac_count;
        wlan_dp_resource_mgr_find_nan_max_phymodes(rsrc_ctx, (((&raw mut (max_nan_phymodes))) as *mut *mut wlan_dp_resource_vote_node));
        wlan_dp_resource_mgr_find_max_mac_phymodes(rsrc_ctx, (((&raw mut (max_mac_phymodes))) as *mut *mut wlan_dp_resource_vote_node));
        wlan_dp_resource_mgr_find_max_mac_n_phymodes(rsrc_ctx, (((&raw mut (max_mac_n_phymodes))) as *mut *mut wlan_dp_resource_vote_node));
        qdf_mem_set((((((&raw mut (*(rsrc_ctx)).max_phymode_nodes)) as *mut [*mut wlan_dp_resource_vote_node; 1])) as *mut core::ffi::c_void), (((8u64)) as u32), (0 as u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (mac_count))) { break '__kf_loop_1; }
                (*((((&raw mut (max_mac_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((i) as isize)) = wlan_dp_resource_mgr_max_of_two_vote_nodes((*((((&raw mut (max_mac_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((i) as isize)), (*((((&raw mut (max_nan_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((i) as isize)));
            }
        }
        wlan_dp_resource_mgr_sort_phymodes((((&raw mut (max_mac_phymodes))) as *mut *mut wlan_dp_resource_vote_node), mac_count);
        if qdf_list_empty((((&raw mut (*(rsrc_ctx)).mac_n_list)) as *mut qdf_list_s)) {
            qdf_mem_copy((((((&raw mut (*(rsrc_ctx)).max_phymode_nodes)) as *mut [*mut wlan_dp_resource_vote_node; 1])) as *mut core::ffi::c_void), (((((&raw mut (max_mac_phymodes))) as *mut [*mut wlan_dp_resource_vote_node; 1])) as *const core::ffi::c_void), (((((8u64)).wrapping_mul(((mac_count) as u64)))) as u32));
            break '__lbl_select_resource_level;
        }
        i = { let __v: i32 = { let __v: i32 = (0 as i32); k = __v; __v }; j = __v; __v };
        '__kf_loop_2: while ((((((i) as u32)) < (mac_count))) && (((((j) as u32)) < (mac_count)))) {
            if ((!((*((((&raw mut (max_mac_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((i) as isize))).is_null()) && (!((*((((&raw mut (max_mac_n_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((j) as isize))).is_null())) {
                if (((*((*((((&raw mut (max_mac_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((i) as isize)))).tput) > ((*((*((((&raw mut (max_mac_n_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((j) as isize)))).tput)) {
                    (*((((&raw mut (*(rsrc_ctx)).max_phymode_nodes)) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((k) as isize)) = (*((((&raw mut (max_mac_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((i) as isize));
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                } else {
                    (*((((&raw mut (*(rsrc_ctx)).max_phymode_nodes)) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((k) as isize)) = (*((((&raw mut (max_mac_n_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((j) as isize));
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                }
                { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old };
                continue '__kf_loop_2;
            } else {
                if !((*((((&raw mut (max_mac_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((i) as isize))).is_null() {
                    qdf_mem_copy((((((((((&raw mut (*(rsrc_ctx)).max_phymode_nodes)) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((k) as isize))) as *mut *mut wlan_dp_resource_vote_node)) as *mut core::ffi::c_void), (((((((((&raw mut (max_mac_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((i) as isize))) as *mut *mut wlan_dp_resource_vote_node)) as *const core::ffi::c_void), (((((8u64)).wrapping_mul(((((mac_count).wrapping_sub(((k) as u32)))) as u64)))) as u32));
                } else {
                    if !((*((((&raw mut (max_mac_n_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((j) as isize))).is_null() {
                        qdf_mem_copy((((((((((&raw mut (*(rsrc_ctx)).max_phymode_nodes)) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((k) as isize))) as *mut *mut wlan_dp_resource_vote_node)) as *mut core::ffi::c_void), (((((((((&raw mut (max_mac_n_phymodes))) as *mut *mut wlan_dp_resource_vote_node)).wrapping_offset((j) as isize))) as *mut *mut wlan_dp_resource_vote_node)) as *const core::ffi::c_void), (((((8u64)).wrapping_mul(((((mac_count).wrapping_sub(((k) as u32)))) as u64)))) as u32));
                    }
                }
            }
            break '__kf_loop_2;
        }
    } // label: select_resource_level
    wlan_dp_resource_mgr_select_resource_level(rsrc_ctx);
}

// source line 641
unsafe extern "C" fn wlan_dp_resource_mgr_list_insert_vote_node(mut mac_list: *mut qdf_list_s, mut vote_node: *mut wlan_dp_resource_vote_node, mut opmode: u32) {
    let mut vote_node_cur: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = qdf_list_peek_front(mac_list, (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        vote_node_cur = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_dp_resource_vote_node) };
        if ((opmode) == ((((11 as i32)) as u32))) {
            if (((*(vote_node)).tput0) > ((*(vote_node_cur)).tput0)) {
                qdf_list_insert_before(mac_list, (((&raw mut (*(vote_node)).node)) as *mut list_head), (((&raw mut (*(vote_node_cur)).node)) as *mut list_head));
                break '__kf_loop_1;
            }
        } else {
            if (((*(vote_node)).tput) > ((*(vote_node_cur)).tput)) {
                qdf_list_insert_before(mac_list, (((&raw mut (*(vote_node)).node)) as *mut list_head), (((&raw mut (*(vote_node_cur)).node)) as *mut list_head));
                break '__kf_loop_1;
            }
        }
        status = qdf_list_peek_next(mac_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    if (!(!(cur_node).is_null())) {
        qdf_list_insert_back(mac_list, (((&raw mut (*(vote_node)).node)) as *mut list_head));
    }
}

// source line 682
unsafe extern "C" fn wlan_dp_resource_mgr_add_vote_node(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx, mut peer: *mut wlan_objmgr_peer, mut phymode: u32, mut opmode: u32) -> *mut wlan_dp_resource_vote_node {
    let mut vote_node: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut mac_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut mac_id: u32 = 0 as u32;
    vote_node = ((__qdf_mem_malloc((112u64), ((b"wlan_dp_resource_mgr_add_vote_node\0".as_ptr()) as *const u8), (((691 as i32)) as u32))) as *mut wlan_dp_resource_vote_node);
    if (!(!(vote_node).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory for resource vote node\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_add_vote_node\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    }
    (*(vote_node)).phymode = phymode;
    (*(vote_node)).tput = wlan_dp_resource_mgr_phymode_to_tput(phymode);
    mac_id = wlan_dp_resource_mgr_get_mac_id(wlan_peer_get_vdev(peer));
    if ((mac_id) > ((((1 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAC id is not valid\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_add_vote_node\0".as_ptr()) as *const u8));
        {
            {
            }
        }
    }
    (*(vote_node)).mac_id = mac_id;
    mac_list = (((((((&raw mut (*(rsrc_ctx)).mac_list)) as *mut qdf_list_s)).wrapping_offset((mac_id) as isize))) as *mut qdf_list_s);
    wlan_dp_resource_mgr_list_insert_vote_node(mac_list, vote_node, opmode);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: New vote node added to list mac_id:%u len:%u phymode:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_add_vote_node\0".as_ptr()) as *const u8), (*(vote_node)).mac_id, qdf_list_size(mac_list), (*(vote_node)).phymode);
    return vote_node;
}

// source line 715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_resource_mgr_notify_ndp_channel_info(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx, mut peer: *mut wlan_objmgr_peer, mut ch_info: *mut nan_datapath_channel_info, mut num_channels: u32) {
    let mut priv_ctx: *mut wlan_dp_peer_priv_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_peer_priv_context);
    let mut vote_node: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut opmode: u32 = 0 as u32;
    let mut mac0_phymode: u32 = 0 as u32;
    let mut mac1_phymode: u32 = 0 as u32;
    let mut mac0_tput: u64 = 0 as u64;
    let mut mac1_tput: u64 = 0 as u64;
    let mut host_phymode: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    '__lbl_select_max_phymodes: {
        mac0_phymode = (0 as u32);
        mac1_phymode = (0 as u32);
        mac0_tput = (0 as u64);
        mac1_tput = (0 as u64);
        if (!(!(rsrc_ctx).is_null())) {
            return;
        }
        vdev = wlan_peer_get_vdev(peer);
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get vdev ref from peer\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_notify_ndp_channel_info\0".as_ptr()) as *const u8));
            return;
        }
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        if ((opmode) != ((((11 as i32)) as u32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDP channel notify came for peer/vdev opmode not proper\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_notify_ndp_channel_info\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            return;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_channels))) { break '__kf_loop_1; }
                host_phymode = wma_fw_to_host_phymode((*(ch_info)).phymode);
                if (((!(((*(ch_info)).mac_id) != 0))) && (((wlan_dp_resource_mgr_phymode_to_tput(host_phymode)) > (mac0_tput)))) {
                    mac0_phymode = host_phymode;
                    mac0_tput = wlan_dp_resource_mgr_phymode_to_tput(mac0_phymode);
                } else {
                    if ((((((*(ch_info)).mac_id) as i32)) != 0) && (((wlan_dp_resource_mgr_phymode_to_tput(host_phymode)) > (mac1_tput)))) {
                        mac1_phymode = host_phymode;
                        mac1_tput = wlan_dp_resource_mgr_phymode_to_tput(mac1_phymode);
                    }
                }
                { let __old = ch_info; let __nv = (__old).wrapping_offset(1); ch_info = __nv; __old };
            }
        }
        qdf_spin_lock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock), ((b"wlan_dp_resource_mgr_notify_ndp_channel_info\0".as_ptr()) as *const u8));
        priv_ctx = dp_get_peer_priv_obj(peer);
        if !((*(priv_ctx)).vote_node).is_null() {
            vote_node = (*(priv_ctx)).vote_node;
            if (((((*(vote_node)).phymode0) == (mac0_phymode))) && ((((*(vote_node)).phymode1) == (mac1_phymode)))) {
                qdf_spin_unlock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock));
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NDP Max phymode did not change\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_notify_ndp_channel_info\0".as_ptr()) as *const u8));
                return;
            }
            (*(vote_node)).phymode0 = mac0_phymode;
            (*(vote_node)).tput0 = mac0_tput;
            (*(vote_node)).phymode1 = mac1_phymode;
            (*(vote_node)).tput1 = mac1_tput;
            qdf_list_remove_node((((&raw mut (*(rsrc_ctx)).nan_list)) as *mut qdf_list_s), (((&raw mut (*(vote_node)).node)) as *mut list_head));
            wlan_dp_resource_mgr_list_insert_vote_node((((&raw mut (*(rsrc_ctx)).nan_list)) as *mut qdf_list_s), vote_node, opmode);
            break '__lbl_select_max_phymodes;
        }
        vote_node = ((__qdf_mem_malloc((112u64), ((b"wlan_dp_resource_mgr_notify_ndp_channel_info\0".as_ptr()) as *const u8), (((795 as i32)) as u32))) as *mut wlan_dp_resource_vote_node);
        if (!(!(vote_node).is_null())) {
            qdf_spin_unlock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory for resource vote node\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_notify_ndp_channel_info\0".as_ptr()) as *const u8));
            return;
        }
        (*(priv_ctx)).vote_node = vote_node;
        (*(vote_node)).phymode0 = mac0_phymode;
        (*(vote_node)).tput0 = mac0_tput;
        (*(vote_node)).phymode1 = mac1_phymode;
        (*(vote_node)).tput1 = mac1_tput;
        (*(vote_node)).nan_vote = ((1 as i32)) != 0;
        wlan_dp_resource_mgr_list_insert_vote_node((((&raw mut (*(rsrc_ctx)).nan_list)) as *mut qdf_list_s), vote_node, opmode);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NDP new node phymode0:%u tput0:%llu phymode1:%u tput1:%llu list_len:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_notify_ndp_channel_info\0".as_ptr()) as *const u8), (*(vote_node)).phymode0, (*(vote_node)).tput0, (*(vote_node)).phymode1, (*(vote_node)).tput1, qdf_list_size((((&raw mut (*(rsrc_ctx)).nan_list)) as *mut qdf_list_s)));
    } // label: select_max_phymodes
    wlan_dp_resource_mgr_select_max_phymodes(rsrc_ctx);
    qdf_spin_unlock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock));
}

// source line 819
unsafe extern "C" fn wlan_dp_resource_mgr_phymode_update(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) {
    let mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_mgr_ctx);
    let mut priv_ctx: *mut wlan_dp_peer_priv_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_peer_priv_context);
    let mut vote_node: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut vote_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vote_phymode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut desc_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut opmode: u32 = 0 as u32;
    let mut prev_tput: u64 = 0 as u64;
    '__lbl_select_max_phymodes: {
        rsrc_ctx = ((arg) as *mut wlan_dp_resource_mgr_ctx);
        vote_peer = peer;
        vote_phymode = wlan_peer_get_phymode(peer);
        vdev = wlan_peer_get_vdev(peer);
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: update phymode called for opmode:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_phymode_update\0".as_ptr()) as *const u8), opmode);
        if ((opmode) == ((((11 as i32)) as u32))) {
            return;
        }
        if ((((opmode) == ((((1 as i32)) as u32)))) || (((opmode) == ((((3 as i32)) as u32))))) {
            vote_peer = wlan_vdev_get_selfpeer(((*(peer)).peer_objmgr).vdev);
            if (!(!(vote_peer).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP self peer not present\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_phymode_update\0".as_ptr()) as *const u8));
                return;
            }
            desc_chan = wlan_vdev_mlme_get_des_chan(vdev);
            vote_phymode = (*(desc_chan)).ch_phymode;
        }
        qdf_spin_lock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock), ((b"wlan_dp_resource_mgr_phymode_update\0".as_ptr()) as *const u8));
        priv_ctx = dp_get_peer_priv_obj(vote_peer);
        if !((*(priv_ctx)).vote_node).is_null() {
            vote_node = (*(priv_ctx)).vote_node;
            if (((*(vote_node)).phymode) == (vote_phymode)) {
                qdf_spin_unlock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock));
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: same phymode update for opmode:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_phymode_update\0".as_ptr()) as *const u8), opmode);
                return;
            }
            prev_tput = (*(vote_node)).tput;
            (*(vote_node)).phymode = vote_phymode;
            (*(vote_node)).tput = wlan_dp_resource_mgr_phymode_to_tput(vote_phymode);
            qdf_list_remove_node((((((((&raw mut (*(rsrc_ctx)).mac_list)) as *mut qdf_list_s)).wrapping_offset(((*(vote_node)).mac_id) as isize))) as *mut qdf_list_s), (((&raw mut (*(vote_node)).node)) as *mut list_head));
            wlan_dp_resource_mgr_list_insert_vote_node((((((((&raw mut (*(rsrc_ctx)).mac_list)) as *mut qdf_list_s)).wrapping_offset(((*(vote_node)).mac_id) as isize))) as *mut qdf_list_s), vote_node, opmode);
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: phymode update for existing vote node phymode:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_phymode_update\0".as_ptr()) as *const u8), (*(vote_node)).phymode);
            if wlan_dp_resource_mgr_detect_tput_level_increase(rsrc_ctx, vote_node, prev_tput) {
                wlan_dp_resource_mgr_select_resource_level(rsrc_ctx);
                qdf_spin_unlock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock));
                return;
            }
            break '__lbl_select_max_phymodes;
        }
        (*(priv_ctx)).vote_node = wlan_dp_resource_mgr_add_vote_node(rsrc_ctx, vote_peer, vote_phymode, opmode);
    } // label: select_max_phymodes
    wlan_dp_resource_mgr_select_max_phymodes(rsrc_ctx);
    qdf_spin_unlock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock));
}

// source line 905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_resource_mgr_vote_node_free(mut peer: *mut wlan_objmgr_peer) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    let mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx = (*(dp_ctx)).rsrc_mgr_ctx;
    let mut priv_ctx: *mut wlan_dp_peer_priv_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_peer_priv_context);
    let mut vote_node: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut vote_peer: *mut wlan_objmgr_peer = peer;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut opmode: u32 = 0 as u32;
    if (!(!(rsrc_ctx).is_null())) {
        return;
    }
    vdev = wlan_peer_get_vdev(peer);
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) == ((((1 as i32)) as u32)))) || (((opmode) == ((((3 as i32)) as u32))))) {
        if ((((wlan_vdev_get_peer_count(vdev)) as i32)) > ((2 as i32))) {
            return;
        }
        vote_peer = wlan_vdev_get_selfpeer(((*(peer)).peer_objmgr).vdev);
        if (!(!(vote_peer).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP self peer not present\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_vote_node_free\0".as_ptr()) as *const u8));
            return;
        }
    }
    qdf_spin_lock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock), ((b"wlan_dp_resource_mgr_vote_node_free\0".as_ptr()) as *const u8));
    priv_ctx = dp_get_peer_priv_obj(vote_peer);
    if !((*(priv_ctx)).vote_node).is_null() {
        vote_node = (*(priv_ctx)).vote_node;
        if ((((opmode) != ((((11 as i32)) as u32)))) && (((((*(vote_node)).nan_vote) as i32)) != 0)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: opmode not proper for nan vote resource\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_vote_node_free\0".as_ptr()) as *const u8));
            {
                {
                }
            }
        }
        if ((opmode) == ((((11 as i32)) as u32))) {
            qdf_list_remove_node((((&raw mut (*(rsrc_ctx)).nan_list)) as *mut qdf_list_s), (((&raw mut (*(vote_node)).node)) as *mut list_head));
        } else {
            qdf_list_remove_node((((((((&raw mut (*(rsrc_ctx)).mac_list)) as *mut qdf_list_s)).wrapping_offset(((*(vote_node)).mac_id) as isize))) as *mut qdf_list_s), (((&raw mut (*(vote_node)).node)) as *mut list_head));
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: vote node freed on vdev_id:%u mac_id:%u list_len:%u nan_vote:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_vote_node_free\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(vote_node)).mac_id, qdf_list_size((((((((&raw mut (*(rsrc_ctx)).mac_list)) as *mut qdf_list_s)).wrapping_offset(((*(vote_node)).mac_id) as isize))) as *mut qdf_list_s)), (((*(vote_node)).nan_vote) as i32));
        __qdf_mem_free(((vote_node) as *mut core::ffi::c_void));
        (*(priv_ctx)).vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
        wlan_dp_resource_mgr_select_max_phymodes(rsrc_ctx);
    }
    qdf_spin_unlock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock));
}

// source line 962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_resource_mgr_notify_vdev_mac_id_migration(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx, mut vdev: *mut wlan_objmgr_vdev, mut old_mac_id: u32, mut new_mac_id: u32) {
    let mut opmode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    let mut vote_node: *mut wlan_dp_resource_vote_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_vote_node);
    let mut priv_ctx: *mut wlan_dp_peer_priv_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_peer_priv_context);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut list_update: bool = ((0 as i32)) != 0;
    if (!(!(rsrc_ctx).is_null())) {
        return;
    }
    if ((opmode) == ((((11 as i32)) as u32))) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock), ((b"wlan_dp_resource_mgr_notify_vdev_mac_id_migration\0".as_ptr()) as *const u8));
    {
        peer = { {
}
((((((((*((((&raw mut (*((((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_peer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut wlan_objmgr_peer = { {
}
(((((((((*(peer)).vdev_peer).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_objmgr_peer) }; peer = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(peer)).vdev_peer)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            wlan_objmgr_peer_get_ref(peer, (((97 as i32)) as u32));
            priv_ctx = dp_get_peer_priv_obj(peer);
            if !((*(priv_ctx)).vote_node).is_null() {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: vote_node found for vdev_id:%u migration prev:%u new:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_notify_vdev_mac_id_migration\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), old_mac_id, new_mac_id);
                vote_node = (*(priv_ctx)).vote_node;
                if (((*(vote_node)).mac_id) != (old_mac_id)) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: old macid is not matching to vote macid old:%u new:%u vote_mac:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_notify_vdev_mac_id_migration\0".as_ptr()) as *const u8), old_mac_id, new_mac_id, (*(vote_node)).mac_id);
                }
                qdf_list_remove_node((((((((&raw mut (*(rsrc_ctx)).mac_list)) as *mut qdf_list_s)).wrapping_offset(((*(vote_node)).mac_id) as isize))) as *mut qdf_list_s), (((&raw mut (*(vote_node)).node)) as *mut list_head));
                (*(vote_node)).mac_id = new_mac_id;
                wlan_dp_resource_mgr_list_insert_vote_node((((((((&raw mut (*(rsrc_ctx)).mac_list)) as *mut qdf_list_s)).wrapping_offset(((*(vote_node)).mac_id) as isize))) as *mut qdf_list_s), vote_node, opmode);
                if (!(list_update)) {
                    list_update = ((1 as i32)) != 0;
                }
            }
            wlan_objmgr_peer_release_ref(peer, (((97 as i32)) as u32));
        }
    }
    if list_update {
        wlan_dp_resource_mgr_select_max_phymodes(rsrc_ctx);
    }
    qdf_spin_unlock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock));
}

// source line 1019
unsafe extern "C" fn wlan_dp_resource_mgr_list_attach(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx) {
    let mut i: i32 = 0 as i32;
    qdf_list_create((((&raw mut (*(rsrc_ctx)).mac_n_list)) as *mut qdf_list_s), (0 as u32));
    qdf_list_create((((&raw mut (*(rsrc_ctx)).nan_list)) as *mut qdf_list_s), (0 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            qdf_list_create((((((((&raw mut (*(rsrc_ctx)).mac_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (0 as u32));
        }
    }
}

// source line 1030
unsafe extern "C" fn wlan_dp_resource_mgr_list_detach(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx) {
    let mut i: i32 = 0 as i32;
    qdf_list_destroy((((&raw mut (*(rsrc_ctx)).mac_n_list)) as *mut qdf_list_s));
    qdf_list_destroy((((&raw mut (*(rsrc_ctx)).nan_list)) as *mut qdf_list_s));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            qdf_list_destroy((((((((&raw mut (*(rsrc_ctx)).mac_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s));
        }
    }
}

// source line 1041
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_resource_mgr_notify_refill_thread_deinit() {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_mgr_ctx);
    dp_ctx = dp_get_context();
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context is NULL\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_notify_refill_thread_deinit\0".as_ptr()) as *const u8));
        return;
    }
    rsrc_ctx = (*(dp_ctx)).rsrc_mgr_ctx;
    if (!(!(rsrc_ctx).is_null())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock), ((b"wlan_dp_resource_mgr_notify_refill_thread_deinit\0".as_ptr()) as *const u8));
    (*(rsrc_ctx)).refill_thread_deinit = ((1 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock));
}

// source line 1062
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_resource_mgr_notify_vdev_creation(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx, mut vdev: *mut wlan_objmgr_vdev) {
    if (!(!(rsrc_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP resource mgr context not present\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_notify_vdev_creation\0".as_ptr()) as *const u8));
        return;
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((((6 as i32)) as u32))) {
        return;
    }
    (*(rsrc_ctx)).monitor_vdev_vote = ((1 as i32)) != 0;
    wlan_dp_resource_mgr_select_resource_level(rsrc_ctx);
}

// source line 1079
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_resource_mgr_notify_vdev_deletion(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx, mut vdev: *mut wlan_objmgr_vdev) {
    if (!(!(rsrc_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP resource mgr context not present\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_notify_vdev_deletion\0".as_ptr()) as *const u8));
        return;
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((((6 as i32)) as u32))) {
        return;
    }
    (*(rsrc_ctx)).monitor_vdev_vote = ((0 as i32)) != 0;
    wlan_dp_resource_mgr_select_resource_level(rsrc_ctx);
}

// source line 1096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_resource_mgr_set_req_resources(mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx) {
    let mut rsrc_level: u32 = 0 as u32;
    let mut req_rx_buff_descs: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    if (!(!(rsrc_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP resource mgr context not present\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_set_req_resources\0".as_ptr()) as *const u8));
        return;
    }
    rsrc_level = (*(rsrc_ctx)).cur_resource_level;
    req_rx_buff_descs = ((((*((((&raw mut (*(rsrc_ctx)).cur_rsrc_map)) as *mut wlan_dp_resource_map)).wrapping_offset((rsrc_level) as isize))).num_rx_buffers) as u64);
    status = cdp_set_req_buff_descs((*((*(rsrc_ctx)).dp_ctx)).cdp_soc, req_rx_buff_descs, (0 as u32));
    if (((0 as u32)) != (status)) {
        wlan_dp_resource_mgr_detach((*(rsrc_ctx)).dp_ctx);
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set req DP rx desc\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_set_req_resources\0".as_ptr()) as *const u8));
    }
}

// source line 1120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_resource_mgr_attach(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut rsrc_ctx: *mut wlan_dp_resource_mgr_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_mgr_ctx);
    let mut cdp_soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut set_val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    '__lbl_attach_err: {
        '__lbl_unregister_handler: {
            cdp_soc = (*(dp_ctx)).cdp_soc;
            val = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
            set_val = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
            if (!((*(cfg_psoc_get_values((*(dp_ctx)).psoc))).__CFG_DP_DYNAMIC_RESOURCE_MGMT_ENABLE_internal)) {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP dynamic resourec mgmt cfg disabled\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8));
                return;
            }
            rsrc_ctx = ((__qdf_mem_malloc((208u64), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8), (((1134 as i32)) as u32))) as *mut wlan_dp_resource_mgr_ctx);
            if (!(!(rsrc_ctx).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create DP resource mgr context\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8));
                return;
            }
            qdf_mem_copy((((((&raw mut (*(rsrc_ctx)).cur_rsrc_map)) as *mut wlan_dp_resource_map)) as *mut core::ffi::c_void), (((((&raw mut (dp_resource_map))) as *mut wlan_dp_resource_map)) as *const core::ffi::c_void), (((16 as u64)) as u32));
            status = cdp_txrx_get_psoc_param(cdp_soc, (((18 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to fetch Refill ring config status:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8), status);
                break '__lbl_attach_err;
            }
            if (((val).cdp_rxdma_refill_ring_size) <= (((((*((((&raw mut (dp_resource_map))) as *mut wlan_dp_resource_map)).wrapping_offset(((0 as i32)) as isize))).num_rx_buffers) as i32))) {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Unsupported RX buffers config:%u, disabling rsrc mgr\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8), (val).cdp_rxdma_refill_ring_size);
                break '__lbl_attach_err;
            } else {
                if (((((val).cdp_rxdma_refill_ring_size).wrapping_sub((1 as i32)))) != (((((*((((&raw mut (dp_resource_map))) as *mut wlan_dp_resource_map)).wrapping_offset(((1 as i32)) as isize))).num_rx_buffers) as i32))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Adjusting Resource lvl_2 rx buffers map_val:%u cfg_val:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8), ((((*((((&raw mut (dp_resource_map))) as *mut wlan_dp_resource_map)).wrapping_offset(((1 as i32)) as isize))).num_rx_buffers) as i32), (val).cdp_rxdma_refill_ring_size);
                    ((*((((&raw mut (*(rsrc_ctx)).cur_rsrc_map)) as *mut wlan_dp_resource_map)).wrapping_offset(((1 as i32)) as isize))).num_rx_buffers = (((((val).cdp_rxdma_refill_ring_size).wrapping_sub((1 as i32)))) as u16);
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP resource level:%u MAX_TPUT:%u NUM_RX_BUF:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8), i, ((((*((((&raw mut (*(rsrc_ctx)).cur_rsrc_map)) as *mut wlan_dp_resource_map)).wrapping_offset((i) as isize))).max_tput) as i32), ((((*((((&raw mut (*(rsrc_ctx)).cur_rsrc_map)) as *mut wlan_dp_resource_map)).wrapping_offset((i) as isize))).num_rx_buffers) as i32));
                }
            }
            status = wlan_objmgr_register_peer_phymode_change_notify_handler((((46 as i32)) as u32), Some(wlan_dp_resource_mgr_phymode_update), ((rsrc_ctx) as *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register for peer phymode change notif\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8));
                break '__lbl_attach_err;
            }
            (set_val).cdp_dyn_resource_mgr_support = ((1 as i32)) != 0;
            status = cdp_txrx_set_psoc_param((*(dp_ctx)).cdp_soc, (((31 as i32)) as u32), set_val);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set dynamic resource mgr support status %d\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8), status);
                break '__lbl_unregister_handler;
            }
            qdf_spinlock_create((((&raw mut (*(rsrc_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8), (1194 as i32));
            wlan_dp_resource_mgr_list_attach(rsrc_ctx);
            (*(rsrc_ctx)).mac_count = (((1 as i32)) as u32);
            qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(rsrc_ctx)).timer)) as *mut __qdf_timer_t), Some(wlan_dp_resource_mgr_timer_handler), ((rsrc_ctx) as *mut core::ffi::c_void), (0 as u32));
            (*(rsrc_ctx)).dp_ctx = dp_ctx;
            (*(dp_ctx)).rsrc_mgr_ctx = rsrc_ctx;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP resource mgr attach done mac_count:%u\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8), (*(rsrc_ctx)).mac_count);
            return;
        } // label: unregister_handler
        status = wlan_objmgr_unregister_peer_phymode_change_notify_handler((((46 as i32)) as u32), Some(wlan_dp_resource_mgr_phymode_update), ((rsrc_ctx) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister peer phymode notification handler\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8));
        }
    } // label: attach_err
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP resource mgr attach failure\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_attach\0".as_ptr()) as *const u8));
    __qdf_mem_free(((rsrc_ctx) as *mut core::ffi::c_void));
}

// source line 1221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_resource_mgr_detach(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut status: u32 = 0 as u32;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP resource mgr detaching %s\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_detach\0".as_ptr()) as *const u8), (if !((*(dp_ctx)).rsrc_mgr_ctx).is_null() { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }));
    if !((*(dp_ctx)).rsrc_mgr_ctx).is_null() {
        status = wlan_objmgr_unregister_peer_phymode_change_notify_handler((((46 as i32)) as u32), Some(wlan_dp_resource_mgr_phymode_update), (((*(dp_ctx)).rsrc_mgr_ctx) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister peer phymode notification handler\0".as_ptr()) as *const u8), ((b"wlan_dp_resource_mgr_detach\0".as_ptr()) as *const u8));
            return;
        }
        qdf_timer_stop((((&raw mut (*((*(dp_ctx)).rsrc_mgr_ctx)).timer)) as *mut __qdf_timer_t));
        qdf_timer_free((((&raw mut (*((*(dp_ctx)).rsrc_mgr_ctx)).timer)) as *mut __qdf_timer_t));
        wlan_dp_resource_mgr_list_detach((*(dp_ctx)).rsrc_mgr_ctx);
        qdf_spinlock_destroy((((&raw mut (*((*(dp_ctx)).rsrc_mgr_ctx)).rsrc_mgr_lock)) as *mut qdf_spinlock));
        __qdf_mem_free((((*(dp_ctx)).rsrc_mgr_ctx) as *mut core::ffi::c_void));
        (*(dp_ctx)).rsrc_mgr_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_resource_mgr_ctx);
    }
}

