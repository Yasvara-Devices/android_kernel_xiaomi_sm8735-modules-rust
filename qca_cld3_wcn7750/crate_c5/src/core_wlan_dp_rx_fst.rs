// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_rx_fst
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_rx_fst.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 43
unsafe extern "C" fn dp_rx_dump_fisa_table(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut hal_soc_hdl: *mut hal_soc_handle = (((*(dp_ctx)).hal_soc) as *mut hal_soc_handle);
    let mut dp_cfg: *mut wlan_dp_psoc_cfg = (((&raw mut (*(dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg);
    let mut fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut i: i32 = 0 as i32;
    if (!(wlan_dp_cfg_is_rx_fisa_enabled(dp_cfg))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX FISA feature is disabled\0".as_ptr()) as *const u8), ((b"dp_rx_dump_fisa_table\0".as_ptr()) as *const u8));
        return;
    }
    if (!((*(fst)).fst_in_cmem)) {
        hal_rx_dump_fse_table((*(fst)).hal_rx_fst);
        return;
    }
    sw_ft_entry = (((*(fst)).base) as *mut dp_fisa_rx_sw_ft);
    if (hif_force_wake_request((*(((hal_soc_hdl) as *mut hal_soc))).hif_handle)) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wake up request failed\0".as_ptr()) as *const u8), ((b"dp_rx_dump_fisa_table\0".as_ptr()) as *const u8));
        qdf_check_state_before_panic(((b"dp_rx_dump_fisa_table\0".as_ptr()) as *const u8), (((64 as i32)) as u32));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(fst)).max_entries) as i32)))) { break '__kf_loop_1; }
            hal_rx_dump_cmem_fse(hal_soc_hdl, ((*(sw_ft_entry).wrapping_offset((i) as isize))).cmem_offset, i);
        }
    }
    if (hif_force_wake_release((*(((hal_soc_hdl) as *mut hal_soc))).hif_handle)) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wake up release failed\0".as_ptr()) as *const u8), ((b"dp_rx_dump_fisa_table\0".as_ptr()) as *const u8));
        qdf_check_state_before_panic(((b"dp_rx_dump_fisa_table\0".as_ptr()) as *const u8), (((74 as i32)) as u32));
        return;
    }
}

// source line 79
unsafe extern "C" fn dp_print_fisa_stats(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut dp_cfg: *mut wlan_dp_psoc_cfg = (((&raw mut (*(dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg);
    let mut fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    if (!(wlan_dp_cfg_is_rx_fisa_enabled(dp_cfg))) {
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: invalid flow index: %u\0".as_ptr()) as *const u8), ((b"dp_print_fisa_stats\0".as_ptr()) as *const u8), ((*(fst)).stats).invalid_flow_index);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: workqueue update deferred: %u\0".as_ptr()) as *const u8), ((b"dp_print_fisa_stats\0".as_ptr()) as *const u8), ((*(fst)).stats).update_deferred);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: reo_mismatch: cce_match: %u\0".as_ptr()) as *const u8), ((b"dp_print_fisa_stats\0".as_ptr()) as *const u8), (((*(fst)).stats).reo_mismatch).allow_cce_match);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: reo_mismatch: allow_fse_metdata_mismatch: %u\0".as_ptr()) as *const u8), ((b"dp_print_fisa_stats\0".as_ptr()) as *const u8), (((*(fst)).stats).reo_mismatch).allow_fse_metdata_mismatch);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: reo_mismatch: allow_non_aggr: %u\0".as_ptr()) as *const u8), ((b"dp_print_fisa_stats\0".as_ptr()) as *const u8), (((*(fst)).stats).reo_mismatch).allow_non_aggr);
}

// source line 110
unsafe extern "C" fn print_flow_tuple(mut flow_tuple: *mut cdp_rx_flow_tuple_info, mut str: *mut u8, mut size: u32) {
    scnprintf(str, ((size) as u64), ((b"dest 0x%x%x%x%x(0x%x) src 0x%x%x%x%x(0x%x) proto 0x%x\0".as_ptr()) as *const u8), (*(flow_tuple)).dest_ip_127_96, (*(flow_tuple)).dest_ip_95_64, (*(flow_tuple)).dest_ip_63_32, (*(flow_tuple)).dest_ip_31_0, (((*(flow_tuple)).dest_port) as i32), (*(flow_tuple)).src_ip_127_96, (*(flow_tuple)).src_ip_95_64, (*(flow_tuple)).src_ip_63_32, (*(flow_tuple)).src_ip_31_0, (((*(flow_tuple)).src_port) as i32), (((*(flow_tuple)).l4_protocol) as i32));
}

