// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_rx_thread
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_rx_thread.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 74
#[inline(always)]
unsafe extern "C" fn dp_rx_tm_walk_skb_list(mut nbuf_list: *mut sk_buff) {
}

// source line 86
unsafe extern "C" fn dp_rx_refill_thread_set_affinity(mut refill_thread: *mut dp_rx_refill_thread) {
    let mut cpus: u32 = 0 as u32;
    let mut new_mask_str: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    let mut new_mask: cpumask = core::mem::zeroed::<cpumask>();
    let mut perf_cpu_cluster: i32 = ((hif_get_perf_cluster_bitmap()) as i32);
    let mut package_id: i32 = 0 as i32;
    qdf_cpumask_clear((((&raw mut (new_mask))) as *mut cpumask));
    {
        cpus = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpus; let __nv = (__old).wrapping_add(1); cpus = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_online_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpus) as u64))) as u32); cpus = __v; __v }; ((cpus) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            package_id = qdf_topology_physical_package_id(cpus);
            if ((((package_id) >= ((0 as i32)))) && (((((((1 as u64)) << ((package_id) as u32))) & (((perf_cpu_cluster) as u64)))) != 0)) {
                qdf_cpumask_set_cpu(cpus, (((&raw mut (new_mask))) as *mut cpumask));
            }
        }
    }
    qdf_thread_set_cpus_allowed_mask((*(refill_thread)).task, (((&raw mut (new_mask))) as *mut cpumask));
    qdf_thread_cpumap_print_to_pagebuf(((0 as i32)) != 0, (((&raw mut (new_mask_str))) as *mut u8), (((&raw mut (new_mask))) as *mut cpumask));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Refill Thread CPU mask  %s\0".as_ptr()) as *const u8), (((&raw mut (new_mask_str))) as *mut u8));
}

// source line 119
#[inline(always)]
unsafe extern "C" fn dp_rx_tm_get_soc_handle(mut rx_tm_handle_cmn: *mut dp_rx_tm_handle_cmn) -> *mut cdp_soc_t {
    let mut txrx_handle_cmn: *mut dp_txrx_handle_cmn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_handle_cmn);
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    txrx_handle_cmn = dp_rx_thread_get_txrx_handle(rx_tm_handle_cmn);
    soc = dp_txrx_get_soc_from_ext_handle(txrx_handle_cmn);
    return soc;
}

// source line 138
unsafe extern "C" fn dp_rx_tm_thread_dump_stats(mut rx_thread: *mut dp_rx_thread) {
    let mut reo_ring_num: u8 = 0 as u8;
    let mut off: u32 = (0 as u32);
    let mut nbuf_queued_string: [u8; 100] = core::mem::zeroed::<[u8; 100]>();
    let mut total_queued: u32 = (0 as u32);
    let mut temp: u32 = (0 as u32);
    qdf_mem_zero((((((&raw mut (nbuf_queued_string))) as *mut u8)) as *mut core::ffi::c_void), (((100u64)) as u32));
    {
        reo_ring_num = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = reo_ring_num; let __nv = (__old).wrapping_add(1); reo_ring_num = __nv; __old }; }
            if !(((((reo_ring_num) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            temp = (*((((&raw mut ((*(rx_thread)).stats).nbuf_queued)) as *mut u32)).wrapping_offset((reo_ring_num) as isize));
            if (!((temp) != 0)) {
                continue '__kf_loop_1;
            }
            { let __old = total_queued; let __nv = __old.wrapping_add(temp); total_queued = __nv; __nv };
            if ((((off) as u64)) >= ((100u64))) {
                continue '__kf_loop_1;
            }
            { let __old = off; let __nv = __old.wrapping_add(((scnprintf((((((((&raw mut (nbuf_queued_string))) as *mut u8)).wrapping_offset((off) as isize))) as *mut u8), (((100u64)).wrapping_sub(((off) as u64))), ((b"reo[%u]:%u \0".as_ptr()) as *const u8), ((reo_ring_num) as i32), temp)) as u32)); off = __nv; __nv };
        }
    }
    if (!((total_queued) != 0)) {
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: thread:%u - qlen:%u queued:(total:%u %s) dequeued:%u stack:%u gro_flushes: %u gro_flushes_by_vdev_del: %u rx_flushes: %u max_len:%u invalid(peer:%u vdev:%u rx-handle:%u others:%u enq fail:%u)\0".as_ptr()) as *const u8), ((b"dp_rx_tm_thread_dump_stats\0".as_ptr()) as *const u8), (((*(rx_thread)).id) as i32), qdf_nbuf_queue_head_qlen((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head)), total_queued, (((&raw mut (nbuf_queued_string))) as *mut u8), ((*(rx_thread)).stats).nbuf_dequeued, ((*(rx_thread)).stats).nbuf_sent_to_stack, ((*(rx_thread)).stats).gro_flushes, ((*(rx_thread)).stats).gro_flushes_by_vdev_del, ((*(rx_thread)).stats).rx_flushed, ((*(rx_thread)).stats).nbufq_max_len, ((*(rx_thread)).stats).dropped_invalid_peer, ((*(rx_thread)).stats).dropped_invalid_vdev, ((*(rx_thread)).stats).dropped_invalid_os_rx_handles, ((*(rx_thread)).stats).dropped_others, ((*(rx_thread)).stats).dropped_enq_fail);
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tm_dump_stats(mut rx_tm_hdl: *mut dp_rx_tm_handle) -> u32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(rx_tm_hdl)).num_dp_rx_threads) as i32)))) { break '__kf_loop_1; }
            if (!(!((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            dp_rx_tm_thread_dump_stats((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)));
        }
    }
    return (0 as u32);
}

// source line 264
#[inline(always)]
unsafe extern "C" fn dp_check_and_update_pending(mut tm_handle_cmn: *mut dp_rx_tm_handle_cmn) -> u32 {
    return (0 as u32);
}

// source line 285
unsafe extern "C" fn dp_rx_tm_thread_enqueue(mut rx_thread: *mut dp_rx_thread, mut nbuf_list: *mut sk_buff) -> u32 {
    let mut head_ptr: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut next_ptr_list: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut temp_qlen: u32 = 0 as u32;
    let mut num_elements_in_nbuf: u32 = 0 as u32;
    let mut nbuf_queued: u32 = 0 as u32;
    let mut tm_handle_cmn: *mut dp_rx_tm_handle_cmn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tm_handle_cmn);
    let mut reo_ring_num: u8 = 0 as u8;
    let mut wait_q_ptr: *mut wait_queue_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
    let mut allow_dropping: u8 = 0 as u8;
    '__lbl_enq_done: {
        reo_ring_num = ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf_list)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
        tm_handle_cmn = (*(rx_thread)).rtm_handle_cmn;
        if (!(!(tm_handle_cmn).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: tm_handle_cmn is null!\0".as_ptr()) as *const u8), ((b"dp_rx_tm_thread_enqueue\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            return (((16 as i32)) as u32);
        }
        wait_q_ptr = (((&raw mut (*(rx_thread)).wait_q)) as *mut wait_queue_head);
        if ((((reo_ring_num) as i32)) >= ((8 as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: incorrect ring %u\0".as_ptr()) as *const u8), ((b"dp_rx_tm_thread_enqueue\0".as_ptr()) as *const u8), ((reo_ring_num) as i32));
            {
                {
                }
            }
            return (((16 as i32)) as u32);
        }
        num_elements_in_nbuf = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(nbuf_list)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447));
        nbuf_queued = num_elements_in_nbuf;
        allow_dropping = ((qdf_atomic_read((((&raw mut (*(((tm_handle_cmn) as *mut dp_rx_tm_handle))).allow_dropping)) as *mut atomic_t))) as u8);
        if core::hint::unlikely((allow_dropping) != 0) {
            qdf_nbuf_list_free(nbuf_list);
            { let __lp = ((&raw mut ((*(rx_thread)).stats).dropped_enq_fail)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_elements_in_nbuf); *__lp = __nv; __nv };
            nbuf_queued = (0 as u32);
            break '__lbl_enq_done;
        }
        dp_rx_tm_walk_skb_list(nbuf_list);
        head_ptr = nbuf_list;
        '__kf_loop_1: while core::hint::unlikely(((!(head_ptr).is_null()) && (!(qdf_nbuf_get_ext_list(head_ptr)).is_null()))) {
            __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(head_ptr)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), (((1 as i32)) as u32));
            { let __old = num_elements_in_nbuf; let __nv = (__old).wrapping_sub(1); num_elements_in_nbuf = __nv; __old };
            next_ptr_list = (*(head_ptr)).next;
            qdf_nbuf_set_next(head_ptr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
            { let __old = nbuf_queued; let __nv = __old.wrapping_add(((qdf_nbuf_get_gso_segs(head_ptr)) as u32)); nbuf_queued = __nv; __nv };
            qdf_nbuf_queue_head_enqueue_tail((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head), head_ptr);
            head_ptr = next_ptr_list;
        }
        if (!(!(head_ptr).is_null())) {
            break '__lbl_enq_done;
        }
        __anon_rec_32cab81bb447::__bf_set_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(head_ptr)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *mut __anon_rec_32cab81bb447), num_elements_in_nbuf);
        next_ptr_list = (*(head_ptr)).next;
        if !(next_ptr_list).is_null() {
            qdf_nbuf_append_ext_list(head_ptr, next_ptr_list, (0 as u64));
            __qdf_trace_noop((((69 as i32)) as u32), ((b"appended next_ptr_list %pK to nbuf %pK ext list %pK\0".as_ptr()) as *const u8), qdf_nbuf_next(nbuf_list), nbuf_list, qdf_nbuf_get_ext_list(nbuf_list));
        }
        qdf_nbuf_set_next(head_ptr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
        qdf_nbuf_queue_head_enqueue_tail((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head), head_ptr);
    } // label: enq_done
    temp_qlen = qdf_nbuf_queue_head_qlen((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head));
    { let __lp = ((((((&raw mut ((*(rx_thread)).stats).nbuf_queued)) as *mut u32)).wrapping_offset((reo_ring_num) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(nbuf_queued); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*(rx_thread)).stats).nbuf_queued_total)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(nbuf_queued); *__lp = __nv; __nv };
    dp_check_and_update_pending(tm_handle_cmn);
    if ((temp_qlen) > (((*(rx_thread)).stats).nbufq_max_len)) {
        ((*(rx_thread)).stats).nbufq_max_len = temp_qlen;
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"enqueue packet thread %pK wait queue %pK qlen %u\0".as_ptr()) as *const u8), rx_thread, wait_q_ptr, qdf_nbuf_queue_head_qlen((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head)));
    __qdf_set_bit((((1 as i32)) as u32), (((&raw mut (*(rx_thread)).event_flag)) as *mut u64));
    __wake_up(wait_q_ptr, (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as u32);
    0 as u32
}

