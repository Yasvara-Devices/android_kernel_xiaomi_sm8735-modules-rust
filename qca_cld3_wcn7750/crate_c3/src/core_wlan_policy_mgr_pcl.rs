// ===========================================================================
// LAYER 1: Module Core Logic — wlan_policy_mgr_pcl
// Source: qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/src/wlan_policy_mgr_pcl.c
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
    pub static first_connection_pcl_table: [[u32; 3]; 8] = unsafe { { let mut __init: [[u32; 3]; 8] = core::mem::zeroed();
__init[0][0] = (0 as u32);
__init[0][1] = (0 as u32);
__init[0][2] = (0 as u32);
__init[1][0] = (((2 as i32)) as u32);
__init[1][1] = (((2 as i32)) as u32);
__init[1][2] = (((2 as i32)) as u32);
__init[2][0] = (((2 as i32)) as u32);
__init[2][1] = (((2 as i32)) as u32);
__init[2][2] = (((2 as i32)) as u32);
__init[3][0] = (((2 as i32)) as u32);
__init[3][1] = (((2 as i32)) as u32);
__init[3][2] = (((2 as i32)) as u32);
__init[5][0] = (((2 as i32)) as u32);
__init[5][1] = (((2 as i32)) as u32);
__init[5][2] = (((2 as i32)) as u32);
__init[6][0] = (((2 as i32)) as u32);
__init[6][1] = (((2 as i32)) as u32);
__init[6][2] = (((2 as i32)) as u32);
__init[7][0] = (0 as u32);
__init[7][1] = (0 as u32);
__init[7][2] = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut second_connection_pcl_dbs_table: *mut [[[u32; 3]; 8]; 25] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[[u32; 3]; 8]; 25]);
    #[unsafe(no_mangle)]
    pub static mut second_connection_pcl_non_dbs_table: *mut [[[u32; 3]; 8]; 25] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[[u32; 3]; 8]; 25]);
    #[unsafe(no_mangle)]
    pub static mut third_connection_pcl_dbs_table: *mut [[[u32; 3]; 8]; 164] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[[u32; 3]; 8]; 164]);
    #[unsafe(no_mangle)]
    pub static mut third_connection_pcl_non_dbs_table: *mut [[[u32; 3]; 8]; 164] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[[u32; 3]; 8]; 164]);
    #[unsafe(no_mangle)]
    pub static mut next_action_two_connection_table: *mut [[u32; 2]; 25] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[u32; 2]; 25]);
    #[unsafe(no_mangle)]
    pub static mut next_action_three_connection_table: *mut [[u32; 2]; 164] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[u32; 2]; 164]);
    #[unsafe(no_mangle)]
    pub static mut next_action_four_connection_table: *mut [[u32; 2]; 34] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[u32; 2]; 34]);
    #[unsafe(no_mangle)]
    pub static mut next_action_two_connection_2x2_2g_1x1_5g_table: *mut [[u32; 2]; 25] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[u32; 2]; 25]);
    #[unsafe(no_mangle)]
    pub static mut next_action_three_connection_2x2_2g_1x1_5g_table: *mut [[u32; 2]; 164] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[u32; 2]; 164]);
}
pub use __globals::first_connection_pcl_table;
pub use __globals::second_connection_pcl_dbs_table;
pub use __globals::second_connection_pcl_non_dbs_table;
pub use __globals::third_connection_pcl_dbs_table;
pub use __globals::third_connection_pcl_non_dbs_table;
pub use __globals::next_action_two_connection_table;
pub use __globals::next_action_three_connection_table;
pub use __globals::next_action_four_connection_table;
pub use __globals::next_action_two_connection_2x2_2g_1x1_5g_table;
pub use __globals::next_action_three_connection_2x2_2g_1x1_5g_table;

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_pcl_for_existing_conn(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut pcl_ch: *mut u32, mut len: *mut u32, mut pcl_weight: *mut u8, mut weight_len: u32, mut all_matching_cxn_to_del: bool, mut vdev_id: u8) -> u32 {
    let mut info: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init[0].mode = (0 as u32);
__init };
    let mut num_cxn_del: u8 = (0 as u8);
    let mut status: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"get pcl for existing conn:%d\0".as_ptr()) as *const u8), mode);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl_for_existing_conn\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(len)) = (0 as u32);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((policy_mgr_mode_specific_connection_count(psoc, mode, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) > ((0 as u32))) {
        policy_mgr_store_and_del_conn_info(psoc, mode, all_matching_cxn_to_del, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del))) as *mut u8));
        status = policy_mgr_get_pcl(psoc, mode, pcl_ch, len, pcl_weight, weight_len, vdev_id);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Get PCL to FW for mode:%d\0".as_ptr()) as *const u8), mode);
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_cxn_del);
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return status;
}

// source line 143
unsafe extern "C" fn policy_mgr_get_pcl_concurrent_connetions(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut vdev_id: u8, mut vdev_ids: *mut u8, mut vdev_ids_size: u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut num_related: u32 = 0 as u32;
    let mut is_ml_sta: bool = false;
    let mut has_same_band: bool = false;
    let mut vdev_id_with_diff_band: u8 = 0 as u8;
    let mut num_ml: u8 = 0 as u8;
    let mut num_non_ml: u8 = 0 as u8;
    let mut ml_vdev_id: u8 = 0 as u8;
    let mut ml_idx: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut non_ml_idx: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut freq: u32 = 0 as u32;
    let mut ml_freq: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    '__lbl_out: {
        num_related = (0 as u32);
        has_same_band = ((0 as i32)) != 0;
        vdev_id_with_diff_band = (((255 as i32)) as u8);
        num_ml = (0 as u8);
        num_non_ml = (0 as u8);
        ml_idx = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        non_ml_idx = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        vdev_id_list = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        freq_list = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        freq = (0 as u32);
        if (((!(!(vdev_ids).is_null()))) || ((!((vdev_ids_size) != 0)))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameters\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl_concurrent_connetions\0".as_ptr()) as *const u8));
            return num_related;
        }
        if ((mode) != ((0 as u32))) {
            (*(vdev_ids).wrapping_offset(((0 as i32)) as isize)) = vdev_id;
            return (((1 as i32)) as u32);
        }
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl_concurrent_connetions\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is not present\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl_concurrent_connetions\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_out;
        }
        if wlan_vdev_mlme_is_link_sta_vdev(vdev) {
            wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
            __qdf_trace_noop((((79 as i32)) as u32), ((b"ignore ML STA link vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_out;
        }
        is_ml_sta = wlan_vdev_mlme_is_mlo_vdev(vdev);
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        policy_mgr_get_ml_and_non_ml_sta_count(psoc, (((&raw mut (num_ml))) as *mut u8), (((&raw mut (ml_idx))) as *mut u8), (((&raw mut (num_non_ml))) as *mut u8), (((&raw mut (non_ml_idx))) as *mut u8), (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < (((((num_non_ml) as i32)).wrapping_add(((num_ml) as i32)))))) && (((num_related) < (vdev_ids_size))))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == (((vdev_id) as i32))) {
                    (*(vdev_ids).wrapping_offset(({ let __old = num_related; let __nv = (__old).wrapping_add(1); num_related = __nv; __old }) as isize)) = vdev_id;
                    freq = (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize));
                    break '__kf_loop_1;
                }
            }
        }
        if (!((freq) != 0)) {
            break '__lbl_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < (((num_ml) as i32)))) && (((num_related) < (vdev_ids_size))))) { break '__kf_loop_2; }
                ml_vdev_id = (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset(((*((((&raw mut (ml_idx))) as *mut u8)).wrapping_offset((i) as isize))) as isize));
                if ((((ml_vdev_id) as i32)) == (((vdev_id) as i32))) {
                    continue '__kf_loop_2;
                }
                if is_ml_sta {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev_ids[%d]: %d\0".as_ptr()) as *const u8), num_related, ((ml_vdev_id) as i32));
                    (*(vdev_ids).wrapping_offset(({ let __old = num_related; let __nv = (__old).wrapping_add(1); num_related = __nv; __old }) as isize)) = ml_vdev_id;
                    continue '__kf_loop_2;
                }
                ml_freq = (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset(((*((((&raw mut (ml_idx))) as *mut u8)).wrapping_offset((i) as isize))) as isize));
                if ((((wlan_reg_is_24ghz_ch_freq(ml_freq)) as i32)) == (((wlan_reg_is_24ghz_ch_freq(freq)) as i32))) {
                    if (((((policy_mgr_are_sbs_chan(psoc, freq, ml_freq)) as i32)) != 0) && ((((wlan_cm_same_band_sta_allowed(psoc)) as i32)) != 0)) {
                        continue '__kf_loop_2;
                    }
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev_ids[%d]: %d\0".as_ptr()) as *const u8), num_related, ((ml_vdev_id) as i32));
                    (*(vdev_ids).wrapping_offset(({ let __old = num_related; let __nv = (__old).wrapping_add(1); num_related = __nv; __old }) as isize)) = ml_vdev_id;
                    has_same_band = ((1 as i32)) != 0;
                    break '__kf_loop_2;
                }
                vdev_id_with_diff_band = ml_vdev_id;
            }
        }
        if (((!(has_same_band))) && (((((vdev_id_with_diff_band) as i32)) != ((255 as i32))))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"vdev_ids[%d]: %d\0".as_ptr()) as *const u8), num_related, ((vdev_id_with_diff_band) as i32));
            if ((num_related) < (vdev_ids_size)) {
                (*(vdev_ids).wrapping_offset(({ let __old = num_related; let __nv = (__old).wrapping_add(1); num_related = __nv; __old }) as isize)) = vdev_id_with_diff_band;
            }
        }
    } // label: out
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return num_related;
    0 as u32
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_pcl_for_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut pcl_ch: *mut u32, mut len: *mut u32, mut pcl_weight: *mut u8, mut weight_len: u32, mut vdev_id: u8) -> u32 {
    let mut info: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed::<[policy_mgr_conc_connection_info; 4]>();
    let mut status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut ids: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut num_del: u8 = 0 as u8;
    let mut total_del: u8 = 0 as u8;
    let mut id_num: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    '__lbl_out: {
        info = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init[0].mode = (0 as u32);
__init };
        status = (0 as u32);
        num_del = (0 as u8);
        total_del = (0 as u8);
        id_num = (0 as u8);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"get pcl for existing conn:%d vdev id %d\0".as_ptr()) as *const u8), mode, ((vdev_id) as i32));
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl_for_vdev_id\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        id_num = ((policy_mgr_get_pcl_concurrent_connetions(psoc, mode, vdev_id, (((&raw mut (ids))) as *mut u8), (((4 as u64)) as u32))) as u8);
        if (((!((id_num) != 0))) || (((((id_num) as i32)) > ((4 as i32))))) {
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        (*(len)) = (0 as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((id_num) as i32)))) { break '__kf_loop_1; }
                policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, (((*((((&raw mut (ids))) as *mut u8)).wrapping_offset((i) as isize))) as u32), (((((((&raw mut (info))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_del))) as *mut u8));
                { let __old = total_del; let __nv = __old.wrapping_add(((((num_del) as i32)) as u8)); total_del = __nv; __nv };
            }
        }
        status = policy_mgr_get_pcl(psoc, mode, pcl_ch, len, pcl_weight, weight_len, vdev_id);
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Get PCL to FW for mode:%d\0".as_ptr()) as *const u8), mode);
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), total_del);
    } // label: out
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return status;
    0 as u32
}

// source line 338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_pcl_for_scc_in_same_mode(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut pcl_ch: *mut u32, mut len: *mut u32, mut pcl_weight: *mut u8, mut weight_len: u32, mut vdev_id: u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut info: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init[0].mode = (0 as u32);
__init };
    let mut vdev_freq: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut num_del: u8 = (0 as u8);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl_for_scc_in_same_mode\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = policy_mgr_get_chan_by_session_id(psoc, vdev_id, (((&raw mut (vdev_freq))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to get channel by vdev id %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl_for_scc_in_same_mode\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return status;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"get pcl for existing conn:%d vdev id %d\0".as_ptr()) as *const u8), mode, ((vdev_id) as i32));
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    policy_mgr_store_and_del_conn_info_by_chan_and_mode(psoc, vdev_freq, mode, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_del))) as *mut u8));
    status = policy_mgr_get_pcl(psoc, mode, pcl_ch, len, pcl_weight, weight_len, vdev_id);
    if ((((num_del) as i32)) > ((0 as i32))) {
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_del);
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return status;
}

// source line 383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn polic_mgr_send_pcl_to_fw(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32) {
    let mut conn_idx: u32 = (0 as u32);
    let mut mac_handle: *mut opaque_mac_handle = ((__cds_get_context((((52 as i32)) as u32), ((b"polic_mgr_send_pcl_to_fw\0".as_ptr()) as *const u8))) as *mut opaque_mac_handle);
    let mut vdev_id: u8 = (((255 as i32)) as u8);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"polic_mgr_send_pcl_to_fw\0".as_ptr()) as *const u8));
        return;
    }
    {
        conn_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_idx; let __nv = (__old).wrapping_add(1); conn_idx = __nv; __old }; }
            if !(((conn_idx) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            if (!(((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_idx) as isize))).mode) == ((0 as u32)))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_idx) as isize))).in_use) as i32)) != 0)))) {
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                continue '__kf_loop_1;
            }
            vdev_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_idx) as isize))).vdev_id) as u8);
            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            if ((((mode) == ((((1 as i32)) as u32)))) && ((((wlan_cm_roaming_in_progress((*(pm_ctx)).pdev, vdev_id)) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Roaming is in progress, don't stop RSO for vdev_id: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                continue '__kf_loop_1;
            }
            ((((*(pm_ctx)).sme_cbacks).sme_rso_stop_cb).unwrap_unchecked())(mac_handle, vdev_id, (((48 as i32)) as u8), (((32 as i32)) as u32));
            policy_mgr_set_pcl_for_existing_combo((*(pm_ctx)).psoc, (0 as u32), vdev_id);
            ((((*(pm_ctx)).sme_cbacks).sme_rso_start_cb).unwrap_unchecked())(mac_handle, vdev_id, (((43 as i32)) as u8), (((32 as i32)) as u32));
        }
    }
}

// source line 436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_decr_session_set_pcl(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut session_id: u8) {
    let mut qdf_status: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_decr_session_set_pcl\0".as_ptr()) as *const u8));
        return;
    }
    qdf_status = policy_mgr_decr_active_session(psoc, mode, session_id);
    if (!((((0 as u32)) == (qdf_status)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Invalid active session\0".as_ptr()) as *const u8));
        return;
    }
    if ((((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) > ((0 as u32)))) && (((mode) != ((0 as u32))))) {
        polic_mgr_send_pcl_to_fw(psoc, mode);
    }
    if policy_mgr_is_hw_dbs_capable(psoc) {
        policy_mgr_check_n_start_opportunistic_timer(psoc);
    }
    if ((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((3 as i32)) as u32))))) {
        ml_nlink_conn_change_notify(psoc, session_id, (((13 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    }
}

// source line 495
unsafe extern "C" fn policy_mgr_update_valid_ch_freq_list(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut reg_ch_list: *mut regulatory_channel, mut is_client: bool) {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = (0 as u32);
    let mut ch_freq: u32 = 0 as u32;
    let mut state: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            ch_freq = ((*(reg_ch_list).wrapping_offset((i) as isize))).center_freq;
            if is_client {
                state = wlan_reg_get_channel_state_for_pwrmode((*(pm_ctx)).pdev, ch_freq, (0 as i32));
            } else {
                state = wlan_reg_get_channel_state_from_secondary_list_for_freq((*(pm_ctx)).pdev, ch_freq);
            }
            if ((((state) != ((0 as u32)))) && (((state) != ((((4 as i32)) as u32))))) {
                (*((((&raw mut (*(pm_ctx)).valid_ch_freq_list)) as *mut u32)).wrapping_offset((j) as isize)) = ((*(reg_ch_list).wrapping_offset((i) as isize))).center_freq;
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            }
        }
    }
    (*(pm_ctx)).valid_ch_freq_list_count = j;
}

// source line 525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_freq_restriction_mask(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut freq_list: *mut ch_avoid_ind_type) {
    (*(pm_ctx)).restriction_mask = (*(freq_list)).restriction_mask;
}

// source line 532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_freq_restriction_mask(mut pm_ctx: *mut policy_mgr_psoc_priv_obj) -> u32 {
    return (*(pm_ctx)).restriction_mask;
}

// source line 539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_reg_chan_change_callback(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel, mut avoid_freq_ind: *mut avoid_freq_ind_data, mut arg: *mut core::ffi::c_void) {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: u32 = 0 as u32;
    let mut freq_list: *mut ch_avoid_ind_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_avoid_ind_type);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_reg_chan_change_callback\0".as_ptr()) as *const u8));
        return;
    }
    policy_mgr_update_valid_ch_freq_list(pm_ctx, chan_list, ((0 as i32)) != 0);
    if (!(!(avoid_freq_ind).is_null())) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"avoid_freq_ind NULL\0".as_ptr()) as *const u8));
        return;
    }
    (*(pm_ctx)).unsafe_channel_count = (((if ((((((*(avoid_freq_ind)).chan_list).chan_cnt) as i32)) >= ((102 as i32))) { (102 as i32) } else { ((((*(avoid_freq_ind)).chan_list).chan_cnt) as i32) })) as u16);
    freq_list = (((&raw mut (*(avoid_freq_ind)).freq_list)) as *mut ch_avoid_ind_type);
    policy_mgr_set_freq_restriction_mask(pm_ctx, freq_list);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(pm_ctx)).unsafe_channel_count) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(pm_ctx)).unsafe_channel_list)) as *mut u32)).wrapping_offset((i) as isize)) = (((*((((&raw mut ((*(avoid_freq_ind)).chan_list).chan_freq_list)) as *mut u16)).wrapping_offset((i) as isize))) as u32);
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Channel list update, received %d avoided channels\0".as_ptr()) as *const u8), (((*(pm_ctx)).unsafe_channel_count) as i32));
}

// source line 582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_init_chan_avoidance(mut psoc: *mut wlan_objmgr_psoc, mut chan_freq_list: *mut u32, mut chan_cnt: u16) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_init_chan_avoidance\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pm_ctx)).unsafe_channel_count = (((if ((((chan_cnt) as i32)) >= ((102 as i32))) { (102 as i32) } else { ((chan_cnt) as i32) })) as u16);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(pm_ctx)).unsafe_channel_count) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(pm_ctx)).unsafe_channel_list)) as *mut u32)).wrapping_offset((i) as isize)) = (*(chan_freq_list).wrapping_offset((i) as isize));
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Channel list init, received %d avoided channels\0".as_ptr()) as *const u8), (((*(pm_ctx)).unsafe_channel_count) as i32));
    return (0 as u32);
}

// source line 607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_update_with_safe_channel_list(mut psoc: *mut wlan_objmgr_psoc, mut pcl_channels: *mut u32, mut len: *mut u32, mut weight_list: *mut u8, mut weight_len: u32) {
    let mut current_channel_list: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut org_weight_list: [u8; 102] = core::mem::zeroed::<[u8; 102]>();
    let mut is_unsafe: u8 = (((1 as i32)) as u8);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut safe_channel_count: u32 = (0 as u32);
    let mut current_channel_count: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut scc_on_lte_coex: u8 = (0 as u8);
    let mut nan_2g_freq: u32 = 0 as u32;
    let mut nan_5g_freq: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_update_with_safe_channel_list\0".as_ptr()) as *const u8));
        return;
    }
    if !(len).is_null() {
        current_channel_count = (if (((*(len))) < ((((102 as i32)) as u32))) { (*(len)) } else { (((102 as i32)) as u32) });
    } else {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid number of channel length\0".as_ptr()) as *const u8), ((b"policy_mgr_update_with_safe_channel_list\0".as_ptr()) as *const u8));
        return;
    }
    if (!(((*(pm_ctx)).unsafe_channel_count) != 0)) {
        return;
    }
    qdf_mem_copy((((((&raw mut (current_channel_list))) as *mut u32)) as *mut core::ffi::c_void), ((pcl_channels) as *const core::ffi::c_void), ((((((current_channel_count) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_zero(((pcl_channels) as *mut core::ffi::c_void), ((((((current_channel_count) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_copy((((((&raw mut (org_weight_list))) as *mut u8)) as *mut core::ffi::c_void), ((weight_list) as *const core::ffi::c_void), (((102 as i32)) as u32));
    qdf_mem_zero(((weight_list) as *mut core::ffi::c_void), weight_len);
    policy_mgr_get_sta_sap_scc_lte_coex_chnl(psoc, (((&raw mut (scc_on_lte_coex))) as *mut u8));
    nan_2g_freq = policy_mgr_mode_specific_get_channel((*(pm_ctx)).psoc, (((5 as i32)) as u32));
    nan_5g_freq = wlan_nan_get_5ghz_social_ch_freq((*(pm_ctx)).pdev);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (current_channel_count))) { break '__kf_loop_1; }
            is_unsafe = (0 as u8);
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((((*(pm_ctx)).unsafe_channel_count) as i32)))) { break '__kf_loop_2; }
                    if (((*((((&raw mut (current_channel_list))) as *mut u32)).wrapping_offset((i) as isize))) == ((*((((&raw mut (*(pm_ctx)).unsafe_channel_list)) as *mut u32)).wrapping_offset((j) as isize)))) {
                        is_unsafe = (((1 as i32)) as u8);
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"CH %d is not safe\0".as_ptr()) as *const u8), (*((((&raw mut (current_channel_list))) as *mut u32)).wrapping_offset((i) as isize)));
                        break '__kf_loop_2;
                    }
                }
            }
            if (((((((is_unsafe) as i32)) != 0) && ((((scc_on_lte_coex) as i32)) != 0))) && ((((policy_mgr_is_sta_sap_scc(psoc, (*((((&raw mut (current_channel_list))) as *mut u32)).wrapping_offset((i) as isize)), ((0 as i32)) != 0)) as i32)) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"CH %d unsafe ignored when STA present on it\0".as_ptr()) as *const u8), (*((((&raw mut (current_channel_list))) as *mut u32)).wrapping_offset((i) as isize)));
                is_unsafe = (0 as u8);
            } else {
                if (((((((((is_unsafe) as i32)) != 0) && (((((nan_2g_freq) == ((*((((&raw mut (current_channel_list))) as *mut u32)).wrapping_offset((i) as isize))))) || (((nan_5g_freq) == ((*((((&raw mut (current_channel_list))) as *mut u32)).wrapping_offset((i) as isize))))))))) && ((((policy_mgr_is_force_scc((*(pm_ctx)).psoc)) as i32)) != 0))) && ((((policy_mgr_get_nan_sap_scc_on_lte_coex_chnl((*(pm_ctx)).psoc)) as i32)) != 0)) {
                    is_unsafe = (0 as u8);
                }
            }
            if (!((is_unsafe) != 0)) {
                (*(pcl_channels).wrapping_offset((safe_channel_count) as isize)) = (*((((&raw mut (current_channel_list))) as *mut u32)).wrapping_offset((i) as isize));
                if ((safe_channel_count) < (weight_len)) {
                    (*(weight_list).wrapping_offset((safe_channel_count) as isize)) = (*((((&raw mut (org_weight_list))) as *mut u8)).wrapping_offset((i) as isize));
                }
                { let __old = safe_channel_count; let __nv = (__old).wrapping_add(1); safe_channel_count = __nv; __old };
            }
        }
    }
    (*(len)) = safe_channel_count;
    return;
}

