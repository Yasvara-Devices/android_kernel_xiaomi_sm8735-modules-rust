// ===========================================================================
// LAYER 1: Module Core Logic — wlan_p2p_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/src/wlan_p2p_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 38
#[inline(always)]
unsafe extern "C" fn ucfg_p2p_psoc_get_tx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_p2p_tx_ops {
    return (((&raw mut (*(((*(psoc)).soc_cb).tx_ops)).p2p)) as *mut wlan_lmac_if_p2p_tx_ops);
}

// source line 53
unsafe extern "C" fn is_p2p_ps_allowed(mut vdev: *mut wlan_objmgr_vdev, mut id: u32) -> bool {
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut is_p2pgo: u8 = (0 as u8);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%pK\0".as_ptr()) as *const u8), ((b"is_p2p_ps_allowed\0".as_ptr()) as *const u8), vdev);
        return ((1 as i32)) != 0;
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32))) {
        is_p2pgo = (((1 as i32)) as u8);
    }
    if (((!(!(p2p_vdev_obj).is_null()))) || ((!((is_p2pgo) != 0)))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p_vdev_obj:%pK is_p2pgo:%u\0".as_ptr()) as *const u8), ((b"is_p2p_ps_allowed\0".as_ptr()) as *const u8), p2p_vdev_obj, ((is_p2pgo) as i32));
        return ((0 as i32)) != 0;
    }
    if ((((((*(p2p_vdev_obj)).non_p2p_peer_count) as i32)) != 0) && ((((((*(p2p_vdev_obj)).noa_status) as i32)) == ((0 as i32))))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"non_p2p_peer_count: %u, noa_status: %d\0".as_ptr()) as *const u8), (((*(p2p_vdev_obj)).non_p2p_peer_count) as i32), (((*(p2p_vdev_obj)).noa_status) as i32));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_init() -> u32 {
    return p2p_component_init();
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_deinit() -> u32 {
    return p2p_component_deinit();
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_psoc_open(mut soc: *mut wlan_objmgr_psoc) -> u32 {
    return p2p_psoc_object_open(soc);
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_psoc_close(mut soc: *mut wlan_objmgr_psoc) -> u32 {
    return p2p_psoc_object_close(soc);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_psoc_start(mut soc: *mut wlan_objmgr_psoc, mut req: *mut p2p_start_param) -> u32 {
    return p2p_psoc_start(soc, req);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_psoc_stop(mut soc: *mut wlan_objmgr_psoc) -> u32 {
    return p2p_psoc_stop(soc);
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_roc_req(mut soc: *mut wlan_objmgr_psoc, mut roc_req: *mut p2p_roc_req, mut cookie: *mut u64, mut opmode: u32) -> u32 {
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut roc_ctx: *mut p2p_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_roc_context);
    let mut status: u32 = 0 as u32;
    let mut id: i32 = 0 as i32;
    '__lbl_done: {
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, vdev_id:%d, chanfreq:%d, phy_mode:%d, duration:%d\0".as_ptr()) as *const u8), soc, (*(roc_req)).vdev_id, (*(roc_req)).chan_freq, (*(roc_req)).phy_mode, (*(roc_req)).duration);
        if (!(!(soc).is_null())) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_roc_req\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(soc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
        if (!(!(p2p_soc_obj).is_null())) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P soc object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_roc_req\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        roc_ctx = ((__qdf_mem_malloc((224u64), ((b"ucfg_p2p_roc_req\0".as_ptr()) as *const u8), (((143 as i32)) as u32))) as *mut p2p_roc_context);
        if (!(!(roc_ctx).is_null())) {
            return (((2 as i32)) as u32);
        }
        status = qdf_idr_alloc((((&raw mut (*(p2p_soc_obj)).p2p_idr)) as *mut __qdf_idr_s), ((roc_ctx) as *mut core::ffi::c_void), (((&raw mut (id))) as *mut i32));
        if (((0 as u32)) != (status)) {
            __qdf_mem_free(((roc_ctx) as *mut core::ffi::c_void));
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to alloc idr, status %d\0".as_ptr()) as *const u8), ((b"ucfg_p2p_roc_req\0".as_ptr()) as *const u8), status);
            return status;
        }
        if ((((opmode) == ((((7 as i32)) as u32)))) && ((((p2p_is_sta_vdev_usage_allowed_for_p2p_dev(soc)) as i32)) != 0)) {
            status = wlan_p2p_set_rand_mac_for_p2p_dev(soc, (*(roc_req)).vdev_id, (*(roc_req)).chan_freq, ((id) as u64), (*(roc_req)).duration);
            if (((0 as u32)) != (status)) {
                break '__lbl_done;
            }
        }
        (*(cookie)) = ((id) as u64);
        (*(roc_ctx)).p2p_soc_obj = p2p_soc_obj;
        (*(roc_ctx)).vdev_id = (*(roc_req)).vdev_id;
        (*(roc_ctx)).chan_freq = (*(roc_req)).chan_freq;
        (*(roc_ctx)).phy_mode = (((*(roc_req)).phy_mode) as u8);
        (*(roc_ctx)).duration = (*(roc_req)).duration;
        (*(roc_ctx)).roc_state = (0 as u32);
        (*(roc_ctx)).roc_type = (0 as u32);
        (*(roc_ctx)).id = id;
        (*(roc_ctx)).opmode = opmode;
        (msg).r#type = (0 as u16);
        (msg).bodyptr = ((roc_ctx) as *mut core::ffi::c_void);
        (msg).callback = Some(p2p_process_cmd);
        status = scheduler_post_message_debug((((51 as i32)) as u32), (((78 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (180 as i32), ((b"ucfg_p2p_roc_req\0".as_ptr()) as *const u8));
    } // label: done
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((roc_ctx) as *mut core::ffi::c_void));
        qdf_idr_remove((((&raw mut (*(p2p_soc_obj)).p2p_idr)) as *mut __qdf_idr_s), id);
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post msg fail:%d\0".as_ptr()) as *const u8), ((b"ucfg_p2p_roc_req\0".as_ptr()) as *const u8), status);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"cookie = 0x%llx\0".as_ptr()) as *const u8), (*(cookie)));
    return status;
    0 as u32
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_roc_cancel_req(mut soc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut cookie: u64, mut opmode: u32) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut cancel_roc: *mut cancel_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cancel_roc_context);
    let mut roc_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, cookie:0x%llx\0".as_ptr()) as *const u8), soc, cookie);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_roc_cancel_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(soc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc context is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_roc_cancel_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = qdf_idr_find((((&raw mut (*(p2p_soc_obj)).p2p_idr)) as *mut __qdf_idr_s), ((cookie) as i32), (((&raw mut (roc_ctx))) as *mut *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"invalid id for cookie 0x%llx\0".as_ptr()) as *const u8), cookie);
        return (((4 as i32)) as u32);
    }
    if ((((((opmode) == ((((7 as i32)) as u32)))) && ((((p2p_is_sta_vdev_usage_allowed_for_p2p_dev(soc)) as i32)) != 0))) && ((!((policy_mgr_mode_specific_get_channel(soc, (((3 as i32)) as u32))) != 0)))) {
        p2p_del_random_mac(soc, ((wlan_vdev_get_id(vdev)) as u32), cookie);
    }
    cancel_roc = ((__qdf_mem_malloc((16u64), ((b"ucfg_p2p_roc_cancel_req\0".as_ptr()) as *const u8), (((231 as i32)) as u32))) as *mut cancel_roc_context);
    if (!(!(cancel_roc).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(cancel_roc)).p2p_soc_obj = p2p_soc_obj;
    (*(cancel_roc)).cookie = ((roc_ctx) as u64);
    (msg).r#type = (((1 as i32)) as u16);
    (msg).bodyptr = ((cancel_roc) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_cmd);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (((78 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (244 as i32), ((b"ucfg_p2p_roc_cancel_req\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((cancel_roc) as *mut core::ffi::c_void));
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post msg fail:%d\0".as_ptr()) as *const u8), ((b"ucfg_p2p_roc_cancel_req\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_cleanup_roc_by_vdev(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return wlan_p2p_cleanup_roc_by_vdev(vdev, ((1 as i32)) != 0);
}

// source line 259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_cleanup_roc_by_psoc(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"ucfg_p2p_cleanup_roc_by_psoc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null p2p soc obj\0".as_ptr()) as *const u8), ((b"ucfg_p2p_cleanup_roc_by_psoc\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return p2p_cleanup_roc(obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), ((1 as i32)) != 0);
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_cleanup_tx_by_vdev(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"null vdev\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"ucfg_p2p_cleanup_tx_by_vdev\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null p2p soc obj\0".as_ptr()) as *const u8), ((b"ucfg_p2p_cleanup_tx_by_vdev\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    p2p_del_all_rand_mac_vdev(vdev);
    return p2p_cleanup_tx_sync(obj, vdev);
}

// source line 303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_cleanup_tx_by_psoc(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"ucfg_p2p_cleanup_tx_by_psoc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null p2p soc obj\0".as_ptr()) as *const u8), ((b"ucfg_p2p_cleanup_tx_by_psoc\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    p2p_del_all_rand_mac_soc(psoc);
    return p2p_cleanup_tx_sync(obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev));
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_mgmt_tx(mut soc: *mut wlan_objmgr_psoc, mut mgmt_frm: *mut p2p_mgmt_tx, mut cookie: *mut u64, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut tx_action: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    let mut status: u32 = 0 as u32;
    let mut id: i32 = 0 as i32;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_mgmt_tx\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(soc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P soc context is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_mgmt_tx\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tx_action = ((__qdf_mem_malloc((248u64), ((b"ucfg_p2p_mgmt_tx\0".as_ptr()) as *const u8), (((344 as i32)) as u32))) as *mut tx_action_context);
    if (!(!(tx_action).is_null())) {
        return (((2 as i32)) as u32);
    }
    if ((*(mgmt_frm)).dont_wait_for_ack) != 0 {
        id = (0 as i32);
    } else {
        status = qdf_idr_alloc((((&raw mut (*(p2p_soc_obj)).p2p_idr)) as *mut __qdf_idr_s), ((tx_action) as *mut core::ffi::c_void), (((&raw mut (id))) as *mut i32));
        if (((0 as u32)) != (status)) {
            __qdf_mem_free(((tx_action) as *mut core::ffi::c_void));
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to alloc idr, status :%d\0".as_ptr()) as *const u8), ((b"ucfg_p2p_mgmt_tx\0".as_ptr()) as *const u8), status);
            return status;
        }
    }
    (*(cookie)) = ((id) as u64);
    (*(tx_action)).p2p_soc_obj = p2p_soc_obj;
    (*(tx_action)).vdev_id = (((*(mgmt_frm)).vdev_id) as i32);
    (*(tx_action)).chan_freq = (*(mgmt_frm)).chan_freq;
    (*(tx_action)).duration = (*(mgmt_frm)).wait;
    (*(tx_action)).buf_len = (((*(mgmt_frm)).len) as i32);
    (*(tx_action)).no_cck = ((*(mgmt_frm)).no_cck) != 0;
    (*(tx_action)).no_ack = ((*(mgmt_frm)).dont_wait_for_ack) != 0;
    (*(tx_action)).off_chan = ((*(mgmt_frm)).off_chan) != 0;
    (*(tx_action)).opmode = (*(mgmt_frm)).opmode;
    (*(tx_action)).buf = ((__qdf_mem_malloc((((*(tx_action)).buf_len) as u64), ((b"ucfg_p2p_mgmt_tx\0".as_ptr()) as *const u8), (((371 as i32)) as u32))) as *mut u8);
    if (!(!((*(tx_action)).buf).is_null())) {
        __qdf_mem_free(((tx_action) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy((((*(tx_action)).buf) as *mut core::ffi::c_void), (((*(mgmt_frm)).buf) as *const core::ffi::c_void), (((*(tx_action)).buf_len) as u32));
    (*(tx_action)).nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (*(tx_action)).id = id;
    p2p_rand_mac_tx(pdev, tx_action);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, vdev_id:%d, freq:%d, wait:%d, buf_len:%d, cck:%d, no ack:%d, off chan:%d cookie = 0x%llx opmode:%d\0".as_ptr()) as *const u8), soc, (*(mgmt_frm)).vdev_id, (*(mgmt_frm)).chan_freq, (*(mgmt_frm)).wait, (*(mgmt_frm)).len, (*(mgmt_frm)).no_cck, (*(mgmt_frm)).dont_wait_for_ack, (*(mgmt_frm)).off_chan, (*(cookie)), (*(tx_action)).opmode);
    (msg).r#type = (((2 as i32)) as u16);
    (msg).bodyptr = ((tx_action) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_cmd);
    (msg).flush_callback = Some(p2p_msg_flush_callback);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (((78 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (395 as i32), ((b"ucfg_p2p_mgmt_tx\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        if (id) != 0 {
            qdf_idr_remove((((&raw mut (*(p2p_soc_obj)).p2p_idr)) as *mut __qdf_idr_s), id);
        }
        __qdf_mem_free((((*(tx_action)).buf) as *mut core::ffi::c_void));
        __qdf_mem_free(((tx_action) as *mut core::ffi::c_void));
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post msg fail:%d\0".as_ptr()) as *const u8), ((b"ucfg_p2p_mgmt_tx\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_mgmt_tx_cancel(mut soc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut cookie: u64, mut opmode: u32) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut cancel_tx: *mut cancel_roc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cancel_roc_context);
    let mut tx_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, cookie:0x%llx\0".as_ptr()) as *const u8), soc, cookie);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_mgmt_tx_cancel\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(soc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc context is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_mgmt_tx_cancel\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = qdf_idr_find((((&raw mut (*(p2p_soc_obj)).p2p_idr)) as *mut __qdf_idr_s), ((cookie) as i32), (((&raw mut (tx_ctx))) as *mut *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"invalid id for cookie 0x%llx\0".as_ptr()) as *const u8), cookie);
        return (((4 as i32)) as u32);
    }
    if ((((((opmode) == ((((7 as i32)) as u32)))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(soc)) as i32)) != 0))) && ((!((policy_mgr_mode_specific_get_channel(soc, (((3 as i32)) as u32))) != 0)))) {
        p2p_del_random_mac(soc, ((wlan_vdev_get_id(vdev)) as u32), cookie);
    }
    cancel_tx = ((__qdf_mem_malloc((16u64), ((b"ucfg_p2p_mgmt_tx_cancel\0".as_ptr()) as *const u8), (((444 as i32)) as u32))) as *mut cancel_roc_context);
    if (!(!(cancel_tx).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(cancel_tx)).p2p_soc_obj = p2p_soc_obj;
    (*(cancel_tx)).cookie = ((tx_ctx) as u64);
    (msg).r#type = (((3 as i32)) as u16);
    (msg).bodyptr = ((cancel_tx) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_cmd);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (((78 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (456 as i32), ((b"ucfg_p2p_mgmt_tx_cancel\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((cancel_tx) as *mut core::ffi::c_void));
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post msg fail: %d\0".as_ptr()) as *const u8), ((b"ucfg_p2p_mgmt_tx_cancel\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_check_random_mac(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut random_mac_addr: *mut u8) -> bool {
    return p2p_check_random_mac(soc, vdev_id, random_mac_addr);
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_set_ps(mut soc: *mut wlan_objmgr_psoc, mut ps_config: *mut p2p_ps_config) -> u32 {
    let mut p2p_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut obj_id: u16 = 0 as u16;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut go_ps_config: p2p_ps_config = core::mem::zeroed::<p2p_ps_config>();
    __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, vdev_id:%d, opp_ps:%d, ct_window:%d, count:%d, interval:%d, duration:%d, start:%d, single noa duration:%d, ps_selection:%d\0".as_ptr()) as *const u8), soc, (*(ps_config)).vdev_id, (*(ps_config)).opp_ps, (*(ps_config)).ct_window, (*(ps_config)).count, (*(ps_config)).interval, (*(ps_config)).duration, (*(ps_config)).start, (*(ps_config)).single_noa_duration, (*(ps_config)).ps_selection);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_set_ps\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        obj_id = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = obj_id; let __nv = (__old).wrapping_add(1); obj_id = __nv; __old }; }
            if !(((((obj_id) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(soc, ((obj_id) as u8), (((15 as i32)) as u32));
            if !(vdev).is_null() {
                if is_p2p_ps_allowed(vdev, (((5 as i32)) as u32)) {
                    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
                    break '__kf_loop_1;
                }
                wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
                __qdf_trace_noop((((78 as i32)) as u32), ((b"skip p2p set ps vdev %d, NoA is disabled as legacy STA is connected to GO.\0".as_ptr()) as *const u8), ((obj_id) as i32));
            }
        }
    }
    if ((((obj_id) as i32)) >= ((6 as i32))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"No GO found!\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    go_ps_config = (*(ps_config));
    (go_ps_config).vdev_id = ((obj_id) as u32);
    p2p_ops = ucfg_p2p_psoc_get_tx_ops(soc);
    if ((*(p2p_ops)).set_ps).is_some() {
        status = (((*(p2p_ops)).set_ps).unwrap_unchecked())(soc, (((&raw mut (go_ps_config))) as *mut p2p_ps_config));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p set ps vdev %d, status:%d\0".as_ptr()) as *const u8), ((obj_id) as i32), status);
    }
    return status;
}

// source line 523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_lo_start(mut soc: *mut wlan_objmgr_psoc, mut p2p_lo_start: *mut p2p_lo_start) -> u32 {
    let mut p2p_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, vdev_id:%d, ctl_flags:%d, freq:%d, period:%d, interval:%d, count:%d, dev_types_len:%d, probe_resp_len:%d, device_types:%pK, probe_resp_tmplt:%pK\0".as_ptr()) as *const u8), soc, (*(p2p_lo_start)).vdev_id, (*(p2p_lo_start)).ctl_flags, (*(p2p_lo_start)).freq, (*(p2p_lo_start)).period, (*(p2p_lo_start)).interval, (*(p2p_lo_start)).count, (*(p2p_lo_start)).dev_types_len, (*(p2p_lo_start)).probe_resp_len, (*(p2p_lo_start)).device_types, (*(p2p_lo_start)).probe_resp_tmplt);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_lo_start\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_ops = ucfg_p2p_psoc_get_tx_ops(soc);
    if ((*(p2p_ops)).lo_start).is_some() {
        status = (((*(p2p_ops)).lo_start).unwrap_unchecked())(soc, p2p_lo_start);
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p lo start, status:%d\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 550
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_lo_stop(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> u32 {
    let mut p2p_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"soc:%pK, vdev_id:%d\0".as_ptr()) as *const u8), soc, vdev_id);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_lo_stop\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_ops = ucfg_p2p_psoc_get_tx_ops(soc);
    if ((*(p2p_ops)).lo_stop).is_some() {
        status = (((*(p2p_ops)).lo_stop).unwrap_unchecked())(soc, vdev_id);
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p lo stop, status:%d\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_send_chan_switch_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut chan: u8, mut opclass: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut ch_switch_params: *mut p2p_chan_switch_req_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_chan_switch_req_params);
    if ((((vdev_id) as i32)) >= ((255 as i32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid VDEV\0".as_ptr()) as *const u8), ((b"ucfg_p2p_send_chan_switch_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc context is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_send_chan_switch_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ch_switch_params = ((__qdf_mem_malloc((16u64), ((b"ucfg_p2p_send_chan_switch_req\0".as_ptr()) as *const u8), (((594 as i32)) as u32))) as *mut p2p_chan_switch_req_params);
    if (!(!(ch_switch_params).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(ch_switch_params)).p2p_soc_obj = p2p_soc_obj;
    (*(ch_switch_params)).vdev_id = vdev_id;
    (*(ch_switch_params)).channel = chan;
    (*(ch_switch_params)).op_class = opclass;
    (msg).r#type = (((7 as i32)) as u16);
    (msg).bodyptr = ((ch_switch_params) as *mut core::ffi::c_void);
    (msg).callback = Some(p2p_process_cmd);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (((78 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (607 as i32), ((b"ucfg_p2p_send_chan_switch_req\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((ch_switch_params) as *mut core::ffi::c_void));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p chan switch post msg fail %d\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_set_noa(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut disable_noa: bool) -> u32 {
    let mut p2p_ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut status: u32 = (((4 as i32)) as u32);
    p2p_ops = ucfg_p2p_psoc_get_tx_ops(soc);
    if ((*(p2p_ops)).set_noa).is_some() {
        status = (((*(p2p_ops)).set_noa).unwrap_unchecked())(soc, vdev_id, disable_noa);
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p set noa, status:%d\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_register_callbacks(mut soc: *mut wlan_objmgr_psoc, mut cb_obj: *mut p2p_protocol_callbacks) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    if (((!(!(soc).is_null()))) || ((!(!(cb_obj).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc: %pK or cb_obj: %pK context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_register_callbacks\0".as_ptr()) as *const u8), soc, cb_obj);
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(soc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc private object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_register_callbacks\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(p2p_soc_obj)).p2p_cb = (*(cb_obj));
    return (0 as u32);
}

// source line 655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_register_mcc_quota_event_os_if_cb(mut psoc: *mut wlan_objmgr_psoc, mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_vdev, *mut mcc_quota_info) -> u32>) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"ucfg_p2p_register_mcc_quota_event_os_if_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc private object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_register_mcc_quota_event_os_if_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(p2p_soc_obj)).mcc_quota_ev_os_if_cb = cb;
    return (0 as u32);
}

// source line 677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_status_scan(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_status_scan\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return p2p_status_scan(vdev);
}

// source line 687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_status_connect(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return wlan_p2p_status_connect(vdev);
}

// source line 692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_status_disconnect(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_status_disconnect\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return p2p_status_disconnect(vdev);
}

// source line 702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_status_start_bss(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_status_start_bss\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return p2p_status_start_bss(vdev);
}

// source line 712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_status_stop_bss(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_status_stop_bss\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return p2p_status_stop_bss(vdev);
}

// source line 722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_get_indoor_ch_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"ucfg_p2p_get_indoor_ch_support\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc private object is NULL\0".as_ptr()) as *const u8), ((b"ucfg_p2p_get_indoor_ch_support\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (p2p_param::__bf_get_indoor_channel_support((((&raw mut (*(p2p_soc_obj)).param)) as *const p2p_param))) != 0;
}

// source line 743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_p2p_device_dynamic_set_mac_addr_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi handle is NULL\0".as_ptr()) as *const u8), ((b"ucfg_is_p2p_device_dynamic_set_mac_addr_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((308 as i32)) as u32));
}

// source line 771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_is_vdev_wfd_r2_mode(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return p2p_is_vdev_wfd_r2_mode(vdev);
}

// source line 776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_fw_support_ap_assist_dfs_group(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return p2p_fw_support_ap_assist_dfs_group(psoc);
}

// source line 782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_extract_ap_assist_dfs_params(mut vdev: *mut wlan_objmgr_vdev, mut ie: *const u8, mut ie_len: u16, mut is_connected: bool, mut freq: u32, mut is_self: bool) -> u32 {
    if (((!(!(ie).is_null()))) || ((!((ie_len) != 0)))) {
        return (0 as u32);
    }
    return p2p_extract_ap_assist_dfs_params(vdev, ie, ie_len, is_connected, freq, is_self);
}

// source line 794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_get_ap_assist_dfs_params(mut vdev: *mut wlan_objmgr_vdev, mut is_dfs_owner: *mut bool, mut is_valid_ap_assist: *mut bool, mut is_usr_restrict_csa: *mut bool, mut ap_bssid: *mut qdf_mac_addr, mut opclass: *mut u8, mut chan: *mut u8) -> u32 {
    return p2p_get_ap_assist_dfs_params(vdev, is_dfs_owner, is_valid_ap_assist, is_usr_restrict_csa, ap_bssid, opclass, chan);
}

// source line 807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_check_ap_assist_dfs_group_go(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return p2p_check_ap_assist_dfs_group_go(vdev);
}

// source line 813
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_sta_vdev_for_p2p_device_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return p2p_get_sta_vdev_for_p2p_dev_cap(psoc);
}

// source line 818
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_get_sta_vdev_for_p2p_dev_upon_vdev_exhaust_cap(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return p2p_get_sta_vdev_for_p2p_dev_upon_vdev_exhaust_cap(psoc);
}

// source line 824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_set_sta_vdev_for_p2p_dev_operations(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) {
    p2p_set_sta_vdev_for_p2p_dev_operations(psoc, val);
}

// source line 832
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc);
}

// source line 837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_psoc_priv_set_sta_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    p2p_psoc_priv_set_sta_vdev_id(psoc, vdev_id);
}

// source line 843
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_psoc_priv_get_sta_vdev_id(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    return p2p_psoc_priv_get_sta_vdev_id(psoc);
}

// source line 849
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_force_restrict_dfs_go_csa(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    return p2p_force_restrict_dfs_go_csa(vdev, val);
}

// source line 854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_p2p_is_p2p_go_noa_in_progress(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    return p2p_is_p2p_go_noa_in_progress(pdev, vdev_id);
}