// source line 390
unsafe extern "C" fn dp_rx_tm_thread_gro_flush_ind(mut rx_thread: *mut dp_rx_thread, mut flush_code: u32) -> u32 {
    let mut tm_handle_cmn: *mut dp_rx_tm_handle_cmn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tm_handle_cmn);
    let mut wait_q_ptr: *mut wait_queue_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
    tm_handle_cmn = (*(rx_thread)).rtm_handle_cmn;
    wait_q_ptr = (((&raw mut (*(rx_thread)).wait_q)) as *mut wait_queue_head);
    qdf_atomic_set((((&raw mut (*(rx_thread)).gro_flush_ind)) as *mut atomic_t), ((flush_code) as i32));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Flush indication received\0".as_ptr()) as *const u8));
    __qdf_set_bit((((1 as i32)) as u32), (((&raw mut (*(rx_thread)).event_flag)) as *mut u64));
    __wake_up(wait_q_ptr, (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 414
unsafe extern "C" fn dp_rx_thread_adjust_nbuf_list(mut head: *mut sk_buff) {
    let mut next_ptr_list: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nbuf_list: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    nbuf_list = head;
    if ((!(head).is_null()) && (((((__anon_rec_32cab81bb447::__bf_get_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32)) > ((1 as i32))))) {
        next_ptr_list = qdf_nbuf_get_ext_list(head);
        qdf_nbuf_append_ext_list(head, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff), (0 as u64));
        qdf_nbuf_set_next(nbuf_list, next_ptr_list);
        dp_rx_tm_walk_skb_list(nbuf_list);
    }
}

// source line 434
unsafe extern "C" fn dp_rx_tm_thread_dequeue(mut rx_thread: *mut dp_rx_thread) -> *mut sk_buff {
    let mut head: *mut sk_buff = qdf_nbuf_queue_head_dequeue((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head));
    dp_rx_thread_adjust_nbuf_list(head);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"Dequeued %pK nbuf_list\0".as_ptr()) as *const u8), head);
    return head;
}

