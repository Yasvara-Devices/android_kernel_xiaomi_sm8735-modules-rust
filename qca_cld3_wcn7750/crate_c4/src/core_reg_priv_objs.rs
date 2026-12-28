// ===========================================================================
// LAYER 1: Module Core Logic — reg_priv_objs
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_priv_objs.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_psoc_obj(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_regulatory_psoc_priv_obj {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_get_psoc_obj\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    }
    psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((13 as i32)) as u32))) as *mut wlan_regulatory_psoc_priv_obj);
    return psoc_priv_obj;
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_pdev_obj(mut pdev: *mut wlan_objmgr_pdev) -> *mut wlan_regulatory_pdev_priv_obj {
    let mut pdev_reg: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"reg_get_pdev_obj\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    }
    pdev_reg = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((13 as i32)) as u32))) as *mut wlan_regulatory_pdev_priv_obj);
    return pdev_reg;
}

// source line 83
unsafe extern "C" fn reg_set_5dot9_ghz_chan_in_master_mode(mut soc_reg_obj: *mut wlan_regulatory_psoc_priv_obj) {
    (*(soc_reg_obj)).enable_5dot9_ghz_chan_in_master_mode = ((0 as i32)) != 0;
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_regulatory_psoc_obj_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut soc_reg_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut mas_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut chan_enum: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut phy_cnt: u8 = 0 as u8;
    soc_reg_obj = ((__qdf_mem_malloc((93968u64), ((b"wlan_regulatory_psoc_obj_created_notification\0".as_ptr()) as *const u8), (((107 as i32)) as u32))) as *mut wlan_regulatory_psoc_priv_obj);
    if (!(!(soc_reg_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(soc_reg_obj)).offload_enabled = ((0 as i32)) != 0;
    (*(soc_reg_obj)).psoc_ptr = psoc;
    (*(soc_reg_obj)).dfs_enabled = ((1 as i32)) != 0;
    (*(soc_reg_obj)).band_capability = (((7 as u64)) as u32);
    (*(soc_reg_obj)).enable_11d_supp = ((0 as i32)) != 0;
    (*(soc_reg_obj)).indoor_chan_enabled = ((1 as i32)) != 0;
    (*(soc_reg_obj)).force_ssc_disable_indoor_channel = ((0 as i32)) != 0;
    (*(soc_reg_obj)).vdev_cnt_11d = (0 as u8);
    (*(soc_reg_obj)).vdev_id_for_11d_scan = (((255 as i32)) as u8);
    (*(soc_reg_obj)).restart_beaconing = (((1 as i32)) as u32);
    (*(soc_reg_obj)).enable_srd_chan_in_master_mode = (((255 as i32)) as u8);
    (*(soc_reg_obj)).enable_11d_in_world_mode = ((0 as i32)) != 0;
    (*(soc_reg_obj)).five_dot_nine_ghz_supported = ((0 as i32)) != 0;
    reg_set_5dot9_ghz_chan_in_master_mode(soc_reg_obj);
    (*(soc_reg_obj)).retain_nol_across_regdmn_update = ((0 as i32)) != 0;
    (*(soc_reg_obj)).is_ext_tpc_supported = ((0 as i32)) != 0;
    (*(soc_reg_obj)).sta_sap_scc_on_indoor_channel = ((1 as i32)) != 0;
    (*(soc_reg_obj)).set_fcc_channel = ((0 as i32)) != 0;
    (*(soc_reg_obj)).p2p_indoor_ch_support = ((0 as i32)) != 0;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(soc_reg_obj)).vdev_ids_11d)) as *mut u8)).wrapping_offset((i) as isize)) = (((255 as i32)) as u8);
        }
    }
    qdf_spinlock_create((((&raw mut (*(soc_reg_obj)).cbk_list_lock)) as *mut qdf_spinlock), ((b"wlan_regulatory_psoc_obj_created_notification\0".as_ptr()) as *const u8), (135 as i32));
    {
        phy_cnt = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = phy_cnt; let __nv = (__old).wrapping_add(1); phy_cnt = __nv; __old }; }
            if !(((((phy_cnt) as i32)) < ((3 as i32)))) { break '__kf_loop_2; }
            mas_chan_list = (((&raw mut ((*((((&raw mut (*(soc_reg_obj)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_cnt) as isize))).mas_chan_list)) as *mut regulatory_channel);
            (*((((&raw mut (*(soc_reg_obj)).chan_list_recvd)) as *mut bool)).wrapping_offset((phy_cnt) as isize)) = ((0 as i32)) != 0;
            {
                chan_enum = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
                    if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_3; }
                    { let __lp = ((&raw mut ((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).chan_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                    ((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).state = (0 as u32);
                    ((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).nol_chan = ((0 as i32)) != 0;
                }
            }
        }
    }
    status = wlan_objmgr_psoc_component_obj_attach(psoc, (((13 as i32)) as u32), ((soc_reg_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_spinlock_destroy((((&raw mut (*(soc_reg_obj)).cbk_list_lock)) as *mut qdf_spinlock));
        __qdf_mem_free(((soc_reg_obj) as *mut core::ffi::c_void));
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obj attach failed\0".as_ptr()) as *const u8), ((b"wlan_regulatory_psoc_obj_created_notification\0".as_ptr()) as *const u8));
        return status;
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"reg psoc obj created with status %d\0".as_ptr()) as *const u8), status);
    qdf_minidump_log(((soc_reg_obj) as *mut core::ffi::c_void), (93968u64), ((b"psoc_regulatory\0".as_ptr()) as *const u8));
    return status;
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_regulatory_psoc_obj_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL reg psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_regulatory_psoc_obj_destroyed_notification\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((5 as i32)) as u32);
    }
    (*(psoc_priv_obj)).psoc_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    qdf_spinlock_destroy((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock));
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((13 as i32)) as u32), ((psoc_priv_obj) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_priv_obj private obj detach failed\0".as_ptr()) as *const u8), ((b"wlan_regulatory_psoc_obj_destroyed_notification\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"reg psoc obj detached\0".as_ptr()) as *const u8));
    qdf_minidump_remove(((psoc_priv_obj) as *mut core::ffi::c_void), (93968u64), ((b"psoc_regulatory\0".as_ptr()) as *const u8));
    __qdf_mem_free(((psoc_priv_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 210
#[inline(always)]
unsafe extern "C" fn reg_reset_unii_5g_bitmap(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
}

// source line 225
unsafe extern "C" fn reg_init_def_client_type(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    (*(pdev_priv_obj)).reg_cur_6g_client_mobility_type = (0 as u32);
}

// source line 246
unsafe extern "C" fn reg_init_6g_vars(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
    reg_set_ap_pwr_type(pdev_priv_obj);
    (*(pdev_priv_obj)).reg_rnr_tpe_usable = ((0 as i32)) != 0;
    (*(pdev_priv_obj)).reg_unspecified_ap_usable = ((0 as i32)) != 0;
    reg_init_def_client_type(pdev_priv_obj);
}

// source line 290
#[inline(always)]
unsafe extern "C" fn reg_create_afc_cb_spinlock(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
}

// source line 295
#[inline(always)]
unsafe extern "C" fn reg_destroy_afc_cb_spinlock(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
}

// source line 300
unsafe extern "C" fn reg_init_afc_vars(mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj, mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj) {
}

// source line 306
#[inline(always)]
unsafe extern "C" fn reg_set_pdev_afc_dev_type(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj) {
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_regulatory_pdev_obj_created_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut reg_cap_ptr: *mut wlan_psoc_host_hal_reg_capabilities_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_hal_reg_capabilities_ext);
    let mut parent_psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev_id: u8 = 0 as u8;
    let mut phy_id: u8 = 0 as u8;
    let mut cnt: u32 = 0 as u32;
    let mut range_2g_low: u32 = 0 as u32;
    let mut range_2g_high: u32 = 0 as u32;
    let mut range_5g_low: u32 = 0 as u32;
    let mut range_5g_high: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut dir: u32 = 0 as u32;
    let mut dbg_id: u32 = 0 as u32;
    pdev_priv_obj = ((__qdf_mem_malloc((59016u64), ((b"wlan_regulatory_pdev_obj_created_notification\0".as_ptr()) as *const u8), (((329 as i32)) as u32))) as *mut wlan_regulatory_pdev_priv_obj);
    if (!(!(pdev_priv_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    parent_psoc = wlan_pdev_get_psoc(pdev);
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    tx_ops = reg_get_psoc_tx_ops(parent_psoc);
    if ((*(tx_ops)).get_phy_id_from_pdev_id).is_some() {
        (((*(tx_ops)).get_phy_id_from_pdev_id).unwrap_unchecked())(parent_psoc, pdev_id, (((&raw mut (phy_id))) as *mut u8));
    } else {
        phy_id = pdev_id;
    }
    psoc_priv_obj = reg_get_psoc_obj(parent_psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_regulatory_pdev_obj_created_notification\0".as_ptr()) as *const u8));
        __qdf_mem_free(((pdev_priv_obj) as *mut core::ffi::c_void));
        return (((5 as i32)) as u32);
    }
    (*(pdev_priv_obj)).pdev_ptr = pdev;
    (*(pdev_priv_obj)).dfs_enabled = (*(psoc_priv_obj)).dfs_enabled;
    (*(pdev_priv_obj)).set_fcc_channel = (*(psoc_priv_obj)).set_fcc_channel;
    (*(pdev_priv_obj)).band_capability = (*(psoc_priv_obj)).band_capability;
    (*(pdev_priv_obj)).indoor_chan_enabled = (*(psoc_priv_obj)).indoor_chan_enabled;
    reg_set_keep_6ghz_sta_cli_connection(pdev, ((0 as i32)) != 0);
    reg_set_pdev_afc_dev_type(pdev_priv_obj, psoc_priv_obj);
    (*(pdev_priv_obj)).en_chan_144 = ((1 as i32)) != 0;
    reg_reset_unii_5g_bitmap(pdev_priv_obj);
    qdf_spinlock_create((((&raw mut (*(pdev_priv_obj)).reg_rules_lock)) as *mut qdf_spinlock), ((b"wlan_regulatory_pdev_obj_created_notification\0".as_ptr()) as *const u8), (362 as i32));
    reg_create_afc_cb_spinlock(pdev_priv_obj);
    reg_cap_ptr = (((&raw mut (*(psoc_priv_obj)).reg_cap)) as *mut wlan_psoc_host_hal_reg_capabilities_ext);
    (*(pdev_priv_obj)).force_ssc_disable_indoor_channel = (*(psoc_priv_obj)).force_ssc_disable_indoor_channel;
    (*(pdev_priv_obj)).sta_sap_scc_on_indoor_channel = (*(psoc_priv_obj)).sta_sap_scc_on_indoor_channel;
    (*(pdev_priv_obj)).p2p_indoor_ch_support = (*(psoc_priv_obj)).p2p_indoor_ch_support;
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(!(reg_cap_ptr).is_null())) {
                __qdf_mem_free(((pdev_priv_obj) as *mut core::ffi::c_void));
                qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg cap ptr is NULL\0".as_ptr()) as *const u8), ((b"wlan_regulatory_pdev_obj_created_notification\0".as_ptr()) as *const u8));
                return (((5 as i32)) as u32);
            }
            if (((*(reg_cap_ptr)).phy_id) == (((phy_id) as u32))) {
                break '__kf_loop_1;
            }
            { let __old = reg_cap_ptr; let __nv = (__old).wrapping_offset(1); reg_cap_ptr = __nv; __old };
        }
    }
    if ((cnt) == ((((3 as i32)) as u32))) {
        __qdf_mem_free(((pdev_priv_obj) as *mut core::ffi::c_void));
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extended capabilities not found for pdev\0".as_ptr()) as *const u8), ((b"wlan_regulatory_pdev_obj_created_notification\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    range_2g_low = (*(reg_cap_ptr)).low_2ghz_chan;
    range_2g_high = (*(reg_cap_ptr)).high_2ghz_chan;
    range_5g_low = (*(reg_cap_ptr)).low_5ghz_chan;
    range_5g_high = (*(reg_cap_ptr)).high_5ghz_chan;
    (*(pdev_priv_obj)).range_2g_low = range_2g_low;
    (*(pdev_priv_obj)).range_2g_high = range_2g_high;
    (*(pdev_priv_obj)).range_5g_low = range_5g_low;
    (*(pdev_priv_obj)).range_5g_high = range_5g_high;
    (*(pdev_priv_obj)).wireless_modes = (*(reg_cap_ptr)).wireless_modes;
    reg_init_6g_vars(pdev_priv_obj);
    (*(pdev_priv_obj)).chan_list_recvd = (*((((&raw mut (*(psoc_priv_obj)).chan_list_recvd)) as *mut bool)).wrapping_offset((phy_id) as isize));
    status = wlan_objmgr_pdev_component_obj_attach(pdev, (((13 as i32)) as u32), ((pdev_priv_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obj attach failed\0".as_ptr()) as *const u8), ((b"wlan_regulatory_pdev_obj_created_notification\0".as_ptr()) as *const u8));
        __qdf_mem_free(((pdev_priv_obj) as *mut core::ffi::c_void));
        return status;
    }
    if (*(psoc_priv_obj)).offload_enabled {
        dbg_id = (((22 as i32)) as u32);
        dir = (0 as u32);
    } else {
        dbg_id = (((21 as i32)) as u32);
        dir = (((1 as i32)) as u32);
    }
    wlan_objmgr_pdev_get_ref(pdev, dbg_id);
    reg_propagate_mas_chan_list_to_pdev(parent_psoc, ((pdev) as *mut core::ffi::c_void), (((((&raw mut (dir))) as *mut u32)) as *mut core::ffi::c_void));
    wlan_objmgr_pdev_release_ref(pdev, dbg_id);
    reg_init_afc_vars(psoc_priv_obj, pdev_priv_obj);
    if (!((*(psoc_priv_obj)).is_11d_offloaded)) {
        reg_11d_host_scan_init(parent_psoc);
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"reg pdev obj created with status %d\0".as_ptr()) as *const u8), status);
    wlan_minidump_log(((pdev_priv_obj) as *mut core::ffi::c_void), (59016u64), ((parent_psoc) as *mut core::ffi::c_void), (((53 as i32)) as u32), ((b"pdev_regulatory\0".as_ptr()) as *const u8));
    return status;
}

// source line 485
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_regulatory_pdev_obj_destroyed_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_id: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    pdev_id = ((wlan_objmgr_pdev_get_pdev_id(pdev)) as u32);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_regulatory_pdev_obj_destroyed_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(wlan_pdev_get_psoc(pdev));
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_regulatory_pdev_obj_destroyed_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!((*(psoc_priv_obj)).is_11d_offloaded)) {
        reg_11d_host_scan_deinit(wlan_pdev_get_psoc(pdev));
    }
    psoc = wlan_pdev_get_psoc(pdev);
    wlan_minidump_remove(((pdev_priv_obj) as *mut core::ffi::c_void), (59016u64), ((psoc) as *mut core::ffi::c_void), (((53 as i32)) as u32), ((b"pdev_regulatory\0".as_ptr()) as *const u8));
    reg_free_afc_pwr_info(pdev_priv_obj);
    (*(pdev_priv_obj)).pdev_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    status = wlan_objmgr_pdev_component_obj_detach(pdev, (((13 as i32)) as u32), ((pdev_priv_obj) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj detach failed\0".as_ptr()) as *const u8), ((b"wlan_regulatory_pdev_obj_destroyed_notification\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"reg pdev obj deleted\0".as_ptr()) as *const u8));
    qdf_spin_lock_bh((((&raw mut (*(pdev_priv_obj)).reg_rules_lock)) as *mut qdf_spinlock), ((b"wlan_regulatory_pdev_obj_destroyed_notification\0".as_ptr()) as *const u8));
    reg_reset_reg_rules((((&raw mut (*(pdev_priv_obj)).reg_rules)) as *mut reg_rule_info));
    qdf_spin_unlock_bh((((&raw mut (*(pdev_priv_obj)).reg_rules_lock)) as *mut qdf_spinlock));
    reg_destroy_afc_cb_spinlock(pdev_priv_obj);
    qdf_spinlock_destroy((((&raw mut (*(pdev_priv_obj)).reg_rules_lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((pdev_priv_obj) as *mut core::ffi::c_void));
    return status;
}

