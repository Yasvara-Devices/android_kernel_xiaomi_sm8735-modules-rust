// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_tx_rx
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_tx_rx.c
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
    #[unsafe(no_mangle)]
    pub static hdd_qdisc_ac_to_tl_ac: [u8; 17] = unsafe { { let mut __init: [u8; 17] = core::mem::zeroed();
__init[0] = (((3 as i32)) as u8);
__init[1] = (((3 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((2 as i32)) as u8);
__init[5] = (((2 as i32)) as u8);
__init[6] = (((2 as i32)) as u8);
__init[7] = (((2 as i32)) as u8);
__init[8] = (((1 as i32)) as u8);
__init[9] = (((1 as i32)) as u8);
__init[10] = (((1 as i32)) as u8);
__init[11] = (((1 as i32)) as u8);
__init[12] = (0 as u8);
__init[13] = (0 as u8);
__init[14] = (0 as u8);
__init[15] = (0 as u8);
__init[16] = (((3 as i32)) as u8);
__init } };
}
pub use __globals::hdd_qdisc_ac_to_tl_ac;

// source line 425
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_legacy_gro_get_napi(mut nbuf: *mut sk_buff, mut enable_rxthread: bool) -> *mut napi_struct {
    let mut qca_napii: *mut qca_napi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_info);
    let mut napid: *mut qca_napi_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qca_napi_data);
    let mut napi_to_use: *mut napi_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut napi_struct);
    napid = hdd_napi_get_all();
    if core::hint::unlikely((!(!(napid).is_null()))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut napi_struct);
    }
    qca_napii = hif_get_napi(((__anon_rec_32cab81bb447::__bf_get_rx_ctx_id((((&raw mut ((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).rx)) as *const __anon_rec_32cab81bb447))) as i32), napid);
    if core::hint::unlikely((!(!(qca_napii).is_null()))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut napi_struct);
    }
    if enable_rxthread {
        napi_to_use = (((&raw mut (*(qca_napii)).rx_thread_napi)) as *mut napi_struct);
    } else {
        napi_to_use = (((&raw mut (*(qca_napii)).napi)) as *mut napi_struct);
    }
    return napi_to_use;
}