// source line 128
unsafe extern "C" fn dp_rx_dump_fisa_stats(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut tuple_str: [u8; 512] = { let mut __init: [u8; 512] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut rx_fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    let mut sw_ft_entry: *mut dp_fisa_rx_sw_ft = (((((((*(rx_fst)).base) as *mut dp_fisa_rx_sw_ft)).wrapping_offset(((0 as i32)) as isize))) as *mut dp_fisa_rx_sw_ft);
    let mut ft_size: i32 = (((*(rx_fst)).max_entries) as i32);
    let mut i: i32 = 0 as i32;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: #flows added %d evicted %d hash collision %d\0".as_ptr()) as *const u8), ((b"dp_rx_dump_fisa_stats\0".as_ptr()) as *const u8), (*(rx_fst)).add_flow_count, (*(rx_fst)).del_flow_count, (*(rx_fst)).hash_collision_cnt);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = sw_ft_entry; let __nv = (__old).wrapping_offset(1); sw_ft_entry = __nv; __old } }; }
            if !(((i) < (ft_size))) { break '__kf_loop_1; }
            if (!(((*(sw_ft_entry)).is_populated) != 0)) {
                continue '__kf_loop_1;
            }
            print_flow_tuple((((&raw mut (*(sw_ft_entry)).rx_flow_tuple_info)) as *mut cdp_rx_flow_tuple_info), (((&raw mut (tuple_str))) as *mut u8), (((512u64)) as u32));
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Flow[%d][%s][%s] ring %d msdu-aggr %d flushes %d bytes-agg %llu avg-bytes-aggr %llu same_mld_vdev_mismatch %llu\0".as_ptr()) as *const u8), ((b"dp_rx_dump_fisa_stats\0".as_ptr()) as *const u8), (*(sw_ft_entry)).flow_id, (if ((((*(sw_ft_entry)).is_flow_udp) as i32)) != 0 { ((b"udp\0".as_ptr()) as *mut u8) } else { ((b"tcp\0".as_ptr()) as *mut u8) }), (((&raw mut (tuple_str))) as *mut u8), (((*(sw_ft_entry)).napi_id) as i32), (*(sw_ft_entry)).aggr_count, (*(sw_ft_entry)).flush_count, (*(sw_ft_entry)).bytes_aggregated, qdf_do_div((*(sw_ft_entry)).bytes_aggregated, (*(sw_ft_entry)).flush_count), (*(sw_ft_entry)).same_mld_vdev_mismatch);
        }
    }
    return (0 as u32);
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_set_fst_in_cmem(mut fst_in_cmem: bool) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    (*(dp_ctx)).fst_in_cmem = fst_in_cmem;
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_print_fisa_rx_stats(mut stats_id: u32) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    match ((stats_id) as i128) {
        0 => '__kf_sw_1: {
            dp_print_fisa_stats(dp_ctx);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            dp_rx_dump_fisa_table(dp_ctx);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dp_rx_dump_fisa_stats(dp_ctx);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 200
unsafe extern "C" fn dp_rx_flow_send_htt_operation_cmd(mut dp_ctx: *mut wlan_dp_psoc_context, mut fse_op: u32, mut rx_flow_tuple: *mut cdp_rx_flow_tuple_info) -> u32 {
    let mut fse_op_cmd: dp_htt_rx_flow_fst_operation = core::mem::zeroed::<dp_htt_rx_flow_fst_operation>();
    let mut rx_flow_info: cdp_rx_flow_info = core::mem::zeroed::<cdp_rx_flow_info>();
    let mut cfg: cdp_fisa_config = core::mem::zeroed::<cdp_fisa_config>();
    cdp_rx_flow_info::__bf_set_is_addr_ipv4((((&raw mut (rx_flow_info))) as *mut cdp_rx_flow_info), (((1 as i32)) as u8));
    (rx_flow_info).op_code = (0 as u32);
    qdf_mem_copy((((((&raw mut (rx_flow_info).flow_tuple_info)) as *mut cdp_rx_flow_tuple_info)) as *mut core::ffi::c_void), ((rx_flow_tuple) as *const core::ffi::c_void), (((44u64)) as u32));
    (rx_flow_info).fse_metadata = (((56026 as i32)) as u16);
    (fse_op_cmd).pdev_id = (0 as u8);
    (fse_op_cmd).op_code = fse_op;
    (fse_op_cmd).rx_flow = (((&raw mut (rx_flow_info))) as *mut cdp_rx_flow_info);
    (cfg).fse_op_cmd = (((&raw mut (fse_op_cmd))) as *mut dp_htt_rx_flow_fst_operation);
    return cdp_txrx_fisa_config((*(dp_ctx)).cdp_soc, (0 as u8), (((1 as i32)) as u32), (((&raw mut (cfg))) as *mut cdp_fisa_config));
}

// source line 229
unsafe extern "C" fn dp_fisa_fse_cache_flush_timer(mut arg: *mut core::ffi::c_void) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = ((arg) as *mut wlan_dp_psoc_context);
    let mut fisa_hdl: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    let mut rx_flow_tuple_info: cdp_rx_flow_tuple_info = { let mut __init: cdp_rx_flow_tuple_info = core::mem::zeroed();
__init.tuple_populated = (0 as u8);
__init };
    static mut fse_cache_flush_rec_idx: u32 = 0 as u32;
    let mut fse_cache_flush_rec: *mut fse_cache_flush_history = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fse_cache_flush_history);
    let mut status: u32 = 0 as u32;
    if (!(!(fisa_hdl).is_null())) {
        return;
    }
    if (qdf_atomic_read((((&raw mut (*(fisa_hdl)).pm_suspended)) as *mut atomic_t))) != 0 {
        qdf_atomic_set((((&raw mut (*(fisa_hdl)).fse_cache_flush_posted)) as *mut atomic_t), (0 as i32));
        return;
    }
    fse_cache_flush_rec = (((((((&raw mut (*(fisa_hdl)).cache_fl_rec)) as *mut fse_cache_flush_history)).wrapping_offset(({ let __a: u32 = fse_cache_flush_rec_idx; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut fse_cache_flush_history);
    (*(fse_cache_flush_rec)).timestamp = qdf_get_log_timestamp();
    (*(fse_cache_flush_rec)).flows_added = ((qdf_atomic_read((((&raw mut (*(fisa_hdl)).fse_cache_flush_posted)) as *mut atomic_t))) as u32);
    { let __old = fse_cache_flush_rec_idx; let __nv = (__old).wrapping_add(1); fse_cache_flush_rec_idx = __nv; __old };
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: FSE cache flush for %d flows\0".as_ptr()) as *const u8), ((b"dp_fisa_fse_cache_flush_timer\0".as_ptr()) as *const u8), (*(fse_cache_flush_rec)).flows_added);
    status = dp_rx_flow_send_htt_operation_cmd(dp_ctx, (((2 as i32)) as u32), (((&raw mut (rx_flow_tuple_info))) as *mut cdp_rx_flow_tuple_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send the cache invalidation\0".as_ptr()) as *const u8), ((b"dp_fisa_fse_cache_flush_timer\0".as_ptr()) as *const u8));
    }
    qdf_atomic_set((((&raw mut (*(fisa_hdl)).fse_cache_flush_posted)) as *mut atomic_t), (0 as i32));
}

// source line 276
unsafe extern "C" fn dp_rx_fst_cmem_deinit(mut fst: *mut dp_rx_fst) {
    let mut elem: *mut dp_fisa_rx_fst_update_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_fst_update_elem);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut i: i32 = 0 as i32;
    qdf_cancel_work((((&raw mut (*(fst)).fst_update_work)) as *mut __qdf_work_t));
    qdf_flush_work((((&raw mut (*(fst)).fst_update_work)) as *mut __qdf_work_t));
    qdf_flush_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(fst)).fst_update_wq);
    qdf_destroy_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(fst)).fst_update_wq);
    qdf_spin_lock_bh((((&raw mut (*(fst)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_rx_fst_cmem_deinit\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((qdf_list_peek_front((((&raw mut (*(fst)).fst_update_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head))) == ((0 as u32))) {
        elem = ((node) as *mut dp_fisa_rx_fst_update_elem);
        qdf_list_remove_front((((&raw mut (*(fst)).fst_update_list)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
        __qdf_mem_free(((elem) as *mut core::ffi::c_void));
    }
    qdf_spin_unlock_bh((((&raw mut (*(fst)).dp_rx_fst_lock)) as *mut qdf_spinlock));
    qdf_list_destroy((((&raw mut (*(fst)).fst_update_list)) as *mut qdf_list_s));
    qdf_event_destroy((((&raw mut (*(fst)).cmem_resp_event)) as *mut qdf_evt));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
            qdf_spinlock_destroy((((((((&raw mut (*(fst)).dp_rx_sw_ft_lock)) as *mut qdf_spinlock)).wrapping_offset((i) as isize))) as *mut qdf_spinlock));
        }
    }
}

// source line 309
unsafe extern "C" fn dp_rx_fst_cmem_init(mut fst: *mut dp_rx_fst) -> u32 {
    let mut i: i32 = 0 as i32;
    (*(fst)).fst_update_wq = qdf_alloc_high_prior_ordered_workqueue(((b"dp_rx_fst_update_wq\0".as_ptr()) as *mut u8));
    if (!(!((*(fst)).fst_update_wq).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate fst update wq\0".as_ptr()) as *const u8), ((b"dp_rx_fst_cmem_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(fst)).last_update_time_ns = (0 as u64);
    (*(fst)).update_count = (0 as u32);
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(fst)).fst_update_work)) as *mut __qdf_work_t), Some(dp_fisa_rx_fst_update_work), ((fst) as *mut core::ffi::c_void));
    qdf_list_create((((&raw mut (*(fst)).fst_update_list)) as *mut qdf_list_s), (((128 as i32)) as u32));
    qdf_event_create((((&raw mut (*(fst)).cmem_resp_event)) as *mut qdf_evt));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            qdf_spinlock_create((((((((&raw mut (*(fst)).dp_rx_sw_ft_lock)) as *mut qdf_spinlock)).wrapping_offset((i) as isize))) as *mut qdf_spinlock), ((b"dp_rx_fst_cmem_init\0".as_ptr()) as *const u8), (329 as i32));
        }
    }
    return (0 as u32);
}

// source line 370
unsafe extern "C" fn dp_rx_sw_ft_hist_init(mut sw_ft: *mut dp_fisa_rx_sw_ft, mut max_entries: u32, mut rx_pkt_tlv_size: u32) -> u32 {
    return (0 as u32);
}

// source line 377
unsafe extern "C" fn dp_rx_sw_ft_hist_deinit(mut sw_ft: *mut dp_fisa_rx_sw_ft, mut max_entries: u32) {
}

// source line 383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fst_attach(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut soc: *mut dp_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_soc);
    let mut dp_cfg: *mut wlan_dp_psoc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_cfg);
    let mut fst: *mut dp_rx_fst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_fst);
    let mut ft_entry: *mut dp_fisa_rx_sw_ft = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_fisa_rx_sw_ft);
    let mut soc_param: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    '__lbl_free_rx_fst: {
        '__lbl_free_hist: {
            '__lbl_timer_init_fail: {
                soc = (((*(dp_ctx)).cdp_soc) as *mut dp_soc);
                dp_cfg = (((&raw mut (*(dp_ctx)).dp_cfg)) as *mut wlan_dp_psoc_cfg);
                i = (0 as i32);
                if (!(wlan_dp_cfg_is_rx_fisa_enabled(dp_cfg))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX FISA feature is disabled\0".as_ptr()) as *const u8), ((b"dp_rx_fst_attach\0".as_ptr()) as *const u8));
                    return (((11 as i32)) as u32);
                }
                if !((*(dp_ctx)).rx_fst).is_null() {
                    qdf_trace_msg((((166 as i32)) as u32), (((2 as i32)) as u32), ((b"RX FST already allocated\n\0".as_ptr()) as *const u8));
                    return (0 as u32);
                }
                fst = ((__qdf_mem_malloc((656u64), ((b"dp_rx_fst_attach\0".as_ptr()) as *const u8), (((415 as i32)) as u32))) as *mut dp_rx_fst);
                if (!(!(fst).is_null())) {
                    return (((2 as i32)) as u32);
                }
                (*(fst)).rx_pkt_tlv_size = (0 as u16);
                status = cdp_txrx_get_psoc_param((*(dp_ctx)).cdp_soc, (((21 as i32)) as u32), (((&raw mut (soc_param))) as *mut cdp_config_param_t));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to fetch RX pkt tlv size\0".as_ptr()) as *const u8), ((b"dp_rx_fst_attach\0".as_ptr()) as *const u8));
                    break '__lbl_free_rx_fst;
                }
                (*(fst)).rx_pkt_tlv_size = (soc_param).rx_pkt_tlv_size;
                ((soc_param).fisa_params).rx_toeplitz_hash_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                status = cdp_txrx_get_psoc_param((*(dp_ctx)).cdp_soc, (((20 as i32)) as u32), (((&raw mut (soc_param))) as *mut cdp_config_param_t));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to fetch fisa params\0".as_ptr()) as *const u8), ((b"dp_rx_fst_attach\0".as_ptr()) as *const u8));
                    break '__lbl_free_rx_fst;
                }
                (*(fst)).max_skid_length = ((soc_param).fisa_params).rx_flow_max_search;
                (*(fst)).max_entries = ((((soc_param).fisa_params).fisa_fst_size) as u16);
                (*(fst)).rx_toeplitz_hash_key = ((soc_param).fisa_params).rx_toeplitz_hash_key;
                (*(fst)).hash_mask = (((((((*(fst)).max_entries) as i32)).wrapping_sub((1 as i32)))) as u32);
                (*(fst)).num_entries = (0 as u16);
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: FST setup params FT size %d, hash_mask 0x%x, skid_length %d\0".as_ptr()) as *const u8), ((b"dp_rx_fst_attach\0".as_ptr()) as *const u8), (((*(fst)).max_entries) as i32), (*(fst)).hash_mask, (((*(fst)).max_skid_length) as i32));
                (*(fst)).base = ((dp_context_alloc_mem(soc, (((6 as i32)) as u32), (((328u64)).wrapping_mul((((*(fst)).max_entries) as u64))))) as *mut u8);
                if (!(!((*(fst)).base).is_null())) {
                    status = (((2 as i32)) as u32);
                    break '__lbl_free_rx_fst;
                }
                ft_entry = (((*(fst)).base) as *mut dp_fisa_rx_sw_ft);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((*(fst)).max_entries) as i32)))) { break '__kf_loop_1; }
                        ((*(ft_entry).wrapping_offset((i) as isize))).napi_id = (((255 as i32)) as u8);
                    }
                }
                status = dp_rx_sw_ft_hist_init(ft_entry, (((*(fst)).max_entries) as u32), (((*(fst)).rx_pkt_tlv_size) as u32));
                if (((0 as u32)) != (status)) {
                    break '__lbl_free_hist;
                }
                (*(fst)).hal_rx_fst = hal_rx_fst_attach((((*(dp_ctx)).hal_soc) as *mut hal_soc_handle), (*(dp_ctx)).qdf_dev, (((&raw mut (*(fst)).hal_rx_fst_base_paddr)) as *mut u64), (*(fst)).max_entries, (*(fst)).max_skid_length, (*(fst)).rx_toeplitz_hash_key, (*(dp_ctx)).fst_cmem_base);
                if core::hint::unlikely((!(!((*(fst)).hal_rx_fst).is_null()))) {
                    qdf_trace_msg((((166 as i32)) as u32), (((2 as i32)) as u32), ((b"Rx Hal fst allocation failed, #entries:%d\n\0".as_ptr()) as *const u8), (((*(fst)).max_entries) as i32));
                    break '__lbl_free_hist;
                }
                qdf_spinlock_create((((&raw mut (*(fst)).dp_rx_fst_lock)) as *mut qdf_spinlock), ((b"dp_rx_fst_attach\0".as_ptr()) as *const u8), (481 as i32));
                status = qdf_timer_init((((*(dp_ctx)).qdf_dev) as *mut core::ffi::c_void), (((&raw mut (*(fst)).fse_cache_flush_timer)) as *mut __qdf_timer_t), Some(dp_fisa_fse_cache_flush_timer), ((dp_ctx) as *mut core::ffi::c_void), (((1 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((166 as i32)) as u32), (((2 as i32)) as u32), ((b"Failed to init cache_flush_timer\n\0".as_ptr()) as *const u8));
                    break '__lbl_timer_init_fail;
                }
                qdf_atomic_init((((&raw mut (*(fst)).fse_cache_flush_posted)) as *mut atomic_t));
                (*(fst)).fse_cache_flush_allow = ((1 as i32)) != 0;
                (*(fst)).rx_hash_enabled = wlan_cfg_is_rx_hash_enabled((*(soc)).wlan_cfg_ctx);
                (*(fst)).soc_hdl = soc;
                (*(fst)).dp_ctx = dp_ctx;
                (*(dp_ctx)).rx_fst = fst;
                (*(dp_ctx)).fisa_enable = (((1 as i32)) as u8);
                (*(dp_ctx)).fisa_lru_del_enable = ((wlan_dp_cfg_is_rx_fisa_lru_del_enabled(dp_cfg)) as u8);
                qdf_atomic_init((((&raw mut ((*(dp_ctx)).skip_fisa_param).skip_fisa)) as *mut atomic_t));
                qdf_atomic_init((((&raw mut (*(fst)).pm_suspended)) as *mut atomic_t));
                if (((((wlan_dp_fb_enabled(dp_ctx)) as i32)) != 0) || ((((wlan_dp_rx_is_latency_sensitive_reo_enabled()) as i32)) != 0)) {
                    (*(fst)).add_tcp_flow_to_fst = ((1 as i32)) != 0;
                }
                qdf_trace_msg((((166 as i32)) as u32), (((2 as i32)) as u32), ((b"Rx FST attach successful, #entries:%d\n\0".as_ptr()) as *const u8), (((*(fst)).max_entries) as i32));
                qdf_ssr_driver_dump_register_region(((b"dp_fisa\0".as_ptr()) as *mut u8), ((fst) as *mut core::ffi::c_void), (656u64));
                qdf_ssr_driver_dump_register_region(((b"dp_fisa_sw_fse_table\0".as_ptr()) as *mut u8), (((*(fst)).base) as *mut core::ffi::c_void), (((328u64)).wrapping_mul((((*(fst)).max_entries) as u64))));
                return (0 as u32);
            } // label: timer_init_fail
            qdf_spinlock_destroy((((&raw mut (*(fst)).dp_rx_fst_lock)) as *mut qdf_spinlock));
            hal_rx_fst_detach((((*(dp_ctx)).hal_soc) as *mut hal_soc_handle), (*(fst)).hal_rx_fst, (*(dp_ctx)).qdf_dev, (*(dp_ctx)).fst_cmem_base);
        } // label: free_hist
        dp_rx_sw_ft_hist_deinit((((*(fst)).base) as *mut dp_fisa_rx_sw_ft), (((*(fst)).max_entries) as u32));
        dp_context_free_mem(soc, (((6 as i32)) as u32), (((*(fst)).base) as *mut core::ffi::c_void));
    } // label: free_rx_fst
    __qdf_mem_free(((fst) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 541
unsafe extern "C" fn dp_rx_fst_check_cmem_support(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    let mut status: u32 = 0 as u32;
    if (((!((*(dp_ctx)).fst_in_cmem))) && ((((*(dp_ctx)).fst_cmem_base) == ((0 as u64))))) {
        return;
    }
    status = dp_rx_fst_cmem_init(fst);
    if ((status) != ((0 as u32))) {
        return;
    }
    hal_rx_fst_detach((((*(dp_ctx)).hal_soc) as *mut hal_soc_handle), (*(fst)).hal_rx_fst, (*(dp_ctx)).qdf_dev, (*(dp_ctx)).fst_cmem_base);
    (*(fst)).hal_rx_fst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_rx_fst);
    (*(fst)).hal_rx_fst_base_paddr = (0 as u64);
    (*(fst)).flow_deletion_supported = ((1 as i32)) != 0;
    (*(fst)).fst_in_cmem = ((1 as i32)) != 0;
}

// source line 573
unsafe extern "C" fn dp_rx_flow_send_fst_fw_setup(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut fisa_hw_fst_setup_cmd: dp_htt_rx_flow_fst_setup = { let mut __init: dp_htt_rx_flow_fst_setup = core::mem::zeroed();
__init.pdev_id = (0 as u8);
__init };
    let mut fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    let mut cfg: cdp_fisa_config = core::mem::zeroed::<cdp_fisa_config>();
    let mut status: u32 = 0 as u32;
    dp_rx_fst_check_cmem_support(dp_ctx);
    (fisa_hw_fst_setup_cmd).pdev_id = (0 as u8);
    (fisa_hw_fst_setup_cmd).max_entries = (((*(fst)).max_entries) as u32);
    (fisa_hw_fst_setup_cmd).max_search = (((*(fst)).max_skid_length) as u32);
    if ((*(dp_ctx)).fst_cmem_base) != 0 {
        (fisa_hw_fst_setup_cmd).base_addr_lo = (((((*(dp_ctx)).fst_cmem_base) & ((((4294967295 as u32)) as u64)))) as u32);
        (fisa_hw_fst_setup_cmd).base_addr_hi = (((((((*(dp_ctx)).fst_cmem_base) >> (((32 as i32)) as u32))) | ((((16 as i32)) as u64)))) as u32);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: cmem base address 0x%llx\0".as_ptr()) as *const u8), ((b"dp_rx_flow_send_fst_fw_setup\0".as_ptr()) as *const u8), (*(dp_ctx)).fst_cmem_base);
    } else {
        (fisa_hw_fst_setup_cmd).base_addr_lo = (((((*(fst)).hal_rx_fst_base_paddr) & ((((4294967295 as u32)) as u64)))) as u32);
        (fisa_hw_fst_setup_cmd).base_addr_hi = (((((*(fst)).hal_rx_fst_base_paddr) >> (((32 as i32)) as u32))) as u32);
    }
    (fisa_hw_fst_setup_cmd).ip_da_sa_prefix = (((2 as i32)) as u32);
    (fisa_hw_fst_setup_cmd).hash_key_len = (((40 as i32)) as u32);
    (fisa_hw_fst_setup_cmd).hash_key = (*(fst)).rx_toeplitz_hash_key;
    (cfg).fse_setup_info = (((&raw mut (fisa_hw_fst_setup_cmd))) as *mut dp_htt_rx_flow_fst_setup);
    status = cdp_txrx_fisa_config((*(dp_ctx)).cdp_soc, (0 as u8), (((2 as i32)) as u32), (((&raw mut (cfg))) as *mut cdp_fisa_config));
    if (((!((*(fst)).fst_in_cmem))) || (((*(dp_ctx)).fst_cmem_base) != 0)) {
        return status;
    }
    status = qdf_wait_single_event((((&raw mut (*(fst)).cmem_resp_event)) as *mut qdf_evt), (((2000 as i32)) as u32));
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FST params after CMEM update FT size %d, hash_mask 0x%x\0".as_ptr()) as *const u8), ((b"dp_rx_flow_send_fst_fw_setup\0".as_ptr()) as *const u8), (((*(fst)).max_entries) as i32), (*(fst)).hash_mask);
    return status;
}

// source line 626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fst_detach(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut soc: *mut dp_soc = (((*(dp_ctx)).cdp_soc) as *mut dp_soc);
    let mut dp_fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    if core::hint::likely(!(dp_fst).is_null()) {
        qdf_ssr_driver_dump_unregister_region(((b"dp_fisa_sw_fse_table\0".as_ptr()) as *mut u8));
        qdf_ssr_driver_dump_unregister_region(((b"dp_fisa\0".as_ptr()) as *mut u8));
        qdf_timer_sync_cancel((((&raw mut (*(dp_fst)).fse_cache_flush_timer)) as *mut __qdf_timer_t));
        if (*(dp_fst)).fst_in_cmem {
            dp_rx_fst_cmem_deinit(dp_fst);
        } else {
            hal_rx_fst_detach((*(soc)).hal_soc, (*(dp_fst)).hal_rx_fst, (*(soc)).osdev, (*(dp_ctx)).fst_cmem_base);
        }
        dp_rx_sw_ft_hist_deinit((((*(dp_fst)).base) as *mut dp_fisa_rx_sw_ft), (((*(dp_fst)).max_entries) as u32));
        dp_context_free_mem(soc, (((6 as i32)) as u32), (((*(dp_fst)).base) as *mut core::ffi::c_void));
        qdf_spinlock_destroy((((&raw mut (*(dp_fst)).dp_rx_fst_lock)) as *mut qdf_spinlock));
        __qdf_mem_free(((dp_fst) as *mut core::ffi::c_void));
    }
    (*(dp_ctx)).rx_fst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_fst);
    qdf_trace_msg((((69 as i32)) as u32), (((8 as i32)) as u32), ((b"Rx FST detached\n\0".as_ptr()) as *const u8));
}

