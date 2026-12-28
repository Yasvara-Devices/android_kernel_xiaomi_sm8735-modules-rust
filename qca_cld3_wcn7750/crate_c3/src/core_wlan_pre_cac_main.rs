// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pre_cac_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/pre_cac/core/src/wlan_pre_cac_main.c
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
    pub static mut glbl_pre_cac_ops: *mut pre_cac_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_ops);
}
pub use __globals::glbl_pre_cac_ops;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_stop(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_priv: *mut pre_cac_psoc_priv = pre_cac_psoc_get_priv_fl(psoc, ((b"pre_cac_stop\0".as_ptr()) as *const u8), (((35 as i32)) as u32));
    if (!(!(psoc_priv).is_null())) {
        return;
    }
    qdf_trace_msg((((152 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: flush pre_cac_work\0".as_ptr()) as *const u8), ((b"pre_cac_stop\0".as_ptr()) as *const u8));
    if (((*(psoc_priv)).pre_cac_work).r#fn).is_some() {
        qdf_flush_work((((&raw mut (*(psoc_priv)).pre_cac_work)) as *mut __qdf_work_t));
    }
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_set_freq(mut vdev: *mut wlan_objmgr_vdev, mut freq: u32) {
    let mut vdev_priv: *mut pre_cac_vdev_priv = pre_cac_vdev_get_priv_fl(vdev, ((b"pre_cac_set_freq\0".as_ptr()) as *const u8), (((49 as i32)) as u32));
    if (!(!(vdev_priv).is_null())) {
        return;
    }
    (*(vdev_priv)).pre_cac_freq = freq;
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_get_freq(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_priv: *mut pre_cac_vdev_priv = pre_cac_vdev_get_priv_fl(vdev, ((b"pre_cac_get_freq\0".as_ptr()) as *const u8), (((60 as i32)) as u32));
    if (!(!(vdev_priv).is_null())) {
        return (0 as u32);
    }
    return (*(vdev_priv)).pre_cac_freq;
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_set_freq_before_pre_cac(mut vdev: *mut wlan_objmgr_vdev, mut freq: u32) {
    let mut vdev_priv: *mut pre_cac_vdev_priv = pre_cac_vdev_get_priv_fl(vdev, ((b"pre_cac_set_freq_before_pre_cac\0".as_ptr()) as *const u8), (((72 as i32)) as u32));
    if (!(!(vdev_priv).is_null())) {
        return;
    }
    (*(vdev_priv)).freq_before_pre_cac = freq;
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_get_freq_before_pre_cac(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_priv: *mut pre_cac_vdev_priv = pre_cac_vdev_get_priv_fl(vdev, ((b"pre_cac_get_freq_before_pre_cac\0".as_ptr()) as *const u8), (((83 as i32)) as u32));
    if (!(!(vdev_priv).is_null())) {
        return (0 as u32);
    }
    return (*(vdev_priv)).freq_before_pre_cac;
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_adapter_set(mut vdev: *mut wlan_objmgr_vdev, mut status: bool) {
    let mut vdev_priv: *mut pre_cac_vdev_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_vdev_priv);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((152 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pre_cac_adapter_set\0".as_ptr()) as *const u8));
        return;
    }
    vdev_priv = pre_cac_vdev_get_priv_fl(vdev, ((b"pre_cac_adapter_set\0".as_ptr()) as *const u8), (((100 as i32)) as u32));
    if (!(!(vdev_priv).is_null())) {
        return;
    }
    (*(vdev_priv)).is_pre_cac_adapter = status;
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_adapter_is_active(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut vdev_priv: *mut pre_cac_vdev_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_vdev_priv);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((152 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pre_cac_adapter_is_active\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    vdev_priv = pre_cac_vdev_get_priv_fl(vdev, ((b"pre_cac_adapter_is_active\0".as_ptr()) as *const u8), (((116 as i32)) as u32));
    if (!(!(vdev_priv).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (*(vdev_priv)).is_pre_cac_adapter;
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_complete_set(mut vdev: *mut wlan_objmgr_vdev, mut status: bool) {
    let mut vdev_priv: *mut pre_cac_vdev_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_vdev_priv);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((152 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"pre_cac_complete_set\0".as_ptr()) as *const u8));
        return;
    }
    vdev_priv = pre_cac_vdev_get_priv_fl(vdev, ((b"pre_cac_complete_set\0".as_ptr()) as *const u8), (((133 as i32)) as u32));
    if (!(!(vdev_priv).is_null())) {
        return;
    }
    (*(vdev_priv)).pre_cac_complete = status;
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_complete_get(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut vdev_priv: *mut pre_cac_vdev_priv = pre_cac_vdev_get_priv_fl(vdev, ((b"pre_cac_complete_get\0".as_ptr()) as *const u8), (((144 as i32)) as u32));
    if (!(!(vdev_priv).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (*(vdev_priv)).pre_cac_complete;
}

// source line 151
unsafe extern "C" fn pre_cac_complete(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut status: u32) {
    if ((!(glbl_pre_cac_ops).is_null()) && (((*(glbl_pre_cac_ops)).pre_cac_complete_cb).is_some())) {
        (((*(glbl_pre_cac_ops)).pre_cac_complete_cb).unwrap_unchecked())(psoc, vdev_id, status);
    }
}

// source line 160
unsafe extern "C" fn pre_cac_handle_success(mut data: *mut core::ffi::c_void) {
    let mut psoc: *mut wlan_objmgr_psoc = ((data) as *mut wlan_objmgr_psoc);
    let mut psoc_priv: *mut pre_cac_psoc_priv = pre_cac_psoc_get_priv_fl(psoc, ((b"pre_cac_handle_success\0".as_ptr()) as *const u8), (((165 as i32)) as u32));
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc priv\0".as_ptr()) as *const u8), ((b"pre_cac_handle_success\0".as_ptr()) as *const u8));
        return;
    }
    qdf_trace_msg((((152 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: vdev id %d\0".as_ptr()) as *const u8), ((b"pre_cac_handle_success\0".as_ptr()) as *const u8), (((*(psoc_priv)).pre_cac_vdev_id) as i32));
    pre_cac_complete(psoc, (*(psoc_priv)).pre_cac_vdev_id, (0 as u32));
}

// source line 174
unsafe extern "C" fn pre_cac_conditional_csa_ind(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut status: bool) {
    if ((!(glbl_pre_cac_ops).is_null()) && (((*(glbl_pre_cac_ops)).pre_cac_conditional_csa_ind_cb).is_some())) {
        (((*(glbl_pre_cac_ops)).pre_cac_conditional_csa_ind_cb).unwrap_unchecked())(psoc, vdev_id, status);
    }
}

// source line 183
unsafe extern "C" fn pre_cac_handle_failure(mut data: *mut core::ffi::c_void) {
    let mut psoc: *mut wlan_objmgr_psoc = ((data) as *mut wlan_objmgr_psoc);
    let mut psoc_priv: *mut pre_cac_psoc_priv = pre_cac_psoc_get_priv_fl(psoc, ((b"pre_cac_handle_failure\0".as_ptr()) as *const u8), (((188 as i32)) as u32));
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc priv\0".as_ptr()) as *const u8), ((b"pre_cac_handle_failure\0".as_ptr()) as *const u8));
        return;
    }
    qdf_trace_msg((((152 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: vdev id %d\0".as_ptr()) as *const u8), ((b"pre_cac_handle_failure\0".as_ptr()) as *const u8), (((*(psoc_priv)).pre_cac_vdev_id) as i32));
    pre_cac_complete(psoc, (*(psoc_priv)).pre_cac_vdev_id, (((16 as i32)) as u32));
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_clean_up(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_priv: *mut pre_cac_psoc_priv = pre_cac_psoc_get_priv_fl(psoc, ((b"pre_cac_clean_up\0".as_ptr()) as *const u8), (((200 as i32)) as u32));
    let mut vdev_id: u8 = 0 as u8;
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"pre_cac_clean_up\0".as_ptr()) as *const u8));
        return;
    }
    if (!(pre_cac_is_active(psoc))) {
        return;
    }
    if (((((pre_cac_is_active(psoc)) as i32)) != 0) && ((((*(psoc_priv)).pre_cac_work).r#fn).is_some())) {
        qdf_trace_msg((((152 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: pre_cac_work already shceduled\0".as_ptr()) as *const u8), ((b"pre_cac_clean_up\0".as_ptr()) as *const u8));
        return;
    }
    pre_cac_get_vdev_id(psoc, (((&raw mut (vdev_id))) as *mut u8));
    qdf_trace_msg((((152 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: schedue pre_cac_work vdev %d\0".as_ptr()) as *const u8), ((b"pre_cac_clean_up\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    (*(psoc_priv)).pre_cac_vdev_id = vdev_id;
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(psoc_priv)).pre_cac_work)) as *mut __qdf_work_t), Some(pre_cac_handle_failure), ((psoc) as *mut core::ffi::c_void));
    qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(psoc_priv)).pre_cac_work)) as *mut __qdf_work_t));
}

// source line 224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_handle_radar_ind(mut vdev: *mut wlan_objmgr_vdev) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut psoc_priv: *mut pre_cac_psoc_priv = pre_cac_psoc_get_priv_fl(psoc, ((b"pre_cac_handle_radar_ind\0".as_ptr()) as *const u8), (((227 as i32)) as u32));
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"pre_cac_handle_radar_ind\0".as_ptr()) as *const u8));
        return;
    }
    pre_cac_conditional_csa_ind(psoc, wlan_vdev_get_id(vdev), ((0 as i32)) != 0);
    qdf_trace_msg((((152 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: schedue pre_cac_work vdev %d\0".as_ptr()) as *const u8), ((b"pre_cac_handle_radar_ind\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    (*(psoc_priv)).pre_cac_vdev_id = wlan_vdev_get_id(vdev);
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(psoc_priv)).pre_cac_work)) as *mut __qdf_work_t), Some(pre_cac_handle_failure), ((psoc) as *mut core::ffi::c_void));
    qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(psoc_priv)).pre_cac_work)) as *mut __qdf_work_t));
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_handle_cac_end(mut vdev: *mut wlan_objmgr_vdev) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut psoc_priv: *mut pre_cac_psoc_priv = pre_cac_psoc_get_priv_fl(psoc, ((b"pre_cac_handle_cac_end\0".as_ptr()) as *const u8), (((247 as i32)) as u32));
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"pre_cac_handle_cac_end\0".as_ptr()) as *const u8));
        return;
    }
    pre_cac_conditional_csa_ind(psoc, wlan_vdev_get_id(vdev), ((1 as i32)) != 0);
    qdf_trace_msg((((152 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: schedue pre_cac_work vdev %d\0".as_ptr()) as *const u8), ((b"pre_cac_handle_cac_end\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    (*(psoc_priv)).pre_cac_vdev_id = wlan_vdev_get_id(vdev);
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(psoc_priv)).pre_cac_work)) as *mut __qdf_work_t), Some(pre_cac_handle_success), ((psoc) as *mut core::ffi::c_void));
    qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(psoc_priv)).pre_cac_work)) as *mut __qdf_work_t));
}

