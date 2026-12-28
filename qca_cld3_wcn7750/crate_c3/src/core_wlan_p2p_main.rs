// ===========================================================================
// LAYER 1: Module Core Logic — wlan_p2p_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/p2p/core/src/wlan_p2p_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 51
unsafe extern "C" fn p2p_get_cmd_type_str(mut cmd_type: u32) -> *mut u8 {
    match ((cmd_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"P2P roc request\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"P2P cancel roc request\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"P2P mgmt tx request\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"P2P cancel mgmt tx request\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"P2P cleanup roc\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"P2P cleanup tx\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"P2P set random mac\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"P2P group channel switch\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid P2P command\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 83
unsafe extern "C" fn p2p_get_event_type_str(mut event_type: u32) -> *mut u8 {
    match ((event_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"P2P scan event\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"P2P mgmt tx ack event\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"P2P mgmt rx event\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"P2P lo stop event\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"P2P noa event\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"P2P add mac filter resp event\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"P2P AP assisted DFS Group bmiss event\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid P2P event\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 116
unsafe extern "C" fn p2p_psoc_obj_create_notification(mut soc: *mut wlan_objmgr_psoc, mut data: *mut core::ffi::c_void) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_obj_create_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((__qdf_mem_malloc((296u64), ((b"p2p_psoc_obj_create_notification\0".as_ptr()) as *const u8), (((127 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(p2p_soc_obj)).soc = soc;
    status = wlan_objmgr_psoc_component_obj_attach(soc, (((5 as i32)) as u32), ((p2p_soc_obj) as *mut core::ffi::c_void), (0 as u32));
    if ((status) != ((0 as u32))) {
        __qdf_mem_free(((p2p_soc_obj) as *mut core::ffi::c_void));
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach p2p component, %d\0".as_ptr()) as *const u8), ((b"p2p_psoc_obj_create_notification\0".as_ptr()) as *const u8), status);
        return status;
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p soc object create successful, %pK\0".as_ptr()) as *const u8), p2p_soc_obj);
    return (0 as u32);
}

// source line 157
unsafe extern "C" fn p2p_psoc_obj_destroy_notification(mut soc: *mut wlan_objmgr_psoc, mut data: *mut core::ffi::c_void) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(soc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc private object is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(p2p_soc_obj)).soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    status = wlan_objmgr_psoc_component_obj_detach(soc, (((5 as i32)) as u32), ((p2p_soc_obj) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach p2p component, %d\0".as_ptr()) as *const u8), ((b"p2p_psoc_obj_destroy_notification\0".as_ptr()) as *const u8), status);
        return status;
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"destroy p2p soc object, %pK\0".as_ptr()) as *const u8), p2p_soc_obj);
    __qdf_mem_free(((p2p_soc_obj) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 201
unsafe extern "C" fn p2p_vdev_obj_create_notification(mut vdev: *mut wlan_objmgr_vdev, mut data: *mut core::ffi::c_void) -> u32 {
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev context passed is NULL\0".as_ptr()) as *const u8), ((b"p2p_vdev_obj_create_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev mode:%d\0".as_ptr()) as *const u8), mode);
    if ((((((((mode) != ((((3 as i32)) as u32)))) && (((mode) != ((0 as u32)))))) && (((mode) != ((((2 as i32)) as u32)))))) && (((mode) != ((((7 as i32)) as u32))))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"won't create p2p vdev private object for mode %d\0".as_ptr()) as *const u8), mode);
        return (0 as u32);
    }
    p2p_vdev_obj = ((__qdf_mem_malloc((976u64), ((b"p2p_vdev_obj_create_notification\0".as_ptr()) as *const u8), (((225 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(p2p_vdev_obj)).vdev = vdev;
    (*(p2p_vdev_obj)).noa_status = ((1 as i32)) != 0;
    (*(p2p_vdev_obj)).non_p2p_peer_count = (0 as u16);
    p2p_init_random_mac_vdev(p2p_vdev_obj);
    qdf_mem_copy((((((&raw mut (*(p2p_vdev_obj)).prev_action_frame_addr2)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = wlan_objmgr_vdev_component_obj_attach(vdev, (((5 as i32)) as u32), ((p2p_vdev_obj) as *mut core::ffi::c_void), (0 as u32));
    if ((status) != ((0 as u32))) {
        p2p_deinit_random_mac_vdev(p2p_vdev_obj);
        __qdf_mem_free(((p2p_vdev_obj) as *mut core::ffi::c_void));
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach p2p component to vdev, %d\0".as_ptr()) as *const u8), ((b"p2p_vdev_obj_create_notification\0".as_ptr()) as *const u8), status);
        return status;
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p vdev object create successful, %pK\0".as_ptr()) as *const u8), p2p_vdev_obj);
    return (0 as u32);
}

// source line 262
unsafe extern "C" fn p2p_vdev_obj_destroy_notification(mut vdev: *mut wlan_objmgr_vdev, mut data: *mut core::ffi::c_void) -> u32 {
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev context passed is NULL\0".as_ptr()) as *const u8), ((b"p2p_vdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev mode:%d\0".as_ptr()) as *const u8), mode);
    if ((((((((mode) != ((((3 as i32)) as u32)))) && (((mode) != ((0 as u32)))))) && (((mode) != ((((2 as i32)) as u32)))))) && (((mode) != ((((7 as i32)) as u32))))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"no p2p vdev private object for mode %d\0".as_ptr()) as *const u8), mode);
        return (0 as u32);
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p vdev object is NULL\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    p2p_deinit_random_mac_vdev(p2p_vdev_obj);
    (*(p2p_vdev_obj)).vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    status = wlan_objmgr_vdev_component_obj_detach(vdev, (((5 as i32)) as u32), ((p2p_vdev_obj) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach p2p component, %d\0".as_ptr()) as *const u8), ((b"p2p_vdev_obj_destroy_notification\0".as_ptr()) as *const u8), status);
        return status;
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"destroy p2p vdev object, p2p vdev obj:%pK, noa info:%pK\0".as_ptr()) as *const u8), p2p_vdev_obj, (*(p2p_vdev_obj)).noa_info);
    if !((*(p2p_vdev_obj)).noa_info).is_null() {
        __qdf_mem_free((((*(p2p_vdev_obj)).noa_info) as *mut core::ffi::c_void));
    }
    __qdf_mem_free(((p2p_vdev_obj) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 322
unsafe extern "C" fn p2p_peer_obj_create_notification(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mode: u32 = 0 as u32;
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer context passed is NULL\0".as_ptr()) as *const u8), ((b"p2p_peer_obj_create_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = wlan_peer_get_vdev(peer);
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((mode) != ((((3 as i32)) as u32))) {
        return (0 as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p peer object create successful\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 353
unsafe extern "C" fn p2p_peer_obj_destroy_notification(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mode: u32 = 0 as u32;
    let mut peer_type: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer context passed is NULL\0".as_ptr()) as *const u8), ((b"p2p_peer_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = wlan_peer_get_vdev(peer);
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((mode) != ((((3 as i32)) as u32))) {
        return (0 as u32);
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    psoc = wlan_vdev_get_psoc(vdev);
    if (((!(!(p2p_vdev_obj).is_null()))) || ((!(!(psoc).is_null())))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p_vdev_obj:%pK psoc:%pK\0".as_ptr()) as *const u8), p2p_vdev_obj, psoc);
        return (((4 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    peer_type = wlan_peer_get_peer_type(peer);
    if ((((peer_type) == ((((4 as i32)) as u32)))) && (((mode) == ((((3 as i32)) as u32))))) {
        { let __lp = ((&raw mut (*(p2p_vdev_obj)).non_p2p_peer_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (((!(((*(p2p_vdev_obj)).non_p2p_peer_count) != 0))) && ((((((*(p2p_vdev_obj)).noa_status) as i32)) == ((0 as i32))))) {
            vdev_id = wlan_vdev_get_id(vdev);
            if ((ucfg_p2p_set_noa(psoc, ((vdev_id) as u32), ((0 as i32)) != 0)) == ((0 as u32))) {
                (*(p2p_vdev_obj)).noa_status = ((1 as i32)) != 0;
            } else {
                (*(p2p_vdev_obj)).noa_status = ((0 as i32)) != 0;
            }
            __qdf_trace_noop((((78 as i32)) as u32), ((b"Non p2p peer disconnected from GO,NOA status: %d.\0".as_ptr()) as *const u8), (((*(p2p_vdev_obj)).noa_status) as i32));
        }
        __qdf_trace_noop((((78 as i32)) as u32), ((b"Non P2P peer count: %d\0".as_ptr()) as *const u8), (((*(p2p_vdev_obj)).non_p2p_peer_count) as i32));
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p peer object destroy successful\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 420
unsafe extern "C" fn p2p_send_noa_to_pe(mut noa_info: *mut p2p_noa_info) -> u32 {
    let mut noa_attr: *mut p2p_noa_attr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_noa_attr);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    if (!(!(noa_info).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: noa info is null\0".as_ptr()) as *const u8), ((b"p2p_send_noa_to_pe\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    noa_attr = ((__qdf_mem_malloc((36u64), ((b"p2p_send_noa_to_pe\0".as_ptr()) as *const u8), (((431 as i32)) as u32))) as *mut p2p_noa_attr);
    if (!(!(noa_attr).is_null())) {
        return (((2 as i32)) as u32);
    }
    p2p_noa_attr::__bf_set_index(((noa_attr) as *mut p2p_noa_attr), (*(noa_info)).index);
    p2p_noa_attr::__bf_set_opps_ps(((noa_attr) as *mut p2p_noa_attr), (*(noa_info)).opps_ps);
    p2p_noa_attr::__bf_set_ct_win(((noa_attr) as *mut p2p_noa_attr), (*(noa_info)).ct_window);
    if (!(((*(noa_info)).num_desc) != 0)) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"Zero noa descriptors\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"%d noa descriptors\0".as_ptr()) as *const u8), (*(noa_info)).num_desc);
        p2p_noa_attr::__bf_set_noa1_count(((noa_attr) as *mut p2p_noa_attr), ((*((((&raw mut (*(noa_info)).noa_desc)) as *mut noa_descriptor)).wrapping_offset(((0 as i32)) as isize))).type_count);
        (*(noa_attr)).noa1_duration = ((*((((&raw mut (*(noa_info)).noa_desc)) as *mut noa_descriptor)).wrapping_offset(((0 as i32)) as isize))).duration;
        (*(noa_attr)).noa1_interval = ((*((((&raw mut (*(noa_info)).noa_desc)) as *mut noa_descriptor)).wrapping_offset(((0 as i32)) as isize))).interval;
        (*(noa_attr)).noa1_start_time = ((*((((&raw mut (*(noa_info)).noa_desc)) as *mut noa_descriptor)).wrapping_offset(((0 as i32)) as isize))).start_time;
        if (((*(noa_info)).num_desc) > ((((1 as i32)) as u32))) {
            p2p_noa_attr::__bf_set_noa2_count(((noa_attr) as *mut p2p_noa_attr), ((*((((&raw mut (*(noa_info)).noa_desc)) as *mut noa_descriptor)).wrapping_offset(((1 as i32)) as isize))).type_count);
            (*(noa_attr)).noa2_duration = ((*((((&raw mut (*(noa_info)).noa_desc)) as *mut noa_descriptor)).wrapping_offset(((1 as i32)) as isize))).duration;
            (*(noa_attr)).noa2_interval = ((*((((&raw mut (*(noa_info)).noa_desc)) as *mut noa_descriptor)).wrapping_offset(((1 as i32)) as isize))).interval;
            (*(noa_attr)).noa2_start_time = ((*((((&raw mut (*(noa_info)).noa_desc)) as *mut noa_descriptor)).wrapping_offset(((1 as i32)) as isize))).start_time;
        }
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"Sending P2P_NOA_ATTR_IND to pe\0".as_ptr()) as *const u8));
    (msg).r#type = (((4240 as i32)) as u16);
    (msg).bodyval = (0 as u32);
    (msg).bodyptr = ((noa_attr) as *mut core::ffi::c_void);
    status = scheduler_post_message_debug((((78 as i32)) as u32), (((78 as i32)) as u32), (((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (471 as i32), ((b"p2p_send_noa_to_pe\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((noa_attr) as *mut core::ffi::c_void));
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post msg fail:%d\0".as_ptr()) as *const u8), ((b"p2p_send_noa_to_pe\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 491
unsafe extern "C" fn process_peer_for_noa(mut vdev: *mut wlan_objmgr_vdev, mut psoc: *mut wlan_objmgr_psoc, mut peer: *mut wlan_objmgr_peer) -> u32 {
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut mode: u32 = 0 as u32;
    let mut peer_type: u32 = 0 as u32;
    let mut disable_noa: bool = false;
    let mut vdev_id: u8 = 0 as u8;
    if (((((!(!(vdev).is_null()))) || ((!(!(psoc).is_null()))))) || ((!(!(peer).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%pK psoc:%pK peer:%pK\0".as_ptr()) as *const u8), ((b"process_peer_for_noa\0".as_ptr()) as *const u8), vdev, psoc, peer);
        return (((4 as i32)) as u32);
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    peer_type = wlan_peer_get_peer_type(peer);
    if ((peer_type) == ((((4 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(p2p_vdev_obj)).non_p2p_peer_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    disable_noa = ((((((mode) == ((((3 as i32)) as u32)))) && (((((*(p2p_vdev_obj)).non_p2p_peer_count) as i32)) != 0))) && (((((*(p2p_vdev_obj)).noa_status) as i32)) != 0));
    if (((((disable_noa) as i32)) != 0) && (((peer_type) == ((((4 as i32)) as u32))))) {
        vdev_id = wlan_vdev_get_id(vdev);
        if ((ucfg_p2p_set_noa(psoc, ((vdev_id) as u32), ((1 as i32)) != 0)) == ((0 as u32))) {
            (*(p2p_vdev_obj)).noa_status = ((0 as i32)) != 0;
        } else {
            (*(p2p_vdev_obj)).noa_status = ((1 as i32)) != 0;
        }
        __qdf_trace_noop((((78 as i32)) as u32), ((b"NoA status: %d\0".as_ptr()) as *const u8), (((*(p2p_vdev_obj)).noa_status) as i32));
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"process_peer_for_noa\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 544
unsafe extern "C" fn p2p_object_init_params(mut psoc: *mut wlan_objmgr_psoc, mut p2p_soc_obj: *mut p2p_soc_priv_obj) -> u32 {
    if (((!(!(psoc).is_null()))) || ((!(!(p2p_soc_obj).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"p2p_object_init_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((*(p2p_soc_obj)).param).go_keepalive_period = (*(cfg_psoc_get_values(psoc))).__CFG_GO_KEEP_ALIVE_PERIOD_internal;
    ((*(p2p_soc_obj)).param).go_link_monitor_period = (*(cfg_psoc_get_values(psoc))).__CFG_GO_LINK_MONITOR_PERIOD_internal;
    p2p_param::__bf_set_p2p_device_addr_admin((((&raw mut (*(p2p_soc_obj)).param)) as *mut p2p_param), (((*(cfg_psoc_get_values(psoc))).__CFG_P2P_DEVICE_ADDRESS_ADMINISTRATED_internal) as u32));
    p2p_param::__bf_set_is_random_seq_num_enabled((((&raw mut (*(p2p_soc_obj)).param)) as *mut p2p_param), (((*(cfg_psoc_get_values(psoc))).__CFG_ACTION_FRAME_RANDOM_SEQ_NUM_ENABLED_internal) as u32));
    p2p_param::__bf_set_indoor_channel_support((((&raw mut (*(p2p_soc_obj)).param)) as *mut p2p_param), (((*(cfg_psoc_get_values(psoc))).__CFG_P2P_GO_ON_5GHZ_INDOOR_CHANNEL_internal) as u32));
    p2p_param::__bf_set_go_ignore_non_p2p_probe_req((((&raw mut (*(p2p_soc_obj)).param)) as *mut p2p_param), (((*(cfg_psoc_get_values(psoc))).__CFG_GO_IGNORE_NON_P2P_PROBE_REQ_internal) as u32));
    p2p_param::__bf_set_sta_vdev_for_p2p_device((((&raw mut (*(p2p_soc_obj)).param)) as *mut p2p_param), (((*(cfg_psoc_get_values(psoc))).__CFG_USE_STA_VDEV_FOR_P2P_DEVICE_internal) as u32));
    if (p2p_param::__bf_get_sta_vdev_for_p2p_device((((&raw mut (*(p2p_soc_obj)).param)) as *const p2p_param))) != 0 {
        p2p_param::__bf_set_sta_vdev_for_p2p_device_upon_vdev_exhaust((((&raw mut (*(p2p_soc_obj)).param)) as *mut p2p_param), (0 as u32));
    } else {
        p2p_param::__bf_set_sta_vdev_for_p2p_device_upon_vdev_exhaust((((&raw mut (*(p2p_soc_obj)).param)) as *mut p2p_param), (((*(cfg_psoc_get_values(psoc))).__STA_VDEV_FOR_P2P_DEVICE_UPON_VDEV_EXHAUST_internal) as u32));
    }
    return (0 as u32);
}

// source line 588
unsafe extern "C" fn wlan_p2p_init_connection_status(mut p2p_soc_obj: *mut p2p_soc_priv_obj) {
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid p2p soc obj\0".as_ptr()) as *const u8), ((b"wlan_p2p_init_connection_status\0".as_ptr()) as *const u8));
        return;
    }
    (*(p2p_soc_obj)).connection_status = (0 as u32);
}

// source line 605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_component_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_err_reg_psoc_create: {
        '__lbl_err_reg_psoc_delete: {
            '__lbl_err_reg_vdev_create: {
                '__lbl_err_reg_vdev_delete: {
                    '__lbl_err_reg_peer_create: {
                        '__lbl_err_reg_peer_destroy: {
                            status = wlan_objmgr_register_psoc_create_handler((((5 as i32)) as u32), Some(p2p_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if ((status) != ((0 as u32))) {
                                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register p2p obj create handler\0".as_ptr()) as *const u8), ((b"p2p_component_init\0".as_ptr()) as *const u8));
                                break '__lbl_err_reg_psoc_create;
                            }
                            status = wlan_objmgr_register_psoc_destroy_handler((((5 as i32)) as u32), Some(p2p_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if ((status) != ((0 as u32))) {
                                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register p2p obj delete handler\0".as_ptr()) as *const u8), ((b"p2p_component_init\0".as_ptr()) as *const u8));
                                break '__lbl_err_reg_psoc_delete;
                            }
                            status = wlan_objmgr_register_vdev_create_handler((((5 as i32)) as u32), Some(p2p_vdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if ((status) != ((0 as u32))) {
                                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register p2p vdev create handler\0".as_ptr()) as *const u8), ((b"p2p_component_init\0".as_ptr()) as *const u8));
                                break '__lbl_err_reg_vdev_create;
                            }
                            status = wlan_objmgr_register_vdev_destroy_handler((((5 as i32)) as u32), Some(p2p_vdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if ((status) != ((0 as u32))) {
                                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register p2p vdev delete handler\0".as_ptr()) as *const u8), ((b"p2p_component_init\0".as_ptr()) as *const u8));
                                break '__lbl_err_reg_vdev_delete;
                            }
                            status = wlan_objmgr_register_peer_create_handler((((5 as i32)) as u32), Some(p2p_peer_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if ((status) != ((0 as u32))) {
                                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register p2p peer create handler\0".as_ptr()) as *const u8), ((b"p2p_component_init\0".as_ptr()) as *const u8));
                                break '__lbl_err_reg_peer_create;
                            }
                            status = wlan_objmgr_register_peer_destroy_handler((((5 as i32)) as u32), Some(p2p_peer_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if ((status) != ((0 as u32))) {
                                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register p2p peer destroy handler\0".as_ptr()) as *const u8), ((b"p2p_component_init\0".as_ptr()) as *const u8));
                                break '__lbl_err_reg_peer_destroy;
                            }
                            __qdf_trace_noop((((78 as i32)) as u32), ((b"Register p2p obj handler successful\0".as_ptr()) as *const u8));
                            return (0 as u32);
                        } // label: err_reg_peer_destroy
                        wlan_objmgr_unregister_peer_create_handler((((5 as i32)) as u32), Some(p2p_peer_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    } // label: err_reg_peer_create
                    wlan_objmgr_unregister_vdev_destroy_handler((((5 as i32)) as u32), Some(p2p_vdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } // label: err_reg_vdev_delete
                wlan_objmgr_unregister_vdev_create_handler((((5 as i32)) as u32), Some(p2p_vdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: err_reg_vdev_create
            wlan_objmgr_unregister_psoc_destroy_handler((((5 as i32)) as u32), Some(p2p_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: err_reg_psoc_delete
        wlan_objmgr_unregister_psoc_create_handler((((5 as i32)) as u32), Some(p2p_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: err_reg_psoc_create
    return status;
    0 as u32
}

// source line 685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_component_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ret_status: u32 = (0 as u32);
    status = wlan_objmgr_unregister_vdev_create_handler((((5 as i32)) as u32), Some(p2p_vdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister p2p vdev create handler, %d\0".as_ptr()) as *const u8), ((b"p2p_component_deinit\0".as_ptr()) as *const u8), status);
        ret_status = status;
    }
    status = wlan_objmgr_unregister_vdev_destroy_handler((((5 as i32)) as u32), Some(p2p_vdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister p2p vdev delete handler, %d\0".as_ptr()) as *const u8), ((b"p2p_component_deinit\0".as_ptr()) as *const u8), status);
        ret_status = status;
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((5 as i32)) as u32), Some(p2p_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister p2p obj create handler, %d\0".as_ptr()) as *const u8), ((b"p2p_component_deinit\0".as_ptr()) as *const u8), status);
        ret_status = status;
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((5 as i32)) as u32), Some(p2p_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister p2p obj delete handler, %d\0".as_ptr()) as *const u8), ((b"p2p_component_deinit\0".as_ptr()) as *const u8), status);
        ret_status = status;
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"Unregister p2p obj handler complete\0".as_ptr()) as *const u8));
    return ret_status;
}

// source line 735
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_psoc_object_open(mut soc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    '__lbl_fail_cleanup_roc: {
        '__lbl_fail_cleanup_tx: {
            if (!(!(soc).is_null())) {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_object_open\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(soc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
            if (!(!(p2p_soc_obj).is_null())) {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc private object is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_object_open\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            p2p_object_init_params(soc, p2p_soc_obj);
            qdf_list_create((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s), (((20 as i32)) as u32));
            qdf_list_create((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s), (((20 as i32)) as u32));
            qdf_list_create((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s), (((20 as i32)) as u32));
            status = qdf_event_create((((&raw mut (*(p2p_soc_obj)).cleanup_roc_done)) as *mut qdf_evt));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to create cleanup roc done event\0".as_ptr()) as *const u8), ((b"p2p_psoc_object_open\0".as_ptr()) as *const u8));
                break '__lbl_fail_cleanup_roc;
            }
            status = qdf_event_create((((&raw mut (*(p2p_soc_obj)).cleanup_tx_done)) as *mut qdf_evt));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to create cleanup roc done event\0".as_ptr()) as *const u8), ((b"p2p_psoc_object_open\0".as_ptr()) as *const u8));
                break '__lbl_fail_cleanup_tx;
            }
            __qdf_runtime_lock_init((((&raw mut (*(p2p_soc_obj)).roc_runtime_lock)) as *mut qdf_runtime_lock), ((b"&p2p_soc_obj->roc_runtime_lock\0".as_ptr()) as *const u8));
            (*(p2p_soc_obj)).cur_roc_vdev_id = (4294967295 as u32);
            (*(p2p_soc_obj)).sta_vdev_id = (4294967295 as u32);
            qdf_idr_create((((&raw mut (*(p2p_soc_obj)).p2p_idr)) as *mut __qdf_idr_s));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p psoc object open successful\0".as_ptr()) as *const u8));
            return (0 as u32);
        } // label: fail_cleanup_tx
        qdf_event_destroy((((&raw mut (*(p2p_soc_obj)).cleanup_roc_done)) as *mut qdf_evt));
    } // label: fail_cleanup_roc
    qdf_list_destroy((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s));
    qdf_list_destroy((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s));
    qdf_list_destroy((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s));
    return status;
    0 as u32
}

// source line 789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_psoc_object_close(mut soc: *mut wlan_objmgr_psoc) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_object_close\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(soc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc object is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_object_close\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_idr_destroy((((&raw mut (*(p2p_soc_obj)).p2p_idr)) as *mut __qdf_idr_s));
    qdf_runtime_lock_deinit((((&raw mut (*(p2p_soc_obj)).roc_runtime_lock)) as *mut qdf_runtime_lock));
    qdf_event_destroy((((&raw mut (*(p2p_soc_obj)).cleanup_tx_done)) as *mut qdf_evt));
    qdf_event_destroy((((&raw mut (*(p2p_soc_obj)).cleanup_roc_done)) as *mut qdf_evt));
    qdf_list_destroy((((&raw mut (*(p2p_soc_obj)).tx_q_ack)) as *mut qdf_list_s));
    qdf_list_destroy((((&raw mut (*(p2p_soc_obj)).tx_q_roc)) as *mut qdf_list_s));
    qdf_list_destroy((((&raw mut (*(p2p_soc_obj)).roc_q)) as *mut qdf_list_s));
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p psoc object close successful\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 819
#[inline(always)]
unsafe extern "C" fn p2p_init_lo_event(mut start_param: *mut p2p_start_param, mut req: *mut p2p_start_param) {
    (*(start_param)).lo_event_cb = (*(req)).lo_event_cb;
    (*(start_param)).lo_event_cb_data = (*(req)).lo_event_cb_data;
}

// source line 832
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_psoc_start(mut soc: *mut wlan_objmgr_psoc, mut req: *mut p2p_start_param) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut start_param: *mut p2p_start_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_start_param);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_start\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(soc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P soc object is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_start\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    start_param = ((__qdf_mem_malloc((64u64), ((b"p2p_psoc_start\0".as_ptr()) as *const u8), (((850 as i32)) as u32))) as *mut p2p_start_param);
    if (!(!(start_param).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(start_param)).rx_cb = (*(req)).rx_cb;
    (*(start_param)).rx_cb_data = (*(req)).rx_cb_data;
    (*(start_param)).event_cb = (*(req)).event_cb;
    (*(start_param)).event_cb_data = (*(req)).event_cb_data;
    (*(start_param)).tx_cnf_cb = (*(req)).tx_cnf_cb;
    (*(start_param)).tx_cnf_cb_data = (*(req)).tx_cnf_cb_data;
    p2p_init_lo_event(start_param, req);
    (*(p2p_soc_obj)).start_param = start_param;
    wlan_p2p_init_connection_status(p2p_soc_obj);
    tgt_p2p_register_lo_ev_handler(soc);
    tgt_p2p_register_noa_ev_handler(soc);
    tgt_p2p_register_macaddr_rx_filter_evt_handler(soc, ((1 as i32)) != 0);
    tgt_p2p_register_mcc_quota_ev_handler(soc, ((1 as i32)) != 0);
    tgt_p2p_register_ap_assist_bmiss_ev_handler(soc);
    (*(p2p_soc_obj)).scan_req_id = wlan_scan_register_requester(soc, ((b"P2P\0".as_ptr()) as *mut u8), Some(tgt_p2p_scan_event_cb), ((p2p_soc_obj) as *mut core::ffi::c_void));
    p2p_mgmt_rx_action_ops(soc, ((1 as i32)) != 0);
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p psoc start successful, scan request id:%d\0".as_ptr()) as *const u8), (((*(p2p_soc_obj)).scan_req_id) as i32));
    return (0 as u32);
}

// source line 885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_psoc_stop(mut soc: *mut wlan_objmgr_psoc) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut start_param: *mut p2p_start_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_start_param);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_stop\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(soc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P soc object is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_stop\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    start_param = (*(p2p_soc_obj)).start_param;
    (*(p2p_soc_obj)).start_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_start_param);
    if (!(!(start_param).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: start parameters is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_stop\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    p2p_mgmt_rx_action_ops(soc, ((0 as i32)) != 0);
    p2p_cleanup_tx_sync(p2p_soc_obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev));
    p2p_cleanup_roc(p2p_soc_obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), ((1 as i32)) != 0);
    wlan_scan_unregister_requester(soc, (*(p2p_soc_obj)).scan_req_id);
    tgt_p2p_unregister_ap_assist_bmiss_ev_handler(soc);
    tgt_p2p_register_mcc_quota_ev_handler(soc, ((0 as i32)) != 0);
    tgt_p2p_register_macaddr_rx_filter_evt_handler(soc, ((0 as i32)) != 0);
    tgt_p2p_unregister_lo_ev_handler(soc);
    tgt_p2p_unregister_noa_ev_handler(soc);
    (*(start_param)).rx_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut p2p_rx_mgmt_frame)>::None);
    (*(start_param)).rx_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(start_param)).event_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut p2p_event)>::None);
    (*(start_param)).event_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(start_param)).tx_cnf_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut p2p_tx_cnf)>::None);
    (*(start_param)).tx_cnf_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    __qdf_mem_free(((start_param) as *mut core::ffi::c_void));
    __qdf_trace_noop((((78 as i32)) as u32), ((b"p2p psoc stop successful\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 940
unsafe extern "C" fn p2p_process_chan_switch_req(mut req: *mut p2p_chan_switch_req_params) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (*(req)).p2p_soc_obj;
    if (!(!(p2p_soc_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (((*(p2p_soc_obj)).p2p_cb).p2p_group_chan_switch_req).is_some() {
        ((((*(p2p_soc_obj)).p2p_cb).p2p_group_chan_switch_req).unwrap_unchecked())((*(req)).vdev_id, (*(req)).channel, (*(req)).op_class);
    }
    return (0 as u32);
}

// source line 956
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_cmd(mut msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"msg type %d, %s\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32), p2p_get_cmd_type_str((((*(msg)).r#type) as u32)));
    if (!(!((*(msg)).bodyptr).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid message body\0".as_ptr()) as *const u8), ((b"p2p_process_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match (((((*(msg)).r#type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            status = p2p_process_roc_req((((*(msg)).bodyptr) as *mut p2p_roc_context));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = p2p_process_cancel_roc_req((((*(msg)).bodyptr) as *mut cancel_roc_context));
            __qdf_mem_free((*(msg)).bodyptr);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = p2p_process_mgmt_tx((((*(msg)).bodyptr) as *mut tx_action_context));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = p2p_process_mgmt_tx_cancel((((*(msg)).bodyptr) as *mut cancel_roc_context));
            __qdf_mem_free((*(msg)).bodyptr);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            status = p2p_process_cleanup_roc_queue((((*(msg)).bodyptr) as *mut p2p_cleanup_param));
            __qdf_mem_free((*(msg)).bodyptr);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            status = p2p_process_cleanup_tx_queue((((*(msg)).bodyptr) as *mut p2p_cleanup_param));
            __qdf_mem_free((*(msg)).bodyptr);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            status = p2p_process_set_rand_mac((((*(msg)).bodyptr) as *mut p2p_set_mac_filter_req));
            __qdf_mem_free((*(msg)).bodyptr);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            status = p2p_process_chan_switch_req((((*(msg)).bodyptr) as *mut p2p_chan_switch_req_params));
            __qdf_mem_free((*(msg)).bodyptr);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: drop unexpected message received %d\0".as_ptr()) as *const u8), ((b"p2p_process_cmd\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1020
unsafe extern "C" fn p2p_process_ap_assist_dfs_group_bmiss(mut ev_data: *mut core::ffi::c_void) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut params: *mut p2p_ap_assist_dfs_group_bmiss = ((ev_data) as *mut p2p_ap_assist_dfs_group_bmiss);
    p2p_soc_obj = (*(params)).p2p_soc_obj;
    if (!(!(p2p_soc_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (((*(p2p_soc_obj)).p2p_cb).ap_assist_dfs_group_bmiss_notify).is_some() {
        ((((*(p2p_soc_obj)).p2p_cb).ap_assist_dfs_group_bmiss_notify).unwrap_unchecked())((*(params)).vdev_id);
    }
    return (0 as u32);
}

// source line 1035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_evt(mut msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"msg type %d, %s\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32), p2p_get_event_type_str((((*(msg)).r#type) as u32)));
    if (!(!((*(msg)).bodyptr).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid message body\0".as_ptr()) as *const u8), ((b"p2p_process_evt\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match (((((*(msg)).r#type) as i32)) as i128) {
        1 => '__kf_sw_1: {
            status = p2p_process_mgmt_tx_ack_cnf((((*(msg)).bodyptr) as *mut p2p_tx_conf_event));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = p2p_process_rx_mgmt((((*(msg)).bodyptr) as *mut p2p_rx_mgmt_event));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = p2p_process_lo_stop((((*(msg)).bodyptr) as *mut p2p_lo_stop_event));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            status = p2p_process_noa((((*(msg)).bodyptr) as *mut p2p_noa_event));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            status = p2p_process_set_rand_mac_rsp((((*(msg)).bodyptr) as *mut p2p_mac_filter_rsp));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            status = p2p_process_ap_assist_dfs_group_bmiss((*(msg)).bodyptr);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Drop unexpected message received %d\0".as_ptr()) as *const u8), ((b"p2p_process_evt\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    __qdf_mem_free((*(msg)).bodyptr);
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return status;
}

// source line 1089
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_msg_flush_callback(mut msg: *mut scheduler_msg) -> u32 {
    let mut tx_action: *mut tx_action_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_action_context);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid msg\0".as_ptr()) as *const u8), ((b"p2p_msg_flush_callback\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"flush msg, type:%d\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
    match (((((*(msg)).r#type) as i32)) as i128) {
        2 => '__kf_sw_1: {
            tx_action = (((*(msg)).bodyptr) as *mut tx_action_context);
            __qdf_mem_free((((*(tx_action)).buf) as *mut core::ffi::c_void));
            __qdf_mem_free(((tx_action) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_mem_free((*(msg)).bodyptr);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 1113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_event_flush_callback(mut msg: *mut scheduler_msg) -> u32 {
    let mut noa_event: *mut p2p_noa_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_noa_event);
    let mut rx_mgmt_event: *mut p2p_rx_mgmt_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_rx_mgmt_event);
    let mut tx_conf_event: *mut p2p_tx_conf_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_tx_conf_event);
    let mut lo_stop_event: *mut p2p_lo_stop_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_lo_stop_event);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid msg\0".as_ptr()) as *const u8), ((b"p2p_event_flush_callback\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"flush event, type:%d\0".as_ptr()) as *const u8), (((*(msg)).r#type) as i32));
    match (((((*(msg)).r#type) as i32)) as i128) {
        6 => '__kf_sw_1: {
            __qdf_mem_free((*(msg)).bodyptr);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            noa_event = (((*(msg)).bodyptr) as *mut p2p_noa_event);
            __qdf_mem_free((((*(noa_event)).noa_info) as *mut core::ffi::c_void));
            __qdf_mem_free(((noa_event) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rx_mgmt_event = (((*(msg)).bodyptr) as *mut p2p_rx_mgmt_event);
            __qdf_mem_free((((*(rx_mgmt_event)).rx_mgmt) as *mut core::ffi::c_void));
            __qdf_mem_free(((rx_mgmt_event) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            tx_conf_event = (((*(msg)).bodyptr) as *mut p2p_tx_conf_event);
            qdf_nbuf_free((*(tx_conf_event)).nbuf);
            __qdf_mem_free(((tx_conf_event) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            lo_stop_event = (((*(msg)).bodyptr) as *mut p2p_lo_stop_event);
            __qdf_mem_free((((*(lo_stop_event)).lo_event) as *mut core::ffi::c_void));
            __qdf_mem_free(((lo_stop_event) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_mem_free((*(msg)).bodyptr);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 1158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_parse_assoc_ie_for_device_info(mut assoc_ie: *const u8, mut assoc_ie_len: u32) -> *const u8 {
    let mut vendor_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut p2p_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut pos: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut attr_id: u8 = 0 as u8;
    let mut rem_len: u32 = 0 as u32;
    let mut attr_len: u32 = 0 as u32;
    vendor_ie = ((((wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd\t\0".as_ptr()) as *const u8), (((4 as i32)) as u8), assoc_ie, ((assoc_ie_len) as u16))) as *mut u8)) as *const u8);
    if (!(!(vendor_ie).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P IE not found\0".as_ptr()) as *const u8), ((b"p2p_parse_assoc_ie_for_device_info\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    if (!(is_p2p_oui(vendor_ie))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P OUI not found\0".as_ptr()) as *const u8), ((b"p2p_parse_assoc_ie_for_device_info\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    p2p_ie = (vendor_ie).wrapping_offset(((6 as i32)) as isize);
    rem_len = (((*(vendor_ie).wrapping_offset(((1 as i32)) as isize))) as u32);
    if ((((rem_len) < ((((6 as i32)) as u32)))) || (((rem_len) > ((((255 as i32)) as u32))))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid IE len %d\0".as_ptr()) as *const u8), ((b"p2p_parse_assoc_ie_for_device_info\0".as_ptr()) as *const u8), rem_len);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    { let __old = rem_len; let __nv = __old.wrapping_sub((((4 as i32)) as u32)); rem_len = __nv; __nv };
    '__kf_loop_1: while ((rem_len) >= ((((3 as i32)) as u32))) {
        attr_id = (*(p2p_ie).wrapping_offset(((0 as i32)) as isize));
        attr_len = (((((((((*(((((p2p_ie).wrapping_offset(((1 as i32)) as isize))) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(((((p2p_ie).wrapping_offset(((1 as i32)) as isize))) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16)) as u32);
        if (((((((3 as i32)) as u32)).wrapping_add(attr_len))) > (rem_len)) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid len %d for elem:%d\0".as_ptr()) as *const u8), ((b"p2p_parse_assoc_ie_for_device_info\0".as_ptr()) as *const u8), attr_len, ((attr_id) as i32));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        }
        match ((((attr_id) as i32)) as i128) {
            2 | 3 | 4 | 0 | 6 | 17 | 14 | 10 | 11 => '__kf_sw_2: {
                break '__kf_sw_2;
            },
            13 => '__kf_sw_2: {
                if ((attr_len) < ((((17 as i32)) as u32))) {
                    qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Device info attr len %d\0".as_ptr()) as *const u8), ((b"p2p_parse_assoc_ie_for_device_info\0".as_ptr()) as *const u8), attr_len);
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                }
                pos = (p2p_ie).wrapping_offset(((3 as i32)) as isize);
                return pos;
            },
            _ => '__kf_sw_2: {
                qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown attribute in P2P IE %d\0".as_ptr()) as *const u8), ((b"p2p_parse_assoc_ie_for_device_info\0".as_ptr()) as *const u8), ((attr_id) as i32));
                break '__kf_sw_2;
            },
        }
        { let __old = p2p_ie; let __nv = __old.wrapping_offset(((((((3 as i32)) as u32)).wrapping_add(attr_len))) as isize); p2p_ie = __nv; __nv };
        { let __old = rem_len; let __nv = __old.wrapping_sub((((((3 as i32)) as u32)).wrapping_add(attr_len))); rem_len = __nv; __nv };
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
}

// source line 1233
unsafe extern "C" fn p2p_parse_p2p2_ext_cap_attr(mut p2p2_ie: *const u8, mut rem_len: u16, mut dfs_info: *mut p2p_ap_assist_dfs_group_info) {
    let mut min_attr_len: u8 = (((3 as i32)) as u8);
    let mut attr_data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut attr_len: u16 = (((((((*(((((p2p2_ie).wrapping_offset(((1 as i32)) as isize))) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(((((p2p2_ie).wrapping_offset(((1 as i32)) as isize))) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
    if (!((attr_len) != 0)) {
        return;
    }
    (*(dfs_info)).extn_cap_attr_found = ((1 as i32)) != 0;
    attr_data = (p2p2_ie).wrapping_offset((((min_attr_len) as i32)) as isize);
    (*(dfs_info)).is_dfs_owner = ((((((((*(attr_data).wrapping_offset(((0 as i32)) as isize))) as i32)) >> (((6 as i32)) as u32))) & ((1 as i32)))) != 0;
    (*(dfs_info)).is_client_csa = ((((((((*(attr_data).wrapping_offset(((0 as i32)) as isize))) as i32)) >> (((7 as i32)) as u32))) & ((1 as i32)))) != 0;
}

// source line 1252
unsafe extern "C" fn p2p_parse_p2p2_wlan_ap_info_attr(mut p2p2_ie: *const u8, mut rem_len: u16, mut only_connected: bool, mut dfs_info: *mut p2p_ap_assist_dfs_group_info) {
    let mut per_ap_len: u8 = (((12 as i32)) as u8);
    let mut min_attr_len: u8 = (((3 as i32)) as u8);
    let mut attr_len: u16 = 0 as u16;
    let mut attr_data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut i: u8 = 0 as u8;
    let mut num_ap_infos: u8 = 0 as u8;
    let mut list_idx: u8 = 0 as u8;
    attr_len = (((((((*(((((p2p2_ie).wrapping_offset(((1 as i32)) as isize))) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(((((p2p2_ie).wrapping_offset(((1 as i32)) as isize))) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
    if (!((attr_len) != 0)) {
        return;
    }
    num_ap_infos = (((if (({ let __a: i32 = ((attr_len) as i32); let __b: i32 = ((per_ap_len) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) < ((10 as i32))) { { let __a: i32 = ((attr_len) as i32); let __b: i32 = ((per_ap_len) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b } } else { (10 as i32) })) as u8);
    if (((!((num_ap_infos) != 0))) || (((((((num_ap_infos) as i32)).wrapping_mul(((per_ap_len) as i32)))) > (((rem_len) as i32))))) {
        return;
    }
    (*(dfs_info)).wlan_ap_info_attr_found = ((1 as i32)) != 0;
    attr_data = (p2p2_ie).wrapping_offset((((min_attr_len) as i32)) as isize);
    list_idx = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_ap_infos) as i32)))) { break '__kf_loop_1; }
            if (((!(((((((*(attr_data).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((1 as i32)))) != 0))) && ((((only_connected) as i32)) != 0)) {
                { let __old = attr_data; let __nv = __old.wrapping_offset((((per_ap_len) as i32)) as isize); attr_data = __nv; __nv };
                continue '__kf_loop_1;
            }
            ((*((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset((list_idx) as isize))).is_connected = ((((((*(attr_data).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((1 as i32)))) != 0;
            { let __old = attr_data; let __nv = (__old).wrapping_offset(1); attr_data = __nv; __old };
            qdf_copy_macaddr((((&raw mut ((*((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset((list_idx) as isize))).ap_bssid)) as *mut qdf_mac_addr), ((((attr_data) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            { let __old = attr_data; let __nv = __old.wrapping_offset(((6 as i32)) as isize); attr_data = __nv; __nv };
            { let __old = attr_data; let __nv = __old.wrapping_offset(((3 as i32)) as isize); attr_data = __nv; __nv };
            ((*((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset((list_idx) as isize))).op_class = (*(attr_data));
            { let __old = attr_data; let __nv = (__old).wrapping_offset(1); attr_data = __nv; __old };
            ((*((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset((list_idx) as isize))).chan = (*(attr_data));
            { let __old = list_idx; let __nv = (__old).wrapping_add(1); list_idx = __nv; __old };
            break '__kf_loop_1;
        }
    }
    (*(dfs_info)).num_ap_info = list_idx;
}

// source line 1308
unsafe extern "C" fn p2p_validate_ap_assist_params(mut pdev: *mut wlan_objmgr_pdev, mut dfs_info: *mut p2p_ap_assist_dfs_group_info, mut req_freq: u32) -> u8 {
    let mut freq: u32 = 0 as u32;
    let mut idx: u8 = 0 as u8;
    let mut valid_idx: u8 = 0 as u8;
    let mut valid_cnt: u8 = 0 as u8;
    let mut ap_info: *mut p2p_ap_assist_dfs_ap_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_ap_assist_dfs_ap_info);
    '__lbl_clear_ap_info: {
        if (!(!(pdev).is_null())) {
            return (0 as u8);
        }
        if (((((!((*(dfs_info)).extn_cap_attr_found))) || ((!((*(dfs_info)).wlan_ap_info_attr_found))))) || ((!(((*(dfs_info)).num_ap_info) != 0)))) {
            return (0 as u8);
        }
        if ((((((*(dfs_info)).is_dfs_owner) as i32)) != 0) || ((!(wlan_reg_is_dfs_for_freq(pdev, req_freq))))) {
            break '__lbl_clear_ap_info;
        }
        {
            { { let __v: u8 = (0 as u8); idx = __v; __v }; { let __v: u8 = (0 as u8); valid_cnt = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as i32)) < ((((*(dfs_info)).num_ap_info) as i32)))) { break '__kf_loop_1; }
                ap_info = (((((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset((idx) as isize))) as *mut p2p_ap_assist_dfs_ap_info);
                if wlan_reg_is_6ghz_op_class(pdev, (*(ap_info)).op_class) {
                    continue '__kf_loop_1;
                }
                freq = wlan_reg_legacy_chan_to_freq(pdev, (*(ap_info)).chan);
                if ((freq) != (req_freq)) {
                    continue '__kf_loop_1;
                }
                if (((((((qdf_is_macaddr_zero((((((&raw mut (*(ap_info)).ap_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_broadcast((((((&raw mut (*(ap_info)).ap_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0))) || (((((((*((((((((&raw mut ((*(ap_info)).ap_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)))) as i32)) & ((1 as i32)))) != 0)) {
                    continue '__kf_loop_1;
                }
                (*(ap_info)).is_valid = ((1 as i32)) != 0;
                { let __old = valid_cnt; let __nv = (__old).wrapping_add(1); valid_cnt = __nv; __old };
            }
        }
        if (!((valid_cnt) != 0)) {
            break '__lbl_clear_ap_info;
        }
        {
            { { let __v: u8 = (0 as u8); idx = __v; __v }; { let __v: u8 = (0 as u8); valid_idx = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as i32)) < ((((*(dfs_info)).num_ap_info) as i32)))) { break '__kf_loop_2; }
                if (!(((*((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset((idx) as isize))).is_valid)) {
                    continue '__kf_loop_2;
                }
                if ((((valid_idx) as i32)) != (((idx) as i32))) {
                    qdf_mem_copy((((((((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset((valid_idx) as isize))) as *mut p2p_ap_assist_dfs_ap_info)) as *mut core::ffi::c_void), (((((((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset((idx) as isize))) as *mut p2p_ap_assist_dfs_ap_info)) as *const core::ffi::c_void), (((10u64)) as u32));
                }
                { let __old = valid_idx; let __nv = (__old).wrapping_add(1); valid_idx = __nv; __old };
            }
        }
        qdf_mem_zero((((((((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset((valid_idx) as isize))) as *mut p2p_ap_assist_dfs_ap_info)) as *mut core::ffi::c_void), (((((10u64)).wrapping_mul((((((((*(dfs_info)).num_ap_info) as i32)).wrapping_sub(((valid_cnt) as i32)))) as u64)))) as u32));
        (*(dfs_info)).num_ap_info = valid_cnt;
        (*(dfs_info)).is_valid_ap_assist = ((1 as i32)) != 0;
        return valid_cnt;
    } // label: clear_ap_info
    qdf_mem_zero((((((((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset(((0 as i32)) as isize))) as *mut p2p_ap_assist_dfs_ap_info)) as *mut core::ffi::c_void), (((((10u64)).wrapping_mul((((*(dfs_info)).num_ap_info) as u64)))) as u32));
    return (0 as u8);
    0 as u8
}

// source line 1378
unsafe extern "C" fn p2p_parse_p2p2_ie(mut ie: *const u8, mut ie_len: u16, mut is_connected: bool, mut dfs_info: *mut p2p_ap_assist_dfs_group_info) -> u32 {
    let mut vendor_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut p2p2_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut attr: u16 = 0 as u16;
    let mut rem_len: u16 = 0 as u16;
    let mut attr_len: u16 = 0 as u16;
    let mut min_attr_len: u8 = 0 as u8;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                min_attr_len = (((3 as i32)) as u8);
                if (!(!(dfs_info).is_null())) {
                    return (((4 as i32)) as u32);
                }
                qdf_mem_zero(((dfs_info) as *mut core::ffi::c_void), (((107u64)) as u32));
                vendor_ie = p2p_get_p2p2_ie_ptr(ie, ie_len);
                if (!(!(vendor_ie).is_null())) {
                    return (0 as u32);
                }
                rem_len = (((*(vendor_ie).wrapping_offset(((1 as i32)) as isize))) as u16);
                if ((((rem_len) as i32)) < ((6 as i32))) {
                    qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid IE len %d\0".as_ptr()) as *const u8), ((b"p2p_parse_p2p2_ie\0".as_ptr()) as *const u8), ((rem_len) as i32));
                    return (((4 as i32)) as u32);
                }
                p2p2_ie = (vendor_ie).wrapping_offset(((6 as i32)) as isize);
                { let __old = rem_len; let __nv = __old.wrapping_sub((((4 as i32)) as u16)); rem_len = __nv; __nv };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(((((rem_len) as i32)) >= (((min_attr_len) as i32))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                attr = (((*(p2p2_ie).wrapping_offset(((0 as i32)) as isize))) as u16);
                attr_len = (((((((*(((((p2p2_ie).wrapping_offset(((1 as i32)) as isize))) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(((((p2p2_ie).wrapping_offset(((1 as i32)) as isize))) as *const u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
                if (!((attr_len) != 0)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                match ((((attr) as i32)) as i128) {
                    29 => '__kf_sw_1: {
                        p2p_parse_p2p2_ext_cap_attr(p2p2_ie, rem_len, dfs_info);
                        break '__kf_sw_1;
                    },
                    30 => '__kf_sw_1: {
                        p2p_parse_p2p2_wlan_ap_info_attr(p2p2_ie, rem_len, is_connected, dfs_info);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        break '__kf_sw_1;
                    },
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next_attr
            2 => {
                { let __old = p2p2_ie; let __nv = __old.wrapping_offset((((((min_attr_len) as i32)).wrapping_add(((attr_len) as i32)))) as isize); p2p2_ie = __nv; __nv };
                { let __old = rem_len; let __nv = __old.wrapping_sub(((((((min_attr_len) as i32)).wrapping_add(((attr_len) as i32)))) as u16)); rem_len = __nv; __nv };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                return (0 as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 1431
unsafe extern "C" fn p2p_validate_peer_ap_assist_dfs_params(mut p2p_vdev_obj: *mut p2p_vdev_priv_obj, mut peer_dfs_info: *mut p2p_ap_assist_dfs_group_info) -> u32 {
    let mut idx: u8 = 0 as u8;
    let mut self_ap_info: *mut p2p_ap_assist_dfs_ap_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_ap_assist_dfs_ap_info);
    let mut peer_ap_info: *mut p2p_ap_assist_dfs_ap_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_ap_assist_dfs_ap_info);
    if (!((*(peer_dfs_info)).is_valid_ap_assist)) {
        return (((16 as i32)) as u32);
    }
    self_ap_info = (((((((&raw mut ((*(p2p_vdev_obj)).ap_assist_dfs).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset(((0 as i32)) as isize))) as *mut p2p_ap_assist_dfs_ap_info);
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < ((((*(peer_dfs_info)).num_ap_info) as i32)))) { break '__kf_loop_1; }
            peer_ap_info = (((((((&raw mut (*(peer_dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset((idx) as isize))) as *mut p2p_ap_assist_dfs_ap_info);
            if (((((((*((((&raw mut (*(peer_dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset((idx) as isize))).is_connected) as i32)) != 0) || ((((qdf_is_macaddr_equal((((((&raw mut (*(peer_ap_info)).ap_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(self_ap_info)).ap_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
                return (0 as u32);
            }
        }
    }
    return (((16 as i32)) as u32);
}

// source line 1453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_extract_ap_assist_dfs_params(mut vdev: *mut wlan_objmgr_vdev, mut ie: *const u8, mut ie_len: u16, mut is_connected: bool, mut freq: u32, mut is_self: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut dfs_info: *mut p2p_ap_assist_dfs_group_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_ap_assist_dfs_group_info);
    let mut peer_info: p2p_ap_assist_dfs_group_info = core::mem::zeroed::<p2p_ap_assist_dfs_group_info>();
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    if is_self {
        dfs_info = (((&raw mut (*(p2p_vdev_obj)).ap_assist_dfs)) as *mut p2p_ap_assist_dfs_group_info);
        is_connected = ((1 as i32)) != 0;
        status = p2p_parse_p2p2_ie(ie, ie_len, is_connected, dfs_info);
        p2p_validate_ap_assist_params(pdev, dfs_info, freq);
    } else {
        dfs_info = (((&raw mut (peer_info))) as *mut p2p_ap_assist_dfs_group_info);
        status = p2p_parse_p2p2_ie(ie, ie_len, is_connected, dfs_info);
        p2p_validate_ap_assist_params(pdev, dfs_info, freq);
        status = p2p_validate_peer_ap_assist_dfs_params(p2p_vdev_obj, (((&raw mut (peer_info))) as *mut p2p_ap_assist_dfs_group_info));
    }
    return status;
}

// source line 1501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_get_ap_assist_dfs_params(mut vdev: *mut wlan_objmgr_vdev, mut is_dfs_owner: *mut bool, mut is_valid_ap_assist: *mut bool, mut is_usr_restrict_csa: *mut bool, mut ap_bssid: *mut qdf_mac_addr, mut opclass: *mut u8, mut chan: *mut u8) -> u32 {
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut dfs_info: *mut p2p_ap_assist_dfs_group_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_ap_assist_dfs_group_info);
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    dfs_info = (((&raw mut (*(p2p_vdev_obj)).ap_assist_dfs)) as *mut p2p_ap_assist_dfs_group_info);
    if !(is_dfs_owner).is_null() {
        (*(is_dfs_owner)) = (*(dfs_info)).is_dfs_owner;
    }
    if !(is_valid_ap_assist).is_null() {
        (*(is_valid_ap_assist)) = (*(dfs_info)).is_valid_ap_assist;
    }
    if !(is_usr_restrict_csa).is_null() {
        (*(is_usr_restrict_csa)) = (*(dfs_info)).is_user_restrict_csa;
    }
    if !(ap_bssid).is_null() {
        qdf_copy_macaddr(ap_bssid, (((((&raw mut ((*((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset(((0 as i32)) as isize))).ap_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    }
    if !(opclass).is_null() {
        (*(opclass)) = ((*((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset(((0 as i32)) as isize))).op_class;
    }
    if !(chan).is_null() {
        (*(chan)) = ((*((((&raw mut (*(dfs_info)).ap_info)) as *mut p2p_ap_assist_dfs_ap_info)).wrapping_offset(((0 as i32)) as isize))).chan;
    }
    return (0 as u32);
}

// source line 1539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_force_restrict_dfs_go_csa(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) -> u32 {
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((((3 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
    if (!(!(p2p_vdev_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    ((*(p2p_vdev_obj)).ap_assist_dfs).is_user_restrict_csa = val;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"P2P force restrict %d\0".as_ptr()) as *const u8), ((val) as i32));
    return (0 as u32);
}

// source line 1557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_check_oui_and_force_1x1(mut assoc_ie: *mut u8, mut assoc_ie_len: u32) -> bool {
    let mut pos: *const u8 = p2p_parse_assoc_ie_for_device_info(((assoc_ie) as *const u8), assoc_ie_len);
    if (!(!(pos).is_null())) {
        return ((0 as i32)) != 0;
    }
    { let __old = pos; let __nv = __old.wrapping_offset(((9 as i32)) as isize); pos = __nv; __nv };
    if (!((qdf_mem_cmp(((pos) as *const core::ffi::c_void), ((b"\x00P\xef\xbf\xbd\x04\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_lo_stop(mut lo_stop_event: *mut p2p_lo_stop_event) -> u32 {
    let mut lo_evt: *mut p2p_lo_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_lo_event);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut start_param: *mut p2p_start_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_start_param);
    if (!(!(lo_stop_event).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid lo stop event\0".as_ptr()) as *const u8), ((b"p2p_process_lo_stop\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    lo_evt = (*(lo_stop_event)).lo_event;
    if (!(!(lo_evt).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid lo event\0".as_ptr()) as *const u8), ((b"p2p_process_lo_stop\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = (*(lo_stop_event)).p2p_soc_obj;
    __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev_id %d, reason %d\0".as_ptr()) as *const u8), (*(lo_evt)).vdev_id, (*(lo_evt)).reason_code);
    if (((!(!(p2p_soc_obj).is_null()))) || ((!(!((*(p2p_soc_obj)).start_param).is_null())))) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid p2p soc object or start parameters\0".as_ptr()) as *const u8), ((b"p2p_process_lo_stop\0".as_ptr()) as *const u8));
        __qdf_mem_free(((lo_evt) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    start_param = (*(p2p_soc_obj)).start_param;
    if ((*(start_param)).lo_event_cb).is_some() {
        (((*(start_param)).lo_event_cb).unwrap_unchecked())((*(start_param)).lo_event_cb_data, lo_evt);
    } else {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid p2p soc obj or hdd lo event callback\0".as_ptr()) as *const u8), ((b"p2p_process_lo_stop\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((lo_evt) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_process_noa(mut noa_event: *mut p2p_noa_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut noa_info: *mut p2p_noa_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_noa_info);
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mode: u32 = 0 as u32;
    '__lbl_fail: {
        status = (0 as u32);
        if (!(!(noa_event).is_null())) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid noa event\0".as_ptr()) as *const u8), ((b"p2p_process_noa\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        noa_info = (*(noa_event)).noa_info;
        p2p_soc_obj = (*(noa_event)).p2p_soc_obj;
        psoc = (*(p2p_soc_obj)).soc;
        __qdf_trace_noop((((78 as i32)) as u32), ((b"psoc:%pK, index:%d, opps_ps:%d, ct_window:%d, num_desc:%d, vdev_id:%d\0".as_ptr()) as *const u8), psoc, (*(noa_info)).index, (*(noa_info)).opps_ps, (*(noa_info)).ct_window, (*(noa_info)).num_desc, (*(noa_info)).vdev_id);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(noa_info)).vdev_id) as u8), (((15 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev obj is NULL\0".as_ptr()) as *const u8), ((b"p2p_process_noa\0".as_ptr()) as *const u8));
            __qdf_mem_free((((*(noa_event)).noa_info) as *mut core::ffi::c_void));
            return (((4 as i32)) as u32);
        }
        mode = wlan_vdev_mlme_get_opmode(vdev);
        __qdf_trace_noop((((78 as i32)) as u32), ((b"vdev mode:%d\0".as_ptr()) as *const u8), mode);
        if ((mode) != ((((3 as i32)) as u32))) {
            qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid p2p vdev mode:%d\0".as_ptr()) as *const u8), ((b"p2p_process_noa\0".as_ptr()) as *const u8), mode);
            status = (((4 as i32)) as u32);
            break '__lbl_fail;
        }
        p2p_send_noa_to_pe(noa_info);
        p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
        if (!(!((*(p2p_vdev_obj)).noa_info).is_null())) {
            (*(p2p_vdev_obj)).noa_info = ((__qdf_mem_malloc((84u64), ((b"p2p_process_noa\0".as_ptr()) as *const u8), (((1674 as i32)) as u32))) as *mut p2p_noa_info);
            if (!(!((*(p2p_vdev_obj)).noa_info).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_fail;
            }
        }
        qdf_mem_copy((((*(p2p_vdev_obj)).noa_info) as *mut core::ffi::c_void), ((noa_info) as *const core::ffi::c_void), (((84u64)) as u32));
    } // label: fail
    __qdf_mem_free((((*(noa_event)).noa_info) as *mut core::ffi::c_void));
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1689
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_peer_authorized(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut u8) {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut pdev_id: u8 = 0 as u8;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%pK\0".as_ptr()) as *const u8), ((b"p2p_peer_authorized\0".as_ptr()) as *const u8), vdev);
        return;
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc:%pK\0".as_ptr()) as *const u8), ((b"p2p_peer_authorized\0".as_ptr()) as *const u8), psoc);
        return;
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev));
    peer = wlan_objmgr_get_peer(psoc, pdev_id, ((mac_addr) as *const u8), (((15 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return;
    }
    status = process_peer_for_noa(vdev, psoc, peer);
    wlan_objmgr_peer_release_ref(peer, (((15 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        return;
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"peer is authorized\0".as_ptr()) as *const u8));
}

// source line 1720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_status_update(mut p2p_soc_obj: *mut p2p_soc_priv_obj, mut status: u32) {
    (*(p2p_soc_obj)).connection_status = status;
}

// source line 1727
unsafe extern "C" fn get_p2p_soc_obj_by_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut p2p_soc_priv_obj {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut soc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev context passed is NULL\0".as_ptr()) as *const u8), ((b"get_p2p_soc_obj_by_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    }
    soc = wlan_vdev_get_psoc(vdev);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc context is NULL\0".as_ptr()) as *const u8), ((b"get_p2p_soc_obj_by_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(soc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P soc context is NULL\0".as_ptr()) as *const u8), ((b"get_p2p_soc_obj_by_vdev\0".as_ptr()) as *const u8));
    }
    return p2p_soc_obj;
}

// source line 1751
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_status_scan(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut mode: u32 = 0 as u32;
    p2p_soc_obj = get_p2p_soc_obj_by_vdev(vdev);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P soc context is NULL\0".as_ptr()) as *const u8), ((b"p2p_status_scan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((mode) != ((((2 as i32)) as u32)))) && (((mode) != ((((7 as i32)) as u32))))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"this is not P2P CLIENT or DEVICE, mode:%d\0".as_ptr()) as *const u8), mode);
        return (0 as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"connection status:%d\0".as_ptr()) as *const u8), (*(p2p_soc_obj)).connection_status);
    match (((*(p2p_soc_obj)).connection_status) as i128) {
        2 | 1 => '__kf_sw_1: {
            p2p_status_update(p2p_soc_obj, (((3 as i32)) as u32));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"[P2P State] Changing state from Go nego completed to Connection is started\0".as_ptr()) as *const u8));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"P2P Scanning is started for 8way Handshake\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            p2p_status_update(p2p_soc_obj, (((7 as i32)) as u32));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"[P2P State] Changing state from Disconnected state to Connection is started\0".as_ptr()) as *const u8));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"P2P Scanning is started for 4way Handshake\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 1792
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_status_connect(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut mode: u32 = 0 as u32;
    p2p_soc_obj = get_p2p_soc_obj_by_vdev(vdev);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P soc context is NULL\0".as_ptr()) as *const u8), ((b"p2p_status_connect\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((mode) != ((((2 as i32)) as u32))) {
        return (0 as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"connection status:%d\0".as_ptr()) as *const u8), (*(p2p_soc_obj)).connection_status);
    let __kf_sw_s_1: usize = match (((*(p2p_soc_obj)).connection_status) as i128) {
        3 => 0,
        6 => 1,
        7 => 2,
        _ => 3,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            p2p_status_update(p2p_soc_obj, (((5 as i32)) as u32));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"[P2P State] Changing state from Connecting state to Connected State for 8-way Handshake\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"No scan before 4-way handshake\0".as_ptr()) as *const u8));
        }
        if __kf_sw_s_1 <= 2 {
            p2p_status_update(p2p_soc_obj, (((8 as i32)) as u32));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"[P2P State] Changing state from Connecting state to P2P Client Connection Completed\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            break '__kf_sw_1;
        }
    }
    return (0 as u32);
}

// source line 1833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_status_disconnect(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut mode: u32 = 0 as u32;
    p2p_soc_obj = get_p2p_soc_obj_by_vdev(vdev);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P soc context is NULL\0".as_ptr()) as *const u8), ((b"p2p_status_disconnect\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((mode) != ((((2 as i32)) as u32))) {
        return (0 as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"connection status:%d\0".as_ptr()) as *const u8), (*(p2p_soc_obj)).connection_status);
    match (((*(p2p_soc_obj)).connection_status) as i128) {
        5 => '__kf_sw_1: {
            p2p_status_update(p2p_soc_obj, (((6 as i32)) as u32));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"[P2P State] 8 way Handshake completed and moved to disconnected state\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            p2p_status_update(p2p_soc_obj, (0 as u32));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"[P2P State] P2P Client is removed and moved to inactive state\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 1866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_status_start_bss(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut mode: u32 = 0 as u32;
    p2p_soc_obj = get_p2p_soc_obj_by_vdev(vdev);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P soc context is NULL\0".as_ptr()) as *const u8), ((b"p2p_status_start_bss\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((mode) != ((((3 as i32)) as u32))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"this is not P2P GO, mode:%d\0".as_ptr()) as *const u8), mode);
        return (0 as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"connection status:%d\0".as_ptr()) as *const u8), (*(p2p_soc_obj)).connection_status);
    match (((*(p2p_soc_obj)).connection_status) as i128) {
        2 => '__kf_sw_1: {
            p2p_status_update(p2p_soc_obj, (((4 as i32)) as u32));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"[P2P State] From Go nego completed to Non-autonomous Group started\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            p2p_status_update(p2p_soc_obj, (((4 as i32)) as u32));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"[P2P State] From Inactive to Autonomous Group started\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 1902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_status_stop_bss(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut mode: u32 = 0 as u32;
    p2p_soc_obj = get_p2p_soc_obj_by_vdev(vdev);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P soc context is NULL\0".as_ptr()) as *const u8), ((b"p2p_status_stop_bss\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((mode) != ((((3 as i32)) as u32))) {
        __qdf_trace_noop((((78 as i32)) as u32), ((b"this is not P2P GO, mode:%d\0".as_ptr()) as *const u8), mode);
        return (0 as u32);
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"connection status:%d\0".as_ptr()) as *const u8), (*(p2p_soc_obj)).connection_status);
    if (((*(p2p_soc_obj)).connection_status) == ((((4 as i32)) as u32))) {
        p2p_status_update(p2p_soc_obj, (0 as u32));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"[P2P State] From GO completed to Inactive state GO got removed\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 1931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_check_and_force_scc_go_plus_go(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut go_count: i32 = (0 as i32);
    let mut existing_chan_freq: u32 = 0 as u32;
    let mut chan_freq: u32 = 0 as u32;
    let mut existing_ch_width: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    let mut existing_vdev_id: u8 = (((255 as i32)) as u8);
    let mut vdev_id: u8 = 0 as u8;
    let mut existing_vdev_mode: u32 = (((8 as i32)) as u32);
    let mut go_force_scc: bool = ((0 as i32)) != 0;
    go_count = ((policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as i32);
    go_force_scc = policy_mgr_go_scc_enforced(psoc);
    if ((((go_count) > ((1 as i32)))) && ((((go_force_scc) as i32)) != 0)) {
        vdev_id = wlan_vdev_get_id(vdev);
        chan_freq = wlan_get_operation_chan_freq(vdev);
        ch_width = (*(((*(vdev)).vdev_mlme).bss_chan)).ch_width;
        __qdf_trace_noop((((78 as i32)) as u32), ((b"Current vdev_id %d, chan_freq %d and ch_width %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), chan_freq, ch_width);
        existing_vdev_id = policy_mgr_fetch_existing_con_info(psoc, vdev_id, chan_freq, (((&raw mut (existing_vdev_mode))) as *mut u32), (((&raw mut (existing_chan_freq))) as *mut u32), (((&raw mut (existing_ch_width))) as *mut u32));
        __qdf_trace_noop((((78 as i32)) as u32), ((b"Existing vdev_id %d, chan_freq %d and ch_width %d\0".as_ptr()) as *const u8), ((existing_vdev_id) as i32), existing_chan_freq, existing_ch_width);
        if ((((existing_vdev_id) as i32)) == ((255 as i32))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"force scc not required\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        if ((existing_vdev_mode) == ((((3 as i32)) as u32))) {
            policy_mgr_process_forcescc_for_go(psoc, existing_vdev_id, chan_freq, ch_width, (((3 as i32)) as u32));
            __qdf_trace_noop((((78 as i32)) as u32), ((b"CSA for vdev_id %d\0".as_ptr()) as *const u8), ((existing_vdev_id) as i32));
        }
    }
    return (0 as u32);
}

// source line 2002
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_fw_support_ap_assist_dfs_group(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut tgt_if_handle: *mut target_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_if_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    wmi_handle = target_psoc_get_wmi_hdl(tgt_if_handle);
    if (!(!(wmi_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((323 as i32)) as u32));
}

// source line 2019
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_validate_ap_assist_dfs_group(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    if (!(p2p_is_vdev_wfd_r2_mode(vdev))) {
        return (0 as u32);
    }
    match ((wlan_vdev_mlme_get_opmode(vdev)) as i128) {
        3 => '__kf_sw_1: {
            return p2p_check_ap_assist_dfs_group_go_with_csa(vdev);
        },
        2 => '__kf_sw_1: {
            return p2p_check_ap_assist_dfs_group_cli(vdev);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 2037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_check_ap_assist_dfs_group_go_with_csa(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pcl: policy_mgr_pcl_list = { let mut __init: policy_mgr_pcl_list = core::mem::zeroed();
__init };
    let mut con_mode: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    status = p2p_check_ap_assist_dfs_group_go(vdev);
    if (((0 as u32)) == (status)) {
        return status;
    }
    con_mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, (((3 as i32)) as u32), (((255 as i32)) as u8));
    status = policy_mgr_get_pcl_for_vdev_id(psoc, con_mode, (((&raw mut (pcl).pcl_list)) as *mut u32), (((&raw mut (pcl).pcl_len)) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((102 as u64)) as u32), wlan_vdev_get_id(vdev));
    return policy_mgr_change_sap_channel_with_csa(psoc, wlan_vdev_get_id(vdev), (*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (((9 as i32)) as u32), ((1 as i32)) != 0);
}

// source line 2061
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_check_ap_assist_dfs_group_go(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ap_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut cur_freq: u32 = 0 as u32;
    let mut conc_vdev_freq: u32 = 0 as u32;
    let mut conc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut is_dfs_owner: bool = false;
    let mut is_valid_ap_assist: bool = false;
    let mut is_usr_restrict_csa: bool = false;
    let mut chan: u8 = 0 as u8;
    '__lbl_exit: {
        pdev = wlan_vdev_get_pdev(vdev);
        is_dfs_owner = ((0 as i32)) != 0;
        is_valid_ap_assist = ((0 as i32)) != 0;
        is_usr_restrict_csa = ((0 as i32)) != 0;
        chan = (0 as u8);
        if (!(!(pdev).is_null())) {
            return (((4 as i32)) as u32);
        }
        p2p_get_ap_assist_dfs_params(vdev, (((&raw mut (is_dfs_owner))) as *mut bool), (((&raw mut (is_valid_ap_assist))) as *mut bool), (((&raw mut (is_usr_restrict_csa))) as *mut bool), (((&raw mut (ap_bssid))) as *mut qdf_mac_addr), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (((&raw mut (chan))) as *mut u8));
        if is_dfs_owner {
            return (0 as u32);
        }
        if (!(is_valid_ap_assist)) {
            return (((4 as i32)) as u32);
        }
        if is_usr_restrict_csa {
            return (0 as u32);
        }
        if ((wlan_vdev_mlme_is_init_state(vdev)) == ((0 as u32))) {
            cur_freq = wlan_reg_legacy_chan_to_freq(pdev, chan);
        } else {
            cur_freq = wlan_get_operation_chan_freq(vdev);
            if (!(wlan_reg_is_dfs_for_freq(pdev, cur_freq))) {
                return (0 as u32);
            }
        }
        psoc = wlan_pdev_get_psoc(pdev);
        peer = wlan_objmgr_get_peer_by_mac(psoc, (((((((&raw mut (ap_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((15 as i32)) as u32));
        if (!(!(peer).is_null())) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"No entity with MAC %pM\0".as_ptr()) as *const u8), (((((((&raw mut (ap_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            return (((16 as i32)) as u32);
        }
        if ((wlan_peer_get_peer_type(peer)) == ((((1 as i32)) as u32))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"Invalid peer type\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_exit;
        }
        conc_vdev = wlan_peer_get_vdev(peer);
        if ((wlan_vdev_mlme_get_opmode(conc_vdev)) != ((0 as u32))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"Conc VDEV is not STA\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_exit;
        }
        conc_vdev_freq = wlan_get_operation_chan_freq(conc_vdev);
        if ((conc_vdev_freq) != (cur_freq)) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"Conc VDEV freq %d, GO freq %d\0".as_ptr()) as *const u8), conc_vdev_freq, cur_freq);
            status = (((16 as i32)) as u32);
            break '__lbl_exit;
        }
        status = (0 as u32);
    } // label: exit
    wlan_objmgr_peer_release_ref(peer, (((15 as i32)) as u32));
    return status;
    0 as u32
}

// source line 2137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_check_ap_assist_dfs_group_cli(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut conc_scc_sta_present: bool = false;
    let mut is_dfs_owner: bool = false;
    let mut is_valid_ap_assist: bool = false;
    let mut params: p2p_ap_assist_dfs_group_params = core::mem::zeroed::<p2p_ap_assist_dfs_group_params>();
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut sta_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut ops: *mut wlan_lmac_if_p2p_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_p2p_tx_ops);
    let mut cur_freq: u32 = 0 as u32;
    let mut freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut idx: u8 = 0 as u8;
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    '__lbl_update_lim: {
        conc_scc_sta_present = ((0 as i32)) != 0;
        is_dfs_owner = ((0 as i32)) != 0;
        is_valid_ap_assist = ((0 as i32)) != 0;
        pdev = wlan_vdev_get_pdev(vdev);
        cur_freq = (0 as u32);
        freq_list = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        if (!(!(pdev).is_null())) {
            return (((4 as i32)) as u32);
        }
        psoc = wlan_pdev_get_psoc(pdev);
        cur_freq = wlan_get_operation_chan_freq(vdev);
        if (!(wlan_reg_is_dfs_for_freq(pdev, cur_freq))) {
            conc_scc_sta_present = ((1 as i32)) != 0;
            status = (0 as u32);
            break '__lbl_update_lim;
        }
        p2p_get_ap_assist_dfs_params(vdev, (((&raw mut (is_dfs_owner))) as *mut bool), (((&raw mut (is_valid_ap_assist))) as *mut bool), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (((&raw mut (params).bssid)) as *mut qdf_mac_addr), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
        if is_dfs_owner {
            return (0 as u32);
        }
        if (!(is_valid_ap_assist)) {
            return (((4 as i32)) as u32);
        }
        ops = (((&raw mut (*(((*(psoc)).soc_cb).tx_ops)).p2p)) as *mut wlan_lmac_if_p2p_tx_ops);
        if (!(((*(ops)).send_ap_assist_dfs_group_params).is_some())) {
            return (((4 as i32)) as u32);
        }
        policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32));
        {
            idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((idx) as isize))) != 0)) {
                    break '__kf_loop_1;
                }
                if (((*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((idx) as isize))) != (cur_freq)) {
                    continue '__kf_loop_1;
                }
                sta_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((idx) as isize)), (((15 as i32)) as u32));
                if (!(!(sta_vdev).is_null())) {
                    continue '__kf_loop_1;
                }
                if ((wlan_vdev_is_up_active_state(sta_vdev)) != ((0 as u32))) {
                    wlan_objmgr_vdev_release_ref(sta_vdev, (((15 as i32)) as u32));
                    continue '__kf_loop_1;
                }
                wlan_objmgr_vdev_release_ref(sta_vdev, (((15 as i32)) as u32));
                conc_scc_sta_present = ((1 as i32)) != 0;
                qdf_zero_macaddr((((&raw mut (params).bssid)) as *mut qdf_mac_addr));
                break '__kf_loop_1;
            }
        }
        (params).vdev_id = wlan_vdev_get_id(vdev);
        qdf_zero_macaddr((((&raw mut (params).non_tx_bssid)) as *mut qdf_mac_addr));
        status = (((*(ops)).send_ap_assist_dfs_group_params).unwrap_unchecked())(psoc, (((&raw mut (params))) as *mut p2p_ap_assist_dfs_group_params));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"Failed to send assisted AP params %d\0".as_ptr()) as *const u8), status);
        }
    } // label: update_lim
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (((*(p2p_soc_obj)).p2p_cb).ap_assist_dfs_group_fw_monitor_update).is_some() {
        ((((*(p2p_soc_obj)).p2p_cb).ap_assist_dfs_group_fw_monitor_update).unwrap_unchecked())(wlan_vdev_get_id(vdev), (!(conc_scc_sta_present)));
    }
    return status;
    0 as u32
}

// source line 2231
unsafe extern "C" fn p2p_is_sta_vdev_for_p2p_device_supp_by_fw(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (wlan_psoc_nif_fw_ext2_cap_get(psoc, (((4096 as i32)) as u32))) != 0;
}

// source line 2237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_get_sta_vdev_for_p2p_dev_cap(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (((((p2p_is_sta_vdev_for_p2p_device_supp_by_fw(psoc)) as i32)) != 0) && ((((cfg_p2p_get_sta_vdev_for_p2p_dev_cap(psoc)) as i32)) != 0));
}

// source line 2243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_get_sta_vdev_for_p2p_dev_upon_vdev_exhaust_cap(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (((((p2p_is_sta_vdev_for_p2p_device_supp_by_fw(psoc)) as i32)) != 0) && ((((cfg_p2p_get_sta_vdev_for_p2p_dev_upon_vdev_exhaust_cap(psoc)) as i32)) != 0));
}

// source line 2251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_set_sta_vdev_for_p2p_dev_operations(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc context is NULL\0".as_ptr()) as *const u8), ((b"p2p_set_sta_vdev_for_p2p_dev_operations\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((78 as i32)) as u32), ((b"sta_vdev_for_p2p_dev_operations :%d\0".as_ptr()) as *const u8), ((val) as i32));
    (*(p2p_soc_obj)).sta_vdev_for_p2p_dev_operations = val;
}

// source line 2268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_is_sta_vdev_usage_allowed_for_p2p_dev(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc context is NULL\0".as_ptr()) as *const u8), ((b"p2p_is_sta_vdev_usage_allowed_for_p2p_dev\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(p2p_soc_obj)).sta_vdev_for_p2p_dev_operations;
}

// source line 2283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_psoc_priv_set_sta_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc context is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_priv_set_sta_vdev_id\0".as_ptr()) as *const u8));
        return;
    }
    (*(p2p_soc_obj)).sta_vdev_id = ((vdev_id) as u32);
}

// source line 2298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_psoc_priv_get_sta_vdev_id(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc context is NULL\0".as_ptr()) as *const u8), ((b"p2p_psoc_priv_get_sta_vdev_id\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    return (((*(p2p_soc_obj)).sta_vdev_id) as u8);
}

// source line 2313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_set_rand_mac_for_p2p_dev(mut soc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut freq: u32, mut rnd_cookie: u64, mut duration: u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mac_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
    let mut status: u32 = (0 as u32);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(soc, p2p_psoc_priv_get_sta_vdev_id(soc), (((15 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"p2p_set_rand_mac_for_p2p_dev\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_mlme_get_p2p_device_mac_addr(vdev, (((&raw mut (mac_addr))) as *mut qdf_mac_addr));
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    status = p2p_request_random_mac(soc, vdev_id, (((&raw mut (mac_addr).bytes)) as *mut u8), freq, rnd_cookie, duration);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d failed to set rand mac%pM status: %d\0".as_ptr()) as *const u8), ((b"p2p_set_rand_mac_for_p2p_dev\0".as_ptr()) as *const u8), vdev_id, (((&raw mut (mac_addr).bytes)) as *mut u8), status);
    }
    return status;
}

// source line 2341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_is_p2p_go_noa_in_progress(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut p2p_vdev_obj: *mut p2p_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_vdev_priv_obj);
    let mut noa_in_prog: bool = false;
    let mut index: u8 = 0 as u8;
    '__lbl_end: {
        noa_in_prog = ((0 as i32)) != 0;
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((15 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"Invalid vdev\0".as_ptr()) as *const u8));
            return noa_in_prog;
        }
        p2p_vdev_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((5 as i32)) as u32))) as *mut p2p_vdev_priv_obj);
        if (((!(!(p2p_vdev_obj).is_null()))) || ((!(!((*(p2p_vdev_obj)).noa_info).is_null())))) {
            __qdf_trace_noop((((78 as i32)) as u32), ((b"null noa info\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        {
            index = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((((index) as u32)) < ((*((*(p2p_vdev_obj)).noa_info)).num_desc))) { break '__kf_loop_1; }
                if ((((*((((&raw mut (*((*(p2p_vdev_obj)).noa_info)).noa_desc)) as *mut noa_descriptor)).wrapping_offset((index) as isize))).type_count) == ((((1 as i32)) as u32))) {
                    noa_in_prog = ((1 as i32)) != 0;
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
    return noa_in_prog;
    false
}

