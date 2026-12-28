// ===========================================================================
// LAYER 1: Module Core Logic — service_ready_util
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/src/service_ready_util.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_init_deinit_chainmask_table_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad init_deinit_chainmask_table_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_init_deinit_chainmask_table_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad init_deinit_chainmask_table_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_init_deinit_rcc_aoa_cap_ext2_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad init_deinit_rcc_aoa_cap_ext2_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_init_deinit_dbr_ring_cap_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad init_deinit_dbr_ring_cap_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_init_deinit_spectral_scaling_params_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad init_deinit_spectral_scaling_params_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_init_deinit_scan_radio_cap_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad init_deinit_scan_radio_cap_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_init_deinit_msdu_idx_qtype_map_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad init_deinit_msdu_idx_qtype_map_free ; .previous");

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_chainmask_table_alloc(mut ser_ext_par: *mut wlan_psoc_host_service_ext_param) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut alloc_size: u32 = 0 as u32;
    let mut status: u32 = (0 as u32);
    if (((*(ser_ext_par)).num_chainmask_tables) == ((0 as u32))) {
        return (((11 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ser_ext_par)).num_chainmask_tables))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(ser_ext_par)).chainmask_table)) as *mut wlan_psoc_host_chainmask_table)).wrapping_offset((i) as isize))).num_valid_chainmasks) as u64)) > ((536870911 as u64))) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid valid chanmask num %d\0".as_ptr()) as *const u8), ((b"init_deinit_chainmask_table_alloc\0".as_ptr()) as *const u8), ((*((((&raw mut (*(ser_ext_par)).chainmask_table)) as *mut wlan_psoc_host_chainmask_table)).wrapping_offset((i) as isize))).num_valid_chainmasks);
                status = (((16 as i32)) as u32);
                break '__kf_loop_1;
            }
            alloc_size = (((((8u64)).wrapping_mul(((((*((((&raw mut (*(ser_ext_par)).chainmask_table)) as *mut wlan_psoc_host_chainmask_table)).wrapping_offset((i) as isize))).num_valid_chainmasks) as u64)))) as u32);
            ((*((((&raw mut (*(ser_ext_par)).chainmask_table)) as *mut wlan_psoc_host_chainmask_table)).wrapping_offset((i) as isize))).cap_list = ((__qdf_mem_malloc(((alloc_size) as u64), ((b"init_deinit_chainmask_table_alloc\0".as_ptr()) as *const u8), (((55 as i32)) as u32))) as *mut wlan_psoc_host_chainmask_capabilities);
            if (!(!(((*((((&raw mut (*(ser_ext_par)).chainmask_table)) as *mut wlan_psoc_host_chainmask_table)).wrapping_offset((i) as isize))).cap_list).is_null())) {
                init_deinit_chainmask_table_free(ser_ext_par);
                status = (((2 as i32)) as u32);
                break '__kf_loop_1;
            }
        }
    }
    return status;
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_chainmask_table_free(mut ser_ext_par: *mut wlan_psoc_host_service_ext_param) -> u32 {
    let mut table: *mut wlan_psoc_host_chainmask_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_chainmask_table);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ser_ext_par)).num_chainmask_tables))) { break '__kf_loop_1; }
            table = (((((((&raw mut (*(ser_ext_par)).chainmask_table)) as *mut wlan_psoc_host_chainmask_table)).wrapping_offset((i) as isize))) as *mut wlan_psoc_host_chainmask_table);
            if !((*(table)).cap_list).is_null() {
                __qdf_mem_free((((*(table)).cap_list) as *mut core::ffi::c_void));
                (*(table)).cap_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_chainmask_capabilities);
            }
        }
    }
    return (0 as u32);
}

