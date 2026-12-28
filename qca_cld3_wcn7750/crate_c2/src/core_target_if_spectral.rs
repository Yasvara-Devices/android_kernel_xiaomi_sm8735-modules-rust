// ===========================================================================
// LAYER 1: Module Core Logic — target_if_spectral
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spectral/target_if_spectral.c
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
    pub static mut spectral_ops: target_if_spectral_ops = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut spectral_debug_level: i32 = (256 as i32);
    #[unsafe(no_mangle)]
    pub static mut ops_tgt: spectral_tgt_ops = unsafe { core::mem::zeroed() };
    pub static supported_sscan_bw_list: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((5 as i32)) as u32);
__init[1] = (((6 as i32)) as u32);
__init[2] = (0 as u32);
__init[3] = (((1 as i32)) as u32);
__init[4] = (((2 as i32)) as u32);
__init[5] = (((3 as i32)) as u32);
__init[6] = (((4 as i32)) as u32);
__init[7] = (((7 as i32)) as u32);
__init } };
    pub static half_bw_map: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[7] = (((3 as i32)) as u32);
__init[4] = (((2 as i32)) as u32);
__init[3] = (((2 as i32)) as u32);
__init[2] = (((1 as i32)) as u32);
__init[1] = (0 as u32);
__init[0] = (((6 as i32)) as u32);
__init[6] = (((5 as i32)) as u32);
__init[5] = (((8 as i32)) as u32);
__init } };
}
pub use __globals::spectral_ops;
pub use __globals::spectral_debug_level;
pub use __globals::ops_tgt;
use __globals::supported_sscan_bw_list;
use __globals::half_bw_map;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_get_target_if_spectral_handle_from_pdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad get_target_if_spectral_handle_from_pdev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_target_if_sptrl_register_tx_ops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad target_if_sptrl_register_tx_ops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_target_if_spectral_send_intf_found_msg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad target_if_spectral_send_intf_found_msg ; .previous");

// source line 93
unsafe extern "C" fn target_if_spectral_wmi_service_enabled(mut psoc: *mut wlan_objmgr_psoc, mut wmi_handle: *mut wmi_unified, mut service_id: u32) -> bool {
    return wmi_service_enabled(wmi_handle, service_id);
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_target_if_spectral_handle_from_pdev(mut pdev: *mut wlan_objmgr_pdev) -> *mut target_if_spectral {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"get_target_if_spectral_handle_from_pdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"get_target_if_spectral_handle_from_pdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    }
    rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is null\0".as_ptr()) as *const u8), ((b"get_target_if_spectral_handle_from_pdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    }
    spectral = ((((((*(rx_ops)).sptrl_rx_ops).sptrlro_get_pdev_target_handle).unwrap_unchecked())(pdev)) as *mut target_if_spectral);
    return spectral;
}

// source line 147
unsafe extern "C" fn target_if_spectral_check_buffer_size(mut pdev: *mut wlan_objmgr_pdev, mut fft_size: u16, mut rpt_mode: u16) -> u32 {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut num_bins: u32 = 0 as u32;
    let mut report_size: u32 = 0 as u32;
    let mut buffer_size: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral variable in null.\0".as_ptr()) as *const u8), ((b"target_if_spectral_check_buffer_size\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = ((((*(spectral)).spectral_buf_cb).get_buff_size).unwrap_unchecked())(pdev, (((&raw mut (buffer_size))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get spectral buffer size\0".as_ptr()) as *const u8), ((b"target_if_spectral_check_buffer_size\0".as_ptr()) as *const u8));
        return status;
    }
    num_bins = ((target_if_spectral_get_num_fft_bins(((fft_size) as u32), ((rpt_mode) as u32))) as u32);
    if ((num_bins) < ((0 as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Number of bins less than zero.\0".as_ptr()) as *const u8), ((b"target_if_spectral_check_buffer_size\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    report_size = (((((1773u64)).wrapping_add(((num_bins) as u64)))) as u32);
    if ((report_size) > (buffer_size)) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Requested report size %u is greater than buffer size %u.\0".as_ptr()) as *const u8), ((b"target_if_spectral_check_buffer_size\0".as_ptr()) as *const u8), report_size, buffer_size);
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 200
unsafe extern "C" fn target_if_spectral_get_normal_mode_cap(mut pdev: *mut wlan_objmgr_pdev, mut normal_mode_disable: *mut bool) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc_spectral: *mut target_if_psoc_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_psoc_spectral);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_normal_mode_cap\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_normal_mode_cap\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_spectral = get_target_if_spectral_handle_from_psoc(psoc);
    if (!(!(psoc_spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_normal_mode_cap\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi handle is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_normal_mode_cap\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(normal_mode_disable)) = target_if_spectral_wmi_service_enabled(psoc, wmi_handle, (((224 as i32)) as u32));
    return (0 as u32);
}

// source line 248
unsafe extern "C" fn target_if_spectral_get_agile_mode_cap(mut pdev: *mut wlan_objmgr_pdev, mut agile_cap: *mut target_if_spectral_agile_mode_cap) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut mac_phy_cap_arr: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut pdev_id: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut table_id: u32 = 0 as u32;
    let mut ext_svc_param: *mut wlan_psoc_host_service_ext_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_service_ext_param);
    let mut table: *mut wlan_psoc_host_chainmask_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_chainmask_table);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_agile_mode_cap\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_agile_mode_cap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi handle is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_agile_mode_cap\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(target_if_spectral_wmi_service_enabled(psoc, wmi_handle, (((92 as i32)) as u32)))) {
        (*(agile_cap)).agile_spectral_cap = ((0 as i32)) != 0;
        (*(agile_cap)).agile_spectral_cap_160 = ((0 as i32)) != 0;
        (*(agile_cap)).agile_spectral_cap_80p80 = ((0 as i32)) != 0;
        (*(agile_cap)).agile_spectral_cap_320 = ((0 as i32)) != 0;
        return (0 as u32);
    }
    tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_psoc_info).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_agile_mode_cap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mac_phy_cap_arr = target_psoc_get_mac_phy_cap(tgt_psoc_info);
    if (!(!(mac_phy_cap_arr).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac phy cap array is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_agile_mode_cap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    mac_phy_cap = ((((mac_phy_cap_arr).wrapping_offset((pdev_id) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
    table_id = (*(mac_phy_cap)).chainmask_table_id;
    ext_svc_param = target_psoc_get_service_ext_param(tgt_psoc_info);
    if (!(!(ext_svc_param).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extended service ready params null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_agile_mode_cap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    table = (((((((&raw mut (*(ext_svc_param)).chainmask_table)) as *mut wlan_psoc_host_chainmask_table)).wrapping_offset((table_id) as isize))) as *mut wlan_psoc_host_chainmask_table);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(table)).num_valid_chainmasks))) { break '__kf_loop_1; }
            { let __lp = ((&raw mut (*(agile_cap)).agile_spectral_cap)) as *mut bool; let __old = *__lp; let __nv = (__old | ((((wlan_psoc_host_chainmask_capabilities::__bf_get_supports_aSpectral((((((*(table)).cap_list).wrapping_offset((i) as isize))) as *const wlan_psoc_host_chainmask_capabilities))) as i32)) != 0)); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(agile_cap)).agile_spectral_cap_160)) as *mut bool; let __old = *__lp; let __nv = (__old | ((((wlan_psoc_host_chainmask_capabilities::__bf_get_supports_aSpectral_160((((((*(table)).cap_list).wrapping_offset((i) as isize))) as *const wlan_psoc_host_chainmask_capabilities))) as i32)) != 0)); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(agile_cap)).agile_spectral_cap_320)) as *mut bool; let __old = *__lp; let __nv = (__old | (((0 as i32)) != 0)); *__lp = __nv; __nv };
        }
    }
    (*(agile_cap)).agile_spectral_cap_80p80 = (*(agile_cap)).agile_spectral_cap_160;
    return (0 as u32);
}