// source line 264
unsafe extern "C" fn pre_cac_get_vdev_id_handler(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    let mut vdev_priv: *mut pre_cac_vdev_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_vdev_priv);
    let mut vdev_id: *mut u8 = ((args) as *mut u8);
    vdev_priv = pre_cac_vdev_get_priv_fl(vdev, ((b"pre_cac_get_vdev_id_handler\0".as_ptr()) as *const u8), (((271 as i32)) as u32));
    if (!(!(vdev_priv).is_null())) {
        return;
    }
    if (*(vdev_priv)).is_pre_cac_on {
        (*(vdev_id)) = ((*(vdev)).vdev_objmgr).vdev_id;
    }
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_get_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: *mut u8) {
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(pre_cac_get_vdev_id_handler), ((vdev_id) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((96 as i32)) as u32));
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_validate_and_get_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq: u32, mut pre_cac_chan_freq: *mut u32, mut cac_ch_width: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut len: u32 = 0 as u32;
    let mut pcl_weights: [u8; 102] = core::mem::zeroed::<[u8; 102]>();
    let mut freq_list: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut weight_len: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut is_ch_dfs: bool = false;
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                psoc = wlan_pdev_get_psoc(pdev);
                len = (((100 as i32)) as u32);
                pcl_weights = { let mut __init: [u8; 102] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
                freq_list = { let mut __init: [u32; 102] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
                weight_len = (0 as u32);
                is_ch_dfs = ((0 as i32)) != 0;
                pre_cac_stop(psoc);
                if pre_cac_is_active(psoc) {
                    qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pre cac is already in progress\0".as_ptr()) as *const u8), ((b"pre_cac_validate_and_get_freq\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                if (!((!((chan_freq) != 0)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                status = policy_mgr_get_valid_chans(psoc, (((&raw mut (freq_list))) as *mut u32), (((&raw mut (len))) as *mut u32));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get channel list\0".as_ptr()) as *const u8), ((b"pre_cac_validate_and_get_freq\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                policy_mgr_update_with_safe_channel_list(psoc, (((&raw mut (freq_list))) as *mut u32), (((&raw mut (len))) as *mut u32), (((&raw mut (pcl_weights))) as *mut u8), weight_len);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: try_next_bw
            1 => {
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (len))) { break '__kf_loop_1; }
                        is_ch_dfs = ((0 as i32)) != 0;
                        qdf_mem_zero((((((&raw mut (ch_params))) as *mut ch_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
                        (ch_params).ch_width = cac_ch_width;
                        wlan_reg_set_create_punc_bitmap((((&raw mut (ch_params))) as *mut ch_params), ((1 as i32)) != 0);
                        if (((((wlan_reg_is_5ghz_ch_freq((*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0) && (((wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize)), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32))) == ((((2 as i32)) as u32))))) {
                            is_ch_dfs = ((1 as i32)) != 0;
                        }
                        if is_ch_dfs {
                            (*(pre_cac_chan_freq)) = (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize));
                            break '__kf_loop_1;
                        }
                    }
                }
                if (((((((*(pre_cac_chan_freq))) == ((0 as u32)))) && (((cac_ch_width) != ((0 as u32)))))) && (((wlan_get_next_lower_bandwidth(cac_ch_width)) != ((((8 as i32)) as u32))))) {
                    cac_ch_width = wlan_get_next_lower_bandwidth(cac_ch_width);
                    qdf_trace_msg((((152 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: try next bw %d\0".as_ptr()) as *const u8), ((b"pre_cac_validate_and_get_freq\0".as_ptr()) as *const u8), cac_ch_width);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (((*(pre_cac_chan_freq))) == ((0 as u32))) {
                    qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to find outdoor channel\0".as_ptr()) as *const u8), ((b"pre_cac_validate_and_get_freq\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                __kforge_lbl = 3; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_0
            2 => {
                {
                    qdf_mem_zero((((((&raw mut (ch_params))) as *mut ch_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
                    (ch_params).ch_width = cac_ch_width;
                    wlan_reg_set_create_punc_bitmap((((&raw mut (ch_params))) as *mut ch_params), ((1 as i32)) != 0);
                    if (((((wlan_reg_is_5ghz_ch_freq(chan_freq)) as i32)) != 0) && (((wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, chan_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32))) == ((((2 as i32)) as u32))))) {
                        is_ch_dfs = ((1 as i32)) != 0;
                    }
                    if (((!(wlan_mlme_is_channel_valid(psoc, chan_freq)))) || ((!(is_ch_dfs)))) {
                        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel for pre cac:%d dfs %d\0".as_ptr()) as *const u8), ((b"pre_cac_validate_and_get_freq\0".as_ptr()) as *const u8), chan_freq, ((is_ch_dfs) as i32));
                        return ((22 as i32)).wrapping_neg();
                    }
                    (*(pre_cac_chan_freq)) = chan_freq;
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            3 => {
                qdf_trace_msg((((152 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: selected pre cac channel:%d bw %d\0".as_ptr()) as *const u8), ((b"pre_cac_validate_and_get_freq\0".as_ptr()) as *const u8), (*(pre_cac_chan_freq)), cac_ch_width);
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 389
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_set_status(mut vdev: *mut wlan_objmgr_vdev, mut status: bool) -> u32 {
    let mut vdev_priv: *mut pre_cac_vdev_priv = pre_cac_vdev_get_priv_fl(vdev, ((b"pre_cac_set_status\0".as_ptr()) as *const u8), (((393 as i32)) as u32));
    if (!(!(vdev_priv).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(vdev_priv)).is_pre_cac_on = status;
    return (0 as u32);
}

// source line 402
unsafe extern "C" fn pre_cac_is_active_vdev_handler(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    let mut vdev_priv: *mut pre_cac_vdev_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_vdev_priv);
    let mut is_pre_cac_on: *mut bool = ((args) as *mut bool);
    vdev_priv = pre_cac_vdev_get_priv_fl(vdev, ((b"pre_cac_is_active_vdev_handler\0".as_ptr()) as *const u8), (((409 as i32)) as u32));
    if (!(!(vdev_priv).is_null())) {
        return;
    }
    if (*(vdev_priv)).is_pre_cac_on {
        (*(is_pre_cac_on)) = (*(vdev_priv)).is_pre_cac_on;
    }
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_is_active(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut is_pre_cac_on: bool = ((0 as i32)) != 0;
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(pre_cac_is_active_vdev_handler), (((((&raw mut (is_pre_cac_on))) as *mut bool)) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((96 as i32)) as u32));
    return is_pre_cac_on;
}

// source line 427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_clear_work(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_priv: *mut pre_cac_psoc_priv = pre_cac_psoc_get_priv_fl(psoc, ((b"pre_cac_clear_work\0".as_ptr()) as *const u8), (((429 as i32)) as u32));
    if (!(!(psoc_priv).is_null())) {
        return;
    }
    ((*(psoc_priv)).pre_cac_work).r#fn = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
    ((*(psoc_priv)).pre_cac_work).arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return;
}

// source line 441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_vdev_get_priv_fl(mut vdev: *mut wlan_objmgr_vdev, mut func: *const u8, mut line: u32) -> *mut pre_cac_vdev_priv {
    let mut vdev_priv: *mut pre_cac_vdev_priv = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((45 as i32)) as u32))) as *mut pre_cac_vdev_priv);
    if (!(!(vdev_priv).is_null())) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:%u: vdev id: %d, vdev_priv is NULL\0".as_ptr()) as *const u8), func, line, ((wlan_vdev_get_id(vdev)) as i32));
    }
    return vdev_priv;
}

// source line 457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_psoc_get_priv_fl(mut psoc: *mut wlan_objmgr_psoc, mut func: *const u8, mut line: u32) -> *mut pre_cac_psoc_priv {
    let mut psoc_priv: *mut pre_cac_psoc_priv = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((45 as i32)) as u32))) as *mut pre_cac_psoc_priv);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:%u: psoc_priv is NULL\0".as_ptr()) as *const u8), func, line);
    }
    return psoc_priv;
}

// source line 470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_set_osif_cb(mut osif_pre_cac_ops: *mut pre_cac_ops) {
    glbl_pre_cac_ops = osif_pre_cac_ops;
}

// source line 476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_vdev_create_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut vdev_priv: *mut pre_cac_vdev_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_vdev_priv);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        '__lbl_free_vdev_priv: {
            vdev_priv = ((__qdf_mem_malloc((12u64), ((b"pre_cac_vdev_create_notification\0".as_ptr()) as *const u8), (((481 as i32)) as u32))) as *mut pre_cac_vdev_priv);
            if (!(!(vdev_priv).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_exit;
            }
            status = wlan_objmgr_vdev_component_obj_attach(vdev, (((45 as i32)) as u32), ((vdev_priv) as *mut core::ffi::c_void), (0 as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach priv with vdev\0".as_ptr()) as *const u8), ((b"pre_cac_vdev_create_notification\0".as_ptr()) as *const u8));
                break '__lbl_free_vdev_priv;
            }
            break '__lbl_exit;
        } // label: free_vdev_priv
        __qdf_mem_free(((vdev_priv) as *mut core::ffi::c_void));
        status = (((4 as i32)) as u32);
    } // label: exit
    return status;
    0 as u32
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_vdev_destroy_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut vdev_priv: *mut pre_cac_vdev_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_vdev_priv);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        vdev_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_vdev_priv);
        status = (((16 as i32)) as u32);
        vdev_priv = pre_cac_vdev_get_priv_fl(vdev, ((b"pre_cac_vdev_destroy_notification\0".as_ptr()) as *const u8), (((510 as i32)) as u32));
        if (!(!(vdev_priv).is_null())) {
            qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev priv is NULL\0".as_ptr()) as *const u8), ((b"pre_cac_vdev_destroy_notification\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        status = wlan_objmgr_vdev_component_obj_detach(vdev, (((45 as i32)) as u32), ((vdev_priv) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach priv with vdev\0".as_ptr()) as *const u8), ((b"pre_cac_vdev_destroy_notification\0".as_ptr()) as *const u8));
        }
        __qdf_mem_free(((vdev_priv) as *mut core::ffi::c_void));
        vdev_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_vdev_priv);
    } // label: exit
    return status;
    0 as u32
}

// source line 544
#[inline(always)]
unsafe extern "C" fn dnw_cfg_init(mut pdev: *mut wlan_objmgr_pdev, mut pdev_priv: *mut pre_cac_pdev_priv) {
}

// source line 551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_pdev_create_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut pdev_priv: *mut pre_cac_pdev_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_pdev_priv);
    let mut status: u32 = 0 as u32;
    '__lbl_free_pdev_priv: {
        pdev_priv = ((__qdf_mem_malloc((8u64), ((b"pre_cac_pdev_create_notification\0".as_ptr()) as *const u8), (((556 as i32)) as u32))) as *mut pre_cac_pdev_priv);
        if (!(!(pdev_priv).is_null())) {
            return (((2 as i32)) as u32);
        }
        status = wlan_objmgr_pdev_component_obj_attach(pdev, (((45 as i32)) as u32), ((pdev_priv) as *mut core::ffi::c_void), (0 as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach pdev component obj\0".as_ptr()) as *const u8), ((b"pre_cac_pdev_create_notification\0".as_ptr()) as *const u8));
            break '__lbl_free_pdev_priv;
        }
        (*(pdev_priv)).pdev = pdev;
        dnw_cfg_init(pdev, pdev_priv);
        return status;
    } // label: free_pdev_priv
    __qdf_mem_free(((pdev_priv) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_pdev_destroy_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut pdev_priv: *mut pre_cac_pdev_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_pdev_priv);
    let mut status: u32 = 0 as u32;
    pdev_priv = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((45 as i32)) as u32))) as *mut pre_cac_pdev_priv);
    if (!(!(pdev_priv).is_null())) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev priv is NULL\0".as_ptr()) as *const u8), ((b"pre_cac_pdev_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_pdev_component_obj_detach(pdev, (((45 as i32)) as u32), ((pdev_priv) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach pdev component obj\0".as_ptr()) as *const u8), ((b"pre_cac_pdev_destroy_notification\0".as_ptr()) as *const u8));
        return status;
    }
    __qdf_mem_free(((pdev_priv) as *mut core::ffi::c_void));
    return status;
}

// source line 603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_psoc_create_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_priv: *mut pre_cac_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_psoc_priv);
    let mut status: u32 = 0 as u32;
    '__lbl_free_psoc_priv: {
        psoc_priv = ((__qdf_mem_malloc((56u64), ((b"pre_cac_psoc_create_notification\0".as_ptr()) as *const u8), (((608 as i32)) as u32))) as *mut pre_cac_psoc_priv);
        if (!(!(psoc_priv).is_null())) {
            return (((2 as i32)) as u32);
        }
        status = wlan_objmgr_psoc_component_obj_attach(psoc, (((45 as i32)) as u32), ((psoc_priv) as *mut core::ffi::c_void), (0 as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach psoc component obj\0".as_ptr()) as *const u8), ((b"pre_cac_psoc_create_notification\0".as_ptr()) as *const u8));
            break '__lbl_free_psoc_priv;
        }
        return status;
    } // label: free_psoc_priv
    __qdf_mem_free(((psoc_priv) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_psoc_destroy_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_priv: *mut pre_cac_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pre_cac_psoc_priv);
    let mut status: u32 = 0 as u32;
    psoc_priv = pre_cac_psoc_get_priv_fl(psoc, ((b"pre_cac_psoc_destroy_notification\0".as_ptr()) as *const u8), (((633 as i32)) as u32));
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"pre_cac_psoc_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((45 as i32)) as u32), ((psoc_priv) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach psoc component obj\0".as_ptr()) as *const u8), ((b"pre_cac_psoc_destroy_notification\0".as_ptr()) as *const u8));
        return status;
    }
    __qdf_mem_free(((psoc_priv) as *mut core::ffi::c_void));
    return status;
}