// source line 462
#[inline(always)]
unsafe extern "C" fn dp_rx_thread_should_yield(mut rx_thread: *mut dp_rx_thread, mut iter: u32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 475
unsafe extern "C" fn dp_rx_thread_process_nbufq(mut rx_thread: *mut dp_rx_thread) -> i32 {
    let mut nbuf_list: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut vdev_id: u8 = 0 as u8;
    let mut stack_fn: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>::None);
    let mut osif_vdev: *mut ol_osif_vdev_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_osif_vdev_t);
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut num_list_elements: u32 = (0 as u32);
    let mut iterates: u32 = (0 as u32);
    let mut txrx_handle_cmn: *mut dp_txrx_handle_cmn = dp_rx_thread_get_txrx_handle((*(rx_thread)).rtm_handle_cmn);
    soc = dp_txrx_get_soc_from_ext_handle(txrx_handle_cmn);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid soc!\0".as_ptr()) as *const u8), ((b"dp_rx_thread_process_nbufq\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"enter: qlen  %u\0".as_ptr()) as *const u8), qdf_nbuf_queue_head_qlen((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head)));
    nbuf_list = dp_rx_tm_thread_dequeue(rx_thread);
    '__kf_loop_1: while !(nbuf_list).is_null() {
        num_list_elements = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(nbuf_list)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447));
        { let __old = num_list_elements; let __nv = __old.wrapping_add(((qdf_nbuf_get_gso_segs(nbuf_list)) as u32)); num_list_elements = __nv; __nv };
        { let __lp = ((&raw mut ((*(rx_thread)).stats).nbuf_dequeued)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_list_elements); *__lp = __nv; __nv };
        { let __old = iterates; let __nv = __old.wrapping_add(num_list_elements); iterates = __nv; __nv };
        vdev_id = ((__anon_rec_32cab81bb447::__bf_get_vdev_id((((&raw mut ((*((((((&raw mut (*(nbuf_list)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8);
        cdp_get_os_rx_handles_from_vdev(soc, vdev_id, (((&raw mut (stack_fn))) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff) -> u32>), (((&raw mut (osif_vdev))) as *mut *mut ol_osif_vdev_t));
        __qdf_trace_noop((((69 as i32)) as u32), ((b"rx_thread %pK sending packet %pK to stack\0".as_ptr()) as *const u8), rx_thread, nbuf_list);
        if (((((!((stack_fn).is_some()))) || ((!(!(osif_vdev).is_null()))))) || ((((0 as u32)) != (((stack_fn).unwrap_unchecked())(((osif_vdev) as *mut core::ffi::c_void), nbuf_list))))) {
            { let __lp = ((&raw mut ((*(rx_thread)).stats).dropped_invalid_os_rx_handles)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_list_elements); *__lp = __nv; __nv };
            qdf_nbuf_list_free(nbuf_list);
        } else {
            { let __lp = ((&raw mut ((*(rx_thread)).stats).nbuf_sent_to_stack)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_list_elements); *__lp = __nv; __nv };
        }
        if core::hint::unlikely(dp_rx_thread_should_yield(rx_thread, iterates)) {
            { let __lp = ((&raw mut ((*(rx_thread)).stats).rx_nbufq_loop_yield)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_loop_1;
        }
        nbuf_list = dp_rx_tm_thread_dequeue(rx_thread);
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"exit: qlen  %u\0".as_ptr()) as *const u8), qdf_nbuf_queue_head_qlen((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head)));
    return (0 as i32);
}

// source line 544
unsafe extern "C" fn dp_rx_thread_gro_flush(mut rx_thread: *mut dp_rx_thread, mut gro_flush_code: u32) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context is NULL\0".as_ptr()) as *const u8), ((b"dp_rx_thread_gro_flush\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"flushing packets for thread %u\0".as_ptr()) as *const u8), (((*(rx_thread)).id) as i32));
    qdf_local_bh_disable();
    ((((*(dp_ctx)).dp_ops).dp_rx_thread_napi_gro_flush).unwrap_unchecked())((((&raw mut (*(rx_thread)).napi)) as *mut napi_struct), gro_flush_code);
    qdf_local_bh_enable();
    { let __lp = ((&raw mut ((*(rx_thread)).stats).gro_flushes)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 569
#[inline(always)]
unsafe extern "C" fn dp_rx_should_flush(mut rx_thread: *mut dp_rx_thread) -> u32 {
    let mut gro_flush_code: u32 = ((qdf_atomic_read((((&raw mut (*(rx_thread)).gro_flush_ind)) as *mut atomic_t))) as u32);
    if (qdf_atomic_test_bit((4 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0 {
        gro_flush_code = (((1 as i32)) as u32);
    }
    return gro_flush_code;
}

// source line 592
unsafe extern "C" fn dp_rx_thread_sub_loop(mut rx_thread: *mut dp_rx_thread, mut shutdown: *mut bool) -> i32 {
    let mut gro_flush_code: u32 = 0 as u32;
    let mut netdev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut i: i32 = 0 as i32;
    '__kf_loop_1: while ((1 as i32)) != 0 {
        if (qdf_atomic_test_and_clear_bit((16 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0 {
            if (qdf_atomic_test_and_clear_bit((2 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0 {
                qdf_event_set((((&raw mut (*(rx_thread)).suspend_event)) as *mut qdf_evt));
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((6 as i32)))) { break '__kf_loop_2; }
                    netdev = (*((((&raw mut (*(rx_thread)).net_dev)) as *mut *mut net_device)).wrapping_offset((i) as isize));
                    if !(netdev).is_null() {
                        qdf_net_if_release_dev(((netdev) as *mut qdf_net_if));
                        (*((((&raw mut (*(rx_thread)).net_dev)) as *mut *mut net_device)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
                        { let __lp = ((&raw mut ((*(rx_thread)).stats).num_ndev_release)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
            }
            __qdf_trace_noop((((69 as i32)) as u32), ((b"shutting down (%s) id %d pid %d\0".as_ptr()) as *const u8), qdf_get_current_comm(), (((*(rx_thread)).id) as i32), qdf_get_current_pid());
            (*(shutdown)) = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
        dp_rx_thread_process_nbufq(rx_thread);
        gro_flush_code = dp_rx_should_flush(rx_thread);
        if ((gro_flush_code) != ((0 as u32))) {
            dp_rx_thread_gro_flush(rx_thread, gro_flush_code);
            qdf_atomic_set((((&raw mut (*(rx_thread)).gro_flush_ind)) as *mut atomic_t), (0 as i32));
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_3; }
                if (qdf_atomic_test_and_clear_bit(i, (((((&raw mut (*(rx_thread)).vdev_del_event_flag)) as *mut u64)) as *mut u64))) != 0 {
                    netdev = (*((((&raw mut (*(rx_thread)).net_dev)) as *mut *mut net_device)).wrapping_offset((i) as isize));
                    if !(netdev).is_null() {
                        qdf_net_if_release_dev(((netdev) as *mut qdf_net_if));
                        (*((((&raw mut (*(rx_thread)).net_dev)) as *mut *mut net_device)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
                        { let __lp = ((&raw mut ((*(rx_thread)).stats).num_ndev_release)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    qdf_event_set((((((((&raw mut (*(rx_thread)).vdev_del_event)) as *mut qdf_evt)).wrapping_offset((i) as isize))) as *mut qdf_evt));
                }
            }
        }
        if (qdf_atomic_test_and_clear_bit((4 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0 {
            { let __lp = ((&raw mut ((*(rx_thread)).stats).gro_flushes_by_vdev_del)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (qdf_nbuf_queue_head_qlen((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head))) != 0 {
                continue '__kf_loop_1;
            }
        }
        if (qdf_atomic_test_and_clear_bit((2 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0 {
            __qdf_trace_noop((((69 as i32)) as u32), ((b"received suspend ind (%s) id %d pid %d\0".as_ptr()) as *const u8), qdf_get_current_comm(), (((*(rx_thread)).id) as i32), qdf_get_current_pid());
            qdf_event_set((((&raw mut (*(rx_thread)).suspend_event)) as *mut qdf_evt));
            __qdf_trace_noop((((69 as i32)) as u32), ((b"waiting for resume (%s) id %d pid %d\0".as_ptr()) as *const u8), qdf_get_current_comm(), (((*(rx_thread)).id) as i32), qdf_get_current_pid());
            qdf_wait_single_event((((&raw mut (*(rx_thread)).resume_event)) as *mut qdf_evt), (0 as u32));
        }
        break '__kf_loop_1;
    }
    return (0 as i32);
}

// source line 682
unsafe extern "C" fn dp_rx_thread_loop(mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rx_thread: *mut dp_rx_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_thread);
    let mut shutdown: bool = false;
    let mut status: i32 = 0 as i32;
    let mut status_intr: u32 = 0 as u32;
    let mut tm_handle_cmn: *mut dp_rx_tm_handle_cmn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tm_handle_cmn);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rx_thread = ((arg) as *mut dp_rx_thread);
                shutdown = ((0 as i32)) != 0;
                if (!(!(arg).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bad Args passed\0".as_ptr()) as *const u8), ((b"dp_rx_thread_loop\0".as_ptr()) as *const u8));
                    return (0 as i32);
                }
                tm_handle_cmn = (*(rx_thread)).rtm_handle_cmn;
                qdf_set_user_nice(qdf_get_current_task(), ((((1 as i32)).wrapping_neg()) as i64));
                qdf_set_wake_up_idle(((1 as i32)) != 0);
                qdf_event_set((((&raw mut (*(rx_thread)).start_event)) as *mut qdf_evt));
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: starting rx_thread (%s) id %d pid %d\0".as_ptr()) as *const u8), ((b"dp_rx_thread_loop\0".as_ptr()) as *const u8), qdf_get_current_comm(), (((*(rx_thread)).id) as i32), qdf_get_current_pid());
                '__kf_loop_1: while (!(shutdown)) {
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"sleeping\0".as_ptr()) as *const u8));
                    status = { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((((((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0) || ((qdf_atomic_test_bit((2 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0))) || ((qdf_atomic_test_bit((4 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0)))) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (*(rx_thread)).wait_q)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (((((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0) || ((qdf_atomic_test_bit((2 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0))) || ((qdf_atomic_test_bit((4 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0)) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (((((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0) || ((qdf_atomic_test_bit((2 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0))) || ((qdf_atomic_test_bit((4 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0)) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(rx_thread)).wait_q)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"woken up\0".as_ptr()) as *const u8));
                    status_intr = qdf_status_from_os_return(status);
                    if ((status_intr) == ((((48 as i32)) as u32))) {
                        {
                        }
                        break '__kf_loop_1;
                    }
                    qdf_atomic_clear_bit((1 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64));
                    dp_rx_thread_sub_loop(rx_thread, (((&raw mut (shutdown))) as *mut bool));
                }
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: exiting (%s) id %d pid %d\0".as_ptr()) as *const u8), ((b"dp_rx_thread_loop\0".as_ptr()) as *const u8), qdf_get_current_comm(), (((*(rx_thread)).id) as i32), qdf_get_current_pid());
                qdf_event_set((((&raw mut (*(rx_thread)).shutdown_event)) as *mut qdf_evt));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 733
unsafe extern "C" fn dp_rx_refill_thread_sub_loop(mut rx_thread: *mut dp_rx_refill_thread, mut shutdown: *mut bool) -> i32 {
    '__kf_loop_1: while ((1 as i32)) != 0 {
        if (qdf_atomic_test_and_clear_bit((4 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0 {
            if (qdf_atomic_test_and_clear_bit((2 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0 {
                qdf_event_set((((&raw mut (*(rx_thread)).suspend_event)) as *mut qdf_evt));
            }
            __qdf_trace_noop((((69 as i32)) as u32), ((b"shutting down (%s) pid %d\0".as_ptr()) as *const u8), qdf_get_current_comm(), qdf_get_current_pid());
            (*(shutdown)) = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
        if (qdf_atomic_test_and_clear_bit((16 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0 {
            wlan_dp_resource_mgr_upscale_resources(rx_thread);
            break '__kf_loop_1;
        }
        if (qdf_atomic_test_and_clear_bit((32 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0 {
            wlan_dp_resource_mgr_downscale_resources();
            break '__kf_loop_1;
        }
        dp_rx_refill_buff_pool_enqueue((((*(rx_thread)).soc) as *mut dp_soc));
        if (qdf_atomic_test_and_clear_bit((2 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0 {
            __qdf_trace_noop((((69 as i32)) as u32), ((b"refill thread received suspend ind (%s) pid %d\0".as_ptr()) as *const u8), qdf_get_current_comm(), qdf_get_current_pid());
            qdf_event_set((((&raw mut (*(rx_thread)).suspend_event)) as *mut qdf_evt));
            __qdf_trace_noop((((69 as i32)) as u32), ((b"refill thread waiting for resume (%s) pid %d\0".as_ptr()) as *const u8), qdf_get_current_comm(), qdf_get_current_pid());
            qdf_wait_single_event((((&raw mut (*(rx_thread)).resume_event)) as *mut qdf_evt), (0 as u32));
        }
        break '__kf_loop_1;
    }
    return (0 as i32);
}

// source line 779
unsafe extern "C" fn dp_rx_refill_thread_loop(mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rx_thread: *mut dp_rx_refill_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_refill_thread);
    let mut shutdown: bool = false;
    let mut status: i32 = 0 as i32;
    let mut status_intr: u32 = 0 as u32;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rx_thread = ((arg) as *mut dp_rx_refill_thread);
                shutdown = ((0 as i32)) != 0;
                if (!(!(arg).is_null())) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bad Args passed\0".as_ptr()) as *const u8), ((b"dp_rx_refill_thread_loop\0".as_ptr()) as *const u8));
                    return (0 as i32);
                }
                qdf_set_user_nice(qdf_get_current_task(), ((((1 as i32)).wrapping_neg()) as i64));
                qdf_set_wake_up_idle(((1 as i32)) != 0);
                qdf_event_set((((&raw mut (*(rx_thread)).start_event)) as *mut qdf_evt));
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: starting rx_refill_thread (%s) pid %d\0".as_ptr()) as *const u8), ((b"dp_rx_refill_thread_loop\0".as_ptr()) as *const u8), qdf_get_current_comm(), qdf_get_current_pid());
                '__kf_loop_1: while (!(shutdown)) {
                    status = { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0) || ((qdf_atomic_test_bit((2 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0)))) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (*(rx_thread)).wait_q)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0) || ((qdf_atomic_test_bit((2 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0)) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0) || ((qdf_atomic_test_bit((2 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64))) != 0)) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(rx_thread)).wait_q)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                    status_intr = qdf_status_from_os_return(status);
                    if ((status_intr) == ((((48 as i32)) as u32))) {
                        {
                        }
                        break '__kf_loop_1;
                    }
                    qdf_atomic_clear_bit((1 as i32), (((((&raw mut (*(rx_thread)).event_flag)) as *mut u64)) as *mut u64));
                    dp_rx_refill_thread_sub_loop(rx_thread, (((&raw mut (shutdown))) as *mut bool));
                }
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: exiting (%s) pid %d\0".as_ptr()) as *const u8), ((b"dp_rx_refill_thread_loop\0".as_ptr()) as *const u8), qdf_get_current_comm(), qdf_get_current_pid());
                qdf_event_set((((&raw mut (*(rx_thread)).shutdown_event)) as *mut qdf_evt));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 832
unsafe extern "C" fn dp_rx_tm_thread_napi_poll(mut napi: *mut napi_struct, mut budget: i32) -> i32 {
    {
    }
    return (0 as i32);
}

// source line 848
#[inline(always)]
unsafe extern "C" fn dp_rx_thread_get_dummy_netdev_ptr(mut rx_thread: *mut dp_rx_thread) -> *mut net_device {
    return (*(rx_thread)).netdev;
}

// source line 854
#[inline(always)]
unsafe extern "C" fn dp_rx_thread_set_dummy_netdev_ptr(mut rx_thread: *mut dp_rx_thread, mut nd: *mut net_device) {
    (*(rx_thread)).netdev = nd;
}

// source line 879
unsafe extern "C" fn dp_rx_tm_thread_napi_init(mut rx_thread: *mut dp_rx_thread) {
    let mut dummy_nd: *mut net_device = dp_rx_thread_get_dummy_netdev_ptr(rx_thread);
    qdf_net_if_create_dummy_if((((((&raw mut (dummy_nd))) as *mut *mut net_device)) as *mut *mut qdf_net_if));
    dp_rx_thread_set_dummy_netdev_ptr(rx_thread, dummy_nd);
    qdf_netif_napi_add(dummy_nd, (((&raw mut (*(rx_thread)).napi)) as *mut napi_struct), Some(dp_rx_tm_thread_napi_poll), (64 as i32));
    qdf_napi_enable((((&raw mut (*(rx_thread)).napi)) as *mut napi_struct));
}

// source line 898
unsafe extern "C" fn dp_rx_tm_thread_napi_deinit(mut rx_thread: *mut dp_rx_thread) {
    let mut dummy_nd: *mut net_device = dp_rx_thread_get_dummy_netdev_ptr(rx_thread);
    qdf_napi_disable((((&raw mut (*(rx_thread)).napi)) as *mut napi_struct));
    qdf_netif_napi_del((((&raw mut (*(rx_thread)).napi)) as *mut napi_struct));
    qdf_net_if_destroy_dummy_if(((dummy_nd) as *mut qdf_net_if));
    dp_rx_thread_set_dummy_netdev_ptr(rx_thread, (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device));
}

// source line 917
unsafe extern "C" fn dp_rx_tm_thread_init(mut rx_thread: *mut dp_rx_thread, mut id: u8) -> u32 {
    let mut thread_name: [u8; 15] = core::mem::zeroed::<[u8; 15]>();
    let mut qdf_status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    qdf_mem_zero((((((&raw mut (thread_name))) as *mut u8)) as *mut core::ffi::c_void), (((15u64)) as u32));
    if (!(!(rx_thread).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_thread is null!\0".as_ptr()) as *const u8), ((b"dp_rx_tm_thread_init\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(rx_thread)).id = id;
    (*(rx_thread)).event_flag = (0 as u64);
    qdf_nbuf_queue_head_init((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head));
    qdf_event_create((((&raw mut (*(rx_thread)).start_event)) as *mut qdf_evt));
    qdf_event_create((((&raw mut (*(rx_thread)).suspend_event)) as *mut qdf_evt));
    qdf_event_create((((&raw mut (*(rx_thread)).resume_event)) as *mut qdf_evt));
    qdf_event_create((((&raw mut (*(rx_thread)).shutdown_event)) as *mut qdf_evt));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            qdf_event_create((((((((&raw mut (*(rx_thread)).vdev_del_event)) as *mut qdf_evt)).wrapping_offset((i) as isize))) as *mut qdf_evt));
        }
    }
    qdf_atomic_init((((&raw mut (*(rx_thread)).gro_flush_ind)) as *mut atomic_t));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(rx_thread)).wait_q)) as *mut wait_queue_head), ((b"&rx_thread->wait_q\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    scnprintf((((&raw mut (thread_name))) as *mut u8), (15u64), ((b"dp_rx_thread_%u\0".as_ptr()) as *const u8), ((id) as i32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %s %u\0".as_ptr()) as *const u8), ((b"dp_rx_tm_thread_init\0".as_ptr()) as *const u8), (((&raw mut (thread_name))) as *mut u8), ((id) as i32));
    if (cdp_cfg_get(dp_rx_tm_get_soc_handle((*(rx_thread)).rtm_handle_cmn), (((7 as i32)) as u32))) != 0 {
        dp_rx_tm_thread_napi_init(rx_thread);
    }
    (*(rx_thread)).task = qdf_create_thread(Some(dp_rx_thread_loop), ((rx_thread) as *mut core::ffi::c_void), (((&raw mut (thread_name))) as *mut u8));
    if (!(!((*(rx_thread)).task).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create dp_rx_thread %d\0".as_ptr()) as *const u8), ((b"dp_rx_tm_thread_init\0".as_ptr()) as *const u8), ((id) as i32));
        return (((16 as i32)) as u32);
    }
    qdf_wake_up_process((*(rx_thread)).task);
    qdf_status = qdf_wait_single_event((((&raw mut (*(rx_thread)).start_event)) as *mut qdf_evt), (0 as u32));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed waiting for thread creation id %d\0".as_ptr()) as *const u8), ((b"dp_rx_tm_thread_init\0".as_ptr()) as *const u8), ((id) as i32));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 974
unsafe extern "C" fn dp_rx_tm_thread_deinit(mut rx_thread: *mut dp_rx_thread) -> u32 {
    let mut i: i32 = 0 as i32;
    qdf_event_destroy((((&raw mut (*(rx_thread)).start_event)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(rx_thread)).suspend_event)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(rx_thread)).resume_event)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(rx_thread)).shutdown_event)) as *mut qdf_evt));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            qdf_event_destroy((((((((&raw mut (*(rx_thread)).vdev_del_event)) as *mut qdf_evt)).wrapping_offset((i) as isize))) as *mut qdf_evt));
        }
    }
    if (cdp_cfg_get(dp_rx_tm_get_soc_handle((*(rx_thread)).rtm_handle_cmn), (((7 as i32)) as u32))) != 0 {
        dp_rx_tm_thread_napi_deinit(rx_thread);
    }
    return (0 as u32);
}

// source line 993
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_refill_thread_init(mut refill_thread: *mut dp_rx_refill_thread) -> u32 {
    let mut refill_thread_name: [u8; 20] = { let mut __init: [u8; 20] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut qdf_status: u32 = (0 as u32);
    scnprintf((((&raw mut (refill_thread_name))) as *mut u8), (20u64), ((b"dp_refill_thread\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Initializing %s\0".as_ptr()) as *const u8), ((b"dp_rx_refill_thread_init\0".as_ptr()) as *const u8), (((&raw mut (refill_thread_name))) as *mut u8));
    (*(refill_thread)).state = (0 as u32);
    (*(refill_thread)).event_flag = (0 as u64);
    qdf_event_create((((&raw mut (*(refill_thread)).start_event)) as *mut qdf_evt));
    qdf_event_create((((&raw mut (*(refill_thread)).suspend_event)) as *mut qdf_evt));
    qdf_event_create((((&raw mut (*(refill_thread)).resume_event)) as *mut qdf_evt));
    qdf_event_create((((&raw mut (*(refill_thread)).shutdown_event)) as *mut qdf_evt));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(refill_thread)).wait_q)) as *mut wait_queue_head), ((b"&refill_thread->wait_q\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(refill_thread)).task = qdf_create_thread(Some(dp_rx_refill_thread_loop), ((refill_thread) as *mut core::ffi::c_void), (((&raw mut (refill_thread_name))) as *mut u8));
    if (!(!((*(refill_thread)).task).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create dp_rx_refill_thread\0".as_ptr()) as *const u8), ((b"dp_rx_refill_thread_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_wake_up_process((*(refill_thread)).task);
    qdf_status = qdf_wait_single_event((((&raw mut (*(refill_thread)).start_event)) as *mut qdf_evt), (0 as u32));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed waiting for refill thread creation status: %d\0".as_ptr()) as *const u8), ((b"dp_rx_refill_thread_init\0".as_ptr()) as *const u8), qdf_status);
        return (((16 as i32)) as u32);
    }
    dp_rx_refill_thread_set_affinity(refill_thread);
    (*(refill_thread)).state = (((1 as i32)) as u32);
    return (0 as u32);
}

// source line 1031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_refill_thread_deinit(mut refill_thread: *mut dp_rx_refill_thread) -> u32 {
    __qdf_set_bit((((4 as i32)) as u32), (((&raw mut (*(refill_thread)).event_flag)) as *mut u64));
    __qdf_set_bit((((1 as i32)) as u32), (((&raw mut (*(refill_thread)).event_flag)) as *mut u64));
    __wake_up((((&raw mut (*(refill_thread)).wait_q)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    qdf_wait_single_event((((&raw mut (*(refill_thread)).shutdown_event)) as *mut qdf_evt), (0 as u32));
    qdf_event_destroy((((&raw mut (*(refill_thread)).start_event)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(refill_thread)).suspend_event)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(refill_thread)).resume_event)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(refill_thread)).shutdown_event)) as *mut qdf_evt));
    (*(refill_thread)).state = (0 as u32);
    return (0 as u32);
}

// source line 1049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tm_init(mut rx_tm_hdl: *mut dp_rx_tm_handle, mut num_dp_rx_threads: u8) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    '__lbl_ret: {
        qdf_status = (0 as u32);
        if ((((num_dp_rx_threads) as i32)) > ((8 as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to initialize %u number of threads. MAX %u\0".as_ptr()) as *const u8), ((b"dp_rx_tm_init\0".as_ptr()) as *const u8), ((num_dp_rx_threads) as i32), (8 as i32));
            return (((4 as i32)) as u32);
        }
        (*(rx_tm_hdl)).num_dp_rx_threads = num_dp_rx_threads;
        (*(rx_tm_hdl)).state = (0 as u32);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: initializing %u threads\0".as_ptr()) as *const u8), ((b"dp_rx_tm_init\0".as_ptr()) as *const u8), ((num_dp_rx_threads) as i32));
        (*(rx_tm_hdl)).rx_thread = ((__qdf_mem_malloc(((((num_dp_rx_threads) as u64)).wrapping_mul((8u64))), ((b"dp_rx_tm_init\0".as_ptr()) as *const u8), (((1068 as i32)) as u32))) as *mut *mut dp_rx_thread);
        if core::hint::unlikely((!(!((*(rx_tm_hdl)).rx_thread).is_null()))) {
            qdf_status = (((2 as i32)) as u32);
            break '__lbl_ret;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(rx_tm_hdl)).num_dp_rx_threads) as i32)))) { break '__kf_loop_1; }
                (*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((1168u64), ((b"dp_rx_tm_init\0".as_ptr()) as *const u8), (((1078 as i32)) as u32))) as *mut dp_rx_thread);
                if core::hint::unlikely((!(!((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize))).is_null()))) {
                    {
                        {
                        }
                    }
                    qdf_status = (((2 as i32)) as u32);
                    break '__lbl_ret;
                }
                (*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)))).rtm_handle_cmn = ((rx_tm_hdl) as *mut dp_rx_tm_handle_cmn);
                qdf_status = dp_rx_tm_thread_init((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)), ((i) as u8));
                if (!((((0 as u32)) == (qdf_status)))) {
                    break '__kf_loop_1;
                }
            }
        }
    } // label: ret
    if (!((((0 as u32)) == (qdf_status)))) {
        dp_rx_tm_deinit(rx_tm_hdl);
    } else {
        (*(rx_tm_hdl)).state = (((1 as i32)) as u32);
    }
    return qdf_status;
    0 as u32
}

// source line 1107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tm_suspend(mut rx_tm_hdl: *mut dp_rx_tm_handle) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    let mut rx_thread: *mut dp_rx_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_thread);
    '__lbl_suspend_fail: {
        if (((*(rx_tm_hdl)).state) == ((((3 as i32)) as u32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: already in suspend state! Ignoring.\0".as_ptr()) as *const u8), ((b"dp_rx_tm_suspend\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        (*(rx_tm_hdl)).state = (((2 as i32)) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(rx_tm_hdl)).num_dp_rx_threads) as i32)))) { break '__kf_loop_1; }
                if (!(!((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                qdf_event_reset((((&raw mut (*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)))).resume_event)) as *mut qdf_evt));
                qdf_event_reset((((&raw mut (*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)))).suspend_event)) as *mut qdf_evt));
                __qdf_set_bit((((2 as i32)) as u32), (((&raw mut (*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)))).event_flag)) as *mut u64));
                __wake_up((((&raw mut (*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)))).wait_q)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(rx_tm_hdl)).num_dp_rx_threads) as i32)))) { break '__kf_loop_2; }
                rx_thread = (*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize));
                if (!(!(rx_thread).is_null())) {
                    continue '__kf_loop_2;
                }
                __qdf_trace_noop((((69 as i32)) as u32), ((b"thread %d\0".as_ptr()) as *const u8), i);
                qdf_status = qdf_wait_single_event((((&raw mut (*(rx_thread)).suspend_event)) as *mut qdf_evt), (((2000 as i32)) as u32));
                if (((0 as u32)) == (qdf_status)) {
                    __qdf_trace_noop((((69 as i32)) as u32), ((b"thread:%d suspended\0".as_ptr()) as *const u8), (((*(rx_thread)).id) as i32));
                } else {
                    break '__lbl_suspend_fail;
                }
            }
        }
        (*(rx_tm_hdl)).state = (((3 as i32)) as u32);
        return (0 as u32);
    } // label: suspend_fail
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: thread:%d %s(%d) while waiting for suspend\0".as_ptr()) as *const u8), ((b"dp_rx_tm_suspend\0".as_ptr()) as *const u8), (((*(rx_thread)).id) as i32), (if ((qdf_status) == ((((15 as i32)) as u32))) { ((b"timeout out\0".as_ptr()) as *mut u8) } else { ((b"failed\0".as_ptr()) as *mut u8) }), qdf_status);
    dp_rx_tm_resume(rx_tm_hdl);
    return qdf_status;
    0 as u32
}

// source line 1164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_refill_thread_suspend(mut refill_thread: *mut dp_rx_refill_thread) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    '__lbl_suspend_fail: {
        if (((*(refill_thread)).state) == ((((3 as i32)) as u32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: already in suspend state! Ignoring.\0".as_ptr()) as *const u8), ((b"dp_rx_refill_thread_suspend\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        (*(refill_thread)).state = (((2 as i32)) as u32);
        qdf_event_reset((((&raw mut (*(refill_thread)).resume_event)) as *mut qdf_evt));
        qdf_event_reset((((&raw mut (*(refill_thread)).suspend_event)) as *mut qdf_evt));
        __qdf_set_bit((((2 as i32)) as u32), (((&raw mut (*(refill_thread)).event_flag)) as *mut u64));
        __wake_up((((&raw mut (*(refill_thread)).wait_q)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        qdf_status = qdf_wait_single_event((((&raw mut (*(refill_thread)).suspend_event)) as *mut qdf_evt), (((2000 as i32)) as u32));
        if (((0 as u32)) == (qdf_status)) {
            __qdf_trace_noop((((69 as i32)) as u32), ((b"Refill thread  suspended\0".as_ptr()) as *const u8));
        } else {
            break '__lbl_suspend_fail;
        }
        (*(refill_thread)).state = (((3 as i32)) as u32);
        return (0 as u32);
    } // label: suspend_fail
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Refill thread %s(%d) while waiting for suspend\0".as_ptr()) as *const u8), ((b"dp_rx_refill_thread_suspend\0".as_ptr()) as *const u8), (if ((qdf_status) == ((((15 as i32)) as u32))) { ((b"timeout out\0".as_ptr()) as *mut u8) } else { ((b"failed\0".as_ptr()) as *mut u8) }), qdf_status);
    dp_rx_refill_thread_resume(refill_thread);
    return qdf_status;
    0 as u32
}

// source line 1210
#[inline(always)]
unsafe extern "C" fn dp_rx_tm_flush_nbuf_list(mut rx_tm_hdl: *mut dp_rx_tm_handle, mut vdev_id: u8) {
    let mut nbuf_list: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut tmp_nbuf_list: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut num_list_elements: u32 = 0 as u32;
    let mut lock_time: u64 = 0 as u64;
    let mut unlock_time: u64 = 0 as u64;
    let mut flush_time: u64 = 0 as u64;
    let mut nbuf_list_head: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nbuf_list_next: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut rx_thread: *mut dp_rx_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_thread);
    let mut i: i32 = 0 as i32;
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut netdev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut status: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                num_list_elements = (0 as u32);
                nbuf_list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                dp_ctx = dp_get_context();
                i = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((i) < ((((*(rx_tm_hdl)).num_dp_rx_threads) as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                rx_thread = (*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize));
                if (!(!(rx_thread).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                qdf_nbuf_queue_head_lock((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head));
                lock_time = qdf_get_log_timestamp();
                {
                    { { let __v: *mut sk_buff = (*((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head))).next; nbuf_list = __v; __v }; { let __v: *mut sk_buff = (*(nbuf_list)).next; tmp_nbuf_list = __v; __v } };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sk_buff = tmp_nbuf_list; nbuf_list = __v; __v }; { let __v: *mut sk_buff = (*(nbuf_list)).next; tmp_nbuf_list = __v; __v } }; }
                        if !(((nbuf_list) != ((((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head)) as *mut sk_buff)))) { break '__kf_loop_1; }
                        if ((((__anon_rec_32cab81bb447::__bf_get_vdev_id((((&raw mut ((*((((((&raw mut (*(nbuf_list)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32)) == (((vdev_id) as i32))) {
                            qdf_nbuf_unlink_no_lock(nbuf_list, (((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head));
                            {
                                qdf_nbuf_set_next(nbuf_list, nbuf_list_head);
                                nbuf_list_head = nbuf_list;
                            }
                        }
                    }
                }
                qdf_nbuf_queue_head_unlock((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head));
                unlock_time = qdf_get_log_timestamp();
                '__kf_loop_2: while !(nbuf_list_head).is_null() {
                    nbuf_list_next = qdf_nbuf_queue_next(nbuf_list_head);
                    qdf_nbuf_set_next(nbuf_list_head, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff));
                    dp_rx_thread_adjust_nbuf_list(nbuf_list_head);
                    num_list_elements = __anon_rec_32cab81bb447::__bf_get_num_elements_in_list((((&raw mut ((*((((((&raw mut (*(nbuf_list_head)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447));
                    { let __lp = ((&raw mut ((*(rx_thread)).stats).rx_flushed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_list_elements); *__lp = __nv; __nv };
                    qdf_nbuf_list_free(nbuf_list_head);
                    nbuf_list_head = nbuf_list_next;
                }
                flush_time = qdf_get_log_timestamp();
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Thread: %u lock held time: %llu us flush time: %llu us\0".as_ptr()) as *const u8), ((b"dp_rx_tm_flush_nbuf_list\0".as_ptr()) as *const u8), (((*(rx_thread)).id) as i32), qdf_log_timestamp_to_usecs(((unlock_time).wrapping_sub(lock_time))), qdf_log_timestamp_to_usecs(((flush_time).wrapping_sub(unlock_time))));
                if core::hint::unlikely(((((vdev_id) as i32)) >= ((6 as i32)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                status = ((((*(dp_ctx)).dp_ops).dp_get_ndev_by_vdev_id).unwrap_unchecked())(((vdev_id) as u32), (((&raw mut (netdev))) as *mut *mut net_device));
                if ((((status) == ((0 as u32)))) && ((!(!((*((((&raw mut (*(rx_thread)).net_dev)) as *mut *mut net_device)).wrapping_offset((vdev_id) as isize))).is_null())))) {
                    qdf_net_if_hold_dev(((netdev) as *mut qdf_net_if));
                    (*((((&raw mut (*(rx_thread)).net_dev)) as *mut *mut net_device)).wrapping_offset((vdev_id) as isize)) = netdev;
                    { let __lp = ((&raw mut ((*(rx_thread)).stats).num_ndev_hold)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                qdf_event_reset((((((((&raw mut (*(rx_thread)).vdev_del_event)) as *mut qdf_evt)).wrapping_offset((vdev_id) as isize))) as *mut qdf_evt));
                __qdf_set_bit(((vdev_id) as u32), (((&raw mut (*(rx_thread)).vdev_del_event_flag)) as *mut u64));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: wake_thread
            2 => {
                __qdf_set_bit((((4 as i32)) as u32), (((&raw mut (*(rx_thread)).event_flag)) as *mut u64));
                __wake_up((((&raw mut (*(rx_thread)).wait_q)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1286
#[inline(always)]
unsafe extern "C" fn dp_rx_tm_wait_vdev_del_event(mut rx_tm_hdl: *mut dp_rx_tm_handle, mut vdev_id: u8) {
    let mut qdf_status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut rx_thread: *mut dp_rx_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_thread);
    let mut wait_timeout: i32 = (6000 as i32);
    let mut entry_time: u64 = 0 as u64;
    let mut exit_time: u64 = 0 as u64;
    let mut wait_time: u64 = 0 as u64;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(rx_tm_hdl)).num_dp_rx_threads) as i32)))) { break '__kf_loop_1; }
            rx_thread = (*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize));
            if (!(!(rx_thread).is_null())) {
                continue '__kf_loop_1;
            }
            if core::hint::unlikely(((((vdev_id) as i32)) >= ((6 as i32)))) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id received %u\0".as_ptr()) as *const u8), ((b"dp_rx_tm_wait_vdev_del_event\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                return;
            }
            entry_time = qdf_get_log_timestamp();
            qdf_status = qdf_wait_single_event((((((((&raw mut (*(rx_thread)).vdev_del_event)) as *mut qdf_evt)).wrapping_offset((vdev_id) as isize))) as *mut qdf_evt), ((wait_timeout) as u32));
            if (((0 as u32)) == (qdf_status)) {
                __qdf_trace_noop((((69 as i32)) as u32), ((b"thread:%d napi gro flush successfully\0".as_ptr()) as *const u8), (((*(rx_thread)).id) as i32));
            } else {
                if ((qdf_status) == ((((15 as i32)) as u32))) {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: thread:%d timed out waiting for napi gro flush\0".as_ptr()) as *const u8), ((b"dp_rx_tm_wait_vdev_del_event\0".as_ptr()) as *const u8), (((*(rx_thread)).id) as i32));
                } else {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: thread:%d event wait failed with status: %d\0".as_ptr()) as *const u8), ((b"dp_rx_tm_wait_vdev_del_event\0".as_ptr()) as *const u8), (((*(rx_thread)).id) as i32), qdf_status);
                }
            }
            exit_time = qdf_get_log_timestamp();
            wait_time = qdf_do_div(qdf_log_timestamp_to_usecs(((exit_time).wrapping_sub(entry_time))), (((1000 as i64)) as u32));
            if ((wait_timeout) > ((10 as i32))) {
                wait_timeout = (((if ((((wait_timeout) as u64)) > (wait_time)) { ((((wait_timeout) as u64)).wrapping_sub(wait_time)) } else { (((10 as i32)) as u64) })) as i32);
            }
        }
    }
}

// source line 1352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tm_flush_by_vdev_id(mut rx_tm_hdl: *mut dp_rx_tm_handle, mut vdev_id: u8) -> u32 {
    let mut entry_time: u64 = 0 as u64;
    let mut exit_time: u64 = 0 as u64;
    entry_time = qdf_get_log_timestamp();
    dp_rx_tm_flush_nbuf_list(rx_tm_hdl, vdev_id);
    dp_rx_tm_wait_vdev_del_event(rx_tm_hdl, vdev_id);
    exit_time = qdf_get_log_timestamp();
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Vdev: %u total flush time: %llu us\0".as_ptr()) as *const u8), ((b"dp_rx_tm_flush_by_vdev_id\0".as_ptr()) as *const u8), ((vdev_id) as i32), qdf_log_timestamp_to_usecs(((exit_time).wrapping_sub(entry_time))));
    return (0 as u32);
}

// source line 1375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tm_resume(mut rx_tm_hdl: *mut dp_rx_tm_handle) -> u32 {
    let mut i: i32 = 0 as i32;
    if (((((*(rx_tm_hdl)).state) != ((((3 as i32)) as u32)))) && ((((*(rx_tm_hdl)).state) != ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: resume callback received w/o suspend! Ignoring.\0".as_ptr()) as *const u8), ((b"dp_rx_tm_resume\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(rx_tm_hdl)).num_dp_rx_threads) as i32)))) { break '__kf_loop_1; }
            if (!(!((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((((69 as i32)) as u32), ((b"calling thread %d to resume\0".as_ptr()) as *const u8), i);
            __qdf_clear_bit((((2 as i32)) as u32), (((&raw mut (*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)))).event_flag)) as *mut u64));
            qdf_event_set((((&raw mut (*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)))).resume_event)) as *mut qdf_evt));
        }
    }
    (*(rx_tm_hdl)).state = (((1 as i32)) as u32);
    return (0 as u32);
}

// source line 1409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_refill_thread_resume(mut refill_thread: *mut dp_rx_refill_thread) -> u32 {
    __qdf_trace_noop((((69 as i32)) as u32), ((b"calling refill thread to resume\0".as_ptr()) as *const u8));
    if (((((*(refill_thread)).state) != ((((3 as i32)) as u32)))) && ((((*(refill_thread)).state) != ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: resume callback received in %d state ! Ignoring.\0".as_ptr()) as *const u8), ((b"dp_rx_refill_thread_resume\0".as_ptr()) as *const u8), (*(refill_thread)).state);
        return (((4 as i32)) as u32);
    }
    __qdf_clear_bit((((2 as i32)) as u32), (((&raw mut (*(refill_thread)).event_flag)) as *mut u64));
    qdf_event_set((((&raw mut (*(refill_thread)).resume_event)) as *mut qdf_evt));
    (*(refill_thread)).state = (((1 as i32)) as u32);
    return (0 as u32);
}

// source line 1438
unsafe extern "C" fn dp_rx_tm_shutdown(mut rx_tm_hdl: *mut dp_rx_tm_handle) -> u32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(rx_tm_hdl)).num_dp_rx_threads) as i32)))) { break '__kf_loop_1; }
            if (((!(!((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize))).is_null()))) || ((((*(rx_tm_hdl)).state) == ((0 as u32))))) {
                continue '__kf_loop_1;
            }
            __qdf_set_bit((((16 as i32)) as u32), (((&raw mut (*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)))).event_flag)) as *mut u64));
            __qdf_set_bit((((1 as i32)) as u32), (((&raw mut (*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)))).event_flag)) as *mut u64));
            __wake_up((((&raw mut (*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)))).wait_q)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(rx_tm_hdl)).num_dp_rx_threads) as i32)))) { break '__kf_loop_2; }
            if (((!(!((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize))).is_null()))) || ((((*(rx_tm_hdl)).state) == ((0 as u32))))) {
                continue '__kf_loop_2;
            }
            __qdf_trace_noop((((69 as i32)) as u32), ((b"waiting for shutdown of thread %d\0".as_ptr()) as *const u8), i);
            qdf_wait_single_event((((&raw mut (*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)))).shutdown_event)) as *mut qdf_evt), (0 as u32));
        }
    }
    (*(rx_tm_hdl)).state = (0 as u32);
    return (0 as u32);
}

// source line 1472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tm_deinit(mut rx_tm_hdl: *mut dp_rx_tm_handle) -> u32 {
    let mut i: i32 = (0 as i32);
    if (!(!((*(rx_tm_hdl)).rx_thread).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_tm_hdl->rx_thread not initialized!\0".as_ptr()) as *const u8), ((b"dp_rx_tm_deinit\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    dp_rx_tm_shutdown(rx_tm_hdl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(rx_tm_hdl)).num_dp_rx_threads) as i32)))) { break '__kf_loop_1; }
            if (!(!((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            dp_rx_tm_thread_deinit((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)));
            __qdf_mem_free((((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
        }
    }
    __qdf_mem_free((((*(rx_tm_hdl)).rx_thread) as *mut core::ffi::c_void));
    (*(rx_tm_hdl)).rx_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_rx_thread);
    return (0 as u32);
}

// source line 1510
unsafe extern "C" fn dp_rx_tm_select_thread(mut rx_tm_hdl: *mut dp_rx_tm_handle, mut reo_ring_num: u8) -> u8 {
    let mut selected_rx_thread: u8 = (({ let __a: i32 = ((reo_ring_num) as i32); let __b: i32 = (((*(rx_tm_hdl)).num_dp_rx_threads) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"ring_num %d, selected thread %u\0".as_ptr()) as *const u8), ((reo_ring_num) as i32), ((selected_rx_thread) as i32));
    return selected_rx_thread;
}

// source line 1522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tm_enqueue_pkt(mut rx_tm_hdl: *mut dp_rx_tm_handle, mut nbuf_list: *mut sk_buff) -> u32 {
    let mut selected_thread_id: u8 = dp_rx_tm_select_thread(rx_tm_hdl, ((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf_list)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as u8));
    dp_rx_tm_thread_enqueue((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((selected_thread_id) as isize)), nbuf_list);
    return (0 as u32);
}

// source line 1536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tm_gro_flush_ind(mut rx_tm_hdl: *mut dp_rx_tm_handle, mut rx_ctx_id: i32, mut flush_code: u32) -> u32 {
    let mut selected_thread_id: u8 = dp_rx_tm_select_thread(rx_tm_hdl, ((rx_ctx_id) as u8));
    dp_rx_tm_thread_gro_flush_ind((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((selected_thread_id) as isize)), flush_code);
    return (0 as u32);
}

// source line 1548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tm_get_napi_context(mut rx_tm_hdl: *mut dp_rx_tm_handle, mut rx_ctx_id: u8) -> *mut napi_struct {
    let mut selected_thread_id: u8 = dp_rx_tm_select_thread(rx_tm_hdl, rx_ctx_id);
    return (((&raw mut (*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((selected_thread_id) as isize)))).napi)) as *mut napi_struct);
}

// source line 1558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tm_set_cpu_mask(mut rx_tm_hdl: *mut dp_rx_tm_handle, mut new_mask: *mut cpumask) -> u32 {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(rx_tm_hdl)).num_dp_rx_threads) as i32)))) { break '__kf_loop_1; }
            if (!(!((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            qdf_thread_set_cpus_allowed_mask((*((*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize)))).task, new_mask);
        }
    }
    return (0 as u32);
}

// source line 1578
unsafe extern "C" fn dp_rx_refill_thread_schedule(mut soc: *mut cdp_soc_t) {
    let mut rx_thread: *mut dp_rx_refill_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_refill_thread);
    let mut dp_ext_hdl: *mut dp_txrx_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_handle);
    if (!(!(soc).is_null())) {
        return;
    }
    dp_ext_hdl = ((cdp_soc_get_dp_txrx_handle(soc)) as *mut dp_txrx_handle);
    if (!(!(dp_ext_hdl).is_null())) {
        return;
    }
    rx_thread = (((&raw mut (*(dp_ext_hdl)).refill_thread)) as *mut dp_rx_refill_thread);
    __qdf_set_bit((((1 as i32)) as u32), (((&raw mut (*(rx_thread)).event_flag)) as *mut u64));
    __wake_up((((&raw mut (*(rx_thread)).wait_q)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1606
unsafe extern "C" fn dp_get_rx_threads_num(mut soc: *mut cdp_soc_t) -> u8 {
    return ((cdp_get_num_rx_contexts(soc)) as u8);
}

// source line 1611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_txrx_init(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut config: *mut dp_txrx_config) -> u32 {
    let mut dp_ext_hdl: *mut dp_txrx_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_handle);
    let mut qdf_status: u32 = (0 as u32);
    let mut num_dp_rx_threads: u8 = 0 as u8;
    let mut pdev: *mut dp_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_pdev);
    if core::hint::unlikely((!(!(soc).is_null()))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc is NULL\0".as_ptr()) as *const u8), ((b"dp_txrx_init\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    pdev = dp_get_pdev_from_soc_pdev_id_wifi3(cdp_soc_t_to_dp_soc(soc), pdev_id);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dp_txrx_init\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    dp_ext_hdl = ((__qdf_mem_malloc((288u64), ((b"dp_txrx_init\0".as_ptr()) as *const u8), (((1631 as i32)) as u32))) as *mut dp_txrx_handle);
    if (!(!(dp_ext_hdl).is_null())) {
        {
            {
            }
        }
        return (((2 as i32)) as u32);
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: dp_txrx_handle allocated\0".as_ptr()) as *const u8), ((b"dp_txrx_init\0".as_ptr()) as *const u8));
    (*(dp_ext_hdl)).soc = soc;
    (*(dp_ext_hdl)).pdev = dp_pdev_to_cdp_pdev(pdev);
    cdp_soc_set_dp_txrx_handle(soc, ((dp_ext_hdl) as *mut core::ffi::c_void));
    qdf_mem_copy((((((&raw mut (*(dp_ext_hdl)).config)) as *mut dp_txrx_config)) as *mut core::ffi::c_void), ((config) as *const core::ffi::c_void), (((1u64)) as u32));
    ((*(dp_ext_hdl)).rx_tm_hdl).txrx_handle_cmn = dp_txrx_get_cmn_hdl_frm_ext_hdl(dp_ext_hdl);
    ((*(dp_ext_hdl)).refill_thread).soc = ((soc) as *mut core::ffi::c_void);
    qdf_status = dp_rx_refill_thread_init((((&raw mut (*(dp_ext_hdl)).refill_thread)) as *mut dp_rx_refill_thread));
    if ((qdf_status) != ((0 as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize RX refill thread status:%d\0".as_ptr()) as *const u8), ((b"dp_txrx_init\0".as_ptr()) as *const u8), qdf_status);
        __qdf_mem_free(((dp_ext_hdl) as *mut core::ffi::c_void));
        return qdf_status;
    }
    ((*(dp_ext_hdl)).refill_thread).enabled = ((1 as i32)) != 0;
    cdp_register_rx_refill_thread_sched_handler(soc, Some(dp_rx_refill_thread_schedule));
    num_dp_rx_threads = dp_get_rx_threads_num(soc);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %d RX threads in use\0".as_ptr()) as *const u8), ((b"dp_txrx_init\0".as_ptr()) as *const u8), ((num_dp_rx_threads) as i32));
    if ((*(dp_ext_hdl)).config).enable_rx_threads {
        qdf_status = dp_rx_tm_init((((&raw mut (*(dp_ext_hdl)).rx_tm_hdl)) as *mut dp_rx_tm_handle), num_dp_rx_threads);
    }
    if (((0 as u32)) != (qdf_status)) {
        dp_txrx_deinit(soc);
    }
    return qdf_status;
}

// source line 1672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_txrx_deinit(mut soc: *mut cdp_soc_t) -> u32 {
    let mut dp_ext_hdl: *mut dp_txrx_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_handle);
    if (!(!(soc).is_null())) {
        return (((4 as i32)) as u32);
    }
    dp_ext_hdl = ((cdp_soc_get_dp_txrx_handle(soc)) as *mut dp_txrx_handle);
    if (!(!(dp_ext_hdl).is_null())) {
        return (((5 as i32)) as u32);
    }
    if ((*(dp_ext_hdl)).refill_thread).enabled {
        wlan_dp_resource_mgr_notify_refill_thread_deinit();
        dp_rx_refill_thread_deinit((((&raw mut (*(dp_ext_hdl)).refill_thread)) as *mut dp_rx_refill_thread));
        ((*(dp_ext_hdl)).refill_thread).soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        ((*(dp_ext_hdl)).refill_thread).enabled = ((0 as i32)) != 0;
    }
    if ((*(dp_ext_hdl)).config).enable_rx_threads {
        dp_rx_tm_deinit((((&raw mut (*(dp_ext_hdl)).rx_tm_hdl)) as *mut dp_rx_tm_handle));
    }
    __qdf_mem_free(((dp_ext_hdl) as *mut core::ffi::c_void));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: dp_txrx_handle_t de-allocated\0".as_ptr()) as *const u8), ((b"dp_txrx_deinit\0".as_ptr()) as *const u8));
    cdp_soc_set_dp_txrx_handle(soc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rx_tm_get_pending(mut soc: *mut cdp_soc_t) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut num_pending: i32 = (0 as i32);
    let mut rx_thread: *mut dp_rx_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_thread);
    let mut dp_ext_hdl: *mut dp_txrx_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_txrx_handle);
    let mut rx_tm_hdl: *mut dp_rx_tm_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rx_tm_handle);
    if (!(!(soc).is_null())) {
        return (0 as i32);
    }
    dp_ext_hdl = ((cdp_soc_get_dp_txrx_handle(soc)) as *mut dp_txrx_handle);
    if (!(!(dp_ext_hdl).is_null())) {
        return (0 as i32);
    }
    rx_tm_hdl = (((&raw mut (*(dp_ext_hdl)).rx_tm_hdl)) as *mut dp_rx_tm_handle);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(rx_tm_hdl)).num_dp_rx_threads) as i32)))) { break '__kf_loop_1; }
            rx_thread = (*((*(rx_tm_hdl)).rx_thread).wrapping_offset((i) as isize));
            if (!(!(rx_thread).is_null())) {
                continue '__kf_loop_1;
            }
            { let __old = num_pending; let __nv = __old.wrapping_add(((qdf_nbuf_queue_head_qlen((((&raw mut (*(rx_thread)).nbuf_queue)) as *mut sk_buff_head))) as i32)); num_pending = __nv; __nv };
        }
    }
    if (num_pending) != 0 {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"pending frames in thread queue %d\0".as_ptr()) as *const u8), num_pending);
    }
    return num_pending;
}