// source line 336
unsafe extern "C" fn target_if_spectral_init_pdev_feature_cap_per_mode(mut pdev: *mut wlan_objmgr_pdev, mut smode: u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut normal_mode_disable: bool = false;
    let mut agile_cap: target_if_spectral_agile_mode_cap = { let mut __init: target_if_spectral_agile_mode_cap = core::mem::zeroed();
__init.agile_spectral_cap = ((0 as i32)) != 0;
__init };
    let mut status: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_init_pdev_feature_cap_per_mode\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_init_pdev_feature_cap_per_mode\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match ((smode) as i128) {
        0 => '__kf_sw_1: {
            if target_if_spectral_is_feature_disabled_psoc(psoc) {
                wlan_pdev_nif_feat_ext_cap_set(pdev, (((16 as i32)) as u32));
                return (0 as u32);
            }
            status = target_if_spectral_get_normal_mode_cap(pdev, (((&raw mut (normal_mode_disable))) as *mut bool));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get normal spectral scan caps\0".as_ptr()) as *const u8), ((b"target_if_spectral_init_pdev_feature_cap_per_mode\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            if normal_mode_disable {
                wlan_pdev_nif_feat_ext_cap_set(pdev, (((16 as i32)) as u32));
            } else {
                wlan_pdev_nif_feat_ext_cap_clear(pdev, (((16 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if target_if_spectral_is_feature_disabled_psoc(psoc) {
                wlan_pdev_nif_feat_ext_cap_set(pdev, (((32 as i32)) as u32));
                wlan_pdev_nif_feat_ext_cap_set(pdev, (((64 as i32)) as u32));
                wlan_pdev_nif_feat_ext_cap_set(pdev, (((128 as i32)) as u32));
                wlan_pdev_nif_feat_ext_cap_set(pdev, (((256 as i32)) as u32));
                return (0 as u32);
            }
            status = target_if_spectral_get_agile_mode_cap(pdev, (((&raw mut (agile_cap))) as *mut target_if_spectral_agile_mode_cap));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get agile Spectral capability\0".as_ptr()) as *const u8), ((b"target_if_spectral_init_pdev_feature_cap_per_mode\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            if (!((agile_cap).agile_spectral_cap)) {
                wlan_pdev_nif_feat_ext_cap_set(pdev, (((32 as i32)) as u32));
            } else {
                wlan_pdev_nif_feat_ext_cap_clear(pdev, (((32 as i32)) as u32));
            }
            if (!((agile_cap).agile_spectral_cap_160)) {
                wlan_pdev_nif_feat_ext_cap_set(pdev, (((64 as i32)) as u32));
            } else {
                wlan_pdev_nif_feat_ext_cap_clear(pdev, (((64 as i32)) as u32));
            }
            if (!((agile_cap).agile_spectral_cap_80p80)) {
                wlan_pdev_nif_feat_ext_cap_set(pdev, (((128 as i32)) as u32));
            } else {
                wlan_pdev_nif_feat_ext_cap_clear(pdev, (((128 as i32)) as u32));
            }
            if (!((agile_cap).agile_spectral_cap_320)) {
                wlan_pdev_nif_feat_ext_cap_set(pdev, (((256 as i32)) as u32));
            } else {
                wlan_pdev_nif_feat_ext_cap_clear(pdev, (((256 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral scan mode %d\0".as_ptr()) as *const u8), ((b"target_if_spectral_init_pdev_feature_cap_per_mode\0".as_ptr()) as *const u8), smode);
            return (((4 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 448
unsafe extern "C" fn target_if_spectral_init_pdev_feature_caps(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut smode: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL!\0".as_ptr()) as *const u8), ((b"target_if_spectral_init_pdev_feature_caps\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    smode = (0 as u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = smode; let __nv = (__old).wrapping_add(1); smode = __nv; __old }; }
            if !(((smode) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut status: u32 = target_if_spectral_init_pdev_feature_cap_per_mode(pdev, smode);
            if (((0 as u32)) != (status)) {
                return (((4 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 470
unsafe extern "C" fn target_if_spectral_get_firstvdev_pdev(mut pdev: *mut wlan_objmgr_pdev, mut obj: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    let mut first_vdev: *mut *mut wlan_objmgr_vdev = ((arg) as *mut *mut wlan_objmgr_vdev);
    if (!(!((*(first_vdev))).is_null())) {
        (*(first_vdev)) = vdev;
    }
}

// source line 481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_get_vdev(mut spectral: *mut target_if_spectral, mut smode: u32) -> *mut wlan_objmgr_vdev {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut first_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral variable in null.\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    pdev = (*(spectral)).pdev_obj;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev variable in null.\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_vdev\0".as_ptr()) as *const u8), smode);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if (((((*((((&raw mut (*(spectral)).vdev_id)) as *mut u8)).wrapping_offset((smode) as isize))) as i32)) != ((255 as i32))) {
        first_vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, (*((((&raw mut (*(spectral)).vdev_id)) as *mut u8)).wrapping_offset((smode) as isize)), (((27 as i32)) as u32));
        return first_vdev;
    }
    if ((wlan_objmgr_pdev_try_get_ref(pdev, (((27 as i32)) as u32))) != ((0 as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get pdev reference.\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(target_if_spectral_get_firstvdev_pdev), (((((&raw mut (first_vdev))) as *mut *mut wlan_objmgr_vdev)) as *mut core::ffi::c_void), (0 as u8), (((27 as i32)) as u32));
    wlan_objmgr_pdev_release_ref(pdev, (((27 as i32)) as u32));
    if (!(!(first_vdev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if ((wlan_objmgr_vdev_try_get_ref(first_vdev, (((27 as i32)) as u32))) != ((0 as u32))) {
        first_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    return first_vdev;
}

// source line 541
unsafe extern "C" fn target_if_send_vdev_spectral_configure_cmd(mut spectral: *mut target_if_spectral, mut smode: u32, mut param: *mut spectral_config) -> i32 {
    let mut sparam: vdev_spectral_configure_params = core::mem::zeroed::<vdev_spectral_configure_params>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc_spectral: *mut target_if_psoc_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_psoc_spectral);
    if (((((!(!(spectral).is_null()))) || ((!(!(param).is_null()))))) || ((!(!((*(spectral)).pdev_obj).is_null())))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null params: spectral %pK, spectral_config %pK, pdev: %pK.\0".as_ptr()) as *const u8), ((b"target_if_send_vdev_spectral_configure_cmd\0".as_ptr()) as *const u8), spectral, param, pdev);
        return qdf_status_to_os_return((((29 as i32)) as u32));
    }
    pdev = (*(spectral)).pdev_obj;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_send_vdev_spectral_configure_cmd\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return((((4 as i32)) as u32));
    }
    psoc_spectral = get_target_if_spectral_handle_from_psoc(psoc);
    if (!(!(psoc_spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_send_vdev_spectral_configure_cmd\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return((((16 as i32)) as u32));
    }
    vdev = target_if_spectral_get_vdev(spectral, smode);
    if (!(!(vdev).is_null())) {
        return (17 as i32);
    }
    qdf_mem_zero((((((&raw mut (sparam))) as *mut vdev_spectral_configure_params)) as *mut core::ffi::c_void), (((50u64)) as u32));
    (sparam).vdev_id = wlan_vdev_get_id(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
    (sparam).count = (*(param)).ss_count;
    (sparam).period = (*(param)).ss_period;
    (sparam).fft_recap = (*(param)).ss_recapture;
    (sparam).spectral_pri = (*(param)).ss_spectral_pri;
    (sparam).fft_size = (*(param)).ss_fft_size;
    (sparam).gc_enable = (*(param)).ss_gc_ena;
    (sparam).restart_enable = (*(param)).ss_restart_ena;
    (sparam).noise_floor_ref = (*(param)).ss_noise_floor_ref;
    (sparam).init_delay = (*(param)).ss_init_delay;
    (sparam).nb_tone_thr = (*(param)).ss_nb_tone_thr;
    (sparam).str_bin_thr = (*(param)).ss_str_bin_thr;
    (sparam).wb_rpt_mode = (*(param)).ss_wb_rpt_mode;
    (sparam).rssi_rpt_mode = (*(param)).ss_rssi_rpt_mode;
    (sparam).rssi_thr = (*(param)).ss_rssi_thr;
    (sparam).pwr_format = (*(param)).ss_pwr_format;
    (sparam).rpt_mode = (*(param)).ss_rpt_mode;
    (sparam).bin_scale = (*(param)).ss_bin_scale;
    (sparam).dbm_adj = (*(param)).ss_dbm_adj;
    (sparam).chn_mask = (*(param)).ss_chn_mask;
    (sparam).mode = ((smode) as u16);
    (sparam).center_freq1 = ((((*(param)).ss_frequency).cfreq1) as u16);
    (sparam).center_freq2 = ((((*(param)).ss_frequency).cfreq2) as u16);
    (sparam).chan_width = (*(param)).ss_bandwidth;
    return ((((((*(psoc_spectral)).wmi_ops).wmi_spectral_configure_cmd_send).unwrap_unchecked())(GET_WMI_HDL_FROM_PDEV(pdev), (((&raw mut (sparam))) as *mut vdev_spectral_configure_params))) as i32);
}

// source line 622
unsafe extern "C" fn target_if_send_vdev_spectral_enable_cmd(mut spectral: *mut target_if_spectral, mut smode: u32, mut is_spectral_active_valid: u8, mut is_spectral_active: u8, mut is_spectral_enabled_valid: u8, mut is_spectral_enabled: u8) -> i32 {
    let mut param: vdev_spectral_enable_params = core::mem::zeroed::<vdev_spectral_enable_params>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc_spectral: *mut target_if_psoc_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_psoc_spectral);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral is null\0".as_ptr()) as *const u8), ((b"target_if_send_vdev_spectral_enable_cmd\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return((((29 as i32)) as u32));
    }
    pdev = (*(spectral)).pdev_obj;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_send_vdev_spectral_enable_cmd\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return((((29 as i32)) as u32));
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_send_vdev_spectral_enable_cmd\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return((((4 as i32)) as u32));
    }
    psoc_spectral = get_target_if_spectral_handle_from_psoc(psoc);
    if (!(!(psoc_spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_send_vdev_spectral_enable_cmd\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return((((16 as i32)) as u32));
    }
    vdev = target_if_spectral_get_vdev(spectral, smode);
    if (!(!(vdev).is_null())) {
        return (17 as i32);
    }
    qdf_mem_zero((((((&raw mut (param))) as *mut vdev_spectral_enable_params)) as *mut core::ffi::c_void), (((6u64)) as u32));
    (param).vdev_id = wlan_vdev_get_id(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
    (param).active_valid = is_spectral_active_valid;
    (param).enabled_valid = is_spectral_enabled_valid;
    (param).active = is_spectral_active;
    (param).enabled = is_spectral_enabled;
    (param).mode = ((smode) as u8);
    return ((((((*(psoc_spectral)).wmi_ops).wmi_spectral_enable_cmd_send).unwrap_unchecked())(GET_WMI_HDL_FROM_PDEV(pdev), (((&raw mut (param))) as *mut vdev_spectral_enable_params))) as i32);
}

// source line 685
#[inline(always)]
unsafe extern "C" fn is_spectral_arch_beryllium(mut target_tpe: u32) -> bool {
    if ((((((target_tpe) == ((((32 as i32)) as u32)))) || (((target_tpe) == ((((35 as i32)) as u32)))))) || (((target_tpe) == ((((39 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_supported_sscan_bw_pos(mut sscan_bw: u32) -> i32 {
    let mut max_pos: i32 = 0 as i32;
    let mut pos: i32 = 0 as i32;
    max_pos = (((8 as u64)) as i32);
    {
        pos = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pos; let __nv = (__old).wrapping_add(1); pos = __nv; __old }; }
            if !(((pos) < (max_pos))) { break '__kf_loop_1; }
            if (((*((((&raw const (supported_sscan_bw_list))) as *const u32)).wrapping_offset((pos) as isize))) == (sscan_bw)) {
                return pos;
            }
        }
    }
    return ((1 as i32)).wrapping_neg();
}

// source line 740
unsafe extern "C" fn target_if_is_sscan_bw_supported(mut spectral: *mut target_if_spectral, mut smode: u32, mut sscan_bw: u32, mut op_bw: u32, mut is_bw_supported: *mut bool, mut is_80_80_agile: bool) -> u32 {
    let mut supported_bws: *mut spectral_supported_bws = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_supported_bws);
    (*(is_bw_supported)) = ((0 as i32)) != 0;
    if ((op_bw) >= ((((8 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel width %d\0".as_ptr()) as *const u8), ((b"target_if_is_sscan_bw_supported\0".as_ptr()) as *const u8), op_bw);
        return (((4 as i32)) as u32);
    }
    if (((((((is_80_80_agile) as i32)) != 0) && (((sscan_bw) != ((((4 as i32)) as u32)))))) || ((((!(is_80_80_agile))) && (((sscan_bw) == ((((4 as i32)) as u32))))))) {
        (*(is_bw_supported)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    supported_bws = (((((((((((&raw mut (*(spectral)).supported_bws)) as *mut [spectral_supported_bws; 9])).wrapping_offset((smode) as isize))) as *mut spectral_supported_bws)).wrapping_offset((op_bw) as isize))) as *mut spectral_supported_bws);
    (*(is_bw_supported)) = ((((*(supported_bws)).bandwidths) & ((((((1 as i32)) << ((get_supported_sscan_bw_pos(sscan_bw)) as u32))) as u32)))) != 0;
    return (0 as u32);
}

// source line 780
unsafe extern "C" fn get_max_sscan_bw(mut spectral: *mut target_if_spectral, mut smode: u32, mut op_bw: u32) -> u32 {
    let mut op_bw_pos: i32 = 0 as i32;
    let mut pos: i32 = 0 as i32;
    let mut supported_bws: *mut spectral_supported_bws = (((((((((((&raw mut (*(spectral)).supported_bws)) as *mut [spectral_supported_bws; 9])).wrapping_offset((smode) as isize))) as *mut spectral_supported_bws)).wrapping_offset((op_bw) as isize))) as *mut spectral_supported_bws);
    op_bw_pos = get_supported_sscan_bw_pos(op_bw);
    {
        pos = op_bw_pos;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pos; let __nv = (__old).wrapping_sub(1); pos = __nv; __old }; }
            if !(((pos) >= ((0 as i32)))) { break '__kf_loop_1; }
            if ((((*(supported_bws)).bandwidths) & ((((((1 as i32)) << ((pos) as u32))) as u32)))) != 0 {
                return (*((((&raw const (supported_sscan_bw_list))) as *const u32)).wrapping_offset((pos) as isize));
            }
        }
    }
    return (((8 as i32)) as u32);
}

// source line 811
unsafe extern "C" fn target_if_spectral_find_agile_width(mut spectral: *mut target_if_spectral, mut op_bw: u32, mut is_80_80_agile: bool) -> u32 {
    let mut agile_width: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_find_agile_width\0".as_ptr()) as *const u8));
        return (((8 as i32)) as u32);
    }
    pdev = (*(spectral)).pdev_obj;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_find_agile_width\0".as_ptr()) as *const u8));
        return (((8 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_find_agile_width\0".as_ptr()) as *const u8));
        return (((8 as i32)) as u32);
    }
    agile_width = get_max_sscan_bw(spectral, (((1 as i32)) as u32), op_bw);
    if (wlan_psoc_nif_fw_ext_cap_get(psoc, (((1048576 as i32)) as u32))) != 0 {
        match ((op_bw) as i128) {
            4 => '__kf_sw_1: {
                if (!(is_80_80_agile)) {
                    agile_width = (((3 as i32)) as u32);
                } else {
                    agile_width = (((4 as i32)) as u32);
                }
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if is_80_80_agile {
                    agile_width = (((4 as i32)) as u32);
                } else {
                    agile_width = (((3 as i32)) as u32);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    }
    return agile_width;
}

// source line 876
unsafe extern "C" fn get_default_sscan_bw(mut spectral: *mut target_if_spectral, mut smode: u32, mut is_80_80_agile: bool) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_ch_width: u32 = 0 as u32;
    let mut sscan_width: u32 = 0 as u32;
    vdev = target_if_spectral_get_vdev(spectral, smode);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"get_default_sscan_bw\0".as_ptr()) as *const u8));
        return (((8 as i32)) as u32);
    }
    vdev_ch_width = target_if_vdev_get_ch_width(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
    if ((vdev_ch_width) >= ((((8 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev channel width %d\0".as_ptr()) as *const u8), ((b"get_default_sscan_bw\0".as_ptr()) as *const u8), vdev_ch_width);
        return (((8 as i32)) as u32);
    }
    match ((smode) as i128) {
        0 => '__kf_sw_1: {
            sscan_width = get_max_sscan_bw(spectral, smode, vdev_ch_width);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            sscan_width = target_if_spectral_find_agile_width(spectral, vdev_ch_width, is_80_80_agile);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            sscan_width = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return sscan_width;
}

// source line 927
unsafe extern "C" fn target_if_spectral_info_init_defaults(mut spectral: *mut target_if_spectral, mut smode: u32) -> u32 {
    let mut info: *mut target_if_spectral_param_state_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_param_state_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sscan_bw: u32 = 0 as u32;
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_info_init_defaults\0".as_ptr()) as *const u8), smode);
        return (((16 as i32)) as u32);
    }
    info = (((((((&raw mut (*(spectral)).param_info)) as *mut target_if_spectral_param_state_info)).wrapping_offset((smode) as isize))) as *mut target_if_spectral_param_state_info);
    ((*(info)).osps_cache).osc_spectral_active = (0 as u8);
    ((*(info)).osps_cache).osc_spectral_enabled = (0 as u8);
    (((*(info)).osps_cache).osc_params).ss_count = (0 as u16);
    if (((*(spectral)).spectral_gen) == ((((2 as i32)) as u32))) {
        (((*(info)).osps_cache).osc_params).ss_period = (((224 as i32)) as u16);
    } else {
        (((*(info)).osps_cache).osc_params).ss_period = (((35 as i32)) as u16);
    }
    (((*(info)).osps_cache).osc_params).ss_recapture = (0 as u16);
    (((*(info)).osps_cache).osc_params).ss_spectral_pri = (((1 as i32)) as u16);
    (((*(info)).osps_cache).osc_params).ss_fft_size = (((7 as i32)) as u16);
    (((*(info)).osps_cache).osc_params).ss_gc_ena = (((1 as i32)) as u16);
    (((*(info)).osps_cache).osc_params).ss_restart_ena = (0 as u16);
    (((*(info)).osps_cache).osc_params).ss_noise_floor_ref = ((((96 as i32)).wrapping_neg()) as u16);
    (((*(info)).osps_cache).osc_params).ss_init_delay = (((80 as i32)) as u16);
    (((*(info)).osps_cache).osc_params).ss_nb_tone_thr = (((12 as i32)) as u16);
    (((*(info)).osps_cache).osc_params).ss_str_bin_thr = (((8 as i32)) as u16);
    (((*(info)).osps_cache).osc_params).ss_wb_rpt_mode = (0 as u16);
    (((*(info)).osps_cache).osc_params).ss_rssi_rpt_mode = (0 as u16);
    (((*(info)).osps_cache).osc_params).ss_rssi_thr = (((240 as i32)) as u16);
    (((*(info)).osps_cache).osc_params).ss_pwr_format = (0 as u16);
    (((*(info)).osps_cache).osc_params).ss_rpt_mode = (((2 as i32)) as u16);
    (((*(info)).osps_cache).osc_params).ss_bin_scale = (((1 as i32)) as u16);
    (((*(info)).osps_cache).osc_params).ss_dbm_adj = (((1 as i32)) as u16);
    vdev = target_if_spectral_get_vdev(spectral, smode);
    if (!(!(vdev).is_null())) {
        return (((17 as i32)) as u32);
    }
    (((*(info)).osps_cache).osc_params).ss_chn_mask = ((wlan_vdev_mlme_get_rxchainmask(vdev)) as u16);
    wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
    (((*(info)).osps_cache).osc_params).ss_short_report = (((1 as i32)) as u16);
    (((*(info)).osps_cache).osc_params).ss_fft_period = (((1 as i32)) as u16);
    ((((*(info)).osps_cache).osc_params).ss_frequency).cfreq1 = (0 as u32);
    ((((*(info)).osps_cache).osc_params).ss_frequency).cfreq2 = (0 as u32);
    sscan_bw = get_default_sscan_bw(spectral, smode, ((0 as i32)) != 0);
    if ((sscan_bw) >= ((((8 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sscan BW %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_info_init_defaults\0".as_ptr()) as *const u8), sscan_bw);
        return (((16 as i32)) as u32);
    }
    (((*(info)).osps_cache).osc_params).ss_bandwidth = ((sscan_bw) as u16);
    (((*(info)).osps_cache).osc_params).ss_completion_timeout = (0 as u32);
    ((*(info)).osps_cache).osc_is_valid = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 1047
unsafe extern "C" fn target_if_log_read_spectral_active(mut function_name: *const u8, mut output: u8) {
    __qdf_trace_noop((((86 as i32)) as u32), ((b"%s: TARGET_IF_SPECTRAL_INFO_ACTIVE. Returning val=%u\0".as_ptr()) as *const u8), function_name, ((output) as i32));
}

// source line 1066
unsafe extern "C" fn target_if_log_read_spectral_enabled(mut function_name: *const u8, mut output: u8) {
    __qdf_trace_noop((((86 as i32)) as u32), ((b"%s: TARGET_IF_SPECTRAL_INFO_ENABLED. Returning val=%u\0".as_ptr()) as *const u8), function_name, ((output) as i32));
}

// source line 1084
unsafe extern "C" fn target_if_log_read_spectral_params(mut function_name: *const u8, mut pparam: *mut spectral_config) {
    __qdf_trace_noop((((86 as i32)) as u32), ((b"%s: TARGET_IF_SPECTRAL_INFO_PARAMS. Returning following params:\nss_count = %u\nss_period = %u\nss_recapture = %u\nss_spectral_pri = %u\nss_fft_size = %u\nss_gc_ena = %u\nss_restart_ena = %u\nss_noise_floor_ref = %d\nss_init_delay = %u\nss_nb_tone_thr = %u\nss_str_bin_thr = %u\nss_wb_rpt_mode = %u\nss_rssi_rpt_mode = %u\nss_rssi_thr = %d\nss_pwr_format = %u\nss_rpt_mode = %u\nss_bin_scale = %u\nss_dbm_adj = %u\nss_chn_mask = %u\nss_frequency1=%u\nss_frequency2=%u\nss_completion_timeout=%u\n\0".as_ptr()) as *const u8), function_name, (((*(pparam)).ss_count) as i32), (((*(pparam)).ss_period) as i32), (((*(pparam)).ss_recapture) as i32), (((*(pparam)).ss_spectral_pri) as i32), (((*(pparam)).ss_fft_size) as i32), (((*(pparam)).ss_gc_ena) as i32), (((*(pparam)).ss_restart_ena) as i32), (((((*(pparam)).ss_noise_floor_ref) as i8)) as i32), (((*(pparam)).ss_init_delay) as i32), (((*(pparam)).ss_nb_tone_thr) as i32), (((*(pparam)).ss_str_bin_thr) as i32), (((*(pparam)).ss_wb_rpt_mode) as i32), (((*(pparam)).ss_rssi_rpt_mode) as i32), (((((*(pparam)).ss_rssi_thr) as i8)) as i32), (((*(pparam)).ss_pwr_format) as i32), (((*(pparam)).ss_rpt_mode) as i32), (((*(pparam)).ss_bin_scale) as i32), (((*(pparam)).ss_dbm_adj) as i32), (((*(pparam)).ss_chn_mask) as i32), ((*(pparam)).ss_frequency).cfreq1, ((*(pparam)).ss_frequency).cfreq2, (*(pparam)).ss_completion_timeout);
}

// source line 1125
unsafe extern "C" fn target_if_log_read_spectral_active_catch_validate(mut function_name: *const u8, mut output: u8) {
    __qdf_trace_noop((((86 as i32)) as u32), ((b"%s: TARGET_IF_SPECTRAL_INFO_ACTIVE on initial cache validation\nReturning val=%u\0".as_ptr()) as *const u8), function_name, ((output) as i32));
}

// source line 1144
unsafe extern "C" fn target_if_log_read_spectral_enabled_catch_validate(mut function_name: *const u8, mut output: u8) {
    __qdf_trace_noop((((86 as i32)) as u32), ((b"%s: TARGET_IF_SPECTRAL_INFO_ENABLED on initial cache validation\nReturning val=%u\n\0".as_ptr()) as *const u8), function_name, ((output) as i32));
}

// source line 1163
unsafe extern "C" fn target_if_log_read_spectral_params_catch_validate(mut function_name: *const u8, mut pparam: *mut spectral_config) {
    __qdf_trace_noop((((86 as i32)) as u32), ((b"%s: TARGET_IF_SPECTRAL_INFO_PARAMS on initial cache validation\nReturning following params:\nss_count = %u\nss_period = %u\nss_recapture = %u\nss_spectral_pri = %u\nss_fft_size = %u\nss_gc_ena = %u\nss_restart_ena = %u\nss_noise_floor_ref = %d\nss_init_delay = %u\nss_nb_tone_thr = %u\nss_str_bin_thr = %u\nss_wb_rpt_mode = %u\nss_rssi_rpt_mode = %u\nss_rssi_thr = %d\nss_pwr_format = %u\nss_rpt_mode = %u\nss_bin_scale = %u\nss_dbm_adj = %u\nss_chn_mask = %u\nss_completion_timeout = %u\0".as_ptr()) as *const u8), function_name, (((*(pparam)).ss_count) as i32), (((*(pparam)).ss_period) as i32), (((*(pparam)).ss_recapture) as i32), (((*(pparam)).ss_spectral_pri) as i32), (((*(pparam)).ss_fft_size) as i32), (((*(pparam)).ss_gc_ena) as i32), (((*(pparam)).ss_restart_ena) as i32), (((((*(pparam)).ss_noise_floor_ref) as i8)) as i32), (((*(pparam)).ss_init_delay) as i32), (((*(pparam)).ss_nb_tone_thr) as i32), (((*(pparam)).ss_str_bin_thr) as i32), (((*(pparam)).ss_wb_rpt_mode) as i32), (((*(pparam)).ss_rssi_rpt_mode) as i32), (((((*(pparam)).ss_rssi_thr) as i8)) as i32), (((*(pparam)).ss_pwr_format) as i32), (((*(pparam)).ss_rpt_mode) as i32), (((*(pparam)).ss_bin_scale) as i32), (((*(pparam)).ss_dbm_adj) as i32), (((*(pparam)).ss_chn_mask) as i32), (*(pparam)).ss_completion_timeout);
}

// source line 1204
unsafe extern "C" fn target_if_spectral_info_read(mut spectral: *mut target_if_spectral, mut smode: u32, mut specifier: u32, mut output: *mut core::ffi::c_void, mut output_len: i32) -> i32 {
    let mut info: *mut target_if_spectral_param_state_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_param_state_info);
    let mut is_cacheable: i32 = (0 as i32);
    let mut init_def_retval: i32 = (0 as i32);
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_info_read\0".as_ptr()) as *const u8), smode);
        return ((22 as i32)).wrapping_neg();
    }
    info = (((((((&raw mut (*(spectral)).param_info)) as *mut target_if_spectral_param_state_info)).wrapping_offset((smode) as isize))) as *mut target_if_spectral_param_state_info);
    if (!(!(output).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((specifier) as i128) {
        0 => '__kf_sw_1: {
            if ((((output_len) as u64)) != ((1u64))) {
                return ((22 as i32)).wrapping_neg();
            }
            is_cacheable = (1 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((((output_len) as u64)) != ((1u64))) {
                return ((22 as i32)).wrapping_neg();
            }
            is_cacheable = (1 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((output_len) as u64)) != ((80u64))) {
                return ((22 as i32)).wrapping_neg();
            }
            is_cacheable = (1 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown target_if_spectral_info specifier\0".as_ptr()) as *const u8), ((b"target_if_spectral_info_read\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        },
    }
    qdf_spin_lock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock), ((b"target_if_spectral_info_read\0".as_ptr()) as *const u8));
    if (is_cacheable) != 0 {
        if (((*(info)).osps_cache).osc_is_valid) != 0 {
            match ((specifier) as i128) {
                0 => '__kf_sw_2: {
                    qdf_mem_copy(output, (((((&raw mut ((*(info)).osps_cache).osc_spectral_active)) as *mut u8)) as *const core::ffi::c_void), (((1u64)) as u32));
                    target_if_log_read_spectral_active(((b"target_if_spectral_info_read\0".as_ptr()) as *const u8), (*(((output) as *mut u8))));
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    qdf_mem_copy(output, (((((&raw mut ((*(info)).osps_cache).osc_spectral_enabled)) as *mut u8)) as *const core::ffi::c_void), (((1u64)) as u32));
                    target_if_log_read_spectral_enabled(((b"target_if_spectral_info_read\0".as_ptr()) as *const u8), (*(((output) as *mut u8))));
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    qdf_mem_copy(output, (((((&raw mut ((*(info)).osps_cache).osc_params)) as *mut spectral_config)) as *const core::ffi::c_void), (((80u64)) as u32));
                    target_if_log_read_spectral_params(((b"target_if_spectral_info_read\0".as_ptr()) as *const u8), ((output) as *mut spectral_config));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            qdf_spin_unlock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock));
            return (0 as i32);
        }
    }
    init_def_retval = ((target_if_spectral_info_init_defaults(spectral, smode)) as i32);
    if ((init_def_retval) != ((0 as i32))) {
        qdf_spin_unlock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock));
        if ((init_def_retval) == ((17 as i32))) {
            return ((2 as i32)).wrapping_neg();
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    match ((specifier) as i128) {
        0 => '__kf_sw_3: {
            qdf_mem_copy(output, (((((&raw mut ((*(info)).osps_cache).osc_spectral_active)) as *mut u8)) as *const core::ffi::c_void), (((1u64)) as u32));
            target_if_log_read_spectral_active_catch_validate(((b"target_if_spectral_info_read\0".as_ptr()) as *const u8), (*(((output) as *mut u8))));
            break '__kf_sw_3;
        },
        1 => '__kf_sw_3: {
            qdf_mem_copy(output, (((((&raw mut ((*(info)).osps_cache).osc_spectral_enabled)) as *mut u8)) as *const core::ffi::c_void), (((1u64)) as u32));
            target_if_log_read_spectral_enabled_catch_validate(((b"target_if_spectral_info_read\0".as_ptr()) as *const u8), (*(((output) as *mut u8))));
            break '__kf_sw_3;
        },
        2 => '__kf_sw_3: {
            qdf_mem_copy(output, (((((&raw mut ((*(info)).osps_cache).osc_params)) as *mut spectral_config)) as *const core::ffi::c_void), (((80u64)) as u32));
            target_if_log_read_spectral_params_catch_validate(((b"target_if_spectral_info_read\0".as_ptr()) as *const u8), ((output) as *mut spectral_config));
            break '__kf_sw_3;
        },
        _ => '__kf_sw_3: {
            break '__kf_sw_3;
        },
    }
    qdf_spin_unlock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock));
    return (0 as i32);
}

// source line 1370
unsafe extern "C" fn target_if_log_write_spectral_active(mut function_name: *const u8, mut pval: u8, mut ret: i32) {
    __qdf_trace_noop((((86 as i32)) as u32), ((b"%s: TARGET_IF_SPECTRAL_INFO_ACTIVE with val=%u status=%d\0".as_ptr()) as *const u8), function_name, ((pval) as i32), ret);
}

// source line 1390
unsafe extern "C" fn target_if_log_write_spectral_enabled(mut function_name: *const u8, mut pval: u8, mut ret: i32) {
    __qdf_trace_noop((((86 as i32)) as u32), ((b"%s: TARGET_IF_SPECTRAL_INFO_ENABLED with val=%u status=%d\0".as_ptr()) as *const u8), function_name, ((pval) as i32), ret);
}

// source line 1410
unsafe extern "C" fn target_if_log_write_spectral_params(mut param: *mut spectral_config, mut function_name: *const u8, mut ret: i32) {
    __qdf_trace_noop((((86 as i32)) as u32), ((b"%s: TARGET_IF_SPECTRAL_INFO_PARAMS. Params:\nss_count = %u\nss_period = %u\nss_recapture = %u\nss_spectral_pri = %u\nss_fft_size = %u\nss_gc_ena = %u\nss_restart_ena = %u\nss_noise_floor_ref = %d\nss_init_delay = %u\nss_nb_tone_thr = %u\nss_str_bin_thr = %u\nss_wb_rpt_mode = %u\nss_rssi_rpt_mode = %u\nss_rssi_thr = %d\nss_pwr_format = %u\nss_rpt_mode = %u\nss_bin_scale = %u\nss_dbm_adj = %u\nss_chn_mask = %u\nss_frequency1=%u\nss_frequency2=%u\nstatus = %d\nss_completion_timeout = %u\0".as_ptr()) as *const u8), function_name, (((*(param)).ss_count) as i32), (((*(param)).ss_period) as i32), (((*(param)).ss_recapture) as i32), (((*(param)).ss_spectral_pri) as i32), (((*(param)).ss_fft_size) as i32), (((*(param)).ss_gc_ena) as i32), (((*(param)).ss_restart_ena) as i32), (((((*(param)).ss_noise_floor_ref) as i8)) as i32), (((*(param)).ss_init_delay) as i32), (((*(param)).ss_nb_tone_thr) as i32), (((*(param)).ss_str_bin_thr) as i32), (((*(param)).ss_wb_rpt_mode) as i32), (((*(param)).ss_rssi_rpt_mode) as i32), (((((*(param)).ss_rssi_thr) as i8)) as i32), (((*(param)).ss_pwr_format) as i32), (((*(param)).ss_rpt_mode) as i32), (((*(param)).ss_bin_scale) as i32), (((*(param)).ss_dbm_adj) as i32), (((*(param)).ss_chn_mask) as i32), ((*(param)).ss_frequency).cfreq1, ((*(param)).ss_frequency).cfreq2, (*(param)).ss_completion_timeout, ret);
}

// source line 1458
unsafe extern "C" fn target_if_spectral_info_write(mut spectral: *mut target_if_spectral, mut smode: u32, mut specifier: u32, mut input: *mut core::ffi::c_void, mut input_len: i32) -> i32 {
    let mut info: *mut target_if_spectral_param_state_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_param_state_info);
    let mut ret: i32 = 0 as i32;
    let mut pval: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut param: *mut spectral_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_config);
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_info_write\0".as_ptr()) as *const u8), smode);
        return ((22 as i32)).wrapping_neg();
    }
    info = (((((((&raw mut (*(spectral)).param_info)) as *mut target_if_spectral_param_state_info)).wrapping_offset((smode) as isize))) as *mut target_if_spectral_param_state_info);
    if (!(!(input).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((specifier) as i128) {
        0 => '__kf_sw_1: {
            if ((((input_len) as u64)) != ((1u64))) {
                return ((22 as i32)).wrapping_neg();
            }
            pval = ((input) as *mut u8);
            qdf_spin_lock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock), ((b"target_if_spectral_info_write\0".as_ptr()) as *const u8));
            ret = target_if_send_vdev_spectral_enable_cmd(spectral, smode, (((1 as i32)) as u8), (*(pval)), (0 as u8), (0 as u8));
            target_if_log_write_spectral_active(((b"target_if_spectral_info_write\0".as_ptr()) as *const u8), (*(pval)), ret);
            if ((ret) < ((0 as i32))) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_if_send_vdev_spectral_enable_cmd failed with error=%d\0".as_ptr()) as *const u8), ((b"target_if_spectral_info_write\0".as_ptr()) as *const u8), ret);
                qdf_spin_unlock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock));
                return ret;
            }
            ((*(info)).osps_cache).osc_spectral_active = (*(pval));
            ((*(info)).osps_cache).osc_is_valid = (((1 as i32)) as u8);
            qdf_spin_unlock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((((input_len) as u64)) != ((1u64))) {
                return ((22 as i32)).wrapping_neg();
            }
            pval = ((input) as *mut u8);
            qdf_spin_lock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock), ((b"target_if_spectral_info_write\0".as_ptr()) as *const u8));
            ret = target_if_send_vdev_spectral_enable_cmd(spectral, smode, (0 as u8), (0 as u8), (((1 as i32)) as u8), (*(pval)));
            target_if_log_write_spectral_enabled(((b"target_if_spectral_info_write\0".as_ptr()) as *const u8), (*(pval)), ret);
            if ((ret) < ((0 as i32))) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_if_send_vdev_spectral_enable_cmd failed with error=%d\0".as_ptr()) as *const u8), ((b"target_if_spectral_info_write\0".as_ptr()) as *const u8), ret);
                qdf_spin_unlock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock));
                return ret;
            }
            ((*(info)).osps_cache).osc_spectral_enabled = (*(pval));
            ((*(info)).osps_cache).osc_is_valid = (((1 as i32)) as u8);
            qdf_spin_unlock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((input_len) as u64)) != ((80u64))) {
                return ((22 as i32)).wrapping_neg();
            }
            param = ((input) as *mut spectral_config);
            qdf_spin_lock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock), ((b"target_if_spectral_info_write\0".as_ptr()) as *const u8));
            ret = target_if_send_vdev_spectral_configure_cmd(spectral, smode, param);
            target_if_log_write_spectral_params(param, ((b"target_if_spectral_info_write\0".as_ptr()) as *const u8), ret);
            if ((ret) < ((0 as i32))) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_if_send_vdev_spectral_configure_cmd failed with error=%d\0".as_ptr()) as *const u8), ((b"target_if_spectral_info_write\0".as_ptr()) as *const u8), ret);
                qdf_spin_unlock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock));
                return ret;
            }
            qdf_mem_copy((((((&raw mut ((*(info)).osps_cache).osc_params)) as *mut spectral_config)) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), (((80u64)) as u32));
            ((*(info)).osps_cache).osc_is_valid = (((1 as i32)) as u8);
            qdf_spin_unlock_bh((((&raw mut (*(info)).osps_lock)) as *mut qdf_spinlock));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown target_if_spectral_info specifier\0".as_ptr()) as *const u8), ((b"target_if_spectral_info_write\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 1587
unsafe extern "C" fn target_if_spectral_get_tsf64(mut arg: *mut core::ffi::c_void) -> u64 {
    let mut spectral: *mut target_if_spectral = ((arg) as *mut target_if_spectral);
    return (*(spectral)).tsf64;
}

// source line 1606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_get_capability(mut arg: *mut core::ffi::c_void, mut r#type: u32) -> u32 {
    let mut status: i32 = (0 as i32);
    match ((r#type) as i128) {
        0 | 1 | 2 | 3 => '__kf_sw_1: {
            status = (1 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (0 as i32);
        },
    }
    return ((status) as u32);
}

// source line 1634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_set_rxfilter(mut arg: *mut core::ffi::c_void, mut rxfilter: i32) -> u32 {
    return (0 as u32);
}

// source line 1653
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_get_rxfilter(mut arg: *mut core::ffi::c_void) -> u32 {
    return (0 as u32);
}

// source line 1672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_sops_is_spectral_active(mut arg: *mut core::ffi::c_void, mut smode: u32) -> u32 {
    let mut spectral: *mut target_if_spectral = ((arg) as *mut target_if_spectral);
    let mut val: u8 = (0 as u8);
    let mut ret: i32 = target_if_spectral_info_read(spectral, smode, (0 as u32), (((((&raw mut (val))) as *mut u8)) as *mut core::ffi::c_void), (((1u64)) as i32));
    if ((ret) != ((0 as i32))) {
        return (0 as u32);
    }
    return ((val) as u32);
}

// source line 1707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_sops_is_spectral_enabled(mut arg: *mut core::ffi::c_void, mut smode: u32) -> u32 {
    let mut spectral: *mut target_if_spectral = ((arg) as *mut target_if_spectral);
    let mut val: u8 = (0 as u8);
    let mut ret: i32 = target_if_spectral_info_read(spectral, smode, (((1 as i32)) as u32), (((((&raw mut (val))) as *mut u8)) as *mut core::ffi::c_void), (((1u64)) as i32));
    if ((ret) != ((0 as i32))) {
        return (0 as u32);
    }
    return ((val) as u32);
}

// source line 1743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_sops_start_spectral_scan(mut arg: *mut core::ffi::c_void, mut smode: u32, mut err: *mut u32) -> u32 {
    let mut spectral: *mut target_if_spectral = ((arg) as *mut target_if_spectral);
    let mut val: u8 = (((1 as i32)) as u8);
    let mut enabled: u8 = (0 as u8);
    let mut ret: i32 = target_if_spectral_info_read(spectral, smode, (((1 as i32)) as u32), (((((&raw mut (enabled))) as *mut u8)) as *mut core::ffi::c_void), (((1u64)) as i32));
    if ((ret) != ((0 as i32))) {
        enabled = (0 as u8);
    }
    if (!((enabled) != 0)) {
        ret = target_if_spectral_info_write(spectral, smode, (((1 as i32)) as u32), (((((&raw mut (val))) as *mut u8)) as *mut core::ffi::c_void), (((1u64)) as i32));
        if ((ret) != ((0 as i32))) {
            return ((ret) as u32);
        }
    }
    ret = target_if_spectral_info_write(spectral, smode, (0 as u32), (((((&raw mut (val))) as *mut u8)) as *mut core::ffi::c_void), (((1u64)) as i32));
    if ((ret) != ((0 as i32))) {
        return ((ret) as u32);
    }
    return (0 as u32);
}

// source line 1798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_sops_stop_spectral_scan(mut arg: *mut core::ffi::c_void, mut smode: u32) -> u32 {
    let mut spectral: *mut target_if_spectral = ((arg) as *mut target_if_spectral);
    let mut val: u8 = (0 as u8);
    let mut tempret: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut enabled: u8 = (0 as u8);
    tempret = target_if_spectral_info_read(spectral, smode, (((1 as i32)) as u32), (((((&raw mut (enabled))) as *mut u8)) as *mut core::ffi::c_void), (((1u64)) as i32));
    if (tempret) != 0 {
        enabled = (0 as u8);
    }
    if (!((enabled) != 0)) {
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    tempret = target_if_spectral_info_write(spectral, smode, (0 as u32), (((((&raw mut (val))) as *mut u8)) as *mut core::ffi::c_void), (((1u64)) as i32));
    if ((tempret) != ((0 as i32))) {
        ret = tempret;
    }
    tempret = target_if_spectral_info_write(spectral, smode, (((1 as i32)) as u32), (((((&raw mut (val))) as *mut u8)) as *mut core::ffi::c_void), (((1u64)) as i32));
    if ((tempret) != ((0 as i32))) {
        ret = tempret;
    }
    if ((((ret) == ((0 as i32)))) && (((smode) == ((((1 as i32)) as u32))))) {
        let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
        let mut sparams: *mut spectral_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_config);
        p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
        sparams = (((((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))) as *mut spectral_config);
        ((*(sparams)).ss_frequency).cfreq1 = (0 as u32);
        ((*(sparams)).ss_frequency).cfreq2 = (0 as u32);
        (((*(p_sops)).configure_spectral).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), sparams, smode);
    }
    return ((ret) as u32);
}

// source line 1866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_get_extension_channel(mut arg: *mut core::ffi::c_void, mut smode: u32) -> u32 {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sec20chan_freq: u16 = (0 as u16);
    if (!(!(arg).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null argument.\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_extension_channel\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    spectral = ((arg) as *mut target_if_spectral);
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_extension_channel\0".as_ptr()) as *const u8), smode);
        return (0 as u32);
    }
    vdev = target_if_spectral_get_vdev(spectral, smode);
    if (!(!(vdev).is_null())) {
        return (0 as u32);
    }
    if ((target_if_vdev_get_sec20chan_freq_mhz(vdev, (((&raw mut (sec20chan_freq))) as *mut u16))) < ((0 as i32))) {
        wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
        return (0 as u32);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
    return ((sec20chan_freq) as u32);
}

// source line 1914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_get_current_channel(mut arg: *mut core::ffi::c_void, mut smode: u32) -> u32 {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut chan_freq: i16 = (0 as i16);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(arg).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null argument.\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_current_channel\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    spectral = ((arg) as *mut target_if_spectral);
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_current_channel\0".as_ptr()) as *const u8), smode);
        return (0 as u32);
    }
    vdev = target_if_spectral_get_vdev(spectral, smode);
    if (!(!(vdev).is_null())) {
        return (0 as u32);
    }
    chan_freq = target_if_vdev_get_chan_freq(vdev);
    if ((((chan_freq) as i32)) < ((0 as i32))) {
        wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
        return (0 as u32);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
    return ((chan_freq) as u32);
}

// source line 1962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_reset_hw(mut arg: *mut core::ffi::c_void) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s : %d Not yet implemented\n\0".as_ptr()) as *const u8), ((b"target_if_spectral_reset_hw\0".as_ptr()) as *const u8), ((b"target_if_spectral_reset_hw\0".as_ptr()) as *const u8), (1964 as i32));
    return (0 as u32);
}

// source line 1980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_get_chain_noise_floor(mut arg: *mut core::ffi::c_void, mut nf_buf: *mut i16) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s : %d Not yet implemented\n\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_chain_noise_floor\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_chain_noise_floor\0".as_ptr()) as *const u8), (1982 as i32));
    return (0 as u32);
}

// source line 1997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_get_ext_noisefloor(mut arg: *mut core::ffi::c_void) -> i8 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s : %d Not yet implemented\n\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_ext_noisefloor\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_ext_noisefloor\0".as_ptr()) as *const u8), (1999 as i32));
    return (0 as i8);
}

// source line 2013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_get_ctl_noisefloor(mut arg: *mut core::ffi::c_void) -> i8 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s : %d Not yet implemented\n\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_ctl_noisefloor\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_ctl_noisefloor\0".as_ptr()) as *const u8), (2015 as i32));
    return (0 as i8);
}

// source line 2031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_sops_configure_params(mut arg: *mut core::ffi::c_void, mut params: *mut spectral_config, mut smode: u32) -> u32 {
    let mut spectral: *mut target_if_spectral = ((arg) as *mut target_if_spectral);
    return ((target_if_spectral_info_write(spectral, smode, (((2 as i32)) as u32), ((params) as *mut core::ffi::c_void), (((80u64)) as i32))) as u32);
}

// source line 2056
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_sops_get_params(mut arg: *mut core::ffi::c_void, mut params: *mut spectral_config, mut smode: u32) -> u32 {
    let mut spectral: *mut target_if_spectral = ((arg) as *mut target_if_spectral);
    return ((target_if_spectral_info_read(spectral, smode, (((2 as i32)) as u32), ((params) as *mut core::ffi::c_void), (((80u64)) as i32))) as u32);
}

// source line 2078
unsafe extern "C" fn target_if_spectral_get_ent_mask(mut arg: *mut core::ffi::c_void) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s : %d Not yet implemented\n\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_ent_mask\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_ent_mask\0".as_ptr()) as *const u8), (2080 as i32));
    return (0 as u32);
}

// source line 2094
unsafe extern "C" fn target_if_spectral_get_macaddr(mut arg: *mut core::ffi::c_void, mut addr: *mut u8) -> u32 {
    let mut myaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut spectral: *mut target_if_spectral = ((arg) as *mut target_if_spectral);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    pdev = (*(spectral)).pdev_obj;
    wlan_pdev_obj_lock(pdev);
    myaddr = wlan_pdev_get_hw_macaddr(pdev);
    wlan_pdev_obj_unlock(pdev);
    qdf_mem_copy(((addr) as *mut core::ffi::c_void), ((myaddr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    return (0 as u32);
}

// source line 2119
unsafe extern "C" fn target_if_init_spectral_param_min_max_be(mut spectral: *mut target_if_spectral) -> u32 {
    let mut param_min_max: *mut spectral_param_min_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_param_min_max);
    let mut op_bw: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    param_min_max = (((&raw mut (*(spectral)).param_min_max)) as *mut spectral_param_min_max);
    (*(param_min_max)).fft_size_min = (((5 as i32)) as u16);
    (*(param_min_max)).scan_count_max = (((4095 as i32)) as u16);
    {
        op_bw = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = op_bw; let __nv = (__old).wrapping_add(1); op_bw = __nv; __old }; }
            if !(((op_bw) < ((((9 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut is_supported: bool = false;
            status = wlan_reg_is_chwidth_supported((*(spectral)).pdev_obj, op_bw, (((&raw mut (is_supported))) as *mut bool));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to check if ch_width(%d) is supported\0".as_ptr()) as *const u8), ((b"target_if_init_spectral_param_min_max_be\0".as_ptr()) as *const u8), op_bw);
                return (((16 as i32)) as u32);
            }
            if (!(is_supported)) {
                (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset((op_bw) as isize)) = (((65535 as i32)) as u16);
                continue '__kf_loop_1;
            }
            match ((op_bw) as i128) {
                0 => '__kf_sw_2: {
                    (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset((op_bw) as isize)) = (((9 as i32)) as u16);
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset((op_bw) as isize)) = (((10 as i32)) as u16);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset((op_bw) as isize)) = (((11 as i32)) as u16);
                },
            }
        }
    }
    return (0 as u32);
}

// source line 2178
unsafe extern "C" fn target_if_init_spectral_param_min_max(mut spectral: *mut target_if_spectral, mut gen: u32, mut target_type: u32) -> u32 {
    let mut param_min_max: *mut spectral_param_min_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_param_min_max);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral LMAC object is null\0".as_ptr()) as *const u8), ((b"target_if_init_spectral_param_min_max\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if is_spectral_arch_beryllium(target_type) {
        return target_if_init_spectral_param_min_max_be(spectral);
    }
    param_min_max = (((&raw mut (*(spectral)).param_min_max)) as *mut spectral_param_min_max);
    match ((gen) as i128) {
        2 => '__kf_sw_1: {
            (*(param_min_max)).fft_size_min = (((5 as i32)) as u16);
            (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((9 as i32)) as u16);
            (*(param_min_max)).scan_count_max = (((4095 as i32)) as u16);
            if ((((((((((((((((target_type) == ((((26 as i32)) as u32)))) || (((target_type) == ((((30 as i32)) as u32)))))) || (((target_type) == ((((36 as i32)) as u32)))))) || (((target_type) == ((((29 as i32)) as u32)))))) || (((target_type) == ((((27 as i32)) as u32)))))) || (((target_type) == ((((31 as i32)) as u32)))))) || (((target_type) == ((((34 as i32)) as u32)))))) || (((target_type) == ((((37 as i32)) as u32))))) {
                (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((10 as i32)) as u16);
                (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((10 as i32)) as u16);
                (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (((10 as i32)) as u16);
                (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((4 as i32)) as isize)) = (((10 as i32)) as u16);
            } else {
                (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((9 as i32)) as u16);
                (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((9 as i32)) as u16);
                (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (((9 as i32)) as u16);
                (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((4 as i32)) as isize)) = (((9 as i32)) as u16);
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(param_min_max)).fft_size_min = (((1 as i32)) as u16);
            (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((9 as i32)) as u16);
            (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((9 as i32)) as u16);
            (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((9 as i32)) as u16);
            (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((4 as i32)) as isize)) = (((9 as i32)) as u16);
            (*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (((9 as i32)) as u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid spectral generation %d\0".as_ptr()) as *const u8), ((b"target_if_init_spectral_param_min_max\0".as_ptr()) as *const u8), gen);
            return (((4 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 2260
unsafe extern "C" fn target_if_init_spectral_param_properties(mut spectral: *mut target_if_spectral) -> u32 {
    let mut smode: u32 = (0 as u32);
    let mut param: i32 = 0 as i32;
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = smode; let __nv = (__old).wrapping_add(1); smode = __nv; __old }; }
            if !(((smode) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            {
                param = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = param; let __nv = (__old).wrapping_add(1); param = __nv; __old }; }
                    if !(((param) < ((28 as i32)))) { break '__kf_loop_2; }
                    ((*((((((((&raw mut (*(spectral)).properties)) as *mut [spectral_param_properties; 28])).wrapping_offset((smode) as isize))) as *mut spectral_param_properties)).wrapping_offset((param) as isize))).supported = ((1 as i32)) != 0;
                    ((*((((((((&raw mut (*(spectral)).properties)) as *mut [spectral_param_properties; 28])).wrapping_offset((smode) as isize))) as *mut spectral_param_properties)).wrapping_offset((param) as isize))).common_all_modes = ((0 as i32)) != 0;
                }
            }
        }
    }
    smode = (0 as u32);
    ((*((((((((&raw mut (*(spectral)).properties)) as *mut [spectral_param_properties; 28])).wrapping_offset(((0 as i32)) as isize))) as *mut spectral_param_properties)).wrapping_offset(((24 as i32)) as isize))).supported = ((0 as i32)) != 0;
    {
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = smode; let __nv = (__old).wrapping_add(1); smode = __nv; __old }; }
            if !(((smode) < ((((2 as i32)) as u32)))) { break '__kf_loop_3; }
            ((*((((((((&raw mut (*(spectral)).properties)) as *mut [spectral_param_properties; 28])).wrapping_offset((smode) as isize))) as *mut spectral_param_properties)).wrapping_offset(((5 as i32)) as isize))).common_all_modes = ((1 as i32)) != 0;
            ((*((((((((&raw mut (*(spectral)).properties)) as *mut [spectral_param_properties; 28])).wrapping_offset((smode) as isize))) as *mut spectral_param_properties)).wrapping_offset(((1 as i32)) as isize))).common_all_modes = ((1 as i32)) != 0;
            ((*((((((((&raw mut (*(spectral)).properties)) as *mut [spectral_param_properties; 28])).wrapping_offset((smode) as isize))) as *mut spectral_param_properties)).wrapping_offset(((10 as i32)) as isize))).common_all_modes = ((1 as i32)) != 0;
        }
    }
    return (0 as u32);
}

// source line 2313
unsafe extern "C" fn target_if_get_half_bandwidth(mut bw: u32) -> u32 {
    if ((bw) >= ((((8 as i32)) as u32))) {
        return (((8 as i32)) as u32);
    }
    return (*((((&raw const (half_bw_map))) as *const u32)).wrapping_offset((bw) as isize));
}

// source line 2329
unsafe extern "C" fn target_if_populate_supported_sscan_bws_be(mut spectral: *mut target_if_spectral) -> u32 {
    let mut op_bw: u32 = 0 as u32;
    let mut supported_bws: *mut spectral_supported_bws = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_supported_bws);
    let mut status: u32 = 0 as u32;
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral variable is null\0".as_ptr()) as *const u8), ((b"target_if_populate_supported_sscan_bws_be\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    op_bw = (0 as u32);
    supported_bws = (((((((((((&raw mut (*(spectral)).supported_bws)) as *mut [spectral_supported_bws; 9])).wrapping_offset(((0 as i32)) as isize))) as *mut spectral_supported_bws)).wrapping_offset((op_bw) as isize))) as *mut spectral_supported_bws);
    { let __lp = ((&raw mut (*(supported_bws)).bandwidths)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((get_supported_sscan_bw_pos(op_bw)) as u32))) as u32))); *__lp = __nv; __nv };
    (*((((((((&raw mut (*(spectral)).supported_sscan_bw_list)) as *mut [bool; 9])).wrapping_offset(((0 as i32)) as isize))) as *mut bool)).wrapping_offset((op_bw) as isize)) = ((1 as i32)) != 0;
    supported_bws = (((((((((((&raw mut (*(spectral)).supported_bws)) as *mut [spectral_supported_bws; 9])).wrapping_offset(((1 as i32)) as isize))) as *mut spectral_supported_bws)).wrapping_offset((op_bw) as isize))) as *mut spectral_supported_bws);
    { let __lp = ((&raw mut (*(supported_bws)).bandwidths)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((get_supported_sscan_bw_pos(op_bw)) as u32))) as u32))); *__lp = __nv; __nv };
    (*((((((((&raw mut (*(spectral)).supported_sscan_bw_list)) as *mut [bool; 9])).wrapping_offset(((1 as i32)) as isize))) as *mut bool)).wrapping_offset((op_bw) as isize)) = ((1 as i32)) != 0;
    {
        op_bw = (((1 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = op_bw; let __nv = (__old).wrapping_add(1); op_bw = __nv; __old }; }
            if !(((op_bw) < ((((9 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut is_supported: bool = false;
            let mut half_op_bw: u32 = 0 as u32;
            status = wlan_reg_is_chwidth_supported((*(spectral)).pdev_obj, op_bw, (((&raw mut (is_supported))) as *mut bool));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to check if ch_width(%d) is supported\0".as_ptr()) as *const u8), ((b"target_if_populate_supported_sscan_bws_be\0".as_ptr()) as *const u8), op_bw);
                return (((16 as i32)) as u32);
            }
            if (!(is_supported)) {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((((86 as i32)) as u32), ((b"Updating supported bw for op_bw: %d\0".as_ptr()) as *const u8), op_bw);
            supported_bws = (((((((((((&raw mut (*(spectral)).supported_bws)) as *mut [spectral_supported_bws; 9])).wrapping_offset(((0 as i32)) as isize))) as *mut spectral_supported_bws)).wrapping_offset((op_bw) as isize))) as *mut spectral_supported_bws);
            { let __lp = ((&raw mut (*(supported_bws)).bandwidths)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((get_supported_sscan_bw_pos(op_bw)) as u32))) as u32))); *__lp = __nv; __nv };
            (*((((((((&raw mut (*(spectral)).supported_sscan_bw_list)) as *mut [bool; 9])).wrapping_offset(((0 as i32)) as isize))) as *mut bool)).wrapping_offset((op_bw) as isize)) = ((1 as i32)) != 0;
            supported_bws = (((((((((((&raw mut (*(spectral)).supported_bws)) as *mut [spectral_supported_bws; 9])).wrapping_offset(((1 as i32)) as isize))) as *mut spectral_supported_bws)).wrapping_offset((op_bw) as isize))) as *mut spectral_supported_bws);
            { let __lp = ((&raw mut (*(supported_bws)).bandwidths)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((get_supported_sscan_bw_pos(op_bw)) as u32))) as u32))); *__lp = __nv; __nv };
            (*((((((((&raw mut (*(spectral)).supported_sscan_bw_list)) as *mut [bool; 9])).wrapping_offset(((1 as i32)) as isize))) as *mut bool)).wrapping_offset((op_bw) as isize)) = ((1 as i32)) != 0;
            half_op_bw = target_if_get_half_bandwidth(op_bw);
            if ((half_op_bw) != ((((8 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(supported_bws)).bandwidths)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((get_supported_sscan_bw_pos(half_op_bw)) as u32))) as u32))); *__lp = __nv; __nv };
                (*((((((((&raw mut (*(spectral)).supported_sscan_bw_list)) as *mut [bool; 9])).wrapping_offset(((1 as i32)) as isize))) as *mut bool)).wrapping_offset((half_op_bw) as isize)) = ((1 as i32)) != 0;
            }
        }
    }
    return (0 as u32);
}