// source line 692
unsafe extern "C" fn policy_mgr_modify_pcl_based_on_enabled_channels(mut psoc: *mut wlan_objmgr_psoc, mut pcl_list_org: *mut u32, mut weight_list_org: *mut u8, mut pcl_len_org: *mut u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut pcl_len: u32 = (0 as u32);
    let mut allow_go_scc_on_dfs_chn: bool = ((0 as i32)) != 0;
    let mut dfs_master_capable: bool = ((0 as i32)) != 0;
    let mut sta_sap_scc_on_dfs_chnl: u8 = (0 as u8);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: context is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_pcl_based_on_enabled_channels\0".as_ptr()) as *const u8));
        return status;
    }
    status = ucfg_mlme_get_dfs_master_capability(psoc, (((&raw mut (dfs_master_capable))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get dfs master capable\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_pcl_based_on_enabled_channels\0".as_ptr()) as *const u8));
        return status;
    }
    status = policy_mgr_get_sta_sap_scc_on_dfs_chnl(psoc, (((&raw mut (sta_sap_scc_on_dfs_chnl))) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get sta_sap_scc_on_dfs_chnl\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_pcl_based_on_enabled_channels\0".as_ptr()) as *const u8));
        return status;
    }
    if (((((((dfs_master_capable) as i32)) != 0) && ((((sta_sap_scc_on_dfs_chnl) as i32)) != 0))) && (((((((*(pm_ctx)).cfg).go_force_scc) as i32)) == ((1 as i32))))) {
        allow_go_scc_on_dfs_chn = ((1 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pcl_len_org))))) { break '__kf_loop_1; }
            if (((!(wlan_reg_is_passive_or_disable_for_pwrmode((*(pm_ctx)).pdev, (*(pcl_list_org).wrapping_offset((i) as isize)), (0 as i32))))) || ((((((allow_go_scc_on_dfs_chn) as i32)) != 0) && ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, (*(pcl_list_org).wrapping_offset((i) as isize)))) as i32)) != 0)))) {
                (*(pcl_list_org).wrapping_offset((pcl_len) as isize)) = (*(pcl_list_org).wrapping_offset((i) as isize));
                (*(weight_list_org).wrapping_offset(({ let __old = pcl_len; let __nv = (__old).wrapping_add(1); pcl_len = __nv; __old }) as isize)) = (*(weight_list_org).wrapping_offset((i) as isize));
            }
        }
    }
    (*(pcl_len_org)) = pcl_len;
    return (0 as u32);
}

// source line 744
unsafe extern "C" fn policy_mgr_modify_pcl_based_on_dnbs(mut psoc: *mut wlan_objmgr_psoc, mut pcl_list_org: *mut u32, mut weight_list_org: *mut u8, mut pcl_len_org: *mut u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut pcl_len: u32 = (0 as u32);
    let mut pcl_list: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut weight_list: [u8; 102] = core::mem::zeroed::<[u8; 102]>();
    let mut ok: bool = false;
    let mut status: u32 = (((16 as i32)) as u32);
    if (((*(pcl_len_org))) > ((((102 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PCL List Length %d\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_pcl_based_on_dnbs\0".as_ptr()) as *const u8), (*(pcl_len_org)));
        return status;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pcl_len_org))))) { break '__kf_loop_1; }
            status = policy_mgr_is_chan_ok_for_dnbs(psoc, (*(pcl_list_org).wrapping_offset((i) as isize)), (((&raw mut (ok))) as *mut bool));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not able to check DNBS eligibility\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_pcl_based_on_dnbs\0".as_ptr()) as *const u8));
                return status;
            }
            if ok {
                (*((((&raw mut (pcl_list))) as *mut u32)).wrapping_offset((pcl_len) as isize)) = (*(pcl_list_org).wrapping_offset((i) as isize));
                (*((((&raw mut (weight_list))) as *mut u8)).wrapping_offset(({ let __old = pcl_len; let __nv = (__old).wrapping_add(1); pcl_len = __nv; __old }) as isize)) = (*(weight_list_org).wrapping_offset((i) as isize));
            }
        }
    }
    qdf_mem_zero(((pcl_list_org) as *mut core::ffi::c_void), (((((((*(pcl_len_org))) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_zero(((weight_list_org) as *mut core::ffi::c_void), (*(pcl_len_org)));
    qdf_mem_copy(((pcl_list_org) as *mut core::ffi::c_void), (((((&raw mut (pcl_list))) as *mut u32)) as *const core::ffi::c_void), ((((((pcl_len) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_copy(((weight_list_org) as *mut core::ffi::c_void), (((((&raw mut (weight_list))) as *mut u8)) as *const core::ffi::c_void), pcl_len);
    (*(pcl_len_org)) = pcl_len;
    return (0 as u32);
}

// source line 783
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_channel(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut vdev_id: *mut u32) -> u32 {
    let mut idx: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_channel\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if ((mode) >= ((((8 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: incorrect mode\0".as_ptr()) as *const u8), ((b"policy_mgr_get_channel\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
            if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((idx) as isize))).mode) == (mode))) && ((((!(!(vdev_id).is_null()))) || ((((*(vdev_id))) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((idx) as isize))).vdev_id))))))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((idx) as isize))).in_use) as i32)) != 0)) {
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                return ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((idx) as isize))).freq;
            }
            qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        }
    }
    return (0 as u32);
}

// source line 816
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_skip_dfs_ch(mut psoc: *mut wlan_objmgr_psoc, mut skip_dfs_channel: *mut bool) -> u32 {
    let mut sta_sap_scc_on_dfs_chan: bool = false;
    let mut dfs_master_capable: bool = false;
    let mut status: u32 = ucfg_mlme_get_dfs_master_capability(psoc, (((&raw mut (dfs_master_capable))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get dfs master capable\0".as_ptr()) as *const u8), ((b"policy_mgr_skip_dfs_ch\0".as_ptr()) as *const u8));
        return status;
    }
    (*(skip_dfs_channel)) = ((0 as i32)) != 0;
    if (!(dfs_master_capable)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"skip DFS ch for SAP/Go dfs master cap %d\0".as_ptr()) as *const u8), ((dfs_master_capable) as i32));
        (*(skip_dfs_channel)) = ((1 as i32)) != 0;
        return (0 as u32);
    }
    sta_sap_scc_on_dfs_chan = policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan(psoc);
    if policy_mgr_is_hw_dbs_capable(psoc) {
        if (((((((policy_mgr_is_special_mode_active_5g(psoc, (((2 as i32)) as u32))) as i32)) != 0) || ((((policy_mgr_is_special_mode_active_5g(psoc, (0 as u32))) as i32)) != 0))) && ((!(sta_sap_scc_on_dfs_chan)))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"skip DFS ch from pcl for DBS SAP/Go\0".as_ptr()) as *const u8));
            (*(skip_dfs_channel)) = ((1 as i32)) != 0;
        }
    } else {
        if ((((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) > ((0 as u32)))) && ((!(sta_sap_scc_on_dfs_chan)))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"skip DFS ch from pcl for non-DBS SAP/Go\0".as_ptr()) as *const u8));
            (*(skip_dfs_channel)) = ((1 as i32)) != 0;
        }
    }
    return (0 as u32);
}

// source line 871
unsafe extern "C" fn policy_mgr_modify_sap_pcl_based_on_dfs(mut psoc: *mut wlan_objmgr_psoc, mut pcl_list_org: *mut u32, mut weight_list_org: *mut u8, mut pcl_len_org: *mut u32) -> u32 {
    let mut i: u64 = 0 as u64;
    let mut pcl_len: u64 = (0 as u64);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut skip_dfs_channel: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_pcl_based_on_dfs\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(pcl_len_org))) > ((((102 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PCL List Length %d\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_pcl_based_on_dfs\0".as_ptr()) as *const u8), (*(pcl_len_org)));
        return (((16 as i32)) as u32);
    }
    status = policy_mgr_skip_dfs_ch(psoc, (((&raw mut (skip_dfs_channel))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get dfs channel skip info\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_pcl_based_on_dfs\0".as_ptr()) as *const u8));
        return status;
    }
    if (!(skip_dfs_channel)) {
        return (0 as u32);
    }
    {
        i = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(pcl_len_org))) as u64)))) { break '__kf_loop_1; }
            if (!(wlan_reg_is_dfs_in_secondary_list_for_freq((*(pm_ctx)).pdev, (*(pcl_list_org).wrapping_offset((i) as isize))))) {
                (*(pcl_list_org).wrapping_offset((pcl_len) as isize)) = (*(pcl_list_org).wrapping_offset((i) as isize));
                (*(weight_list_org).wrapping_offset(({ let __old = pcl_len; let __nv = (__old).wrapping_add(1); pcl_len = __nv; __old }) as isize)) = (*(weight_list_org).wrapping_offset((i) as isize));
            }
        }
    }
    (*(pcl_len_org)) = ((pcl_len) as u32);
    return (0 as u32);
}