// source line 87
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_service_bitmap(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut service_bitmap: *mut u32) -> i32 {
    let mut status: u32 = wmi_save_service_bitmap(wmi_handle, ((event) as *mut core::ffi::c_void), ((service_bitmap) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse service bitmap\0".as_ptr()) as *const u8), ((b"init_deinit_populate_service_bitmap\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    return (0 as i32);
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_fw_version_cmd(mut wmi_handle: *mut wmi_unified, mut event: *mut u8) -> i32 {
    let mut status: u32 = wmi_unified_save_fw_version_cmd(wmi_handle, ((event) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to save fw version\0".as_ptr()) as *const u8), ((b"init_deinit_populate_fw_version_cmd\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_target_cap(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut cap: *mut wlan_psoc_target_capability_info) -> i32 {
    let mut status: u32 = wmi_get_target_cap_from_service_ready(wmi_handle, ((event) as *mut core::ffi::c_void), cap);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse target cap\0".as_ptr()) as *const u8), ((b"init_deinit_populate_target_cap\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    return (0 as i32);
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_service_ready_ext_param(mut handle: *mut wmi_unified, mut evt: *mut u8, mut param: *mut wlan_psoc_host_service_ext_param) -> i32 {
    let mut status: u32 = wmi_extract_service_ready_ext(handle, evt, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse wmi service ready ext param\0".as_ptr()) as *const u8), ((b"init_deinit_populate_service_ready_ext_param\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    return (0 as i32);
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_service_ready_ext2_param(mut handle: *mut wmi_unified, mut evt: *mut u8, mut info: *mut tgt_info) -> i32 {
    let mut status: u32 = wmi_extract_service_ready_ext2(handle, evt, (((&raw mut (*(info)).service_ext2_param)) as *mut wlan_psoc_host_service_ext2_param));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse wmi service ready ext param\0".as_ptr()) as *const u8), ((b"init_deinit_populate_service_ready_ext2_param\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    return (0 as i32);
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_chainmask_tables(mut handle: *mut wmi_unified, mut evt: *mut u8, mut param: *mut wlan_psoc_host_chainmask_table) -> i32 {
    let mut status: u32 = wmi_extract_chainmask_tables(handle, evt, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse wmi service ready ext param\0".as_ptr()) as *const u8), ((b"init_deinit_populate_chainmask_tables\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    return (0 as i32);
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_mac_phy_capability(mut handle: *mut wmi_unified, mut evt: *mut u8, mut hw_cap: *mut wlan_psoc_host_hw_mode_caps, mut info: *mut tgt_info) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut hw_mode_id: u32 = 0 as u32;
    let mut phy_bit_map: u32 = 0 as u32;
    let mut mac_phy_id: u8 = 0 as u8;
    hw_mode_id = (*(hw_cap)).hw_mode_id;
    phy_bit_map = (*(hw_cap)).phy_id_map;
    __qdf_trace_noop((((73 as i32)) as u32), ((b"hw_mode_id %d phy_bit_map 0x%x\0".as_ptr()) as *const u8), hw_mode_id, phy_bit_map);
    mac_phy_id = (0 as u8);
    '__kf_loop_1: while (phy_bit_map) != 0 {
        if (((((*(info)).total_mac_phy_cnt) as i32)) >= ((8 as i32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: total mac phy exceeds max limit %d\0".as_ptr()) as *const u8), ((b"init_deinit_populate_mac_phy_capability\0".as_ptr()) as *const u8), (((*(info)).total_mac_phy_cnt) as i32));
            return ((22 as i32)).wrapping_neg();
        }
        status = wmi_extract_mac_phy_cap_service_ready_ext(handle, evt, ((hw_mode_id) as u8), mac_phy_id, (((((((&raw mut (*(info)).mac_phy_cap)) as *mut wlan_psoc_host_mac_phy_caps)).wrapping_offset(((*(info)).total_mac_phy_cnt) as isize))) as *mut wlan_psoc_host_mac_phy_caps));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse mac phy capability\0".as_ptr()) as *const u8), ((b"init_deinit_populate_mac_phy_capability\0".as_ptr()) as *const u8));
            return qdf_status_to_os_return(status);
        }
        ((*((((&raw mut (*(info)).mac_phy_cap)) as *mut wlan_psoc_host_mac_phy_caps)).wrapping_offset(((*(info)).total_mac_phy_cnt) as isize))).hw_mode_config_type = (((*(hw_cap)).hw_mode_config_type) as i32);
        { let __lp = ((&raw mut (*(info)).total_mac_phy_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __old = phy_bit_map; let __nv = (__old & (((phy_bit_map).wrapping_sub((((1 as i32)) as u32))))); phy_bit_map = __nv; __nv };
        { let __old = mac_phy_id; let __nv = (__old).wrapping_add(1); mac_phy_id = __nv; __old };
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"total_mac_phy_cnt %d\0".as_ptr()) as *const u8), (((*(info)).total_mac_phy_cnt) as i32));
    return (0 as i32);
}

// source line 215
unsafe extern "C" fn get_hw_mode(mut handle: *mut wmi_unified, mut evt: *mut u8, mut hw_idx: u8, mut cap: *mut wlan_psoc_host_hw_mode_caps) -> i32 {
    let mut status: u32 = wmi_extract_hw_mode_cap_service_ready_ext(handle, evt, hw_idx, cap);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse hw mode capability\0".as_ptr()) as *const u8), ((b"get_hw_mode\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    return (0 as i32);
}

// source line 230
unsafe extern "C" fn get_sar_version(mut handle: *mut wmi_unified, mut evt: *mut u8, mut ext_param: *mut wlan_psoc_host_service_ext_param) -> i32 {
    let mut status: u32 = wmi_extract_sar_cap_service_ready_ext(handle, evt, ext_param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse sar capability\0".as_ptr()) as *const u8), ((b"get_sar_version\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    return (0 as i32);
}

// source line 244
unsafe extern "C" fn get_sar_flag(mut handle: *mut wmi_unified, mut evt: *mut u8, mut ext2_param: *mut wlan_psoc_host_service_ext2_param) -> i32 {
    let mut status: u32 = wmi_extract_sar_cap_service_ready_ext2(handle, evt, ext2_param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse sar flag\0".as_ptr()) as *const u8), ((b"get_sar_flag\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"sar flag %d\0".as_ptr()) as *const u8), (*(ext2_param)).sar_flag);
    return (0 as i32);
}

// source line 261
unsafe extern "C" fn new_hw_mode_preferred(mut current_hw_mode: u32, mut new_hw_mode: u32) -> bool {
    let mut hw_mode_id_precedence: [u8; 12] = { let mut __init: [u8; 12] = core::mem::zeroed();
__init[0] = (((6 as i32)) as u8);
__init[1] = (((2 as i32)) as u8);
__init[2] = (((5 as i32)) as u8);
__init[3] = (((4 as i32)) as u8);
__init[4] = (((1 as i32)) as u8);
__init[5] = (((3 as i32)) as u8);
__init[6] = (((7 as i32)) as u8);
__init[7] = (0 as u8);
__init[8] = (((8 as i32)) as u8);
__init[9] = (((9 as i32)) as u8);
__init[10] = (((10 as i32)) as u8);
__init[11] = (((11 as i32)) as u8);
__init };
    if ((((current_hw_mode) > ((((11 as i32)) as u32)))) || (((new_hw_mode) > ((((11 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    if (((((*((((&raw mut (hw_mode_id_precedence))) as *mut u8)).wrapping_offset((current_hw_mode) as isize))) as i32)) > ((((*((((&raw mut (hw_mode_id_precedence))) as *mut u8)).wrapping_offset((new_hw_mode) as isize))) as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 304
unsafe extern "C" fn select_preferred_hw_mode(mut tgt_hdl: *mut target_psoc_info, mut hw_mode_caps: *mut wlan_psoc_host_hw_mode_caps, mut current_mode: u32) -> u32 {
    let mut preferred_mode: u32 = 0 as u32;
    let mut selected_mode: u32 = current_mode;
    let mut info: *mut tgt_info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
    preferred_mode = target_psoc_get_preferred_hw_mode(tgt_hdl);
    if ((preferred_mode) == ((((12 as i32)) as u32))) {
        let mut new_mode: u32 = (*(hw_mode_caps)).hw_mode_id;
        if new_hw_mode_preferred(selected_mode, new_mode) {
            selected_mode = new_mode;
            qdf_mem_copy((((((&raw mut (*(info)).hw_mode_cap)) as *mut wlan_psoc_host_hw_mode_caps)) as *mut core::ffi::c_void), ((hw_mode_caps) as *const core::ffi::c_void), (((12u64)) as u32));
        }
    } else {
        if ((((preferred_mode) != ((((11 as i32)) as u32)))) && (((preferred_mode) == ((*(hw_mode_caps)).hw_mode_id)))) {
            selected_mode = preferred_mode;
            qdf_mem_copy((((((&raw mut (*(info)).hw_mode_cap)) as *mut wlan_psoc_host_hw_mode_caps)) as *mut core::ffi::c_void), ((hw_mode_caps) as *const core::ffi::c_void), (((12u64)) as u32));
        }
    }
    return selected_mode;
}

// source line 333
unsafe extern "C" fn init_deinit_change_def_hw_mode(mut tgt_hdl: *mut target_psoc_info, mut wmi_handle: *mut wmi_unified) {
    let mut info: *mut tgt_info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
    if ((((((((((*(info)).hw_modes).num_modes) as i32)) == ((1 as i32)))) && ((((*((((&raw mut ((*(info)).hw_modes).hw_mode_ids)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32)))))) && ((!(wmi_service_enabled(wmi_handle, (((85 as i32)) as u32)))))) {
        target_psoc_set_preferred_hw_mode(tgt_hdl, (((12 as i32)) as u32));
    }
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_hw_mode_capability(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut tgt_hdl: *mut target_psoc_info) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut hw_idx: u8 = 0 as u8;
    let mut num_hw_modes: u32 = 0 as u32;
    let mut hw_mode_caps: [wlan_psoc_host_hw_mode_caps; 4] = core::mem::zeroed::<[wlan_psoc_host_hw_mode_caps; 4]>();
    let mut preferred_mode: u32 = 0 as u32;
    let mut selected_mode: u32 = 0 as u32;
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    '__lbl_return_exit: {
        status = (0 as u32);
        selected_mode = (((11 as i32)) as u32);
        info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
        num_hw_modes = ((*(info)).service_ext_param).num_hw_modes;
        if ((num_hw_modes) > ((((4 as i32)) as u32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid num_hw_modes %d\0".as_ptr()) as *const u8), ((b"init_deinit_populate_hw_mode_capability\0".as_ptr()) as *const u8), num_hw_modes);
            return ((22 as i32)).wrapping_neg();
        }
        __qdf_trace_noop((((73 as i32)) as u32), ((b"num_hw_modes %d\0".as_ptr()) as *const u8), num_hw_modes);
        qdf_mem_zero((((((&raw mut (hw_mode_caps))) as *mut [wlan_psoc_host_hw_mode_caps; 4])) as *mut core::ffi::c_void), (((48u64)) as u32));
        ((*(info)).hw_modes).num_modes = (0 as u8);
        ((*(info)).hw_mode_cap).hw_mode_id = (((11 as i32)) as u32);
        {
            hw_idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hw_idx; let __nv = (__old).wrapping_add(1); hw_idx = __nv; __old }; }
                if !(((((hw_idx) as u32)) < (num_hw_modes))) { break '__kf_loop_1; }
                status = ((get_hw_mode(wmi_handle, event, hw_idx, (((((((&raw mut (hw_mode_caps))) as *mut wlan_psoc_host_hw_mode_caps)).wrapping_offset((hw_idx) as isize))) as *mut wlan_psoc_host_hw_mode_caps))) as u32);
                if (status) != 0 {
                    break '__lbl_return_exit;
                }
                if ((((hw_idx) as i32)) < ((11 as i32))) {
                    (*((((&raw mut ((*(info)).hw_modes).hw_mode_ids)) as *mut u32)).wrapping_offset((hw_idx) as isize)) = ((*((((&raw mut (hw_mode_caps))) as *mut wlan_psoc_host_hw_mode_caps)).wrapping_offset((hw_idx) as isize))).hw_mode_id;
                    (*((((&raw mut ((*(info)).hw_modes).phy_bit_map)) as *mut u32)).wrapping_offset((hw_idx) as isize)) = ((*((((&raw mut (hw_mode_caps))) as *mut wlan_psoc_host_hw_mode_caps)).wrapping_offset((hw_idx) as isize))).phy_id_map;
                    { let __lp = ((&raw mut ((*(info)).hw_modes).num_modes)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                status = ((init_deinit_populate_mac_phy_capability(wmi_handle, event, (((((((&raw mut (hw_mode_caps))) as *mut wlan_psoc_host_hw_mode_caps)).wrapping_offset((hw_idx) as isize))) as *mut wlan_psoc_host_hw_mode_caps), info)) as u32);
                if (status) != 0 {
                    break '__lbl_return_exit;
                }
                if ((num_hw_modes) == ((((1 as i32)) as u32))) {
                    init_deinit_change_def_hw_mode(tgt_hdl, wmi_handle);
                }
                selected_mode = select_preferred_hw_mode(tgt_hdl, (((((((&raw mut (hw_mode_caps))) as *mut wlan_psoc_host_hw_mode_caps)).wrapping_offset((hw_idx) as isize))) as *mut wlan_psoc_host_hw_mode_caps), selected_mode);
            }
        }
        preferred_mode = target_psoc_get_preferred_hw_mode(tgt_hdl);
        if ((preferred_mode) == ((((12 as i32)) as u32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Preferred mode is not set, use mode id %d\n\0".as_ptr()) as *const u8), ((b"init_deinit_populate_hw_mode_capability\0".as_ptr()) as *const u8), selected_mode);
            target_psoc_set_preferred_hw_mode(tgt_hdl, selected_mode);
            ((*(info)).target_caps).default_dbs_hw_mode_index = selected_mode;
        }
        status = ((get_sar_version(wmi_handle, event, (((&raw mut (*(info)).service_ext_param)) as *mut wlan_psoc_host_service_ext_param))) as u32);
        __qdf_trace_noop((((73 as i32)) as u32), ((b"sar version %d\0".as_ptr()) as *const u8), ((*(info)).service_ext_param).sar_version);
    } // label: return_exit
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_dbr_ring_cap(mut psoc: *mut wlan_objmgr_psoc, mut handle: *mut wmi_unified, mut event: *mut u8, mut info: *mut tgt_info) -> i32 {
    let mut cap_idx: u8 = 0 as u8;
    let mut num_dbr_ring_caps: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_free_and_return: {
        status = (0 as u32);
        num_dbr_ring_caps = ((*(info)).service_ext_param).num_dbr_ring_caps;
        __qdf_trace_noop((((73 as i32)) as u32), ((b"Num DMA Capabilities = %d\0".as_ptr()) as *const u8), num_dbr_ring_caps);
        if (!((num_dbr_ring_caps) != 0)) {
            return (0 as i32);
        }
        (*(info)).dbr_ring_cap = ((__qdf_mem_malloc((((20u64)).wrapping_mul(((num_dbr_ring_caps) as u64))), ((b"init_deinit_populate_dbr_ring_cap\0".as_ptr()) as *const u8), (((436 as i32)) as u32))) as *mut wlan_psoc_host_dbr_ring_caps);
        if (!(!((*(info)).dbr_ring_cap).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            cap_idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cap_idx; let __nv = (__old).wrapping_add(1); cap_idx = __nv; __old }; }
                if !(((((cap_idx) as u32)) < (num_dbr_ring_caps))) { break '__kf_loop_1; }
                status = wmi_extract_dbr_ring_cap_service_ready_ext(handle, event, cap_idx, (((((*(info)).dbr_ring_cap).wrapping_offset((cap_idx) as isize))) as *mut wlan_psoc_host_dbr_ring_caps));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of DMA cap failed\0".as_ptr()) as *const u8), ((b"init_deinit_populate_dbr_ring_cap\0".as_ptr()) as *const u8));
                    break '__lbl_free_and_return;
                }
            }
        }
        return (0 as i32);
    } // label: free_and_return
    __qdf_mem_free((((*(info)).dbr_ring_cap) as *mut core::ffi::c_void));
    (*(info)).dbr_ring_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_dbr_ring_caps);
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_dbr_ring_cap_ext2(mut psoc: *mut wlan_objmgr_psoc, mut handle: *mut wmi_unified, mut event: *mut u8, mut info: *mut tgt_info) -> i32 {
    let mut cap_idx: u8 = 0 as u8;
    let mut num_dbr_ring_caps: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut param: *mut wlan_psoc_host_dbr_ring_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_dbr_ring_caps);
    '__lbl_free_and_return: {
        status = (0 as u32);
        if (((*(info)).service_ext_param).num_dbr_ring_caps) != 0 {
            __qdf_trace_noop((((73 as i32)) as u32), ((b"dbr_ring_caps already populated\0".as_ptr()) as *const u8));
            ((*(info)).service_ext_param).num_dbr_ring_caps = (0 as u32);
            __qdf_mem_free((((*(info)).dbr_ring_cap) as *mut core::ffi::c_void));
            (*(info)).dbr_ring_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_dbr_ring_caps);
        }
        num_dbr_ring_caps = ((*(info)).service_ext2_param).num_dbr_ring_caps;
        __qdf_trace_noop((((73 as i32)) as u32), ((b"Num DMA Capabilities = %d\0".as_ptr()) as *const u8), num_dbr_ring_caps);
        if (!((num_dbr_ring_caps) != 0)) {
            return (0 as i32);
        }
        (*(info)).dbr_ring_cap = ((__qdf_mem_malloc((((20u64)).wrapping_mul(((num_dbr_ring_caps) as u64))), ((b"init_deinit_populate_dbr_ring_cap_ext2\0".as_ptr()) as *const u8), (((489 as i32)) as u32))) as *mut wlan_psoc_host_dbr_ring_caps);
        if (!(!((*(info)).dbr_ring_cap).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            cap_idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cap_idx; let __nv = (__old).wrapping_add(1); cap_idx = __nv; __old }; }
                if !(((((cap_idx) as u32)) < (num_dbr_ring_caps))) { break '__kf_loop_1; }
                param = (((((*(info)).dbr_ring_cap).wrapping_offset((cap_idx) as isize))) as *mut wlan_psoc_host_dbr_ring_caps);
                status = wmi_extract_dbr_ring_cap_service_ready_ext2(handle, event, cap_idx, param);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of DMA cap failed\0".as_ptr()) as *const u8), ((b"init_deinit_populate_dbr_ring_cap_ext2\0".as_ptr()) as *const u8));
                    break '__lbl_free_and_return;
                }
            }
        }
        return (0 as i32);
    } // label: free_and_return
    __qdf_mem_free((((*(info)).dbr_ring_cap) as *mut core::ffi::c_void));
    (*(info)).dbr_ring_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_dbr_ring_caps);
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_spectral_bin_scale_params(mut psoc: *mut wlan_objmgr_psoc, mut handle: *mut wmi_unified, mut event: *mut u8, mut info: *mut tgt_info) -> i32 {
    let mut param_idx: u8 = 0 as u8;
    let mut num_bin_scaling_params: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_free_and_return: {
        status = (0 as u32);
        num_bin_scaling_params = ((*(info)).service_ext_param).num_bin_scaling_params;
        if (!((num_bin_scaling_params) != 0)) {
            return (0 as i32);
        }
        (*(info)).scaling_params = ((__qdf_mem_malloc((((24u64)).wrapping_mul(((num_bin_scaling_params) as u64))), ((b"init_deinit_populate_spectral_bin_scale_params\0".as_ptr()) as *const u8), (((530 as i32)) as u32))) as *mut wlan_psoc_host_spectral_scaling_params);
        if (!(!((*(info)).scaling_params).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mem alloc for bin scaling params failed\0".as_ptr()) as *const u8), ((b"init_deinit_populate_spectral_bin_scale_params\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        {
            param_idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = param_idx; let __nv = (__old).wrapping_add(1); param_idx = __nv; __old }; }
                if !(((((param_idx) as u32)) < (num_bin_scaling_params))) { break '__kf_loop_1; }
                status = wmi_extract_spectral_scaling_params_service_ready_ext(handle, event, param_idx, (((((*(info)).scaling_params).wrapping_offset((param_idx) as isize))) as *mut wlan_psoc_host_spectral_scaling_params));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of scaling params failed\0".as_ptr()) as *const u8), ((b"init_deinit_populate_spectral_bin_scale_params\0".as_ptr()) as *const u8));
                    break '__lbl_free_and_return;
                }
            }
        }
        return (0 as i32);
    } // label: free_and_return
    __qdf_mem_free((((*(info)).scaling_params) as *mut core::ffi::c_void));
    (*(info)).scaling_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_spectral_scaling_params);
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_twt_cap_ext2(mut psoc: *mut wlan_objmgr_psoc, mut handle: *mut wmi_unified, mut event: *mut u8, mut info: *mut tgt_info) -> i32 {
    let mut param: wmi_twt_cap_bitmap_params = core::mem::zeroed::<wmi_twt_cap_bitmap_params>();
    let mut psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        status = (0 as u32);
        status = wmi_extract_twt_cap_service_ready_ext2(handle, event, (((&raw mut (param))) as *mut wmi_twt_cap_bitmap_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of twt capability failed\0".as_ptr()) as *const u8), ((b"init_deinit_populate_twt_cap_ext2\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
        target_psoc_set_twt_ack_cap(psoc_info, (wmi_twt_cap_bitmap_params::__bf_get_twt_ack_support_cap((((&raw mut (param))) as *const wmi_twt_cap_bitmap_params))) != 0);
        target_psoc_set_twt_wake_dur_and_intvl(psoc_info, (param).min_wake_dur, (param).max_wake_dur, (param).min_wake_intvl, (param).max_wake_intvl);
    } // label: exit
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_rcc_aoa_cap_ext2(mut psoc: *mut wlan_objmgr_psoc, mut handle: *mut wmi_unified, mut event: *mut u8, mut info: *mut tgt_info) -> i32 {
    return (0 as i32);
}

// source line 638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_rcc_aoa_cap_ext2_free(mut tgt_psoc_info: *mut target_psoc_info) -> u32 {
    return (0 as u32);
}

// source line 647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_dbs_or_sbs_cap_ext2(mut psoc: *mut wlan_objmgr_psoc, mut handle: *mut wmi_unified, mut event: *mut u8, mut info: *mut tgt_info) -> i32 {
    let mut sbs_lower_band_end_freq: u32 = 0 as u32;
    let mut psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        status = (0 as u32);
        status = wmi_extract_dbs_or_sbs_cap_service_ready_ext2(handle, event, (((&raw mut (sbs_lower_band_end_freq))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of twt capability failed\0".as_ptr()) as *const u8), ((b"init_deinit_populate_dbs_or_sbs_cap_ext2\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
        target_psoc_set_sbs_lower_band_end(psoc_info, sbs_lower_band_end_freq);
    } // label: exit
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_sap_coex_capability(mut psoc: *mut wlan_objmgr_psoc, mut handle: *mut wmi_unified, mut event: *mut u8) -> i32 {
    let mut sap_coex_fixed_chan_cap: wmi_host_coex_fix_chan_cap = core::mem::zeroed::<wmi_host_coex_fix_chan_cap>();
    let mut psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        qdf_mem_zero((((((&raw mut (sap_coex_fixed_chan_cap))) as *mut wmi_host_coex_fix_chan_cap)) as *mut core::ffi::c_void), (((4u64)) as u32));
        status = wmi_extract_sap_coex_cap_service_ready_ext2(handle, event, (((&raw mut (sap_coex_fixed_chan_cap))) as *mut wmi_host_coex_fix_chan_cap));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of sap_coex_chan_pref cap failed\0".as_ptr()) as *const u8), ((b"init_deinit_populate_sap_coex_capability\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
        target_psoc_set_sap_coex_fixed_chan_cap(psoc_info, (!((!(((sap_coex_fixed_chan_cap).fix_chan_priority) != 0)))));
    } // label: exit
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 693
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_aux_dev_cap_ext2(mut psoc: *mut wlan_objmgr_psoc, mut handle: *mut wmi_unified, mut event: *mut u8, mut info: *mut tgt_info) -> i32 {
    let mut cap_idx: u8 = 0 as u8;
    let mut num_aux_dev_caps: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut param: *mut wlan_psoc_host_aux_dev_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_aux_dev_caps);
    '__lbl_free_and_return: {
        status = (0 as u32);
        num_aux_dev_caps = ((*(info)).service_ext2_param).num_aux_dev_caps;
        qdf_trace_msg((((73 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: num_aux_dev_caps = %d\0".as_ptr()) as *const u8), ((b"init_deinit_populate_aux_dev_cap_ext2\0".as_ptr()) as *const u8), num_aux_dev_caps);
        if (!((num_aux_dev_caps) != 0)) {
            return (0 as i32);
        }
        (*(info)).aux_dev_caps = ((__qdf_mem_malloc((((20u64)).wrapping_mul(((num_aux_dev_caps) as u64))), ((b"init_deinit_populate_aux_dev_cap_ext2\0".as_ptr()) as *const u8), (((711 as i32)) as u32))) as *mut wlan_psoc_host_aux_dev_caps);
        if (!(!((*(info)).aux_dev_caps).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            cap_idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cap_idx; let __nv = (__old).wrapping_add(1); cap_idx = __nv; __old }; }
                if !(((((cap_idx) as u32)) < (num_aux_dev_caps))) { break '__kf_loop_1; }
                param = (((((*(info)).aux_dev_caps).wrapping_offset((cap_idx) as isize))) as *mut wlan_psoc_host_aux_dev_caps);
                status = wmi_extract_aux_dev_cap_service_ready_ext2(handle, event, cap_idx, param);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of aux dev cap failed\0".as_ptr()) as *const u8), ((b"init_deinit_populate_aux_dev_cap_ext2\0".as_ptr()) as *const u8));
                    break '__lbl_free_and_return;
                }
            }
        }
        return (0 as i32);
    } // label: free_and_return
    __qdf_mem_free((((*(info)).aux_dev_caps) as *mut core::ffi::c_void));
    (*(info)).aux_dev_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_aux_dev_caps);
    ((*(info)).service_ext2_param).num_aux_dev_caps = (0 as u32);
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_dbr_ring_cap_free(mut tgt_psoc_info: *mut target_psoc_info) -> u32 {
    let mut status: u32 = (0 as u32);
    if !(((*(tgt_psoc_info)).info).dbr_ring_cap).is_null() {
        __qdf_mem_free(((((*(tgt_psoc_info)).info).dbr_ring_cap) as *mut core::ffi::c_void));
        ((*(tgt_psoc_info)).info).dbr_ring_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_dbr_ring_caps);
    }
    return status;
}

// source line 753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_spectral_scaling_params_free(mut tgt_psoc_info: *mut target_psoc_info) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    if !(((*(tgt_psoc_info)).info).scaling_params).is_null() {
        __qdf_mem_free(((((*(tgt_psoc_info)).info).scaling_params) as *mut core::ffi::c_void));
        ((*(tgt_psoc_info)).info).scaling_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_spectral_scaling_params);
        status = (0 as u32);
    }
    return status;
}

// source line 769
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_aux_dev_cap_free(mut tgt_psoc_info: *mut target_psoc_info) -> u32 {
    let mut status: u32 = (0 as u32);
    if !(((*(tgt_psoc_info)).info).aux_dev_caps).is_null() {
        __qdf_mem_free(((((*(tgt_psoc_info)).info).aux_dev_caps) as *mut core::ffi::c_void));
        ((*(tgt_psoc_info)).info).aux_dev_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_aux_dev_caps);
    }
    return status;
}

// source line 835
unsafe extern "C" fn init_deinit_update_phy_reg_cap(mut psoc: *mut wlan_objmgr_psoc, mut info: *mut tgt_info, mut reg_cap: *mut wlan_psoc_host_hal_reg_capabilities_ext) {
}

// source line 853
unsafe extern "C" fn init_deinit_fill_host_reg_cap(mut cap: *mut wlan_psoc_hal_reg_capability, mut reg_cap: *mut wlan_psoc_host_hal_reg_capabilities_ext) {
    (*(reg_cap)).phy_id = (0 as u32);
    (*(reg_cap)).eeprom_reg_domain = (*(cap)).eeprom_rd;
    (*(reg_cap)).eeprom_reg_domain_ext = (*(cap)).eeprom_rd_ext;
    (*(reg_cap)).regcap1 = (*(cap)).regcap1;
    (*(reg_cap)).regcap2 = (*(cap)).regcap2;
    (*(reg_cap)).wireless_modes = (((*(cap)).wireless_modes) as u64);
    (*(reg_cap)).low_2ghz_chan = (*(cap)).low_2ghz_chan;
    (*(reg_cap)).high_2ghz_chan = (*(cap)).high_2ghz_chan;
    (*(reg_cap)).low_5ghz_chan = (*(cap)).low_5ghz_chan;
    (*(reg_cap)).high_5ghz_chan = (*(cap)).high_5ghz_chan;
}

// source line 870
unsafe extern "C" fn init_deinit_populate_tgt_ext_param(mut info: *mut tgt_info, mut cap: *mut wlan_psoc_host_hal_reg_capabilities_ext) {
    let mut ext_param: *mut wlan_psoc_host_service_ext_param = (((&raw mut (*(info)).service_ext_param)) as *mut wlan_psoc_host_service_ext_param);
    (*(ext_param)).wireless_modes = (*(cap)).wireless_modes;
    (*(ext_param)).low_2ghz_chan = (*(cap)).low_2ghz_chan;
    (*(ext_param)).high_2ghz_chan = (*(cap)).high_2ghz_chan;
    (*(ext_param)).low_5ghz_chan = (*(cap)).low_5ghz_chan;
    (*(ext_param)).high_5ghz_chan = (*(cap)).high_5ghz_chan;
}

// source line 884
unsafe extern "C" fn init_deinit_populate_tgt_ext2_param(mut info: *mut tgt_info, mut cap: *mut wlan_psoc_host_hal_reg_capabilities_ext2) {
    let mut ext2_param: *mut wlan_psoc_host_service_ext2_param = (((&raw mut (*(info)).service_ext2_param)) as *mut wlan_psoc_host_service_ext2_param);
    (*(ext2_param)).wireless_modes_ext = (*(cap)).wireless_modes_ext;
    (*(ext2_param)).low_2ghz_chan_ext = (*(cap)).low_2ghz_chan_ext;
    (*(ext2_param)).high_2ghz_chan_ext = (*(cap)).high_2ghz_chan_ext;
    (*(ext2_param)).low_5ghz_chan_ext = (*(cap)).low_5ghz_chan_ext;
    (*(ext2_param)).high_5ghz_chan_ext = (*(cap)).high_5ghz_chan_ext;
}

// source line 897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_phy_reg_cap(mut psoc: *mut wlan_objmgr_psoc, mut handle: *mut wmi_unified, mut event: *mut u8, mut info: *mut tgt_info, mut service_ready: bool) -> i32 {
    let mut reg_idx: u8 = 0 as u8;
    let mut num_phy_reg_cap: u32 = 0 as u32;
    let mut status: u32 = (0 as u32);
    let mut cap: wlan_psoc_hal_reg_capability = core::mem::zeroed::<wlan_psoc_hal_reg_capability>();
    let mut reg_cap: [wlan_psoc_host_hal_reg_capabilities_ext; 3] = { let mut __init: [wlan_psoc_host_hal_reg_capabilities_ext; 3] = core::mem::zeroed();
__init[0].phy_id = (0 as u32);
__init };
    if service_ready {
        status = wmi_extract_hal_reg_cap(handle, ((event) as *mut core::ffi::c_void), (((&raw mut (cap))) as *mut wlan_psoc_hal_reg_capability));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse hal reg cap\0".as_ptr()) as *const u8), ((b"init_deinit_populate_phy_reg_cap\0".as_ptr()) as *const u8));
            return qdf_status_to_os_return(status);
        }
        ((*(info)).service_ext_param).num_phy = (((1 as i32)) as u32);
        num_phy_reg_cap = (((1 as i32)) as u32);
        init_deinit_fill_host_reg_cap((((&raw mut (cap))) as *mut wlan_psoc_hal_reg_capability), (((((((&raw mut (reg_cap))) as *mut wlan_psoc_host_hal_reg_capabilities_ext)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_psoc_host_hal_reg_capabilities_ext));
        init_deinit_populate_tgt_ext_param(info, (((((((&raw mut (reg_cap))) as *mut wlan_psoc_host_hal_reg_capabilities_ext)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_psoc_host_hal_reg_capabilities_ext));
        __qdf_trace_noop((((73 as i32)) as u32), ((b"FW wireless modes 0x%llx\0".as_ptr()) as *const u8), ((*((((&raw mut (reg_cap))) as *mut wlan_psoc_host_hal_reg_capabilities_ext)).wrapping_offset(((0 as i32)) as isize))).wireless_modes);
    } else {
        num_phy_reg_cap = ((*(info)).service_ext_param).num_phy;
        if ((num_phy_reg_cap) > ((((3 as i32)) as u32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid num_phy_reg_cap %d\0".as_ptr()) as *const u8), ((b"init_deinit_populate_phy_reg_cap\0".as_ptr()) as *const u8), num_phy_reg_cap);
            return ((22 as i32)).wrapping_neg();
        }
        __qdf_trace_noop((((73 as i32)) as u32), ((b"num_phy_reg_cap %d\0".as_ptr()) as *const u8), num_phy_reg_cap);
        {
            reg_idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = reg_idx; let __nv = (__old).wrapping_add(1); reg_idx = __nv; __old }; }
                if !(((((reg_idx) as u32)) < (num_phy_reg_cap))) { break '__kf_loop_1; }
                status = wmi_extract_reg_cap_service_ready_ext(handle, event, reg_idx, (((((((&raw mut (reg_cap))) as *mut wlan_psoc_host_hal_reg_capabilities_ext)).wrapping_offset((reg_idx) as isize))) as *mut wlan_psoc_host_hal_reg_capabilities_ext));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse reg cap\0".as_ptr()) as *const u8), ((b"init_deinit_populate_phy_reg_cap\0".as_ptr()) as *const u8));
                    return qdf_status_to_os_return(status);
                }
            }
        }
    }
    init_deinit_update_phy_reg_cap(psoc, info, (((&raw mut (reg_cap))) as *mut wlan_psoc_host_hal_reg_capabilities_ext));
    status = ucfg_reg_set_hal_reg_cap(psoc, (((&raw mut (reg_cap))) as *mut wlan_psoc_host_hal_reg_capabilities_ext), ((num_phy_reg_cap) as u16));
    return qdf_status_to_os_return(status);
}

// source line 946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_mac_phy_cap_ext2(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut info: *mut tgt_info) -> i32 {
    let mut num_hw_modes: u32 = 0 as u32;
    let mut hw_idx: u8 = 0 as u8;
    let mut hw_mode_id: u32 = 0 as u32;
    let mut phy_bit_map: u32 = 0 as u32;
    let mut phy_id: u8 = 0 as u8;
    let mut mac_phy_count: u8 = (0 as u8);
    let mut status: u32 = (0 as u32);
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut mac_phy_caps_ext2: *mut wlan_psoc_host_mac_phy_caps_ext2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps_ext2);
    if (!(!(event).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    num_hw_modes = ((((*(info)).hw_modes).num_modes) as u32);
    {
        hw_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hw_idx; let __nv = (__old).wrapping_add(1); hw_idx = __nv; __old }; }
            if !(((((hw_idx) as u32)) < (num_hw_modes))) { break '__kf_loop_1; }
            hw_mode_id = (*((((&raw mut ((*(info)).hw_modes).hw_mode_ids)) as *mut u32)).wrapping_offset((hw_idx) as isize));
            phy_bit_map = (*((((&raw mut ((*(info)).hw_modes).phy_bit_map)) as *mut u32)).wrapping_offset((hw_idx) as isize));
            phy_id = ((((*((((&raw mut (*(info)).mac_phy_cap)) as *mut wlan_psoc_host_mac_phy_caps)).wrapping_offset((mac_phy_count) as isize))).phy_id) as u8);
            '__kf_loop_2: while (phy_bit_map) != 0 {
                if ((((mac_phy_count) as i32)) >= ((((*(info)).total_mac_phy_cnt) as i32))) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: total MAC PHY count exceeds max limit %d, mac_phy_count = %d\0".as_ptr()) as *const u8), ((b"init_deinit_populate_mac_phy_cap_ext2\0".as_ptr()) as *const u8), (((*(info)).total_mac_phy_cnt) as i32), ((mac_phy_count) as i32));
                    return ((22 as i32)).wrapping_neg();
                }
                mac_phy_cap = (((((((&raw mut (*(info)).mac_phy_cap)) as *mut wlan_psoc_host_mac_phy_caps)).wrapping_offset((mac_phy_count) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
                mac_phy_caps_ext2 = (((((((&raw mut (*(info)).mac_phy_caps_ext2)) as *mut wlan_psoc_host_mac_phy_caps_ext2)).wrapping_offset((mac_phy_count) as isize))) as *mut wlan_psoc_host_mac_phy_caps_ext2);
                status = wmi_extract_mac_phy_cap_service_ready_ext2(wmi_handle, event, ((hw_mode_id) as u8), phy_id, (*(mac_phy_cap)).phy_idx, mac_phy_caps_ext2);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse mac phy capability ext2\0".as_ptr()) as *const u8), ((b"init_deinit_populate_mac_phy_cap_ext2\0".as_ptr()) as *const u8));
                    return qdf_status_to_os_return(status);
                }
                { let __lp = ((&raw mut ((*(mac_phy_cap)).reg_cap_ext).wireless_modes)) as *mut u64; let __old = *__lp; let __nv = (__old | (((*(mac_phy_caps_ext2).wrapping_offset((phy_id) as isize))).wireless_modes_ext)); *__lp = __nv; __nv };
                { let __old = mac_phy_count; let __nv = (__old).wrapping_add(1); mac_phy_count = __nv; __old };
                { let __old = phy_bit_map; let __nv = (__old & (((phy_bit_map).wrapping_sub((((1 as i32)) as u32))))); phy_bit_map = __nv; __nv };
                { let __old = phy_id; let __nv = (__old).wrapping_add(1); phy_id = __nv; __old };
            }
        }
    }
    return (0 as i32);
}

// source line 1003
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_hal_reg_cap_ext2(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut info: *mut tgt_info) -> i32 {
    let mut reg_cap: [wlan_psoc_host_hal_reg_capabilities_ext2; 3] = { let mut __init: [wlan_psoc_host_hal_reg_capabilities_ext2; 3] = core::mem::zeroed();
__init[0].phy_id = (0 as u32);
__init };
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut num_phy_reg_cap: u32 = 0 as u32;
    let mut reg_idx: u8 = 0 as u8;
    let mut status: u32 = (0 as u32);
    if (!(!(event).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: event buffer is null\0".as_ptr()) as *const u8), ((b"init_deinit_populate_hal_reg_cap_ext2\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl((*(wmi_handle)).scn_handle);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"init_deinit_populate_hal_reg_cap_ext2\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    num_phy_reg_cap = ((*(info)).service_ext_param).num_phy;
    if ((num_phy_reg_cap) > ((((3 as i32)) as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid num_phy_reg_cap %d\0".as_ptr()) as *const u8), ((b"init_deinit_populate_hal_reg_cap_ext2\0".as_ptr()) as *const u8), num_phy_reg_cap);
        return ((22 as i32)).wrapping_neg();
    }
    {
        reg_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = reg_idx; let __nv = (__old).wrapping_add(1); reg_idx = __nv; __old }; }
            if !(((((reg_idx) as u32)) < (num_phy_reg_cap))) { break '__kf_loop_1; }
            status = wmi_extract_hal_reg_cap_ext2(wmi_handle, ((event) as *mut core::ffi::c_void), reg_idx, (((((((&raw mut (reg_cap))) as *mut wlan_psoc_host_hal_reg_capabilities_ext2)).wrapping_offset((reg_idx) as isize))) as *mut wlan_psoc_host_hal_reg_capabilities_ext2));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to parse hal reg cap ext2\0".as_ptr()) as *const u8), ((b"init_deinit_populate_hal_reg_cap_ext2\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return(status);
            }
            init_deinit_populate_tgt_ext2_param(info, (((((((&raw mut (reg_cap))) as *mut wlan_psoc_host_hal_reg_capabilities_ext2)).wrapping_offset((reg_idx) as isize))) as *mut wlan_psoc_host_hal_reg_capabilities_ext2));
            status = ucfg_reg_update_hal_cap_wireless_modes(psoc, ((*((((&raw mut (reg_cap))) as *mut wlan_psoc_host_hal_reg_capabilities_ext2)).wrapping_offset((reg_idx) as isize))).wireless_modes_ext, reg_idx);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update hal reg cap\0".as_ptr()) as *const u8), ((b"init_deinit_populate_hal_reg_cap_ext2\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return(status);
            }
        }
    }
    status = ((get_sar_flag(wmi_handle, event, (((&raw mut (*(info)).service_ext2_param)) as *mut wlan_psoc_host_service_ext2_param))) as u32);
    return (0 as i32);
}

// source line 1054
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_scan_radio_cap_ext2(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut info: *mut tgt_info) -> i32 {
    let mut param: *mut wlan_psoc_host_scan_radio_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_scan_radio_caps);
    let mut num_scan_radio_caps: u32 = 0 as u32;
    let mut cap_idx: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_free_and_return: {
        if (!(!(event).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid event buffer\0".as_ptr()) as *const u8), ((b"init_deinit_populate_scan_radio_cap_ext2\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        num_scan_radio_caps = ((((*(info)).service_ext2_param).num_scan_radio_caps) as u32);
        __qdf_trace_noop((((73 as i32)) as u32), ((b"num scan radio capabilities = %d\0".as_ptr()) as *const u8), num_scan_radio_caps);
        if (!((num_scan_radio_caps) != 0)) {
            return (0 as i32);
        }
        (*(info)).scan_radio_caps = ((__qdf_mem_malloc((((8u64)).wrapping_mul(((num_scan_radio_caps) as u64))), ((b"init_deinit_populate_scan_radio_cap_ext2\0".as_ptr()) as *const u8), (((1077 as i32)) as u32))) as *mut wlan_psoc_host_scan_radio_caps);
        if (!(!((*(info)).scan_radio_caps).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory for scan radio caps\0".as_ptr()) as *const u8), ((b"init_deinit_populate_scan_radio_cap_ext2\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        {
            cap_idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cap_idx; let __nv = (__old).wrapping_add(1); cap_idx = __nv; __old }; }
                if !(((((cap_idx) as u32)) < (num_scan_radio_caps))) { break '__kf_loop_1; }
                param = (((((*(info)).scan_radio_caps).wrapping_offset((cap_idx) as isize))) as *mut wlan_psoc_host_scan_radio_caps);
                status = wmi_extract_scan_radio_cap_service_ready_ext2(wmi_handle, event, cap_idx, param);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of scan radio cap failed\0".as_ptr()) as *const u8), ((b"init_deinit_populate_scan_radio_cap_ext2\0".as_ptr()) as *const u8));
                    break '__lbl_free_and_return;
                }
            }
        }
        return (0 as i32);
    } // label: free_and_return
    __qdf_mem_free((((*(info)).scan_radio_caps) as *mut core::ffi::c_void));
    (*(info)).scan_radio_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_scan_radio_caps);
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 1103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_scan_radio_cap_free(mut tgt_psoc_info: *mut target_psoc_info) -> u32 {
    __qdf_mem_free(((((*(tgt_psoc_info)).info).scan_radio_caps) as *mut core::ffi::c_void));
    ((*(tgt_psoc_info)).info).scan_radio_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_scan_radio_caps);
    return (0 as u32);
}

// source line 1114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_populate_msdu_idx_qtype_map_ext2(mut wmi_handle: *mut wmi_unified, mut event: *mut u8, mut info: *mut tgt_info) -> i32 {
    let mut msdu_qtype: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut num_msdu_idx_qtype_map: u32 = 0 as u32;
    let mut msdu_idx: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_free_and_return: {
        if (!(!(event).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid event buffer\0".as_ptr()) as *const u8), ((b"init_deinit_populate_msdu_idx_qtype_map_ext2\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        num_msdu_idx_qtype_map = ((*(info)).service_ext2_param).num_msdu_idx_qtype_map;
        __qdf_trace_noop((((73 as i32)) as u32), ((b"num msdu_idx to qtype map = %d\0".as_ptr()) as *const u8), num_msdu_idx_qtype_map);
        if (!((num_msdu_idx_qtype_map) != 0)) {
            return (0 as i32);
        }
        (*(info)).msdu_idx_qtype_map = ((__qdf_mem_malloc((((1u64)).wrapping_mul(((num_msdu_idx_qtype_map) as u64))), ((b"init_deinit_populate_msdu_idx_qtype_map_ext2\0".as_ptr()) as *const u8), (((1137 as i32)) as u32))) as *mut u8);
        if (!(!((*(info)).msdu_idx_qtype_map).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory for msdu idx qtype map\0".as_ptr()) as *const u8), ((b"init_deinit_populate_msdu_idx_qtype_map_ext2\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        {
            msdu_idx = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = msdu_idx; let __nv = (__old).wrapping_add(1); msdu_idx = __nv; __old }; }
                if !(((((msdu_idx) as u32)) < (num_msdu_idx_qtype_map))) { break '__kf_loop_1; }
                msdu_qtype = (((((*(info)).msdu_idx_qtype_map).wrapping_offset((msdu_idx) as isize))) as *mut u8);
                status = wmi_extract_msdu_idx_qtype_map_service_ready_ext2(wmi_handle, event, msdu_idx, msdu_qtype);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Extraction of msdu idx qtype map failed\0".as_ptr()) as *const u8), ((b"init_deinit_populate_msdu_idx_qtype_map_ext2\0".as_ptr()) as *const u8));
                    break '__lbl_free_and_return;
                }
            }
        }
        return (0 as i32);
    } // label: free_and_return
    __qdf_mem_free((((*(info)).msdu_idx_qtype_map) as *mut core::ffi::c_void));
    (*(info)).msdu_idx_qtype_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 1163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_msdu_idx_qtype_map_free(mut tgt_psoc_info: *mut target_psoc_info) -> u32 {
    __qdf_mem_free(((((*(tgt_psoc_info)).info).msdu_idx_qtype_map) as *mut core::ffi::c_void));
    ((*(tgt_psoc_info)).info).msdu_idx_qtype_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    return (0 as u32);
}

// source line 1174
unsafe extern "C" fn init_deinit_regdmn_160mhz_support(mut hal_cap: *mut wlan_psoc_host_hal_reg_capabilities_ext) -> bool {
    return (((((*(hal_cap)).wireless_modes) & ((2097152 as u64)))) != ((0 as u64)));
}

// source line 1181
unsafe extern "C" fn init_deinit_regdmn_80p80mhz_support(mut hal_cap: *mut wlan_psoc_host_hal_reg_capabilities_ext) -> bool {
    return (((((*(hal_cap)).wireless_modes) & ((4194304 as u64)))) != ((0 as u64)));
}

// source line 1188
unsafe extern "C" fn init_deinit_vht_160mhz_is_supported(mut vhtcap: u32) -> bool {
    return ((((vhtcap) & ((((4 as i32)) as u32)))) != ((0 as u32)));
}

// source line 1193
unsafe extern "C" fn init_deinit_vht_80p80mhz_is_supported(mut vhtcap: u32) -> bool {
    return ((((vhtcap) & ((((8 as i32)) as u32)))) != ((0 as u32)));
}

// source line 1198
unsafe extern "C" fn init_deinit_vht_160mhz_shortgi_is_supported(mut vhtcap: u32) -> bool {
    return ((((vhtcap) & ((((64 as i32)) as u32)))) != ((0 as u32)));
}

// source line 1203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_validate_160_80p80_fw_caps(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) -> u32 {
    let mut wireless_mode_160mhz: bool = ((0 as i32)) != 0;
    let mut wireless_mode_80p80mhz: bool = ((0 as i32)) != 0;
    let mut vhtcap_160mhz: bool = ((0 as i32)) != 0;
    let mut vhtcap_80p80_160mhz: bool = ((0 as i32)) != 0;
    let mut vhtcap_160mhz_sgi: bool = ((0 as i32)) != 0;
    let mut valid: bool = ((0 as i32)) != 0;
    let mut reg_cap: *mut wlan_psoc_host_hal_reg_capabilities_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_hal_reg_capabilities_ext);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null in validate 160n80p80 cap check\0".as_ptr()) as *const u8), ((b"init_deinit_validate_160_80p80_fw_caps\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_psoc_get_wmi_hdl(tgt_hdl);
    if ((((((((((((((*(tgt_hdl)).info).target_type) == ((((20 as i32)) as u32)))) || (((((*(tgt_hdl)).info).target_type) == ((((24 as i32)) as u32)))))) || (((((*(tgt_hdl)).info).target_type) == ((((30 as i32)) as u32)))))) || (((((*(tgt_hdl)).info).target_type) == ((((36 as i32)) as u32)))))) || (((((*(tgt_hdl)).info).target_type) == ((((21 as i32)) as u32)))))) || (((((*(tgt_hdl)).info).target_type) == ((((39 as i32)) as u32))))) {
        return (0 as u32);
    }
    reg_cap = ucfg_reg_get_hal_reg_cap(psoc);
    if (!(!(reg_cap).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg cap is NULL\0".as_ptr()) as *const u8), ((b"init_deinit_validate_160_80p80_fw_caps\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wireless_mode_160mhz = init_deinit_regdmn_160mhz_support(reg_cap);
    wireless_mode_80p80mhz = init_deinit_regdmn_80p80mhz_support(reg_cap);
    vhtcap_160mhz = init_deinit_vht_160mhz_is_supported((((*(tgt_hdl)).info).target_caps).vht_cap_info);
    vhtcap_80p80_160mhz = init_deinit_vht_80p80mhz_is_supported((((*(tgt_hdl)).info).target_caps).vht_cap_info);
    vhtcap_160mhz_sgi = init_deinit_vht_160mhz_shortgi_is_supported((((*(tgt_hdl)).info).target_caps).vht_cap_info);
    if (!((((((((((wireless_mode_160mhz) as i32)) != 0) || ((((wireless_mode_80p80mhz) as i32)) != 0))) || ((((vhtcap_160mhz) as i32)) != 0))) || ((((vhtcap_80p80_160mhz) as i32)) != 0)))) {
        valid = ((0 as i32)) != 0;
    } else {
        if (((((((((wireless_mode_160mhz) as i32)) != 0) && ((!(wireless_mode_80p80mhz))))) && ((((vhtcap_160mhz) as i32)) != 0))) && ((!(vhtcap_80p80_160mhz)))) {
            valid = ((0 as i32)) != 0;
        } else {
            if (((((((((wireless_mode_160mhz) as i32)) != 0) && ((((wireless_mode_80p80mhz) as i32)) != 0))) && ((!(vhtcap_160mhz))))) && ((((vhtcap_160mhz_sgi) as i32)) != 0)) {
                valid = ((0 as i32)) != 0;
            }
        }
    }
    if ((((valid) as i32)) == ((0 as i32))) {
        if (((((vhtcap_160mhz_sgi) as i32)) != 0) && ((!((((((vhtcap_160mhz) as i32)) != 0) || ((((vhtcap_80p80_160mhz) as i32)) != 0)))))) {
            valid = ((16 as i32)) != 0;
        }
    }
    if ((((valid) as i32)) != ((0 as i32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid 160/80+80 MHz config specified by FW. Take care of it first\0".as_ptr()) as *const u8), ((b"init_deinit_validate_160_80p80_fw_caps\0".as_ptr()) as *const u8));
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless_mode_160mhz: %d, wireless_mode_80p80mhz: %d\0".as_ptr()) as *const u8), ((b"init_deinit_validate_160_80p80_fw_caps\0".as_ptr()) as *const u8), ((wireless_mode_160mhz) as i32), ((wireless_mode_80p80mhz) as i32));
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vhtcap_160mhz: %d, vhtcap_80p80_160mhz: %d,vhtcap_160mhz_sgi: %d\0".as_ptr()) as *const u8), ((b"init_deinit_validate_160_80p80_fw_caps\0".as_ptr()) as *const u8), ((vhtcap_160mhz) as i32), ((vhtcap_80p80_160mhz) as i32), ((vhtcap_160mhz_sgi) as i32));
    }
    return ((valid) as u32);
}

// source line 1318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_chainmask_config(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) {
    (((*(tgt_hdl)).info).wlan_res_cfg).tx_chain_mask = (((((((1 as i32)) << (((((*(tgt_hdl)).info).target_caps).num_rf_chains) as u32))).wrapping_sub((1 as i32)))) as u32);
    (((*(tgt_hdl)).info).wlan_res_cfg).rx_chain_mask = (((((((1 as i32)) << (((((*(tgt_hdl)).info).target_caps).num_rf_chains) as u32))).wrapping_sub((1 as i32)))) as u32);
}

// source line 1328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_is_service_ext_msg(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc target_psoc_info is null in service ext msg\0".as_ptr()) as *const u8), ((b"init_deinit_is_service_ext_msg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_psoc_get_wmi_hdl(tgt_hdl);
    if wmi_service_enabled(wmi_handle, (((92 as i32)) as u32)) {
        return (0 as u32);
    } else {
        return (((16 as i32)) as u32);
    }
    0 as u32
}

// source line 1348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_is_preferred_hw_mode_supported(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) -> bool {
    let mut i: u16 = 0 as u16;
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc target_psoc_info is null in service ext msg\0".as_ptr()) as *const u8), ((b"init_deinit_is_preferred_hw_mode_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
    if (((*(info)).preferred_hw_mode) == ((((11 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    if (wlan_psoc_nif_feat_cap_get(psoc, (((33554432 as i32)) as u32))) != 0 {
        if (!((wlan_psoc_nif_fw_ext_cap_get(psoc, (((524288 as i32)) as u32))) != 0)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI service bit for DYNAMIC HW mode is not set!\0".as_ptr()) as *const u8), ((b"init_deinit_is_preferred_hw_mode_supported\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((target_psoc_get_total_mac_phy_cnt(tgt_hdl)) as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(info)).mac_phy_cap)) as *mut wlan_psoc_host_mac_phy_caps)).wrapping_offset((i) as isize))).hw_mode_id) == ((*(info)).preferred_hw_mode)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_wakeup_host_wait(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) {
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc target_psoc_info is null in target ready\0".as_ptr()) as *const u8), ((b"init_deinit_wakeup_host_wait\0".as_ptr()) as *const u8));
        return;
    }
    qdf_event_set((((&raw mut ((*(tgt_hdl)).info).event)) as *mut qdf_evt));
}