// source line 458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_udp_qos_upgrade_config(mut adapter: *mut hdd_adapter, mut priority: u8) -> i32 {
    if (((*(adapter)).device_mode) != ((0 as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Data priority upgrade only allowed in STA mode:%d\0".as_ptr()) as *const u8), ((b"hdd_set_udp_qos_upgrade_config\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((priority) as i32)) >= ((4 as i32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid data priority: %d\0".as_ptr()) as *const u8), ((b"hdd_set_udp_qos_upgrade_config\0".as_ptr()) as *const u8), ((priority) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    (*(adapter)).upgrade_udp_qos_threshold = priority;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"UDP packets qos upgrade to: %d\0".as_ptr()) as *const u8), ((priority) as i32));
    return (0 as i32);
}

// source line 481
#[inline(always)]
unsafe extern "C" fn hdd_drop_tx_packet_on_ftm(mut skb: *mut sk_buff) -> bool {
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        kfree_skb(skb);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 510
unsafe extern "C" fn __hdd_hard_start_xmit(mut skb: *mut sk_buff, mut dev: *mut net_device) {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut stats: *mut hdd_tx_rx_stats = (((&raw mut ((*((*(adapter)).deflink)).hdd_stats).tx_rx_stats)) as *mut hdd_tx_rx_stats);
    let mut sta_ctx: *mut hdd_station_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
    let mut cpu: i32 = qdf_get_smp_processor_id();
    let mut granted: bool = false;
    let mut ac: u32 = 0 as u32;
    let mut up: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if hdd_drop_tx_packet_on_ftm(skb) {
        return;
    }
    osif_dp_mark_pkt_type(skb);
    hdd_tx_latency_record_ingress_ts(adapter, skb);
    ac = (((*((((&raw const (hdd_qdisc_ac_to_tl_ac))) as *const u8)).wrapping_offset(((*(skb)).queue_mapping) as isize))) as u32);
    up = (*(skb)).priority;
    { let __lp = ((((((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((cpu) as isize))).tx_classified_ac)) as *mut u32)).wrapping_offset((ac) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    if (((255 as i32)) == ((((*(adapter)).psb_changed) as i32))) {
        hdd_wmm_acquire_access_required(adapter, ac);
    }
    if ((((((((((*(adapter)).psb_changed) as i32)) & ((((1 as i32)) << ((ac) as u32))))) != 0) && (core::hint::likely(((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).is_access_allowed)))) || ((((!((((*(sta_ctx)).conn_info).is_authenticated) != 0))) && ((((((1 as i32)) == (((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32)))) || ((((3 as i32)) == (((__anon_rec_a55ed686e158::__bf_get_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158))) as i32))))))))) {
        granted = ((1 as i32)) != 0;
    } else {
        status = hdd_wmm_acquire_access(adapter, ac, (((&raw mut (granted))) as *mut bool));
        { let __lp = ((&raw mut (*(adapter)).psb_changed)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((ac) as u32))) as u8))); *__lp = __nv; __nv };
    }
    if (!(granted)) {
        let mut is_default_ac: bool = ((0 as i32)) != 0;
        '__kf_loop_1: while core::hint::unlikely((!(((*((((&raw mut ((*(adapter)).hdd_wmm_status).ac_status)) as *mut hdd_wmm_ac_status)).wrapping_offset((ac) as isize))).is_access_allowed))) {
            match ((ac) as i128) {
                3 => '__kf_sw_2: {
                    ac = (((2 as i32)) as u32);
                    up = (((5 as i32)) as u32);
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    ac = (((1 as i32)) as u32);
                    up = (0 as u32);
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    ac = (0 as u32);
                    up = (((1 as i32)) as u32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    ac = (0 as u32);
                    up = (((1 as i32)) as u32);
                    is_default_ac = ((1 as i32)) != 0;
                    break '__kf_sw_2;
                },
            }
            if is_default_ac {
                break '__kf_loop_1;
            }
        }
        (*(skb)).priority = up;
        (*(skb)).queue_mapping = (((*((((&raw const (hdd_linux_up_to_ac_map))) as *const u8)).wrapping_offset((up) as isize))) as u16);
    }
    status = ucfg_dp_start_xmit(skb, (*((*(adapter)).deflink)).vdev);
    if (((0 as u32)) == (status)) {
        netif_trans_update(dev);
        wlan_hdd_sar_unsolicited_timer_start((*(adapter)).hdd_ctx);
    } else {
        { let __lp = ((((((&raw mut ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((cpu) as isize))).tx_dropped_ac)) as *mut u32)).wrapping_offset((ac) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    }
}

// source line 634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_hard_start_xmit(mut skb: *mut sk_buff, mut net_dev: *mut net_device) -> i32 {
    __hdd_hard_start_xmit(skb, net_dev);
    return (0 as i32);
}

// source line 682
unsafe extern "C" fn __hdd_tx_timeout(mut dev: *mut net_device) {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut txq: *mut netdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netdev_queue);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: i32 = (0 as i32);
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (*(hdd_ctx)).hdd_wlan_suspended {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Device is suspended, ignore WD timeout\0".as_ptr()) as *const u8));
        return;
    }
    qdf_trace_msg((((59 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Transmission timeout occurred jiffies %lu\0".as_ptr()) as *const u8), ((b"__hdd_tx_timeout\0".as_ptr()) as *const u8), core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(dev)).num_tx_queues))) { break '__kf_loop_1; }
            txq = netdev_get_tx_queue(((dev) as *const net_device), ((i) as u32));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Queue: %d status: %d txq->trans_start: %lu\0".as_ptr()) as *const u8), i, ((netif_tx_queue_stopped(((txq) as *const netdev_queue))) as i32), (*(txq)).trans_start);
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"carrier state: %d\0".as_ptr()) as *const u8), ((netif_carrier_ok(((dev) as *const net_device))) as i32));
    wlan_hdd_display_adapter_netif_queue_history(adapter);
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((97 as i32)) as u32), ((b"__hdd_tx_timeout\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        ucfg_dp_tx_timeout(vdev);
        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"__hdd_tx_timeout\0".as_ptr()) as *const u8));
    }
}

