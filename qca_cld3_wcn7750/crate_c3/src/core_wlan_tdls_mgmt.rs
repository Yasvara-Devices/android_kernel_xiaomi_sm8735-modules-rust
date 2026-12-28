// ===========================================================================
// LAYER 1: Module Core Logic — wlan_tdls_mgmt
// Source: qcom/opensource/wlan/qcacld-3.0/components/tdls/core/src/wlan_tdls_mgmt.c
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
    pub static mut tdls_action_frames_type: [*const u8; 11] = unsafe { { let mut __init: [*const u8; 11] = core::mem::zeroed();
__init[0] = ((b"TDLS Setup Request\0".as_ptr()) as *const u8);
__init[1] = ((b"TDLS Setup Response\0".as_ptr()) as *const u8);
__init[2] = ((b"TDLS Setup Confirm\0".as_ptr()) as *const u8);
__init[3] = ((b"TDLS Teardown\0".as_ptr()) as *const u8);
__init[4] = ((b"TDLS Peer Traffic Indication\0".as_ptr()) as *const u8);
__init[5] = ((b"TDLS Channel Switch Request\0".as_ptr()) as *const u8);
__init[6] = ((b"TDLS Channel Switch Response\0".as_ptr()) as *const u8);
__init[7] = ((b"TDLS Peer PSM Request\0".as_ptr()) as *const u8);
__init[8] = ((b"TDLS Peer PSM Response\0".as_ptr()) as *const u8);
__init[9] = ((b"TDLS Peer Traffic Response\0".as_ptr()) as *const u8);
__init[10] = ((b"TDLS Discovery Request\0".as_ptr()) as *const u8);
__init } };
}
use __globals::tdls_action_frames_type;

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_rssi(mut vdev: *mut wlan_objmgr_vdev, mut mac: *mut u8, mut rssi: i8) -> u32 {
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    if (((!(!(vdev).is_null()))) || ((!(!(mac).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: null pointer\0".as_ptr()) as *const u8), ((b"tdls_set_rssi\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((0 as u32), ((b"rssi %d, peer %pM\0".as_ptr()) as *const u8), ((rssi) as i32), mac);
    tdls_vdev = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((10 as i32)) as u32))) as *mut tdls_vdev_priv_obj);
    if (!(!(tdls_vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: null tdls vdev\0".as_ptr()) as *const u8), ((b"tdls_set_rssi\0".as_ptr()) as *const u8));
        return (((14 as i32)) as u32);
    }
    curr_peer = tdls_find_peer(tdls_vdev, ((mac) as *const u8));
    if (!(!(curr_peer).is_null())) {
        __qdf_trace_noop((0 as u32), ((b"null peer\0".as_ptr()) as *const u8));
        return (((14 as i32)) as u32);
    }
    (*(curr_peer)).rssi = rssi;
    return (0 as u32);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_mlo_get_tdls_link_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev {
    return wlan_mlo_get_tdls_link_vdev(vdev);
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_remain_links_unforce(mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mlo_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: i32 = 0 as i32;
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            mlo_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (((!(!(mlo_vdev).is_null()))) || (((mlo_vdev) == (vdev)))) {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((0 as u32), ((b"try to set vdev %d to unforce\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(mlo_vdev)) as i32));
            tdls_set_link_unforce(mlo_vdev);
        }
    }
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_mlo_cal_tdls_link_score(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mlo_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut rx_mgmt: *mut tdls_rx_mgmt_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
    let mut score: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut status: u32 = (((16 as i32)) as u32);
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            score = (0 as u32);
            mlo_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (!(!(mlo_vdev).is_null())) {
                continue '__kf_loop_1;
            }
            tdls_vdev = ((wlan_objmgr_vdev_get_comp_private_obj(mlo_vdev, (((10 as i32)) as u32))) as *mut tdls_vdev_priv_obj);
            (*(tdls_vdev)).link_score = (0 as u32);
            rx_mgmt = (*(tdls_vdev)).rx_mgmt;
            if (!(!(rx_mgmt).is_null())) {
                continue '__kf_loop_1;
            }
            match ((wlan_reg_freq_to_band((*(rx_mgmt)).rx_freq)) as i128) {
                0 => '__kf_sw_2: {
                    { let __old = score; let __nv = __old.wrapping_add((((50 as i32)) as u32)); score = __nv; __nv };
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    { let __old = score; let __nv = __old.wrapping_add((((70 as i32)) as u32)); score = __nv; __nv };
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    { let __old = score; let __nv = __old.wrapping_add((((80 as i32)) as u32)); score = __nv; __nv };
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { let __old = score; let __nv = __old.wrapping_add((((40 as i32)) as u32)); score = __nv; __nv };
                    break '__kf_sw_2;
                },
            }
            (*(tdls_vdev)).link_score = score;
            status = (0 as u32);
        }
    }
    return status;
}

// source line 164
unsafe extern "C" fn tdls_check_wait_more(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mlo_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut expect_num: i32 = (0 as i32);
    let mut receive_num: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            mlo_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (!(!(mlo_vdev).is_null())) {
                continue '__kf_loop_1;
            }
            if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
                continue '__kf_loop_1;
            }
            { let __old = expect_num; let __nv = (__old).wrapping_add(1); expect_num = __nv; __old };
            tdls_vdev = ((wlan_objmgr_vdev_get_comp_private_obj(mlo_vdev, (((10 as i32)) as u32))) as *mut tdls_vdev_priv_obj);
            if !((*(tdls_vdev)).rx_mgmt).is_null() {
                { let __old = receive_num; let __nv = (__old).wrapping_add(1); receive_num = __nv; __old };
            }
        }
    }
    if ((expect_num) > (((receive_num).wrapping_add((1 as i32))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_mlo_choice_tdls_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut mlo_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut select_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut score: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            mlo_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (!(!(mlo_vdev).is_null())) {
                continue '__kf_loop_1;
            }
            tdls_vdev = ((wlan_objmgr_vdev_get_comp_private_obj(mlo_vdev, (((10 as i32)) as u32))) as *mut tdls_vdev_priv_obj);
            if ((score) < ((*(tdls_vdev)).link_score)) {
                select_vdev = mlo_vdev;
                score = (*(tdls_vdev)).link_score;
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
            mlo_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (((!(!(mlo_vdev).is_null()))) || (((mlo_vdev) == (select_vdev)))) {
                continue '__kf_loop_2;
            }
            tdls_vdev = ((wlan_objmgr_vdev_get_comp_private_obj(mlo_vdev, (((10 as i32)) as u32))) as *mut tdls_vdev_priv_obj);
            __qdf_mem_free((((*(tdls_vdev)).rx_mgmt) as *mut core::ffi::c_void));
            (*(tdls_vdev)).rx_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
            (*(tdls_vdev)).link_score = (0 as u32);
        }
    }
    return select_vdev;
}

// source line 242
unsafe extern "C" fn tdls_get_correct_vdev(mut tdls_vdev: *mut tdls_vdev_priv_obj, mut rx_mgmt: *mut tdls_rx_mgmt_frame) -> *mut tdls_vdev_priv_obj {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut linkid_ie: *mut tdls_link_identifier = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_link_identifier);
    let mut vdev_id: u8 = 0 as u8;
    let mut ies: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ie_len: u32 = 0 as u32;
    let mut elem_id_param: u8 = (((101 as i32)) as u8);
    if (((!(!(tdls_vdev).is_null()))) || ((!(!(rx_mgmt).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    }
    ies = (((((((&raw mut (*(rx_mgmt)).buf)) as *mut u8)).wrapping_offset(((29 as i32)) as isize))) as *mut u8);
    ie_len = (((*(rx_mgmt)).frame_len).wrapping_sub((((29 as i32)) as u32)));
    linkid_ie = ((wlan_get_ie_ptr_from_eid(elem_id_param, ((ies) as *const u8), ((ie_len) as i32))) as *mut tdls_link_identifier);
    if (!(!(linkid_ie).is_null())) {
        return tdls_vdev;
    }
    pdev = wlan_vdev_get_pdev((*(tdls_vdev)).vdev);
    if (!(!(pdev).is_null())) {
        return tdls_vdev;
    }
    if (!(wlan_get_connected_vdev_by_bssid(pdev, (((&raw mut (*(linkid_ie)).bssid)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8)))) {
        return tdls_vdev;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((17 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return tdls_vdev;
    }
    tdls_vdev = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((10 as i32)) as u32))) as *mut tdls_vdev_priv_obj);
    (*(rx_mgmt)).vdev_id = ((vdev_id) as u32);
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    __qdf_trace_noop((0 as u32), ((b"received discovery response on vdev %d\0".as_ptr()) as *const u8), (*(rx_mgmt)).vdev_id);
    return tdls_vdev;
}

// source line 288
unsafe extern "C" fn tdls_check_peer_mlo_dev(mut vdev: *mut wlan_objmgr_vdev, mut rx_mgmt: *mut tdls_rx_mgmt_frame) -> bool {
    let mut ies: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ie_len: u32 = 0 as u32;
    let mut ext_id_param: u8 = (((107 as i32)) as u8);
    let mut elem_id_param: u8 = (((101 as i32)) as u8);
    if (((!(!(vdev).is_null()))) || ((!(!(rx_mgmt).is_null())))) {
        return ((4 as i32)) != 0;
    }
    ies = (((((((&raw mut (*(rx_mgmt)).buf)) as *mut u8)).wrapping_offset(((29 as i32)) as isize))) as *mut u8);
    ie_len = (((*(rx_mgmt)).frame_len).wrapping_sub((((29 as i32)) as u32)));
    ie = wlan_get_ie_ptr_from_eid(elem_id_param, ((ies) as *const u8), ((ie_len) as i32));
    if !(ie).is_null() {
        qdf_trace_hex_dump((0 as u32), (((8 as i32)) as u32), ((((((ie).wrapping_offset(((0 as i32)) as isize))) as *const u8)) as *mut core::ffi::c_void), (((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32))));
    }
    ie = wlan_get_ext_ie_ptr_from_ext_id((((&raw mut (ext_id_param))) as *const u8), (((1 as i32)) as u8), ((ies) as *const u8), ((ie_len) as u16));
    if !(ie).is_null() {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 317
unsafe extern "C" fn tdls_process_mlo_rx_mgmt_sync(mut tdls_soc: *mut tdls_soc_priv_obj, mut tdls_vdev: *mut tdls_vdev_priv_obj, mut rx_mgmt: *mut tdls_rx_mgmt_frame) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut peer_mlo: bool = false;
    let mut waitmore: bool = ((0 as i32)) != 0;
    let mut i: u8 = 0 as u8;
    vdev = (*(tdls_vdev)).vdev;
    peer_mlo = tdls_check_peer_mlo_dev(vdev, rx_mgmt);
    if (!(peer_mlo)) {
        mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                mlo_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                if (!(!(mlo_vdev).is_null())) {
                    continue '__kf_loop_1;
                }
                tdls_vdev = wlan_vdev_get_tdls_vdev_obj(mlo_vdev);
                if (!(!(tdls_vdev).is_null())) {
                    continue '__kf_loop_1;
                }
                (*(tdls_vdev)).discovery_sent_cnt = (0 as u32);
                if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(tdls_vdev)).peer_discovery_timer)) as *mut qdf_mc_timer_s)))) {
                    qdf_mc_timer_stop((((&raw mut (*(tdls_vdev)).peer_discovery_timer)) as *mut qdf_mc_timer_s));
                    qdf_atomic_dec((((&raw mut (*(tdls_soc)).timer_cnt)) as *mut atomic_t));
                }
            }
        }
        __qdf_trace_noop((0 as u32), ((b"peer is legacy device, timer_cnt %d\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (*(tdls_soc)).timer_cnt)) as *mut atomic_t)));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((0 as u32), ((b"peer is mlo device, timer_cnt %d\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (*(tdls_soc)).timer_cnt)) as *mut atomic_t)));
    tdls_vdev = tdls_get_correct_vdev(tdls_vdev, rx_mgmt);
    status = (((50 as i32)) as u32);
    if (((!(!(tdls_vdev).is_null()))) || (!((*(tdls_vdev)).rx_mgmt).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: rx dup tdls discovery resp on same vdev:%d\0".as_ptr()) as *const u8), ((b"tdls_process_mlo_rx_mgmt_sync\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32));
        return status;
    }
    if ((qdf_atomic_read((((&raw mut (*(tdls_soc)).timer_cnt)) as *mut atomic_t))) == ((1 as i32))) {
        waitmore = tdls_check_wait_more(vdev);
    }
    if waitmore {
        __qdf_trace_noop((0 as u32), ((b"vdev:%d wait further for tdls response\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    } else {
        (*(tdls_vdev)).discovery_sent_cnt = (0 as u32);
        qdf_mc_timer_stop((((&raw mut (*(tdls_vdev)).peer_discovery_timer)) as *mut qdf_mc_timer_s));
        qdf_atomic_dec((((&raw mut (*(tdls_soc)).timer_cnt)) as *mut atomic_t));
    }
    if !((*(tdls_vdev)).rx_mgmt).is_null() {
        __qdf_mem_free((((*(tdls_vdev)).rx_mgmt) as *mut core::ffi::c_void));
        (*(tdls_vdev)).rx_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
    }
    (*(tdls_vdev)).rx_mgmt = ((qdf_mem_malloc_atomic_fl((((24u64)).wrapping_add((((*(rx_mgmt)).frame_len) as u64))), ((b"tdls_process_mlo_rx_mgmt_sync\0".as_ptr()) as *const u8), (((392 as i32)) as u32))) as *mut tdls_rx_mgmt_frame);
    if !((*(tdls_vdev)).rx_mgmt).is_null() {
        (*((*(tdls_vdev)).rx_mgmt)).frame_len = (*(rx_mgmt)).frame_len;
        (*((*(tdls_vdev)).rx_mgmt)).rx_freq = (*(rx_mgmt)).rx_freq;
        (*((*(tdls_vdev)).rx_mgmt)).vdev_id = (*(rx_mgmt)).vdev_id;
        (*((*(tdls_vdev)).rx_mgmt)).frm_type = (*(rx_mgmt)).frm_type;
        (*((*(tdls_vdev)).rx_mgmt)).rx_rssi = (*(rx_mgmt)).rx_rssi;
        qdf_mem_copy((((((&raw mut (*((*(tdls_vdev)).rx_mgmt)).buf)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rx_mgmt)).buf)) as *mut u8)) as *const core::ffi::c_void), (*(rx_mgmt)).frame_len);
    }
    if ((qdf_atomic_read((((&raw mut (*(tdls_soc)).timer_cnt)) as *mut atomic_t))) == ((0 as i32))) {
        tdls_process_mlo_cal_tdls_link_score(vdev);
        status = (0 as u32);
    }
    return status;
}

