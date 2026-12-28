// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dfs_init_deinit_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/src/wlan_dfs_init_deinit_api.c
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
    pub static mut global_dfs_to_mlme: dfs_to_mlme = unsafe { core::mem::zeroed() };
}
pub use __globals::global_dfs_to_mlme;

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pdev_get_dfs_obj(mut pdev: *mut wlan_objmgr_pdev) -> *mut wlan_dfs {
    let mut dfs: *mut wlan_dfs = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((16 as i32)) as u32))) as *mut wlan_dfs);
    return dfs;
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn register_dfs_callbacks() {
    let mut tmp_dfs_to_mlme: *mut dfs_to_mlme = (((&raw mut (global_dfs_to_mlme))) as *mut dfs_to_mlme);
    (*(tmp_dfs_to_mlme)).pdev_component_obj_attach = Some(wlan_objmgr_pdev_component_obj_attach);
    (*(tmp_dfs_to_mlme)).pdev_component_obj_detach = Some(wlan_objmgr_pdev_component_obj_detach);
}

// source line 243
unsafe extern "C" fn dfs_psoc_obj_create_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut dfs_soc_obj: *mut dfs_soc_priv_obj = ((__qdf_mem_malloc((32u64), ((b"dfs_psoc_obj_create_notification\0".as_ptr()) as *const u8), (((249 as i32)) as u32))) as *mut dfs_soc_priv_obj);
    if (!(!(dfs_soc_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(dfs_soc_obj)).psoc = psoc;
    status = wlan_objmgr_psoc_component_obj_attach(psoc, (((16 as i32)) as u32), ((dfs_soc_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to attach psoc dfs component\0".as_ptr()) as *const u8), ((b"dfs_psoc_obj_create_notification\0".as_ptr()) as *const u8));
            }
        }
        __qdf_mem_free(((dfs_soc_obj) as *mut core::ffi::c_void));
        return status;
    }
    dfs_zero_cac_timer_init(dfs_soc_obj);
    dfs_rcac_timer_init(dfs_soc_obj);
    dfs_agile_sm_create(dfs_soc_obj);
    {
        {
            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS1 : %s: DFS obj attach to psoc successfully\0".as_ptr()) as *const u8), ((b"dfs_psoc_obj_create_notification\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 288
unsafe extern "C" fn dfs_psoc_obj_destroy_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut dfs_soc_obj: *mut dfs_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((16 as i32)) as u32))) as *mut dfs_soc_priv_obj);
    if (!(!(dfs_soc_obj).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to get dfs obj in psoc\0".as_ptr()) as *const u8), ((b"dfs_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    dfs_agile_sm_destroy(dfs_soc_obj);
    dfs_rcac_timer_deinit(dfs_soc_obj);
    dfs_zero_cac_timer_detach(dfs_soc_obj);
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((16 as i32)) as u32), ((dfs_soc_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        {
            qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to detach psoc dfs component\0".as_ptr()) as *const u8), ((b"dfs_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
        }
    }
    __qdf_mem_free(((dfs_soc_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_err_psoc_create: {
        '__lbl_err_psoc_delete: {
            '__lbl_err_pdev_create: {
                '__lbl_err_pdev_delete: {
                    '__lbl_err_category_verbose: {
                        status = wlan_objmgr_register_psoc_create_handler((((16 as i32)) as u32), Some(dfs_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            {
                                {
                                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to register psoc create handler for dfs\0".as_ptr()) as *const u8), ((b"dfs_init\0".as_ptr()) as *const u8));
                                }
                            }
                            break '__lbl_err_psoc_create;
                        }
                        status = wlan_objmgr_register_psoc_destroy_handler((((16 as i32)) as u32), Some(dfs_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            {
                                {
                                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to register psoc delete handler for dfs\0".as_ptr()) as *const u8), ((b"dfs_init\0".as_ptr()) as *const u8));
                                }
                            }
                            break '__lbl_err_psoc_delete;
                        }
                        register_dfs_callbacks();
                        status = wlan_objmgr_register_pdev_create_handler((((16 as i32)) as u32), Some(wlan_dfs_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            {
                                {
                                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to register pdev create handler for dfs\0".as_ptr()) as *const u8), ((b"dfs_init\0".as_ptr()) as *const u8));
                                }
                            }
                            break '__lbl_err_pdev_create;
                        }
                        status = wlan_objmgr_register_pdev_destroy_handler((((16 as i32)) as u32), Some(wlan_dfs_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if (((0 as u32)) != (status)) {
                            {
                                {
                                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to register pdev delete handler for dfs\0".as_ptr()) as *const u8), ((b"dfs_init\0".as_ptr()) as *const u8));
                                }
                            }
                            break '__lbl_err_pdev_delete;
                        }
                        status = qdf_print_set_category_verbose(((qdf_get_pidx()) as u32), (((39 as i32)) as u32), (((8 as i32)) as u32), ((1 as i32)) != 0);
                        if (((0 as u32)) != (status)) {
                            {
                                {
                                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to set verbose for category\0".as_ptr()) as *const u8), ((b"dfs_init\0".as_ptr()) as *const u8));
                                }
                            }
                            break '__lbl_err_category_verbose;
                        }
                        return (0 as u32);
                    } // label: err_category_verbose
                    wlan_objmgr_unregister_pdev_destroy_handler((((16 as i32)) as u32), Some(wlan_dfs_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } // label: err_pdev_delete
                wlan_objmgr_unregister_pdev_create_handler((((16 as i32)) as u32), Some(wlan_dfs_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: err_pdev_create
            wlan_objmgr_unregister_psoc_destroy_handler((((16 as i32)) as u32), Some(dfs_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: err_psoc_delete
        wlan_objmgr_unregister_psoc_create_handler((((16 as i32)) as u32), Some(dfs_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: err_psoc_create
    return status;
    0 as u32
}

// source line 400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_deinit() -> u32 {
    let mut status: u32 = wlan_objmgr_unregister_psoc_create_handler((((16 as i32)) as u32), Some(dfs_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        {
            qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to deregister dfs psoc obj create\0".as_ptr()) as *const u8), ((b"dfs_deinit\0".as_ptr()) as *const u8));
        }
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((16 as i32)) as u32), Some(dfs_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        {
            qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to deregister dfs psoc obj destroy\0".as_ptr()) as *const u8), ((b"dfs_deinit\0".as_ptr()) as *const u8));
        }
    }
    status = wlan_objmgr_unregister_pdev_create_handler((((16 as i32)) as u32), Some(wlan_dfs_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        {
            qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to deregister dfs pdev obj create\0".as_ptr()) as *const u8), ((b"dfs_deinit\0".as_ptr()) as *const u8));
        }
    }
    status = wlan_objmgr_unregister_pdev_destroy_handler((((16 as i32)) as u32), Some(wlan_dfs_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        {
            qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to deregister dfs pdev obj destroy\0".as_ptr()) as *const u8), ((b"dfs_deinit\0".as_ptr()) as *const u8));
        }
    }
    return (0 as u32);
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dfs_pdev_obj_create_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    let mut dfs_soc_obj: *mut dfs_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_soc_priv_obj);
    let mut pdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut is_5ghz: bool = ((0 as i32)) != 0;
    let mut is_6ghz_only_pdev: bool = false;
    let mut low_5g: u32 = 0 as u32;
    let mut high_5g: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null pdev\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null psoc\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    wlan_reg_get_freq_range(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (low_5g))) as *mut u32), (((&raw mut (high_5g))) as *mut u32));
    is_6ghz_only_pdev = wlan_reg_is_range_only6g(low_5g, high_5g);
    if is_6ghz_only_pdev {
        pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Do not allocate DFS object for 6G, pdev_id = %d\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8), ((pdev_id) as i32));
            }
        }
        return (0 as u32);
    }
    dfs_tx_ops = wlan_psoc_get_dfs_txops(psoc);
    if (!(((!(dfs_tx_ops).is_null()) && (((*(dfs_tx_ops)).dfs_is_pdev_5ghz).is_some())))) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_tx_ops is null\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    status = (((*(dfs_tx_ops)).dfs_is_pdev_5ghz).unwrap_unchecked())(pdev, (((&raw mut (is_5ghz))) as *mut bool));
    if (((0 as u32)) != (status)) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Failed to get is_5ghz value\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    if (!(is_5ghz)) {
        pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: Do not allocate DFS object for 2G, pdev_id = %d\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8), ((pdev_id) as i32));
            }
        }
        return (0 as u32);
    }
    if ((dfs_create_object((((&raw mut (dfs))) as *mut *mut wlan_dfs))) == ((1 as i32))) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: failed to create object\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    status = (((global_dfs_to_mlme).pdev_component_obj_attach).unwrap_unchecked())(pdev, (((16 as i32)) as u32), ((dfs) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: obj attach failed\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8));
            }
        }
        dfs_destroy_object(dfs);
        return (((16 as i32)) as u32);
    }
    (*(dfs)).dfs_pdev_obj = pdev;
    if (!(((*(dfs_tx_ops)).dfs_is_tgt_offload).is_some())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_is_tgt_offload is null\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8));
            }
        }
        dfs_destroy_object(dfs);
        return (((16 as i32)) as u32);
    }
    (*(dfs)).dfs_is_offload_enabled = (((*(dfs_tx_ops)).dfs_is_tgt_offload).unwrap_unchecked())(psoc);
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: dfs_offload %d\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8), (((*(dfs)).dfs_is_offload_enabled) as i32));
        }
    }
    if (!(((*(dfs_tx_ops)).dfs_is_tgt_bangradar_320_supp).is_some())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_is_tgt_bangradar_320_supp is null\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8));
            }
        }
        dfs_destroy_object(dfs);
        return (((16 as i32)) as u32);
    }
    (*(dfs)).dfs_is_bangradar_320_supported = (((*(dfs_tx_ops)).dfs_is_tgt_bangradar_320_supp).unwrap_unchecked())(psoc);
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_bangradar_320_support %d\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8), (((*(dfs)).dfs_is_bangradar_320_supported) as i32));
        }
    }
    if (!(((*(dfs_tx_ops)).dfs_is_tgt_radar_found_chan_freq_eq_center_freq).is_some())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_is_radar_found_chan_freq_eq_center_freq is null\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8));
            }
        }
        dfs_destroy_object(dfs);
        return (((16 as i32)) as u32);
    }
    (*(dfs)).dfs_is_radar_found_chan_freq_eq_center_freq = (((*(dfs_tx_ops)).dfs_is_tgt_radar_found_chan_freq_eq_center_freq).unwrap_unchecked())(psoc);
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: dfs_is_radar_found_chan_freq_eq_center_freq %d\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8), (((*(dfs)).dfs_is_radar_found_chan_freq_eq_center_freq) as i32));
        }
    }
    dfs_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((16 as i32)) as u32))) as *mut dfs_soc_priv_obj);
    (*(dfs)).dfs_soc_obj = dfs_soc_obj;
    dfs_agile_soc_obj_init(dfs, psoc);
    dfs_create_punc_sm(dfs);
    if ((*(dfs_tx_ops)).dfs_get_persistent_nol_status).is_some() {
        (*(dfs)).is_retain_nol_cfg_enabled = (((*(dfs_tx_ops)).dfs_get_persistent_nol_status).unwrap_unchecked())(pdev);
    } else {
        (*(dfs)).is_retain_nol_cfg_enabled = ((0 as i32)) != 0;
    }
    if ((dfs_attach(dfs)) == ((1 as i32))) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_attch failed\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_create_notification\0".as_ptr()) as *const u8));
            }
        }
        dfs_destroy_object(dfs);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dfs_pdev_obj_destroy_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    if (!(!(pdev).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: PDEV is NULL\0".as_ptr()) as *const u8), ((b"wlan_dfs_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if !(dfs).is_null() {
        dfs_destroy_punc_sm(dfs);
        dfs_detach(dfs);
        (((global_dfs_to_mlme).pdev_component_obj_detach).unwrap_unchecked())(pdev, (((16 as i32)) as u32), ((dfs) as *mut core::ffi::c_void));
        (*(dfs)).dfs_pdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
        dfs_destroy_object(dfs);
    }
    return (0 as u32);
}

// source line 594
unsafe extern "C" fn dfs_scan_serialization_comp_info_cb(mut vdev: *mut wlan_objmgr_vdev, mut comp_info: *mut wlan_serialization_rules_info, mut cmd: *mut wlan_serialization_command) {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(comp_info).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: comp_info is NULL\0".as_ptr()) as *const u8), ((b"dfs_scan_serialization_comp_info_cb\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    if (!(!(vdev).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: vdev is NULL\0".as_ptr()) as *const u8), ((b"dfs_scan_serialization_comp_info_cb\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: pdev is NULL\0".as_ptr()) as *const u8), ((b"dfs_scan_serialization_comp_info_cb\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    ((*(comp_info)).scan_info).is_cac_in_progress = ((0 as i32)) != 0;
    if (!(tgt_dfs_is_5ghz_supported_in_pdev(pdev))) {
        return;
    }
    dfs = wlan_pdev_get_dfs_obj(pdev);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"dfs_scan_serialization_comp_info_cb\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    if (dfs_is_ap_cac_timer_running(dfs)) != 0 {
        ((*(comp_info)).scan_info).is_cac_in_progress = ((1 as i32)) != 0;
    }
}

// source line 633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_dfs_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = tgt_dfs_reg_ev_handler(psoc);
    if ((status) != ((0 as u32))) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: tgt_dfs_reg_ev_handler failed\0".as_ptr()) as *const u8), ((b"wifi_dfs_psoc_enable\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    status = wlan_serialization_register_comp_info_cb(psoc, (((16 as i32)) as u32), (0 as u32), Some(dfs_scan_serialization_comp_info_cb));
    if ((status) != ((0 as u32))) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Serialize scan cmd register failed\0".as_ptr()) as *const u8), ((b"wifi_dfs_psoc_enable\0".as_ptr()) as *const u8));
            }
        }
        return status;
    }
    return (0 as u32);
}

// source line 655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_dfs_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = wlan_serialization_deregister_comp_info_cb(psoc, (((16 as i32)) as u32), (0 as u32));
    if ((status) != ((0 as u32))) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Serialize scan cmd deregister failed\0".as_ptr()) as *const u8), ((b"wifi_dfs_psoc_disable\0".as_ptr()) as *const u8));
            }
        }
        return status;
    }
    return (0 as u32);
}