// source line 727
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_tx_timeout(mut net_dev: *mut net_device, mut txqueue: u32) {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    if (__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_tx_timeout\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    __hdd_tx_timeout(net_dev);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_tx_timeout\0".as_ptr()) as *const u8));
}

// source line 743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_disable_rx_ol_in_concurrency(mut disable: bool) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_disable_rx_ol_in_concurrency\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    ucfg_dp_rx_handle_concurrency((*(hdd_ctx)).psoc, disable);
}

// source line 759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_tsf_timestamp_rx(mut ctx: *mut opaque_hdd_callback_handle, mut netbuf: *mut sk_buff) {
    let mut hdd_ctx: *mut hdd_context = hdd_cb_handle_to_context(ctx);
    if (!(hdd_tsf_is_rx_set(hdd_ctx))) {
        return;
    }
    hdd_rx_timestamp(netbuf, ((ktime_to_us((*(netbuf)).tstamp)) as u64));
}

// source line 769
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_tsf_time_cb(mut netdev: *mut net_device, mut input_time: u64, mut tsf_time: *mut u64) {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((netdev) as *const net_device))) as *mut hdd_adapter);
    if (!(!(adapter).is_null())) {
        return;
    }
    hdd_get_tsf_time(((adapter) as *mut core::ffi::c_void), input_time, tsf_time);
}