// source line 2406
unsafe extern "C" fn target_if_populate_supported_sscan_bws(mut spectral: *mut target_if_spectral, mut target_type: u32) -> u32 {
    let mut smode: u32 = 0 as u32;
    let mut op_bw: u32 = 0 as u32;
    let mut supported_bws: *mut spectral_supported_bws = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_supported_bws);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral is null\0".as_ptr()) as *const u8), ((b"target_if_populate_supported_sscan_bws\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if is_spectral_arch_beryllium(target_type) {
        return target_if_populate_supported_sscan_bws_be(spectral);
    }
    psoc = wlan_pdev_get_psoc((*(spectral)).pdev_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_populate_supported_sscan_bws\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    {
        op_bw = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = op_bw; let __nv = (__old).wrapping_add(1); op_bw = __nv; __old }; }
            if !(((op_bw) < ((((9 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut is_supported: bool = false;
            status = wlan_reg_is_chwidth_supported((*(spectral)).pdev_obj, op_bw, (((&raw mut (is_supported))) as *mut bool));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to check if ch_width(%d) is supported\0".as_ptr()) as *const u8), ((b"target_if_populate_supported_sscan_bws\0".as_ptr()) as *const u8), op_bw);
                return (((16 as i32)) as u32);
            }
            if (!(is_supported)) {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((((86 as i32)) as u32), ((b"Updating supported bw for op_bw: %d\0".as_ptr()) as *const u8), op_bw);
            smode = (0 as u32);
            {
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = smode; let __nv = (__old).wrapping_add(1); smode = __nv; __old }; }
                    if !(((smode) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                    supported_bws = (((((((((((&raw mut (*(spectral)).supported_bws)) as *mut [spectral_supported_bws; 9])).wrapping_offset((smode) as isize))) as *mut spectral_supported_bws)).wrapping_offset((op_bw) as isize))) as *mut spectral_supported_bws);
                    if (((((is_ch_width_160_or_80p80(op_bw)) as i32)) != 0) && (((smode) == ((((1 as i32)) as u32))))) {
                        if (*((((&raw mut ((*(spectral)).rparams).fragmentation_160)) as *mut bool)).wrapping_offset((smode) as isize)) {
                            { let __lp = ((&raw mut (*(supported_bws)).bandwidths)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((get_supported_sscan_bw_pos((((2 as i32)) as u32))) as u32))) as u32))); *__lp = __nv; __nv };
                            (*((((((((&raw mut (*(spectral)).supported_sscan_bw_list)) as *mut [bool; 9])).wrapping_offset((smode) as isize))) as *mut bool)).wrapping_offset(((2 as i32)) as isize)) = ((1 as i32)) != 0;
                        }
                        if (wlan_psoc_nif_fw_ext_cap_get(psoc, (((1048576 as i32)) as u32))) != 0 {
                            { let __lp = ((&raw mut (*(supported_bws)).bandwidths)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((get_supported_sscan_bw_pos((((3 as i32)) as u32))) as u32))) as u32))); *__lp = __nv; __nv };
                            (*((((((((&raw mut (*(spectral)).supported_sscan_bw_list)) as *mut [bool; 9])).wrapping_offset((smode) as isize))) as *mut bool)).wrapping_offset(((3 as i32)) as isize)) = ((1 as i32)) != 0;
                            if ((op_bw) == ((((3 as i32)) as u32))) {
                                { let __lp = ((&raw mut (*(supported_bws)).bandwidths)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((get_supported_sscan_bw_pos((((4 as i32)) as u32))) as u32))) as u32))); *__lp = __nv; __nv };
                                (*((((((((&raw mut (*(spectral)).supported_sscan_bw_list)) as *mut [bool; 9])).wrapping_offset((smode) as isize))) as *mut bool)).wrapping_offset(((4 as i32)) as isize)) = ((1 as i32)) != 0;
                            }
                        }
                    } else {
                        { let __lp = ((&raw mut (*(supported_bws)).bandwidths)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((get_supported_sscan_bw_pos(op_bw)) as u32))) as u32))); *__lp = __nv; __nv };
                        (*((((((((&raw mut (*(spectral)).supported_sscan_bw_list)) as *mut [bool; 9])).wrapping_offset((smode) as isize))) as *mut bool)).wrapping_offset((op_bw) as isize)) = ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 2499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_init_spectral_capability(mut spectral: *mut target_if_spectral, mut target_type: u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut scaling_params: *mut wlan_psoc_host_spectral_scaling_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_spectral_scaling_params);
    let mut num_bin_scaling_params: u8 = 0 as u8;
    let mut param_idx: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut ext_svc_param: *mut wlan_psoc_host_service_ext_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_service_ext_param);
    let mut pcap: *mut spectral_caps = (((&raw mut (*(spectral)).capability)) as *mut spectral_caps);
    let mut status: u32 = 0 as u32;
    pdev = (*(spectral)).pdev_obj;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_init_spectral_capability\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_psoc_info).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"target_if_init_spectral_capability\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ext_svc_param = target_psoc_get_service_ext_param(tgt_psoc_info);
    num_bin_scaling_params = (((*(ext_svc_param)).num_bin_scaling_params) as u8);
    scaling_params = target_psoc_get_spectral_scaling_params(tgt_psoc_info);
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    pcap = (((&raw mut (*(spectral)).capability)) as *mut spectral_caps);
    (*(pcap)).phydiag_cap = (((1 as i32)) as u8);
    (*(pcap)).radar_cap = (((1 as i32)) as u8);
    (*(pcap)).spectral_cap = wlan_pdev_nif_feat_ext_cap_get(pdev, (((16 as i32)) as u32));
    (*(pcap)).advncd_spectral_cap = (*(pcap)).spectral_cap;
    (*(pcap)).hw_gen = (*(spectral)).spectral_gen;
    (*(pcap)).agile_spectral_cap = (!((wlan_pdev_nif_feat_ext_cap_get(pdev, (((32 as i32)) as u32))) != 0));
    (*(pcap)).agile_spectral_cap_160 = (!((wlan_pdev_nif_feat_ext_cap_get(pdev, (((64 as i32)) as u32))) != 0));
    (*(pcap)).agile_spectral_cap_80p80 = (!((wlan_pdev_nif_feat_ext_cap_get(pdev, (((128 as i32)) as u32))) != 0));
    (*(pcap)).agile_spectral_cap_320 = (!((wlan_pdev_nif_feat_ext_cap_get(pdev, (((256 as i32)) as u32))) != 0));
    if !(scaling_params).is_null() {
        {
            param_idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = param_idx; let __nv = (__old).wrapping_add(1); param_idx = __nv; __old }; }
                if !(((((param_idx) as i32)) < (((num_bin_scaling_params) as i32)))) { break '__kf_loop_1; }
                if ((((*(scaling_params).wrapping_offset((param_idx) as isize))).pdev_id) == (((pdev_id) as u32))) {
                    (*(pcap)).is_scaling_params_populated = ((1 as i32)) != 0;
                    (*(pcap)).formula_id = ((((*(scaling_params).wrapping_offset((param_idx) as isize))).formula_id) as u16);
                    (*(pcap)).low_level_offset = ((((*(scaling_params).wrapping_offset((param_idx) as isize))).low_level_offset) as i16);
                    (*(pcap)).high_level_offset = ((((*(scaling_params).wrapping_offset((param_idx) as isize))).high_level_offset) as i16);
                    (*(pcap)).rssi_thr = ((((*(scaling_params).wrapping_offset((param_idx) as isize))).rssi_thr) as i16);
                    (*(pcap)).default_agc_max_gain = ((((*(scaling_params).wrapping_offset((param_idx) as isize))).default_agc_max_gain) as u8);
                    break '__kf_loop_1;
                }
            }
        }
    }
    (*(pcap)).num_detectors_20mhz = (((1 as i32)) as u32);
    (*(pcap)).num_detectors_40mhz = (((1 as i32)) as u32);
    (*(pcap)).num_detectors_80mhz = (((1 as i32)) as u32);
    if ((((((((((((((target_type) == ((((26 as i32)) as u32)))) || (((target_type) == ((((30 as i32)) as u32)))))) || (((target_type) == ((((36 as i32)) as u32)))))) || (((target_type) == ((((27 as i32)) as u32)))))) || (((target_type) == ((((31 as i32)) as u32)))))) || (((target_type) == ((((34 as i32)) as u32)))))) || (((target_type) == ((((37 as i32)) as u32))))) {
        (*(pcap)).num_detectors_160mhz = (((1 as i32)) as u32);
        (*(pcap)).num_detectors_80p80mhz = (((1 as i32)) as u32);
        (*(pcap)).num_detectors_320mhz = (0 as u32);
    } else {
        if is_spectral_arch_beryllium(target_type) {
            (*(pcap)).num_detectors_160mhz = (((1 as i32)) as u32);
            (*(pcap)).num_detectors_80p80mhz = (0 as u32);
            (*(pcap)).num_detectors_320mhz = (((1 as i32)) as u32);
        } else {
            (*(pcap)).num_detectors_160mhz = (((2 as i32)) as u32);
            (*(pcap)).num_detectors_80p80mhz = (((2 as i32)) as u32);
            (*(pcap)).num_detectors_320mhz = (0 as u32);
        }
    }
    status = target_if_populate_supported_sscan_bws(spectral, target_type);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to populate supported sscan BWs\0".as_ptr()) as *const u8), ((b"target_if_init_spectral_capability\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2642
unsafe extern "C" fn target_if_init_spectral_simulation_ops(mut p_sops: *mut target_if_spectral_ops) {
    (*(p_sops)).is_spectral_enabled = Some(target_if_sops_is_spectral_enabled);
    (*(p_sops)).is_spectral_active = Some(target_if_sops_is_spectral_active);
    (*(p_sops)).start_spectral_scan = Some(target_if_sops_start_spectral_scan);
    (*(p_sops)).stop_spectral_scan = Some(target_if_sops_stop_spectral_scan);
    (*(p_sops)).configure_spectral = Some(target_if_spectral_sops_configure_params);
    (*(p_sops)).get_spectral_config = Some(target_if_spectral_sops_get_params);
}

// source line 2662
unsafe extern "C" fn target_if_init_spectral_ops_common() {
    let mut p_sops: *mut target_if_spectral_ops = (((&raw mut (spectral_ops))) as *mut target_if_spectral_ops);
    (*(p_sops)).get_tsf64 = Some(target_if_spectral_get_tsf64);
    (*(p_sops)).get_capability = Some(target_if_spectral_get_capability);
    (*(p_sops)).set_rxfilter = Some(target_if_spectral_set_rxfilter);
    (*(p_sops)).get_rxfilter = Some(target_if_spectral_get_rxfilter);
    target_if_init_spectral_simulation_ops(p_sops);
    (*(p_sops)).get_extension_channel = Some(target_if_spectral_get_extension_channel);
    (*(p_sops)).get_ctl_noisefloor = Some(target_if_spectral_get_ctl_noisefloor);
    (*(p_sops)).get_ext_noisefloor = Some(target_if_spectral_get_ext_noisefloor);
    (*(p_sops)).get_ent_spectral_mask = Some(target_if_spectral_get_ent_mask);
    (*(p_sops)).get_mac_address = Some(target_if_spectral_get_macaddr);
    (*(p_sops)).get_current_channel = Some(target_if_spectral_get_current_channel);
    (*(p_sops)).reset_hw = Some(target_if_spectral_reset_hw);
    (*(p_sops)).get_chain_noise_floor = Some(target_if_spectral_get_chain_noise_floor);
}

// source line 2694
unsafe extern "C" fn target_if_init_spectral_ops_gen2() {
    let mut p_sops: *mut target_if_spectral_ops = (((&raw mut (spectral_ops))) as *mut target_if_spectral_ops);
    (*(p_sops)).spectral_process_phyerr = Some(target_if_process_phyerr_gen2);
}

// source line 2788
unsafe extern "C" fn target_if_spectral_init_byte_swap_funcs_gen3(mut spectral: *mut target_if_spectral, mut p_sops: *mut target_if_spectral_ops) {
    if (!(!(p_sops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral ops variable is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_init_byte_swap_funcs_gen3\0".as_ptr()) as *const u8));
        return;
    }
    (*(p_sops)).byte_swap_headers = (Option::<unsafe extern "C" fn(*mut target_if_spectral, *mut core::ffi::c_void) -> u32>::None);
    (*(p_sops)).byte_swap_fft_bins = (Option::<unsafe extern "C" fn(*const spectral_report_params, *mut core::ffi::c_void, u64) -> u32>::None);
}

// source line 2813
unsafe extern "C" fn target_if_init_spectral_ops_gen3(mut spectral: *mut target_if_spectral) {
    let mut p_sops: *mut target_if_spectral_ops = (((&raw mut (spectral_ops))) as *mut target_if_spectral_ops);
    (*(p_sops)).process_spectral_report = Some(target_if_spectral_process_report_gen3);
    target_if_spectral_init_byte_swap_funcs_gen3(spectral, p_sops);
}

// source line 2834
unsafe extern "C" fn target_if_init_spectral_ops(mut spectral: *mut target_if_spectral) {
    target_if_init_spectral_ops_common();
    if (((*(spectral)).spectral_gen) == ((((1 as i32)) as u32))) {
        target_if_init_spectral_ops_gen2();
    } else {
        if (((*(spectral)).spectral_gen) == ((((2 as i32)) as u32))) {
            target_if_init_spectral_ops_gen3(spectral);
        } else {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral generation\0".as_ptr()) as *const u8), ((b"target_if_init_spectral_ops\0".as_ptr()) as *const u8));
        }
    }
}

// source line 2852
unsafe extern "C" fn null_get_tsf64(mut arg: *mut core::ffi::c_void) -> u64 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_get_tsf64\0".as_ptr()) as *const u8), ((b"get_tsf64\0".as_ptr()) as *mut u8));
    return (0 as u64);
}

// source line 2859
unsafe extern "C" fn null_get_capability(mut arg: *mut core::ffi::c_void, mut r#type: u32) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_get_capability\0".as_ptr()) as *const u8), ((b"get_capability\0".as_ptr()) as *mut u8));
    return (((1 as i32)) as u32);
}

// source line 2873
unsafe extern "C" fn null_set_rxfilter(mut arg: *mut core::ffi::c_void, mut rxfilter: i32) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_set_rxfilter\0".as_ptr()) as *const u8), ((b"set_rxfilter\0".as_ptr()) as *mut u8));
    return (((1 as i32)) as u32);
}

// source line 2880
unsafe extern "C" fn null_get_rxfilter(mut arg: *mut core::ffi::c_void) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_get_rxfilter\0".as_ptr()) as *const u8), ((b"get_rxfilter\0".as_ptr()) as *mut u8));
    return (0 as u32);
}

// source line 2887
unsafe extern "C" fn null_is_spectral_active(mut arg: *mut core::ffi::c_void, mut smode: u32) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_is_spectral_active\0".as_ptr()) as *const u8), ((b"is_spectral_active\0".as_ptr()) as *mut u8));
    return (((1 as i32)) as u32);
}

// source line 2894
unsafe extern "C" fn null_is_spectral_enabled(mut arg: *mut core::ffi::c_void, mut smode: u32) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_is_spectral_enabled\0".as_ptr()) as *const u8), ((b"is_spectral_enabled\0".as_ptr()) as *mut u8));
    return (((1 as i32)) as u32);
}

// source line 2901
unsafe extern "C" fn null_start_spectral_scan(mut arg: *mut core::ffi::c_void, mut smode: u32, mut err: *mut u32) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_start_spectral_scan\0".as_ptr()) as *const u8), ((b"start_spectral_scan\0".as_ptr()) as *mut u8));
    return (((1 as i32)) as u32);
}

// source line 2909
unsafe extern "C" fn null_stop_spectral_scan(mut arg: *mut core::ffi::c_void, mut smode: u32) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_stop_spectral_scan\0".as_ptr()) as *const u8), ((b"stop_spectral_scan\0".as_ptr()) as *mut u8));
    return (((1 as i32)) as u32);
}

// source line 2916
unsafe extern "C" fn null_get_extension_channel(mut arg: *mut core::ffi::c_void, mut smode: u32) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_get_extension_channel\0".as_ptr()) as *const u8), ((b"get_extension_channel\0".as_ptr()) as *mut u8));
    return (((1 as i32)) as u32);
}

// source line 2923
unsafe extern "C" fn null_get_ctl_noisefloor(mut arg: *mut core::ffi::c_void) -> i8 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_get_ctl_noisefloor\0".as_ptr()) as *const u8), ((b"get_ctl_noisefloor\0".as_ptr()) as *mut u8));
    return (((1 as i32)) as i8);
}

// source line 2930
unsafe extern "C" fn null_get_ext_noisefloor(mut arg: *mut core::ffi::c_void) -> i8 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_get_ext_noisefloor\0".as_ptr()) as *const u8), ((b"get_ext_noisefloor\0".as_ptr()) as *mut u8));
    return (0 as i8);
}

// source line 2937
unsafe extern "C" fn null_configure_spectral(mut arg: *mut core::ffi::c_void, mut params: *mut spectral_config, mut smode: u32) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_configure_spectral\0".as_ptr()) as *const u8), ((b"configure_spectral\0".as_ptr()) as *mut u8));
    return (0 as u32);
}

// source line 2945
unsafe extern "C" fn null_get_spectral_config(mut arg: *mut core::ffi::c_void, mut params: *mut spectral_config, mut smode: u32) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_get_spectral_config\0".as_ptr()) as *const u8), ((b"get_spectral_config\0".as_ptr()) as *mut u8));
    return (0 as u32);
}

// source line 2953
unsafe extern "C" fn null_get_ent_spectral_mask(mut arg: *mut core::ffi::c_void) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_get_ent_spectral_mask\0".as_ptr()) as *const u8), ((b"get_ent_spectral_mask\0".as_ptr()) as *mut u8));
    return (0 as u32);
}

// source line 2960
unsafe extern "C" fn null_get_mac_address(mut arg: *mut core::ffi::c_void, mut addr: *mut u8) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_get_mac_address\0".as_ptr()) as *const u8), ((b"get_mac_address\0".as_ptr()) as *mut u8));
    return (0 as u32);
}