// source line 663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fst_update_cmem_params(mut soc: *mut dp_soc, mut num_entries: u16, mut cmem_ba_lo: u32, mut cmem_ba_hi: u32) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    let mut fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    (*(fst)).max_entries = num_entries;
    (*(fst)).hash_mask = (((((((*(fst)).max_entries) as i32)).wrapping_sub((1 as i32)))) as u32);
    (*(fst)).cmem_ba = cmem_ba_lo;
    if ((((((*(dp_ctx)).fst_in_cmem) as i32)) != 0) && ((((*(dp_ctx)).fst_cmem_base) == ((0 as u64))))) {
        qdf_event_set((((&raw mut (*(fst)).cmem_resp_event)) as *mut qdf_evt));
    }
}

// source line 678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fst_update_pm_suspend_status(mut dp_ctx: *mut wlan_dp_psoc_context, mut suspended: bool) {
    let mut fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    if (!(!(fst).is_null())) {
        return;
    }
    if suspended {
        qdf_atomic_set((((&raw mut (*(fst)).pm_suspended)) as *mut atomic_t), (1 as i32));
    } else {
        qdf_atomic_set((((&raw mut (*(fst)).pm_suspended)) as *mut atomic_t), (0 as i32));
    }
}

// source line 692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fst_requeue_wq(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    if (((!(!(fst).is_null()))) || ((!((*(fst)).fst_wq_defer)))) {
        return;
    }
    (*(fst)).fst_wq_defer = ((0 as i32)) != 0;
    qdf_queue_work((((*((*(fst)).soc_hdl)).osdev) as *mut core::ffi::c_void), (*(fst)).fst_update_wq, (((&raw mut (*(fst)).fst_update_work)) as *mut __qdf_work_t));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: requeued defer fst update task\0".as_ptr()) as *const u8), ((b"dp_rx_fst_requeue_wq\0".as_ptr()) as *const u8));
}