// source line 791
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_reason_type_to_string(mut reason: u32) -> *const u8 {
    match ((reason) as i128) {
        1 => '__kf_sw_1: {
            return ((b"WLAN_CONTROL_PATH\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"WLAN_DATA_FLOW_CONTROL\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"WLAN_FW_PAUSE\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"WLAN_TX_ABORT\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"WLAN_VDEV_STOP\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"WLAN_PEER_UNAUTHORISED\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"WLAN_THERMAL_MITIGATION\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"WLAN_DATA_FLOW_CONTROL_PRIORITY\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"WLAN_DATA_FLOW_CTRL_BE_BK\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"WLAN_DATA_FLOW_CTRL_VI\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"WLAN_DATA_FLOW_CTRL_VO\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"WLAN_DATA_FLOW_CTRL_PRI\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_action_type_to_string(mut action: u32) -> *const u8 {
    match ((action) as i128) {
        1 => '__kf_sw_1: {
            return ((b"WLAN_STOP_ALL_NETIF_QUEUE\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"WLAN_START_ALL_NETIF_QUEUE\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"WLAN_WAKE_ALL_NETIF_QUEUE\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"WLAN_STOP_ALL_NETIF_QUEUE_N_CARRIER\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"WLAN_START_ALL_NETIF_QUEUE_N_CARRIER\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"WLAN_NETIF_TX_DISABLE\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"WLAN_NETIF_TX_DISABLE_N_CARRIER\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"WLAN_NETIF_CARRIER_ON\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"WLAN_NETIF_CARRIER_OFF\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"WLAN_NETIF_PRIORITY_QUEUE_ON\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"WLAN_NETIF_PRIORITY_QUEUE_OFF\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"WLAN_NETIF_VO_QUEUE_ON\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"WLAN_NETIF_VO_QUEUE_OFF\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"WLAN_NETIF_VI_QUEUE_ON\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"WLAN_NETIF_VI_QUEUE_OFF\0".as_ptr()) as *const u8);
        },
        17 => '__kf_sw_1: {
            return ((b"WLAN_NETIF_BE_BK_QUEUE_ON\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"WLAN_NETIF_BE_BK_QUEUE_OFF\0".as_ptr()) as *const u8);
        },
        18 => '__kf_sw_1: {
            return ((b"WLAN_WAKE_NON_PRIORITY_QUEUE\0".as_ptr()) as *const u8);
        },
        19 => '__kf_sw_1: {
            return ((b"WLAN_STOP_NON_PRIORITY_QUEUE\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 854
unsafe extern "C" fn wlan_hdd_update_queue_oper_stats(mut adapter: *mut hdd_adapter, mut action: u32, mut reason: u32) {
    match ((action) as i128) {
        1 | 4 | 16 | 15 | 13 | 11 | 19 => '__kf_sw_1: {
            { let __lp = ((&raw mut ((*((((&raw mut (*(adapter)).queue_oper_stats)) as *mut hdd_netif_queue_stats)).wrapping_offset((reason) as isize))).pause_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        2 | 3 | 5 | 17 | 14 | 12 | 10 | 18 => '__kf_sw_1: {
            { let __lp = ((&raw mut ((*((((&raw mut (*(adapter)).queue_oper_stats)) as *mut hdd_netif_queue_stats)).wrapping_offset((reason) as isize))).unpause_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 892
#[inline(always)]
unsafe extern "C" fn hdd_netdev_queue_is_locked(mut txq: *mut netdev_queue) -> bool {
    return ((0 as i32)) != 0;
}

// source line 904
unsafe extern "C" fn hdd_txq_trans_update(mut dev: *mut net_device, mut txq: *mut netdev_queue) {
    txq_trans_update(((dev) as *const net_device), txq);
}

// source line 919
unsafe extern "C" fn wlan_hdd_update_txq_timestamp(mut dev: *mut net_device) {
    let mut txq: *mut netdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netdev_queue);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(dev)).num_tx_queues))) { break '__kf_loop_1; }
            txq = netdev_get_tx_queue(((dev) as *const net_device), ((i) as u32));
            if (!(hdd_netdev_queue_is_locked(txq))) {
                if __netif_tx_trylock(txq) {
                    hdd_txq_trans_update(dev, txq);
                    __netif_tx_unlock(txq);
                }
            }
        }
    }
}

// source line 949
unsafe extern "C" fn wlan_hdd_update_unpause_time(mut adapter: *mut hdd_adapter) {
    let mut curr_time: u64 = qdf_system_ticks();
    { let __lp = ((&raw mut (*(adapter)).total_unpause_time)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((curr_time).wrapping_sub((*(adapter)).last_time))); *__lp = __nv; __nv };
    (*(adapter)).last_time = curr_time;
}

// source line 964
unsafe extern "C" fn wlan_hdd_update_pause_time(mut adapter: *mut hdd_adapter, mut temp_map: u32) {
    let mut curr_time: u64 = qdf_system_ticks();
    let mut i: u8 = 0 as u8;
    let mut pause_time: u64 = ((curr_time).wrapping_sub((*(adapter)).last_time));
    { let __lp = ((&raw mut (*(adapter)).total_pause_time)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(pause_time); *__lp = __nv; __nv };
    (*(adapter)).last_time = curr_time;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((13 as i32)))) { break '__kf_loop_1; }
            if (((temp_map) & ((((((1 as i32)) << ((((i) as i32)) as u32))) as u32)))) != 0 {
                { let __lp = ((&raw mut ((*((((&raw mut (*(adapter)).queue_oper_stats)) as *mut hdd_netif_queue_stats)).wrapping_offset((i) as isize))).total_pause_time)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(pause_time); *__lp = __nv; __nv };
                break '__kf_loop_1;
            }
        }
    }
}

// source line 986
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_dump_queue_history_state(mut queue_history: *mut hdd_netif_queue_history, mut num_tx_queues: u8, mut buf: *mut u8, mut size: u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut index: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_tx_queues) as u32)))) { break '__kf_loop_1; }
            { let __old = index; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((index) as isize), ((((size).wrapping_sub(index))) as u64), ((b"%u:0x%lx \0".as_ptr()) as *const u8), i, (*((((&raw mut (*(queue_history)).tx_q_state)) as *mut u64)).wrapping_offset((i) as isize)))) as u32)); index = __nv; __nv };
        }
    }
    return index;
}

// source line 1013
unsafe extern "C" fn wlan_hdd_update_queue_history_state(mut dev: *mut net_device, mut q_hist: *mut hdd_netif_queue_history) {
    let mut i: u32 = (0 as u32);
    let mut txq: *mut netdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netdev_queue);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(dev)).num_tx_queues))) { break '__kf_loop_1; }
            txq = netdev_get_tx_queue(((dev) as *const net_device), i);
            (*((((&raw mut (*(q_hist)).tx_q_state)) as *mut u64)).wrapping_offset((i) as isize)) = (*(txq)).state;
        }
    }
}