// source line 2967
unsafe extern "C" fn null_get_current_channel(mut arg: *mut core::ffi::c_void, mut smode: u32) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_get_current_channel\0".as_ptr()) as *const u8), ((b"get_current_channel\0".as_ptr()) as *mut u8));
    return (0 as u32);
}

// source line 2974
unsafe extern "C" fn null_reset_hw(mut arg: *mut core::ffi::c_void) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_reset_hw\0".as_ptr()) as *const u8), ((b"get_current_channel\0".as_ptr()) as *mut u8));
    return (0 as u32);
}

// source line 2981
unsafe extern "C" fn null_get_chain_noise_floor(mut arg: *mut core::ffi::c_void, mut nf_buf: *mut i16) -> u32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_get_chain_noise_floor\0".as_ptr()) as *const u8), ((b"get_chain_noise_floor\0".as_ptr()) as *mut u8));
    return (0 as u32);
}

// source line 2988
unsafe extern "C" fn null_spectral_process_phyerr(mut spectral: *mut target_if_spectral, mut data: *mut u8, mut datalen: u32, mut p_rfqual: *mut target_if_spectral_rfqual_info, mut p_chaninfo: *mut target_if_spectral_chan_info, mut tsf64: u64, mut acs_stats: *mut target_if_spectral_acs_stats) -> i32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_spectral_process_phyerr\0".as_ptr()) as *const u8), ((b"spectral_process_phyerr\0".as_ptr()) as *mut u8));
    return (0 as i32);
}

// source line 3001
unsafe extern "C" fn null_process_spectral_report(mut pdev: *mut wlan_objmgr_pdev, mut payload: *mut core::ffi::c_void) -> i32 {
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : %s not registered\n\0".as_ptr()) as *const u8), ((b"null_process_spectral_report\0".as_ptr()) as *const u8), ((b"process_spectral_report\0".as_ptr()) as *mut u8));
    return (0 as i32);
}

// source line 3019
unsafe extern "C" fn target_if_spectral_init_dummy_function_table(mut ps: *mut target_if_spectral) {
    let mut p_sops: *mut target_if_spectral_ops = (((&raw mut (*(ps)).spectral_ops)) as *mut target_if_spectral_ops);
    (*(p_sops)).get_tsf64 = Some(null_get_tsf64);
    (*(p_sops)).get_capability = Some(null_get_capability);
    (*(p_sops)).set_rxfilter = Some(null_set_rxfilter);
    (*(p_sops)).get_rxfilter = Some(null_get_rxfilter);
    (*(p_sops)).is_spectral_enabled = Some(null_is_spectral_enabled);
    (*(p_sops)).is_spectral_active = Some(null_is_spectral_active);
    (*(p_sops)).start_spectral_scan = Some(null_start_spectral_scan);
    (*(p_sops)).stop_spectral_scan = Some(null_stop_spectral_scan);
    (*(p_sops)).get_extension_channel = Some(null_get_extension_channel);
    (*(p_sops)).get_ctl_noisefloor = Some(null_get_ctl_noisefloor);
    (*(p_sops)).get_ext_noisefloor = Some(null_get_ext_noisefloor);
    (*(p_sops)).configure_spectral = Some(null_configure_spectral);
    (*(p_sops)).get_spectral_config = Some(null_get_spectral_config);
    (*(p_sops)).get_ent_spectral_mask = Some(null_get_ent_spectral_mask);
    (*(p_sops)).get_mac_address = Some(null_get_mac_address);
    (*(p_sops)).get_current_channel = Some(null_get_current_channel);
    (*(p_sops)).reset_hw = Some(null_reset_hw);
    (*(p_sops)).get_chain_noise_floor = Some(null_get_chain_noise_floor);
    (*(p_sops)).spectral_process_phyerr = Some(null_spectral_process_phyerr);
    (*(p_sops)).process_spectral_report = Some(null_process_spectral_report);
}

// source line 3054
unsafe extern "C" fn target_if_spectral_register_funcs(mut spectral: *mut target_if_spectral, mut p: *mut target_if_spectral_ops) {
    let mut p_sops: *mut target_if_spectral_ops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    (*(p_sops)) = (*(p));
}

// source line 3072
unsafe extern "C" fn target_if_spectral_clear_stats(mut spectral: *mut target_if_spectral) {
    let mut p_sops: *mut target_if_spectral_ops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    qdf_mem_zero((((((&raw mut (*(spectral)).spectral_stats)) as *mut target_if_spectral_stats)) as *mut core::ffi::c_void), (((48u64)) as u32));
    ((*(spectral)).spectral_stats).last_reset_tstamp = (((*(p_sops)).get_tsf64).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void));
}