// source line 915
unsafe extern "C" fn policy_mgr_modify_sap_pcl_based_on_nol(mut psoc: *mut wlan_objmgr_psoc, mut pcl_list_org: *mut u32, mut weight_list_org: *mut u8, mut pcl_len_org: *mut u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut pcl_len: u32 = (0 as u32);
    let mut pcl_list: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut weight_list: [u8; 102] = core::mem::zeroed::<[u8; 102]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_pcl_based_on_nol\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(pcl_len_org))) > ((((102 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PCL List Length %d\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_pcl_based_on_nol\0".as_ptr()) as *const u8), (*(pcl_len_org)));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pcl_len_org))))) { break '__kf_loop_1; }
            if (!(wlan_reg_is_disable_in_secondary_list_for_freq((*(pm_ctx)).pdev, (*(pcl_list_org).wrapping_offset((i) as isize))))) {
                (*((((&raw mut (pcl_list))) as *mut u32)).wrapping_offset((pcl_len) as isize)) = (*(pcl_list_org).wrapping_offset((i) as isize));
                (*((((&raw mut (weight_list))) as *mut u8)).wrapping_offset(({ let __old = pcl_len; let __nv = (__old).wrapping_add(1); pcl_len = __nv; __old }) as isize)) = (*(weight_list_org).wrapping_offset((i) as isize));
            }
        }
    }
    qdf_mem_zero(((pcl_list_org) as *mut core::ffi::c_void), (((((((*(pcl_len_org))) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_zero(((weight_list_org) as *mut core::ffi::c_void), (*(pcl_len_org)));
    qdf_mem_copy(((pcl_list_org) as *mut core::ffi::c_void), (((((&raw mut (pcl_list))) as *mut u32)) as *const core::ffi::c_void), ((((((pcl_len) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_copy(((weight_list_org) as *mut core::ffi::c_void), (((((&raw mut (weight_list))) as *mut u8)) as *const core::ffi::c_void), pcl_len);
    (*(pcl_len_org)) = pcl_len;
    return (0 as u32);
}

// source line 954
unsafe extern "C" fn policy_mgr_modify_pcl_based_on_srd(mut psoc: *mut wlan_objmgr_psoc, mut pcl_list_org: *mut u32, mut weight_list_org: *mut u8, mut pcl_len_org: *mut u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut pcl_len: u32 = (0 as u32);
    let mut pcl_list: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut weight_list: [u8; 102] = core::mem::zeroed::<[u8; 102]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_pcl_based_on_srd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(pcl_len_org))) > ((((102 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PCL List Length %d\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_pcl_based_on_srd\0".as_ptr()) as *const u8), (*(pcl_len_org)));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pcl_len_org))))) { break '__kf_loop_1; }
            if wlan_reg_is_etsi_srd_chan_for_freq((*(pm_ctx)).pdev, (*(pcl_list_org).wrapping_offset((i) as isize))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (pcl_list))) as *mut u32)).wrapping_offset((pcl_len) as isize)) = (*(pcl_list_org).wrapping_offset((i) as isize));
            (*((((&raw mut (weight_list))) as *mut u8)).wrapping_offset(({ let __old = pcl_len; let __nv = (__old).wrapping_add(1); pcl_len = __nv; __old }) as isize)) = (*(weight_list_org).wrapping_offset((i) as isize));
        }
    }
    qdf_mem_zero(((pcl_list_org) as *mut core::ffi::c_void), (((((((*(pcl_len_org))) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_zero(((weight_list_org) as *mut core::ffi::c_void), (*(pcl_len_org)));
    qdf_mem_copy(((pcl_list_org) as *mut core::ffi::c_void), (((((&raw mut (pcl_list))) as *mut u32)) as *const core::ffi::c_void), ((((((pcl_len) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_copy(((weight_list_org) as *mut core::ffi::c_void), (((((&raw mut (weight_list))) as *mut u8)) as *const core::ffi::c_void), pcl_len);
    (*(pcl_len_org)) = pcl_len;
    return (0 as u32);
}

// source line 1001
unsafe extern "C" fn policy_mgr_modify_pcl_based_on_indoor(mut psoc: *mut wlan_objmgr_psoc, mut pcl_list_org: *mut u32, mut weight_list_org: *mut u8, mut pcl_len_org: *mut u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut pcl_len: u32 = (0 as u32);
    let mut pcl_list: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut weight_list: [u8; 102] = core::mem::zeroed::<[u8; 102]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut include_indoor_channel: bool = false;
    let mut sta_sap_scc_on_indoor_channel_allowed: bool = false;
    let mut status: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_pcl_based_on_indoor\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(pcl_len_org))) > ((((102 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PCL List Length %d\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_pcl_based_on_indoor\0".as_ptr()) as *const u8), (*(pcl_len_org)));
        return (((16 as i32)) as u32);
    }
    status = ucfg_mlme_get_indoor_channel_support(psoc, (((&raw mut (include_indoor_channel))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get indoor channel skip info\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_pcl_based_on_indoor\0".as_ptr()) as *const u8));
        return status;
    }
    sta_sap_scc_on_indoor_channel_allowed = policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc);
    if (((((!(include_indoor_channel))) && ((((sta_sap_scc_on_indoor_channel_allowed) as i32)) != 0))) && ((((((policy_mgr_is_special_mode_active_5g(psoc, (((2 as i32)) as u32))) as i32)) != 0) || ((((policy_mgr_is_special_mode_active_5g(psoc, (0 as u32))) as i32)) != 0)))) {
        include_indoor_channel = ((1 as i32)) != 0;
    }
    if include_indoor_channel {
        return (0 as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pcl_len_org))))) { break '__kf_loop_1; }
            if wlan_reg_is_freq_indoor_in_secondary_list((*(pm_ctx)).pdev, (*(pcl_list_org).wrapping_offset((i) as isize))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Remove freq: %d from PCL as it's indoor\0".as_ptr()) as *const u8), (*(pcl_list_org).wrapping_offset((i) as isize)));
                continue '__kf_loop_1;
            }
            (*((((&raw mut (pcl_list))) as *mut u32)).wrapping_offset((pcl_len) as isize)) = (*(pcl_list_org).wrapping_offset((i) as isize));
            (*((((&raw mut (weight_list))) as *mut u8)).wrapping_offset(({ let __old = pcl_len; let __nv = (__old).wrapping_add(1); pcl_len = __nv; __old }) as isize)) = (*(weight_list_org).wrapping_offset((i) as isize));
        }
    }
    qdf_mem_zero(((pcl_list_org) as *mut core::ffi::c_void), (((((((*(pcl_len_org))) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_zero(((weight_list_org) as *mut core::ffi::c_void), (*(pcl_len_org)));
    qdf_mem_copy(((pcl_list_org) as *mut core::ffi::c_void), (((((&raw mut (pcl_list))) as *mut u32)) as *const core::ffi::c_void), ((((((pcl_len) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_copy(((weight_list_org) as *mut core::ffi::c_void), (((((&raw mut (weight_list))) as *mut u8)) as *const core::ffi::c_void), pcl_len);
    (*(pcl_len_org)) = pcl_len;
    return (0 as u32);
}

// source line 1076
unsafe extern "C" fn policy_mgr_modify_sap_pcl_for_6G_channels(mut psoc: *mut wlan_objmgr_psoc, mut pcl_list_org: *mut u32, mut weight_list_org: *mut u8, mut pcl_len_org: *mut u32) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut pcl_list: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut weight_list: [u8; 102] = core::mem::zeroed::<[u8; 102]>();
    let mut vdev_id: u32 = 0 as u32;
    let mut pcl_len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta_gc_6ghz_freq: u32 = 0 as u32;
    let mut ap_pwr_type_6g: u32 = 0 as u32;
    let mut indoor_ch_support: bool = false;
    let mut keep_6ghz_sta_cli_conn: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                vdev_id = (0 as u32);
                pcl_len = (0 as u32);
                sta_gc_6ghz_freq = (0 as u32);
                ap_pwr_type_6g = (0 as u32);
                indoor_ch_support = ((0 as i32)) != 0;
                pm_ctx = policy_mgr_get_context(psoc);
                if (!(!(pm_ctx).is_null())) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_pcl_for_6G_channels\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
                if (((*(pcl_len_org))) > ((((102 as i32)) as u32))) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PCL List Length %d\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_pcl_for_6G_channels\0".as_ptr()) as *const u8), (*(pcl_len_org)));
                    return (((16 as i32)) as u32);
                }
                qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
                        if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((0 as u32)))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((2 as i32)) as u32)))))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0)) {
                            if (!(wlan_reg_is_6ghz_chan_freq(((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) as u16)))) {
                                continue '__kf_loop_1;
                            }
                            sta_gc_6ghz_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq;
                            vdev_id = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id;
                            break '__kf_loop_1;
                        }
                    }
                }
                qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
                if (!((sta_gc_6ghz_freq) != 0)) {
                    return (0 as u32);
                }
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((24 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is not present\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_pcl_for_6G_channels\0".as_ptr()) as *const u8), vdev_id);
                    return (((16 as i32)) as u32);
                }
                ap_pwr_type_6g = wlan_mlme_get_6g_ap_power_type(vdev);
                __qdf_trace_noop((((79 as i32)) as u32), ((b"STA power type : %d\0".as_ptr()) as *const u8), ap_pwr_type_6g);
                ucfg_mlme_get_indoor_channel_support(psoc, (((&raw mut (indoor_ch_support))) as *mut bool));
                keep_6ghz_sta_cli_conn = wlan_reg_get_keep_6ghz_sta_cli_connection((*(pm_ctx)).pdev);
                i = (0 as u32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((i) < ((*(pcl_len_org)))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if wlan_reg_is_6ghz_chan_freq((((*(pcl_list_org).wrapping_offset((i) as isize))) as u16)) {
                    if (((!(wlan_reg_is_6ghz_psc_chan_freq((((*(pcl_list_org).wrapping_offset((i) as isize))) as u16))))) || ((((keep_6ghz_sta_cli_conn) as i32)) != 0)) {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    if ((ap_pwr_type_6g) == ((((2 as i32)) as u32))) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    } else {
                        if ((((ap_pwr_type_6g) == ((0 as u32)))) && ((((!(wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, (*(pcl_list_org).wrapping_offset((i) as isize)))))) || ((((indoor_ch_support) as i32)) != 0)))) {
                            __kforge_lbl = 2; continue '__kforge_sm;
                        } else {
                            __kforge_lbl = 3; continue '__kforge_sm;
                        }
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: add_freq
            2 => {
                (*((((&raw mut (pcl_list))) as *mut u32)).wrapping_offset((pcl_len) as isize)) = (*(pcl_list_org).wrapping_offset((i) as isize));
                (*((((&raw mut (weight_list))) as *mut u8)).wrapping_offset(({ let __old = pcl_len; let __nv = (__old).wrapping_add(1); pcl_len = __nv; __old }) as isize)) = (*(weight_list_org).wrapping_offset((i) as isize));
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
                qdf_mem_zero(((pcl_list_org) as *mut core::ffi::c_void), (((((((*(pcl_len_org))) as u64)).wrapping_mul((4u64)))) as u32));
                qdf_mem_zero(((weight_list_org) as *mut core::ffi::c_void), (((((*(pcl_len_org))) as u64)) as u32));
                qdf_mem_copy(((pcl_list_org) as *mut core::ffi::c_void), (((((&raw mut (pcl_list))) as *mut u32)) as *const core::ffi::c_void), ((((((pcl_len) as u64)).wrapping_mul((4u64)))) as u32));
                qdf_mem_copy(((weight_list_org) as *mut core::ffi::c_void), (((((&raw mut (weight_list))) as *mut u8)) as *const core::ffi::c_void), pcl_len);
                (*(pcl_len_org)) = pcl_len;
                wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
                return (0 as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 1177
unsafe extern "C" fn policy_mgr_channel_mcc_with_non_sap(mut psoc: *mut wlan_objmgr_psoc, mut chan_freq: u32) -> bool {
    let mut i: u32 = 0 as u32;
    let mut connection_of_2ghz: u32 = (0 as u32);
    let mut conc_freq: u32 = 0 as u32;
    let mut nan_2g_freq: u32 = 0 as u32;
    let mut is_mcc: bool = ((0 as i32)) != 0;
    let mut check_only_dbs: bool = ((0 as i32)) != 0;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut sta_cnt: u8 = (0 as u8);
    let mut vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut freq_list: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    nan_2g_freq = policy_mgr_mode_specific_get_channel(psoc, (((5 as i32)) as u32));
    sta_cnt = ((policy_mgr_get_mode_specific_conn_info(psoc, (((((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((sta_cnt) as isize))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32))) as u8);
    if (((((((((sta_cnt) as i32)) != 0) && ((!(policy_mgr_is_hw_dbs_capable(psoc)))))) && ((((policy_mgr_is_mlo_sta_present(psoc)) as i32)) != 0))) && ((((policy_mgr_if_freq_n_inactive_links_freq_same(psoc, chan_freq)) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((sta_cnt) as u32)))) { break '__kf_loop_1; }
            if (((((((policy_mgr_is_ml_vdev_id(psoc, (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize)))) as i32)) != 0) && ((((wlan_nan_is_disc_active(psoc)) as i32)) != 0))) && (((chan_freq) == (nan_2g_freq)))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_channel_mcc_with_non_sap\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
            if (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq)) as i32)) != 0)) {
                { let __old = connection_of_2ghz; let __nv = (__old).wrapping_add(1); connection_of_2ghz = __nv; __old };
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((connection_of_2ghz) >= ((((2 as i32)) as u32))) {
        check_only_dbs = ((1 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_3; }
            if (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && (((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((0 as u32)))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((2 as i32)) as u32)))))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).mode) == ((((3 as i32)) as u32))))))) {
                conc_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq;
                if ((((conc_freq) != (chan_freq))) && ((((((((check_only_dbs) as i32)) != 0) && ((((policy_mgr_2_freq_same_mac_in_dbs(psoc, chan_freq, conc_freq)) as i32)) != 0))) || ((((policy_mgr_2_freq_always_on_same_mac(psoc, chan_freq, conc_freq)) as i32)) != 0)))) {
                    is_mcc = ((1 as i32)) != 0;
                    break '__kf_loop_3;
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return is_mcc;
}

// source line 1262
unsafe extern "C" fn policy_mgr_channel_mcc_with_ll_lt_sap_in_static_sbs(mut psoc: *mut wlan_objmgr_psoc, mut chan_freq: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_channel_mcc_with_ll_lt_sap_in_static_sbs\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if policy_mgr_is_dynamic_sbs_enabled(psoc) {
        return ((0 as i32)) != 0;
    }
    if (((((wlan_reg_is_5ghz_ch_freq(chan_freq)) as i32)) != 0) || ((((wlan_reg_is_6ghz_chan_freq(((chan_freq) as u16))) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1301
unsafe extern "C" fn policy_mgr_modify_sap_pcl_filter_mcc(mut psoc: *mut wlan_objmgr_psoc, mut pcl_list_org: *mut u32, mut weight_list_org: *mut u8, mut pcl_len_org: *mut u32, mut mode: u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut pcl_len: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut ll_lt_sap_vdev_id: u8 = 0 as u8;
    let mut mcc_to_scc_switch: u8 = 0 as u8;
    let mut is_dbs: bool = false;
    if ((mode) == ((((6 as i32)) as u32))) {
        return (0 as u32);
    }
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_pcl_filter_mcc\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(pcl_len_org))) > ((((102 as i32)) as u32))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PCL List Length %d\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_pcl_filter_mcc\0".as_ptr()) as *const u8), (*(pcl_len_org)));
        return (((16 as i32)) as u32);
    }
    if (!(policy_mgr_is_force_scc(psoc))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"force SCC is not prefer, skip!\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    ll_lt_sap_vdev_id = wlan_policy_mgr_get_ll_lt_sap_vdev_id(psoc);
    policy_mgr_get_mcc_scc_switch(psoc, (((&raw mut (mcc_to_scc_switch))) as *mut u8));
    is_dbs = policy_mgr_is_hw_dbs_capable(psoc);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pcl_len_org))))) { break '__kf_loop_1; }
            if (((!((((!(is_dbs))) && (((((mcc_to_scc_switch) as i32)) == ((6 as i32)))))))) && ((((policy_mgr_channel_mcc_with_non_sap(psoc, (*(pcl_list_org).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            if ((((((ll_lt_sap_vdev_id) as i32)) != ((255 as i32)))) && ((((policy_mgr_channel_mcc_with_ll_lt_sap_in_static_sbs(psoc, (*(pcl_list_org).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            (*(pcl_list_org).wrapping_offset((pcl_len) as isize)) = (*(pcl_list_org).wrapping_offset((i) as isize));
            (*(weight_list_org).wrapping_offset(({ let __old = pcl_len; let __nv = (__old).wrapping_add(1); pcl_len = __nv; __old }) as isize)) = (*(weight_list_org).wrapping_offset((i) as isize));
        }
    }
    (*(pcl_len_org)) = pcl_len;
    return (0 as u32);
}

// source line 1375
unsafe extern "C" fn policy_mgr_modify_sap_go_4th_conc_disallow(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut pcl_list_org: *mut u32, mut weight_list_org: *mut u8, mut pcl_len_org: *mut u32) -> u32 {
    let mut i: u64 = 0 as u64;
    let mut pcl_len: u64 = 0 as u64;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut num_connections: u32 = 0 as u32;
    '__lbl_end: {
        pcl_len = (0 as u64);
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_go_4th_conc_disallow\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (((*(pcl_len_org))) > ((((102 as i32)) as u32))) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PCL List Length %d\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_go_4th_conc_disallow\0".as_ptr()) as *const u8), (*(pcl_len_org)));
            return (((16 as i32)) as u32);
        }
        qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
        num_connections = policy_mgr_get_connection_count(psoc);
        if ((num_connections) < ((((3 as i32)) as u32))) {
            break '__lbl_end;
        }
        {
            i = (0 as u64);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(pcl_len_org))) as u64)))) { break '__kf_loop_1; }
                if policy_mgr_allow_4th_new_freq(psoc, (*(pcl_list_org).wrapping_offset((i) as isize)), mode, (0 as u32)) {
                    (*(pcl_list_org).wrapping_offset((pcl_len) as isize)) = (*(pcl_list_org).wrapping_offset((i) as isize));
                    (*(weight_list_org).wrapping_offset(({ let __old = pcl_len; let __nv = (__old).wrapping_add(1); pcl_len = __nv; __old }) as isize)) = (*(weight_list_org).wrapping_offset((i) as isize));
                }
            }
        }
        (*(pcl_len_org)) = ((pcl_len) as u32);
    } // label: end
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return (0 as u32);
    0 as u32
}

// source line 1427
unsafe extern "C" fn policy_mgr_pcl_modification_for_sap(mut psoc: *mut wlan_objmgr_psoc, mut pcl_channels: *mut u32, mut pcl_weight: *mut u8, mut len: *mut u32, mut weight_len: u32, mut mode: u32, mut vdev_id: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut safe_chan_modified_pcl: bool = ((0 as i32)) != 0;
    let mut mandatory_modified_pcl: bool = ((0 as i32)) != 0;
    let mut nol_modified_pcl: bool = ((0 as i32)) != 0;
    let mut dfs_modified_pcl: bool = ((0 as i32)) != 0;
    let mut srd_modified_pcl: bool = ((0 as i32)) != 0;
    let mut indoor_modified_pcl: bool = ((0 as i32)) != 0;
    let mut passive_modified_pcl: bool = ((0 as i32)) != 0;
    let mut band_6ghz_modified_pcl: bool = ((0 as i32)) != 0;
    let mut fourth_conc_modified_pcl: bool = ((0 as i32)) != 0;
    let mut mcc_modified_pcl: bool = ((0 as i32)) != 0;
    let mut srd_chan_enabled: bool = false;
    let mut pcl_len: u32 = 0 as u32;
    let mut orig_len: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_sap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pcl_len = (*(len));
    orig_len = pcl_len;
    policy_mgr_update_with_safe_channel_list(psoc, pcl_channels, len, pcl_weight, weight_len);
    if ((pcl_len) != ((*(len)))) {
        safe_chan_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    if ((((mode) == ((((1 as i32)) as u32)))) && ((((policy_mgr_is_sap_mandatory_channel_set(psoc)) as i32)) != 0)) {
        status = policy_mgr_modify_sap_pcl_based_on_mandatory_channel(psoc, pcl_channels, pcl_weight, len, vdev_id);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get mandatory modified pcl for SAP\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_sap\0".as_ptr()) as *const u8));
            return status;
        }
    }
    if ((pcl_len) != ((*(len)))) {
        mandatory_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    status = policy_mgr_modify_sap_pcl_based_on_nol(psoc, pcl_channels, pcl_weight, len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get nol modified pcl for SAP\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_sap\0".as_ptr()) as *const u8));
        return status;
    }
    if ((pcl_len) != ((*(len)))) {
        nol_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    status = policy_mgr_modify_sap_pcl_based_on_dfs(psoc, pcl_channels, pcl_weight, len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get dfs modified pcl for SAP\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_sap\0".as_ptr()) as *const u8));
        return status;
    }
    if ((pcl_len) != ((*(len)))) {
        dfs_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    wlan_mlme_get_srd_master_mode_for_vdev(psoc, (((1 as i32)) as u32), (((&raw mut (srd_chan_enabled))) as *mut bool));
    if (!(srd_chan_enabled)) {
        status = policy_mgr_modify_pcl_based_on_srd(psoc, pcl_channels, pcl_weight, len);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to modify SRD in pcl for SAP\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_sap\0".as_ptr()) as *const u8));
            return status;
        }
    }
    if ((pcl_len) != ((*(len)))) {
        srd_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    status = policy_mgr_modify_pcl_based_on_indoor(psoc, pcl_channels, pcl_weight, len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get indoor modified pcl for SAP\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_sap\0".as_ptr()) as *const u8));
        return status;
    }
    if ((pcl_len) != ((*(len)))) {
        indoor_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    status = policy_mgr_filter_passive_ch((*(pm_ctx)).pdev, pcl_channels, len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to filter passive channels\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_sap\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if ((pcl_len) != ((*(len)))) {
        passive_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    status = policy_mgr_modify_sap_pcl_for_6G_channels(psoc, pcl_channels, pcl_weight, len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to modify pcl for 6G channels\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_sap\0".as_ptr()) as *const u8));
        return status;
    }
    if ((pcl_len) != ((*(len)))) {
        band_6ghz_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    status = policy_mgr_modify_sap_go_4th_conc_disallow(psoc, (((1 as i32)) as u32), pcl_channels, pcl_weight, len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to modify pcl for 4th sap channels\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_sap\0".as_ptr()) as *const u8));
        return status;
    }
    if ((pcl_len) != ((*(len)))) {
        fourth_conc_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    status = policy_mgr_modify_sap_pcl_filter_mcc(psoc, pcl_channels, pcl_weight, len, mode);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to modify pcl for filter mcc\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_sap\0".as_ptr()) as *const u8));
        return status;
    }
    if ((pcl_len) != ((*(len)))) {
        mcc_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    if ((orig_len) != ((*(len)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Modified by: safe_ch %d mandatory %d nol %d dfs %d srd %d indoor %d passive %d 6 Ghz %d 4th_conc %d mcc %d\0".as_ptr()) as *const u8), ((safe_chan_modified_pcl) as i32), ((mandatory_modified_pcl) as i32), ((nol_modified_pcl) as i32), ((dfs_modified_pcl) as i32), ((srd_modified_pcl) as i32), ((indoor_modified_pcl) as i32), ((passive_modified_pcl) as i32), ((band_6ghz_modified_pcl) as i32), ((fourth_conc_modified_pcl) as i32), ((mcc_modified_pcl) as i32));
    }
    return (0 as u32);
}

// source line 1589
unsafe extern "C" fn policy_mgr_pcl_modification_for_p2p_go(mut psoc: *mut wlan_objmgr_psoc, mut pcl_channels: *mut u32, mut pcl_weight: *mut u8, mut len: *mut u32, mut weight_len: u32) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut srd_chan_enabled: bool = false;
    let mut safe_chan_modified_pcl: bool = ((0 as i32)) != 0;
    let mut enabled_modified_pcl: bool = ((0 as i32)) != 0;
    let mut dfs_modified_pcl: bool = ((0 as i32)) != 0;
    let mut srd_modified_pcl: bool = ((0 as i32)) != 0;
    let mut fourth_conc_modified_pcl: bool = ((0 as i32)) != 0;
    let mut pcl_len: u32 = 0 as u32;
    let mut orig_len: u32 = 0 as u32;
    pcl_len = (*(len));
    orig_len = pcl_len;
    policy_mgr_update_with_safe_channel_list(psoc, pcl_channels, len, pcl_weight, weight_len);
    if ((pcl_len) != ((*(len)))) {
        safe_chan_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    status = policy_mgr_modify_pcl_based_on_enabled_channels(psoc, pcl_channels, pcl_weight, len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get modified pcl for GO\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_p2p_go\0".as_ptr()) as *const u8));
        return status;
    }
    if ((pcl_len) != ((*(len)))) {
        enabled_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    status = policy_mgr_modify_sap_pcl_based_on_dfs(psoc, pcl_channels, pcl_weight, len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get dfs modified pcl for GO\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_p2p_go\0".as_ptr()) as *const u8));
        return status;
    }
    if ((pcl_len) != ((*(len)))) {
        dfs_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    wlan_mlme_get_srd_master_mode_for_vdev(psoc, (((3 as i32)) as u32), (((&raw mut (srd_chan_enabled))) as *mut bool));
    if (!(srd_chan_enabled)) {
        status = policy_mgr_modify_pcl_based_on_srd(psoc, pcl_channels, pcl_weight, len);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to modify SRD in pcl for GO\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_p2p_go\0".as_ptr()) as *const u8));
            return status;
        }
    }
    if ((pcl_len) != ((*(len)))) {
        srd_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    status = policy_mgr_modify_sap_go_4th_conc_disallow(psoc, (((3 as i32)) as u32), pcl_channels, pcl_weight, len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to modify pcl for 4th go channels\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_p2p_go\0".as_ptr()) as *const u8));
        return status;
    }
    if ((pcl_len) != ((*(len)))) {
        fourth_conc_modified_pcl = ((1 as i32)) != 0;
        pcl_len = (*(len));
    }
    if ((orig_len) != ((*(len)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Modified by: safe_ch %d enabled %d dfs %d srd %d 4th_conc %d\0".as_ptr()) as *const u8), ((safe_chan_modified_pcl) as i32), ((enabled_modified_pcl) as i32), ((dfs_modified_pcl) as i32), ((srd_modified_pcl) as i32), ((fourth_conc_modified_pcl) as i32));
    }
    return (0 as u32);
}

// source line 1672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_dynamic_sbs_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (((((policy_mgr_is_hw_sbs_capable(psoc)) as i32)) != 0) && ((((policy_mgr_can_2ghz_share_low_high_5ghz_sbs(pm_ctx)) as i32)) != 0));
}

// source line 1685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_6G_chan_valid_for_ll_sap(mut freq: u32) -> bool {
    if (((((wlan_reg_is_6ghz_psc_chan_freq(((freq) as u16))) as i32)) != 0) && ((((wlan_reg_is_6ghz_unii5_chan_freq(freq)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1695
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_inact_vdev_present_with_freq(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut freq: u32, mut vdev_id: u8) -> u8 {
    let mut i: u32 = 0 as u32;
    let mut scc_vdev_id: u8 = (((255 as i32)) as u8);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && (((((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).vdev_id) as i32)) != (((vdev_id) as i32)))))) && (((((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).freq) == (freq)))) {
                scc_vdev_id = ((*((((&raw mut (pm_disabled_ml_links))) as *mut policy_mgr_disabled_ml_link_info)).wrapping_offset((i) as isize))).vdev_id;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return scc_vdev_id;
}

// source line 1717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_vdev_present_with_freq(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut freq: u32, mut vdev_id: u8) -> u8 {
    let mut i: u32 = 0 as u32;
    let mut scc_vdev_id: u8 = (((255 as i32)) as u8);
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) != (((vdev_id) as u32)))))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq) == (freq)))) {
                scc_vdev_id = ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).vdev_id) as u8);
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return scc_vdev_id;
}

// source line 1748
unsafe extern "C" fn policy_mgr_pcl_modification_for_ll_lt_sap(mut psoc: *mut wlan_objmgr_psoc, mut pcl_channels: *mut u32, mut pcl_weight: *mut u8, mut len: *mut u32, mut weight_len: u32, mut vdev_id: u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut pcl_list: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut orig_len: u32 = (*(len));
    let mut weight_list: [u8; 102] = core::mem::zeroed::<[u8; 102]>();
    let mut i: u32 = 0 as u32;
    let mut pcl_len: u32 = (0 as u32);
    let mut modified_pcl_6_ghz: bool = ((0 as i32)) != 0;
    let mut avoid_list_modified_pcl: bool = ((0 as i32)) != 0;
    let mut skip_scc_modified_pcl: bool = ((0 as i32)) != 0;
    let mut skip_inactive_scc_modified_pcl: bool = ((0 as i32)) != 0;
    let mut skip_standby_scc_modified_pcl: bool = ((0 as i32)) != 0;
    let mut scc_vdev_id: u8 = 0 as u8;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pm_ctx is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_pcl_modification_for_ll_lt_sap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    policy_mgr_pcl_modification_for_sap(psoc, pcl_channels, pcl_weight, len, weight_len, (((6 as i32)) as u32), vdev_id);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(len))))) { break '__kf_loop_1; }
            if (((((((wlan_reg_is_24ghz_ch_freq((*(pcl_channels).wrapping_offset((i) as isize)))) as i32)) != 0) || ((((wlan_reg_is_passive_for_freq((*(pm_ctx)).pdev, (*(pcl_channels).wrapping_offset((i) as isize)))) as i32)) != 0))) || ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, (*(pcl_channels).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            if (((((wlan_reg_is_6ghz_chan_freq((((*(pcl_channels).wrapping_offset((i) as isize))) as u16))) as i32)) != 0) && ((!(policy_mgr_is_6G_chan_valid_for_ll_sap((*(pcl_channels).wrapping_offset((i) as isize))))))) {
                modified_pcl_6_ghz = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            if wlan_ll_lt_sap_is_freq_in_avoid_list(psoc, (*(pcl_channels).wrapping_offset((i) as isize))) {
                avoid_list_modified_pcl = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            scc_vdev_id = policy_mgr_get_vdev_present_with_freq(pm_ctx, (*(pcl_channels).wrapping_offset((i) as isize)), vdev_id);
            if ((((scc_vdev_id) as i32)) != ((255 as i32))) {
                skip_scc_modified_pcl = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            scc_vdev_id = policy_mgr_get_inact_vdev_present_with_freq(pm_ctx, (*(pcl_channels).wrapping_offset((i) as isize)), vdev_id);
            if ((((scc_vdev_id) as i32)) != ((255 as i32))) {
                skip_inactive_scc_modified_pcl = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            if policy_mgr_if_freq_n_inactive_links_freq_same(psoc, (*(pcl_channels).wrapping_offset((i) as isize))) {
                skip_standby_scc_modified_pcl = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            (*((((&raw mut (pcl_list))) as *mut u32)).wrapping_offset((pcl_len) as isize)) = (*(pcl_channels).wrapping_offset((i) as isize));
            (*((((&raw mut (weight_list))) as *mut u8)).wrapping_offset(({ let __old = pcl_len; let __nv = (__old).wrapping_add(1); pcl_len = __nv; __old }) as isize)) = (*(pcl_weight).wrapping_offset((i) as isize));
        }
    }
    if ((orig_len) == (pcl_len)) {
        return (0 as u32);
    }
    qdf_mem_zero(((pcl_channels) as *mut core::ffi::c_void), (((((((*(len))) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_zero(((pcl_weight) as *mut core::ffi::c_void), (*(len)));
    qdf_mem_copy(((pcl_channels) as *mut core::ffi::c_void), (((((&raw mut (pcl_list))) as *mut u32)) as *const core::ffi::c_void), ((((((pcl_len) as u64)).wrapping_mul((4u64)))) as u32));
    qdf_mem_copy(((pcl_weight) as *mut core::ffi::c_void), (((((&raw mut (weight_list))) as *mut u8)) as *const core::ffi::c_void), pcl_len);
    (*(len)) = pcl_len;
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Modified PCL: 6Ghz %d avoid_list %d scc %d inact scc %d standby scc %d\0".as_ptr()) as *const u8), ((modified_pcl_6_ghz) as i32), ((avoid_list_modified_pcl) as i32), ((skip_scc_modified_pcl) as i32), ((skip_inactive_scc_modified_pcl) as i32), ((skip_standby_scc_modified_pcl) as i32));
    return (0 as u32);
}

// source line 1863
unsafe extern "C" fn policy_mgr_mode_specific_modification_on_pcl(mut psoc: *mut wlan_objmgr_psoc, mut pcl_channels: *mut u32, mut pcl_weight: *mut u8, mut len: *mut u32, mut weight_len: u32, mut mode: u32, mut vdev_id: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    match ((mode) as i128) {
        1 => '__kf_sw_1: {
            status = policy_mgr_pcl_modification_for_sap(psoc, pcl_channels, pcl_weight, len, weight_len, mode, vdev_id);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = policy_mgr_pcl_modification_for_p2p_go(psoc, pcl_channels, pcl_weight, len, weight_len);
            break '__kf_sw_1;
        },
        0 | 2 | 5 => '__kf_sw_1: {
            status = (0 as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            status = policy_mgr_pcl_modification_for_ll_lt_sap(psoc, pcl_channels, pcl_weight, len, weight_len, vdev_id);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected mode %d\0".as_ptr()) as *const u8), ((b"policy_mgr_mode_specific_modification_on_pcl\0".as_ptr()) as *const u8), mode);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1904
unsafe extern "C" fn policy_mgr_get_pcl_4_port(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut pref: u32) -> u32 {
    let mut fourth_index: u32 = (0 as u32);
    let mut pcl: u32 = 0 as u32;
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't find index for 4th port pcl table for non dbs capable\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl_4_port\0".as_ptr()) as *const u8));
        return (((51 as i32)) as u32);
    }
    if ((mode) == ((((2 as i32)) as u32))) {
        mode = (0 as u32);
    }
    if ((((((((((mode) != ((0 as u32)))) && (((mode) != ((((1 as i32)) as u32)))))) && (((mode) != ((((4 as i32)) as u32)))))) && (((mode) != ((((3 as i32)) as u32)))))) && (((mode) != ((((5 as i32)) as u32))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't start 4th port if not STA, SAP, GO, NDI, NAN\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl_4_port\0".as_ptr()) as *const u8));
        return (((51 as i32)) as u32);
    }
    fourth_index = policy_mgr_get_fourth_connection_pcl_table_index(psoc);
    if (((((34 as i32)) as u32)) == (fourth_index)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't find index for 4th port pcl table\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl_4_port\0".as_ptr()) as *const u8));
        return (((51 as i32)) as u32);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Index for 4th port pcl table: %d\0".as_ptr()) as *const u8), fourth_index);
    pcl = (*((((((((((((&raw const (fourth_connection_pcl_dbs_sbs_table))) as *mut [[u32; 3]; 8])).wrapping_offset((fourth_index) as isize))) as *mut [u32; 3])).wrapping_offset((mode) as isize))) as *const u32)).wrapping_offset((pref) as isize));
    return pcl;
}

// source line 1991
#[inline(always)]
unsafe extern "C" fn policy_mgr_get_pcl_5_port(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut pref: u32) -> u32 {
    return (((51 as i32)) as u32);
}

// source line 2001
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_pcl(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut pcl_channels: *mut u32, mut len: *mut u32, mut pcl_weight: *mut u8, mut weight_len: u32, mut vdev_id: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut num_connections: u32 = (0 as u32);
    let mut first_index: u32 = (0 as u32);
    let mut second_index: u32 = (0 as u32);
    let mut third_index: u32 = (0 as u32);
    let mut pcl: u32 = (0 as u32);
    let mut conc_system_pref: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut qdf_mode: u32 = 0 as u32;
    let mut orig_pcl_len: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: context is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl\0".as_ptr()) as *const u8));
        return status;
    }
    if ((((mode) < ((0 as u32)))) || (((mode) >= ((((8 as i32)) as u32))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid connection mode %d received\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl\0".as_ptr()) as *const u8), mode);
        return status;
    }
    num_connections = policy_mgr_get_connection_count(psoc);
    __qdf_trace_noop((((79 as i32)) as u32), ((b"connections:%d pref:%d requested mode:%d vdev_id:%d\0".as_ptr()) as *const u8), num_connections, (((*(pm_ctx)).cur_conc_system_pref) as i32), mode, ((vdev_id) as i32));
    match (((((*(pm_ctx)).cur_conc_system_pref) as i32)) as i128) {
        0 => '__kf_sw_1: {
            conc_system_pref = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            conc_system_pref = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            conc_system_pref = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unknown cur_conc_system_pref value %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl\0".as_ptr()) as *const u8), (((*(pm_ctx)).cur_conc_system_pref) as i32));
            break '__kf_sw_1;
        },
    }
    match ((num_connections) as i128) {
        0 => '__kf_sw_2: {
            first_index = policy_mgr_get_first_connection_pcl_table_index(psoc);
            pcl = (*((((((((&raw const (first_connection_pcl_table))) as *mut [u32; 3])).wrapping_offset((mode) as isize))) as *const u32)).wrapping_offset((first_index) as isize));
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            second_index = policy_mgr_get_second_connection_pcl_table_index(psoc);
            if (((((25 as i32)) as u32)) == (second_index)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't find index for 2nd connection pcl table\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl\0".as_ptr()) as *const u8));
                return status;
            }
            qdf_mode = policy_mgr_get_qdf_mode_from_pm(mode);
            if ((qdf_mode) == ((((18 as i32)) as u32))) {
                return status;
            }
            if ((((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) == ((1 as i32)))) && ((((policy_mgr_is_dbs_allowed_for_concurrency(psoc, qdf_mode)) as i32)) != 0)) {
                pcl = (*(((((((((((second_connection_pcl_dbs_table) as *mut [[u32; 3]; 8])).wrapping_offset((second_index) as isize))) as *mut [u32; 3])).wrapping_offset((mode) as isize))) as *const u32)).wrapping_offset((conc_system_pref) as isize));
            } else {
                pcl = (*(((((((((((second_connection_pcl_non_dbs_table) as *mut [[u32; 3]; 8])).wrapping_offset((second_index) as isize))) as *mut [u32; 3])).wrapping_offset((mode) as isize))) as *const u32)).wrapping_offset((conc_system_pref) as isize));
            }
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            third_index = policy_mgr_get_third_connection_pcl_table_index(psoc);
            if (((((164 as i32)) as u32)) == (third_index)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't find index for 3rd connection pcl table\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl\0".as_ptr()) as *const u8));
                return status;
            }
            if ((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) == ((1 as i32))) {
                pcl = (*(((((((((((third_connection_pcl_dbs_table) as *mut [[u32; 3]; 8])).wrapping_offset((third_index) as isize))) as *mut [u32; 3])).wrapping_offset((mode) as isize))) as *const u32)).wrapping_offset((conc_system_pref) as isize));
            } else {
                pcl = (*(((((((((((third_connection_pcl_non_dbs_table) as *mut [[u32; 3]; 8])).wrapping_offset((third_index) as isize))) as *mut [u32; 3])).wrapping_offset((mode) as isize))) as *const u32)).wrapping_offset((conc_system_pref) as isize));
            }
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            pcl = policy_mgr_get_pcl_4_port(psoc, mode, conc_system_pref);
            break '__kf_sw_2;
        },
        4 => '__kf_sw_2: {
            pcl = policy_mgr_get_pcl_5_port(psoc, mode, conc_system_pref);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected num_connections value %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl\0".as_ptr()) as *const u8), num_connections);
            break '__kf_sw_2;
        },
    }
    status = policy_mgr_get_channel_list(psoc, pcl, mode, pcl_channels, pcl_weight, weight_len, len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get channel list:%d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl\0".as_ptr()) as *const u8), status);
        return status;
    }
    if (!(((*(len))) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Total PCL Chan %d\0".as_ptr()) as *const u8), (*(len)));
        return (0 as u32);
    }
    orig_pcl_len = (*(len));
    policy_mgr_dump_channel_list((*(len)), pcl_channels, pcl_weight);
    policy_mgr_mode_specific_modification_on_pcl(psoc, pcl_channels, pcl_weight, len, weight_len, mode, vdev_id);
    status = policy_mgr_modify_pcl_based_on_dnbs(psoc, pcl_channels, pcl_weight, len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get modified pcl based on DNBS\0".as_ptr()) as *const u8), ((b"policy_mgr_get_pcl\0".as_ptr()) as *const u8));
        return status;
    }
    if ((orig_pcl_len) != ((*(len)))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"PCL after modification\0".as_ptr()) as *const u8));
        policy_mgr_dump_channel_list((*(len)), pcl_channels, pcl_weight);
    }
    return (0 as u32);
}

// source line 2143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_first_connection_pcl_table_index(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: context is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_first_connection_pcl_table_index\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (((((*(pm_ctx)).cur_conc_system_pref) as i32)) >= ((3 as i32))) {
        return (0 as u32);
    }
    return (((*(pm_ctx)).cur_conc_system_pref) as u32);
}

// source line 2161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_second_connection_pcl_table_index(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = (((25 as i32)) as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_second_connection_pcl_table_index\0".as_ptr()) as *const u8));
        return index;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode)) {
        if wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (0 as u32);
            } else {
                index = (((1 as i32)) as u32);
            }
        } else {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (((2 as i32)) as u32);
            } else {
                index = (((3 as i32)) as u32);
            }
        }
    } else {
        if (((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode)) {
            if wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) {
                if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                    index = (((12 as i32)) as u32);
                } else {
                    index = (((13 as i32)) as u32);
                }
            } else {
                if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                    index = (((14 as i32)) as u32);
                } else {
                    index = (((15 as i32)) as u32);
                }
            }
        } else {
            if (((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode)) {
                if wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) {
                    if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                        index = (((4 as i32)) as u32);
                    } else {
                        index = (((5 as i32)) as u32);
                    }
                } else {
                    if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                        index = (((6 as i32)) as u32);
                    } else {
                        index = (((7 as i32)) as u32);
                    }
                }
            } else {
                if (((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode)) {
                    if wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) {
                        if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                            index = (((8 as i32)) as u32);
                        } else {
                            index = (((9 as i32)) as u32);
                        }
                    } else {
                        if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                            index = (((10 as i32)) as u32);
                        } else {
                            index = (((11 as i32)) as u32);
                        }
                    }
                } else {
                    if (((((5 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode)) {
                        if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                            index = (((16 as i32)) as u32);
                        } else {
                            index = (((17 as i32)) as u32);
                        }
                    } else {
                        if (((((6 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode)) {
                            index = (((22 as i32)) as u32);
                        } else {
                            if (((((7 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode)) {
                                if wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) {
                                    index = (((23 as i32)) as u32);
                                } else {
                                    index = (((24 as i32)) as u32);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"mode:%d freq:%d chain:%d index:%d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask, index);
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return index;
}

// source line 2271
unsafe extern "C" fn policy_mgr_check_and_get_third_connection_pcl_table_index_for_scc(mut scc_2g_1x1: u32, mut scc_2g_2x2: u32, mut scc_5g_1x1: u32, mut scc_5g_2x2: u32) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) {
        if wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = scc_2g_1x1;
            } else {
                index = scc_2g_2x2;
            }
        } else {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = scc_5g_1x1;
            } else {
                index = scc_5g_2x2;
            }
        }
    }
    return index;
}

// source line 2314
unsafe extern "C" fn policy_mgr_check_and_get_third_connection_pcl_table_index_for_mcc(mut psoc: *mut wlan_objmgr_psoc, mut mcc_2g_1x1: u32, mut mcc_2g_2x2: u32, mut mcc_5g_1x1: u32, mut mcc_5g_2x2: u32, mut mcc_24_5_1x1: u32, mut mcc_24_5_2x2: u32) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    if policy_mgr_2_freq_always_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) {
        if (((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) as i32)) != 0)) {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = mcc_2g_1x1;
            } else {
                index = mcc_2g_2x2;
            }
        } else {
            if (((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)))) && ((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))))) {
                if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                    index = mcc_5g_1x1;
                } else {
                    index = mcc_5g_2x2;
                }
            } else {
                if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                    index = mcc_24_5_1x1;
                } else {
                    index = mcc_24_5_2x2;
                }
            }
        }
    }
    return index;
}

// source line 2371
unsafe extern "C" fn policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(mut psoc: *mut wlan_objmgr_psoc, mut sbs_5g_1x1: u32, mut sbs_5g_2x2: u32, mut dbs_1x1: u32, mut dbs_2x2: u32) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    if (!(policy_mgr_2_freq_always_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))) {
        if (((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)))) && ((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))))) {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = sbs_5g_1x1;
            } else {
                index = sbs_5g_2x2;
            }
        } else {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = dbs_1x1;
            } else {
                index = dbs_2x2;
            }
        }
    }
    return index;
}

// source line 2421
unsafe extern "C" fn policy_mgr_get_3rd_pcl_table_index_for_dbs_with_ml_sta(mut psoc: *mut wlan_objmgr_psoc, mut sbs_5g_1x1: u32, mut sbs_5g_2x2: u32, mut dbs_1x1: u32, mut dbs_2x2: u32) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    if (!(policy_mgr_2_freq_always_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))) {
        if (((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)))) && ((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))))) {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = sbs_5g_1x1;
            } else {
                index = sbs_5g_2x2;
            }
        } else {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = dbs_1x1;
            } else {
                index = dbs_2x2;
            }
        }
    }
    return index;
}

// source line 2458
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_cli_sap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_scc((((78 as i32)) as u32), (((79 as i32)) as u32), (((82 as i32)) as u32), (((83 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_mcc(psoc, (((80 as i32)) as u32), (((81 as i32)) as u32), (((84 as i32)) as u32), (((85 as i32)) as u32), (((86 as i32)) as u32), (((87 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, (((90 as i32)) as u32), (((90 as i32)) as u32), (((88 as i32)) as u32), (((89 as i32)) as u32));
    return index;
}

// source line 2495
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_sta_sap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_scc((0 as u32), (((1 as i32)) as u32), (((4 as i32)) as u32), (((5 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_mcc(psoc, (((2 as i32)) as u32), (((3 as i32)) as u32), (((6 as i32)) as u32), (((7 as i32)) as u32), (((8 as i32)) as u32), (((9 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, (((12 as i32)) as u32), (((12 as i32)) as u32), (((10 as i32)) as u32), (((11 as i32)) as u32));
    return index;
}

// source line 2532
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_sap_sap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_scc((((104 as i32)) as u32), (((105 as i32)) as u32), (((108 as i32)) as u32), (((109 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_mcc(psoc, (((106 as i32)) as u32), (((107 as i32)) as u32), (((110 as i32)) as u32), (((111 as i32)) as u32), (((112 as i32)) as u32), (((113 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, (((116 as i32)) as u32), (((116 as i32)) as u32), (((114 as i32)) as u32), (((115 as i32)) as u32));
    return index;
}

// source line 2569
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_sta_go(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_scc((((13 as i32)) as u32), (((14 as i32)) as u32), (((17 as i32)) as u32), (((18 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_mcc(psoc, (((15 as i32)) as u32), (((16 as i32)) as u32), (((19 as i32)) as u32), (((20 as i32)) as u32), (((21 as i32)) as u32), (((22 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, (((25 as i32)) as u32), (((25 as i32)) as u32), (((23 as i32)) as u32), (((24 as i32)) as u32));
    return index;
}

// source line 2606
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_sta_cli(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_scc((((26 as i32)) as u32), (((27 as i32)) as u32), (((30 as i32)) as u32), (((31 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_mcc(psoc, (((28 as i32)) as u32), (((29 as i32)) as u32), (((32 as i32)) as u32), (((33 as i32)) as u32), (((34 as i32)) as u32), (((35 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, (((38 as i32)) as u32), (((38 as i32)) as u32), (((36 as i32)) as u32), (((37 as i32)) as u32));
    return index;
}

// source line 2643
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_go_cli(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = policy_mgr_check_and_get_third_connection_pcl_table_index_for_scc((((39 as i32)) as u32), (((40 as i32)) as u32), (((43 as i32)) as u32), (((44 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_mcc(psoc, (((41 as i32)) as u32), (((42 as i32)) as u32), (((45 as i32)) as u32), (((46 as i32)) as u32), (((47 as i32)) as u32), (((48 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, (((51 as i32)) as u32), (((51 as i32)) as u32), (((49 as i32)) as u32), (((50 as i32)) as u32));
    return index;
}

// source line 2680
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_go_sap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = policy_mgr_check_and_get_third_connection_pcl_table_index_for_scc((((52 as i32)) as u32), (((53 as i32)) as u32), (((56 as i32)) as u32), (((57 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_mcc(psoc, (((54 as i32)) as u32), (((55 as i32)) as u32), (((58 as i32)) as u32), (((59 as i32)) as u32), (((60 as i32)) as u32), (((61 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, (((64 as i32)) as u32), (((64 as i32)) as u32), (((62 as i32)) as u32), (((63 as i32)) as u32));
    return index;
}

// source line 2717
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_sta_sta(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = 0 as u32;
    if (((((policy_mgr_is_ml_vdev_id(psoc, ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).vdev_id) as u8))) as i32)) != 0) && ((((policy_mgr_is_ml_vdev_id(psoc, ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).vdev_id) as u8))) as i32)) != 0)) {
        index = policy_mgr_get_3rd_pcl_table_index_for_dbs_with_ml_sta(psoc, (((135 as i32)) as u32), (((135 as i32)) as u32), (((133 as i32)) as u32), (((134 as i32)) as u32));
        if ((index) != ((((164 as i32)) as u32))) {
            return index;
        }
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_scc((((123 as i32)) as u32), (((124 as i32)) as u32), (((127 as i32)) as u32), (((128 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_mcc(psoc, (((125 as i32)) as u32), (((126 as i32)) as u32), (((129 as i32)) as u32), (((130 as i32)) as u32), (((131 as i32)) as u32), (((132 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, (((135 as i32)) as u32), (((135 as i32)) as u32), (((133 as i32)) as u32), (((134 as i32)) as u32));
    return index;
}

// source line 2768
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_cli_cli(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = policy_mgr_check_and_get_third_connection_pcl_table_index_for_scc((((91 as i32)) as u32), (((92 as i32)) as u32), (((95 as i32)) as u32), (((96 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_mcc(psoc, (((93 as i32)) as u32), (((94 as i32)) as u32), (((97 as i32)) as u32), (((98 as i32)) as u32), (((99 as i32)) as u32), (((100 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, (((103 as i32)) as u32), (((103 as i32)) as u32), (((101 as i32)) as u32), (((102 as i32)) as u32));
    return index;
}

// source line 2805
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_go_go(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = policy_mgr_check_and_get_third_connection_pcl_table_index_for_scc((((65 as i32)) as u32), (((66 as i32)) as u32), (((69 as i32)) as u32), (((70 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_mcc(psoc, (((67 as i32)) as u32), (((68 as i32)) as u32), (((71 as i32)) as u32), (((72 as i32)) as u32), (((73 as i32)) as u32), (((74 as i32)) as u32));
    if ((index) != ((((164 as i32)) as u32))) {
        return index;
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, (((77 as i32)) as u32), (((77 as i32)) as u32), (((75 as i32)) as u32), (((76 as i32)) as u32));
    return index;
}

// source line 2840
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_nan_ndi(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) {
        if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
            index = (((142 as i32)) as u32);
        } else {
            index = (((143 as i32)) as u32);
        }
    } else {
        if policy_mgr_are_2_freq_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (((144 as i32)) as u32);
            } else {
                index = (((145 as i32)) as u32);
            }
        } else {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (((146 as i32)) as u32);
            } else {
                index = (((147 as i32)) as u32);
            }
        }
    }
    return index;
}

// source line 2872
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_sta_nan(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) {
        if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
            index = (((136 as i32)) as u32);
        } else {
            index = (((137 as i32)) as u32);
        }
    } else {
        if policy_mgr_are_2_freq_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (((138 as i32)) as u32);
            } else {
                index = (((139 as i32)) as u32);
            }
        } else {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (((140 as i32)) as u32);
            } else {
                index = (((141 as i32)) as u32);
            }
        }
    }
    return index;
}

// source line 2904
unsafe extern "C" fn policy_mgr_get_third_conn_pcl_table_index_p2p_nan(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) {
        if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
            index = (((148 as i32)) as u32);
        } else {
            index = (((148 as i32)) as u32);
        }
    } else {
        if policy_mgr_are_2_freq_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (((148 as i32)) as u32);
            } else {
                index = (((148 as i32)) as u32);
            }
        } else {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (((148 as i32)) as u32);
            } else {
                index = (((148 as i32)) as u32);
            }
        }
    }
    return index;
}

// source line 2935
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_sap_nan(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)) {
        if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
            index = (((117 as i32)) as u32);
        } else {
            index = (((118 as i32)) as u32);
        }
    } else {
        if policy_mgr_are_2_freq_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (((119 as i32)) as u32);
            } else {
                index = (((120 as i32)) as u32);
            }
        } else {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (((121 as i32)) as u32);
            } else {
                index = (((122 as i32)) as u32);
            }
        }
    }
    return index;
}

// source line 2967
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_sta_ll_lt_sap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = 0 as u32;
    let mut sbs_5g_1x1: u32 = 0 as u32;
    let mut sbs_5g_2x2: u32 = 0 as u32;
    let mut sta_freq: u32 = 0 as u32;
    let mut sbs_cut_off_freq: u32 = 0 as u32;
    if policy_mgr_2_freq_always_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) {
        if (((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)))) && ((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))))) {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (((150 as i32)) as u32);
            } else {
                index = (((150 as i32)) as u32);
            }
            return index;
        }
    }
    if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode) == ((0 as u32))) {
        sta_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq;
    } else {
        sta_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq;
    }
    sbs_cut_off_freq = policy_mgr_get_sbs_cut_off_freq(psoc);
    if ((sta_freq) < (sbs_cut_off_freq)) {
        sbs_5g_1x1 = (((151 as i32)) as u32);
        sbs_5g_2x2 = (((151 as i32)) as u32);
    } else {
        sbs_5g_1x1 = (((152 as i32)) as u32);
        sbs_5g_2x2 = (((152 as i32)) as u32);
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, sbs_5g_1x1, sbs_5g_2x2, (((149 as i32)) as u32), (((149 as i32)) as u32));
    return index;
}

// source line 3021
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_sap_ll_lt_sap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = 0 as u32;
    let mut sbs_5g_1x1: u32 = 0 as u32;
    let mut sbs_5g_2x2: u32 = 0 as u32;
    let mut sap_freq: u32 = 0 as u32;
    let mut sbs_cut_off_freq: u32 = 0 as u32;
    if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode) == ((((1 as i32)) as u32))) {
        sap_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq;
    } else {
        sap_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq;
    }
    sbs_cut_off_freq = policy_mgr_get_sbs_cut_off_freq(psoc);
    if ((sap_freq) < (sbs_cut_off_freq)) {
        sbs_5g_1x1 = (((154 as i32)) as u32);
        sbs_5g_2x2 = (((154 as i32)) as u32);
    } else {
        sbs_5g_1x1 = (((155 as i32)) as u32);
        sbs_5g_2x2 = (((155 as i32)) as u32);
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, sbs_5g_1x1, sbs_5g_2x2, (((153 as i32)) as u32), (((153 as i32)) as u32));
    return index;
}

// source line 3059
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_go_ll_lt_sap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = 0 as u32;
    let mut sbs_5g_1x1: u32 = 0 as u32;
    let mut sbs_5g_2x2: u32 = 0 as u32;
    let mut go_freq: u32 = 0 as u32;
    let mut sbs_cut_off_freq: u32 = 0 as u32;
    if policy_mgr_2_freq_always_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) {
        if (((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)))) && ((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))))) {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (((157 as i32)) as u32);
            } else {
                index = (((157 as i32)) as u32);
            }
            return index;
        }
    }
    if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode) == ((((3 as i32)) as u32))) {
        go_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq;
    } else {
        go_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq;
    }
    sbs_cut_off_freq = policy_mgr_get_sbs_cut_off_freq(psoc);
    if ((go_freq) < (sbs_cut_off_freq)) {
        sbs_5g_1x1 = (((158 as i32)) as u32);
        sbs_5g_2x2 = (((158 as i32)) as u32);
    } else {
        sbs_5g_1x1 = (((159 as i32)) as u32);
        sbs_5g_2x2 = (((159 as i32)) as u32);
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, sbs_5g_1x1, sbs_5g_2x2, (((156 as i32)) as u32), (((156 as i32)) as u32));
    return index;
}

// source line 3113
unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index_cli_ll_lt_sap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = 0 as u32;
    let mut sbs_5g_1x1: u32 = 0 as u32;
    let mut sbs_5g_2x2: u32 = 0 as u32;
    let mut cli_freq: u32 = 0 as u32;
    let mut sbs_cut_off_freq: u32 = 0 as u32;
    if policy_mgr_2_freq_always_on_same_mac(psoc, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq) {
        if (((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq)))) && ((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq))))) {
            if (((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask)) {
                index = (((161 as i32)) as u32);
            } else {
                index = (((161 as i32)) as u32);
            }
            return index;
        }
    }
    if ((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode) == ((((3 as i32)) as u32))) {
        cli_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq;
    } else {
        cli_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq;
    }
    sbs_cut_off_freq = policy_mgr_get_sbs_cut_off_freq(psoc);
    if ((cli_freq) < (sbs_cut_off_freq)) {
        sbs_5g_1x1 = (((158 as i32)) as u32);
        sbs_5g_2x2 = (((158 as i32)) as u32);
    } else {
        sbs_5g_1x1 = (((159 as i32)) as u32);
        sbs_5g_2x2 = (((159 as i32)) as u32);
    }
    index = policy_mgr_check_and_get_third_connection_pcl_table_index_for_dbs(psoc, sbs_5g_1x1, sbs_5g_2x2, (((160 as i32)) as u32), (((160 as i32)) as u32));
    return index;
}

// source line 3167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_third_connection_pcl_table_index(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = (((164 as i32)) as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_third_connection_pcl_table_index\0".as_ptr()) as *const u8));
        return index;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if (((((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
        index = policy_mgr_get_third_connection_pcl_table_index_cli_sap(psoc);
    } else {
        if (((((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
            index = policy_mgr_get_third_connection_pcl_table_index_sta_sap(psoc);
        } else {
            if (((((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))) {
                index = policy_mgr_get_third_connection_pcl_table_index_sap_sap(psoc);
            } else {
                if (((((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
                    index = policy_mgr_get_third_connection_pcl_table_index_sta_go(psoc);
                } else {
                    if (((((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
                        index = policy_mgr_get_third_connection_pcl_table_index_sta_cli(psoc);
                    } else {
                        if (((((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
                            index = policy_mgr_get_third_connection_pcl_table_index_go_cli(psoc);
                        } else {
                            if (((((((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
                                index = policy_mgr_get_third_connection_pcl_table_index_go_sap(psoc);
                            } else {
                                if (((((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
                                    index = policy_mgr_get_third_connection_pcl_table_index_sta_sta(psoc);
                                } else {
                                    if (((((((((5 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((5 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
                                        index = policy_mgr_get_third_connection_pcl_table_index_sta_nan(psoc);
                                    } else {
                                        if (((((((((5 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((4 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((4 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((5 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
                                            index = policy_mgr_get_third_connection_pcl_table_index_nan_ndi(psoc);
                                        } else {
                                            if (((((((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((5 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((5 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
                                                index = policy_mgr_get_third_connection_pcl_table_index_sap_nan(psoc);
                                            } else {
                                                if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode) == ((((3 as i32)) as u32)))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode) == ((((3 as i32)) as u32))))) {
                                                    index = policy_mgr_get_third_connection_pcl_table_index_go_go(psoc);
                                                } else {
                                                    if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode) == ((((2 as i32)) as u32)))) && (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode) == ((((2 as i32)) as u32))))) {
                                                        index = policy_mgr_get_third_connection_pcl_table_index_cli_cli(psoc);
                                                    } else {
                                                        if (((((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((6 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((6 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((0 as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
                                                            index = policy_mgr_get_third_connection_pcl_table_index_sta_ll_lt_sap(psoc);
                                                        } else {
                                                            if (((((((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((6 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((6 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((1 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
                                                                index = policy_mgr_get_third_connection_pcl_table_index_sap_ll_lt_sap(psoc);
                                                            } else {
                                                                if (((((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((6 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((6 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
                                                                    index = policy_mgr_get_third_connection_pcl_table_index_go_ll_lt_sap(psoc);
                                                                } else {
                                                                    if (((((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((6 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))) || ((((((((6 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode)))))) {
                                                                        index = policy_mgr_get_third_connection_pcl_table_index_cli_ll_lt_sap(psoc);
                                                                    } else {
                                                                        if (((((((((5 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) && ((((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))) || ((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))))))) || ((((((((5 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode))) && ((((((((3 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode))) || ((((((2 as i32)) as u32)) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode)))))))) {
                                                                            index = policy_mgr_get_third_conn_pcl_table_index_p2p_nan(psoc);
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"mode0:%d mode1:%d freq0:%d freq1:%d chain:%d index:%d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask, index);
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return index;
}

// source line 3313
unsafe extern "C" fn policy_mgr_get_index_for_3_given_freq_dbs(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut index: *mut u32, mut freq1: u32, mut freq2: u32, mut freq3: u32) {
    if ((((((wlan_reg_is_24ghz_ch_freq(freq1)) as i32)) == (((wlan_reg_is_24ghz_ch_freq(freq2)) as i32)))) && (((((wlan_reg_is_24ghz_ch_freq(freq2)) as i32)) == (((wlan_reg_is_24ghz_ch_freq(freq3)) as i32))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mode for all freq %d, %d and %d on same band\0".as_ptr()) as *const u8), ((b"policy_mgr_get_index_for_3_given_freq_dbs\0".as_ptr()) as *const u8), freq1, freq2, freq3);
        return;
    }
    if ((((wlan_reg_is_24ghz_ch_freq(freq1)) as i32)) == (((wlan_reg_is_24ghz_ch_freq(freq2)) as i32))) {
        if wlan_reg_is_24ghz_ch_freq(freq3) {
            (*(index)) = (((3 as i32)) as u32);
        } else {
            (*(index)) = (((2 as i32)) as u32);
        }
        return;
    }
    if wlan_reg_is_24ghz_ch_freq(freq3) {
        (*(index)) = (((2 as i32)) as u32);
    } else {
        (*(index)) = (((3 as i32)) as u32);
    }
}

// source line 3376
unsafe extern "C" fn policy_mgr_get_index_for_3_given_freq_sbs(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut index: *mut u32, mut freq1: u32, mut freq2: u32, mut freq3: u32) {
    let mut sbs_cut_off_freq: u32 = 0 as u32;
    let mut shared_5_ghz_freq: u32 = (0 as u32);
    if (((((!(policy_mgr_are_sbs_chan((*(pm_ctx)).psoc, freq1, freq2)))) && ((!(policy_mgr_are_sbs_chan((*(pm_ctx)).psoc, freq2, freq3)))))) && ((!(policy_mgr_are_sbs_chan((*(pm_ctx)).psoc, freq3, freq1))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: freq1 %d, freq2 %d and freq3 %d, none of the 2 connections/3 vdevs are leading to SBS\0".as_ptr()) as *const u8), ((b"policy_mgr_get_index_for_3_given_freq_sbs\0".as_ptr()) as *const u8), freq1, freq2, freq3);
        return;
    }
    sbs_cut_off_freq = policy_mgr_get_sbs_cut_off_freq((*(pm_ctx)).psoc);
    if (!((sbs_cut_off_freq) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cutoff freq\0".as_ptr()) as *const u8), ((b"policy_mgr_get_index_for_3_given_freq_sbs\0".as_ptr()) as *const u8));
        return;
    }
    if (((((policy_mgr_can_2ghz_share_low_high_5ghz_sbs(pm_ctx)) as i32)) != 0) && ((((((((wlan_reg_is_24ghz_ch_freq(freq1)) as i32)) != 0) || ((((wlan_reg_is_24ghz_ch_freq(freq2)) as i32)) != 0))) || ((((wlan_reg_is_24ghz_ch_freq(freq3)) as i32)) != 0)))) {
        (*(index)) = (((32 as i32)) as u32);
        return;
    }
    if policy_mgr_2_freq_same_mac_in_sbs(pm_ctx, freq1, freq2) {
        if wlan_reg_is_24ghz_ch_freq(freq1) {
            shared_5_ghz_freq = freq2;
        } else {
            shared_5_ghz_freq = freq1;
        }
    } else {
        if policy_mgr_2_freq_same_mac_in_sbs(pm_ctx, freq2, freq3) {
            if wlan_reg_is_24ghz_ch_freq(freq2) {
                shared_5_ghz_freq = freq3;
            } else {
                shared_5_ghz_freq = freq2;
            }
        } else {
            if policy_mgr_2_freq_same_mac_in_sbs(pm_ctx, freq3, freq1) {
                if wlan_reg_is_24ghz_ch_freq(freq1) {
                    shared_5_ghz_freq = freq3;
                } else {
                    shared_5_ghz_freq = freq1;
                }
            }
        }
    }
    if (((!((shared_5_ghz_freq) != 0))) || ((((wlan_reg_is_24ghz_ch_freq(shared_5_ghz_freq)) as i32)) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: shared_5_ghz_freq %d is not 5 / 6 GHZ\0".as_ptr()) as *const u8), ((b"policy_mgr_get_index_for_3_given_freq_sbs\0".as_ptr()) as *const u8), shared_5_ghz_freq);
        return;
    }
    if ((shared_5_ghz_freq) < (sbs_cut_off_freq)) {
        (*(index)) = (((31 as i32)) as u32);
    } else {
        (*(index)) = (((30 as i32)) as u32);
    }
}

// source line 3485
unsafe extern "C" fn policy_mgr_get_index_for_ml_sta_sap_dbs(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut index: *mut u32, mut sap_freq: u32, mut sta_freq_list: *mut u32, mut ml_sta_idx: *mut u8) {
    if ((((((wlan_reg_is_24ghz_ch_freq((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)))) as i32)) == (((wlan_reg_is_24ghz_ch_freq((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize)))) as i32)))) && (((((wlan_reg_is_24ghz_ch_freq((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)))) as i32)) == (((wlan_reg_is_24ghz_ch_freq(sap_freq)) as i32))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mode for ML STA %d and %d are on same band as SAP %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_index_for_ml_sta_sap_dbs\0".as_ptr()) as *const u8), (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize)), sap_freq);
        return;
    }
    if ((((wlan_reg_is_24ghz_ch_freq((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)))) as i32)) == (((wlan_reg_is_24ghz_ch_freq((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize)))) as i32))) {
        if wlan_reg_is_24ghz_ch_freq(sap_freq) {
            (*(index)) = (((3 as i32)) as u32);
        } else {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mode for ML STA %d and %d are on 2.4 GHZ, sap freq %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_index_for_ml_sta_sap_dbs\0".as_ptr()) as *const u8), (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize)), sap_freq);
        }
        return;
    }
    if wlan_reg_is_24ghz_ch_freq(sap_freq) {
        (*(index)) = (((2 as i32)) as u32);
    } else {
        (*(index)) = (((3 as i32)) as u32);
    }
}

// source line 3584
unsafe extern "C" fn policy_mgr_get_index_for_ml_sta_sap_hwmode_sbs(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut index: *mut u32, mut sap_freq: u32, mut sta_freq_list: *mut u32, mut ml_sta_idx: *mut u8) {
    let mut sbs_24_shared_high_support: bool = policy_mgr_sbs_24_shared_with_high_5(pm_ctx);
    let mut sbs_24_shared_low_support: bool = policy_mgr_sbs_24_shared_with_low_5(pm_ctx);
    let mut sbs_cut_off_freq: u32 = 0 as u32;
    let mut ml_sta_5g_freq: u32 = 0 as u32;
    let mut ml_sta_5g_low: bool = false;
    if (((!(wlan_reg_is_24ghz_ch_freq((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)))))) && ((!(wlan_reg_is_24ghz_ch_freq((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize))))))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected ml sta home freq to handle (%d %d)\0".as_ptr()) as *const u8), ((b"policy_mgr_get_index_for_ml_sta_sap_hwmode_sbs\0".as_ptr()) as *const u8), (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize)));
        return;
    }
    if (((!(sbs_24_shared_low_support))) && ((!(sbs_24_shared_high_support)))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected sbs mode: low share %d high share %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_index_for_ml_sta_sap_hwmode_sbs\0".as_ptr()) as *const u8), ((sbs_24_shared_low_support) as i32), ((sbs_24_shared_high_support) as i32));
        return;
    }
    sbs_cut_off_freq = policy_mgr_get_sbs_cut_off_freq((*(pm_ctx)).psoc);
    if (!((sbs_cut_off_freq) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cutoff freq\0".as_ptr()) as *const u8), ((b"policy_mgr_get_index_for_ml_sta_sap_hwmode_sbs\0".as_ptr()) as *const u8));
        return;
    }
    if (!(wlan_reg_is_24ghz_ch_freq((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize))))) {
        ml_sta_5g_freq = (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize));
    } else {
        ml_sta_5g_freq = (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize));
    }
    if ((ml_sta_5g_freq) < (sbs_cut_off_freq)) {
        ml_sta_5g_low = ((1 as i32)) != 0;
    } else {
        ml_sta_5g_low = ((0 as i32)) != 0;
    }
    if wlan_reg_is_24ghz_ch_freq(sap_freq) {
        (*(index)) = (((32 as i32)) as u32);
    } else {
        if ((sap_freq) < (sbs_cut_off_freq)) {
            if (((((((ml_sta_5g_low) as i32)) != 0) && ((((sbs_24_shared_high_support) as i32)) != 0))) || ((((!(ml_sta_5g_low))) && ((((sbs_24_shared_low_support) as i32)) != 0)))) {
                (*(index)) = (((31 as i32)) as u32);
            } else {
                (*(index)) = (((33 as i32)) as u32);
            }
        } else {
            if (((((((ml_sta_5g_low) as i32)) != 0) && ((((sbs_24_shared_high_support) as i32)) != 0))) || ((((!(ml_sta_5g_low))) && ((((sbs_24_shared_low_support) as i32)) != 0)))) {
                (*(index)) = (((30 as i32)) as u32);
            } else {
                (*(index)) = (((33 as i32)) as u32);
            }
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"4th index %d sap freq %d ml sta 5g %d sbs_cut_off_freq %d support high share %d low share %d\0".as_ptr()) as *const u8), (*(index)), sap_freq, ml_sta_5g_freq, sbs_cut_off_freq, ((sbs_24_shared_high_support) as i32), ((sbs_24_shared_low_support) as i32));
}

// source line 3689
unsafe extern "C" fn policy_mgr_get_index_for_ml_sta_sap_sbs(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut index: *mut u32, mut sap_freq: u32, mut sta_freq_list: *mut u32, mut ml_sta_idx: *mut u8) {
    let mut sbs_cut_off_freq: u32 = 0 as u32;
    let mut can_2ghz_share_low_high_5ghz: bool = policy_mgr_can_2ghz_share_low_high_5ghz_sbs(pm_ctx);
    if (((((!(policy_mgr_are_sbs_chan((*(pm_ctx)).psoc, (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize)))))) && ((!(policy_mgr_are_sbs_chan((*(pm_ctx)).psoc, sap_freq, (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)))))))) && ((!(policy_mgr_are_sbs_chan((*(pm_ctx)).psoc, sap_freq, (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize))))))) {
        if policy_mgr_is_current_hwmode_sbs((*(pm_ctx)).psoc) {
            policy_mgr_get_index_for_ml_sta_sap_hwmode_sbs(pm_ctx, index, sap_freq, sta_freq_list, ml_sta_idx);
            return;
        }
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP freq (%d) and ML STA freq %d and %d, none of the 2 connections/3 vdevs are leading to SBS\0".as_ptr()) as *const u8), ((b"policy_mgr_get_index_for_ml_sta_sap_sbs\0".as_ptr()) as *const u8), sap_freq, (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize)));
        return;
    }
    sbs_cut_off_freq = policy_mgr_get_sbs_cut_off_freq((*(pm_ctx)).psoc);
    if (!((sbs_cut_off_freq) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cutoff freq\0".as_ptr()) as *const u8), ((b"policy_mgr_get_index_for_ml_sta_sap_sbs\0".as_ptr()) as *const u8));
        return;
    }
    if wlan_reg_is_24ghz_ch_freq(sap_freq) {
        if can_2ghz_share_low_high_5ghz {
            (*(index)) = (((32 as i32)) as u32);
            return;
        }
        if policy_mgr_2_freq_same_mac_in_sbs(pm_ctx, sap_freq, (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize))) {
            if (((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize))) < (sbs_cut_off_freq)) {
                (*(index)) = (((31 as i32)) as u32);
            } else {
                (*(index)) = (((30 as i32)) as u32);
            }
        } else {
            if (((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize))) < (sbs_cut_off_freq)) {
                (*(index)) = (((31 as i32)) as u32);
            } else {
                (*(index)) = (((30 as i32)) as u32);
            }
        }
        return;
    }
    if (((((wlan_reg_is_24ghz_ch_freq((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)))) as i32)) != 0) || ((((wlan_reg_is_24ghz_ch_freq((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize)))) as i32)) != 0)) {
        if can_2ghz_share_low_high_5ghz {
            (*(index)) = (((32 as i32)) as u32);
            return;
        }
        if policy_mgr_2_freq_same_mac_in_sbs(pm_ctx, (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize))) {
            if ((sap_freq) < (sbs_cut_off_freq)) {
                (*(index)) = (((30 as i32)) as u32);
            } else {
                (*(index)) = (((31 as i32)) as u32);
            }
        } else {
            if ((sap_freq) < (sbs_cut_off_freq)) {
                (*(index)) = (((31 as i32)) as u32);
            } else {
                (*(index)) = (((30 as i32)) as u32);
            }
        }
        return;
    }
    if policy_mgr_2_freq_same_mac_in_sbs(pm_ctx, (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize))) {
        if ((sap_freq) < (sbs_cut_off_freq)) {
            (*(index)) = (((30 as i32)) as u32);
        } else {
            (*(index)) = (((31 as i32)) as u32);
        }
    } else {
        if ((sap_freq) < (sbs_cut_off_freq)) {
            (*(index)) = (((31 as i32)) as u32);
        } else {
            (*(index)) = (((30 as i32)) as u32);
        }
    }
}

// source line 3852
unsafe extern "C" fn policy_mgr_get_index_for_ml_sta_sap(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut index: *mut u32, mut sap_freq: u32, mut sta_freq_list: *mut u32, mut ml_sta_idx: *mut u8) {
    let mut emlsr_links_with_aux: bool = ((0 as i32)) != 0;
    if ((((((((((((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize))) != 0) && ((!(wlan_reg_is_24ghz_ch_freq((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)))))))) && (((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize))) != 0))) && ((!(wlan_reg_is_24ghz_ch_freq((*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize)))))))) && ((((policy_mgr_is_mlo_in_mode_emlsr((*(pm_ctx)).psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) as i32)) != 0))) && ((((wlan_mlme_is_aux_emlsr_support((*(pm_ctx)).psoc)) as i32)) != 0)) {
        emlsr_links_with_aux = ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"channel: sap0: %d, ML STA link0: %d, ML STA link1: %d aux emlsr %d\0".as_ptr()) as *const u8), sap_freq, (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize)), ((emlsr_links_with_aux) as i32));
    if emlsr_links_with_aux {
        if wlan_reg_is_24ghz_ch_freq(sap_freq) {
            (*(index)) = (((3 as i32)) as u32);
            return;
        }
    }
    if (((((policy_mgr_is_current_hwmode_sbs((*(pm_ctx)).psoc)) as i32)) != 0) || ((((policy_mgr_are_sbs_chan((*(pm_ctx)).psoc, (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((0 as i32)) as isize))) as isize)), (*(sta_freq_list).wrapping_offset(((*(ml_sta_idx).wrapping_offset(((1 as i32)) as isize))) as isize)))) as i32)) != 0)) {
        policy_mgr_get_index_for_ml_sta_sap_sbs(pm_ctx, index, sap_freq, sta_freq_list, ml_sta_idx);
        return;
    }
    policy_mgr_get_index_for_ml_sta_sap_dbs(pm_ctx, index, sap_freq, sta_freq_list, ml_sta_idx);
}

// source line 3905
unsafe extern "C" fn policy_mgr_get_index_for_ml_sta_sap_sap(mut pm_ctx: *mut policy_mgr_psoc_priv_obj, mut index: *mut u32, mut ml_sta_freq: u32, mut sap_freq_1: u32, mut sap_freq_2: u32) {
    __qdf_trace_noop((((79 as i32)) as u32), ((b"channel: ML sta0: %d, SAP0: %d, SAP1: %d\0".as_ptr()) as *const u8), ml_sta_freq, sap_freq_1, sap_freq_2);
    if policy_mgr_is_current_hwmode_sbs((*(pm_ctx)).psoc) {
        policy_mgr_get_index_for_3_given_freq_sbs(pm_ctx, index, ml_sta_freq, sap_freq_1, sap_freq_2);
        return;
    }
    policy_mgr_get_index_for_3_given_freq_dbs(pm_ctx, index, ml_sta_freq, sap_freq_1, sap_freq_2);
}

// source line 3952
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_fourth_connection_pcl_table_index(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut index: u32 = (((34 as i32)) as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut count_sap: u32 = (0 as u32);
    let mut count_p2p: u32 = (0 as u32);
    let mut count_sta: u32 = (0 as u32);
    let mut count_ndi: u32 = (0 as u32);
    let mut count_nan_disc: u32 = (0 as u32);
    let mut num_ml_sta: u8 = (0 as u8);
    let mut num_non_ml_sta: u8 = (0 as u8);
    let mut list_sap: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut list_sta: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut list_ndi: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut list_nan_disc: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut ml_sta_idx: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut non_ml_sta_idx: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut freq_list: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut sap_freq: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_fourth_connection_pcl_table_index\0".as_ptr()) as *const u8));
        return index;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    { let __old = count_sap; let __nv = __old.wrapping_add(policy_mgr_mode_specific_connection_count(psoc, (((1 as i32)) as u32), (((((((&raw mut (list_sap))) as *mut u32)).wrapping_offset((count_sap) as isize))) as *mut u32))); count_sap = __nv; __nv };
    count_p2p = policy_mgr_mode_specific_connection_count(psoc, (((3 as i32)) as u32), (((((((&raw mut (list_sap))) as *mut u32)).wrapping_offset((count_sap) as isize))) as *mut u32));
    { let __old = count_p2p; let __nv = __old.wrapping_add(policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (((((((&raw mut (list_sap))) as *mut u32)).wrapping_offset((((count_sap).wrapping_add(count_p2p))) as isize))) as *mut u32))); count_p2p = __nv; __nv };
    { let __old = count_sap; let __nv = __old.wrapping_add(count_p2p); count_sap = __nv; __nv };
    count_sta = policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (((&raw mut (list_sta))) as *mut u32));
    policy_mgr_get_ml_and_non_ml_sta_count(psoc, (((&raw mut (num_ml_sta))) as *mut u8), (((&raw mut (ml_sta_idx))) as *mut u8), (((&raw mut (num_non_ml_sta))) as *mut u8), (((&raw mut (non_ml_sta_idx))) as *mut u8), (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8));
    count_ndi = policy_mgr_mode_specific_connection_count(psoc, (((4 as i32)) as u32), (((&raw mut (list_ndi))) as *mut u32));
    count_nan_disc = policy_mgr_mode_specific_connection_count(psoc, (((5 as i32)) as u32), (((&raw mut (list_nan_disc))) as *mut u32));
    __qdf_trace_noop((((79 as i32)) as u32), ((b"sap/go/cli:%d sta:%d ndi:%d nan disc:%d ml_sta:%d\0".as_ptr()) as *const u8), count_sap, count_sta, count_ndi, count_nan_disc, ((num_ml_sta) as i32));
    if ((((count_sap) == ((((2 as i32)) as u32)))) && (((((num_ml_sta) as i32)) == ((1 as i32))))) {
        policy_mgr_get_index_for_ml_sta_sap_sap(pm_ctx, (((&raw mut (index))) as *mut u32), (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset(((*((((&raw mut (ml_sta_idx))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as isize)), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq);
    } else {
        if ((((((count_sap) == ((((2 as i32)) as u32)))) && (((count_sta) == ((((1 as i32)) as u32)))))) && ((!((num_ml_sta) != 0)))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"channel: sap0: %d, sap1: %d, sta0: %d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq);
            if (((((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                index = (0 as u32);
            } else {
                if (((((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                    index = (0 as u32);
                } else {
                    if (((((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                        index = (((1 as i32)) as u32);
                    } else {
                        if (((((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                            index = (((1 as i32)) as u32);
                        } else {
                            if (((((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                index = (((14 as i32)) as u32);
                            } else {
                                if (((((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                    index = (((15 as i32)) as u32);
                                } else {
                                    index = (((34 as i32)) as u32);
                                }
                            }
                        }
                    }
                }
            }
        } else {
            if ((((((num_ml_sta) as i32)) == ((2 as i32)))) && (((count_sap) == ((((1 as i32)) as u32))))) {
                sap_freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq;
                policy_mgr_get_index_for_ml_sta_sap(pm_ctx, (((&raw mut (index))) as *mut u32), sap_freq, (((&raw mut (freq_list))) as *mut u32), (((&raw mut (ml_sta_idx))) as *mut u8));
            } else {
                if ((((((num_ml_sta) as i32)) == ((2 as i32)))) && (((count_nan_disc) == ((((1 as i32)) as u32))))) {
                    index = (((29 as i32)) as u32);
                } else {
                    if ((((((count_sap) == ((((1 as i32)) as u32)))) && (((count_sta) == ((((2 as i32)) as u32)))))) && ((!((num_ml_sta) != 0)))) {
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"channel: sap0: %d, sta0: %d, sta1: %d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq);
                        if (((((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                            index = (((2 as i32)) as u32);
                        } else {
                            if (((((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                index = (((2 as i32)) as u32);
                            } else {
                                if (((((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                    index = (((3 as i32)) as u32);
                                } else {
                                    if (((((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                        index = (((3 as i32)) as u32);
                                    } else {
                                        index = (((34 as i32)) as u32);
                                    }
                                }
                            }
                        }
                    } else {
                        if ((((((((count_nan_disc) == ((((1 as i32)) as u32)))) && (((count_ndi) == ((((1 as i32)) as u32)))))) && (((count_sap) == ((((1 as i32)) as u32)))))) && ((!((count_p2p) != 0)))) {
                            if (((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                index = (((5 as i32)) as u32);
                            } else {
                                if (((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                    index = (((6 as i32)) as u32);
                                } else {
                                    if (((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                        index = (((7 as i32)) as u32);
                                    } else {
                                        index = (((34 as i32)) as u32);
                                    }
                                }
                            }
                        } else {
                            if ((((((count_nan_disc) == ((((1 as i32)) as u32)))) && (((count_ndi) == ((((1 as i32)) as u32)))))) && (((count_p2p) == ((((1 as i32)) as u32))))) {
                                if (((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                    index = (((11 as i32)) as u32);
                                } else {
                                    if (((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                        index = (((11 as i32)) as u32);
                                    } else {
                                        if (((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                            index = (((11 as i32)) as u32);
                                        } else {
                                            if (((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                                index = (((11 as i32)) as u32);
                                            } else {
                                                index = (((34 as i32)) as u32);
                                            }
                                        }
                                    }
                                }
                            } else {
                                if ((((((count_nan_disc) == ((((1 as i32)) as u32)))) && (((count_ndi) == ((((1 as i32)) as u32)))))) && (((count_sta) == ((((1 as i32)) as u32))))) {
                                    if (((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                        index = (((8 as i32)) as u32);
                                    } else {
                                        if (((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)))) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                            index = (((8 as i32)) as u32);
                                        } else {
                                            if (((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)))) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                                index = (((8 as i32)) as u32);
                                            } else {
                                                if (((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sta))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                                    index = (((8 as i32)) as u32);
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    if ((((((count_nan_disc) == ((((1 as i32)) as u32)))) && (((count_sap) == ((((1 as i32)) as u32)))))) && (((count_sta) == ((((1 as i32)) as u32))))) {
                                        index = (((28 as i32)) as u32);
                                    } else {
                                        if ((((count_nan_disc) == ((((1 as i32)) as u32)))) && (((count_ndi) == ((((2 as i32)) as u32))))) {
                                            if (((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                                index = (((9 as i32)) as u32);
                                            } else {
                                                if (((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                                    index = (((9 as i32)) as u32);
                                                } else {
                                                    if (((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                                        index = (((9 as i32)) as u32);
                                                    } else {
                                                        if (((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_ndi))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                                            index = (((9 as i32)) as u32);
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            if ((count_sap) == ((((3 as i32)) as u32))) {
                                                if policy_mgr_is_current_hwmode_sbs(psoc) {
                                                    policy_mgr_get_index_for_3_given_freq_sbs(pm_ctx, (((&raw mut (index))) as *mut u32), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as isize))).freq);
                                                } else {
                                                    if policy_mgr_is_current_hwmode_dbs(psoc) {
                                                        policy_mgr_get_index_for_3_given_freq_dbs(pm_ctx, (((&raw mut (index))) as *mut u32), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as isize))).freq);
                                                    }
                                                }
                                                if ((index) == ((((34 as i32)) as u32))) {
                                                    if (((((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)) as i32)) != 0))) && ((((wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as isize))).freq)) as i32)) != 0)) {
                                                        index = (((12 as i32)) as u32);
                                                    } else {
                                                        if (((((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))).freq)))) && ((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))).freq)))))) && ((!(wlan_reg_is_24ghz_ch_freq(((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((*((((&raw mut (list_sap))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as isize))).freq))))) {
                                                            index = (((13 as i32)) as u32);
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"mode0:%d mode1:%d mode2:%d chan0:%d chan1:%d chan2:%d chain:%d index:%d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).mode, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).mode, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).mode, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((2 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).chain_mask, index);
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return index;
}

// source line 4361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_nondfs_preferred_channel(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut for_existing_conn: bool, mut vdev_id: u8) -> u32 {
    let mut pcl_channels: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut pcl_weight: [u8; 102] = core::mem::zeroed::<[u8; 102]>();
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: u32 = 0 as u32;
    let mut pcl_len: u32 = (0 as u32);
    let mut non_dfs_freq: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_nondfs_preferred_channel\0".as_ptr()) as *const u8));
        return (((2437 as i32)) as u32);
    }
    freq = (((2437 as i32)) as u32);
    if (((1 as i32)) == (((for_existing_conn) as i32))) {
        if (((1 as i32)) == (((policy_mgr_is_any_nondfs_chnl_present(psoc, (((&raw mut (non_dfs_freq))) as *mut u32))) as i32))) {
            return non_dfs_freq;
        }
        if (((0 as u32)) != (policy_mgr_get_pcl_for_existing_conn(psoc, mode, (((&raw mut (pcl_channels))) as *mut u32), (((&raw mut (pcl_len))) as *mut u32), (((&raw mut (pcl_weight))) as *mut u8), (((102 as u64)) as u32), ((0 as i32)) != 0, vdev_id))) {
            return freq;
        }
    } else {
        if (((0 as u32)) != (policy_mgr_get_pcl(psoc, mode, (((&raw mut (pcl_channels))) as *mut u32), (((&raw mut (pcl_len))) as *mut u32), (((&raw mut (pcl_weight))) as *mut u8), (((102 as u64)) as u32), vdev_id))) {
            return freq;
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (pcl_len))) { break '__kf_loop_1; }
            if (((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0) || ((!(policy_mgr_is_safe_channel(psoc, (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize))))))) {
                continue '__kf_loop_1;
            } else {
                freq = (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize));
                break '__kf_loop_1;
            }
        }
    }
    return freq;
}

// source line 4421
unsafe extern "C" fn policy_mgr_remove_dsrc_channels(mut ch_freq_list: *mut u32, mut num_channels: *mut u32, mut pdev: *mut wlan_objmgr_pdev) {
    let mut num_chan_temp: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(num_channels))))) { break '__kf_loop_1; }
            if (!(wlan_reg_is_dsrc_freq((*(ch_freq_list).wrapping_offset((i) as isize))))) {
                (*(ch_freq_list).wrapping_offset((num_chan_temp) as isize)) = (*(ch_freq_list).wrapping_offset((i) as isize));
                { let __old = num_chan_temp; let __nv = (__old).wrapping_add(1); num_chan_temp = __nv; __old };
            }
        }
    }
    (*(num_channels)) = num_chan_temp;
}

// source line 4438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_valid_chans_from_range(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq_list: *mut u32, mut ch_cnt: *mut u32, mut mode: u32, mut vdev_id: u8) -> u32 {
    let mut ch_weight_list: [u8; 102] = { let mut __init: [u8; 102] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ch_weight_len: u32 = 0 as u32;
    let mut status: u32 = (((16 as i32)) as u32);
    let mut chan_index: u64 = (0 as u64);
    if (((!(!(ch_freq_list).is_null()))) || ((!(!(ch_cnt).is_null())))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL parameters\0".as_ptr()) as *const u8), ((b"policy_mgr_get_valid_chans_from_range\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        chan_index = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_index; let __nv = (__old).wrapping_add(1); chan_index = __nv; __old }; }
            if !(((chan_index) < ((((*(ch_cnt))) as u64)))) { break '__kf_loop_1; }
            (*((((&raw mut (ch_weight_list))) as *mut u8)).wrapping_offset((chan_index) as isize)) = (((255 as i32)) as u8);
        }
    }
    ch_weight_len = (*(ch_cnt));
    if policy_mgr_is_beaconing_mode(mode) {
        policy_mgr_update_with_safe_channel_list(psoc, ch_freq_list, ch_cnt, (((&raw mut (ch_weight_list))) as *mut u8), ch_weight_len);
    }
    status = policy_mgr_mode_specific_modification_on_pcl(psoc, ch_freq_list, (((&raw mut (ch_weight_list))) as *mut u8), ch_cnt, ch_weight_len, mode, vdev_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get modified pcl for mode %d\0".as_ptr()) as *const u8), ((b"policy_mgr_get_valid_chans_from_range\0".as_ptr()) as *const u8), mode);
        return status;
    }
    status = policy_mgr_modify_pcl_based_on_dnbs(psoc, ch_freq_list, (((&raw mut (ch_weight_list))) as *mut u8), ch_cnt);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get modified pcl based on DNBS\0".as_ptr()) as *const u8), ((b"policy_mgr_get_valid_chans_from_range\0".as_ptr()) as *const u8));
        return status;
    }
    policy_mgr_dump_channel_list((*(ch_cnt)), ch_freq_list, (((&raw mut (ch_weight_list))) as *mut u8));
    return status;
}

// source line 4486
#[inline(always)]
unsafe extern "C" fn policy_mgr_append_freq_to_pcl(mut pcl: *mut weighed_pcl, mut count: *mut u32, mut freq: u32, mut weight: u32, mut flag: u32) {
    let mut entry: *mut weighed_pcl = ((((pcl).wrapping_offset(((*(count))) as isize))) as *mut weighed_pcl);
    (*(entry)).freq = freq;
    (*(entry)).weight = weight;
    (*(entry)).flag = flag;
    (*(count)) = (((*(count))).wrapping_add((((1 as i32)) as u32)));
}

// source line 4499
unsafe extern "C" fn policy_mgr_append_5g_nan_social_ch(mut pdev: *mut wlan_objmgr_pdev, mut org_pcl: *mut weighed_pcl, mut count: *mut u32, mut new_pcl: *mut weighed_pcl, mut new_count: *mut u32, mut weight: u32) {
    let mut i: u32 = (0 as u32);
    let mut entry: *mut weighed_pcl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut weighed_pcl);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(count))))) { break '__kf_loop_1; }
            entry = ((((org_pcl).wrapping_offset((i) as isize))) as *mut weighed_pcl);
            if (((*(entry)).freq) == (wlan_nan_get_5ghz_social_ch_freq(pdev))) {
                policy_mgr_append_freq_to_pcl(new_pcl, new_count, (*(entry)).freq, weight, (*(entry)).flag);
                break '__kf_loop_1;
            }
        }
    }
}

// source line 4521
unsafe extern "C" fn policy_mgr_append_5g_non_nan_social_ch(mut pdev: *mut wlan_objmgr_pdev, mut org_pcl: *mut weighed_pcl, mut count: *mut u32, mut new_pcl: *mut weighed_pcl, mut new_count: *mut u32, mut weight: u32) {
    let mut i: u32 = (0 as u32);
    let mut entry: *mut weighed_pcl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut weighed_pcl);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(count))))) { break '__kf_loop_1; }
            entry = ((((org_pcl).wrapping_offset((i) as isize))) as *mut weighed_pcl);
            if (((((((wlan_reg_is_5ghz_ch_freq((*(entry)).freq)) as i32)) != 0) || ((((wlan_reg_is_6ghz_chan_freq((((*(entry)).freq) as u16))) as i32)) != 0))) && ((((*(entry)).freq) != (wlan_nan_get_5ghz_social_ch_freq(pdev))))) {
                policy_mgr_append_freq_to_pcl(new_pcl, new_count, (*(entry)).freq, weight, (*(entry)).flag);
            }
        }
    }
}

// source line 4543
unsafe extern "C" fn policy_mgr_append_2g_nan_social_ch(mut pdev: *mut wlan_objmgr_pdev, mut org_pcl: *mut weighed_pcl, mut count: *mut u32, mut new_pcl: *mut weighed_pcl, mut new_count: *mut u32, mut weight: u32) {
    let mut i: u32 = (0 as u32);
    let mut entry: *mut weighed_pcl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut weighed_pcl);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(count))))) { break '__kf_loop_1; }
            entry = ((((org_pcl).wrapping_offset((i) as isize))) as *mut weighed_pcl);
            if (((*(entry)).freq) == (wlan_nan_get_24ghz_social_ch_freq(pdev))) {
                policy_mgr_append_freq_to_pcl(new_pcl, new_count, (*(entry)).freq, weight, (*(entry)).flag);
                break '__kf_loop_1;
            }
        }
    }
}

// source line 4563
unsafe extern "C" fn policy_mgr_append_2g_non_nan_social_ch(mut pdev: *mut wlan_objmgr_pdev, mut org_pcl: *mut weighed_pcl, mut count: *mut u32, mut new_pcl: *mut weighed_pcl, mut new_count: *mut u32, mut weight: u32) {
    let mut i: u32 = (0 as u32);
    let mut entry: *mut weighed_pcl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut weighed_pcl);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(count))))) { break '__kf_loop_1; }
            entry = ((((org_pcl).wrapping_offset((i) as isize))) as *mut weighed_pcl);
            if (((((wlan_reg_is_24ghz_ch_freq((*(entry)).freq)) as i32)) != 0) && ((((*(entry)).freq) != (wlan_nan_get_24ghz_social_ch_freq(pdev))))) {
                policy_mgr_append_freq_to_pcl(new_pcl, new_count, (*(entry)).freq, weight, (*(entry)).flag);
            }
        }
    }
}

// source line 4583
unsafe extern "C" fn policy_mgr_append_sta_freq_to_pcl(mut org_pcl: *mut weighed_pcl, mut count: *mut u32, mut new_pcl: *mut weighed_pcl, mut new_count: *mut u32, mut sta_freq: u32, mut weight: u32) {
    let mut i: u32 = (0 as u32);
    let mut entry: *mut weighed_pcl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut weighed_pcl);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(count))))) { break '__kf_loop_1; }
            entry = ((((org_pcl).wrapping_offset((i) as isize))) as *mut weighed_pcl);
            if (((*(entry)).freq) == (sta_freq)) {
                policy_mgr_append_freq_to_pcl(new_pcl, new_count, (*(entry)).freq, weight, (*(entry)).flag);
                break '__kf_loop_1;
            }
        }
    }
}

// source line 4603
unsafe extern "C" fn policy_mger_remove_duplicate_freq_with_weight(mut pcl: *mut weighed_pcl, mut count: *mut u32, mut sta_freq: u32, mut weight: u32) {
    let mut i: u32 = (0 as u32);
    let mut entry: *mut weighed_pcl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut weighed_pcl);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(count))))) { break '__kf_loop_1; }
            entry = ((((pcl).wrapping_offset((i) as isize))) as *mut weighed_pcl);
            if (((((*(entry)).freq) == (sta_freq))) && ((((*(entry)).weight) == (weight)))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) < ((*(count)))) {
        '__kf_loop_2: while ((i) < ((((*(count))).wrapping_sub((((1 as i32)) as u32))))) {
            (*(pcl).wrapping_offset((i) as isize)) = (*(pcl).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize));
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
        (*(count)) = i;
    }
}

// source line 4628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_modify_pcl_for_p2p_ndp_concurrency(mut psoc: *mut wlan_objmgr_psoc, mut pcl: *mut weighed_pcl, mut num_pcl: *mut u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut freq_list: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut sta_freq: u32 = 0 as u32;
    let mut vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut num_ml: u8 = (0 as u8);
    let mut num_non_ml: u8 = (0 as u8);
    let mut ml_idx: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut non_ml_idx: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut new_pcl: [weighed_pcl; 102] = { let mut __init: [weighed_pcl; 102] = core::mem::zeroed();
__init };
    let mut new_num_pcl: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: context is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_pcl_for_p2p_ndp_concurrency\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    policy_mgr_get_ml_and_non_ml_sta_count(psoc, (((&raw mut (num_ml))) as *mut u8), (((&raw mut (ml_idx))) as *mut u8), (((&raw mut (num_non_ml))) as *mut u8), (((&raw mut (non_ml_idx))) as *mut u8), (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8));
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((((((num_non_ml) as i32)) > ((1 as i32)))) || ((((((num_non_ml) as i32)) != 0) && ((((num_ml) as i32)) != 0)))) {
        return (0 as u32);
    }
    sta_freq = (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_ml) as u32)))) { break '__kf_loop_1; }
            if (!(wlan_reg_is_24ghz_ch_freq((*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize))))) {
                sta_freq = (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
    }
    if (((((((!((sta_freq) != 0))) || (((sta_freq) == (wlan_nan_get_24ghz_social_ch_freq((*(pm_ctx)).pdev)))))) || (((sta_freq) == (wlan_nan_get_5ghz_social_ch_freq((*(pm_ctx)).pdev)))))) || ((((wlan_reg_is_dfs_for_freq((*(pm_ctx)).pdev, sta_freq)) as i32)) != 0)) {
        policy_mgr_append_5g_nan_social_ch((*(pm_ctx)).pdev, pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), (((255 as i32)) as u32));
        policy_mgr_append_5g_non_nan_social_ch((*(pm_ctx)).pdev, pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), (((235 as i32)) as u32));
        policy_mgr_append_2g_nan_social_ch((*(pm_ctx)).pdev, pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), (((215 as i32)) as u32));
        policy_mgr_append_2g_non_nan_social_ch((*(pm_ctx)).pdev, pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), (((195 as i32)) as u32));
    } else {
        if (((((wlan_reg_is_24ghz_ch_freq(sta_freq)) as i32)) != 0) && (((sta_freq) != (wlan_nan_get_24ghz_social_ch_freq((*(pm_ctx)).pdev))))) {
            policy_mgr_append_5g_nan_social_ch((*(pm_ctx)).pdev, pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), (((255 as i32)) as u32));
            policy_mgr_append_5g_non_nan_social_ch((*(pm_ctx)).pdev, pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), (((235 as i32)) as u32));
            policy_mgr_append_sta_freq_to_pcl(pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), sta_freq, (((215 as i32)) as u32));
            policy_mgr_append_2g_nan_social_ch((*(pm_ctx)).pdev, pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), (((195 as i32)) as u32));
            policy_mgr_append_2g_non_nan_social_ch((*(pm_ctx)).pdev, pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), (((175 as i32)) as u32));
            policy_mger_remove_duplicate_freq_with_weight((((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), sta_freq, (((175 as i32)) as u32));
        } else {
            if (((((wlan_reg_is_5ghz_ch_freq(sta_freq)) as i32)) != 0) || ((((wlan_reg_is_6ghz_chan_freq(((sta_freq) as u16))) as i32)) != 0)) {
                policy_mgr_append_sta_freq_to_pcl(pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), sta_freq, (((255 as i32)) as u32));
                policy_mgr_append_5g_nan_social_ch((*(pm_ctx)).pdev, pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), (((235 as i32)) as u32));
                policy_mgr_append_5g_non_nan_social_ch((*(pm_ctx)).pdev, pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), (((215 as i32)) as u32));
                policy_mger_remove_duplicate_freq_with_weight((((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), sta_freq, (((215 as i32)) as u32));
                policy_mgr_append_2g_nan_social_ch((*(pm_ctx)).pdev, pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), (((195 as i32)) as u32));
                policy_mgr_append_2g_non_nan_social_ch((*(pm_ctx)).pdev, pcl, num_pcl, (((&raw mut (new_pcl))) as *mut weighed_pcl), (((&raw mut (new_num_pcl))) as *mut u32), (((175 as i32)) as u32));
            }
        }
    }
    if (((*(num_pcl))) != (new_num_pcl)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"No.of channels are different in original(%d) and modified PCL(%d)\0".as_ptr()) as *const u8), (*(num_pcl)), new_num_pcl);
    }
    (*(num_pcl)) = new_num_pcl;
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (new_num_pcl))) { break '__kf_loop_2; }
            (*(pcl).wrapping_offset((i) as isize)) = (*((((&raw mut (new_pcl))) as *mut weighed_pcl)).wrapping_offset((i) as isize));
        }
    }
    return (0 as u32);
}

// source line 4763
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_valid_chans(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq_list: *mut u32, mut list_len: *mut u32) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    (*(list_len)) = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_valid_chans\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(((*(pm_ctx)).valid_ch_freq_list_count) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PM valid channel list\0".as_ptr()) as *const u8), ((b"policy_mgr_get_valid_chans\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(list_len)) = (*(pm_ctx)).valid_ch_freq_list_count;
    qdf_mem_copy(((ch_freq_list) as *mut core::ffi::c_void), (((((&raw mut (*(pm_ctx)).valid_ch_freq_list)) as *mut u32)) as *const core::ffi::c_void), (((((((*(pm_ctx)).valid_ch_freq_list_count) as u64)).wrapping_mul((4u64)))) as u32));
    policy_mgr_remove_dsrc_channels(ch_freq_list, list_len, (*(pm_ctx)).pdev);
    return (0 as u32);
}

// source line 4791
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_list_has_24GHz_channel(mut ch_freq_list: *mut u32, mut list_len: u32) -> bool {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (list_len))) { break '__kf_loop_1; }
            if wlan_reg_is_24ghz_ch_freq((*(ch_freq_list).wrapping_offset((i) as isize))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 4805
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_set_sap_mandatory_channels(mut psoc: *mut wlan_objmgr_psoc, mut ch_freq_list: *mut u32, mut len: u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_set_sap_mandatory_channels\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((len) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No mandatory freq/chan configured\0".as_ptr()) as *const u8), ((b"policy_mgr_set_sap_mandatory_channels\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(policy_mgr_list_has_24GHz_channel(ch_freq_list, len))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 2.4GHz channels missing, this is not expected\0".as_ptr()) as *const u8), ((b"policy_mgr_set_sap_mandatory_channels\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"mandatory chan length:%d\0".as_ptr()) as *const u8), (*(pm_ctx)).sap_mandatory_channels_len);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            (*((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)).wrapping_offset((i) as isize)) = (*(ch_freq_list).wrapping_offset((i) as isize));
            __qdf_trace_noop((((79 as i32)) as u32), ((b"chan:%d\0".as_ptr()) as *const u8), (*((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    (*(pm_ctx)).sap_mandatory_channels_len = len;
    return (0 as u32);
}

// source line 4840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sap_mandatory_channel_set(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sap_mandatory_channel_set\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((*(pm_ctx)).sap_mandatory_channels_len) != 0 {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 4857
#[inline(always)]
unsafe extern "C" fn policy_mgr_is_sta_on_indoor_channel(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut conn_index: u32 = 0 as u32;
    let mut freq: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_is_sta_on_indoor_channel\0".as_ptr()) as *const u8));
        return freq;
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == ((0 as u32)))) && ((((wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq)) as i32)) != 0))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return freq;
}

// source line 4884
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_modify_sap_pcl_based_on_mandatory_channel(mut psoc: *mut wlan_objmgr_psoc, mut pcl_list_org: *mut u32, mut weight_list_org: *mut u8, mut pcl_len_org: *mut u32, mut vdev_id: u8) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut pcl_len: u32 = 0 as u32;
    let mut found: bool = false;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut dfs_sta_freq: u32 = 0 as u32;
    let mut indoor_sta_freq: u32 = 0 as u32;
    let mut sta_5GHz_freq: u32 = 0 as u32;
    let mut sta_ch_width: u32 = 0 as u32;
    let mut sta_vdev_id: u8 = 0 as u8;
    let mut scc_on_dfs_channel: u8 = 0 as u8;
    let mut sta_sap_scc_on_5ghz_channel: bool = false;
    let mut scc_on_indoor: bool = false;
    let mut go_count: u8 = 0 as u8;
    let mut go_op_ch_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut go_vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut go_op_ch_freq_5g: u32 = 0 as u32;
    let mut conn_flag: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                pcl_len = (0 as u32);
                dfs_sta_freq = (0 as u32);
                indoor_sta_freq = (0 as u32);
                sta_5GHz_freq = (0 as u32);
                sta_vdev_id = (0 as u8);
                scc_on_dfs_channel = (0 as u8);
                scc_on_indoor = policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc);
                go_op_ch_freq_5g = (0 as u32);
                conn_flag = (0 as u32);
                pm_ctx = policy_mgr_get_context(psoc);
                if (!(!(pm_ctx).is_null())) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_pcl_based_on_mandatory_channel\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
                if (!(((*(pm_ctx)).sap_mandatory_channels_len) != 0)) {
                    return (0 as u32);
                }
                if (!(policy_mgr_list_has_24GHz_channel((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32), (*(pm_ctx)).sap_mandatory_channels_len))) {
                    qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fav channel list is missing 2.4GHz channels\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_sap_pcl_based_on_mandatory_channel\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
                policy_mgr_dump_sap_mandatory(pm_ctx);
                if scc_on_indoor {
                    indoor_sta_freq = policy_mgr_is_sta_on_indoor_channel(psoc);
                }
                policy_mgr_get_sta_sap_scc_on_dfs_chnl(psoc, (((&raw mut (scc_on_dfs_channel))) as *mut u8));
                if (scc_on_dfs_channel) != 0 {
                    policy_mgr_is_sta_present_on_dfs_channel(psoc, (((&raw mut (sta_vdev_id))) as *mut u8), (((&raw mut (dfs_sta_freq))) as *mut u32), (((&raw mut (sta_ch_width))) as *mut u32));
                }
                sta_sap_scc_on_5ghz_channel = policy_mgr_is_connected_sta_5g(psoc, (((&raw mut (sta_5GHz_freq))) as *mut u32));
                go_count = ((policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (go_op_ch_freq_list))) as *mut u32), (((&raw mut (go_vdev_id_list))) as *mut u8), (((3 as i32)) as u32))) as u8);
                if (((((go_count) as i32)) != 0) && ((!(wlan_reg_is_24ghz_ch_freq((*((((&raw mut (go_op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))))) {
                    go_op_ch_freq_5g = (*((((&raw mut (go_op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"go 5/6G present, SAP exclude 5/6G channels\0".as_ptr()) as *const u8));
                }
                policy_mgr_get_ap_6ghz_capable(psoc, vdev_id, (((&raw mut (conn_flag))) as *mut u32));
                i = (0 as u32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((i) < ((*(pcl_len_org)))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                found = ((0 as i32)) != 0;
                if ((i) >= ((((102 as i32)) as u32))) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"index is exceeding NUM_CHANNELS\0".as_ptr()) as *const u8));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (((go_op_ch_freq_5g) != 0) && ((!(wlan_reg_is_24ghz_ch_freq((*(pcl_list_org).wrapping_offset((i) as isize))))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (((((((((scc_on_indoor) as i32)) != 0) && ((((policy_mgr_is_force_scc(psoc)) as i32)) != 0))) && ((((*(pcl_list_org).wrapping_offset((i) as isize))) == (indoor_sta_freq))))) && ((((((wlan_reg_is_5ghz_ch_freq((*(pcl_list_org).wrapping_offset((i) as isize)))) as i32)) != 0) || ((((((wlan_reg_is_6ghz_chan_freq((((*(pcl_list_org).wrapping_offset((i) as isize))) as u16))) as i32)) != 0) && ((((conn_flag) & ((((2 as i32)) as u32)))) != 0)))))) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"indoor chan:%d\0".as_ptr()) as *const u8), (*(pcl_list_org).wrapping_offset((i) as isize)));
                    found = ((1 as i32)) != 0;
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((((((scc_on_dfs_channel) as i32)) != 0) && ((((policy_mgr_is_force_scc(psoc)) as i32)) != 0))) && ((((*(pcl_list_org).wrapping_offset((i) as isize))) == (dfs_sta_freq)))) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"dfs chan:%d\0".as_ptr()) as *const u8), (*(pcl_list_org).wrapping_offset((i) as isize)));
                    found = ((1 as i32)) != 0;
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((((((sta_sap_scc_on_5ghz_channel) as i32)) != 0) && ((((policy_mgr_is_force_scc(psoc)) as i32)) != 0))) && ((((*(pcl_list_org).wrapping_offset((i) as isize))) == (sta_5GHz_freq)))) {
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"scc chan:%d\0".as_ptr()) as *const u8), (*(pcl_list_org).wrapping_offset((i) as isize)));
                    found = ((1 as i32)) != 0;
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                {
                    j = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((*(pm_ctx)).sap_mandatory_channels_len))) { break '__kf_loop_1; }
                        if (((*(pcl_list_org).wrapping_offset((i) as isize))) == ((*((((&raw mut (*(pm_ctx)).sap_mandatory_channels)) as *mut u32)).wrapping_offset((j) as isize)))) {
                            found = ((1 as i32)) != 0;
                            break '__kf_loop_1;
                        }
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: update_pcl
            2 => {
                if (((((found) as i32)) != 0) && (((pcl_len) < ((((102 as i32)) as u32))))) {
                    (*(pcl_list_org).wrapping_offset((pcl_len) as isize)) = (*(pcl_list_org).wrapping_offset((i) as isize));
                    (*(weight_list_org).wrapping_offset(({ let __old = pcl_len; let __nv = (__old).wrapping_add(1); pcl_len = __nv; __old }) as isize)) = (*(weight_list_org).wrapping_offset((i) as isize));
                }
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
                (*(pcl_len_org)) = pcl_len;
                return (0 as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 5001
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_sap_on_non_psc_channel(mut psoc: *mut wlan_objmgr_psoc, mut intf_ch_freq: *mut u32, mut vdev_id: u8) {
    let mut pcl: policy_mgr_pcl_list = core::mem::zeroed::<policy_mgr_pcl_list>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut ap_pwr_type_6g: u32 = (0 as u32);
    if (!(wlan_reg_is_6ghz_chan_freq((((*(intf_ch_freq))) as u16)))) {
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is not present\0".as_ptr()) as *const u8), ((b"policy_mgr_sap_on_non_psc_channel\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    ap_pwr_type_6g = wlan_mlme_get_6g_ap_power_type(vdev);
    qdf_mem_zero((((((&raw mut (pcl))) as *mut policy_mgr_pcl_list)) as *mut core::ffi::c_void), (((516u64)) as u32));
    status = policy_mgr_get_pcl_for_existing_conn(psoc, (((1 as i32)) as u32), (((&raw mut (pcl).pcl_list)) as *mut u32), (((&raw mut (pcl).pcl_len)) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((102 as u64)) as u32), ((0 as i32)) != 0, vdev_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get PCL for SAP\0".as_ptr()) as *const u8), ((b"policy_mgr_sap_on_non_psc_channel\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((pcl).pcl_len))) { break '__kf_loop_1; }
            if (((((((wlan_reg_is_6ghz_chan_freq((((*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize))) as u16))) as i32)) != 0) && ((((*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize))) == ((*(intf_ch_freq))))))) && (((ap_pwr_type_6g) == ((((2 as i32)) as u32))))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"STA is in PSC channel %d in VLP mode, Hence SAP + STA allowed in PSC\0".as_ptr()) as *const u8), (*(intf_ch_freq)));
                (*(intf_ch_freq)) = (0 as u32);
                wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
                return;
            }
        }
    }
    (*(intf_ch_freq)) = (*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
}

// source line 5059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_sap_mandatory_channel(mut psoc: *mut wlan_objmgr_psoc, mut sap_ch_freq: u32, mut intf_ch_freq: *mut u32, mut vdev_id: u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut pcl: policy_mgr_pcl_list = core::mem::zeroed::<policy_mgr_pcl_list>();
    let mut i: u32 = 0 as u32;
    let mut sap_new_freq: u32 = 0 as u32;
    let mut mcc_to_scc_switch: u8 = 0 as u8;
    let mut sta_count: u8 = 0 as u8;
    let mut user_config_freq: u32 = 0 as u32;
    let mut sta_sap_scc_on_indoor_channel: bool = false;
    '__lbl_update_freq: {
        user_config_freq = (0 as u32);
        sta_sap_scc_on_indoor_channel = policy_mgr_get_sta_sap_scc_allowed_on_indoor_chnl(psoc);
        mcc_to_scc_switch = ((policy_mgr_get_mcc_to_scc_switch_mode(psoc)) as u8);
        if wlan_nan_is_disc_active(psoc) {
            return (0 as u32);
        }
        sta_count = ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
        if (((!((sta_count) != 0))) || (((((mcc_to_scc_switch) as i32)) != ((4 as i32))))) {
            return (((16 as i32)) as u32);
        }
        pm_ctx = policy_mgr_get_context(psoc);
        if (!(!(pm_ctx).is_null())) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sap_mandatory_channel\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        qdf_mem_zero((((((&raw mut (pcl))) as *mut policy_mgr_pcl_list)) as *mut core::ffi::c_void), (((516u64)) as u32));
        status = policy_mgr_get_pcl_for_existing_conn(psoc, (((1 as i32)) as u32), (((&raw mut (pcl).pcl_list)) as *mut u32), (((&raw mut (pcl).pcl_len)) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((102 as u64)) as u32), ((0 as i32)) != 0, vdev_id);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get PCL for SAP\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sap_mandatory_channel\0".as_ptr()) as *const u8));
            return status;
        }
        if (((!(((pcl).pcl_len) != 0))) && ((!((policy_mgr_mode_specific_connection_count(psoc, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)))) {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"policy_mgr_get_pcl_for_existing_conn returned no pcl\0".as_ptr()) as *const u8));
            status = policy_mgr_get_pcl(psoc, (((1 as i32)) as u32), (((&raw mut (pcl).pcl_list)) as *mut u32), (((&raw mut (pcl).pcl_len)) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((102 as u64)) as u32), vdev_id);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get PCL for SAP: policy_mgr_get_pcl\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sap_mandatory_channel\0".as_ptr()) as *const u8));
                return status;
            }
        }
        status = policy_mgr_modify_sap_pcl_based_on_mandatory_channel(psoc, (((&raw mut (pcl).pcl_list)) as *mut u32), (((&raw mut (pcl).weight_list)) as *mut u8), (((&raw mut (pcl).pcl_len)) as *mut u32), vdev_id);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to modify SAP PCL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sap_mandatory_channel\0".as_ptr()) as *const u8));
            return status;
        }
        if (!(((pcl).pcl_len) != 0)) {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No common channel between mandatory list & PCL\0".as_ptr()) as *const u8), ((b"policy_mgr_get_sap_mandatory_channel\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if policy_mgr_are_sbs_chan(psoc, sap_ch_freq, (*(intf_ch_freq))) {
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((pcl).pcl_len))) { break '__kf_loop_1; }
                    if (((*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize))) == (sap_ch_freq)) {
                        __qdf_trace_noop((((79 as i32)) as u32), ((b"As both freq, %d and %d are SBS, allow sap on mandatory freq %d\0".as_ptr()) as *const u8), sap_ch_freq, (*(intf_ch_freq)), sap_ch_freq);
                        (*(intf_ch_freq)) = (0 as u32);
                        return (0 as u32);
                    }
                }
            }
        }
        if (!(wlan_reg_is_24ghz_ch_freq((*(intf_ch_freq))))) {
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((pcl).pcl_len))) { break '__kf_loop_2; }
                    if policy_mgr_are_sbs_chan(psoc, (*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize)), (*(intf_ch_freq))) {
                        sap_new_freq = (*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize));
                        break '__lbl_update_freq;
                    }
                }
            }
        }
        sap_new_freq = (*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((pcl).pcl_len))) { break '__kf_loop_3; }
                if (((*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize))) == ((*(intf_ch_freq)))) {
                    sap_new_freq = (*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize));
                    break '__kf_loop_3;
                }
            }
        }
        user_config_freq = policy_mgr_get_user_config_sap_freq(psoc, vdev_id);
        {
            i = (0 as u32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((pcl).pcl_len))) { break '__kf_loop_4; }
                if (((((((wlan_reg_is_freq_indoor((*(pm_ctx)).pdev, (*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0) && ((!(wlan_reg_is_6ghz_chan_freq((((*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize))) as u16))))))) && ((((sta_sap_scc_on_indoor_channel) as i32)) != 0)) {
                    sap_new_freq = (*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize));
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"Choose Indoor channel from PCL list %d sap_new_freq %d\0".as_ptr()) as *const u8), (*(intf_ch_freq)), sap_new_freq);
                    break '__lbl_update_freq;
                }
                if (((user_config_freq) != 0) && ((((*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize))) == (user_config_freq)))) {
                    sap_new_freq = (*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize));
                    __qdf_trace_noop((((79 as i32)) as u32), ((b"Prefer starting SAP on user configured channel:%d\0".as_ptr()) as *const u8), sap_new_freq);
                    break '__lbl_update_freq;
                }
            }
        }
        if (((((wlan_reg_is_6ghz_chan_freq(((sap_ch_freq) as u16))) as i32)) != 0) || ((((((wlan_reg_is_5ghz_ch_freq(sap_ch_freq)) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq((*(intf_ch_freq)))) as i32)) != 0)))) {
            {
                i = (0 as u32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((pcl).pcl_len))) { break '__kf_loop_5; }
                    if (((*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize))) == ((*(intf_ch_freq)))) {
                        sap_new_freq = (*((((&raw mut (pcl).pcl_list)) as *mut u32)).wrapping_offset((i) as isize));
                        break '__kf_loop_5;
                    }
                }
            }
        }
    } // label: update_freq
    (*(intf_ch_freq)) = sap_new_freq;
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Mandatory channel:%d org sap ch %d\0".as_ptr()) as *const u8), (*(intf_ch_freq)), sap_ch_freq);
    return (0 as u32);
    0 as u32
}

// source line 5230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_valid_chan_weights(mut psoc: *mut wlan_objmgr_psoc, mut weight: *mut policy_mgr_pcl_chan_weights, mut mode: u32, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut info: [policy_mgr_conc_connection_info; 4] = { let mut __init: [policy_mgr_conc_connection_info; 4] = core::mem::zeroed();
__init[0].mode = (0 as u32);
__init };
    let mut num_del: u8 = (0 as u8);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut strict_follow_pcl: bool = ((0 as i32)) != 0;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_valid_chan_weights\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_set((((((&raw mut (*(weight)).weighed_valid_list)) as *mut u8)) as *mut core::ffi::c_void), (((102 as i32)) as u32), (0 as u32));
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((((((mode) == ((((3 as i32)) as u32)))) || (((mode) == ((((2 as i32)) as u32)))))) || (((((mode) == ((0 as u32)))) && ((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)))) {
        if ((mode) == ((0 as u32))) {
            if (((((((policy_mgr_concurrent_sta_on_different_mac(psoc)) as i32)) != 0) && ((!(wlan_cm_same_band_sta_allowed(psoc)))))) && (((*(weight)).pcl_len) != 0)) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"sta follow pcl strictly\0".as_ptr()) as *const u8));
                strict_follow_pcl = ((1 as i32)) != 0;
            }
            if !(vdev).is_null() {
                policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, ((wlan_vdev_get_id(vdev)) as u32), (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_del))) as *mut u8));
            } else {
                policy_mgr_store_and_del_conn_info(psoc, mode, ((1 as i32)) != 0, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_del))) as *mut u8));
            }
        }
        if ((((((mode) == ((((3 as i32)) as u32)))) || (((mode) == ((((2 as i32)) as u32)))))) && ((((policy_mgr_get_beaconing_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0) || ((policy_mgr_mode_specific_connection_count(psoc, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)))) {
            strict_follow_pcl = ((1 as i32)) != 0;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(weight)).saved_num_chan))) { break '__kf_loop_1; }
                if (!(policy_mgr_is_concurrency_allowed(psoc, mode, (*((((&raw mut (*(weight)).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize)), (((3 as i32)) as u32), policy_mgr_get_conc_ext_flags(vdev, ((0 as i32)) != 0), (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list)))) {
                    continue '__kf_loop_1;
                }
                if strict_follow_pcl {
                    continue '__kf_loop_1;
                }
                (*((((&raw mut (*(weight)).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = (((1 as i32)) as u8);
            }
        }
        if ((mode) == ((0 as u32))) {
            policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_del);
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(weight)).saved_num_chan))) { break '__kf_loop_2; }
            {
                j = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(weight)).pcl_len))) { break '__kf_loop_3; }
                    if (((*((((&raw mut (*(weight)).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize))) == ((*((((&raw mut (*(weight)).pcl_list)) as *mut u32)).wrapping_offset((j) as isize)))) {
                        (*((((&raw mut (*(weight)).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(weight)).weight_list)) as *mut u8)).wrapping_offset((j) as isize));
                        break '__kf_loop_3;
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 5333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_mode_specific_get_channel(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32) -> u32 {
    let mut conn_index: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut freq: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_mode_specific_get_channel\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    {
        conn_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = conn_index; let __nv = (__old).wrapping_add(1); conn_index = __nv; __old }; }
            if !(((conn_index) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).mode) == (mode))) && ((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).in_use) as i32)) != 0)) {
                freq = ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((conn_index) as isize))).freq;
                break '__kf_loop_1;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return freq;
}

// source line 5360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_connection_count_with_ch_freq(mut ch_freq: u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut count: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).in_use) as i32)) != 0) && (((ch_freq) == (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset((i) as isize))).freq)))) {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    return count;
}

// source line 5374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_alternate_channel_for_sap(mut psoc: *mut wlan_objmgr_psoc, mut sap_vdev_id: u8, mut sap_ch_freq: u32, mut pref_band: u32) -> u32 {
    let mut pcl_channels: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut pcl_weight: [u8; 102] = core::mem::zeroed::<[u8; 102]>();
    let mut ch_freq: u32 = (0 as u32);
    let mut pcl_len: u32 = (0 as u32);
    let mut first_valid_dfs_5g_freq: u32 = (0 as u32);
    let mut first_valid_non_dfs_5g_freq: u32 = (0 as u32);
    let mut first_valid_6g_freq: u32 = (0 as u32);
    let mut info: policy_mgr_conc_connection_info = core::mem::zeroed::<policy_mgr_conc_connection_info>();
    let mut num_cxn_del: u8 = (0 as u8);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut i: u8 = 0 as u8;
    let mut con_mode: u32 = 0 as u32;
    let mut is_6ghz_cap: bool = false;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Context\0".as_ptr()) as *const u8), ((b"policy_mgr_get_alternate_channel_for_sap\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    con_mode = policy_mgr_con_mode_by_vdev_id(psoc, sap_vdev_id);
    is_6ghz_cap = policy_mgr_get_ap_6ghz_capable(psoc, sap_vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, ((sap_vdev_id) as u32), (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del))) as *mut u8));
    if (((0 as u32)) == (policy_mgr_get_pcl(psoc, con_mode, (((&raw mut (pcl_channels))) as *mut u32), (((&raw mut (pcl_len))) as *mut u32), (((&raw mut (pcl_weight))) as *mut u8), (((102 as u64)) as u32), sap_vdev_id))) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (pcl_len))) { break '__kf_loop_1; }
                if (((*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize))) == (sap_ch_freq)) {
                    continue '__kf_loop_1;
                }
                if (((!(is_6ghz_cap))) && ((((wlan_reg_is_6ghz_chan_freq((((*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize))) as u16))) as i32)) != 0)) {
                    continue '__kf_loop_1;
                }
                if (((policy_mgr_get_connection_count(psoc)) != 0) && ((((policy_mgr_are_2_freq_on_same_mac(psoc, sap_ch_freq, (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                    continue '__kf_loop_1;
                }
                if (policy_mgr_get_connection_count_with_ch_freq((*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize)))) != 0 {
                    ch_freq = (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize));
                    break '__kf_loop_1;
                } else {
                    if (!((ch_freq) != 0)) {
                        ch_freq = (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
                if (((!((first_valid_non_dfs_5g_freq) != 0))) && ((((wlan_reg_is_5ghz_ch_freq((*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                    if (!(wlan_reg_is_dfs_in_secondary_list_for_freq((*(pm_ctx)).pdev, (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize))))) {
                        first_valid_non_dfs_5g_freq = (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize));
                        if ((pref_band) == ((((1 as i32)) as u32))) {
                            break '__kf_loop_1;
                        }
                    } else {
                        if (!((first_valid_dfs_5g_freq) != 0)) {
                            first_valid_dfs_5g_freq = (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize));
                        }
                    }
                }
                if (((!((first_valid_6g_freq) != 0))) && ((((wlan_reg_is_6ghz_chan_freq((((*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize))) as u16))) as i32)) != 0)) {
                    first_valid_6g_freq = (*((((&raw mut (pcl_channels))) as *mut u32)).wrapping_offset((i) as isize));
                    if ((pref_band) == ((((2 as i32)) as u32))) {
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
    if ((((num_cxn_del) as i32)) > ((0 as i32))) {
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (info))) as *mut policy_mgr_conc_connection_info), num_cxn_del);
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    if ((pref_band) == ((((2 as i32)) as u32))) {
        if (first_valid_6g_freq) != 0 {
            ch_freq = first_valid_6g_freq;
        } else {
            if (first_valid_non_dfs_5g_freq) != 0 {
                ch_freq = first_valid_non_dfs_5g_freq;
            } else {
                if (first_valid_dfs_5g_freq) != 0 {
                    ch_freq = first_valid_dfs_5g_freq;
                }
            }
        }
    } else {
        if ((pref_band) == ((((1 as i32)) as u32))) {
            if (first_valid_non_dfs_5g_freq) != 0 {
                ch_freq = first_valid_non_dfs_5g_freq;
            } else {
                if (first_valid_dfs_5g_freq) != 0 {
                    ch_freq = first_valid_dfs_5g_freq;
                }
            }
        }
    }
    return ch_freq;
}

// source line 5486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_dump_channel_list(mut len: u32, mut pcl_channels: *mut u32, mut pcl_weight: *mut u8) -> bool {
    let mut idx: u32 = 0 as u32;
    let mut buff_len: u32 = 0 as u32;
    let mut num: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    let mut chan_buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    buff_len = (((((if ((len) < ((((39 as i32)) as u32))) { len } else { (((39 as i32)) as u32) })).wrapping_mul((((10 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)));
    chan_buff = ((__qdf_mem_malloc(((buff_len) as u64), ((b"policy_mgr_dump_channel_list\0".as_ptr()) as *const u8), (((5493 as i32)) as u32))) as *mut u8);
    if (!(!(chan_buff).is_null())) {
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"Total PCL Chan Freq %d\0".as_ptr()) as *const u8), len);
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) < (len))) && (((idx) < ((((102 as i32)) as u32)))))) { break '__kf_loop_1; }
            { let __old = num; let __nv = __old.wrapping_add(((scnprintf((chan_buff).wrapping_offset((num) as isize), ((((buff_len).wrapping_sub(num))) as u64), ((b" %d[%d]\0".as_ptr()) as *const u8), (*(pcl_channels).wrapping_offset((idx) as isize)), (((*(pcl_weight).wrapping_offset((idx) as isize))) as i32))) as u32)); num = __nv; __nv };
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            if ((count) >= ((((39 as i32)) as u32))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Freq[weight]:%s\0".as_ptr()) as *const u8), chan_buff);
                count = (0 as u32);
                num = (0 as u32);
            }
        }
    }
    if (num) != 0 {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Freq[weight]:%s\0".as_ptr()) as *const u8), chan_buff);
    }
    __qdf_mem_free(((chan_buff) as *mut core::ffi::c_void));
    return ((1 as i32)) != 0;
}

// source line 5520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_filter_passive_ch(mut pdev: *mut wlan_objmgr_pdev, mut ch_freq_list: *mut u32, mut ch_cnt: *mut u32) -> u32 {
    let mut ch_index: u64 = 0 as u64;
    let mut target_ch_cnt: u64 = (0 as u64);
    if (((((!(!(pdev).is_null()))) || ((!(!(ch_freq_list).is_null()))))) || ((!(!(ch_cnt).is_null())))) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL parameters\0".as_ptr()) as *const u8), ((b"policy_mgr_filter_passive_ch\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    {
        ch_index = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ch_index; let __nv = (__old).wrapping_add(1); ch_index = __nv; __old }; }
            if !(((ch_index) < ((((*(ch_cnt))) as u64)))) { break '__kf_loop_1; }
            if wlan_reg_is_passive_for_freq(pdev, (*(ch_freq_list).wrapping_offset((ch_index) as isize))) {
                __qdf_trace_noop((((79 as i32)) as u32), ((b"Remove freq: %d from list as it's passive\0".as_ptr()) as *const u8), (*(ch_freq_list).wrapping_offset((ch_index) as isize)));
                continue '__kf_loop_1;
            }
            (*(ch_freq_list).wrapping_offset(({ let __old = target_ch_cnt; let __nv = (__old).wrapping_add(1); target_ch_cnt = __nv; __old }) as isize)) = (*(ch_freq_list).wrapping_offset((ch_index) as isize));
        }
    }
    (*(ch_cnt)) = ((target_ch_cnt) as u32);
    return (0 as u32);
}

// source line 5547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_3rd_conn_on_same_band_allowed(mut psoc: *mut wlan_objmgr_psoc, mut mode: u32, mut ch_freq: u32) -> bool {
    let mut pcl: u32 = (0 as u32);
    let mut conc_system_pref: u32 = (0 as u32);
    let mut third_index: u32 = (0 as u32);
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut ret: bool = ((0 as i32)) != 0;
    let mut force_scc: bool = policy_mgr_is_3vifs_mcc_to_scc_enabled(psoc);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: context is NULL\0".as_ptr()) as *const u8), ((b"policy_mgr_is_3rd_conn_on_same_band_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((!(force_scc))) && (((((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) != (ch_freq))) || (((((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq) != (((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq)))))) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"No MCC support in 3vif in same mac: %d %d %d\0".as_ptr()) as *const u8), ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((0 as i32)) as isize))).freq, ((*((((&raw mut (pm_conc_connection_list))) as *mut policy_mgr_conc_connection_info)).wrapping_offset(((1 as i32)) as isize))).freq, ch_freq);
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"pref:%d requested mode:%d\0".as_ptr()) as *const u8), (((*(pm_ctx)).cur_conc_system_pref) as i32), mode);
    match (((((*(pm_ctx)).cur_conc_system_pref) as i32)) as i128) {
        0 => '__kf_sw_1: {
            conc_system_pref = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            conc_system_pref = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            conc_system_pref = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unknown cur_conc_system_pref value %d\0".as_ptr()) as *const u8), ((b"policy_mgr_is_3rd_conn_on_same_band_allowed\0".as_ptr()) as *const u8), (((*(pm_ctx)).cur_conc_system_pref) as i32));
            break '__kf_sw_1;
        },
    }
    third_index = policy_mgr_get_third_connection_pcl_table_index(psoc);
    if (((((164 as i32)) as u32)) == (third_index)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: couldn't find index for 3rd connection pcl table\0".as_ptr()) as *const u8), ((b"policy_mgr_is_3rd_conn_on_same_band_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) == ((1 as i32))) {
        pcl = (*(((((((((((third_connection_pcl_dbs_table) as *mut [[u32; 3]; 8])).wrapping_offset((third_index) as isize))) as *mut [u32; 3])).wrapping_offset((mode) as isize))) as *const u32)).wrapping_offset((conc_system_pref) as isize));
    } else {
        pcl = (*(((((((((((third_connection_pcl_non_dbs_table) as *mut [[u32; 3]; 8])).wrapping_offset((third_index) as isize))) as *mut [u32; 3])).wrapping_offset((mode) as isize))) as *const u32)).wrapping_offset((conc_system_pref) as isize));
    }
    __qdf_trace_noop((((79 as i32)) as u32), ((b"pcl for third connection mode %s is %d %s\0".as_ptr()) as *const u8), device_mode_to_string(mode), pcl, pcl_type_to_string(pcl));
    match ((pcl) as i128) {
        3 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 27 | 28 | 30 | 31 | 32 | 33 | 34 | 4 | 22 | 23 | 24 | 25 | 29 => '__kf_sw_2: {
            ret = ((1 as i32)) != 0;
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            __qdf_trace_noop((((79 as i32)) as u32), ((b"Not in SCC case\0".as_ptr()) as *const u8));
            ret = ((0 as i32)) != 0;
            break '__kf_sw_2;
        },
    }
    return ret;
}

// source line 5651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_sta_chan_valid_for_connect_and_roam(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut sap_count: u32 = 0 as u32;
    let mut skip_6g_and_indoor_freq: bool = false;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return ((1 as i32)) != 0;
    }
    skip_6g_and_indoor_freq = wlan_scan_cfg_skip_6g_and_indoor_freq(psoc);
    sap_count = policy_mgr_get_sap_mode_count(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (((((((((skip_6g_and_indoor_freq) as i32)) != 0) && ((sap_count) != 0))) && ((!(policy_mgr_is_hw_dbs_capable(psoc)))))) && ((((((wlan_reg_is_6ghz_chan_freq(((freq) as u16))) as i32)) != 0) || ((((wlan_reg_is_freq_indoor(pdev, freq)) as i32)) != 0)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 5691
unsafe extern "C" fn _policy_mgr_is_vdev_ll_sap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut ap_type: u32) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_ll_sap: bool = ((0 as i32)) != 0;
    let mut mode: u32 = 0 as u32;
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut profile: u32 = (0 as u32);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pm_ctx\0".as_ptr()) as *const u8), ((b"_policy_mgr_is_vdev_ll_sap\0".as_ptr()) as *const u8));
        return is_ll_sap;
    }
    mode = wlan_get_opmode_from_vdev_id((*(pm_ctx)).pdev, ((vdev_id) as u8));
    if ((mode) != ((((1 as i32)) as u32))) {
        return is_ll_sap;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: invalid vdev\0".as_ptr()) as *const u8), ((b"_policy_mgr_is_vdev_ll_sap\0".as_ptr()) as *const u8), vdev_id);
        return is_ll_sap;
    }
    profile = wlan_mlme_get_ap_policy(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    match ((ap_type) as i128) {
        0 => '__kf_sw_1: {
            if ((profile) == ((((3 as i32)) as u32))) {
                is_ll_sap = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((((profile) == ((((1 as i32)) as u32)))) || (((profile) == ((((2 as i32)) as u32))))) {
                is_ll_sap = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((((profile) == ((((1 as i32)) as u32)))) || (((profile) == ((((2 as i32)) as u32)))))) || (((profile) == ((((3 as i32)) as u32))))) {
                is_ll_sap = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ap type %d\0".as_ptr()) as *const u8), ((b"_policy_mgr_is_vdev_ll_sap\0".as_ptr()) as *const u8), ap_type);
        },
    }
    return is_ll_sap;
}

// source line 5746
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_vdev_ll_sap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> bool {
    return _policy_mgr_is_vdev_ll_sap(psoc, vdev_id, (((2 as i32)) as u32));
}

// source line 5753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_vdev_ll_ht_sap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> bool {
    return _policy_mgr_is_vdev_ll_sap(psoc, vdev_id, (0 as u32));
}

// source line 5760
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_is_vdev_ll_lt_sap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32) -> bool {
    return _policy_mgr_is_vdev_ll_sap(psoc, vdev_id, (((1 as i32)) as u32));
}

// source line 5767
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_get_pcl_ch_list_for_ll_sap(mut psoc: *mut wlan_objmgr_psoc, mut pcl: *mut policy_mgr_pcl_list, mut vdev_id: u8, mut info: *mut connection_info, mut connection_count: *mut u8) -> u32 {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut num_cxn_del: u8 = (0 as u8);
    let mut pm_info: policy_mgr_conc_connection_info = { let mut __init: policy_mgr_conc_connection_info = core::mem::zeroed();
__init.mode = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    policy_mgr_store_and_del_conn_info_by_vdev_id(psoc, ((vdev_id) as u32), (((&raw mut (pm_info))) as *mut policy_mgr_conc_connection_info), (((&raw mut (num_cxn_del))) as *mut u8));
    status = policy_mgr_get_pcl(psoc, (((6 as i32)) as u32), (((&raw mut (*(pcl)).pcl_list)) as *mut u32), (((&raw mut (*(pcl)).pcl_len)) as *mut u32), (((&raw mut (*(pcl)).weight_list)) as *mut u8), (((102 as u64)) as u32), vdev_id);
    (*(connection_count)) = ((policy_mgr_get_connection_info(psoc, info)) as u8);
    if ((((num_cxn_del) as i32)) > ((0 as i32))) {
        policy_mgr_restore_deleted_conn_info(psoc, (((&raw mut (pm_info))) as *mut policy_mgr_conc_connection_info), num_cxn_del);
    }
    qdf_mutex_release((((&raw mut (*(pm_ctx)).qdf_conc_list_lock)) as *mut qdf_lock_s));
    return status;
}

// source line 5820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_mon_sbs_mac0_freq(mut psoc: *mut wlan_objmgr_psoc, mut freq: u32) -> bool {
    let mut pm_ctx: *mut policy_mgr_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_psoc_priv_obj);
    let mut freq_range: *mut policy_mgr_freq_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_freq_range);
    pm_ctx = policy_mgr_get_context(psoc);
    if (!(!(pm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    if policy_mgr_is_dynamic_sbs_enabled(psoc) {
        freq_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((4 as i32)) as isize))) as *mut policy_mgr_freq_range);
    } else {
        freq_range = (((((((&raw mut ((*(pm_ctx)).hw_mode).freq_range_caps)) as *mut [policy_mgr_freq_range; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut policy_mgr_freq_range);
    }
    if policy_mgr_is_freq_on_mac_id(freq_range, freq, (0 as u8)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 5846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn policy_mgr_modify_pcl_for_vlp_channels(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut pcl: *mut weighed_pcl, mut num_pcl: u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut country: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    wlan_reg_read_current_country(psoc, (((&raw mut (country))) as *mut u8));
    if (!((wlan_reg_get_num_rules_of_ap_pwr_type(pdev, (((2 as i32)) as u32))) != 0)) {
        __qdf_trace_noop((((79 as i32)) as u32), ((b"Current country %.2s don't support VLP\0".as_ptr()) as *const u8), (((&raw mut (country))) as *mut u8));
        return (((4 as i32)) as u32);
    }
    if (!((num_pcl) != 0)) {
        qdf_trace_msg((((79 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid number of channel length\0".as_ptr()) as *const u8), ((b"policy_mgr_modify_pcl_for_vlp_channels\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_pcl))) { break '__kf_loop_1; }
            if wlan_reg_is_vlp_depriority_freq(pdev, ((*(pcl).wrapping_offset((i) as isize))).freq) {
                ((*(pcl).wrapping_offset((i) as isize))).weight = (((175 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