// source line 707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fst_target_config(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut soc: *mut dp_soc = cdp_soc_t_to_dp_soc((*(dp_ctx)).cdp_soc);
    let mut status: u32 = 0 as u32;
    let mut fst: *mut dp_rx_fst = (*(dp_ctx)).rx_fst;
    if (!(((*(dp_ctx)).fisa_enable) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX FISA feature is disabled\0".as_ptr()) as *const u8), ((b"dp_rx_fst_target_config\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    status = dp_rx_flow_send_fst_fw_setup(dp_ctx);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_rx_flow_send_fst_fw_setup failed %d\0".as_ptr()) as *const u8), ((b"dp_rx_fst_target_config\0".as_ptr()) as *const u8), status);
        return status;
    }
    if ((*(dp_ctx)).fst_cmem_base) != 0 {
        (*(dp_ctx)).fst_in_cmem = ((1 as i32)) != 0;
        dp_rx_fst_update_cmem_params(soc, (*(fst)).max_entries, (((((*(dp_ctx)).fst_cmem_base) & ((((4294967295 as u32)) as u64)))) as u32), (((((*(dp_ctx)).fst_cmem_base) >> (((32 as i32)) as u32))) as u32));
    }
    return status;
}

// source line 736
unsafe extern "C" fn dp_rx_fisa_get_max_aggr_supported(mut dp_ctx: *mut wlan_dp_psoc_context) -> u8 {
    if (!((*(dp_ctx)).fisa_dynamic_aggr_size_support)) {
        return (((15 as i32)) as u8);
    }
    match ((hal_get_target_type((((*(dp_ctx)).hal_soc) as *mut hal_soc_handle))) as i128) {
        38 => '__kf_sw_1: {
            return (((31 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (((15 as i32)) as u8);
        },
    }
    0 as u8
}

// source line 751
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_fisa_config(mut dp_ctx: *mut wlan_dp_psoc_context) -> u32 {
    let mut fisa_config: dp_htt_rx_fisa_cfg = core::mem::zeroed::<dp_htt_rx_fisa_cfg>();
    let mut cfg: cdp_fisa_config = core::mem::zeroed::<cdp_fisa_config>();
    (fisa_config).pdev_id = (0 as u8);
    (fisa_config).fisa_timeout = (4294967295 as u32);
    (fisa_config).max_aggr_supported = dp_rx_fisa_get_max_aggr_supported(dp_ctx);
    (cfg).fisa_config = (((&raw mut (fisa_config))) as *mut dp_htt_rx_fisa_cfg);
    return cdp_txrx_fisa_config((*(dp_ctx)).cdp_soc, (0 as u8), (0 as u32), (((&raw mut (cfg))) as *mut cdp_fisa_config));
}

// source line 767
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fisa_cfg_init(mut config: *mut wlan_dp_psoc_cfg, mut psoc: *mut wlan_objmgr_psoc) {
    (*(config)).fisa_enable = (((*(cfg_psoc_get_values(psoc))).__CFG_DP_RX_FISA_ENABLE_internal) as u32);
    (*(config)).is_rx_fisa_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_DP_RX_FISA_ENABLE_internal;
    (*(config)).is_rx_fisa_lru_del_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_DP_RX_FISA_LRU_DEL_ENABLE_internal;
}