// source line 3092
unsafe extern "C" fn target_if_spectral_check_hw_capability(mut spectral: *mut target_if_spectral) -> i32 {
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    let mut pcap: *mut spectral_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_caps);
    let mut is_spectral_supported: i32 = (1 as i32);
    p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    pcap = (((&raw mut (*(spectral)).capability)) as *mut spectral_caps);
    if (((((*(p_sops)).get_capability).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (0 as u32))) == ((0 as u32))) {
        is_spectral_supported = (0 as i32);
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : No PHYDIAG support\0".as_ptr()) as *const u8), ((b"target_if_spectral_check_hw_capability\0".as_ptr()) as *const u8));
        return is_spectral_supported;
    }
    (*(pcap)).phydiag_cap = (((1 as i32)) as u8);
    if (((((*(p_sops)).get_capability).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (((1 as i32)) as u32))) == ((0 as u32))) {
        is_spectral_supported = (0 as i32);
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : No RADAR support\0".as_ptr()) as *const u8), ((b"target_if_spectral_check_hw_capability\0".as_ptr()) as *const u8));
        return is_spectral_supported;
    }
    (*(pcap)).radar_cap = (((1 as i32)) as u8);
    if (((((*(p_sops)).get_capability).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (((2 as i32)) as u32))) == ((0 as u32))) {
        is_spectral_supported = (0 as i32);
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : No SPECTRAL SUPPORT\0".as_ptr()) as *const u8), ((b"target_if_spectral_check_hw_capability\0".as_ptr()) as *const u8));
        return is_spectral_supported;
    }
    (*(pcap)).spectral_cap = (((1 as i32)) as u8);
    if (((((*(p_sops)).get_capability).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (((3 as i32)) as u32))) == ((0 as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SPECTRAL : No ADVANCED SPECTRAL SUPPORT\0".as_ptr()) as *const u8), ((b"target_if_spectral_check_hw_capability\0".as_ptr()) as *const u8));
    } else {
        (*(pcap)).advncd_spectral_cap = (((1 as i32)) as u8);
    }
    return is_spectral_supported;
}

// source line 3151
unsafe extern "C" fn target_if_spectral_detach_simulation(mut spectral: *mut target_if_spectral) {
}

// source line 3164
unsafe extern "C" fn target_if_spectral_scan_timeout_handler(mut arg: *mut __qdf_hrtimer_data_internal_t) -> u32 {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut spectral_timer: *mut target_if_spectral_scan_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_scan_timer);
    let mut finite_scan: *mut target_if_finite_spectral_scan_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_finite_spectral_scan_params);
    let mut num_reports_received: u32 = 0 as u32;
    let mut sptrl_event: spectral_scan_event = core::mem::zeroed::<spectral_scan_event>();
    let mut compl_event: spectral_scan_complete_event = core::mem::zeroed::<spectral_scan_complete_event>();
    let mut status: u32 = 0 as u32;
    let mut smode: u32 = 0 as u32;
    spectral_timer = { {
}
(((((((arg) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut target_if_spectral_scan_timer) };
    if (!(!(spectral_timer).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral_timer pointer is null.\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_timeout_handler\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    smode = (*(spectral_timer)).smode;
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_timeout_handler\0".as_ptr()) as *const u8), smode);
        return (0 as u32);
    }
    spectral = { {
}
(((((((spectral_timer) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((2088 as u64)).wrapping_add(((((smode) as u64)).wrapping_mul((112 as u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut target_if_spectral) };
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral pointer is null.\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_timeout_handler\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock), ((b"target_if_spectral_scan_timeout_handler\0".as_ptr()) as *const u8));
    finite_scan = (((((((&raw mut (*(spectral)).finite_scan)) as *mut target_if_finite_spectral_scan_params)).wrapping_offset((smode) as isize))) as *mut target_if_finite_spectral_scan_params);
    (*(finite_scan)).finite_spectral_scan = ((0 as i32)) != 0;
    if (*(finite_scan)).is_scan_complete {
        qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
        return (0 as u32);
    }
    num_reports_received = (((*(finite_scan)).num_reports_requested).wrapping_sub((*(finite_scan)).num_reports_expected));
    (sptrl_event).event_id = (((54 as i32)) as u8);
    (compl_event).completion_status = (((1 as i32)) as u32);
    (compl_event).num_received_samples = num_reports_received;
    (sptrl_event).complete_event = compl_event;
    status = target_if_spectral_scan_complete_event(spectral, (((&raw mut (sptrl_event))) as *mut spectral_scan_event));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed spectral scan completion event\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_timeout_handler\0".as_ptr()) as *const u8));
    }
    (*(finite_scan)).is_scan_complete = ((1 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 3243
unsafe extern "C" fn target_if_spectral_init_scan_completion_timer(mut spectral: *mut target_if_spectral, mut smode: u32) -> u32 {
    let mut spectral_timer: *mut target_if_spectral_scan_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_scan_timer);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_init_scan_completion_timer\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_init_scan_completion_timer\0".as_ptr()) as *const u8), smode);
        return (((29 as i32)) as u32);
    }
    spectral_timer = (((((((&raw mut (*(spectral)).spectral_timer)) as *mut target_if_spectral_scan_timer)).wrapping_offset((smode) as isize))) as *mut target_if_spectral_scan_timer);
    (*(spectral_timer)).smode = smode;
    qdf_hrtimer_init((((&raw mut (*(spectral_timer)).scan_completion_timer)) as *mut __qdf_hrtimer_data_internal_t), Some(target_if_spectral_scan_timeout_handler), (((1 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    return (0 as u32);
}

// source line 3281
unsafe extern "C" fn target_if_spectral_deinit_scan_completion_timer(mut spectral: *mut target_if_spectral, mut smode: u32) {
    let mut spectral_timer: *mut target_if_spectral_scan_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_scan_timer);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_deinit_scan_completion_timer\0".as_ptr()) as *const u8));
        return;
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_deinit_scan_completion_timer\0".as_ptr()) as *const u8), smode);
        return;
    }
    spectral_timer = (((((((&raw mut (*(spectral)).spectral_timer)) as *mut target_if_spectral_scan_timer)).wrapping_offset((smode) as isize))) as *mut target_if_spectral_scan_timer);
    qdf_hrtimer_kill((((&raw mut (*(spectral_timer)).scan_completion_timer)) as *mut __qdf_hrtimer_data_internal_t));
}

// source line 3314
unsafe extern "C" fn target_if_spectral_scan_start_timer(mut spectral: *mut target_if_spectral, mut smode: u32, mut completion_timeout_us: u32) {
    let mut spectral_timer: *mut target_if_spectral_scan_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_scan_timer);
    if (!(!(spectral).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_start_timer\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_start_timer\0".as_ptr()) as *const u8), smode);
        return;
    }
    if (!((completion_timeout_us) != 0)) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Timer is not started as timeout value is set to 0\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_start_timer\0".as_ptr()) as *const u8));
        return;
    }
    spectral_timer = (((((((&raw mut (*(spectral)).spectral_timer)) as *mut target_if_spectral_scan_timer)).wrapping_offset((smode) as isize))) as *mut target_if_spectral_scan_timer);
    qdf_hrtimer_start((((&raw mut (*(spectral_timer)).scan_completion_timer)) as *mut __qdf_hrtimer_data_internal_t), qdf_ns_to_ktime(((((((completion_timeout_us) as i64)).wrapping_mul((1000 as i64)))) as u64)), (((1 as i32)) as u32));
}

// source line 3355
unsafe extern "C" fn target_if_spectral_scan_cancel_timer(mut spectral: *mut target_if_spectral, mut smode: u32) {
    let mut spectral_timer: *mut target_if_spectral_scan_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_scan_timer);
    if (!(!(spectral).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral LMAC object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_cancel_timer\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_cancel_timer\0".as_ptr()) as *const u8), smode);
        return;
    }
    spectral_timer = (((((((&raw mut (*(spectral)).spectral_timer)) as *mut target_if_spectral_scan_timer)).wrapping_offset((smode) as isize))) as *mut target_if_spectral_scan_timer);
    qdf_hrtimer_cancel((((&raw mut (*(spectral_timer)).scan_completion_timer)) as *mut __qdf_hrtimer_data_internal_t));
}

// source line 3384
unsafe extern "C" fn target_if_spectral_detach(mut spectral: *mut target_if_spectral) {
    let mut smode: u32 = (0 as u32);
    qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: spectral detach\0".as_ptr()) as *const u8), ((b"target_if_spectral_detach\0".as_ptr()) as *const u8));
    if !(spectral).is_null() {
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = smode; let __nv = (__old).wrapping_add(1); smode = __nv; __old }; }
                if !(((smode) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                qdf_spinlock_destroy((((&raw mut ((*((((&raw mut (*(spectral)).param_info)) as *mut target_if_spectral_param_state_info)).wrapping_offset((smode) as isize))).osps_lock)) as *mut qdf_spinlock));
                target_if_spectral_deinit_scan_completion_timer(spectral, smode);
            }
        }
        target_if_spectral_detach_simulation(spectral);
        qdf_spinlock_destroy((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
        qdf_spinlock_destroy((((&raw mut (*(spectral)).noise_pwr_reports_lock)) as *mut qdf_spinlock));
        qdf_spinlock_destroy((((&raw mut (*(spectral)).detector_list_lock)) as *mut qdf_spinlock));
        qdf_spinlock_destroy((((&raw mut (*(spectral)).session_report_info_lock)) as *mut qdf_spinlock));
        qdf_spinlock_destroy((((&raw mut (*(spectral)).session_det_map_lock)) as *mut qdf_spinlock));
        __qdf_mem_free(((spectral) as *mut core::ffi::c_void));
        spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    }
}

// source line 3434
unsafe extern "C" fn target_if_spectral_attach_simulation(mut spectral: *mut target_if_spectral) -> i32 {
    return (0 as i32);
}

// source line 3453
unsafe extern "C" fn target_if_spectral_len_adj_swar_init(mut swar: *mut spectral_fft_bin_len_adj_swar, mut rparams: *mut spectral_report_params, mut target_type: u32) {
    if ((((((((((((((((((((((((((target_type) == ((((24 as i32)) as u32)))) || (((target_type) == ((((33 as i32)) as u32)))))) || (((target_type) == ((((26 as i32)) as u32)))))) || (((target_type) == ((((30 as i32)) as u32)))))) || (((target_type) == ((((36 as i32)) as u32)))))) || (((target_type) == ((((29 as i32)) as u32)))))) || (((target_type) == ((((28 as i32)) as u32)))))) || (((target_type) == ((((27 as i32)) as u32)))))) || (((target_type) == ((((31 as i32)) as u32)))))) || (((target_type) == ((((34 as i32)) as u32)))))) || (((target_type) == ((((37 as i32)) as u32)))))) || (((target_type) == ((((40 as i32)) as u32)))))) || (((target_type) == ((((42 as i32)) as u32))))) {
        (*(swar)).fftbin_size_war = (((1 as i32)) as u32);
        (*(rparams)).hw_fft_bin_width = (((2 as i32)) as u8);
    } else {
        if ((((((target_type) == ((((20 as i32)) as u32)))) || (((target_type) == ((((25 as i32)) as u32)))))) || (((target_type) == ((((23 as i32)) as u32))))) {
            (*(swar)).fftbin_size_war = (((2 as i32)) as u32);
            (*(rparams)).hw_fft_bin_width = (((4 as i32)) as u8);
        } else {
            (*(swar)).fftbin_size_war = (0 as u32);
            (*(rparams)).hw_fft_bin_width = (((1 as i32)) as u8);
        }
    }
    if ((((((((((((((((((((((((((((((target_type) == ((((20 as i32)) as u32)))) || (((target_type) == ((((24 as i32)) as u32)))))) || (((target_type) == ((((33 as i32)) as u32)))))) || (((target_type) == ((((25 as i32)) as u32)))))) || (((target_type) == ((((30 as i32)) as u32)))))) || (((target_type) == ((((36 as i32)) as u32)))))) || (((target_type) == ((((39 as i32)) as u32)))))) || (((target_type) == ((((35 as i32)) as u32)))))) || (((target_type) == ((((29 as i32)) as u32)))))) || (((target_type) == ((((26 as i32)) as u32)))))) || (((target_type) == ((((27 as i32)) as u32)))))) || (((target_type) == ((((32 as i32)) as u32)))))) || (((target_type) == ((((31 as i32)) as u32)))))) || (((target_type) == ((((34 as i32)) as u32)))))) || (((target_type) == ((((37 as i32)) as u32))))) {
        (*(swar)).inband_fftbin_size_adj = (((1 as i32)) as u8);
        (*(swar)).null_fftbin_adj = (((1 as i32)) as u8);
    } else {
        (*(swar)).inband_fftbin_size_adj = (0 as u8);
        (*(swar)).null_fftbin_adj = (0 as u8);
    }
    if ((target_type) == ((((24 as i32)) as u32))) {
        (*(swar)).packmode_fftbin_size_adj = (((1 as i32)) as u8);
    } else {
        (*(swar)).packmode_fftbin_size_adj = (0 as u8);
    }
}

// source line 3523
unsafe extern "C" fn target_if_spectral_report_params_init(mut rparams: *mut spectral_report_params, mut target_type: u32) {
    let mut smode: u32 = 0 as u32;
    if ((((((((((((((((((((((((((((target_type) == ((((26 as i32)) as u32)))) || (((target_type) == ((((30 as i32)) as u32)))))) || (((target_type) == ((((36 as i32)) as u32)))))) || (((target_type) == ((((39 as i32)) as u32)))))) || (((target_type) == ((((29 as i32)) as u32)))))) || (((target_type) == ((((28 as i32)) as u32)))))) || (((target_type) == ((((27 as i32)) as u32)))))) || (((target_type) == ((((35 as i32)) as u32)))))) || (((target_type) == ((((32 as i32)) as u32)))))) || (((target_type) == ((((31 as i32)) as u32)))))) || (((target_type) == ((((34 as i32)) as u32)))))) || (((target_type) == ((((37 as i32)) as u32)))))) || (((target_type) == ((((40 as i32)) as u32)))))) || (((target_type) == ((((42 as i32)) as u32))))) {
        (*(rparams)).version = (((1 as i32)) as u32);
        (*(rparams)).num_spectral_detectors = (((2 as i32)) as u8);
        smode = (0 as u32);
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = smode; let __nv = (__old).wrapping_add(1); smode = __nv; __old }; }
                if !(((smode) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(rparams)).fragmentation_160)) as *mut bool)).wrapping_offset((smode) as isize)) = ((0 as i32)) != 0;
            }
        }
    } else {
        (*(rparams)).version = (0 as u32);
        (*(rparams)).num_spectral_detectors = (((3 as i32)) as u8);
        smode = (0 as u32);
        {
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = smode; let __nv = (__old).wrapping_add(1); smode = __nv; __old }; }
                if !(((smode) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                (*((((&raw mut (*(rparams)).fragmentation_160)) as *mut bool)).wrapping_offset((smode) as isize)) = ((1 as i32)) != 0;
            }
        }
    }
    match (((*(rparams)).version) as i128) {
        0 => '__kf_sw_3: {
            (*(rparams)).ssummary_padding_bytes = (0 as u8);
            (*(rparams)).fft_report_hdr_len = (((16 as i32)) as u8);
            break '__kf_sw_3;
        },
        1 => '__kf_sw_3: {
            (*(rparams)).ssummary_padding_bytes = (((16 as i32)) as u8);
            (*(rparams)).fft_report_hdr_len = (((24 as i32)) as u8);
            break '__kf_sw_3;
        },
        _ => {}
    }
    (*((((&raw mut (*(rparams)).detid_mode_table)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    if ((((((((((((((((((target_type) == ((((26 as i32)) as u32)))) || (((target_type) == ((((30 as i32)) as u32)))))) || (((target_type) == ((((32 as i32)) as u32)))))) || (((target_type) == ((((39 as i32)) as u32)))))) || (((target_type) == ((((36 as i32)) as u32)))))) || (((target_type) == ((((27 as i32)) as u32)))))) || (((target_type) == ((((31 as i32)) as u32)))))) || (((target_type) == ((((34 as i32)) as u32)))))) || (((target_type) == ((((37 as i32)) as u32))))) {
        (*((((&raw mut (*(rparams)).detid_mode_table)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
        (*((((&raw mut (*(rparams)).detid_mode_table)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((255 as i32)) as u32);
    } else {
        if ((target_type) == ((((35 as i32)) as u32))) {
            (*((((&raw mut (*(rparams)).detid_mode_table)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u32);
            (*((((&raw mut (*(rparams)).detid_mode_table)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((255 as i32)) as u32);
        } else {
            (*((((&raw mut (*(rparams)).detid_mode_table)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
            (*((((&raw mut (*(rparams)).detid_mode_table)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((1 as i32)) as u32);
        }
    }
}

// source line 3615
unsafe extern "C" fn target_if_spectral_timestamp_war_init(mut twar: *mut spectral_timestamp_war) {
    let mut smode: u32 = (0 as u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = smode; let __nv = (__old).wrapping_add(1); smode = __nv; __old }; }
            if !(((smode) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(twar)).last_fft_timestamp)) as *mut u32)).wrapping_offset((smode) as isize)) = (0 as u32);
            (*((((&raw mut (*(twar)).timestamp_war_offset)) as *mut u32)).wrapping_offset((smode) as isize)) = (0 as u32);
        }
    }
    (*(twar)).target_reset_count = (0 as u64);
}

// source line 3907
unsafe extern "C" fn target_if_spectral_detector_list_init(mut spectral: *mut target_if_spectral) -> u32 {
    return (0 as u32);
}

// source line 3924
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pdev_spectral_init(mut pdev: *mut wlan_objmgr_pdev) -> *mut core::ffi::c_void {
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut target_type: u32 = 0 as u32;
    let mut target_revision: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tgt_tx_ops: *mut wlan_lmac_if_target_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_target_tx_ops);
    let mut smode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    '__lbl_fail: {
        p_sops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
        spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
        smode = (0 as u32);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL: pdev is NULL!\0".as_ptr()) as *const u8), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        spectral = ((__qdf_mem_malloc((2312u64), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8), (((3941 as i32)) as u32))) as *mut target_if_spectral);
        if (!(!(spectral).is_null())) {
            return ((spectral) as *mut core::ffi::c_void);
        }
        qdf_mem_zero(((spectral) as *mut core::ffi::c_void), (((2312u64)) as u32));
        (*(spectral)).pdev_obj = pdev;
        (*((((&raw mut (*(spectral)).vdev_id)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((255 as i32)) as u8);
        (*((((&raw mut (*(spectral)).vdev_id)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
        psoc = wlan_pdev_get_psoc(pdev);
        tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
        if (!(!(tx_ops).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8));
            __qdf_mem_free(((spectral) as *mut core::ffi::c_void));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        tgt_tx_ops = (((&raw mut (*(tx_ops)).target_tx_ops)) as *mut wlan_lmac_if_target_tx_ops);
        if ((*(tgt_tx_ops)).tgt_get_tgt_type).is_some() {
            target_type = (((*(tgt_tx_ops)).tgt_get_tgt_type).unwrap_unchecked())(psoc);
        } else {
            __qdf_mem_free(((spectral) as *mut core::ffi::c_void));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        if ((*(tgt_tx_ops)).tgt_get_tgt_revision).is_some() {
            target_revision = (((*(tgt_tx_ops)).tgt_get_tgt_revision).unwrap_unchecked())(psoc);
        } else {
            __qdf_mem_free(((spectral) as *mut core::ffi::c_void));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        target_if_spectral_init_dummy_function_table(spectral);
        p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
        if ((((*(p_sops)).get_capability).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (0 as u32))) != 0 {
            qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: HAL_CAP_PHYDIAG : Capable\0".as_ptr()) as *const u8), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8));
        }
        if ((((*(p_sops)).get_capability).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (((1 as i32)) as u32))) != 0 {
            qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: HAL_CAP_RADAR   : Capable\0".as_ptr()) as *const u8), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8));
        }
        if ((((*(p_sops)).get_capability).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (((2 as i32)) as u32))) != 0 {
            qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: HAL_CAP_SPECTRAL_SCAN : Capable\0".as_ptr()) as *const u8), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8));
        }
        qdf_spinlock_create((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8), (3994 as i32));
        qdf_spinlock_create((((&raw mut (*(spectral)).noise_pwr_reports_lock)) as *mut qdf_spinlock), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8), (3995 as i32));
        target_if_spectral_clear_stats(spectral);
        if ((((((((((((((((((((((((((((((((((((((target_type) == ((((20 as i32)) as u32)))) || (((target_type) == ((((24 as i32)) as u32)))))) || (((target_type) == ((((33 as i32)) as u32)))))) || (((target_type) == ((((35 as i32)) as u32)))))) || (((target_type) == ((((25 as i32)) as u32)))))) || (((target_type) == ((((29 as i32)) as u32)))))) || (((target_type) == ((((23 as i32)) as u32)))))) || (((target_type) == ((((30 as i32)) as u32)))))) || (((target_type) == ((((36 as i32)) as u32)))))) || (((target_type) == ((((39 as i32)) as u32)))))) || (((target_type) == ((((27 as i32)) as u32)))))) || (((target_type) == ((((26 as i32)) as u32)))))) || (((target_type) == ((((28 as i32)) as u32)))))) || (((target_type) == ((((32 as i32)) as u32)))))) || (((target_type) == ((((31 as i32)) as u32)))))) || (((target_type) == ((((34 as i32)) as u32)))))) || (((target_type) == ((((37 as i32)) as u32)))))) || (((target_type) == ((((40 as i32)) as u32)))))) || (((target_type) == ((((42 as i32)) as u32))))) {
            (*(spectral)).direct_dma_support = ((1 as i32)) != 0;
        }
        target_if_spectral_report_params_init((((&raw mut (*(spectral)).rparams)) as *mut spectral_report_params), target_type);
        target_if_spectral_len_adj_swar_init((((&raw mut (*(spectral)).len_adj_swar)) as *mut spectral_fft_bin_len_adj_swar), (((&raw mut (*(spectral)).rparams)) as *mut spectral_report_params), target_type);
        if ((((((((((((((((((((((((((((((((((((((((target_type) == ((((20 as i32)) as u32)))) || (((target_type) == ((((24 as i32)) as u32)))))) || (((target_type) == ((((33 as i32)) as u32)))))) || (((target_type) == ((((25 as i32)) as u32)))))) || (((target_type) == ((((29 as i32)) as u32)))))) || (((target_type) == ((((35 as i32)) as u32)))))) || (((target_type) == ((((30 as i32)) as u32)))))) || (((target_type) == ((((36 as i32)) as u32)))))) || (((target_type) == ((((39 as i32)) as u32)))))) || (((target_type) == ((((26 as i32)) as u32)))))) || (((target_type) == ((((21 as i32)) as u32)))))) || (((target_type) == ((((23 as i32)) as u32)))))) || (((target_type) == ((((27 as i32)) as u32)))))) || (((target_type) == ((((32 as i32)) as u32)))))) || (((target_type) == ((((28 as i32)) as u32)))))) || (((target_type) == ((((31 as i32)) as u32)))))) || (((target_type) == ((((34 as i32)) as u32)))))) || (((target_type) == ((((37 as i32)) as u32)))))) || (((target_type) == ((((40 as i32)) as u32)))))) || (((target_type) == ((((42 as i32)) as u32))))) {
            (*(spectral)).spectral_gen = (((2 as i32)) as u32);
            (*(spectral)).hdr_sig_exp = (((250 as i32)) as u8);
            (*(spectral)).tag_sscan_summary_exp = (((2 as i32)) as u8);
            (*(spectral)).tag_sscan_fft_exp = (((3 as i32)) as u8);
            (*(spectral)).tlvhdr_size = (((4 as i32)) as u8);
        } else {
            (*(spectral)).spectral_gen = (((1 as i32)) as u32);
            (*(spectral)).hdr_sig_exp = (((187 as i32)) as u8);
            (*(spectral)).tag_sscan_summary_exp = (((249 as i32)) as u8);
            (*(spectral)).tag_sscan_fft_exp = (((251 as i32)) as u8);
            (*(spectral)).tlvhdr_size = (((4u64)) as u8);
        }
        status = target_if_init_spectral_param_min_max(spectral, (*(spectral)).spectral_gen, target_type);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize parameter min max values\0".as_ptr()) as *const u8), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        target_if_init_spectral_param_properties(spectral);
        if ((target_if_init_spectral_capability(spectral, target_type)) != ((0 as u32))) {
            __qdf_mem_free(((spectral) as *mut core::ffi::c_void));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        if ((target_if_spectral_attach_simulation(spectral)) < ((0 as i32))) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        target_if_init_spectral_ops(spectral);
        target_if_spectral_timestamp_war_init((((&raw mut (*(spectral)).timestamp_war)) as *mut spectral_timestamp_war));
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = smode; let __nv = (__old).wrapping_add(1); smode = __nv; __old }; }
                if !(((smode) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(spectral)).params_valid)) as *mut bool)).wrapping_offset((smode) as isize)) = ((0 as i32)) != 0;
                qdf_spinlock_create((((&raw mut ((*((((&raw mut (*(spectral)).param_info)) as *mut target_if_spectral_param_state_info)).wrapping_offset((smode) as isize))).osps_lock)) as *mut qdf_spinlock), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8), (4084 as i32));
                (((*((((&raw mut (*(spectral)).param_info)) as *mut target_if_spectral_param_state_info)).wrapping_offset((smode) as isize))).osps_cache).osc_is_valid = (0 as u8);
            }
        }
        target_if_spectral_register_funcs(spectral, (((&raw mut (spectral_ops))) as *mut target_if_spectral_ops));
        if ((target_if_spectral_check_hw_capability(spectral)) == ((0 as i32))) {
            break '__lbl_fail;
        } else {
            (*(spectral)).is_160_format = ((0 as i32)) != 0;
            (*(spectral)).is_lb_edge_extrabins_format = ((0 as i32)) != 0;
            (*(spectral)).is_rb_edge_extrabins_format = ((0 as i32)) != 0;
            if ((((target_type) == ((((15 as i32)) as u32)))) || (((target_type) == ((((17 as i32)) as u32))))) {
                (*(spectral)).is_160_format = ((1 as i32)) != 0;
                (*(spectral)).is_lb_edge_extrabins_format = ((1 as i32)) != 0;
                (*(spectral)).is_rb_edge_extrabins_format = ((1 as i32)) != 0;
            } else {
                if ((((target_type) == ((((9 as i32)) as u32)))) && (((target_revision) == ((((1 as i32)) as u32))))) {
                    (*(spectral)).is_rb_edge_extrabins_format = ((1 as i32)) != 0;
                }
            }
            if ((((target_type) == ((((15 as i32)) as u32)))) || (((target_type) == ((((17 as i32)) as u32))))) {
                (*(spectral)).is_sec80_rssi_war_required = ((1 as i32)) != 0;
            }
            (*(spectral)).use_bcast = ((0 as i32)) != 0;
            if (((*(spectral)).spectral_gen) == ((((2 as i32)) as u32))) {
                init_160mhz_delivery_state_machine(spectral);
            }
        }
        smode = (0 as u32);
        {
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = smode; let __nv = (__old).wrapping_add(1); smode = __nv; __old }; }
                if !(((smode) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                status = target_if_spectral_init_scan_completion_timer(spectral, smode);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to init timer for scan mode : %u\0".as_ptr()) as *const u8), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8), smode);
                    break '__lbl_fail;
                }
            }
        }
        qdf_spinlock_create((((&raw mut (*(spectral)).detector_list_lock)) as *mut qdf_spinlock), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8), (4131 as i32));
        qdf_spinlock_create((((&raw mut (*(spectral)).session_report_info_lock)) as *mut qdf_spinlock), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8), (4132 as i32));
        qdf_spinlock_create((((&raw mut (*(spectral)).session_det_map_lock)) as *mut qdf_spinlock), ((b"target_if_pdev_spectral_init\0".as_ptr()) as *const u8), (4133 as i32));
        return ((spectral) as *mut core::ffi::c_void);
    } // label: fail
    target_if_spectral_detach(spectral);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 4152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_pdev_spectral_deinit(mut pdev: *mut wlan_objmgr_pdev) {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL : Module doesn't exist\0".as_ptr()) as *const u8), ((b"target_if_pdev_spectral_deinit\0".as_ptr()) as *const u8));
        return;
    }
    target_if_spectral_detach(spectral);
    return;
}

// source line 4177
unsafe extern "C" fn target_if_psoc_spectral_deinit(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_spectral: *mut target_if_psoc_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_psoc_spectral);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_psoc_spectral_deinit\0".as_ptr()) as *const u8));
        return;
    }
    psoc_spectral = get_target_if_spectral_handle_from_psoc(psoc);
    if (!(!(psoc_spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral target_if psoc object is null\0".as_ptr()) as *const u8), ((b"target_if_psoc_spectral_deinit\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_mem_free(((psoc_spectral) as *mut core::ffi::c_void));
}

// source line 4207
unsafe extern "C" fn target_if_psoc_spectral_init(mut psoc: *mut wlan_objmgr_psoc) -> *mut core::ffi::c_void {
    let mut psoc_spectral: *mut target_if_psoc_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_psoc_spectral);
    '__lbl_fail: {
        psoc_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_psoc_spectral);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_psoc_spectral_init\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        psoc_spectral = ((__qdf_mem_malloc((112u64), ((b"target_if_psoc_spectral_init\0".as_ptr()) as *const u8), (((4217 as i32)) as u32))) as *mut target_if_psoc_spectral);
        if (!(!(psoc_spectral).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral lmac psoc object allocation failed\0".as_ptr()) as *const u8), ((b"target_if_psoc_spectral_init\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        (*(psoc_spectral)).psoc_obj = psoc;
        return ((psoc_spectral) as *mut core::ffi::c_void);
    } // label: fail
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 4243
unsafe extern "C" fn target_if_is_center_freq_of_any_chan(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq: u32, mut is_valid: *mut bool) -> u32 {
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut i: i32 = 0 as i32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is null\0".as_ptr()) as *const u8), ((b"target_if_is_center_freq_of_any_chan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(is_valid).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: is valid argument is null\0".as_ptr()) as *const u8), ((b"target_if_is_center_freq_of_any_chan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cur_chan_list = ((__qdf_mem_malloc((3672 as u64), ((b"target_if_is_center_freq_of_any_chan\0".as_ptr()) as *const u8), (((4260 as i32)) as u32))) as *mut regulatory_channel);
    if (!(!(cur_chan_list).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_reg_get_current_chan_list(pdev, cur_chan_list)) != ((0 as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get cur_chan list\0".as_ptr()) as *const u8), ((b"target_if_is_center_freq_of_any_chan\0".as_ptr()) as *const u8));
        __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    (*(is_valid)) = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((102 as i32)))) { break '__kf_loop_1; }
            let mut flags: u32 = 0 as u32;
            let mut center_freq: u32 = 0 as u32;
            flags = ((*(cur_chan_list).wrapping_offset((i) as isize))).chan_flags;
            center_freq = ((*(cur_chan_list).wrapping_offset((i) as isize))).center_freq;
            if (((!((((((flags) as u64)) & ((1 as u64)))) != 0))) && (((center_freq) == (chan_freq)))) {
                (*(is_valid)) = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 4304
unsafe extern "C" fn target_if_calculate_center_freq(mut spectral: *mut target_if_spectral, mut ch_width: *mut u32, mut chan_freq: u16, mut center_freq: *mut u16) -> u32 {
    let mut agile_ch_width: u32 = 0 as u32;
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral target if object is null\0".as_ptr()) as *const u8), ((b"target_if_calculate_center_freq\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(ch_width).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel width array is null\0".as_ptr()) as *const u8), ((b"target_if_calculate_center_freq\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    agile_ch_width = (*(ch_width).wrapping_offset(((1 as i32)) as isize));
    if (!(!(center_freq).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: center_freq argument is null\0".as_ptr()) as *const u8), ((b"target_if_calculate_center_freq\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((agile_ch_width) == ((0 as u32))) {
        (*(center_freq)) = chan_freq;
    } else {
        let mut start_freq: u16 = 0 as u16;
        let mut end_freq: u16 = 0 as u16;
        let mut bonded_chan_ptr: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
        let mut state: u32 = wlan_reg_get_5g_bonded_channel_and_state_for_pwrmode((*(spectral)).pdev_obj, chan_freq, agile_ch_width, (((&raw mut (bonded_chan_ptr))) as *mut *const bonded_channel_freq), (0 as i32), (0 as u16));
        if ((((state) == ((0 as u32)))) || (((state) == ((((4 as i32)) as u32))))) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel state is disable or invalid\0".as_ptr()) as *const u8), ((b"target_if_calculate_center_freq\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (!(!(bonded_chan_ptr).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bonded channel is not found\0".as_ptr()) as *const u8), ((b"target_if_calculate_center_freq\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        start_freq = (*(bonded_chan_ptr)).start_freq;
        end_freq = (*(bonded_chan_ptr)).end_freq;
        (*(center_freq)) = ((((((((start_freq) as i32)).wrapping_add(((end_freq) as i32)))) >> (((1 as i32)) as u32))) as u16);
    }
    return (0 as u32);
}

// source line 4368
unsafe extern "C" fn target_if_validate_center_freq(mut spectral: *mut target_if_spectral, mut ch_width: *mut u32, mut center_freq: u16, mut is_valid: *mut bool) -> u32 {
    let mut agile_ch_width: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral target if object is null\0".as_ptr()) as *const u8), ((b"target_if_validate_center_freq\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(ch_width).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel width array is null\0".as_ptr()) as *const u8), ((b"target_if_validate_center_freq\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    agile_ch_width = (*(ch_width).wrapping_offset(((1 as i32)) as isize));
    if (!(!(is_valid).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: is_valid argument is null\0".as_ptr()) as *const u8), ((b"target_if_validate_center_freq\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev = (*(spectral)).pdev_obj;
    if ((agile_ch_width) == ((0 as u32))) {
        status = target_if_is_center_freq_of_any_chan(pdev, ((center_freq) as u32), is_valid);
        if (((0 as u32)) != (status)) {
            return (((16 as i32)) as u32);
        }
    } else {
        let mut start_freq: u16 = 0 as u16;
        let mut end_freq: u16 = 0 as u16;
        let mut bonded_chan_ptr: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
        let mut is_chan: bool = false;
        status = target_if_is_center_freq_of_any_chan(pdev, ((((((center_freq) as i32)).wrapping_add((10 as i32)))) as u32), (((&raw mut (is_chan))) as *mut bool));
        if (((0 as u32)) != (status)) {
            return (((16 as i32)) as u32);
        }
        if is_chan {
            let mut calulated_center_freq: u32 = 0 as u32;
            let mut st: u32 = wlan_reg_get_5g_bonded_channel_and_state_for_pwrmode(pdev, ((((((center_freq) as i32)).wrapping_add((10 as i32)))) as u16), agile_ch_width, (((&raw mut (bonded_chan_ptr))) as *mut *const bonded_channel_freq), (0 as i32), (0 as u16));
            if ((((st) == ((0 as u32)))) || (((st) == ((((4 as i32)) as u32))))) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel state disable/invalid\0".as_ptr()) as *const u8), ((b"target_if_validate_center_freq\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            if (!(!(bonded_chan_ptr).is_null())) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bonded channel is not found\0".as_ptr()) as *const u8), ((b"target_if_validate_center_freq\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            start_freq = (*(bonded_chan_ptr)).start_freq;
            end_freq = (*(bonded_chan_ptr)).end_freq;
            calulated_center_freq = ((((((((start_freq) as i32)).wrapping_add(((end_freq) as i32)))) >> (((1 as i32)) as u32))) as u32);
            (*(is_valid)) = ((((center_freq) as u32)) == (calulated_center_freq));
        } else {
            (*(is_valid)) = ((0 as i32)) != 0;
        }
    }
    return (0 as u32);
}

// source line 4459
unsafe extern "C" fn target_if_is_agile_span_overlap_with_operating_span(mut spectral: *mut target_if_spectral, mut ch_width: *mut u32, mut center_freq: *mut spectral_config_frequency, mut is_overlapping: *mut bool) -> u32 {
    let mut op_ch_width: u32 = 0 as u32;
    let mut agile_ch_width: u32 = 0 as u32;
    let mut bonded_chan_ptr: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut chan_freq: i16 = 0 as i16;
    let mut op_start_freq: u32 = 0 as u32;
    let mut op_end_freq: u32 = 0 as u32;
    let mut agile_start_freq: u32 = 0 as u32;
    let mut agile_end_freq: u32 = 0 as u32;
    let mut cfreq2: i16 = 0 as i16;
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral object is NULL\0".as_ptr()) as *const u8), ((b"target_if_is_agile_span_overlap_with_operating_span\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev = (*(spectral)).pdev_obj;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is NULL\0".as_ptr()) as *const u8), ((b"target_if_is_agile_span_overlap_with_operating_span\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(ch_width).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel width array is null\0".as_ptr()) as *const u8), ((b"target_if_is_agile_span_overlap_with_operating_span\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    op_ch_width = (*(ch_width).wrapping_offset(((0 as i32)) as isize));
    if ((op_ch_width) == ((((8 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel width\0".as_ptr()) as *const u8), ((b"target_if_is_agile_span_overlap_with_operating_span\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    agile_ch_width = (*(ch_width).wrapping_offset(((1 as i32)) as isize));
    if ((agile_ch_width) == ((((8 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel width\0".as_ptr()) as *const u8), ((b"target_if_is_agile_span_overlap_with_operating_span\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(is_overlapping).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Argument(is_overlapping) is NULL\0".as_ptr()) as *const u8), ((b"target_if_is_agile_span_overlap_with_operating_span\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(is_overlapping)) = ((0 as i32)) != 0;
    vdev = target_if_spectral_get_vdev(spectral, (((1 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"target_if_is_agile_span_overlap_with_operating_span\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    chan_freq = target_if_vdev_get_chan_freq(vdev);
    cfreq2 = target_if_vdev_get_chan_freq_seg2(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
    if ((((cfreq2) as i32)) < ((0 as i32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfreq2 is invalid\0".as_ptr()) as *const u8), ((b"target_if_is_agile_span_overlap_with_operating_span\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((op_ch_width) == ((0 as u32))) {
        op_start_freq = ((((((chan_freq) as i32)).wrapping_sub((10 as i32)))) as u32);
        op_end_freq = ((((((chan_freq) as i32)).wrapping_add((10 as i32)))) as u32);
    } else {
        let mut state: u32 = wlan_reg_get_5g_bonded_channel_and_state_for_pwrmode(pdev, ((chan_freq) as u16), op_ch_width, (((&raw mut (bonded_chan_ptr))) as *mut *const bonded_channel_freq), (0 as i32), (0 as u16));
        if ((((state) == ((0 as u32)))) || (((state) == ((((4 as i32)) as u32))))) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel state is disable or invalid\0".as_ptr()) as *const u8), ((b"target_if_is_agile_span_overlap_with_operating_span\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (!(!(bonded_chan_ptr).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bonded channel is not found\0".as_ptr()) as *const u8), ((b"target_if_is_agile_span_overlap_with_operating_span\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        op_start_freq = (((((((*(bonded_chan_ptr)).start_freq) as i32)).wrapping_sub((10 as i32)))) as u32);
        op_end_freq = (((((((*(bonded_chan_ptr)).end_freq) as i32)).wrapping_sub((10 as i32)))) as u32);
    }
    if ((agile_ch_width) == ((((4 as i32)) as u32))) {
        agile_start_freq = (((*(center_freq)).cfreq1).wrapping_sub((((40 as i32)) as u32)));
        agile_end_freq = (((*(center_freq)).cfreq1).wrapping_add((((40 as i32)) as u32)));
        if ((((agile_end_freq) > (op_start_freq))) && (((op_end_freq) > (agile_start_freq)))) {
            (*(is_overlapping)) = ((1 as i32)) != 0;
        }
        agile_start_freq = (((*(center_freq)).cfreq2).wrapping_sub((((40 as i32)) as u32)));
        agile_end_freq = (((*(center_freq)).cfreq2).wrapping_add((((40 as i32)) as u32)));
        if ((((agile_end_freq) > (op_start_freq))) && (((op_end_freq) > (agile_start_freq)))) {
            (*(is_overlapping)) = ((1 as i32)) != 0;
        }
    } else {
        agile_start_freq = (((*(center_freq)).cfreq1).wrapping_sub(((((((wlan_reg_get_bw_value(agile_ch_width)) as i32)) >> (((1 as i32)) as u32))) as u32)));
        agile_end_freq = (((*(center_freq)).cfreq1).wrapping_add(((((((wlan_reg_get_bw_value(agile_ch_width)) as i32)) >> (((1 as i32)) as u32))) as u32)));
        if ((((agile_end_freq) > (op_start_freq))) && (((op_end_freq) > (agile_start_freq)))) {
            (*(is_overlapping)) = ((1 as i32)) != 0;
        }
    }
    if ((op_ch_width) == ((((4 as i32)) as u32))) {
        let mut sec80_start_feq: u32 = 0 as u32;
        let mut sec80_end_freq: u32 = 0 as u32;
        sec80_start_feq = ((((((cfreq2) as i32)).wrapping_sub((40 as i32)))) as u32);
        sec80_end_freq = ((((((cfreq2) as i32)).wrapping_add((40 as i32)))) as u32);
        if ((agile_ch_width) == ((((4 as i32)) as u32))) {
            agile_start_freq = (((*(center_freq)).cfreq1).wrapping_sub((((40 as i32)) as u32)));
            agile_end_freq = (((*(center_freq)).cfreq1).wrapping_add((((40 as i32)) as u32)));
            if ((((agile_end_freq) > (sec80_start_feq))) && (((sec80_end_freq) > (agile_start_freq)))) {
                (*(is_overlapping)) = ((1 as i32)) != 0;
            }
            agile_start_freq = (((*(center_freq)).cfreq2).wrapping_sub((((40 as i32)) as u32)));
            agile_end_freq = (((*(center_freq)).cfreq2).wrapping_add((((40 as i32)) as u32)));
            if ((((agile_end_freq) > (sec80_start_feq))) && (((sec80_end_freq) > (agile_start_freq)))) {
                (*(is_overlapping)) = ((1 as i32)) != 0;
            }
        } else {
            agile_start_freq = (((*(center_freq)).cfreq1).wrapping_sub(((((((wlan_reg_get_bw_value(agile_ch_width)) as i32)) >> (((1 as i32)) as u32))) as u32)));
            agile_end_freq = (((*(center_freq)).cfreq1).wrapping_add(((((((wlan_reg_get_bw_value(agile_ch_width)) as i32)) >> (((1 as i32)) as u32))) as u32)));
            if ((((agile_end_freq) > (sec80_start_feq))) && (((sec80_end_freq) > (agile_start_freq)))) {
                (*(is_overlapping)) = ((1 as i32)) != 0;
            }
        }
    }
    return (0 as u32);
}

// source line 4616
unsafe extern "C" fn target_if_spectral_populate_chwidth(mut spectral: *mut target_if_spectral, mut ch_width: *mut u32, mut is_80_80_agile: bool) -> u32 {
    let mut smode: u32 = 0 as u32;
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral variable is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_populate_chwidth\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    smode = (0 as u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = smode; let __nv = (__old).wrapping_add(1); smode = __nv; __nv }; }
            if !(((smode) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            if (*((((&raw mut (*(spectral)).sscan_width_configured)) as *mut bool)).wrapping_offset((smode) as isize)) {
                (*(ch_width).wrapping_offset((smode) as isize)) = ((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_bandwidth) as u32);
            } else {
                (*(ch_width).wrapping_offset((smode) as isize)) = get_default_sscan_bw(spectral, smode, is_80_80_agile);
                if (((*(ch_width).wrapping_offset((smode) as isize))) >= ((((8 as i32)) as u32))) {
                    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sscan BW %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_populate_chwidth\0".as_ptr()) as *const u8), (*(ch_width).wrapping_offset((smode) as isize)));
                    return (((16 as i32)) as u32);
                }
                ((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_bandwidth = (((*(ch_width).wrapping_offset((smode) as isize))) as u16);
            }
        }
    }
    return (0 as u32);
}

// source line 4662
unsafe extern "C" fn target_if_spectral_is_valid_80p80_freq(mut pdev: *mut wlan_objmgr_pdev, mut cfreq1: u32, mut cfreq2: u32, mut is_valid: *mut bool) -> u32 {
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut chan_state1: u32 = 0 as u32;
    let mut chan_state2: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut temp_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    if (!(!(is_valid).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Argument(is_valid) is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_is_valid_80p80_freq\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null.\0".as_ptr()) as *const u8), ((b"target_if_spectral_is_valid_80p80_freq\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null.\0".as_ptr()) as *const u8), ((b"target_if_spectral_is_valid_80p80_freq\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (wlan_psoc_nif_fw_ext_cap_get(psoc, (((1048576 as i32)) as u32))) != 0 {
        (*(is_valid)) = ((if ((((((((cfreq1) >= ((((5660 as i32)) as u32)))) && (((cfreq1) <= ((((5805 as i32)) as u32)))))) && (((cfreq2) >= ((((5660 as i32)) as u32)))))) && (((cfreq2) <= ((((5805 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0;
        return (0 as u32);
    }
    (ch_params).center_freq_seg1 = wlan_reg_freq_to_chan(pdev, cfreq2);
    (ch_params).mhz_freq_seg1 = cfreq2;
    (ch_params).ch_width = (((4 as i32)) as u32);
    wlan_reg_set_channel_params_for_pwrmode(pdev, ((cfreq1).wrapping_sub((((10 as i32)) as u32))), (0 as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
    if (((ch_params).ch_width) != ((((4 as i32)) as u32))) {
        (*(is_valid)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    if (((((ch_params).mhz_freq_seg0) != (cfreq1))) || ((((ch_params).mhz_freq_seg1) != (cfreq2)))) {
        (*(is_valid)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    (temp_params).ch_width = (((2 as i32)) as u32);
    chan_state1 = wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, (((ch_params).mhz_freq_seg0).wrapping_sub((((10 as i32)) as u32))), (((&raw mut (temp_params))) as *mut ch_params), (0 as i32));
    if ((((chan_state1) == ((0 as u32)))) || (((chan_state1) == ((((4 as i32)) as u32))))) {
        (*(is_valid)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    (temp_params).ch_width = (((2 as i32)) as u32);
    chan_state2 = wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, (((ch_params).mhz_freq_seg1).wrapping_sub((((10 as i32)) as u32))), (((&raw mut (temp_params))) as *mut ch_params), (0 as i32));
    if ((((chan_state2) == ((0 as u32)))) || (((chan_state2) == ((((4 as i32)) as u32))))) {
        (*(is_valid)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    if (({ let mut __x: i32 = (((((ch_params).mhz_freq_seg0).wrapping_sub((ch_params).mhz_freq_seg1))) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) <= ((80 as i32))) {
        (*(is_valid)) = ((0 as i32)) != 0;
        return (0 as u32);
    }
    (*(is_valid)) = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 4763
unsafe extern "C" fn _target_if_set_spectral_config(mut spectral: *mut target_if_spectral, mut param: *const spectral_cp_param, mut smode: u32, mut err: *mut u32) -> u32 {
    let mut params: spectral_config = core::mem::zeroed::<spectral_config>();
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    let mut sparams: *mut spectral_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_config);
    let mut status: u32 = 0 as u32;
    let mut is_overlapping: bool = false;
    let mut agile_cfreq: u16 = 0 as u16;
    let mut is_valid_chan: bool = false;
    let mut param_min_max: *mut spectral_param_min_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_param_min_max);
    let mut ch_width: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut m: u32 = 0 as u32;
    let mut center_freq: spectral_config_frequency = { let mut __init: spectral_config_frequency = core::mem::zeroed();
__init.cfreq1 = (0 as u32);
__init };
    let mut is_bw_supported: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut op_bw: u32 = 0 as u32;
    if (!(!(err).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error code argument is null\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(err)) = (0 as u32);
    if (!(!(param).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parameter object is null\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral object is NULL\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    param_min_max = (((&raw mut (*(spectral)).param_min_max)) as *mut spectral_param_min_max);
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8), smode);
        (*(err)) = (((2 as i32)) as u32);
        return (((16 as i32)) as u32);
    }
    sparams = (((((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))) as *mut spectral_config);
    m = (0 as u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = m; let __nv = (__old).wrapping_add(1); m = __nv; __old }; }
            if !(((m) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (ch_width))) as *mut u32)).wrapping_offset((m) as isize)) = (((8 as i32)) as u32);
        }
    }
    if (!((*((((&raw mut (*(spectral)).params_valid)) as *mut bool)).wrapping_offset((smode) as isize)))) {
        target_if_spectral_info_read(spectral, smode, (((2 as i32)) as u32), (((((((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))) as *mut spectral_config)) as *mut core::ffi::c_void), (((80u64)) as i32));
        (*((((&raw mut (*(spectral)).params_valid)) as *mut bool)).wrapping_offset((smode) as isize)) = ((1 as i32)) != 0;
    }
    match (((*(param)).id) as i128) {
        0 => '__kf_sw_2: {
            (*(sparams)).ss_fft_period = (((*(param)).value) as u16);
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            (*(sparams)).ss_period = (((*(param)).value) as u16);
            if ((((((*(sparams)).ss_recapture) as i32)) != 0) && ((((((((*(sparams)).ss_period) as i32)) < ((52 as i32)))) || (((smode) == ((((1 as i32)) as u32))))))) {
                (*(sparams)).ss_recapture = (0 as u16);
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FFT recapture cannot be enabled due to scan period: %d us or spectral scan mode: %d\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8), (((*(sparams)).ss_period) as i32), smode);
            }
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            if ((*(param)).value) != 0 {
                if (((((((*(sparams)).ss_period) as i32)) >= ((52 as i32)))) && (((smode) == ((0 as u32))))) {
                    (*(sparams)).ss_recapture = (((1 as i32)) as u16);
                } else {
                    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FFT recapture cannot be enabled due to scan period: %d us or spectral scan mode: %d\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8), (((*(sparams)).ss_period) as i32), smode);
                    (*(sparams)).ss_recapture = (0 as u16);
                }
            } else {
                (*(sparams)).ss_recapture = (0 as u16);
            }
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            if (((*(param)).value) > ((((*(param_min_max)).scan_count_max) as u32))) {
                (*(err)) = (((3 as i32)) as u32);
                return (((16 as i32)) as u32);
            }
            (*(sparams)).ss_count = (((*(param)).value) as u16);
            break '__kf_sw_2;
        },
        4 => '__kf_sw_2: {
            (*(sparams)).ss_short_report = (((if (!((!(((*(param)).value) != 0)))) { (1 as i32) } else { (0 as i32) })) as u16);
            break '__kf_sw_2;
        },
        5 => '__kf_sw_2: {
            (*(sparams)).ss_spectral_pri = (((if (!((!(((*(param)).value) != 0)))) { (1 as i32) } else { (0 as i32) })) as u16);
            break '__kf_sw_2;
        },
        6 => '__kf_sw_2: {
            status = target_if_spectral_populate_chwidth(spectral, (((&raw mut (ch_width))) as *mut u32), (((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset(((1 as i32)) as isize))).ss_frequency).cfreq2) > ((0 as u32))));
            if (((0 as u32)) != (status)) {
                return (((16 as i32)) as u32);
            }
            if (((((*(param)).value) < ((((*(param_min_max)).fft_size_min) as u32)))) || ((((*(param)).value) > ((((*((((&raw mut (*(param_min_max)).fft_size_max)) as *mut u16)).wrapping_offset(((*((((&raw mut (ch_width))) as *mut u32)).wrapping_offset((smode) as isize))) as isize))) as u32))))) {
                (*(err)) = (((3 as i32)) as u32);
                return (((16 as i32)) as u32);
            }
            (*(sparams)).ss_fft_size = (((*(param)).value) as u16);
            break '__kf_sw_2;
        },
        7 => '__kf_sw_2: {
            (*(sparams)).ss_gc_ena = (((!((!(((*(param)).value) != 0))))) as u16);
            break '__kf_sw_2;
        },
        8 => '__kf_sw_2: {
            (*(sparams)).ss_restart_ena = (((!((!(((*(param)).value) != 0))))) as u16);
            break '__kf_sw_2;
        },
        9 => '__kf_sw_2: {
            (*(sparams)).ss_noise_floor_ref = (((*(param)).value) as u16);
            break '__kf_sw_2;
        },
        10 => '__kf_sw_2: {
            (*(sparams)).ss_init_delay = (((*(param)).value) as u16);
            break '__kf_sw_2;
        },
        11 => '__kf_sw_2: {
            (*(sparams)).ss_nb_tone_thr = (((*(param)).value) as u16);
            break '__kf_sw_2;
        },
        12 => '__kf_sw_2: {
            (*(sparams)).ss_str_bin_thr = (((*(param)).value) as u16);
            break '__kf_sw_2;
        },
        13 => '__kf_sw_2: {
            (*(sparams)).ss_wb_rpt_mode = (((!((!(((*(param)).value) != 0))))) as u16);
            break '__kf_sw_2;
        },
        14 => '__kf_sw_2: {
            (*(sparams)).ss_rssi_rpt_mode = (((!((!(((*(param)).value) != 0))))) as u16);
            break '__kf_sw_2;
        },
        15 => '__kf_sw_2: {
            (*(sparams)).ss_rssi_thr = (((*(param)).value) as u16);
            break '__kf_sw_2;
        },
        16 => '__kf_sw_2: {
            (*(sparams)).ss_pwr_format = (((!((!(((*(param)).value) != 0))))) as u16);
            break '__kf_sw_2;
        },
        17 => '__kf_sw_2: {
            if (((*(param)).value) > ((((3 as i32)) as u32))) {
                (*(err)) = (((3 as i32)) as u32);
                return (((16 as i32)) as u32);
            }
            (*(sparams)).ss_rpt_mode = (((*(param)).value) as u16);
            break '__kf_sw_2;
        },
        18 => '__kf_sw_2: {
            (*(sparams)).ss_bin_scale = (((*(param)).value) as u16);
            break '__kf_sw_2;
        },
        19 => '__kf_sw_2: {
            (*(sparams)).ss_dbm_adj = (((!((!(((*(param)).value) != 0))))) as u16);
            break '__kf_sw_2;
        },
        20 => '__kf_sw_2: {
            (*(sparams)).ss_chn_mask = (((*(param)).value) as u16);
            break '__kf_sw_2;
        },
        24 => '__kf_sw_2: {
            status = target_if_spectral_populate_chwidth(spectral, (((&raw mut (ch_width))) as *mut u32), ((core::ptr::read_unaligned(((&raw const (*((spectral_cp_param::__fld_ptr_freq(((param) as *mut spectral_cp_param))) as *const spectral_config_frequency)).cfreq2)) as *const u32)) > ((0 as u32))));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to populate channel width\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            if (((((*((((&raw mut (ch_width))) as *mut u32)).wrapping_offset((smode) as isize))) != ((((4 as i32)) as u32)))) && ((core::ptr::read_unaligned(((&raw const (*((spectral_cp_param::__fld_ptr_freq(((param) as *mut spectral_cp_param))) as *const spectral_config_frequency)).cfreq2)) as *const u32)) != 0)) {
                (*(err)) = (((3 as i32)) as u32);
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Non zero cfreq2 expected for 80p80 only\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            if (((((*((((&raw mut (ch_width))) as *mut u32)).wrapping_offset((smode) as isize))) == ((((4 as i32)) as u32)))) && ((!((core::ptr::read_unaligned(((&raw const (*((spectral_cp_param::__fld_ptr_freq(((param) as *mut spectral_cp_param))) as *const spectral_config_frequency)).cfreq2)) as *const u32)) != 0)))) {
                (*(err)) = (((3 as i32)) as u32);
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Non zero cfreq2 expected for 80p80\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            status = target_if_is_center_freq_of_any_chan((*(spectral)).pdev_obj, core::ptr::read_unaligned(((&raw const (*((spectral_cp_param::__fld_ptr_freq(((param) as *mut spectral_cp_param))) as *const spectral_config_frequency)).cfreq1)) as *const u32), (((&raw mut (is_valid_chan))) as *mut bool));
            if (((0 as u32)) != (status)) {
                return (((16 as i32)) as u32);
            }
            if is_valid_chan {
                status = target_if_calculate_center_freq(spectral, (((&raw mut (ch_width))) as *mut u32), ((core::ptr::read_unaligned(((&raw const (*((spectral_cp_param::__fld_ptr_freq(((param) as *mut spectral_cp_param))) as *const spectral_config_frequency)).cfreq1)) as *const u32)) as u16), (((&raw mut (agile_cfreq))) as *mut u16));
                if (((0 as u32)) != (status)) {
                    (*(err)) = (((3 as i32)) as u32);
                    return (((16 as i32)) as u32);
                }
            } else {
                let mut is_valid_agile_cfreq: bool = false;
                status = target_if_validate_center_freq(spectral, (((&raw mut (ch_width))) as *mut u32), ((core::ptr::read_unaligned(((&raw const (*((spectral_cp_param::__fld_ptr_freq(((param) as *mut spectral_cp_param))) as *const spectral_config_frequency)).cfreq1)) as *const u32)) as u16), (((&raw mut (is_valid_agile_cfreq))) as *mut bool));
                if (((0 as u32)) != (status)) {
                    return (((16 as i32)) as u32);
                }
                if (!(is_valid_agile_cfreq)) {
                    (*(err)) = (((3 as i32)) as u32);
                    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid agile center frequency\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
                agile_cfreq = ((core::ptr::read_unaligned(((&raw const (*((spectral_cp_param::__fld_ptr_freq(((param) as *mut spectral_cp_param))) as *const spectral_config_frequency)).cfreq1)) as *const u32)) as u16);
            }
            (center_freq).cfreq1 = ((agile_cfreq) as u32);
            if (((*((((&raw mut (ch_width))) as *mut u32)).wrapping_offset((smode) as isize))) == ((((4 as i32)) as u32))) {
                status = target_if_is_center_freq_of_any_chan((*(spectral)).pdev_obj, core::ptr::read_unaligned(((&raw const (*((spectral_cp_param::__fld_ptr_freq(((param) as *mut spectral_cp_param))) as *const spectral_config_frequency)).cfreq2)) as *const u32), (((&raw mut (is_valid_chan))) as *mut bool));
                if (((0 as u32)) != (status)) {
                    return (((16 as i32)) as u32);
                }
                if is_valid_chan {
                    status = target_if_calculate_center_freq(spectral, (((&raw mut (ch_width))) as *mut u32), ((core::ptr::read_unaligned(((&raw const (*((spectral_cp_param::__fld_ptr_freq(((param) as *mut spectral_cp_param))) as *const spectral_config_frequency)).cfreq2)) as *const u32)) as u16), (((&raw mut (agile_cfreq))) as *mut u16));
                    if (((0 as u32)) != (status)) {
                        (*(err)) = (((3 as i32)) as u32);
                        return (((16 as i32)) as u32);
                    }
                } else {
                    let mut is_valid_agile_cfreq: bool = false;
                    status = target_if_validate_center_freq(spectral, (((&raw mut (ch_width))) as *mut u32), ((core::ptr::read_unaligned(((&raw const (*((spectral_cp_param::__fld_ptr_freq(((param) as *mut spectral_cp_param))) as *const spectral_config_frequency)).cfreq2)) as *const u32)) as u16), (((&raw mut (is_valid_agile_cfreq))) as *mut bool));
                    if (((0 as u32)) != (status)) {
                        return (((16 as i32)) as u32);
                    }
                    if (!(is_valid_agile_cfreq)) {
                        (*(err)) = (((3 as i32)) as u32);
                        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid agile center frequency\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8));
                        return (((16 as i32)) as u32);
                    }
                    agile_cfreq = ((core::ptr::read_unaligned(((&raw const (*((spectral_cp_param::__fld_ptr_freq(((param) as *mut spectral_cp_param))) as *const spectral_config_frequency)).cfreq2)) as *const u32)) as u16);
                }
                (center_freq).cfreq2 = ((agile_cfreq) as u32);
            }
            status = target_if_is_agile_span_overlap_with_operating_span(spectral, (((&raw mut (ch_width))) as *mut u32), (((&raw mut (center_freq))) as *mut spectral_config_frequency), (((&raw mut (is_overlapping))) as *mut bool));
            if (((0 as u32)) != (status)) {
                return (((16 as i32)) as u32);
            }
            if is_overlapping {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Agile freq %u, %u overlaps with operating span\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8), (center_freq).cfreq1, (center_freq).cfreq2);
                (*(err)) = (((3 as i32)) as u32);
                return (((16 as i32)) as u32);
            }
            if (((*((((&raw mut (ch_width))) as *mut u32)).wrapping_offset((smode) as isize))) == ((((4 as i32)) as u32))) {
                let mut is_valid_80p80: bool = false;
                status = target_if_spectral_is_valid_80p80_freq((*(spectral)).pdev_obj, (center_freq).cfreq1, (center_freq).cfreq2, (((&raw mut (is_valid_80p80))) as *mut bool));
                if (((0 as u32)) != (status)) {
                    return status;
                }
                if (!(is_valid_80p80)) {
                    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Agile freq %u, %u is invalid 80+80 combination\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8), (center_freq).cfreq1, (center_freq).cfreq2);
                    (*(err)) = (((3 as i32)) as u32);
                    return (((16 as i32)) as u32);
                }
            }
            ((*(sparams)).ss_frequency).cfreq1 = (center_freq).cfreq1;
            ((*(sparams)).ss_frequency).cfreq2 = (center_freq).cfreq2;
            break '__kf_sw_2;
        },
        26 => '__kf_sw_2: {
            if (((*(param)).value) >= ((((8 as i32)) as u32))) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid sscan width: %u\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8), (*(param)).value);
                (*(err)) = (((3 as i32)) as u32);
                return (((16 as i32)) as u32);
            }
            vdev = target_if_spectral_get_vdev(spectral, smode);
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            op_bw = target_if_vdev_get_ch_width(vdev);
            wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
            status = target_if_is_sscan_bw_supported(spectral, smode, (*(param)).value, op_bw, (((&raw mut (is_bw_supported))) as *mut bool), (((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset(((1 as i32)) as isize))).ss_frequency).cfreq2) > ((0 as u32))));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to check if given sscan_bw is supported\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            if (!(is_bw_supported)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sscan bw(%u) is not supported for the current operating width(%u) and sscan mode(%u)\0".as_ptr()) as *const u8), ((b"_target_if_set_spectral_config\0".as_ptr()) as *const u8), (*(param)).value, op_bw, smode);
                (*(err)) = (((3 as i32)) as u32);
                return (((16 as i32)) as u32);
            }
            (*(sparams)).ss_bandwidth = (((*(param)).value) as u16);
            (*((((&raw mut (*(spectral)).sscan_width_configured)) as *mut bool)).wrapping_offset((smode) as isize)) = ((1 as i32)) != 0;
            break '__kf_sw_2;
        },
        27 => '__kf_sw_2: {
            (*(sparams)).ss_completion_timeout = (*(param)).value;
            break '__kf_sw_2;
        },
        _ => {}
    }
    (((*(p_sops)).configure_spectral).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), sparams, smode);
    (((*(p_sops)).get_spectral_config).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (((&raw mut (params))) as *mut spectral_config), smode);
    return (0 as u32);
}

// source line 5103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_set_spectral_config(mut pdev: *mut wlan_objmgr_pdev, mut param: *const spectral_cp_param, mut smode: u32, mut err: *mut u32) -> u32 {
    let mut mode: u32 = (0 as u32);
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut status: u32 = 0 as u32;
    if (!(!(err).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error code argument is null\0".as_ptr()) as *const u8), ((b"target_if_set_spectral_config\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(err)) = (0 as u32);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is NULL\0".as_ptr()) as *const u8), ((b"target_if_set_spectral_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral object is NULL\0".as_ptr()) as *const u8), ((b"target_if_set_spectral_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(param).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: parameter object is NULL\0".as_ptr()) as *const u8), ((b"target_if_set_spectral_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_set_spectral_config\0".as_ptr()) as *const u8), smode);
        (*(err)) = (((2 as i32)) as u32);
        return (((16 as i32)) as u32);
    }
    if (!(((*((((((((&raw mut (*(spectral)).properties)) as *mut [spectral_param_properties; 28])).wrapping_offset((smode) as isize))) as *mut spectral_param_properties)).wrapping_offset(((*(param)).id) as isize))).supported)) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral parameter(%u) unsupported for mode %u\0".as_ptr()) as *const u8), ((b"target_if_set_spectral_config\0".as_ptr()) as *const u8), (*(param)).id, smode);
        (*(err)) = (((1 as i32)) as u32);
        return (((16 as i32)) as u32);
    }
    if ((*((((((((&raw mut (*(spectral)).properties)) as *mut [spectral_param_properties; 28])).wrapping_offset((smode) as isize))) as *mut spectral_param_properties)).wrapping_offset(((*(param)).id) as isize))).common_all_modes {
        qdf_trace_msg((((86 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Setting Spectral parameter %u for all modes\0".as_ptr()) as *const u8), ((b"target_if_set_spectral_config\0".as_ptr()) as *const u8), (*(param)).id);
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mode; let __nv = (__old).wrapping_add(1); mode = __nv; __old }; }
                if !(((mode) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                status = _target_if_set_spectral_config(spectral, param, mode, err);
                if (((0 as u32)) != (status)) {
                    return (((16 as i32)) as u32);
                }
            }
        }
        return (0 as u32);
    }
    return _target_if_set_spectral_config(spectral, param, smode, err);
}

// source line 5170
unsafe extern "C" fn target_if_get_fft_bin_count(mut fft_len: i32) -> i32 {
    let mut bin_count: i32 = (0 as i32);
    match ((fft_len) as i128) {
        5 => '__kf_sw_1: {
            bin_count = (16 as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            bin_count = (32 as i32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            bin_count = (64 as i32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            bin_count = (128 as i32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            bin_count = (256 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return bin_count;
}

// source line 5209
unsafe extern "C" fn target_if_init_upper_lower_flags(mut spectral: *mut target_if_spectral, mut smode: u32) {
    let mut current_channel: i32 = (0 as i32);
    let mut ext_channel: i32 = (0 as i32);
    let mut p_sops: *mut target_if_spectral_ops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_init_upper_lower_flags\0".as_ptr()) as *const u8), smode);
        return;
    }
    current_channel = (((((*(p_sops)).get_current_channel).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), smode)) as i32);
    ext_channel = (((((*(p_sops)).get_extension_channel).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), smode)) as i32);
    if ((((current_channel) == ((0 as i32)))) || (((ext_channel) == ((0 as i32))))) {
        return;
    }
    if (target_if_spectral::__bf_get_sc_spectral_20_40_mode(((spectral) as *const target_if_spectral))) != 0 {
        if ((ext_channel) < (current_channel)) {
            (*(spectral)).lower_is_extension = (1 as i32);
            (*(spectral)).upper_is_control = (1 as i32);
            (*(spectral)).lower_is_control = (0 as i32);
            (*(spectral)).upper_is_extension = (0 as i32);
        } else {
            (*(spectral)).lower_is_extension = (0 as i32);
            (*(spectral)).upper_is_control = (0 as i32);
            (*(spectral)).lower_is_control = (1 as i32);
            (*(spectral)).upper_is_extension = (1 as i32);
        }
    } else {
        (*(spectral)).lower_is_extension = (0 as i32);
        (*(spectral)).upper_is_control = (0 as i32);
        (*(spectral)).lower_is_control = (1 as i32);
        (*(spectral)).upper_is_extension = (0 as i32);
    }
}

// source line 5261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_get_spectral_config(mut pdev: *mut wlan_objmgr_pdev, mut param: *mut spectral_config, mut smode: u32) -> u32 {
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL : Module doesn't exist\0".as_ptr()) as *const u8), ((b"target_if_get_spectral_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    if (!(!(p_sops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p_sops is null\0".as_ptr()) as *const u8), ((b"target_if_get_spectral_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_get_spectral_config\0".as_ptr()) as *const u8), smode);
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero(((param) as *mut core::ffi::c_void), (((80u64)) as u32));
    (((*(p_sops)).get_spectral_config).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), param, smode);
    return (0 as u32);
}

// source line 5307
unsafe extern "C" fn target_if_spectral_get_num_detectors_for_higher_bws(mut spectral: *mut target_if_spectral, mut ch_width: u32, mut num_detectors: *mut u32) -> u32 {
    match ((ch_width) as i128) {
        7 => '__kf_sw_1: {
            (*(num_detectors)) = ((*(spectral)).capability).num_detectors_320mhz;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unsupported channel width %d\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_num_detectors_for_higher_bws\0".as_ptr()) as *const u8), ch_width);
            return (((4 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 5348
unsafe extern "C" fn target_if_spectral_get_num_detectors(mut spectral: *mut target_if_spectral, mut ch_width: u32, mut num_detectors: *mut u32) -> u32 {
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_num_detectors\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((ch_width) >= ((((8 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel width %d\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_num_detectors\0".as_ptr()) as *const u8), ch_width);
        return (((4 as i32)) as u32);
    }
    if (!(!(num_detectors).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid argument, number of detectors\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_num_detectors\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match ((ch_width) as i128) {
        0 => '__kf_sw_1: {
            (*(num_detectors)) = ((*(spectral)).capability).num_detectors_20mhz;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(num_detectors)) = ((*(spectral)).capability).num_detectors_40mhz;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(num_detectors)) = ((*(spectral)).capability).num_detectors_80mhz;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(num_detectors)) = ((*(spectral)).capability).num_detectors_160mhz;
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(num_detectors)) = ((*(spectral)).capability).num_detectors_80p80mhz;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return target_if_spectral_get_num_detectors_for_higher_bws(spectral, ch_width, num_detectors);
        },
    }
    return (0 as u32);
}

// source line 5408
unsafe extern "C" fn target_if_spectral_finite_scan_init(mut spectral: *mut target_if_spectral, mut smode: u32) -> u32 {
    let mut finite_scan: *mut target_if_finite_spectral_scan_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_finite_spectral_scan_params);
    let mut ch_width: u32 = 0 as u32;
    let mut num_detectors: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut sscan_count: u16 = 0 as u16;
    let mut ss_completion_timeout: u32 = 0 as u32;
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_finite_scan_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode\0".as_ptr()) as *const u8), ((b"target_if_spectral_finite_scan_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ch_width = (*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset((smode) as isize));
    status = target_if_spectral_get_num_detectors(spectral, ch_width, (((&raw mut (num_detectors))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get number of detectors\0".as_ptr()) as *const u8), ((b"target_if_spectral_finite_scan_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    finite_scan = (((((((&raw mut (*(spectral)).finite_scan)) as *mut target_if_finite_spectral_scan_params)).wrapping_offset((smode) as isize))) as *mut target_if_finite_spectral_scan_params);
    sscan_count = ((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_count;
    ss_completion_timeout = ((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_completion_timeout;
    (*(finite_scan)).finite_spectral_scan = ((1 as i32)) != 0;
    (*(finite_scan)).is_scan_complete = ((0 as i32)) != 0;
    (*(finite_scan)).num_reports_expected = { let __lp = ((&raw mut (*(finite_scan)).num_reports_requested)) as *mut u32; let __v: u32 = ((num_detectors).wrapping_mul(((sscan_count) as u32))); *__lp = __v; __v };
    target_if_spectral_scan_start_timer(spectral, smode, ss_completion_timeout);
    return (0 as u32);
}

// source line 5467
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_scan_enable_params(mut spectral: *mut target_if_spectral, mut spectral_params: *mut spectral_config, mut smode: u32, mut err: *mut u32) -> i32 {
    let mut extension_channel: i32 = (0 as i32);
    let mut current_channel: i32 = (0 as i32);
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral LMAC object is NULL\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_enable_params\0".as_ptr()) as *const u8));
        return (1 as i32);
    }
    pdev = (*(spectral)).pdev_obj;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_enable_params\0".as_ptr()) as *const u8));
        return (4 as i32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_enable_params\0".as_ptr()) as *const u8));
        return (4 as i32);
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_enable_params\0".as_ptr()) as *const u8), smode);
        return (1 as i32);
    }
    p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    if (!(!(p_sops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p_sops is NULL\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_enable_params\0".as_ptr()) as *const u8));
        return (1 as i32);
    }
    target_if_spectral::__bf_set_sc_spectral_noise_pwr_cal(((spectral) as *mut target_if_spectral), (((if ((((*(spectral_params)).ss_spectral_pri) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
    extension_channel = (((((*(p_sops)).get_extension_channel).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), smode)) as i32);
    current_channel = (((((*(p_sops)).get_current_channel).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), smode)) as i32);
    if (((*(spectral)).capability).advncd_spectral_cap) != 0 {
        (*(spectral)).lb_edge_extrabins = (0 as i32);
        (*(spectral)).rb_edge_extrabins = (0 as i32);
        if ((((((*(spectral)).is_lb_edge_extrabins_format) as i32)) != 0) && (((((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_rpt_mode) as i32)) == ((2 as i32))))) {
            (*(spectral)).lb_edge_extrabins = (4 as i32);
        }
        if ((((((*(spectral)).is_rb_edge_extrabins_format) as i32)) != 0) && (((((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_rpt_mode) as i32)) == ((2 as i32))))) {
            (*(spectral)).rb_edge_extrabins = (4 as i32);
        }
        if (((*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset((smode) as isize))) == ((0 as u32))) {
            target_if_spectral::__bf_set_sc_spectral_20_40_mode(((spectral) as *mut target_if_spectral), (0 as u32));
            (*(spectral)).spectral_numbins = target_if_get_fft_bin_count(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size) as i32));
            (*(spectral)).spectral_fft_len = target_if_get_fft_bin_count(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size) as i32));
            (*(spectral)).spectral_data_len = target_if_get_fft_bin_count(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size) as i32));
            core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).lower_chan_in_mhz)) as *mut i32, current_channel);
            core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).upper_chan_in_mhz)) as *mut i32, (0 as i32));
        } else {
            if (((*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset((smode) as isize))) == ((((1 as i32)) as u32))) {
                target_if_spectral::__bf_set_sc_spectral_20_40_mode(((spectral) as *mut target_if_spectral), (((1 as i32)) as u32));
                (*(spectral)).spectral_numbins = target_if_get_fft_bin_count(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size) as i32));
                (*(spectral)).spectral_fft_len = target_if_get_fft_bin_count(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size) as i32));
                (*(spectral)).spectral_data_len = target_if_get_fft_bin_count(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size) as i32));
                if ((extension_channel) < (current_channel)) {
                    core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).lower_chan_in_mhz)) as *mut i32, extension_channel);
                    core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).upper_chan_in_mhz)) as *mut i32, current_channel);
                } else {
                    core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).lower_chan_in_mhz)) as *mut i32, current_channel);
                    core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).upper_chan_in_mhz)) as *mut i32, extension_channel);
                }
            } else {
                if (((*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset((smode) as isize))) == ((((2 as i32)) as u32))) {
                    target_if_spectral::__bf_set_sc_spectral_20_40_mode(((spectral) as *mut target_if_spectral), (0 as u32));
                    (*(spectral)).spectral_numbins = target_if_get_fft_bin_count(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size) as i32));
                    (*(spectral)).spectral_fft_len = target_if_get_fft_bin_count(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size) as i32));
                    (*(spectral)).spectral_data_len = target_if_get_fft_bin_count(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size) as i32));
                    core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).lower_chan_in_mhz)) as *mut i32, current_channel);
                    core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).upper_chan_in_mhz)) as *mut i32, (0 as i32));
                    if ((extension_channel) < (current_channel)) {
                        core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).lower_chan_in_mhz)) as *mut i32, extension_channel);
                        core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).upper_chan_in_mhz)) as *mut i32, current_channel);
                    } else {
                        core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).lower_chan_in_mhz)) as *mut i32, current_channel);
                        core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).upper_chan_in_mhz)) as *mut i32, extension_channel);
                    }
                } else {
                    if is_ch_width_160_or_80p80((*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset((smode) as isize))) {
                        target_if_spectral::__bf_set_sc_spectral_20_40_mode(((spectral) as *mut target_if_spectral), (0 as u32));
                        (*(spectral)).spectral_numbins = target_if_get_fft_bin_count(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size) as i32));
                        (*(spectral)).spectral_fft_len = target_if_get_fft_bin_count(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size) as i32));
                        (*(spectral)).spectral_data_len = target_if_get_fft_bin_count(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size) as i32));
                        core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).lower_chan_in_mhz)) as *mut i32, current_channel);
                        core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).upper_chan_in_mhz)) as *mut i32, (0 as i32));
                        if ((extension_channel) < (current_channel)) {
                            core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).lower_chan_in_mhz)) as *mut i32, extension_channel);
                            core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).upper_chan_in_mhz)) as *mut i32, current_channel);
                        } else {
                            core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).lower_chan_in_mhz)) as *mut i32, current_channel);
                            core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).upper_chan_in_mhz)) as *mut i32, extension_channel);
                        }
                    }
                }
            }
        }
        if ((*(spectral)).spectral_numbins) != 0 {
            { let __lp = ((&raw mut (*(spectral)).spectral_numbins)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*(spectral)).lb_edge_extrabins); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(spectral)).spectral_numbins)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*(spectral)).rb_edge_extrabins); *__lp = __nv; __nv };
        }
        if ((*(spectral)).spectral_fft_len) != 0 {
            { let __lp = ((&raw mut (*(spectral)).spectral_fft_len)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*(spectral)).lb_edge_extrabins); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(spectral)).spectral_fft_len)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*(spectral)).rb_edge_extrabins); *__lp = __nv; __nv };
        }
        if ((*(spectral)).spectral_data_len) != 0 {
            { let __lp = ((&raw mut (*(spectral)).spectral_data_len)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*(spectral)).lb_edge_extrabins); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(spectral)).spectral_data_len)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((*(spectral)).rb_edge_extrabins); *__lp = __nv; __nv };
        }
    } else {
        if ((extension_channel) == ((0 as i32))) {
            (*(spectral)).spectral_numbins = (56 as i32);
            (*(spectral)).spectral_dc_index = (28 as i32);
            (*(spectral)).spectral_fft_len = (56 as i32);
            (*(spectral)).spectral_data_len = (63 as i32);
            (*(spectral)).spectral_lower_max_index_offset = ((1 as i32)).wrapping_neg();
            (*(spectral)).spectral_upper_max_index_offset = ((1 as i32)).wrapping_neg();
            (*(spectral)).spectral_max_index_offset = (((*(spectral)).spectral_fft_len).wrapping_add((2 as i32)));
            target_if_spectral::__bf_set_sc_spectral_20_40_mode(((spectral) as *mut target_if_spectral), (0 as u32));
            core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).lower_chan_in_mhz)) as *mut i32, current_channel);
            core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).upper_chan_in_mhz)) as *mut i32, (0 as i32));
        } else {
            (*(spectral)).spectral_numbins = (128 as i32);
            (*(spectral)).spectral_fft_len = (128 as i32);
            (*(spectral)).spectral_data_len = (138 as i32);
            (*(spectral)).spectral_dc_index = (64 as i32);
            (*(spectral)).spectral_max_index_offset = ((1 as i32)).wrapping_neg();
            (*(spectral)).spectral_lower_max_index_offset = (((*(spectral)).spectral_fft_len).wrapping_add((2 as i32)));
            (*(spectral)).spectral_upper_max_index_offset = (((*(spectral)).spectral_fft_len).wrapping_add((5 as i32)));
            target_if_spectral::__bf_set_sc_spectral_20_40_mode(((spectral) as *mut target_if_spectral), (((1 as i32)) as u32));
            if ((extension_channel) < (current_channel)) {
                core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).lower_chan_in_mhz)) as *mut i32, extension_channel);
                core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).upper_chan_in_mhz)) as *mut i32, current_channel);
            } else {
                core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).lower_chan_in_mhz)) as *mut i32, current_channel);
                core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).upper_chan_in_mhz)) as *mut i32, extension_channel);
            }
        }
    }
    (*(spectral)).send_single_packet = (0 as i32);
    core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).spectral_20_40_mode)) as *mut i32, ((target_if_spectral::__bf_get_sc_spectral_20_40_mode(((spectral) as *const target_if_spectral))) as i32));
    core::ptr::write_unaligned(((&raw mut ((*(spectral)).classifier_params).spectral_dc_index)) as *mut i32, (*(spectral)).spectral_dc_index);
    (*(spectral)).spectral_sent_msg = (0 as i32);
    (*(spectral)).classify_scan = (0 as i32);
    (*(spectral)).num_spectral_data = (0 as i32);
    if (!(((((*(p_sops)).is_spectral_active).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), smode)) != 0)) {
        status = ((((*(spectral)).spectral_buf_cb).reset_transport_channel).unwrap_unchecked())(pdev);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to reset transport specific buffer.\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_enable_params\0".as_ptr()) as *const u8));
            return (1 as i32);
        }
        (((*(p_sops)).configure_spectral).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), spectral_params, smode);
        ((*((((&raw mut ((*(spectral)).rparams).marker)) as *mut spectral_fft_bin_markers_160_165mhz)).wrapping_offset((smode) as isize))).is_valid = ((0 as i32)) != 0;
        if (((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_count) != 0 {
            status = target_if_spectral_finite_scan_init(spectral, smode);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to init finite scan\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_enable_params\0".as_ptr()) as *const u8));
                return (1 as i32);
            }
        }
        (((*(p_sops)).start_spectral_scan).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), smode, err);
        (*((((&raw mut ((*(spectral)).timestamp_war).timestamp_war_offset)) as *mut u32)).wrapping_offset((smode) as isize)) = (0 as u32);
        (*((((&raw mut ((*(spectral)).timestamp_war).last_fft_timestamp)) as *mut u32)).wrapping_offset((smode) as isize)) = (0 as u32);
    }
    (((*(p_sops)).get_spectral_config).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (((((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))) as *mut spectral_config), smode);
    target_if_init_upper_lower_flags(spectral, smode);
    return (0 as i32);
}