// source line 1031
#[inline(always)]
unsafe extern "C" fn wlan_hdd_stop_non_priority_queue(mut adapter: *mut hdd_adapter) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            netif_stop_subqueue((*(adapter)).dev, (((((0 as i32)).wrapping_add(((i) as i32)))) as u16));
            netif_stop_subqueue((*(adapter)).dev, (((((4 as i32)).wrapping_add(((i) as i32)))) as u16));
            netif_stop_subqueue((*(adapter)).dev, (((((8 as i32)).wrapping_add(((i) as i32)))) as u16));
            netif_stop_subqueue((*(adapter)).dev, (((((12 as i32)).wrapping_add(((i) as i32)))) as u16));
        }
    }
}

// source line 1053
#[inline(always)]
unsafe extern "C" fn wlan_hdd_wake_non_priority_queue(mut adapter: *mut hdd_adapter) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            netif_wake_subqueue((*(adapter)).dev, (((((0 as i32)).wrapping_add(((i) as i32)))) as u16));
            netif_wake_subqueue((*(adapter)).dev, (((((4 as i32)).wrapping_add(((i) as i32)))) as u16));
            netif_wake_subqueue((*(adapter)).dev, (((((8 as i32)).wrapping_add(((i) as i32)))) as u16));
            netif_wake_subqueue((*(adapter)).dev, (((((12 as i32)).wrapping_add(((i) as i32)))) as u16));
        }
    }
}

// source line 1070
#[inline(always)]
unsafe extern "C" fn hdd_wake_queues_for_ac(mut dev: *mut net_device, mut ac: u32) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            netif_wake_subqueue(dev, ((((((ac).wrapping_mul((((4 as i32)) as u32)))).wrapping_add(((i) as u32)))) as u16));
        }
    }
}

// source line 1079
#[inline(always)]
unsafe extern "C" fn hdd_stop_queues_for_ac(mut dev: *mut net_device, mut ac: u32) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            netif_stop_subqueue(dev, ((((((ac).wrapping_mul((((4 as i32)) as u32)))).wrapping_add(((i) as u32)))) as u16));
        }
    }
}

