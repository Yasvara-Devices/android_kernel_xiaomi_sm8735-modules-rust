// ===========================================================================
// LAYER 1: Module Core Logic — target_if_dp
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dp/src/target_if_dp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_get_active_mac_phy_number(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_info: *mut target_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    let mut hw_modes: *mut target_supported_modes = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_supported_modes);
    let mut i: u32 = 0 as u32;
    let mut phy_bit_map: u32 = 0 as u32;
    let mut mac_phy_cnt: u32 = 0 as u32;
    let mut max_mac_phy_cnt: u32 = (0 as u32);
    if (!(!(psoc_info).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc info\0".as_ptr()) as *const u8), ((b"target_if_get_active_mac_phy_number\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    hw_modes = (((&raw mut ((*(psoc_info)).info).hw_modes)) as *mut target_supported_modes);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(hw_modes)).num_modes) as u32)))) { break '__kf_loop_1; }
            phy_bit_map = (*((((&raw mut (*(hw_modes)).phy_bit_map)) as *mut u32)).wrapping_offset((i) as isize));
            mac_phy_cnt = (0 as u32);
            '__kf_loop_2: while (phy_bit_map) != 0 {
                { let __old = mac_phy_cnt; let __nv = (__old).wrapping_add(1); mac_phy_cnt = __nv; __old };
                { let __old = phy_bit_map; let __nv = (__old & (((phy_bit_map).wrapping_sub((((1 as i32)) as u32))))); phy_bit_map = __nv; __nv };
            }
            if ((mac_phy_cnt) > (max_mac_phy_cnt)) {
                max_mac_phy_cnt = mac_phy_cnt;
            }
        }
    }
    return max_mac_phy_cnt;
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_peer_set_default_routing(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut pdev_id: u8, mut peer_macaddr: *mut u8, mut vdev_id: u8, mut hash_based: bool, mut ring_num: u8, mut lmac_peer_id_msb: u8) {
    let mut value: u32 = 0 as u32;
    let mut param: peer_set_params = core::mem::zeroed::<peer_set_params>();
    let mut pdev_wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut pdev: *mut wlan_objmgr_pdev = wlan_objmgr_get_pdev_by_id(((psoc) as *mut wlan_objmgr_psoc), pdev_id, (((45 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev with id %d is NULL\0".as_ptr()) as *const u8), ((b"target_if_peer_set_default_routing\0".as_ptr()) as *const u8), ((pdev_id) as i32));
        return;
    }
    pdev_wmi_handle = lmac_get_pdev_wmi_handle(pdev);
    if (!(!(pdev_wmi_handle).is_null())) {
        wlan_objmgr_pdev_release_ref(pdev, (((45 as i32)) as u32));
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev wmi handle NULL\0".as_ptr()) as *const u8), ((b"target_if_peer_set_default_routing\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero((((((&raw mut (param))) as *mut peer_set_params)) as *mut core::ffi::c_void), (((12u64)) as u32));
    value = (((((if (((hash_based) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) | (((((ring_num) as i32)) << (((1 as i32)) as u32))))) as u32);
    if (lmac_peer_id_msb) != 0 {
        { let __old = value; let __nv = (__old & ((((!((192 as i32)))) as u32))); value = __nv; __nv };
        { let __old = value; let __nv = (__old | (((((((((lmac_peer_id_msb) as i32)) & ((3 as i32)))) << (((6 as i32)) as u32))) as u32))); value = __nv; __nv };
    }
    (param).param_id = (((19 as i32)) as u32);
    (param).vdev_id = ((vdev_id) as u32);
    (param).param_value = value;
    if (wmi_set_peer_param_send(pdev_wmi_handle, peer_macaddr, (((&raw mut (param))) as *mut peer_set_params))) != 0 {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set default routing for peer %pM\0".as_ptr()) as *const u8), ((b"target_if_peer_set_default_routing\0".as_ptr()) as *const u8), peer_macaddr);
    }
    wlan_objmgr_pdev_release_ref(pdev, (((45 as i32)) as u32));
}

// source line 108
unsafe extern "C" fn target_if_rx_reorder_queue_setup(mut msg: *mut scheduler_msg) -> u32 {
    let mut param: rx_reorder_queue_setup_params = core::mem::zeroed::<rx_reorder_queue_setup_params>();
    let mut pdev_wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut q_params: *mut reorder_q_setup = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reorder_q_setup);
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_out: {
        if (!(!((*(msg)).bodyptr).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_reorder: Invalid message body\0".as_ptr()) as *const u8), ((b"target_if_rx_reorder_queue_setup\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        q_params = (((*(msg)).bodyptr) as *mut reorder_q_setup);
        psoc = (((*(q_params)).psoc) as *mut wlan_objmgr_psoc);
        pdev = wlan_objmgr_get_pdev_by_id(psoc, (*(q_params)).pdev_id, (((45 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev with id %d is NULL\0".as_ptr()) as *const u8), ((b"target_if_rx_reorder_queue_setup\0".as_ptr()) as *const u8), (((*(q_params)).pdev_id) as i32));
            return (((4 as i32)) as u32);
        }
        pdev_wmi_handle = lmac_get_pdev_wmi_handle(pdev);
        if (!(!(pdev_wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev wmi handle NULL\0".as_ptr()) as *const u8), ((b"target_if_rx_reorder_queue_setup\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        (param).tid = (((*(q_params)).tid) as u16);
        (param).vdev_id = (((*(q_params)).vdev_id) as u16);
        (param).peer_macaddr = (((&raw mut (*(q_params)).peer_mac)) as *mut u8);
        (param).hw_qdesc_paddr_lo = (((((*(q_params)).hw_qdesc_paddr) & ((((4294967295 as u32)) as u64)))) as u32);
        (param).hw_qdesc_paddr_hi = (((((*(q_params)).hw_qdesc_paddr) >> (((32 as i32)) as u32))) as u32);
        (param).queue_no = (*(q_params)).queue_no;
        (param).ba_window_size_valid = (*(q_params)).ba_window_size_valid;
        (param).ba_window_size = (*(q_params)).ba_window_size;
        status = wmi_unified_peer_rx_reorder_queue_setup_send(pdev_wmi_handle, (((&raw mut (param))) as *mut rx_reorder_queue_setup_params));
    } // label: out
    wlan_objmgr_pdev_release_ref(pdev, (((45 as i32)) as u32));
    __qdf_mem_free(((q_params) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 159
unsafe extern "C" fn target_if_multi_rx_reorder_queue_setup(mut msg: *mut scheduler_msg) -> u32 {
    let mut param: multi_rx_reorder_queue_setup_params = core::mem::zeroed::<multi_rx_reorder_queue_setup_params>();
    let mut pdev_wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut q_params: *mut multi_reorder_q_setup = (core::ptr::null_mut::<core::ffi::c_void>() as *mut multi_reorder_q_setup);
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tid: i32 = 0 as i32;
    '__lbl_out: {
        param = { let mut __init: multi_rx_reorder_queue_setup_params = core::mem::zeroed();
__init };
        if (!(!((*(msg)).bodyptr).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_reorder: Invalid message body\0".as_ptr()) as *const u8), ((b"target_if_multi_rx_reorder_queue_setup\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        q_params = (((*(msg)).bodyptr) as *mut multi_reorder_q_setup);
        psoc = (((*(q_params)).psoc) as *mut wlan_objmgr_psoc);
        pdev = wlan_objmgr_get_pdev_by_id(psoc, (*(q_params)).pdev_id, (((45 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev with id %d is NULL\0".as_ptr()) as *const u8), ((b"target_if_multi_rx_reorder_queue_setup\0".as_ptr()) as *const u8), (((*(q_params)).pdev_id) as i32));
            return (((4 as i32)) as u32);
        }
        pdev_wmi_handle = lmac_get_pdev_wmi_handle(pdev);
        if (!(!(pdev_wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev wmi handle NULL\0".as_ptr()) as *const u8), ((b"target_if_multi_rx_reorder_queue_setup\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        (param).tid_bitmap = (*(q_params)).tid_bitmap;
        (param).vdev_id = (((*(q_params)).vdev_id) as u16);
        (param).peer_macaddr = (((&raw mut (*(q_params)).peer_mac)) as *mut u8);
        (param).tid_num = (*(q_params)).tid_num;
        {
            tid = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
                if !(((tid) < ((17 as i32)))) { break '__kf_loop_1; }
                if (!(((((((1 as u64)) << ((tid) as u32))) & ((((*(q_params)).tid_bitmap) as u64)))) != 0)) {
                    continue '__kf_loop_1;
                }
                ((*((((&raw mut (param).queue_params_list)) as *mut rx_reorder_queue_params_list)).wrapping_offset((tid) as isize))).hw_qdesc_paddr = ((*((((&raw mut (*(q_params)).q_setup_list)) as *mut reorder_q_setup_list)).wrapping_offset((tid) as isize))).hw_qdesc_paddr;
                ((*((((&raw mut (param).queue_params_list)) as *mut rx_reorder_queue_params_list)).wrapping_offset((tid) as isize))).queue_no = ((*((((&raw mut (*(q_params)).q_setup_list)) as *mut reorder_q_setup_list)).wrapping_offset((tid) as isize))).queue_no;
                ((*((((&raw mut (param).queue_params_list)) as *mut rx_reorder_queue_params_list)).wrapping_offset((tid) as isize))).ba_window_size_valid = ((*((((&raw mut (*(q_params)).q_setup_list)) as *mut reorder_q_setup_list)).wrapping_offset((tid) as isize))).ba_window_size_valid;
                ((*((((&raw mut (param).queue_params_list)) as *mut rx_reorder_queue_params_list)).wrapping_offset((tid) as isize))).ba_window_size = ((*((((&raw mut (*(q_params)).q_setup_list)) as *mut reorder_q_setup_list)).wrapping_offset((tid) as isize))).ba_window_size;
            }
        }
        status = wmi_unified_peer_multi_rx_reorder_queue_setup_send(pdev_wmi_handle, (((&raw mut (param))) as *mut multi_rx_reorder_queue_setup_params));
    } // label: out
    wlan_objmgr_pdev_release_ref(pdev, (((45 as i32)) as u32));
    __qdf_mem_free(((q_params) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_peer_rx_reorder_queue_setup(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut pdev_id: u8, mut vdev_id: u8, mut peer_macaddr: *mut u8, mut hw_qdesc: u64, mut tid: i32, mut queue_no: u16, mut ba_window_size_valid: u8, mut ba_window_size: u16) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut q_params: *mut reorder_q_setup = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reorder_q_setup);
    let mut status: u32 = 0 as u32;
    q_params = ((__qdf_mem_malloc((32u64), ((b"target_if_peer_rx_reorder_queue_setup\0".as_ptr()) as *const u8), (((231 as i32)) as u32))) as *mut reorder_q_setup);
    if (!(!(q_params).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(q_params)).psoc = psoc;
    (*(q_params)).vdev_id = vdev_id;
    (*(q_params)).pdev_id = pdev_id;
    (*(q_params)).hw_qdesc_paddr = hw_qdesc;
    (*(q_params)).tid = ((tid) as u8);
    (*(q_params)).queue_no = queue_no;
    (*(q_params)).ba_window_size_valid = ba_window_size_valid;
    (*(q_params)).ba_window_size = ba_window_size;
    qdf_mem_copy((((((&raw mut (*(q_params)).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), ((peer_macaddr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (msg).bodyptr = ((q_params) as *mut core::ffi::c_void);
    (msg).callback = Some(target_if_rx_reorder_queue_setup);
    status = scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (249 as i32), ((b"target_if_peer_rx_reorder_queue_setup\0".as_ptr()) as *const u8));
    if ((status) != ((0 as u32))) {
        __qdf_mem_free(((q_params) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_peer_multi_rx_reorder_queue_setup(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut pdev_id: u8, mut tid_params: *mut multi_rx_reorder_queue_setup_params) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut q_params: *mut multi_reorder_q_setup = (core::ptr::null_mut::<core::ffi::c_void>() as *mut multi_reorder_q_setup);
    let mut status: u32 = 0 as u32;
    let mut tid: i32 = 0 as i32;
    q_params = ((__qdf_mem_malloc((296u64), ((b"target_if_peer_multi_rx_reorder_queue_setup\0".as_ptr()) as *const u8), (((267 as i32)) as u32))) as *mut multi_reorder_q_setup);
    if (!(!(q_params).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(q_params)).psoc = psoc;
    (*(q_params)).vdev_id = (((*(tid_params)).vdev_id) as u8);
    (*(q_params)).pdev_id = pdev_id;
    (*(q_params)).tid_bitmap = (*(tid_params)).tid_bitmap;
    (*(q_params)).tid_num = (*(tid_params)).tid_num;
    qdf_mem_copy((((((&raw mut (*(q_params)).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), (((*(tid_params)).peer_macaddr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    {
        tid = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = tid; let __nv = (__old).wrapping_add(1); tid = __nv; __old }; }
            if !(((tid) < ((17 as i32)))) { break '__kf_loop_1; }
            if (!(((((((1 as u64)) << ((tid) as u32))) & ((((*(tid_params)).tid_bitmap) as u64)))) != 0)) {
                continue '__kf_loop_1;
            }
            ((*((((&raw mut (*(q_params)).q_setup_list)) as *mut reorder_q_setup_list)).wrapping_offset((tid) as isize))).hw_qdesc_paddr = ((*((((&raw mut (*(tid_params)).queue_params_list)) as *mut rx_reorder_queue_params_list)).wrapping_offset((tid) as isize))).hw_qdesc_paddr;
            ((*((((&raw mut (*(q_params)).q_setup_list)) as *mut reorder_q_setup_list)).wrapping_offset((tid) as isize))).queue_no = ((*((((&raw mut (*(tid_params)).queue_params_list)) as *mut rx_reorder_queue_params_list)).wrapping_offset((tid) as isize))).queue_no;
            ((*((((&raw mut (*(q_params)).q_setup_list)) as *mut reorder_q_setup_list)).wrapping_offset((tid) as isize))).ba_window_size_valid = ((*((((&raw mut (*(tid_params)).queue_params_list)) as *mut rx_reorder_queue_params_list)).wrapping_offset((tid) as isize))).ba_window_size_valid;
            ((*((((&raw mut (*(q_params)).q_setup_list)) as *mut reorder_q_setup_list)).wrapping_offset((tid) as isize))).ba_window_size = ((*((((&raw mut (*(tid_params)).queue_params_list)) as *mut rx_reorder_queue_params_list)).wrapping_offset((tid) as isize))).ba_window_size;
        }
    }
    (msg).bodyptr = ((q_params) as *mut core::ffi::c_void);
    (msg).callback = Some(target_if_multi_rx_reorder_queue_setup);
    status = scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (296 as i32), ((b"target_if_peer_multi_rx_reorder_queue_setup\0".as_ptr()) as *const u8));
    if ((status) != ((0 as u32))) {
        __qdf_mem_free(((q_params) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_peer_rx_reorder_queue_remove(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut pdev_id: u8, mut vdev_id: u8, mut peer_macaddr: *mut u8, mut peer_tid_bitmap: u32) -> u32 {
    let mut param: rx_reorder_queue_remove_params = core::mem::zeroed::<rx_reorder_queue_remove_params>();
    let mut pdev_wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = wlan_objmgr_get_pdev_by_id(((psoc) as *mut wlan_objmgr_psoc), pdev_id, (((45 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev with id %d is NULL\0".as_ptr()) as *const u8), ((b"target_if_peer_rx_reorder_queue_remove\0".as_ptr()) as *const u8), ((pdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    pdev_wmi_handle = lmac_get_pdev_wmi_handle(pdev);
    if (!(!(pdev_wmi_handle).is_null())) {
        wlan_objmgr_pdev_release_ref(pdev, (((45 as i32)) as u32));
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev wmi handle NULL\0".as_ptr()) as *const u8), ((b"target_if_peer_rx_reorder_queue_remove\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (param).vdev_id = ((vdev_id) as u16);
    (param).peer_macaddr = peer_macaddr;
    (param).peer_tid_bitmap = peer_tid_bitmap;
    status = wmi_unified_peer_rx_reorder_queue_remove_send(pdev_wmi_handle, (((&raw mut (param))) as *mut rx_reorder_queue_remove_params));
    wlan_objmgr_pdev_release_ref(pdev, (((45 as i32)) as u32));
    return status;
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_lro_hash_config(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut pdev_id: u8, mut lro_hash_cfg: *mut cdp_lro_hash_config) -> u32 {
    let mut wmi_lro_cmd: wmi_lro_config_cmd_t = { let mut __init: wmi_lro_config_cmd_t = core::mem::zeroed();
__init.lro_enable = (0 as u32);
__init };
    let mut pdev_wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = wlan_objmgr_get_pdev_by_id(((psoc) as *mut wlan_objmgr_psoc), pdev_id, (((45 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev with id %d is NULL\0".as_ptr()) as *const u8), ((b"target_if_lro_hash_config\0".as_ptr()) as *const u8), ((pdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    pdev_wmi_handle = lmac_get_pdev_wmi_handle(pdev);
    if (((!(!(lro_hash_cfg).is_null()))) || ((!(!(pdev_wmi_handle).is_null())))) {
        wlan_objmgr_pdev_release_ref(pdev, (((45 as i32)) as u32));
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle: 0x%pK, lro_hash_cfg: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_lro_hash_config\0".as_ptr()) as *const u8), pdev_wmi_handle, lro_hash_cfg);
        return (((16 as i32)) as u32);
    }
    (wmi_lro_cmd).lro_enable = (*(lro_hash_cfg)).lro_enable;
    wmi_lro_config_cmd_t::__bf_set_tcp_flag((((&raw mut (wmi_lro_cmd))) as *mut wmi_lro_config_cmd_t), cdp_lro_hash_config::__bf_get_tcp_flag(((lro_hash_cfg) as *const cdp_lro_hash_config)));
    wmi_lro_config_cmd_t::__bf_set_tcp_flag_mask((((&raw mut (wmi_lro_cmd))) as *mut wmi_lro_config_cmd_t), cdp_lro_hash_config::__bf_get_tcp_flag_mask(((lro_hash_cfg) as *const cdp_lro_hash_config)));
    (wmi_lro_cmd).pdev_id = ((pdev_id) as u32);
    qdf_mem_copy((((((&raw mut (wmi_lro_cmd).toeplitz_hash_ipv4)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(lro_hash_cfg)).toeplitz_hash_ipv4)) as *mut u32)) as *const core::ffi::c_void), (((20 as u64)) as u32));
    qdf_mem_copy((((((&raw mut (wmi_lro_cmd).toeplitz_hash_ipv6)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(lro_hash_cfg)).toeplitz_hash_ipv6)) as *mut u32)) as *const core::ffi::c_void), (((44 as u64)) as u32));
    status = wmi_unified_lro_config_cmd(pdev_wmi_handle, (((&raw mut (wmi_lro_cmd))) as *mut wmi_lro_config_cmd_t));
    wlan_objmgr_pdev_release_ref(pdev, (((45 as i32)) as u32));
    return status;
}

// source line 678
unsafe extern "C" fn map_flush_policy(mut policy: u32) -> u32 {
    match ((policy) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 700
unsafe extern "C" fn send_peer_txq_flush_conf(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut mac: *mut u8, mut vdev_id: u8, mut tid: u32, mut policy: u32) -> i32 {
    let mut obj_soc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut flush_policy: u32 = 0 as u32;
    let mut param: peer_txq_flush_config_params = { let mut __init: peer_txq_flush_config_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut status: u32 = 0 as u32;
    obj_soc = ((psoc) as *mut wlan_objmgr_psoc);
    wmi_handle = GET_WMI_HDL_FROM_PSOC(obj_soc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"send_peer_txq_flush_conf\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    flush_policy = map_flush_policy(policy);
    if ((flush_policy) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid flush policy : %d\0".as_ptr()) as *const u8), ((b"send_peer_txq_flush_conf\0".as_ptr()) as *const u8), policy);
        return ((22 as i32)).wrapping_neg();
    }
    (param).vdev_id = vdev_id;
    (param).tid_mask = tid;
    (param).policy = flush_policy;
    qdf_mem_copy((((((&raw mut (param).peer)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = wmi_unified_peer_txq_flush_config_send(wmi_handle, (((&raw mut (param))) as *mut peer_txq_flush_config_params));
    return qdf_status_to_os_return(status);
}

// source line 742
unsafe extern "C" fn send_peer_txq_flush_tids(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut mac: *mut u8, mut vdev_id: u8, mut tid: u32) -> i32 {
    let mut obj_soc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut param: peer_flush_params = core::mem::zeroed::<peer_flush_params>();
    let mut status: u32 = 0 as u32;
    if (((!(!(psoc).is_null()))) || ((!(!(mac).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid params\0".as_ptr()) as *const u8), ((b"send_peer_txq_flush_tids\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    obj_soc = ((psoc) as *mut wlan_objmgr_psoc);
    wmi_handle = GET_WMI_HDL_FROM_PSOC(obj_soc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"send_peer_txq_flush_tids\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (param).vdev_id = vdev_id;
    (param).peer_tid_bitmap = tid;
    qdf_mem_copy((((((&raw mut (param).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = wmi_unified_peer_flush_tids_send(wmi_handle, mac, (((&raw mut (param))) as *mut peer_flush_params));
    return qdf_status_to_os_return(status);
}

// source line 771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_peer_txq_flush_config(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut vdev_id: u8, mut addr: *mut u8, mut ac: u8, mut tid: u32, mut policy: u32) -> i32 {
    static mut ac_to_tid: [[u8; 2]; 4] = unsafe { { let mut __init: [[u8; 2]; 4] = core::mem::zeroed();
__init[0][0] = (0 as u8);
__init[0][1] = (((3 as i32)) as u8);
__init[1][0] = (((1 as i32)) as u8);
__init[1][1] = (((2 as i32)) as u8);
__init[2][0] = (((4 as i32)) as u8);
__init[2][1] = (((5 as i32)) as u8);
__init[3][0] = (((6 as i32)) as u8);
__init[3][1] = (((7 as i32)) as u8);
__init } };
    let mut obj_soc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    if (((!(!(psoc).is_null()))) || ((!(!(addr).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid params\0".as_ptr()) as *const u8), ((b"target_if_peer_txq_flush_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((tid) != 0))) && ((!((ac) != 0)))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no ac/tid mask setting\0".as_ptr()) as *const u8), ((b"target_if_peer_txq_flush_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((tid) != 0) && (((policy) == ((((3 as i32)) as u32))))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid flush policy\0".as_ptr()) as *const u8), ((b"target_if_peer_txq_flush_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    obj_soc = ((psoc) as *mut wlan_objmgr_psoc);
    peer = wlan_objmgr_get_peer_by_mac(obj_soc, addr, (((97 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer not found in the list\0".as_ptr()) as *const u8), ((b"target_if_peer_txq_flush_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (tid) != 0 {
        if ((policy) == ((((1 as i32)) as u32))) {
            rc = send_peer_txq_flush_tids(psoc, addr, vdev_id, tid);
            wlan_objmgr_peer_release_ref(peer, (((97 as i32)) as u32));
            return rc;
        }
        rc = send_peer_txq_flush_conf(psoc, addr, vdev_id, tid, policy);
        wlan_objmgr_peer_release_ref(peer, (((97 as i32)) as u32));
        return rc;
    }
    if (ac) != 0 {
        tid = (0 as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if (((((((((ac) as i32)) & ((15 as i32)))) >> ((i) as u32))) & ((1 as i32)))) != 0 {
                    { let __old = tid; let __nv = (__old | ((((((((1 as i32)) << (((((*((((((((&raw mut (ac_to_tid))) as *mut [u8; 2])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) as u32))) | ((((1 as i32)) << (((((*((((((((&raw mut (ac_to_tid))) as *mut [u8; 2])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) as u32))))) as u32))); tid = __nv; __nv };
                }
            }
        }
        rc = send_peer_txq_flush_tids(psoc, addr, vdev_id, tid);
        wlan_objmgr_peer_release_ref(peer, (((97 as i32)) as u32));
        return rc;
    }
    return (0 as i32);
}