// source line 5798
unsafe extern "C" fn target_if_is_aspectral_prohibited_by_adfs(mut psoc: *mut wlan_objmgr_psoc, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut is_aspectral_prohibited: *mut bool = ((arg) as *mut bool);
    let mut cur_pdev: *mut wlan_objmgr_pdev = ((object) as *mut wlan_objmgr_pdev);
    let mut is_agile_precac_enabled_cur_pdev: bool = ((0 as i32)) != 0;
    let mut is_agile_rcac_enabled_cur_pdev: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    if (!(!(is_aspectral_prohibited).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Arg(Indication flag for agile spectral prohibition) is null.\0".as_ptr()) as *const u8), ((b"target_if_is_aspectral_prohibited_by_adfs\0".as_ptr()) as *const u8));
        return;
    }
    if (*(is_aspectral_prohibited)) {
        return;
    }
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null.\0".as_ptr()) as *const u8), ((b"target_if_is_aspectral_prohibited_by_adfs\0".as_ptr()) as *const u8));
        (*(is_aspectral_prohibited)) = ((1 as i32)) != 0;
        return;
    }
    if (!(!(cur_pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Current pdev is null.\0".as_ptr()) as *const u8), ((b"target_if_is_aspectral_prohibited_by_adfs\0".as_ptr()) as *const u8));
        (*(is_aspectral_prohibited)) = ((1 as i32)) != 0;
        return;
    }
    status = ucfg_dfs_get_agile_precac_enable(cur_pdev, (((&raw mut (is_agile_precac_enabled_cur_pdev))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get agile precac failed, prohibiting aSpectral\0".as_ptr()) as *const u8), ((b"target_if_is_aspectral_prohibited_by_adfs\0".as_ptr()) as *const u8));
        (*(is_aspectral_prohibited)) = ((1 as i32)) != 0;
        return;
    }
    status = ucfg_dfs_get_rcac_enable(cur_pdev, (((&raw mut (is_agile_rcac_enabled_cur_pdev))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get agile RCAC failed, prohibiting aSpectral\0".as_ptr()) as *const u8), ((b"target_if_is_aspectral_prohibited_by_adfs\0".as_ptr()) as *const u8));
        (*(is_aspectral_prohibited)) = ((1 as i32)) != 0;
        return;
    }
    if is_agile_precac_enabled_cur_pdev {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: aDFS preCAC is in progress on one of the pdevs\0".as_ptr()) as *const u8), ((b"target_if_is_aspectral_prohibited_by_adfs\0".as_ptr()) as *const u8));
        (*(is_aspectral_prohibited)) = ((1 as i32)) != 0;
    } else {
        if is_agile_rcac_enabled_cur_pdev {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: aDFS RCAC is in progress on one of the pdevs\0".as_ptr()) as *const u8), ((b"target_if_is_aspectral_prohibited_by_adfs\0".as_ptr()) as *const u8));
            (*(is_aspectral_prohibited)) = ((1 as i32)) != 0;
        }
    }
}

// source line 5864
unsafe extern "C" fn target_if_get_curr_band(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut chan_freq: i16 = 0 as i16;
    let mut cur_band: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"target_if_get_curr_band\0".as_ptr()) as *const u8));
        return (((3 as i32)) as u32);
    }
    if ((((vdev_id) as i32)) == ((255 as i32))) {
        vdev = wlan_objmgr_pdev_get_first_vdev(pdev, (((27 as i32)) as u32));
    } else {
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((27 as i32)) as u32));
    }
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((86 as i32)) as u32), ((b"vdev is NULL\0".as_ptr()) as *const u8));
        return (((3 as i32)) as u32);
    }
    chan_freq = target_if_vdev_get_chan_freq(vdev);
    cur_band = wlan_reg_freq_to_band(((chan_freq) as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
    return cur_band;
}

// source line 5902
unsafe extern "C" fn target_if_is_agile_scan_active_in_5g(mut psoc: *mut wlan_objmgr_psoc, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut band: u32 = 0 as u32;
    let mut is_agile_scan_inprog_5g_pdev: *mut bool = ((arg) as *mut bool);
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut cur_pdev: *mut wlan_objmgr_pdev = ((object) as *mut wlan_objmgr_pdev);
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    if (*(is_agile_scan_inprog_5g_pdev)) {
        return;
    }
    spectral = get_target_if_spectral_handle_from_pdev(cur_pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if spectral handle is NULL\0".as_ptr()) as *const u8), ((b"target_if_is_agile_scan_active_in_5g\0".as_ptr()) as *const u8));
        return;
    }
    p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    band = target_if_get_curr_band(cur_pdev, (*((((&raw mut (*(spectral)).vdev_id)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)));
    if ((band) == ((((3 as i32)) as u32))) {
        __qdf_trace_noop((((86 as i32)) as u32), ((b"Failed to get current band\0".as_ptr()) as *const u8));
        return;
    }
    if ((((band) == ((((1 as i32)) as u32)))) && (((((*(p_sops)).is_spectral_active).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (((1 as i32)) as u32))) != 0)) {
        (*(is_agile_scan_inprog_5g_pdev)) = ((1 as i32)) != 0;
    }
}

// source line 5943
unsafe extern "C" fn target_if_is_agile_supported_cur_chmask(mut spectral: *mut target_if_spectral, mut is_supported: *mut bool) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_rxchainmask: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut ext_svc_param: *mut wlan_psoc_host_service_ext_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_service_ext_param);
    let mut mac_phy_cap_arr: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut table: *mut wlan_psoc_host_chainmask_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_chainmask_table);
    let mut j: i32 = 0 as i32;
    let mut table_id: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    let mut pdev_id: u8 = 0 as u8;
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral target if object is null\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(!(is_supported).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: is supported argument is null\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(spectral)).spectral_gen) <= ((((1 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HW Agile mode is not supported up to gen 2\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev = (*(spectral)).pdev_obj;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev = target_if_spectral_get_vdev(spectral, (((1 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: First vdev is NULL\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev_rxchainmask = wlan_vdev_mlme_get_rxchainmask(vdev);
    if (!((vdev_rxchainmask) != 0)) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev rx chainmask is zero\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    ch_width = target_if_vdev_get_ch_width(vdev);
    if ((ch_width) == ((((8 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel width\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((27 as i32)) as u32));
    tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_psoc_info).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ext_svc_param = target_psoc_get_service_ext_param(tgt_psoc_info);
    if (!(!(ext_svc_param).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extended service ready param null\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    mac_phy_cap_arr = target_psoc_get_mac_phy_cap(tgt_psoc_info);
    if (!(!(mac_phy_cap_arr).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac phy cap array is null\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mac_phy_cap = ((((mac_phy_cap_arr).wrapping_offset((pdev_id) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
    if (!(!(mac_phy_cap).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac phy cap is null\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    table_id = (*(mac_phy_cap)).chainmask_table_id;
    table = (((((((&raw mut (*(ext_svc_param)).chainmask_table)) as *mut wlan_psoc_host_chainmask_table)).wrapping_offset((table_id) as isize))) as *mut wlan_psoc_host_chainmask_table);
    if (!(!(table).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chainmask table not found\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < ((*(table)).num_valid_chainmasks))) { break '__kf_loop_1; }
            if ((((*((*(table)).cap_list).wrapping_offset((j) as isize))).chainmask) == (((vdev_rxchainmask) as u32))) {
                if ((ch_width) <= ((((2 as i32)) as u32))) {
                    (*(is_supported)) = (wlan_psoc_host_chainmask_capabilities::__bf_get_supports_aSpectral((((((*(table)).cap_list).wrapping_offset((j) as isize))) as *const wlan_psoc_host_chainmask_capabilities))) != 0;
                } else {
                    (*(is_supported)) = (wlan_psoc_host_chainmask_capabilities::__bf_get_supports_aSpectral_160((((((*(table)).cap_list).wrapping_offset((j) as isize))) as *const wlan_psoc_host_chainmask_capabilities))) != 0;
                }
                break '__kf_loop_1;
            }
        }
    }
    if ((((j) as u32)) == ((*(table)).num_valid_chainmasks)) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev rx chainmask %u not found in table id = %u\0".as_ptr()) as *const u8), ((b"target_if_is_agile_supported_cur_chmask\0".as_ptr()) as *const u8), ((vdev_rxchainmask) as i32), table_id);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 6070
unsafe extern "C" fn target_if_spectral_get_num_spans(mut pdev: *mut wlan_objmgr_pdev, mut sscan_bw: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut num_spans: i32 = 0 as i32;
    if (!(!(pdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_num_spans\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((1 as i32)).wrapping_neg();
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_num_spans\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((1 as i32)).wrapping_neg();
    }
    if ((sscan_bw) == ((((4 as i32)) as u32))) {
        num_spans = (2 as i32);
        if (wlan_psoc_nif_fw_ext_cap_get(psoc, (((1048576 as i32)) as u32))) != 0 {
            { let __old = num_spans; let __nv = __old.wrapping_add((1 as i32)); num_spans = __nv; __nv };
        }
    } else {
        num_spans = (1 as i32);
    }
    return num_spans;
}

// source line 6263
unsafe extern "C" fn target_if_spectral_populate_session_report_info(mut spectral: *mut target_if_spectral, mut smode: u32) -> u32 {
    return (0 as u32);
}

// source line 6271
unsafe extern "C" fn target_if_spectral_populate_session_det_host_info(mut spectral: *mut target_if_spectral, mut smode: u32) -> u32 {
    return (0 as u32);
}

// source line 6280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_is_session_info_expected_from_target(mut pdev: *mut wlan_objmgr_pdev, mut is_session_info_expected: *mut bool) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"spectral_is_session_info_expected_from_target\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"spectral_is_session_info_expected_from_target\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi handle is null\0".as_ptr()) as *const u8), ((b"spectral_is_session_info_expected_from_target\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(is_session_info_expected)) = target_if_spectral_wmi_service_enabled(psoc, wmi_handle, (((259 as i32)) as u32));
    return (0 as u32);
}

// source line 6311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_start_spectral_scan(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut smode: u32, mut err: *mut u32) -> u32 {
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut band: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut is_session_info_expected: bool = false;
    if (!(!(err).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error code argument is null\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(err)) = (0 as u32);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is NUll\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        (*(err)) = (((2 as i32)) as u32);
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8), smode);
        return (((16 as i32)) as u32);
    }
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral LMAC object is NUll\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    if (!(!(p_sops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p_sops is null\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((*(p_sops)).is_spectral_active).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), smode)) != 0 {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral in progress in current pdev, mode %d\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8), smode);
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (*(spectral)).vdev_id)) as *mut u8)).wrapping_offset((smode) as isize)) = vdev_id;
    if ((smode) == ((((1 as i32)) as u32))) {
        let mut status: u32 = 0 as u32;
        let mut is_supported: bool = ((0 as i32)) != 0;
        status = target_if_is_agile_supported_cur_chmask(spectral, (((&raw mut (is_supported))) as *mut bool));
        if (((0 as u32)) != (status)) {
            (*(err)) = (((2 as i32)) as u32);
            return (((16 as i32)) as u32);
        }
        if (!(is_supported)) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: aSpectral unsupported for cur chainmask\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
            (*(err)) = (((2 as i32)) as u32);
            return (((16 as i32)) as u32);
        }
    }
    band = target_if_get_curr_band((*(spectral)).pdev_obj, vdev_id);
    if ((band) == ((((3 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get current band\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((band) == ((((1 as i32)) as u32)))) && (((smode) == ((((1 as i32)) as u32))))) {
        let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
        let mut mode: u32 = 0 as u32;
        let mut is_agile_scan_inprog_5g_pdev: bool = false;
        tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
        if (!(!(tgt_hdl).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        mode = target_psoc_get_preferred_hw_mode(tgt_hdl);
        match ((mode) as i128) {
            2 | 3 | 4 | 5 => '__kf_sw_1: {
                is_agile_scan_inprog_5g_pdev = ((0 as i32)) != 0;
                wlan_objmgr_iterate_obj_list(psoc, (((1 as i32)) as u32), Some(target_if_is_agile_scan_active_in_5g), (((((&raw mut (is_agile_scan_inprog_5g_pdev))) as *mut bool)) as *mut core::ffi::c_void), (0 as u8), (((27 as i32)) as u32));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                is_agile_scan_inprog_5g_pdev = ((0 as i32)) != 0;
                break '__kf_sw_1;
            },
        }
        if is_agile_scan_inprog_5g_pdev {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Agile Scan in progress in one of the SBS 5G pdev\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
            (*(err)) = (((2 as i32)) as u32);
            return (((16 as i32)) as u32);
        }
    }
    if ((smode) == ((((1 as i32)) as u32))) {
        let mut is_aspectral_prohibited: bool = ((0 as i32)) != 0;
        let mut status: u32 = wlan_objmgr_iterate_obj_list(psoc, (((1 as i32)) as u32), Some(target_if_is_aspectral_prohibited_by_adfs), (((((&raw mut (is_aspectral_prohibited))) as *mut bool)) as *mut core::ffi::c_void), (0 as u8), (((27 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to iterate over pdevs\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
            (*(err)) = (((2 as i32)) as u32);
            return (((16 as i32)) as u32);
        }
        if is_aspectral_prohibited {
            (*(err)) = (((2 as i32)) as u32);
            return (((16 as i32)) as u32);
        }
    }
    if (!((*((((&raw mut (*(spectral)).params_valid)) as *mut bool)).wrapping_offset((smode) as isize)))) {
        target_if_spectral_info_read(spectral, smode, (((2 as i32)) as u32), (((((((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))) as *mut spectral_config)) as *mut core::ffi::c_void), (((80u64)) as i32));
        (*((((&raw mut (*(spectral)).params_valid)) as *mut bool)).wrapping_offset((smode) as isize)) = ((1 as i32)) != 0;
    }
    qdf_spin_lock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
    if ((smode) == ((((1 as i32)) as u32))) {
        let mut status: u32 = 0 as u32;
        let mut is_overlapping: bool = false;
        let mut ch_width: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
        let mut m: u32 = 0 as u32;
        let mut agile_ch_width: u32 = 0 as u32;
        m = (0 as u32);
        {
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = m; let __nv = (__old).wrapping_add(1); m = __nv; __old }; }
                if !(((m) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                (*((((&raw mut (ch_width))) as *mut u32)).wrapping_offset((m) as isize)) = (((8 as i32)) as u32);
            }
        }
        status = target_if_spectral_populate_chwidth(spectral, (((&raw mut (ch_width))) as *mut u32), (((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset(((1 as i32)) as isize))).ss_frequency).cfreq2) > ((0 as u32))));
        if (((0 as u32)) != (status)) {
            qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to populate channel width\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        agile_ch_width = (*((((&raw mut (ch_width))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        if (!(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_frequency).cfreq1) != 0)) {
            (*(err)) = (((4 as i32)) as u32);
            qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Agile Spectral cfreq1 is 0\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        } else {
            if ((((agile_ch_width) == ((((4 as i32)) as u32)))) && ((!(((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_frequency).cfreq2) != 0)))) {
                (*(err)) = (((4 as i32)) as u32);
                qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Agile Spectral cfreq2 is 0\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
        }
        status = target_if_is_agile_span_overlap_with_operating_span(spectral, (((&raw mut (ch_width))) as *mut u32), (((&raw mut ((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_frequency)) as *mut spectral_config_frequency), (((&raw mut (is_overlapping))) as *mut bool));
        if (((0 as u32)) != (status)) {
            qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
            return (((16 as i32)) as u32);
        }
        if is_overlapping {
            (*(err)) = (((3 as i32)) as u32);
            qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
            return (((16 as i32)) as u32);
        }
    }
    ret = target_if_spectral_check_buffer_size((*(spectral)).pdev_obj, ((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_fft_size, ((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))).ss_rpt_mode);
    if (((0 as u32)) != (ret)) {
        qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Check buffer size failed\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
        return ret;
    }
    ret = target_if_spectral_detector_list_init(spectral);
    if (((0 as u32)) != (ret)) {
        qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize detector list\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
        return ret;
    }
    ret = target_if_spectral_populate_chwidth(spectral, (((&raw mut (*(spectral)).ch_width)) as *mut u32), (((((*((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset(((1 as i32)) as isize))).ss_frequency).cfreq2) > ((0 as u32))));
    if (((0 as u32)) != (ret)) {
        qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get channel widths\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
        return ret;
    }
    ret = spectral_is_session_info_expected_from_target((*(spectral)).pdev_obj, (((&raw mut (is_session_info_expected))) as *mut bool));
    if (((0 as u32)) != (ret)) {
        qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to check if session info is expected\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
        return ret;
    }
    if (!(is_session_info_expected)) {
        ret = target_if_spectral_populate_session_report_info(spectral, smode);
        if (((0 as u32)) != (ret)) {
            qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to populate per-session report info\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        ret = target_if_spectral_populate_session_det_host_info(spectral, smode);
        if (((0 as u32)) != (ret)) {
            qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to populate per-session detector info\0".as_ptr()) as *const u8), ((b"target_if_start_spectral_scan\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    target_if_spectral_scan_enable_params(spectral, (((((((&raw mut (*(spectral)).params)) as *mut spectral_config)).wrapping_offset((smode) as isize))) as *mut spectral_config), smode, err);
    (*((((&raw mut (*(spectral)).sscan_width_configured)) as *mut bool)).wrapping_offset((smode) as isize)) = ((0 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 6571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_stop_spectral_scan(mut pdev: *mut wlan_objmgr_pdev, mut smode: u32, mut err: *mut u32) -> u32 {
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut det: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is NULL\0".as_ptr()) as *const u8), ((b"target_if_stop_spectral_scan\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if target_if_spectral_is_feature_disabled_pdev(pdev) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"target_if_stop_spectral_scan\0".as_ptr()) as *const u8));
        return (((39 as i32)) as u32);
    }
    if (!(!(err).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error code argument is null\0".as_ptr()) as *const u8), ((b"target_if_stop_spectral_scan\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(err)) = (0 as u32);
    if ((smode) >= ((((2 as i32)) as u32))) {
        (*(err)) = (((2 as i32)) as u32);
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_stop_spectral_scan\0".as_ptr()) as *const u8), smode);
        return (((16 as i32)) as u32);
    }
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral LMAC object is NUll \0".as_ptr()) as *const u8), ((b"target_if_stop_spectral_scan\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    target_if_spectral_scan_cancel_timer(spectral, smode);
    qdf_spin_lock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock), ((b"target_if_stop_spectral_scan\0".as_ptr()) as *const u8));
    (((*(p_sops)).stop_spectral_scan).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), smode);
    if ((*(spectral)).classify_scan) != 0 {
        (*(spectral)).detects_control_channel = (0 as i32);
        (*(spectral)).detects_extension_channel = (0 as i32);
        (*(spectral)).detects_above_dc = (0 as i32);
        (*(spectral)).detects_below_dc = (0 as i32);
        (*(spectral)).classify_scan = (0 as i32);
    }
    (*(spectral)).send_single_packet = (0 as i32);
    (*(spectral)).sc_spectral_scan = (0 as i32);
    status = ((((*(spectral)).spectral_buf_cb).reset_transport_channel).unwrap_unchecked())(pdev);
    if (((0 as u32)) != (status)) {
        qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to reset transport specific buffer.\0".as_ptr()) as *const u8), ((b"target_if_stop_spectral_scan\0".as_ptr()) as *const u8));
        return status;
    }
    qdf_spin_lock_bh((((&raw mut (*(spectral)).session_det_map_lock)) as *mut qdf_spinlock), ((b"target_if_stop_spectral_scan\0".as_ptr()) as *const u8));
    {
        det = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = det; let __nv = (__old).wrapping_add(1); det = __nv; __old }; }
            if !(((((det) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*((((&raw mut (*(spectral)).det_map)) as *mut per_session_det_map)).wrapping_offset((det) as isize))).det_map_valid)) as *mut bool)).wrapping_offset((smode) as isize)) = ((0 as i32)) != 0;
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(spectral)).session_det_map_lock)) as *mut qdf_spinlock));
    qdf_spin_lock_bh((((&raw mut (*(spectral)).session_report_info_lock)) as *mut qdf_spinlock), ((b"target_if_stop_spectral_scan\0".as_ptr()) as *const u8));
    ((*((((&raw mut (*(spectral)).report_info)) as *mut per_session_report_info)).wrapping_offset((smode) as isize))).valid = ((0 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(spectral)).session_report_info_lock)) as *mut qdf_spinlock));
    qdf_spin_unlock_bh((((&raw mut (*(spectral)).spectral_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 6664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_is_spectral_active(mut pdev: *mut wlan_objmgr_pdev, mut smode: u32) -> bool {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_is_spectral_active\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if target_if_spectral_is_feature_disabled_pdev(pdev) {
        qdf_trace_msg((((86 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Spectral feature is disabled\0".as_ptr()) as *const u8), ((b"target_if_is_spectral_active\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL : Module doesn't exist\0".as_ptr()) as *const u8), ((b"target_if_is_spectral_active\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    if (!(!(p_sops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p_sops is null\0".as_ptr()) as *const u8), ((b"target_if_is_spectral_active\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_is_spectral_active\0".as_ptr()) as *const u8), smode);
        return ((0 as i32)) != 0;
    }
    return ((((*(p_sops)).is_spectral_active).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), smode)) != 0;
}

// source line 6712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_is_spectral_enabled(mut pdev: *mut wlan_objmgr_pdev, mut smode: u32) -> bool {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL : Module doesn't exist\0".as_ptr()) as *const u8), ((b"target_if_is_spectral_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    if (!(!(p_sops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p_sops is null\0".as_ptr()) as *const u8), ((b"target_if_is_spectral_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode %u\0".as_ptr()) as *const u8), ((b"target_if_is_spectral_enabled\0".as_ptr()) as *const u8), smode);
        return ((0 as i32)) != 0;
    }
    return ((((*(p_sops)).is_spectral_enabled).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), smode)) != 0;
}

// source line 6983
unsafe extern "C" fn target_if_spectral_direct_dma_support(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL!\0".as_ptr()) as *const u8), ((b"target_if_spectral_direct_dma_support\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral LMAC object is NULL\0".as_ptr()) as *const u8), ((b"target_if_spectral_direct_dma_support\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(spectral)).direct_dma_support;
}

// source line 7011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_set_debug_level(mut pdev: *mut wlan_objmgr_pdev, mut debug_level: u32) -> u32 {
    spectral_debug_level = (((256 as i32)) << ((debug_level) as u32));
    return (0 as u32);
}

// source line 7027
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_get_debug_level(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return ((spectral_debug_level) as u32);
}

// source line 7042
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_get_spectral_capinfo(mut pdev: *mut wlan_objmgr_pdev, mut scaps: *mut spectral_caps) -> u32 {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL : Module doesn't exist\0".as_ptr()) as *const u8), ((b"target_if_get_spectral_capinfo\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy(((scaps) as *mut core::ffi::c_void), (((((&raw mut (*(spectral)).capability)) as *mut spectral_caps)) as *const core::ffi::c_void), (((48u64)) as u32));
    return (0 as u32);
}

// source line 7069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_get_spectral_diagstats(mut pdev: *mut wlan_objmgr_pdev, mut stats: *mut spectral_diag_stats) -> u32 {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL : Module doesn't exist\0".as_ptr()) as *const u8), ((b"target_if_get_spectral_diagstats\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy(((stats) as *mut core::ffi::c_void), (((((&raw mut (*(spectral)).diag_stats)) as *mut spectral_diag_stats)) as *const core::ffi::c_void), (((48u64)) as u32));
    return (0 as u32);
}

// source line 7097
unsafe extern "C" fn target_if_register_spectral_wmi_ops(mut psoc: *mut wlan_objmgr_psoc, mut wmi_ops: *mut spectral_wmi_ops) -> u32 {
    let mut psoc_spectral: *mut target_if_psoc_spectral = get_target_if_spectral_handle_from_psoc(psoc);
    if (!(!(psoc_spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral LMAC object is null\0".as_ptr()) as *const u8), ((b"target_if_register_spectral_wmi_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(psoc_spectral)).wmi_ops = (*(wmi_ops));
    return (0 as u32);
}

// source line 7124
unsafe extern "C" fn target_if_register_spectral_tgt_ops(mut psoc: *mut wlan_objmgr_psoc, mut tgt_ops: *mut spectral_tgt_ops) -> u32 {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_register_spectral_tgt_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ops_tgt = (*(tgt_ops));
    return (0 as u32);
}

// source line 7145
unsafe extern "C" fn target_if_register_buffer_cb(mut pdev: *mut wlan_objmgr_pdev, mut spectral_buf_cb: *mut spectral_buffer_cb) {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL : Module doesn't exist\0".as_ptr()) as *const u8), ((b"target_if_register_buffer_cb\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (*(spectral)).spectral_buf_cb)) as *mut spectral_buffer_cb)) as *mut core::ffi::c_void), ((spectral_buf_cb) as *const core::ffi::c_void), (((64u64)) as u32));
    if (*(spectral)).use_bcast {
        (*(spectral)).send_phy_data = ((*(spectral)).spectral_buf_cb).send_bcast;
    } else {
        (*(spectral)).send_phy_data = ((*(spectral)).spectral_buf_cb).send_unicast;
    }
}

// source line 7179
unsafe extern "C" fn target_if_use_broadcast(mut pdev: *mut wlan_objmgr_pdev, mut use_bcast: bool) -> u32 {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL : Module doesn't exist\0".as_ptr()) as *const u8), ((b"target_if_use_broadcast\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(spectral)).use_bcast = use_bcast;
    return (0 as u32);
}

// source line 7201
unsafe extern "C" fn target_if_deregister_buffer_cb(mut pdev: *mut wlan_objmgr_pdev) {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL : Module doesn't exist\0".as_ptr()) as *const u8), ((b"target_if_deregister_buffer_cb\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero((((((&raw mut (*(spectral)).spectral_buf_cb)) as *mut spectral_buffer_cb)) as *mut core::ffi::c_void), (((64u64)) as u32));
}

// source line 7216
unsafe extern "C" fn target_if_process_spectral_report(mut pdev: *mut wlan_objmgr_pdev, mut payload: *mut core::ffi::c_void) -> i32 {
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL : Module doesn't exist\0".as_ptr()) as *const u8), ((b"target_if_process_spectral_report\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    if (!(!(p_sops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p_sops is null\0".as_ptr()) as *const u8), ((b"target_if_process_spectral_report\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    return (((*(p_sops)).process_spectral_report).unwrap_unchecked())(pdev, payload);
}

// source line 7256
#[inline(always)]
unsafe extern "C" fn target_if_sptrl_debug_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
}

// source line 7677
unsafe extern "C" fn target_if_spectral_wmi_unified_register_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event_id: u32, mut handler_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, u32) -> i32>, mut rx_ctx: u8) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut ret: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_wmi_unified_register_event_handler\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return((((4 as i32)) as u32));
    }
    wmi_handle = GET_WMI_HDL_FROM_PSOC(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_wmi_unified_register_event_handler\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return((((4 as i32)) as u32));
    }
    ret = wmi_unified_register_event_handler(wmi_handle, event_id, handler_func, rx_ctx);
    return qdf_status_to_os_return(ret);
}

// source line 7714
unsafe extern "C" fn target_if_spectral_wmi_unified_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut event_id: u32) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut ret: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_wmi_unified_unregister_event_handler\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return((((4 as i32)) as u32));
    }
    wmi_handle = GET_WMI_HDL_FROM_PSOC(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_wmi_unified_unregister_event_handler\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return((((4 as i32)) as u32));
    }
    ret = wmi_unified_unregister_event_handler(wmi_handle, event_id);
    return qdf_status_to_os_return(ret);
}

// source line 7749
unsafe extern "C" fn target_if_spectral_wmi_extract_pdev_sscan_fw_cmd_fixed_param(mut psoc: *mut wlan_objmgr_psoc, mut evt_buf: *mut u8, mut param: *mut spectral_startscan_resp_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_wmi_extract_pdev_sscan_fw_cmd_fixed_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(evt_buf).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI event buffer is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_wmi_extract_pdev_sscan_fw_cmd_fixed_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(param).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral startscan response parameters is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_wmi_extract_pdev_sscan_fw_cmd_fixed_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = GET_WMI_HDL_FROM_PSOC(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_wmi_extract_pdev_sscan_fw_cmd_fixed_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_extract_pdev_sscan_fw_cmd_fixed_param(wmi_handle, evt_buf, param);
}

// source line 7795
unsafe extern "C" fn target_if_spectral_wmi_extract_pdev_sscan_fft_bin_index(mut psoc: *mut wlan_objmgr_psoc, mut evt_buf: *mut u8, mut param: *mut spectral_fft_bin_markers_160_165mhz) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_wmi_extract_pdev_sscan_fft_bin_index\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(evt_buf).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI event buffer is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_wmi_extract_pdev_sscan_fft_bin_index\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(param).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral FFT bin markers is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_wmi_extract_pdev_sscan_fft_bin_index\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = GET_WMI_HDL_FROM_PSOC(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_wmi_extract_pdev_sscan_fft_bin_index\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_extract_pdev_sscan_fft_bin_index(wmi_handle, evt_buf, param);
}

// source line 7836
unsafe extern "C" fn target_if_spectral_get_psoc_from_scn_handle(mut scn: *mut core::ffi::c_void) -> *mut wlan_objmgr_psoc {
    if (!(!(scn).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_get_psoc_from_scn_handle\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    }
    return target_if_get_psoc_from_scn_hdl(scn);
}

// source line 7857
unsafe extern "C" fn target_if_extract_pdev_spectral_session_chan_info(mut psoc: *mut wlan_objmgr_psoc, mut evt_buf: *mut core::ffi::c_void, mut chan_info: *mut spectral_session_chan_info) -> u32 {
    let mut wmi_handle: *mut wmi_unified = GET_WMI_HDL_FROM_PSOC(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is null\0".as_ptr()) as *const u8), ((b"target_if_extract_pdev_spectral_session_chan_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_extract_pdev_spectral_session_chan_info(wmi_handle, evt_buf, chan_info);
}

// source line 7886
unsafe extern "C" fn target_if_extract_pdev_spectral_session_detector_info(mut psoc: *mut wlan_objmgr_psoc, mut evt_buf: *mut core::ffi::c_void, mut det_info: *mut spectral_session_det_info, mut det_info_idx: u8) -> u32 {
    let mut wmi_handle: *mut wmi_unified = GET_WMI_HDL_FROM_PSOC(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is null\0".as_ptr()) as *const u8), ((b"target_if_extract_pdev_spectral_session_detector_info\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return wmi_extract_pdev_spectral_session_detector_info(wmi_handle, evt_buf, det_info, det_info_idx);
}

// source line 7904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wmi_extract_spectral_caps_fixed_param(mut psoc: *mut wlan_objmgr_psoc, mut evt_buf: *mut u8, mut param: *mut spectral_capabilities_event_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = GET_WMI_HDL_FROM_PSOC(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is null\0".as_ptr()) as *const u8), ((b"target_if_wmi_extract_spectral_caps_fixed_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_extract_spectral_caps_fixed_param(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), param);
}

// source line 7922
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wmi_extract_spectral_scan_bw_caps(mut psoc: *mut wlan_objmgr_psoc, mut evt_buf: *mut u8, mut bw_caps: *mut spectral_scan_bw_capabilities) -> u32 {
    let mut wmi_handle: *mut wmi_unified = GET_WMI_HDL_FROM_PSOC(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is null\0".as_ptr()) as *const u8), ((b"target_if_wmi_extract_spectral_scan_bw_caps\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_extract_spectral_scan_bw_caps(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), bw_caps);
}

// source line 7939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wmi_extract_spectral_fft_size_caps(mut psoc: *mut wlan_objmgr_psoc, mut evt_buf: *mut u8, mut fft_size_caps: *mut spectral_fft_size_capabilities) -> u32 {
    let mut wmi_handle: *mut wmi_unified = GET_WMI_HDL_FROM_PSOC(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is null\0".as_ptr()) as *const u8), ((b"target_if_wmi_extract_spectral_fft_size_caps\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wmi_extract_spectral_fft_size_caps(wmi_handle, ((evt_buf) as *mut core::ffi::c_void), fft_size_caps);
}

// source line 7967
unsafe extern "C" fn target_if_update_det_info_in_spectral_session(mut spectral: *mut target_if_spectral, mut det_info: *const spectral_session_det_info, mut smode: u32) -> u32 {
    let mut det_map: *mut per_session_det_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut per_session_det_map);
    let mut dest_det_info: *mut per_session_dest_det_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut per_session_dest_det_info);
    if (!(!(spectral).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral LMAC object is null\0".as_ptr()) as *const u8), ((b"target_if_update_det_info_in_spectral_session\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    if (((((*(det_info)).det_id) as i32)) >= ((3 as i32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Detector Id: %u exceeding Max detectors.\0".as_ptr()) as *const u8), ((b"target_if_update_det_info_in_spectral_session\0".as_ptr()) as *const u8), (((*(det_info)).det_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(spectral)).session_det_map_lock)) as *mut qdf_spinlock), ((b"target_if_update_det_info_in_spectral_session\0".as_ptr()) as *const u8));
    det_map = (((((((&raw mut (*(spectral)).det_map)) as *mut per_session_det_map)).wrapping_offset(((*(det_info)).det_id) as isize))) as *mut per_session_det_map);
    dest_det_info = (((((((&raw mut (*(det_map)).dest_det_info)) as *mut per_session_dest_det_info)).wrapping_offset(((0 as i32)) as isize))) as *mut per_session_dest_det_info);
    (*(dest_det_info)).start_freq = (*(det_info)).start_freq;
    (*(dest_det_info)).end_freq = (*(det_info)).end_freq;
    qdf_spin_unlock_bh((((&raw mut (*(spectral)).session_det_map_lock)) as *mut qdf_spinlock));
    (*((((&raw mut ((*(spectral)).rparams).detid_mode_table)) as *mut u32)).wrapping_offset(((*(det_info)).det_id) as isize)) = smode;
    return (0 as u32);
}

// source line 8012
unsafe extern "C" fn target_if_update_chan_info_in_spectral_session(mut spectral: *mut target_if_spectral, mut chan_info: *const spectral_session_chan_info, mut smode: u32) -> u32 {
    let mut rpt_info: *mut per_session_report_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut per_session_report_info);
    if (!(!(spectral).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral LMAC object is null\0".as_ptr()) as *const u8), ((b"target_if_update_chan_info_in_spectral_session\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral scan mode :%u\0".as_ptr()) as *const u8), ((b"target_if_update_chan_info_in_spectral_session\0".as_ptr()) as *const u8), smode);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(spectral)).session_report_info_lock)) as *mut qdf_spinlock), ((b"target_if_update_chan_info_in_spectral_session\0".as_ptr()) as *const u8));
    rpt_info = (((((((&raw mut (*(spectral)).report_info)) as *mut per_session_report_info)).wrapping_offset((smode) as isize))) as *mut per_session_report_info);
    (*(rpt_info)).pri20_freq = (*(chan_info)).operating_pri20_freq;
    (*(rpt_info)).cfreq1 = (*(chan_info)).operating_cfreq1;
    (*(rpt_info)).cfreq2 = (*(chan_info)).operating_cfreq2;
    (*(rpt_info)).operating_bw = (*(chan_info)).operating_bw;
    (*(rpt_info)).sscan_cfreq1 = (*(chan_info)).sscan_cfreq1;
    (*(rpt_info)).sscan_cfreq2 = (*(chan_info)).sscan_cfreq2;
    (*(rpt_info)).sscan_bw = (*(chan_info)).sscan_bw;
    (*(rpt_info)).num_spans = ((target_if_spectral_get_num_spans((*(spectral)).pdev_obj, (*(rpt_info)).sscan_bw)) as i8);
    if (((((*(rpt_info)).num_spans) as i32)) == (((1 as i32)).wrapping_neg())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid number of spans: %u\0".as_ptr()) as *const u8), ((b"target_if_update_chan_info_in_spectral_session\0".as_ptr()) as *const u8), (((*(rpt_info)).num_spans) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    (*(rpt_info)).valid = ((1 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(spectral)).session_report_info_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 8068
unsafe extern "C" fn target_if_spectral_fw_param_event_handler(mut scn: *mut core::ffi::c_void, mut data_buf: *mut u8, mut data_len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut event_params: spectral_startscan_resp_params = core::mem::zeroed::<spectral_startscan_resp_params>();
    let mut psoc_spectral: *mut target_if_psoc_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_psoc_spectral);
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    let mut is_session_info_expected: bool = false;
    let mut chan_info: spectral_session_chan_info = core::mem::zeroed::<spectral_session_chan_info>();
    let mut det_info_idx: u8 = 0 as u8;
    let mut det_info: spectral_session_det_info = core::mem::zeroed::<spectral_session_det_info>();
    '__lbl_release_pdev_ref: {
        event_params = { let mut __init: spectral_startscan_resp_params = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
        if (!(!(scn).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn handle is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
            return qdf_status_to_os_return((((4 as i32)) as u32));
        }
        if (!(!(data_buf).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI event buffer null\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
            return qdf_status_to_os_return((((4 as i32)) as u32));
        }
        psoc = target_if_spectral_get_psoc_from_scn_handle(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
            return qdf_status_to_os_return((((16 as i32)) as u32));
        }
        psoc_spectral = get_target_if_spectral_handle_from_psoc(psoc);
        if (!(!(psoc_spectral).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
            return qdf_status_to_os_return((((16 as i32)) as u32));
        }
        wmi_handle = GET_WMI_HDL_FROM_PSOC(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
            return qdf_status_to_os_return((((16 as i32)) as u32));
        }
        status = target_if_spectral_wmi_extract_pdev_sscan_fw_cmd_fixed_param(psoc, data_buf, (((&raw mut (event_params))) as *mut spectral_startscan_resp_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to extract sscan fw fixed params\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
            return qdf_status_to_os_return((((16 as i32)) as u32));
        }
        if (((((event_params).smode) >= ((((2 as i32)) as u32)))) || ((((event_params).smode) < ((0 as u32))))) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid smode %d\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8), (event_params).smode);
            return qdf_status_to_os_return((((16 as i32)) as u32));
        }
        pdev = wlan_objmgr_get_pdev_by_id(psoc, (((event_params).pdev_id) as u8), (((27 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
            return qdf_status_to_os_return((((16 as i32)) as u32));
        }
        spectral = get_target_if_spectral_handle_from_pdev(pdev);
        if (!(!(spectral).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_release_pdev_ref;
        }
        if (((((event_params).num_fft_bin_index) as i32)) == ((1 as i32))) {
            status = target_if_spectral_wmi_extract_pdev_sscan_fft_bin_index(psoc, data_buf, (((((((&raw mut ((*(spectral)).rparams).marker)) as *mut spectral_fft_bin_markers_160_165mhz)).wrapping_offset(((event_params).smode) as isize))) as *mut spectral_fft_bin_markers_160_165mhz));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to extract sscan fw fixed params\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
                break '__lbl_release_pdev_ref;
            }
        } else {
            ((*((((&raw mut ((*(spectral)).rparams).marker)) as *mut spectral_fft_bin_markers_160_165mhz)).wrapping_offset(((event_params).smode) as isize))).is_valid = ((0 as i32)) != 0;
        }
        status = spectral_is_session_info_expected_from_target(pdev, (((&raw mut (is_session_info_expected))) as *mut bool));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to check if session info is expected\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
            break '__lbl_release_pdev_ref;
        }
        if is_session_info_expected {
            det_info_idx = (0 as u8);
            status = target_if_extract_pdev_spectral_session_chan_info(psoc, ((data_buf) as *mut core::ffi::c_void), (((&raw mut (chan_info))) as *mut spectral_session_chan_info));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract spectral session channel info\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
                break '__lbl_release_pdev_ref;
            }
            status = target_if_update_chan_info_in_spectral_session(spectral, (((((&raw mut (chan_info))) as *mut spectral_session_chan_info)) as *const spectral_session_chan_info), (event_params).smode);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to update channel info\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
                break '__lbl_release_pdev_ref;
            }
            status = target_if_populate_fft_bins_info(spectral, (event_params).smode);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to populate FFT bins info\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
                break '__lbl_release_pdev_ref;
            }
            status = target_if_spectral_populate_session_det_host_info(spectral, (event_params).smode);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to populate per-session det info\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
                break '__lbl_release_pdev_ref;
            }
            {
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = det_info_idx; let __nv = (__old).wrapping_add(1); det_info_idx = __nv; __nv }; }
                    if !(((((det_info_idx) as i32)) < ((((event_params).num_det_info) as i32)))) { break '__kf_loop_1; }
                    status = target_if_extract_pdev_spectral_session_detector_info(psoc, ((data_buf) as *mut core::ffi::c_void), (((&raw mut (det_info))) as *mut spectral_session_det_info), det_info_idx);
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to extract spectral session detector info for %u\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8), ((det_info_idx) as i32));
                        break '__lbl_release_pdev_ref;
                    }
                    status = target_if_update_det_info_in_spectral_session(spectral, (((((&raw mut (det_info))) as *mut spectral_session_det_info)) as *const spectral_session_det_info), (event_params).smode);
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to update detector info\0".as_ptr()) as *const u8), ((b"target_if_spectral_fw_param_event_handler\0".as_ptr()) as *const u8));
                        break '__lbl_release_pdev_ref;
                    }
                }
            }
        }
        status = (0 as u32);
    } // label: release_pdev_ref
    wlan_objmgr_pdev_release_ref(pdev, (((27 as i32)) as u32));
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 8233
unsafe extern "C" fn target_if_spectral_capabilities_event_handler(mut scn: *mut core::ffi::c_void, mut data_buf: *mut u8, mut data_len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut event_params: spectral_capabilities_event_params = core::mem::zeroed::<spectral_capabilities_event_params>();
    let mut bw_caps: *mut spectral_scan_bw_capabilities = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_scan_bw_capabilities);
    let mut fft_size_caps: *mut spectral_fft_size_capabilities = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_fft_size_capabilities);
    '__lbl_free_bw_caps: {
        '__lbl_free_fft_size_caps: {
            event_params = { let mut __init: spectral_capabilities_event_params = core::mem::zeroed();
__init.num_sscan_bw_caps = (0 as u8);
__init };
            if (!(!(scn).is_null())) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn handle is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return((((4 as i32)) as u32));
            }
            if (!(!(data_buf).is_null())) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI event buffer null\0".as_ptr()) as *const u8), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return((((4 as i32)) as u32));
            }
            psoc = target_if_spectral_get_psoc_from_scn_handle(scn);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return((((16 as i32)) as u32));
            }
            wmi_handle = GET_WMI_HDL_FROM_PSOC(psoc);
            if (!(!(wmi_handle).is_null())) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI handle is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return((((16 as i32)) as u32));
            }
            status = target_if_wmi_extract_spectral_caps_fixed_param(psoc, data_buf, (((&raw mut (event_params))) as *mut spectral_capabilities_event_params));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract fixed parameters\0".as_ptr()) as *const u8), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return((((16 as i32)) as u32));
            }
            if (!(((event_params).num_sscan_bw_caps) != 0)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Number of spectral_scan_bw_capabilities is less than one.\0".as_ptr()) as *const u8), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return((((4 as i32)) as u32));
            }
            if (!(((event_params).num_fft_size_caps) != 0)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Number of spectral_scan_fft_size_capabilities is less than one.\0".as_ptr()) as *const u8), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return((((4 as i32)) as u32));
            }
            bw_caps = ((__qdf_mem_malloc((((16u64)).wrapping_mul((((event_params).num_sscan_bw_caps) as u64))), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8), (((8284 as i32)) as u32))) as *mut spectral_scan_bw_capabilities);
            if (!(!(bw_caps).is_null())) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocation failed\0".as_ptr()) as *const u8), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return((((2 as i32)) as u32));
            }
            status = target_if_wmi_extract_spectral_scan_bw_caps(psoc, data_buf, bw_caps);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract BW caps\0".as_ptr()) as *const u8), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_free_bw_caps;
            }
            fft_size_caps = ((__qdf_mem_malloc((((12u64)).wrapping_mul((((event_params).num_fft_size_caps) as u64))), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8), (((8299 as i32)) as u32))) as *mut spectral_fft_size_capabilities);
            if (!(!(fft_size_caps).is_null())) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: memory allocation failed\0".as_ptr()) as *const u8), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8));
                status = (((2 as i32)) as u32);
                break '__lbl_free_bw_caps;
            }
            status = target_if_wmi_extract_spectral_fft_size_caps(psoc, data_buf, fft_size_caps);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract fft size caps\0".as_ptr()) as *const u8), ((b"target_if_spectral_capabilities_event_handler\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_free_fft_size_caps;
            }
            status = (0 as u32);
        } // label: free_fft_size_caps
        __qdf_mem_free(((fft_size_caps) as *mut core::ffi::c_void));
    } // label: free_bw_caps
    __qdf_mem_free(((bw_caps) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 8326
unsafe extern "C" fn target_if_spectral_register_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: i32 = 0 as i32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_register_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret = target_if_spectral_wmi_unified_register_event_handler(psoc, (((233 as i32)) as u32), Some(target_if_spectral_fw_param_event_handler), (((1 as i32)) as u8));
    if (ret) != 0 {
        __qdf_trace_noop((((86 as i32)) as u32), ((b"event handler not supported, ret=%d\0".as_ptr()) as *const u8), ret);
    }
    ret = target_if_spectral_wmi_unified_register_event_handler(psoc, (((266 as i32)) as u32), Some(target_if_spectral_capabilities_event_handler), (((1 as i32)) as u8));
    if (ret) != 0 {
        __qdf_trace_noop((((86 as i32)) as u32), ((b"event handler not supported, ret=%d\0".as_ptr()) as *const u8), ret);
    }
    return (0 as u32);
}

// source line 8356
unsafe extern "C" fn target_if_spectral_unregister_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: i32 = 0 as i32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_unregister_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    target_if_spectral_wmi_unified_unregister_event_handler(psoc, (((266 as i32)) as u32));
    ret = target_if_spectral_wmi_unified_unregister_event_handler(psoc, (((233 as i32)) as u32));
    if (ret) != 0 {
        __qdf_trace_noop((((86 as i32)) as u32), ((b"Unregister WMI event handler failed, ret = %d\0".as_ptr()) as *const u8), ret);
    }
    return (0 as u32);
}