// source line 651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_fail_destroy_psoc: {
        '__lbl_fail_create_pdev: {
            '__lbl_fail_destroy_pdev: {
                '__lbl_fail_create_vdev: {
                    '__lbl_fail_destroy_vdev: {
                        status = wlan_objmgr_register_psoc_create_handler((((45 as i32)) as u32), Some(pre_cac_psoc_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc create handler\0".as_ptr()) as *const u8), ((b"pre_cac_init\0".as_ptr()) as *const u8));
                            return status;
                        }
                        status = wlan_objmgr_register_psoc_destroy_handler((((45 as i32)) as u32), Some(pre_cac_psoc_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc delete handler\0".as_ptr()) as *const u8), ((b"pre_cac_init\0".as_ptr()) as *const u8));
                            break '__lbl_fail_destroy_psoc;
                        }
                        status = wlan_objmgr_register_pdev_create_handler((((45 as i32)) as u32), Some(pre_cac_pdev_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register pdev create handler\0".as_ptr()) as *const u8), ((b"pre_cac_init\0".as_ptr()) as *const u8));
                            break '__lbl_fail_create_pdev;
                        }
                        status = wlan_objmgr_register_pdev_destroy_handler((((45 as i32)) as u32), Some(pre_cac_pdev_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register pdev delete handler\0".as_ptr()) as *const u8), ((b"pre_cac_init\0".as_ptr()) as *const u8));
                            break '__lbl_fail_destroy_pdev;
                        }
                        status = wlan_objmgr_register_vdev_create_handler((((45 as i32)) as u32), Some(pre_cac_vdev_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register vdev create handler\0".as_ptr()) as *const u8), ((b"pre_cac_init\0".as_ptr()) as *const u8));
                            break '__lbl_fail_create_vdev;
                        }
                        status = wlan_objmgr_register_vdev_destroy_handler((((45 as i32)) as u32), Some(pre_cac_vdev_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register vdev destroy handler\0".as_ptr()) as *const u8), ((b"pre_cac_init\0".as_ptr()) as *const u8));
                            break '__lbl_fail_destroy_vdev;
                        }
                        return status;
                    } // label: fail_destroy_vdev
                    wlan_objmgr_unregister_vdev_create_handler((((45 as i32)) as u32), Some(pre_cac_vdev_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } // label: fail_create_vdev
                wlan_objmgr_unregister_pdev_destroy_handler((((45 as i32)) as u32), Some(pre_cac_pdev_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: fail_destroy_pdev
            wlan_objmgr_unregister_pdev_create_handler((((45 as i32)) as u32), Some(pre_cac_pdev_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: fail_create_pdev
        wlan_objmgr_unregister_psoc_destroy_handler((((45 as i32)) as u32), Some(pre_cac_psoc_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: fail_destroy_psoc
    wlan_objmgr_unregister_psoc_create_handler((((45 as i32)) as u32), Some(pre_cac_psoc_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pre_cac_deinit() {
    let mut status: u32 = wlan_objmgr_unregister_vdev_destroy_handler((((45 as i32)) as u32), Some(pre_cac_vdev_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev destroy handler\0".as_ptr()) as *const u8), ((b"pre_cac_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_vdev_create_handler((((45 as i32)) as u32), Some(pre_cac_vdev_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev create handler\0".as_ptr()) as *const u8), ((b"pre_cac_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_pdev_destroy_handler((((45 as i32)) as u32), Some(pre_cac_pdev_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister pdev destroy handler\0".as_ptr()) as *const u8), ((b"pre_cac_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_pdev_create_handler((((45 as i32)) as u32), Some(pre_cac_pdev_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister pdev create handler\0".as_ptr()) as *const u8), ((b"pre_cac_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((45 as i32)) as u32), Some(pre_cac_psoc_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc destroy handler\0".as_ptr()) as *const u8), ((b"pre_cac_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((45 as i32)) as u32), Some(pre_cac_psoc_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((152 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc create handler\0".as_ptr()) as *const u8), ((b"pre_cac_deinit\0".as_ptr()) as *const u8));
    }
}