// source line 1099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_netif_queue_control(mut adapter: *mut hdd_adapter, mut action: u32, mut reason: u32) {
    let mut temp_map: u32 = 0 as u32;
    let mut index: u8 = 0 as u8;
    let mut txq_hist_ptr: *mut hdd_netif_queue_history = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_netif_queue_history);
    if (((((!(!(adapter).is_null()))) || ((((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32)) != ((*(adapter)).magic))))) || ((!(!((*(adapter)).dev).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is invalid\0".as_ptr()) as *const u8), ((b"wlan_hdd_netif_queue_control\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"netif_control's vdev_id: %d, action: %d, reason: %d\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32), action, reason);
    match ((action) as i128) {
        8 => '__kf_sw_1: {
            netif_carrier_on((*(adapter)).dev);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            netif_carrier_off((*(adapter)).dev);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            if (!(((*(adapter)).pause_map) != 0)) {
                netif_tx_stop_all_queues((*(adapter)).dev);
                wlan_hdd_update_txq_timestamp((*(adapter)).dev);
                wlan_hdd_update_unpause_time(adapter);
            }
            { let __lp = ((&raw mut (*(adapter)).pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((reason) as u32))) as u32))); *__lp = __nv; __nv };
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            if (!(((*(adapter)).pause_map) != 0)) {
                wlan_hdd_stop_non_priority_queue(adapter);
                wlan_hdd_update_txq_timestamp((*(adapter)).dev);
                wlan_hdd_update_unpause_time(adapter);
            }
            { let __lp = ((&raw mut (*(adapter)).pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((reason) as u32))) as u32))); *__lp = __nv; __nv };
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            if ((reason) == ((((12 as i32)) as u32))) {
                temp_map = (*(adapter)).subqueue_pause_map;
                { let __lp = ((&raw mut (*(adapter)).subqueue_pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((reason) as u32))))) as u32))); *__lp = __nv; __nv };
            } else {
                temp_map = (*(adapter)).pause_map;
                { let __lp = ((&raw mut (*(adapter)).pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((reason) as u32))))) as u32))); *__lp = __nv; __nv };
            }
            if (!(((*(adapter)).pause_map) != 0)) {
                netif_wake_subqueue((*(adapter)).dev, (((16 as i32)) as u16));
                wlan_hdd_update_pause_time(adapter, temp_map);
            }
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            if (!(((*(adapter)).pause_map) != 0)) {
                netif_stop_subqueue((*(adapter)).dev, (((16 as i32)) as u16));
                wlan_hdd_update_txq_timestamp((*(adapter)).dev);
                wlan_hdd_update_unpause_time(adapter);
            }
            if ((reason) == ((((12 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(adapter)).subqueue_pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((reason) as u32))) as u32))); *__lp = __nv; __nv };
            } else {
                { let __lp = ((&raw mut (*(adapter)).pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((reason) as u32))) as u32))); *__lp = __nv; __nv };
            }
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            if (!(((*(adapter)).pause_map) != 0)) {
                hdd_stop_queues_for_ac((*(adapter)).dev, (((3 as i32)) as u32));
                hdd_stop_queues_for_ac((*(adapter)).dev, (((2 as i32)) as u32));
                wlan_hdd_update_txq_timestamp((*(adapter)).dev);
                wlan_hdd_update_unpause_time(adapter);
            }
            { let __lp = ((&raw mut (*(adapter)).subqueue_pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((reason) as u32))) as u32))); *__lp = __nv; __nv };
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            temp_map = (*(adapter)).subqueue_pause_map;
            { let __lp = ((&raw mut (*(adapter)).subqueue_pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((reason) as u32))))) as u32))); *__lp = __nv; __nv };
            if (!(((*(adapter)).pause_map) != 0)) {
                hdd_wake_queues_for_ac((*(adapter)).dev, (((3 as i32)) as u32));
                hdd_wake_queues_for_ac((*(adapter)).dev, (((2 as i32)) as u32));
                wlan_hdd_update_pause_time(adapter, temp_map);
            }
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            if (!(((*(adapter)).pause_map) != 0)) {
                hdd_stop_queues_for_ac((*(adapter)).dev, (((1 as i32)) as u32));
                wlan_hdd_update_txq_timestamp((*(adapter)).dev);
                wlan_hdd_update_unpause_time(adapter);
            }
            { let __lp = ((&raw mut (*(adapter)).subqueue_pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((reason) as u32))) as u32))); *__lp = __nv; __nv };
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            temp_map = (*(adapter)).subqueue_pause_map;
            { let __lp = ((&raw mut (*(adapter)).subqueue_pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((reason) as u32))))) as u32))); *__lp = __nv; __nv };
            if (!(((*(adapter)).pause_map) != 0)) {
                hdd_wake_queues_for_ac((*(adapter)).dev, (((1 as i32)) as u32));
                wlan_hdd_update_pause_time(adapter, temp_map);
            }
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            if (!(((*(adapter)).pause_map) != 0)) {
                hdd_stop_queues_for_ac((*(adapter)).dev, (0 as u32));
                wlan_hdd_update_txq_timestamp((*(adapter)).dev);
                wlan_hdd_update_unpause_time(adapter);
            }
            { let __lp = ((&raw mut (*(adapter)).subqueue_pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((reason) as u32))) as u32))); *__lp = __nv; __nv };
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            temp_map = (*(adapter)).subqueue_pause_map;
            { let __lp = ((&raw mut (*(adapter)).subqueue_pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((reason) as u32))))) as u32))); *__lp = __nv; __nv };
            if (!(((*(adapter)).pause_map) != 0)) {
                hdd_wake_queues_for_ac((*(adapter)).dev, (0 as u32));
                wlan_hdd_update_pause_time(adapter, temp_map);
            }
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            temp_map = (*(adapter)).pause_map;
            { let __lp = ((&raw mut (*(adapter)).pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((reason) as u32))))) as u32))); *__lp = __nv; __nv };
            if (!(((*(adapter)).pause_map) != 0)) {
                netif_tx_start_all_queues((*(adapter)).dev);
                wlan_hdd_update_pause_time(adapter, temp_map);
            }
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            temp_map = (*(adapter)).pause_map;
            { let __lp = ((&raw mut (*(adapter)).pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((reason) as u32))))) as u32))); *__lp = __nv; __nv };
            if (!(((*(adapter)).pause_map) != 0)) {
                netif_tx_wake_all_queues((*(adapter)).dev);
                wlan_hdd_update_pause_time(adapter, temp_map);
            }
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            temp_map = (*(adapter)).pause_map;
            { let __lp = ((&raw mut (*(adapter)).pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((reason) as u32))))) as u32))); *__lp = __nv; __nv };
            if (!(((*(adapter)).pause_map) != 0)) {
                wlan_hdd_wake_non_priority_queue(adapter);
                wlan_hdd_update_pause_time(adapter, temp_map);
            }
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            if (!(((*(adapter)).pause_map) != 0)) {
                netif_tx_stop_all_queues((*(adapter)).dev);
                wlan_hdd_update_txq_timestamp((*(adapter)).dev);
                wlan_hdd_update_unpause_time(adapter);
            }
            { let __lp = ((&raw mut (*(adapter)).pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((reason) as u32))) as u32))); *__lp = __nv; __nv };
            netif_carrier_off((*(adapter)).dev);
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            netif_carrier_on((*(adapter)).dev);
            temp_map = (*(adapter)).pause_map;
            { let __lp = ((&raw mut (*(adapter)).pause_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((reason) as u32))))) as u32))); *__lp = __nv; __nv };
            if (!(((*(adapter)).pause_map) != 0)) {
                netif_tx_start_all_queues((*(adapter)).dev);
                wlan_hdd_update_pause_time(adapter, temp_map);
            }
            spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unsupported action %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_netif_queue_control\0".as_ptr()) as *const u8), action);
        },
    }
    spin_lock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
    if ((((*(adapter)).pause_map) & ((((64 as i32)) as u32)))) != 0 {
        wlan_hdd_process_peer_unauthorised_pause(adapter);
    }
    index = { let __lp = ((&raw mut (*(adapter)).history_index)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((((*(adapter)).history_index) as i32)) == ((25 as i32))) {
        (*(adapter)).history_index = (0 as u8);
    }
    spin_unlock_bh((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
    wlan_hdd_update_queue_oper_stats(adapter, action, reason);
    ((*((((&raw mut (*(adapter)).queue_oper_history)) as *mut hdd_netif_queue_history)).wrapping_offset((index) as isize))).time = qdf_system_ticks();
    ((*((((&raw mut (*(adapter)).queue_oper_history)) as *mut hdd_netif_queue_history)).wrapping_offset((index) as isize))).netif_action = ((action) as u16);
    ((*((((&raw mut (*(adapter)).queue_oper_history)) as *mut hdd_netif_queue_history)).wrapping_offset((index) as isize))).netif_reason = ((reason) as u16);
    if ((reason) >= ((((9 as i32)) as u32))) {
        ((*((((&raw mut (*(adapter)).queue_oper_history)) as *mut hdd_netif_queue_history)).wrapping_offset((index) as isize))).pause_map = (*(adapter)).subqueue_pause_map;
    } else {
        ((*((((&raw mut (*(adapter)).queue_oper_history)) as *mut hdd_netif_queue_history)).wrapping_offset((index) as isize))).pause_map = (*(adapter)).pause_map;
    }
    txq_hist_ptr = (((((((&raw mut (*(adapter)).queue_oper_history)) as *mut hdd_netif_queue_history)).wrapping_offset((index) as isize))) as *mut hdd_netif_queue_history);
    wlan_hdd_update_queue_history_state((*(adapter)).dev, txq_hist_ptr);
}

// source line 1340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_print_netdev_txq_status(mut dev: *mut net_device) {
    let mut i: u32 = 0 as u32;
    if (!(!(dev).is_null())) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(dev)).num_tx_queues))) { break '__kf_loop_1; }
            let mut txq: *mut netdev_queue = netdev_get_tx_queue(((dev) as *const net_device), i);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"netdev tx queue[%u] state:0x%lx\0".as_ptr()) as *const u8), i, (*(txq)).state);
        }
    }
}