// source line 451
unsafe extern "C" fn tdls_needs_wait_discovery_response(mut vdev: *mut wlan_objmgr_vdev, mut tdls_soc: *mut tdls_soc_priv_obj) -> bool {
    let mut is_mlo_vdev: bool = false;
    let mut wait: bool = ((0 as i32)) != 0;
    is_mlo_vdev = wlan_vdev_mlme_is_mlo_vdev(vdev);
    if (((((is_mlo_vdev) as i32)) != 0) && ((qdf_atomic_read((((&raw mut (*(tdls_soc)).timer_cnt)) as *mut atomic_t))) != 0)) {
        wait = ((1 as i32)) != 0;
    }
    return wait;
}

// source line 471
unsafe extern "C" fn tdls_process_rx_mgmt(mut rx_mgmt_event: *mut tdls_rx_mgmt_event, mut tdls_vdev: *mut tdls_vdev_priv_obj) -> u32 {
    let mut rx_mgmt: *mut tdls_rx_mgmt_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut action_frame_type: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_vdev_select: bool = false;
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        tdls_vdev_select = ((0 as i32)) != 0;
        status = (((4 as i32)) as u32);
        if (!(!(rx_mgmt_event).is_null())) {
            return (((4 as i32)) as u32);
        }
        tdls_soc_obj = (*(rx_mgmt_event)).tdls_soc_obj;
        rx_mgmt = (*(rx_mgmt_event)).rx_mgmt;
        if (((!(!(tdls_soc_obj).is_null()))) || ((!(!(rx_mgmt).is_null())))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc object or rx mgmt\0".as_ptr()) as *const u8), ((b"tdls_process_rx_mgmt\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        vdev = (*(tdls_vdev)).vdev;
        __qdf_trace_noop((0 as u32), ((b"soc:%pK, frame_len:%d, rx_freq:%d, vdev_id:%d, frm_type:%d, rx_rssi:%d, buf:%pK\0".as_ptr()) as *const u8), (*(tdls_soc_obj)).soc, (*(rx_mgmt)).frame_len, (*(rx_mgmt)).rx_freq, (*(rx_mgmt)).vdev_id, (*(rx_mgmt)).frm_type, (*(rx_mgmt)).rx_rssi, (((&raw mut (*(rx_mgmt)).buf)) as *mut u8));
        if (((((*((((&raw mut (*(rx_mgmt)).buf)) as *mut u8)).wrapping_offset(((25 as i32)) as isize))) as i32)) == ((14 as i32))) {
            if tdls_needs_wait_discovery_response(vdev, tdls_soc_obj) {
                status = tdls_process_mlo_rx_mgmt_sync(tdls_soc_obj, tdls_vdev, rx_mgmt);
                if ((status) == ((((50 as i32)) as u32))) {
                    return (0 as u32);
                } else {
                    if ((status) == ((0 as u32))) {
                        vdev = tdls_process_mlo_choice_tdls_vdev(vdev);
                        if (!(!(vdev).is_null())) {
                            return (0 as u32);
                        }
                        tdls_vdev = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((10 as i32)) as u32))) as *mut tdls_vdev_priv_obj);
                        if (!(!(tdls_vdev).is_null())) {
                            return (((14 as i32)) as u32);
                        }
                        rx_mgmt = (*(tdls_vdev)).rx_mgmt;
                        tdls_vdev_select = ((1 as i32)) != 0;
                        __qdf_trace_noop((0 as u32), ((b"choose vdev %d as tdls vdev\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                    } else {
                        tdls_vdev = tdls_get_correct_vdev(tdls_vdev, rx_mgmt);
                        if (!(!(tdls_vdev).is_null())) {
                            return (0 as u32);
                        }
                        vdev = (*(tdls_vdev)).vdev;
                    }
                }
            } else {
                if wlan_vdev_mlme_is_mlo_vdev(vdev) {
                    tdls_link_vdev = tdls_mlo_get_tdls_link_vdev(vdev);
                    tdls_vdev = tdls_get_correct_vdev(tdls_vdev, rx_mgmt);
                    if (((!(!(tdls_link_vdev).is_null()))) || ((!(!(tdls_vdev).is_null())))) {
                        __qdf_trace_noop((0 as u32), ((b"not expected frame\0".as_ptr()) as *const u8));
                        return (0 as u32);
                    }
                    if ((tdls_link_vdev) != ((*(tdls_vdev)).vdev)) {
                        __qdf_trace_noop((0 as u32), ((b"not forward to userspace\0".as_ptr()) as *const u8));
                        return (0 as u32);
                    }
                    (*(rx_mgmt)).vdev_id = ((wlan_vdev_get_id(tdls_link_vdev)) as u32);
                    vdev = tdls_link_vdev;
                }
            }
            mac = (((((((&raw mut (*(rx_mgmt)).buf)) as *mut u8)).wrapping_offset(((10 as i32)) as isize))) as *mut u8);
            qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: [TDLS] vdev:%d TDLS Discovery Response,%pM RSSI[%d] <--- OTA\0".as_ptr()) as *const u8), ((b"tdls_process_rx_mgmt\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), mac, (*(rx_mgmt)).rx_rssi);
            if ((!(tdls_soc_obj).is_null()) && (((*(tdls_soc_obj)).tdls_rx_cb).is_some())) {
                (((*(tdls_soc_obj)).tdls_rx_cb).unwrap_unchecked())((*(tdls_soc_obj)).tdls_rx_cb_data, rx_mgmt);
            } else {
                __qdf_trace_noop((0 as u32), ((b"rx mgmt, but no valid up layer callback\0".as_ptr()) as *const u8));
            }
            tdls_recv_discovery_resp(tdls_vdev, ((mac) as *const u8));
            tdls_set_rssi((*(tdls_vdev)).vdev, mac, (((*(rx_mgmt)).rx_rssi) as i8));
            break '__lbl_end;
        }
        if (((((*((((&raw mut (*(rx_mgmt)).buf)) as *mut u8)).wrapping_offset(((24 as i32)) as isize))) as i32)) == ((12 as i32))) {
            action_frame_type = (((*((((&raw mut (*(rx_mgmt)).buf)) as *mut u8)).wrapping_offset(((25 as i32)) as isize))) as u32);
            if ((action_frame_type) >= ((((11 as i32)) as u32))) {
                __qdf_trace_noop((0 as u32), ((b"[TDLS] unknown[%d] <--- OTA\0".as_ptr()) as *const u8), action_frame_type);
            } else {
                qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: [TDLS] %s <--- OTA\0".as_ptr()) as *const u8), ((b"tdls_process_rx_mgmt\0".as_ptr()) as *const u8), (*((((&raw mut (tdls_action_frames_type))) as *const *const u8)).wrapping_offset((action_frame_type) as isize)));
            }
        }
        if ((!(tdls_soc_obj).is_null()) && (((*(tdls_soc_obj)).tdls_rx_cb).is_some())) {
            (((*(tdls_soc_obj)).tdls_rx_cb).unwrap_unchecked())((*(tdls_soc_obj)).tdls_rx_cb_data, rx_mgmt);
        } else {
            __qdf_trace_noop((0 as u32), ((b"rx mgmt, but no valid up layer callback\0".as_ptr()) as *const u8));
        }
    } // label: end
    if (((((tdls_vdev_select) as i32)) != 0) && (!((*(tdls_vdev)).rx_mgmt).is_null())) {
        __qdf_mem_free((((*(tdls_vdev)).rx_mgmt) as *mut core::ffi::c_void));
        (*(tdls_vdev)).rx_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
        (*(tdls_vdev)).link_score = (0 as u32);
    }
    return (0 as u32);
    0 as u32
}

