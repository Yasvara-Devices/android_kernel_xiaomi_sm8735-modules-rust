// ===========================================================================
// LAYER 1: Module Core Logic — epping_txrx
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/utils/epping/src/epping_txrx.c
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
    pub static mut epping_drv_ops: net_device_ops = unsafe { { let mut __init: net_device_ops = core::mem::zeroed();
__init.ndo_open = Some(epping_ndev_open);
__init.ndo_stop = Some(epping_ndev_stop);
__init.ndo_uninit = Some(epping_ndev_uninit);
__init.ndo_start_xmit = Some(epping_hard_start_xmit);
__init.ndo_tx_timeout = Some(epping_tx_queue_timeout);
__init.ndo_get_stats = Some(epping_get_stats);
__init.ndo_eth_ioctl = Some(epping_ndev_ioctl);
__init.ndo_set_mac_address = Some(epping_set_mac_address);
__init.ndo_select_queue = (Option::<unsafe extern "C" fn(*mut net_device, *mut sk_buff, *mut net_device) -> u16>::None);
__init } };
}
use __globals::epping_drv_ops;

// source line 50
unsafe extern "C" fn epping_timer_expire(mut data: *mut core::ffi::c_void) {
    let mut dev: *mut net_device = ((data) as *mut net_device);
    let mut adapter: *mut epping_adapter_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_adapter_s);
    if (!(!(dev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: netdev = NULL\0".as_ptr()) as *const u8), ((b"epping_timer_expire\0".as_ptr()) as *const u8));
        return;
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut epping_adapter_s);
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: adapter = NULL\0".as_ptr()) as *const u8), ((b"epping_timer_expire\0".as_ptr()) as *const u8));
        return;
    }
    (*(adapter)).epping_timer_state = (0 as u32);
    epping_tx_timer_expire(adapter);
}

// source line 71
unsafe extern "C" fn epping_ndev_open(mut dev: *mut net_device) -> i32 {
    let mut adapter: *mut epping_adapter_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_adapter_s);
    let mut ret: i32 = (0 as i32);
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut epping_adapter_s);
    epping_start_adapter(adapter);
    return ret;
}

// source line 81
unsafe extern "C" fn epping_ndev_stop(mut dev: *mut net_device) -> i32 {
    let mut adapter: *mut epping_adapter_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_adapter_s);
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        ret = (0 as i32);
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut epping_adapter_s);
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: EPPING adapter context is Null\0".as_ptr()) as *const u8), ((b"epping_ndev_stop\0".as_ptr()) as *const u8));
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        epping_stop_adapter(adapter);
    } // label: end
    return ret;
    0 as i32
}

// source line 98
unsafe extern "C" fn epping_ndev_uninit(mut dev: *mut net_device) {
    let mut adapter: *mut epping_adapter_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_adapter_s);
    '__lbl_end: {
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut epping_adapter_s);
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: EPPING adapter context is Null\0".as_ptr()) as *const u8), ((b"epping_ndev_uninit\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        epping_stop_adapter(adapter);
    } // label: end
    return;
}

// source line 114
unsafe extern "C" fn epping_tx_queue_timeout(mut dev: *mut net_device, mut txqueue: u32) {
    let mut adapter: *mut epping_adapter_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_adapter_s);
    '__lbl_end: {
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut epping_adapter_s);
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: EPPING adapter context is Null\0".as_ptr()) as *const u8), ((b"epping_tx_queue_timeout\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Transmission timeout occurred, adapter->started= %d\0".as_ptr()) as *const u8), ((b"epping_tx_queue_timeout\0".as_ptr()) as *const u8), (((*(adapter)).started) as i32));
        if (*(adapter)).started {
            netif_wake_queue(dev);
        }
    } // label: end
    return;
}