// source line 8379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_sptrl_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_pdev_spectral_init = Some(target_if_pdev_spectral_init);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_pdev_spectral_deinit = Some(target_if_pdev_spectral_deinit);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_psoc_spectral_init = Some(target_if_psoc_spectral_init);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_psoc_spectral_deinit = Some(target_if_psoc_spectral_deinit);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_set_spectral_config = Some(target_if_set_spectral_config);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_get_spectral_config = Some(target_if_get_spectral_config);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_start_spectral_scan = Some(target_if_start_spectral_scan);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_stop_spectral_scan = Some(target_if_stop_spectral_scan);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_is_spectral_active = Some(target_if_is_spectral_active);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_is_spectral_enabled = Some(target_if_is_spectral_enabled);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_set_debug_level = Some(target_if_set_debug_level);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_get_debug_level = Some(target_if_get_debug_level);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_get_spectral_capinfo = Some(target_if_get_spectral_capinfo);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_get_spectral_diagstats = Some(target_if_get_spectral_diagstats);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_register_spectral_wmi_ops = Some(target_if_register_spectral_wmi_ops);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_register_spectral_tgt_ops = Some(target_if_register_spectral_tgt_ops);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_register_buffer_cb = Some(target_if_register_buffer_cb);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_use_broadcast = Some(target_if_use_broadcast);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_deregister_buffer_cb = Some(target_if_deregister_buffer_cb);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_process_spectral_report = Some(target_if_process_spectral_report);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_direct_dma_support = Some(target_if_spectral_direct_dma_support);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_register_events = Some(target_if_spectral_register_events);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_unregister_events = Some(target_if_spectral_unregister_events);
    ((*(tx_ops)).sptrl_tx_ops).sptrlto_init_pdev_feature_caps = Some(target_if_spectral_init_pdev_feature_caps);
    target_if_sptrl_debug_register_tx_ops(tx_ops);
}