// source line 1356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_init_mon_link(mut hdd_ctx: *mut hdd_context, mut link_info: *mut wlan_hdd_link_info) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut sta_desc: ol_txrx_desc_type = { let mut __init: ol_txrx_desc_type = core::mem::zeroed();
__init.is_qos_enabled = (0 as u8);
__init };
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wlan_hdd_init_mon_link\0".as_ptr()) as *const u8));
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut eht_capab: bool = false;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"wlan_hdd_init_mon_link\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get vdev\0".as_ptr()) as *const u8), ((b"wlan_hdd_init_mon_link\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ucfg_psoc_mlme_get_11be_capab((*(hdd_ctx)).psoc, (((&raw mut (eht_capab))) as *mut bool));
    if eht_capab {
        qdf_mem_copy((((((&raw mut ((sta_desc).peer_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    } else {
        qdf_mem_copy((((((&raw mut ((sta_desc).peer_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    qdf_status = ucfg_dp_mon_register_txrx_ops(vdev);
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register txrx ops. Status= %d [0x%08X]\0".as_ptr()) as *const u8), ((b"wlan_hdd_init_mon_link\0".as_ptr()) as *const u8), qdf_status, qdf_status);
        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"wlan_hdd_init_mon_link\0".as_ptr()) as *const u8));
        return qdf_status;
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"wlan_hdd_init_mon_link\0".as_ptr()) as *const u8));
    qdf_status = cdp_peer_register(((soc) as *mut cdp_soc_t), (0 as u8), (((&raw mut (sta_desc))) as *mut ol_txrx_desc_type));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cdp_peer_register() failed to register. Status= %d [0x%08X]\0".as_ptr()) as *const u8), ((b"wlan_hdd_init_mon_link\0".as_ptr()) as *const u8), qdf_status, qdf_status);
        return qdf_status;
    }
    qdf_status = sme_create_pe_session((*(hdd_ctx)).mac_handle, (((&raw mut ((sta_desc).peer_addr).bytes)) as *mut u8), (*(link_info)).vdev_id, (((6 as i32)) as u32));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_create_mon_session() failed to register. Status= %d [0x%08X]\0".as_ptr()) as *const u8), ((b"wlan_hdd_init_mon_link\0".as_ptr()) as *const u8), qdf_status, qdf_status);
    }
    return qdf_status;
}

// source line 1409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_mon_rx_cb(mut dev: *mut net_device) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    '__lbl_exit: {
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        hdd_ctx = (*(adapter)).hdd_ctx;
        qdf_status = (((16 as i32)) as u32);
        {
            { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
                qdf_status = wlan_hdd_init_mon_link(hdd_ctx, link_info);
                if (((0 as u32)) != (qdf_status)) {
                    break '__lbl_exit;
                }
            }
        }
    } // label: exit
    ret = qdf_status_to_os_return(qdf_status);
    return ret;
    0 as i32
}

// source line 1429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_tx_queue_cb(mut hdd_handle: *mut opaque_hdd_handle, mut vdev_id: u32, mut action: u32, mut reason: u32) {
    let mut hdd_ctx: *mut hdd_context = hdd_handle_to_context(hdd_handle);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context passed\0".as_ptr()) as *const u8), ((b"hdd_tx_queue_cb\0".as_ptr()) as *const u8));
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, vdev_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id %d does not exist with host\0".as_ptr()) as *const u8), ((b"hdd_tx_queue_cb\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Tx Queue action %d on vdev %d\0".as_ptr()) as *const u8), action, vdev_id);
    wlan_hdd_netif_queue_control((*(link_info)).adapter, action, reason);
}

// source line 1489
unsafe extern "C" fn hdd_ini_tx_flow_control(mut config: *mut hdd_config, mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 1503
unsafe extern "C" fn hdd_ini_mscs_params(mut config: *mut hdd_config, mut psoc: *mut wlan_objmgr_psoc) {
    (*(config)).mscs_pkt_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_VO_PKT_COUNT_THRESHOLD_internal;
    (*(config)).mscs_voice_interval = (*(cfg_psoc_get_values(psoc))).__CFG_MSCS_VOICE_INTERVAL_internal;
}

// source line 1519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_dp_cfg_update(mut psoc: *mut wlan_objmgr_psoc, mut hdd_ctx: *mut hdd_context) {
    let mut config: *mut hdd_config = (*(hdd_ctx)).config;
    (*(config)).napi_cpu_affinity_mask = (*(cfg_psoc_get_values(psoc))).__CFG_DP_NAPI_CE_CPU_MASK_internal;
    (*(config)).cfg_wmi_credit_cnt = (*(cfg_psoc_get_values(psoc))).__CFG_DP_HTC_WMI_CREDIT_CNT_internal;
    hdd_ini_tx_flow_control(config, psoc);
    hdd_ini_mscs_params(config, psoc);
}

