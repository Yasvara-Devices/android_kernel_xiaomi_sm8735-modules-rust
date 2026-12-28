// ===========================================================================
// LAYER 1: Module Core Logic — init_cmd_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/src/init_cmd_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 55
unsafe extern "C" fn init_deinit_alloc_host_mem_chunk(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info, mut req_id: u32, mut idx: u32, mut num_units: u32, mut unit_len: u32, mut num_unit_info: u32) -> u32 {
    let mut paddr: u64 = 0 as u64;
    let mut ichunk: u32 = (0 as u32);
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    let mut qdf_dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
    if (((!((num_units) != 0))) || ((!((unit_len) != 0)))) {
        return (0 as u32);
    }
    qdf_dev = wlan_psoc_get_qdf_dev(psoc);
    if (!(!(qdf_dev).is_null())) {
        return (0 as u32);
    }
    if (!((((((num_unit_info) & ((((8 as i32)) as u32)))) != 0) && (((((((((req_id) == ((((2 as i32)) as u32)))) || (((req_id) == ((((3 as i32)) as u32)))))) || (((req_id) == ((((4 as i32)) as u32)))))) || (((req_id) == ((((9 as i32)) as u32))))))))) {
        ichunk = ((((num_units).wrapping_mul(unit_len))) >> (((18 as i32)) as u32));
        if (ichunk) != 0 {
            num_units = { let __a: u32 = num_units; let __b: u32 = ((ichunk).wrapping_add((((1 as i32)) as u32))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
    }
    ((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__kf_loop_1: while (((!(!(((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).vaddr).is_null()))) && ((num_units) != 0)) {
        ((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).vaddr = ((__qdf_mem_alloc_consistent(qdf_dev, (((*(qdf_dev)).dev) as *mut core::ffi::c_void), ((((num_units).wrapping_mul(unit_len))) as u64), (((&raw mut (paddr))) as *mut u64), ((b"init_deinit_alloc_host_mem_chunk\0".as_ptr()) as *const u8), (((92 as i32)) as u32))) as *mut u32);
        if (!(!(((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).vaddr).is_null())) {
            if (((num_unit_info) & ((((8 as i32)) as u32)))) != 0 {
                num_units = (0 as u32);
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mem chink alloc failed for %d\0".as_ptr()) as *const u8), ((b"init_deinit_alloc_host_mem_chunk\0".as_ptr()) as *const u8), idx);
                break '__kf_loop_1;
            }
            num_units = ((num_units) >> (((1 as i32)) as u32));
        } else {
            ((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).paddr = paddr;
            ((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).len = ((num_units).wrapping_mul(unit_len));
            ((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).req_id = req_id;
        }
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"req_id %d idx %d num_units %d unit_len %d\0".as_ptr()) as *const u8), req_id, idx, num_units, unit_len);
    return num_units;
}

// source line 132
unsafe extern "C" fn init_deinit_alloc_host_mem(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info, mut req_id: u32, mut num_units: u32, mut unit_len: u32, mut num_unit_info: u32) -> u32 {
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    let mut remaining_units: u32 = 0 as u32;
    let mut allocated_units: u32 = (0 as u32);
    let mut idx: u32 = 0 as u32;
    info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
    unit_len = ((((unit_len).wrapping_add((((3 as i32)) as u32)))) & ((((!((3 as i32)))) as u32)));
    idx = (*(info)).num_mem_chunks;
    remaining_units = num_units;
    '__kf_loop_1: while (remaining_units) != 0 {
        if ((idx) == ((((32 as i32)) as u32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: REACHED MAX CHUNK LIMIT for mem units %d\0".as_ptr()) as *const u8), ((b"init_deinit_alloc_host_mem\0".as_ptr()) as *const u8), num_units);
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unit len %d requested by FW, only allocated %d\0".as_ptr()) as *const u8), ((b"init_deinit_alloc_host_mem\0".as_ptr()) as *const u8), unit_len, ((num_units).wrapping_sub(remaining_units)));
            (*(info)).num_mem_chunks = idx;
            return (((16 as i32)) as u32);
        }
        if ((!((*(tgt_hdl)).tif_ops).is_null()) && (((*((*(tgt_hdl)).tif_ops)).mem_mgr_alloc_chunk).is_some())) {
            allocated_units = (((*((*(tgt_hdl)).tif_ops)).mem_mgr_alloc_chunk).unwrap_unchecked())(psoc, tgt_hdl, req_id, idx, remaining_units, unit_len, num_unit_info);
        } else {
            allocated_units = init_deinit_alloc_host_mem_chunk(psoc, tgt_hdl, req_id, idx, remaining_units, unit_len, num_unit_info);
        }
        if ((allocated_units) == ((0 as u32))) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FAILED TO ALLOC mem unit len %d\0".as_ptr()) as *const u8), ((b"init_deinit_alloc_host_mem\0".as_ptr()) as *const u8), unit_len);
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: units requested %d units allocated %d\0".as_ptr()) as *const u8), ((b"init_deinit_alloc_host_mem\0".as_ptr()) as *const u8), num_units, ((num_units).wrapping_sub(remaining_units)));
            (*(info)).num_mem_chunks = idx;
            return (((2 as i32)) as u32);
        }
        { let __old = remaining_units; let __nv = __old.wrapping_sub(allocated_units); remaining_units = __nv; __nv };
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __nv };
    }
    (*(info)).num_mem_chunks = idx;
    return (0 as u32);
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_free_num_units(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) -> u32 {
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    let mut qdf_dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut idx: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"init_deinit_free_num_units\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((!((*(tgt_hdl)).tif_ops).is_null()) && (((*((*(tgt_hdl)).tif_ops)).mem_mgr_free_chunks).is_some())) {
        status = (((*((*(tgt_hdl)).tif_ops)).mem_mgr_free_chunks).unwrap_unchecked())(psoc, tgt_hdl);
    } else {
        qdf_dev = wlan_psoc_get_qdf_dev(psoc);
        if (!(!(qdf_dev).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf_dev is null\0".as_ptr()) as *const u8), ((b"init_deinit_free_num_units\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            return (((4 as i32)) as u32);
        }
        info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
        {
            idx = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < ((*(info)).num_mem_chunks))) { break '__kf_loop_1; }
                __qdf_mem_free_consistent(qdf_dev, (((*(qdf_dev)).dev) as *mut core::ffi::c_void), ((((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).len) as u64), ((((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).vaddr) as *mut core::ffi::c_void), ((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).paddr, (*((((((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))) as *mut wmi_host_mem_chunk))).memctx);
                ((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                ((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).paddr = (0 as u64);
                ((*((((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk)).wrapping_offset((idx) as isize))).len = (0 as u32);
            }
        }
        (*(info)).num_mem_chunks = (0 as u32);
        status = (0 as u32);
    }
    return status;
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_handle_host_mem_req(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info, mut event: *mut u8) -> u32 {
    let mut num_mem_reqs: u32 = 0 as u32;
    let mut mem_reqs: host_mem_req = core::mem::zeroed::<host_mem_req>();
    let mut i: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    let mut status: u32 = (0 as u32);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"init_deinit_handle_host_mem_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_psoc_get_wmi_hdl(tgt_hdl);
    info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
    num_mem_reqs = wmi_extract_num_mem_reqs_from_service_ready(wmi_handle, ((event) as *mut core::ffi::c_void));
    if (!((num_mem_reqs) != 0)) {
        return (0 as u32);
    }
    if ((num_mem_reqs) > ((((32 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_mem_reqs:%u is out of bounds\0".as_ptr()) as *const u8), ((b"init_deinit_handle_host_mem_req\0".as_ptr()) as *const u8), num_mem_reqs);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            {
                idx = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((idx) < (num_mem_reqs))) { break '__kf_loop_2; }
                    status = wmi_extract_host_mem_req_from_service_ready(wmi_handle, ((event) as *mut core::ffi::c_void), (((&raw mut (mem_reqs))) as *mut host_mem_req), ((*(info)).wlan_res_cfg).num_active_peers, ((*(info)).wlan_res_cfg).num_peers, i, ((idx) as u16));
                    if ((mem_reqs).tgt_num_units) != 0 {
                        status = init_deinit_alloc_host_mem(psoc, tgt_hdl, (mem_reqs).req_id, (mem_reqs).tgt_num_units, (mem_reqs).unit_size, (mem_reqs).num_unit_info);
                        if ((status) == ((((16 as i32)) as u32))) {
                            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_mem_chunk exceeds supp number\0".as_ptr()) as *const u8), ((b"init_deinit_handle_host_mem_req\0".as_ptr()) as *const u8));
                        } else {
                            if ((status) == ((((2 as i32)) as u32))) {
                                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mem alloc failure\0".as_ptr()) as *const u8), ((b"init_deinit_handle_host_mem_req\0".as_ptr()) as *const u8));
                            }
                        }
                    }
                    if ((status) != ((0 as u32))) {
                        return status;
                    }
                }
            }
        }
    }
    return status;
}

// source line 307
unsafe extern "C" fn is_num_band_to_mac_required(mut tgt_hdl: *mut target_psoc_info) -> bool {
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(tgt_hdl).is_null())) {
        return ((1 as i32)) != 0;
    }
    wmi_handle = target_psoc_get_wmi_hdl(tgt_hdl);
    info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
    if ((((((((((*(info)).hw_modes).num_modes) as i32)) == ((1 as i32)))) && ((((*((((&raw mut ((*(info)).hw_modes).hw_mode_ids)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32)))))) && ((!(wmi_service_enabled(wmi_handle, (((85 as i32)) as u32)))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_derive_band_to_mac_param(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info, mut init_param: *mut wmi_init_cmd_param) {
    let mut i: u8 = 0 as u8;
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut reg_cap: *mut wlan_psoc_host_hal_reg_capabilities_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_hal_reg_capabilities_ext);
    let mut band_to_mac: *mut wmi_host_pdev_band_to_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_pdev_band_to_mac);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                band_to_mac = (((&raw mut (*(init_param)).band_to_mac)) as *mut wmi_host_pdev_band_to_mac);
                if (!(!(tgt_hdl).is_null())) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null \0".as_ptr()) as *const u8), ((b"init_deinit_derive_band_to_mac_param\0".as_ptr()) as *const u8));
                    return;
                }
                reg_cap = ucfg_reg_get_hal_reg_cap(psoc);
                if (!(!(reg_cap).is_null())) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg cap is NULL\0".as_ptr()) as *const u8), ((b"init_deinit_derive_band_to_mac_param\0".as_ptr()) as *const u8));
                    return;
                }
                mac_phy_cap = target_psoc_get_mac_phy_cap(tgt_hdl);
                if (!(!(mac_phy_cap).is_null())) {
                    qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac_phy_cap is NULL\0".as_ptr()) as *const u8), ((b"init_deinit_derive_band_to_mac_param\0".as_ptr()) as *const u8));
                    return;
                }
                if is_num_band_to_mac_required(tgt_hdl) {
                    (*(init_param)).num_band_to_mac = ((target_psoc_get_num_radios(tgt_hdl)) as u32);
                }
                i = (0 as u8);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((i) as i32)) < (((target_psoc_get_num_radios(tgt_hdl)) as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (((*(mac_phy_cap)).supported_bands) == ((((3 as i32)) as u32))) {
                    __qdf_trace_noop((((73 as i32)) as u32), ((b"Supports both 2G and 5G\0".as_ptr()) as *const u8));
                    ((*(band_to_mac).wrapping_offset((i) as isize))).pdev_id = (*(mac_phy_cap)).pdev_id;
                    ((*(band_to_mac).wrapping_offset((i) as isize))).start_freq = ((*(reg_cap).wrapping_offset((i) as isize))).low_2ghz_chan;
                    ((*(band_to_mac).wrapping_offset((i) as isize))).end_freq = ((*(reg_cap).wrapping_offset((i) as isize))).high_5ghz_chan;
                } else {
                    if (((*(mac_phy_cap)).supported_bands) == ((((1 as i32)) as u32))) {
                        ((*(reg_cap).wrapping_offset(((*(mac_phy_cap)).phy_id) as isize))).low_5ghz_chan = (0 as u32);
                        ((*(reg_cap).wrapping_offset(((*(mac_phy_cap)).phy_id) as isize))).high_5ghz_chan = (0 as u32);
                        if (!(((*(init_param)).num_band_to_mac) != 0)) {
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                        ((*(band_to_mac).wrapping_offset((i) as isize))).pdev_id = (*(mac_phy_cap)).pdev_id;
                        ((*(band_to_mac).wrapping_offset((i) as isize))).start_freq = ((*(reg_cap).wrapping_offset((i) as isize))).low_2ghz_chan;
                        ((*(band_to_mac).wrapping_offset((i) as isize))).end_freq = ((*(reg_cap).wrapping_offset((i) as isize))).high_2ghz_chan;
                        __qdf_trace_noop((((73 as i32)) as u32), ((b"2G radio - pdev_id = %d start_freq = %d end_freq= %d\0".as_ptr()) as *const u8), ((*(band_to_mac).wrapping_offset((i) as isize))).pdev_id, ((*(band_to_mac).wrapping_offset((i) as isize))).start_freq, ((*(band_to_mac).wrapping_offset((i) as isize))).end_freq);
                    } else {
                        if (((*(mac_phy_cap)).supported_bands) == ((((2 as i32)) as u32))) {
                            ((*(reg_cap).wrapping_offset(((*(mac_phy_cap)).phy_id) as isize))).low_2ghz_chan = (0 as u32);
                            ((*(reg_cap).wrapping_offset(((*(mac_phy_cap)).phy_id) as isize))).high_2ghz_chan = (0 as u32);
                            if (!(((*(init_param)).num_band_to_mac) != 0)) {
                                __kforge_lbl = 2; continue '__kforge_sm;
                            }
                            ((*(band_to_mac).wrapping_offset((i) as isize))).pdev_id = (*(mac_phy_cap)).pdev_id;
                            ((*(band_to_mac).wrapping_offset((i) as isize))).start_freq = ((*(reg_cap).wrapping_offset((i) as isize))).low_5ghz_chan;
                            ((*(band_to_mac).wrapping_offset((i) as isize))).end_freq = ((*(reg_cap).wrapping_offset((i) as isize))).high_5ghz_chan;
                            __qdf_trace_noop((((73 as i32)) as u32), ((b"5G radio -pdev_id = %d start_freq = %d end_freq =%d\n\0".as_ptr()) as *const u8), ((*(band_to_mac).wrapping_offset((i) as isize))).pdev_id, ((*(band_to_mac).wrapping_offset((i) as isize))).start_freq, ((*(band_to_mac).wrapping_offset((i) as isize))).end_freq);
                        }
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next_mac_phy_cap
            2 => {
                { let __old = mac_phy_cap; let __nv = (__old).wrapping_offset(1); mac_phy_cap = __nv; __old };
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
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 452
#[inline(always)]
unsafe extern "C" fn init_deinit_derive_afc_dev_type_param(mut psoc: *mut wlan_objmgr_psoc, mut init_param: *mut wmi_init_cmd_param) {
}

// source line 462
unsafe extern "C" fn init_deinit_set_tdls_mlo_vdev(mut init_param: *mut wmi_init_cmd_param, mut wmi_handle: *mut wmi_unified) {
    if wmi_service_enabled(wmi_handle, (((243 as i32)) as u32)) {
        (*((*(init_param)).res_cfg)).num_tdls_vdevs = (((2 as i32)) as u32);
    }
}

// source line 490
unsafe extern "C" fn init_deinit_set_dp_rx_peer_metadata_ver(mut psoc: *mut wlan_objmgr_psoc, mut peer_md_ver: u8) {
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut val: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    (val).cdp_peer_metadata_ver = peer_md_ver;
    soc = ((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t);
    cdp_txrx_set_psoc_param(soc, (((10 as i32)) as u32), val);
}

// source line 503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_deinit_prepare_send_init_cmd(mut psoc: *mut wlan_objmgr_psoc, mut tgt_hdl: *mut target_psoc_info) {
    let mut init_param: wmi_init_cmd_param = { let mut __init: wmi_init_cmd_param = core::mem::zeroed();
__init.res_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_resource_config);
__init };
    let mut info: *mut tgt_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tgt_info);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut ret_val: u32 = 0 as u32;
    let mut fw_build_vers_ext: u32 = 0 as u32;
    if (!(!(tgt_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target_psoc_info is null\0".as_ptr()) as *const u8), ((b"init_deinit_prepare_send_init_cmd\0".as_ptr()) as *const u8));
        return;
    }
    wmi_handle = target_psoc_get_wmi_hdl(tgt_hdl);
    info = (((&raw mut (*(tgt_hdl)).info)) as *mut tgt_info);
    (init_param).res_cfg = (((&raw mut (*(info)).wlan_res_cfg)) as *mut target_resource_config);
    (init_param).num_mem_chunks = (((*(info)).num_mem_chunks) as u8);
    (init_param).mem_chunks = (((&raw mut (*(info)).mem_chunks)) as *mut wmi_host_mem_chunk);
    if ((init_deinit_is_service_ext_msg(psoc, tgt_hdl)) == ((0 as u32))) {
        (init_param).hw_mode_id = (*(info)).preferred_hw_mode;
        if (((*(info)).preferred_hw_mode) == ((0 as u32))) {
            (init_param).hw_mode_id = (((11 as i32)) as u32);
        }
        init_deinit_derive_band_to_mac_param(psoc, tgt_hdl, (((&raw mut (init_param))) as *mut wmi_init_cmd_param));
    } else {
        ret_val = tgt_if_regulatory_modify_freq_range(psoc);
        if (((0 as u32)) != (ret_val)) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Modify freq range is failed\0".as_ptr()) as *const u8), ((b"init_deinit_prepare_send_init_cmd\0".as_ptr()) as *const u8));
            return;
        }
    }
    ret_val = target_if_alloc_pdevs(psoc, tgt_hdl);
    if ((ret_val) != ((0 as u32))) {
        return;
    }
    ret_val = target_if_update_pdev_tgt_info(psoc, tgt_hdl);
    if ((ret_val) != ((0 as u32))) {
        return;
    }
    ((*(info)).wlan_res_cfg).max_ndp_sessions = (if ((((*(info)).wlan_res_cfg).max_ndp_sessions) < (((*(info)).service_ext2_param).max_ndp_sessions)) { ((*(info)).wlan_res_cfg).max_ndp_sessions } else { ((*(info)).service_ext2_param).max_ndp_sessions });
    if (wlan_psoc_host_service_ext2_param::__bf_get_twt_ack_support_cap((((&raw mut (*(info)).service_ext2_param)) as *const wlan_psoc_host_service_ext2_param))) != 0 {
        ((*(info)).wlan_res_cfg).twt_ack_support_cap = ((1 as i32)) != 0;
        target_if_twt_set_twt_ack_support(psoc, ((1 as i32)) != 0);
    }
    target_if_twt_set_wake_dur_and_wake_intvl(psoc, (((*(info)).service_ext2_param).twt_wake_dur_and_intvl).min_wake_dur, (((*(info)).service_ext2_param).twt_wake_dur_and_intvl).max_wake_dur, (((*(info)).service_ext2_param).twt_wake_dur_and_intvl).min_wake_intvl, (((*(info)).service_ext2_param).twt_wake_dur_and_intvl).max_wake_intvl);
    ((*(info)).wlan_res_cfg).target_cap_flags = target_psoc_get_target_cap_flags(tgt_hdl);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"FW version 0x%x \0".as_ptr()) as *const u8), ((*(info)).target_caps).fw_version);
    if ((init_deinit_is_service_ext_msg(psoc, tgt_hdl)) == ((0 as u32))) {
        fw_build_vers_ext = ((*(info)).service_ext_param).fw_build_vers_ext;
        __qdf_trace_noop((((73 as i32)) as u32), ((b"fw_build_vers_ext:0x%x HDL version info:0x%0x, CRM sub ID:0x%x\n\0".as_ptr()) as *const u8), fw_build_vers_ext, ((fw_build_vers_ext) & ((((1023 as i32)) as u32))), ((((fw_build_vers_ext) >> (((25 as i32)) as u32))) & ((((127 as i32)) as u32))));
    } else {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"0x%x\n\0".as_ptr()) as *const u8), ((*(info)).target_caps).fw_version_1);
    }
    if wmi_service_enabled(wmi_handle, (((189 as i32)) as u32)) {
        init_deinit_derive_afc_dev_type_param(psoc, (((&raw mut (init_param))) as *mut wmi_init_cmd_param));
    }
    if wmi_service_enabled(wmi_handle, (((289 as i32)) as u32)) {
        ((*(info)).wlan_res_cfg).dp_peer_meta_data_ver = (((2 as i32)) as u8);
    } else {
        ((*(info)).wlan_res_cfg).dp_peer_meta_data_ver = target_psoc_get_target_dp_peer_meta_data_ver(tgt_hdl);
    }
    init_deinit_set_dp_rx_peer_metadata_ver(psoc, ((*(info)).wlan_res_cfg).dp_peer_meta_data_ver);
    init_deinit_set_tdls_mlo_vdev((((&raw mut (init_param))) as *mut wmi_init_cmd_param), wmi_handle);
    target_if_ext_res_cfg_enable(psoc, tgt_hdl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    target_if_set_reo_shared_qref_feature(psoc, info);
    target_if_set_num_max_mlo_link(psoc, info);
    wmi_unified_init_cmd_send(wmi_handle, (((&raw mut (init_param))) as *mut wmi_init_cmd_param));
    target_if_scan_set_max_active_scans(psoc, (((8 as i32)) as u32));
    if wmi_service_enabled(wmi_handle, (((171 as i32)) as u32)) {
        wlan_psoc_nif_fw_ext_cap_set(psoc, (((32768 as i32)) as u32));
    }
}