// source line 145
unsafe extern "C" fn epping_hard_start_xmit(mut skb: *mut sk_buff, mut dev: *mut net_device) -> i32 {
    let mut adapter: *mut epping_adapter_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_adapter_s);
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        ret = (0 as i32);
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut epping_adapter_s);
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: EPPING adapter context is Null\0".as_ptr()) as *const u8), ((b"epping_hard_start_xmit\0".as_ptr()) as *const u8));
            kfree_skb(skb);
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        qdf_net_buf_debug_acquire_skb(skb, ((b"cmn/utils/epping/src/epping_txrx.c\0".as_ptr()) as *const u8), (((159 as i32)) as u32));
        ret = epping_tx_send(skb, adapter);
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 165
unsafe extern "C" fn epping_get_stats(mut dev: *mut net_device) -> *mut net_device_stats {
    let mut adapter: *mut epping_adapter_s = ((netdev_priv(((dev) as *const net_device))) as *mut epping_adapter_s);
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter = NULL\0".as_ptr()) as *const u8), ((b"epping_get_stats\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device_stats);
    }
    return (((&raw mut (*(adapter)).stats)) as *mut net_device_stats);
}

// source line 178
unsafe extern "C" fn epping_ndev_ioctl(mut dev: *mut net_device, mut ifr: *mut ifreq, mut cmd: i32) -> i32 {
    let mut adapter: *mut epping_adapter_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_adapter_s);
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        ret = (0 as i32);
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut epping_adapter_s);
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: EPPING adapter context is Null\0".as_ptr()) as *const u8), ((b"epping_ndev_ioctl\0".as_ptr()) as *const u8));
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((dev) != ((*(adapter)).dev)) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: HDD adapter/dev inconsistency\0".as_ptr()) as *const u8), ((b"epping_ndev_ioctl\0".as_ptr()) as *const u8));
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((!(!(ifr).is_null()))) || ((!(!(((*(ifr)).ifr_ifru).ifru_data).is_null())))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        match ((cmd) as i128) {
            35313 => '__kf_sw_1: {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: do not support ioctl %d (SIOCDEVPRIVATE + 1)\0".as_ptr()) as *const u8), ((b"epping_ndev_ioctl\0".as_ptr()) as *const u8), cmd);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unknown ioctl %d\0".as_ptr()) as *const u8), ((b"epping_ndev_ioctl\0".as_ptr()) as *const u8), cmd);
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 219
unsafe extern "C" fn epping_set_mac_address(mut dev: *mut net_device, mut addr: *mut core::ffi::c_void) -> i32 {
    let mut adapter: *mut epping_adapter_s = ((netdev_priv(((dev) as *const net_device))) as *mut epping_adapter_s);
    let mut psta_mac_addr: *mut sockaddr = ((addr) as *mut sockaddr);
    qdf_mem_copy((((((&raw mut (*(adapter)).macAddressCurrent)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(psta_mac_addr)).sa_data)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_net_update_net_device_dev_addr(dev, (((((&raw mut (*(psta_mac_addr)).sa_data)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
    return (0 as i32);
}

// source line 230
unsafe extern "C" fn epping_stop_adapter(mut adapter: *mut epping_adapter_s) {
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"epping_stop_adapter\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: qdf_ctx is NULL\n\0".as_ptr()) as *const u8), ((b"epping_stop_adapter\0".as_ptr()) as *const u8));
        return;
    }
    if ((!(adapter).is_null()) && (((((*(adapter)).started) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Disabling queues\0".as_ptr()) as *const u8), ((b"epping_stop_adapter\0".as_ptr()) as *const u8));
        netif_tx_disable((*(adapter)).dev);
        netif_carrier_off((*(adapter)).dev);
        (*(adapter)).started = ((0 as i32)) != 0;
        pld_request_bus_bandwidth((*(qdf_ctx)).dev, (2 as i32));
    }
}

// source line 250
unsafe extern "C" fn epping_start_adapter(mut adapter: *mut epping_adapter_s) -> i32 {
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"epping_start_adapter\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: qdf_ctx is NULL\0".as_ptr()) as *const u8), ((b"epping_start_adapter\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: adapter= NULL\n\0".as_ptr()) as *const u8), ((b"epping_start_adapter\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(adapter)).started)) {
        pld_request_bus_bandwidth((*(qdf_ctx)).dev, (4 as i32));
        netif_carrier_on((*(adapter)).dev);
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Enabling queues\0".as_ptr()) as *const u8), ((b"epping_start_adapter\0".as_ptr()) as *const u8));
        netif_tx_start_all_queues((*(adapter)).dev);
        (*(adapter)).started = ((1 as i32)) != 0;
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: adapter %pK already started\n\0".as_ptr()) as *const u8), ((b"epping_start_adapter\0".as_ptr()) as *const u8), adapter);
    }
    return (0 as i32);
}

// source line 280
unsafe extern "C" fn epping_register_adapter(mut adapter: *mut epping_adapter_s, mut rtnl_held: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(rtnl_held)) {
        ret = register_netdev((*(adapter)).dev);
    } else {
        ret = register_netdevice((*(adapter)).dev);
    }
    if ((ret) != ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: unable to register device\n\0".as_ptr()) as *const u8), (((&raw mut (*((*(adapter)).dev)).name)) as *mut u8));
    } else {
        (*(adapter)).registered = ((1 as i32)) != 0;
    }
    return ret;
}

// source line 298
unsafe extern "C" fn epping_unregister_adapter(mut adapter: *mut epping_adapter_s) {
    if !(adapter).is_null() {
        epping_stop_adapter(adapter);
        if (*(adapter)).registered {
            unregister_netdev((*(adapter)).dev);
            (*(adapter)).registered = ((0 as i32)) != 0;
        }
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: adapter = NULL, unable to unregister device\n\0".as_ptr()) as *const u8), ((b"epping_unregister_adapter\0".as_ptr()) as *const u8));
    }
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_destroy_adapter(mut adapter: *mut epping_adapter_s) {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut pEpping_ctx: *mut epping_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_context);
    if (((!(!(adapter).is_null()))) || ((!(!((*(adapter)).pEpping_ctx).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: adapter = NULL\n\0".as_ptr()) as *const u8), ((b"epping_destroy_adapter\0".as_ptr()) as *const u8));
        return;
    }
    dev = (*(adapter)).dev;
    pEpping_ctx = (*(adapter)).pEpping_ctx;
    epping_unregister_adapter(adapter);
    qdf_spinlock_destroy((((&raw mut (*(adapter)).data_lock)) as *mut qdf_spinlock));
    qdf_timer_free((((&raw mut (*(adapter)).epping_timer)) as *mut __qdf_timer_t));
    (*(adapter)).epping_timer_state = (0 as u32);
    '__kf_loop_1: while (qdf_nbuf_queue_len((((&raw mut (*(adapter)).nodrop_queue)) as *mut __qdf_nbuf_qhead))) != 0 {
        let mut tmp_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        tmp_nbuf = qdf_nbuf_queue_remove((((&raw mut (*(adapter)).nodrop_queue)) as *mut __qdf_nbuf_qhead));
        if !(tmp_nbuf).is_null() {
            qdf_nbuf_free(tmp_nbuf);
        }
    }
    free_netdev(dev);
    if (!(!(pEpping_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: pEpping_ctx = NULL\n\0".as_ptr()) as *const u8), ((b"epping_destroy_adapter\0".as_ptr()) as *const u8));
    } else {
        (*(pEpping_ctx)).epping_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_add_adapter(mut pEpping_ctx: *mut epping_context, mut macAddr: *mut u8, mut device_mode: u32, mut rtnl_held: bool) -> *mut epping_adapter_s {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut epping_adapter_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_adapter_s);
    dev = alloc_netdev_mqs((((320u64)) as i32), ((b"wifi%d\0".as_ptr()) as *const u8), (0 as u8), Some(ether_setup), (((1 as i32)) as u32), (((1 as i32)) as u32));
    if (!(!(dev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Cannot allocate epping_adapter_t\n\0".as_ptr()) as *const u8), ((b"epping_add_adapter\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_adapter_s);
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut epping_adapter_s);
    qdf_mem_zero(((adapter) as *mut core::ffi::c_void), (((320u64)) as u32));
    (*(adapter)).dev = dev;
    (*(adapter)).pEpping_ctx = pEpping_ctx;
    (*(adapter)).device_mode = device_mode;
    qdf_net_update_net_device_dev_addr(dev, ((((macAddr) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (6u64));
    qdf_mem_copy((((((&raw mut ((*(adapter)).macAddressCurrent).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((macAddr) as *const core::ffi::c_void), (((6u64)) as u32));
    qdf_spinlock_create((((&raw mut (*(adapter)).data_lock)) as *mut qdf_spinlock), ((b"epping_add_adapter\0".as_ptr()) as *const u8), (390 as i32));
    qdf_nbuf_queue_init((((&raw mut (*(adapter)).nodrop_queue)) as *mut __qdf_nbuf_qhead));
    (*(adapter)).epping_timer_state = (0 as u32);
    qdf_timer_init(epping_get_qdf_ctx(), (((&raw mut (*(adapter)).epping_timer)) as *mut __qdf_timer_t), Some(epping_timer_expire), ((dev) as *mut core::ffi::c_void), (0 as u32));
    (*(dev)).r#type = (((801 as i32)) as u16);
    { let __lp = ((&raw mut (*(dev)).needed_headroom)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((24 as i32)) as u16)); *__lp = __nv; __nv };
    (*(dev)).netdev_ops = (((((&raw mut (epping_drv_ops))) as *mut net_device_ops)) as *const net_device_ops);
    (*(dev)).watchdog_timeo = (1500 as i32);
    (*(dev)).tx_queue_len = (((511 as i32)) as u32);
    if ((epping_register_adapter(adapter, rtnl_held)) == ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Disabling queues\0".as_ptr()) as *const u8), ((b"epping_add_adapter\0".as_ptr()) as *const u8));
        netif_tx_disable(dev);
        netif_carrier_off(dev);
        return adapter;
    } else {
        epping_destroy_adapter(adapter);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_adapter_s);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_adapter_s)
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_connect_service(mut pEpping_ctx: *mut epping_context) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut connect: htc_service_connect_req = core::mem::zeroed::<htc_service_connect_req>();
    let mut response: htc_service_connect_resp = core::mem::zeroed::<htc_service_connect_resp>();
    qdf_mem_zero((((((&raw mut (connect))) as *mut htc_service_connect_req)) as *mut core::ffi::c_void), (((136u64)) as u32));
    qdf_mem_zero((((((&raw mut (response))) as *mut htc_service_connect_resp)) as *mut core::ffi::c_void), (((24u64)) as u32));
    ((connect).EpCallbacks).pContext = ((pEpping_ctx) as *mut core::ffi::c_void);
    ((connect).EpCallbacks).EpTxCompleteMultiple = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET_QUEUE)>::None);
    ((connect).EpCallbacks).EpRecv = Some(epping_rx);
    ((connect).EpCallbacks).EpTxComplete = Some(epping_tx_complete);
    (connect).MaxSendQueueDepth = (64 as i32);
    ((connect).EpCallbacks).EpRecvRefill = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>::None);
    ((connect).EpCallbacks).EpSendFull = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut _HTC_PACKET) -> u32>::None);
    { let __lp = ((&raw mut (connect).ConnectionFlags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u16))); *__lp = __nv; __nv };
    (connect).service_id = (((257 as i32)) as u16);
    status = ((htc_connect_service((*(pEpping_ctx)).HTCHandle, (((&raw mut (connect))) as *mut htc_service_connect_req), (((&raw mut (response))) as *mut htc_service_connect_resp))) as i32);
    if (((0 as i32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"Failed to connect to Endpoint Ping BE service status:%d\n\0".as_ptr()) as *const u8), status);
        return status;
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"eppingtest BE endpoint:%d\n\0".as_ptr()) as *const u8), (response).Endpoint);
    }
    (*((((&raw mut (*(pEpping_ctx)).EppingEndpoint)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (response).Endpoint;
    (connect).service_id = (((258 as i32)) as u16);
    status = ((htc_connect_service((*(pEpping_ctx)).HTCHandle, (((&raw mut (connect))) as *mut htc_service_connect_req), (((&raw mut (response))) as *mut htc_service_connect_resp))) as i32);
    if (((0 as i32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"Failed to connect to Endpoint Ping BK service status:%d\n\0".as_ptr()) as *const u8), status);
        return status;
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"eppingtest BK endpoint:%d\n\0".as_ptr()) as *const u8), (response).Endpoint);
    }
    (*((((&raw mut (*(pEpping_ctx)).EppingEndpoint)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (response).Endpoint;
    {
        i = (2 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(pEpping_ctx)).EppingEndpoint)) as *mut i32)).wrapping_offset((i) as isize)) = (response).Endpoint;
        }
    }
    return (0 as i32);
}