// source line 594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_rx_frame(mut msg: *mut scheduler_msg) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_rx: *mut tdls_rx_mgmt_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_event);
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut status: u32 = (((16 as i32)) as u32);
    if (!(!((*(msg)).bodyptr).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid message body\0".as_ptr()) as *const u8), ((b"tdls_process_rx_frame\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tdls_rx = (((*(msg)).bodyptr) as *mut tdls_rx_mgmt_event);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*((*(tdls_rx)).tdls_soc_obj)).soc, (((*((*(tdls_rx)).rx_mgmt)).vdev_id) as u8), (((17 as i32)) as u32));
    if !(vdev).is_null() {
        __qdf_trace_noop((0 as u32), ((b"vdev:%d tdls rx mgmt frame received\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        tdls_vdev = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((10 as i32)) as u32))) as *mut tdls_vdev_priv_obj);
        if !(tdls_vdev).is_null() {
            status = tdls_process_rx_mgmt(tdls_rx, tdls_vdev);
        }
        wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    }
    __qdf_mem_free((((*(tdls_rx)).rx_mgmt) as *mut core::ffi::c_void));
    __qdf_mem_free((*(msg)).bodyptr);
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return status;
}

// source line 628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_mgmt_rx_ops(mut psoc: *mut wlan_objmgr_psoc, mut isregister: bool) -> u32 {
    let mut frm_cb_info: mgmt_txrx_mgmt_frame_cb_info = core::mem::zeroed::<mgmt_txrx_mgmt_frame_cb_info>();
    let mut status: u32 = 0 as u32;
    let mut num_of_entries: i32 = 0 as i32;
    __qdf_trace_noop((0 as u32), ((b"psoc:%pK, is register rx:%d\0".as_ptr()) as *const u8), psoc, ((isregister) as i32));
    (frm_cb_info).frm_type = (32 as i32);
    (frm_cb_info).mgmt_rx_cb = Some(tgt_tdls_mgmt_frame_rx_cb);
    num_of_entries = (1 as i32);
    if isregister {
        status = wlan_mgmt_txrx_register_rx_cb(psoc, (((10 as i32)) as u32), (((&raw mut (frm_cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info), ((num_of_entries) as u8));
    } else {
        status = wlan_mgmt_txrx_deregister_rx_cb(psoc, (((10 as i32)) as u32), (((&raw mut (frm_cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info), ((num_of_entries) as u8));
    }
    return status;
}

// source line 654
unsafe extern "C" fn tdls_internal_send_mgmt_tx_done(mut req: *mut tdls_action_frame_request, mut status: u32) -> u32 {
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut indication: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    if (((!(!(req).is_null()))) || ((!(!((*(req)).vdev).is_null())))) {
        return (((29 as i32)) as u32);
    }
    (indication).status = status;
    (indication).vdev = (*(req)).vdev;
    tdls_soc_obj = wlan_vdev_get_tdls_soc_obj((*(req)).vdev);
    if ((!(tdls_soc_obj).is_null()) && (((*(tdls_soc_obj)).tdls_event_cb).is_some())) {
        (((*(tdls_soc_obj)).tdls_event_cb).unwrap_unchecked())((*(tdls_soc_obj)).tdls_evt_cb_data, (((1 as i32)) as u32), (((&raw mut (indication))) as *mut tdls_osif_indication));
    }
    return (0 as u32);
}

// source line 672
unsafe extern "C" fn tdls_activate_send_mgmt_request_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut tdls_mgmt_req: *mut tdls_send_mgmt_request = (((*(msg)).bodyptr) as *mut tdls_send_mgmt_request);
    __qdf_mem_free(((tdls_mgmt_req) as *mut core::ffi::c_void));
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as u32);
}

// source line 686
unsafe extern "C" fn tdls_activate_send_mgmt_request(mut action_req: *mut tdls_action_frame_request) -> u32 {
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut tdls_mgmt_req: *mut tdls_send_mgmt_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_send_mgmt_request);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    '__lbl_release_cmd: {
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        if (((!(!(action_req).is_null()))) || ((!(!((*(action_req)).vdev).is_null())))) {
            return (((29 as i32)) as u32);
        }
        tdls_soc_obj = wlan_vdev_get_tdls_soc_obj((*(action_req)).vdev);
        if (!(!(tdls_soc_obj).is_null())) {
            status = (((29 as i32)) as u32);
            break '__lbl_release_cmd;
        }
        tdls_mgmt_req = ((__qdf_mem_malloc((((36u64)).wrapping_add(((((*(action_req)).tdls_mgmt).len) as u64))), ((b"tdls_activate_send_mgmt_request\0".as_ptr()) as *const u8), (((705 as i32)) as u32))) as *mut tdls_send_mgmt_request);
        if (!(!(tdls_mgmt_req).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_release_cmd;
        }
        __qdf_trace_noop((0 as u32), ((b"session_id %d tdls_mgmt.dialog %d tdls_mgmt.frame_type %d tdls_mgmt.status_code %d tdls_mgmt.responder %d tdls_mgmt.peer_capability %d\0".as_ptr()) as *const u8), (((*(action_req)).session_id) as i32), ((((*(action_req)).tdls_mgmt).dialog) as i32), ((((*(action_req)).tdls_mgmt).frame_type) as i32), ((((*(action_req)).tdls_mgmt).status_code) as i32), ((((*(action_req)).tdls_mgmt).responder) as i32), ((*(action_req)).tdls_mgmt).peer_capability);
        (*(tdls_mgmt_req)).session_id = (*(action_req)).session_id;
        (*(tdls_mgmt_req)).req_type = ((*(action_req)).tdls_mgmt).frame_type;
        (*(tdls_mgmt_req)).dialog = ((*(action_req)).tdls_mgmt).dialog;
        (*(tdls_mgmt_req)).status_code = ((*(action_req)).tdls_mgmt).status_code;
        (*(tdls_mgmt_req)).responder = ((*(action_req)).tdls_mgmt).responder;
        (*(tdls_mgmt_req)).peer_capability = ((*(action_req)).tdls_mgmt).peer_capability;
        peer = wlan_objmgr_vdev_try_get_bsspeer((*(action_req)).vdev, (((16 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: bss peer is null\0".as_ptr()) as *const u8), ((b"tdls_activate_send_mgmt_request\0".as_ptr()) as *const u8));
            __qdf_mem_free(((tdls_mgmt_req) as *mut core::ffi::c_void));
            status = (((29 as i32)) as u32);
            break '__lbl_release_cmd;
        }
        qdf_mem_copy((((((&raw mut ((*(tdls_mgmt_req)).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        wlan_objmgr_peer_release_ref(peer, (((16 as i32)) as u32));
        qdf_mem_copy((((((&raw mut ((*(tdls_mgmt_req)).peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(action_req)).tdls_mgmt).peer_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        if (((*(action_req)).tdls_mgmt).len) != 0 {
            qdf_mem_copy((((((&raw mut (*(tdls_mgmt_req)).add_ie)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(action_req)).tdls_mgmt).buf)) as *mut u8)) as *const core::ffi::c_void), ((((*(action_req)).tdls_mgmt).len) as u32));
        }
        (*(tdls_mgmt_req)).length = (((((36u64)).wrapping_add(((((*(action_req)).tdls_mgmt).len) as u64)))) as u16);
        if (*(action_req)).use_default_ac {
            (*(tdls_mgmt_req)).ac = (((1 as i32)) as u32);
        } else {
            (*(tdls_mgmt_req)).ac = (((3 as i32)) as u32);
        }
        if (((((((wlan_vdev_mlme_is_mlo_vdev((*(action_req)).vdev)) as i32)) != 0) && ((!(!(tdls_mlo_get_tdls_link_vdev((*(action_req)).vdev)).is_null()))))) && ((((((*(tdls_mgmt_req)).req_type) as i32)) == ((10 as i32))))) {
            tdls_vdev = wlan_vdev_get_tdls_vdev_obj((*(action_req)).vdev);
            if (((((21 as i32)) as u32)) != (qdf_mc_timer_get_current_state((((&raw mut (*(tdls_vdev)).peer_discovery_timer)) as *mut qdf_mc_timer_s)))) {
                tdls_timer_restart((*(tdls_vdev)).vdev, (((&raw mut (*(tdls_vdev)).peer_discovery_timer)) as *mut qdf_mc_timer_s), ((((*(tdls_vdev)).threshold_config).tx_period_t).wrapping_sub((((1000 as i32)) as u32))));
                qdf_atomic_inc((((&raw mut (*(tdls_soc_obj)).timer_cnt)) as *mut atomic_t));
            } else {
                __qdf_mem_free(((tdls_mgmt_req) as *mut core::ffi::c_void));
                status = (((29 as i32)) as u32);
                break '__lbl_release_cmd;
            }
        }
        qdf_mem_zero((((((&raw mut (msg))) as *mut scheduler_msg)) as *mut core::ffi::c_void), (((48u64)) as u32));
        __qdf_trace_noop((0 as u32), ((b"sending TDLS Mgmt Frame req to PE \0".as_ptr()) as *const u8));
        (*(tdls_mgmt_req)).message_type = (*(tdls_soc_obj)).tdls_send_mgmt_req;
        (msg).r#type = (*(tdls_soc_obj)).tdls_send_mgmt_req;
        (msg).bodyptr = ((tdls_mgmt_req) as *mut core::ffi::c_void);
        (msg).flush_callback = Some(tdls_activate_send_mgmt_request_flush_cb);
        status = scheduler_post_message_debug((0 as u32), (0 as u32), (((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (791 as i32), ((b"tdls_activate_send_mgmt_request\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            __qdf_mem_free(((tdls_mgmt_req) as *mut core::ffi::c_void));
        }
    } // label: release_cmd
    tdls_reset_nss(tdls_soc_obj, ((*(action_req)).chk_frame).action_code);
    if (((0 as u32)) != (status)) {
        tdls_internal_send_mgmt_tx_done(action_req, status);
        tdls_release_serialization_command((*(action_req)).vdev, (((12 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 808
unsafe extern "C" fn tdls_send_mgmt_serialize_callback(mut cmd: *mut wlan_serialization_command, mut reason: u32) -> u32 {
    let mut req: *mut tdls_action_frame_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_action_frame_request);
    let mut status: u32 = (0 as u32);
    if (((!(!(cmd).is_null()))) || ((!(!((*(cmd)).umac_cmd).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid params cmd: %pK, \0".as_ptr()) as *const u8), ((b"tdls_send_mgmt_serialize_callback\0".as_ptr()) as *const u8), cmd);
        return (((29 as i32)) as u32);
    }
    req = (((*(cmd)).umac_cmd) as *mut tdls_action_frame_request);
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            status = tdls_activate_send_mgmt_request(req);
            break '__kf_sw_1;
        },
        1 | 3 => '__kf_sw_1: {
            status = tdls_internal_send_mgmt_tx_done(req, (((16 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            wlan_objmgr_vdev_release_ref((*(req)).vdev, (((17 as i32)) as u32));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_link_mode(mut req: *mut tdls_action_frame_request) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut is_mlo_vdev: bool = false;
    let mut status: u32 = (0 as u32);
    let mut data: ml_nlink_change_event = core::mem::zeroed::<ml_nlink_change_event>();
    let mut num_ml_sta: u8 = (0 as u8);
    let mut ml_sta_vdev_lst: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    is_mlo_vdev = wlan_vdev_mlme_is_mlo_vdev((*(req)).vdev);
    if (!(is_mlo_vdev)) {
        return status;
    }
    psoc = wlan_vdev_get_psoc((*(req)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"tdls_set_link_mode\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((((((((*(req)).tdls_mgmt).frame_type) as i32)) == ((14 as i32)))) || (((((((*(req)).tdls_mgmt).frame_type) as i32)) == ((10 as i32))))) {
        status = policy_mgr_is_ml_links_in_mcc_allowed(psoc, (*(req)).vdev, (((&raw mut (ml_sta_vdev_lst))) as *mut u8), (((&raw mut (num_ml_sta))) as *mut u8));
        if (((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != 0) && ((((0 as u32)) == (status)))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: ML STA Links in MCC, so don't send the TDLS frames\0".as_ptr()) as *const u8), ((b"tdls_set_link_mode\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        qdf_mem_zero((((((&raw mut (data))) as *mut ml_nlink_change_event)) as *mut core::ffi::c_void), (((24u64)) as u32));
        (((data).evt).tdls).link_bitmap = (((((1 as i32)) << ((((wlan_vdev_get_link_id((*(req)).vdev)) as i32)) as u32))) as u32);
        (*((((&raw mut (((data).evt).tdls).mlo_vdev_lst)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = wlan_vdev_get_id((*(req)).vdev);
        (((data).evt).tdls).vdev_count = (((1 as i32)) as u8);
        (((data).evt).tdls).mode = (((1 as i32)) as u32);
        (((data).evt).tdls).reason = (((4 as i32)) as u32);
        status = ml_nlink_conn_change_notify(psoc, wlan_vdev_get_id((*(req)).vdev), (((17 as i32)) as u32), (((&raw mut (data))) as *mut ml_nlink_change_event));
        if ((((status) == ((0 as u32)))) || (((status) == ((((24 as i32)) as u32))))) {
            (*(req)).link_active = ((1 as i32)) != 0;
        }
    } else {
        if ((((((*(req)).tdls_mgmt).frame_type) as i32)) == ((15 as i32))) {
            qdf_mem_zero((((((&raw mut (data))) as *mut ml_nlink_change_event)) as *mut core::ffi::c_void), (((24u64)) as u32));
            (((data).evt).tdls).link_bitmap = (((((1 as i32)) << ((((wlan_vdev_get_link_id((*(req)).vdev)) as i32)) as u32))) as u32);
            (*((((&raw mut (((data).evt).tdls).mlo_vdev_lst)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = wlan_vdev_get_id((*(req)).vdev);
            (((data).evt).tdls).vdev_count = (((1 as i32)) as u8);
            (((data).evt).tdls).mode = (((5 as i32)) as u32);
            (((data).evt).tdls).reason = (((4 as i32)) as u32);
            status = ml_nlink_conn_change_notify(psoc, wlan_vdev_get_id((*(req)).vdev), (((17 as i32)) as u32), (((&raw mut (data))) as *mut ml_nlink_change_event));
        }
    }
    if ((status) == ((((24 as i32)) as u32))) {
        status = (0 as u32);
    }
    return status;
}

// source line 931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_mgmt_req(mut tdls_mgmt_req: *mut tdls_action_frame_request) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cmd: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut ser_cmd_status: u32 = 0 as u32;
    '__lbl_error_mgmt: {
        status = (0 as u32);
        cmd = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
        status = ((tdls_validate_mgmt_request(tdls_mgmt_req)) as u32);
        if ((status) != ((0 as u32))) {
            status = tdls_internal_send_mgmt_tx_done(tdls_mgmt_req, status);
            break '__lbl_error_mgmt;
        }
        status = tdls_set_link_mode(tdls_mgmt_req);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: failed to set link:%d active\0".as_ptr()) as *const u8), ((b"tdls_process_mgmt_req\0".as_ptr()) as *const u8), ((wlan_vdev_get_link_id((*(tdls_mgmt_req)).vdev)) as i32));
            status = tdls_internal_send_mgmt_tx_done(tdls_mgmt_req, status);
            break '__lbl_error_mgmt;
        }
        ((*(tdls_mgmt_req)).tdls_mgmt).responder = (((!((((*(tdls_mgmt_req)).chk_frame).responder) != 0))) as u8);
        ((*(tdls_mgmt_req)).tdls_mgmt).status_code = ((((*(tdls_mgmt_req)).chk_frame).status_code) as u16);
        (cmd).cmd_type = (((12 as i32)) as u32);
        (cmd).cmd_id = (0 as u32);
        (cmd).cmd_cb = Some(tdls_send_mgmt_serialize_callback);
        (cmd).umac_cmd = ((tdls_mgmt_req) as *mut core::ffi::c_void);
        (cmd).source = (((10 as i32)) as u32);
        wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
        (cmd).cmd_timeout_duration = (((4000 as i32)) as u32);
        (cmd).vdev = (*(tdls_mgmt_req)).vdev;
        wlan_serialization_command::__bf_set_is_blocking((((&raw mut (cmd))) as *mut wlan_serialization_command), (((1 as i32)) as u8));
        ser_cmd_status = wlan_serialization_request((((&raw mut (cmd))) as *mut wlan_serialization_command));
        __qdf_trace_noop((0 as u32), ((b"wlan_serialization_request status:%d\0".as_ptr()) as *const u8), ser_cmd_status);
        match ((ser_cmd_status) as i128) {
            0 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            3 | 2 | 6 => '__kf_sw_1: {
                status = (((16 as i32)) as u32);
                break '__lbl_error_mgmt;
            },
            _ => '__kf_sw_1: {
                {
                    {
                    }
                }
                status = (((4 as i32)) as u32);
                break '__lbl_error_mgmt;
            },
        }
        return status;
    } // label: error_mgmt
    wlan_objmgr_vdev_release_ref((*(tdls_mgmt_req)).vdev, (((17 as i32)) as u32));
    __qdf_mem_free(((tdls_mgmt_req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