// source line 8435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_send_intf_found_msg(mut pdev: *mut wlan_objmgr_pdev, mut cw_int: u16, mut dcs_enabled: u32) {
    let mut msg: *mut spectral_samp_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_samp_msg);
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    let mut spectral: *mut target_if_spectral = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral);
    spectral = get_target_if_spectral_handle_from_pdev(pdev);
    if (!(!(spectral).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL : Module doesn't exist\0".as_ptr()) as *const u8), ((b"target_if_spectral_send_intf_found_msg\0".as_ptr()) as *const u8));
        return;
    }
    p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
    if (!(!(p_sops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p_sops is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_send_intf_found_msg\0".as_ptr()) as *const u8));
        return;
    }
    msg = ((((((*(spectral)).spectral_buf_cb).get_sbuff).unwrap_unchecked())((*(spectral)).pdev_obj, (((2 as i32)) as u32), (0 as u32))) as *mut spectral_samp_msg);
    if !(msg).is_null() {
        core::ptr::write_unaligned(((&raw mut (*(msg)).int_type)) as *mut u32, (((if (((cw_int) as i32)) != 0 { (1 as i32) } else { (2 as i32) })) as u32));
        core::ptr::write_unaligned(((&raw mut (*(msg)).dcs_enabled)) as *mut u16, ((dcs_enabled) as u16));
        core::ptr::write_unaligned(((&raw mut (*(msg)).signature)) as *mut u32, (3735928559 as u32));
        (((*(p_sops)).get_mac_address).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (((&raw mut (*(msg)).macaddr)) as *mut u8));
        if (((((*(spectral)).send_phy_data).unwrap_unchecked())(pdev, (((2 as i32)) as u32))) == ((0 as i32))) {
            { let __lp = ((&raw mut (*(spectral)).spectral_sent_msg)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
}

// source line 8475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_is_finite_scan(mut spectral: *mut target_if_spectral, mut smode: u32, mut finite_spectral_scan: *mut bool) -> u32 {
    let mut finite_scan: *mut target_if_finite_spectral_scan_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_finite_spectral_scan_params);
    if (!(!(spectral).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_is_finite_scan\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid spectral mode %d\0".as_ptr()) as *const u8), ((b"target_if_spectral_is_finite_scan\0".as_ptr()) as *const u8), smode);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    if (!(!(finite_spectral_scan).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pointer\0".as_ptr()) as *const u8), ((b"target_if_spectral_is_finite_scan\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    finite_scan = (((((((&raw mut (*(spectral)).finite_scan)) as *mut target_if_finite_spectral_scan_params)).wrapping_offset((smode) as isize))) as *mut target_if_finite_spectral_scan_params);
    (*(finite_spectral_scan)) = (*(finite_scan)).finite_spectral_scan;
    return (0 as u32);
}

// source line 8503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_is_scan_complete(mut spectral: *mut target_if_spectral, mut smode: u32, mut is_scan_complete: *mut bool) -> u32 {
    let mut finite_scan: *mut target_if_finite_spectral_scan_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_finite_spectral_scan_params);
    let mut is_finite_spectral_scan: bool = false;
    if (!(!(spectral).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_is_scan_complete\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid spectral mode %d\0".as_ptr()) as *const u8), ((b"target_if_spectral_is_scan_complete\0".as_ptr()) as *const u8), smode);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    if (!(!(is_scan_complete).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pointer\0".as_ptr()) as *const u8), ((b"target_if_spectral_is_scan_complete\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    finite_scan = (((((((&raw mut (*(spectral)).finite_scan)) as *mut target_if_finite_spectral_scan_params)).wrapping_offset((smode) as isize))) as *mut target_if_finite_spectral_scan_params);
    is_finite_spectral_scan = (*(finite_scan)).finite_spectral_scan;
    if is_finite_spectral_scan {
        (*(is_scan_complete)) = (*(finite_scan)).is_scan_complete;
    } else {
        (*(is_scan_complete)) = ((0 as i32)) != 0;
    }
    return (0 as u32);
}

// source line 8538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_finite_scan_update(mut spectral: *mut target_if_spectral, mut smode: u32) -> u32 {
    let mut finite_scan: *mut target_if_finite_spectral_scan_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_finite_spectral_scan_params);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    let mut sptrl_event: spectral_scan_event = core::mem::zeroed::<spectral_scan_event>();
    let mut compl_event: spectral_scan_complete_event = core::mem::zeroed::<spectral_scan_complete_event>();
    if (!(!(spectral).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_finite_scan_update\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    pdev = (*(spectral)).pdev_obj;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is NULL\0".as_ptr()) as *const u8), ((b"target_if_spectral_finite_scan_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((smode) >= ((((2 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Spectral mode\0".as_ptr()) as *const u8), ((b"target_if_spectral_finite_scan_update\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    finite_scan = (((((((&raw mut (*(spectral)).finite_scan)) as *mut target_if_finite_spectral_scan_params)).wrapping_offset((smode) as isize))) as *mut target_if_finite_spectral_scan_params);
    if (!(((*(finite_scan)).num_reports_expected) != 0)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error, No reports expected\0".as_ptr()) as *const u8), ((b"target_if_spectral_finite_scan_update\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(finite_scan)).num_reports_expected)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (!(((*(finite_scan)).num_reports_expected) != 0)) {
        let mut received_reports: u32 = (*(finite_scan)).num_reports_requested;
        (sptrl_event).event_id = (((54 as i32)) as u8);
        (compl_event).completion_status = (0 as u32);
        (compl_event).num_received_samples = received_reports;
        (sptrl_event).complete_event = compl_event;
        status = target_if_spectral_scan_complete_event(spectral, (((&raw mut (sptrl_event))) as *mut spectral_scan_event));
        if (((0 as u32)) != (status)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to notify finite spectral scan completion\0".as_ptr()) as *const u8), ((b"target_if_spectral_finite_scan_update\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        }
        (*(finite_scan)).finite_spectral_scan = ((0 as i32)) != 0;
        (*(finite_scan)).is_scan_complete = ((1 as i32)) != 0;
    }
    return status;
}

// source line 8596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_scan_complete_event(mut spectral: *mut target_if_spectral, mut sptrl_event: *mut spectral_scan_event) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    let mut status: u32 = 0 as u32;
    if (!(!(spectral).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target if spectral object is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_complete_event\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((29 as i32)) as u32);
    }
    pdev = (*(spectral)).pdev_obj;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is NULL\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_complete_event\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_complete_event\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_complete_event\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(sptrl_event).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral event is null\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_complete_event\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = ((((*(rx_ops)).sptrl_rx_ops).sptrlro_scan_complete_event).unwrap_unchecked())(pdev, sptrl_event);
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to notify userspace about scan completion.\0".as_ptr()) as *const u8), ((b"target_if_spectral_scan_complete_event\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

