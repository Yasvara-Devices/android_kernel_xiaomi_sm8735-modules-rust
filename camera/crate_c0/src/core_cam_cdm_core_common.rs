// ===========================================================================
// LAYER 1: Module Core Logic — cam_cdm_core_common
// Source: qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_core_common.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_util_cpas_start(mut cdm_hw: *mut cam_hw_info) -> i32 {
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut axi_vote: cam_axi_vote = { let mut __init: cam_axi_vote = core::mem::zeroed();
__init.num_paths = (0 as u32);
__init };
    let mut rc: i32 = (0 as i32);
    if (!(!(cdm_hw).is_null())) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cpas_start\0".as_ptr()) as *const u8), (32 as i32), ((b"Invalid cdm hw\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    (ahb_vote).r#type = (0 as u32);
    ((ahb_vote).vote).level = (((2 as i32)) as u32);
    (axi_vote).num_paths = (((1 as i32)) as u32);
    ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((256 as i32)) as u32);
    ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (0 as u32);
    ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = (((1024 as i32)) as u64);
    ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = (((1024 as i32)) as u64);
    ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = (((1024 as i32)) as u64);
    rc = cam_cpas_start((*(core)).cpas_handle, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote), (((&raw mut (axi_vote))) as *mut cam_axi_vote));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cpas_start\0".as_ptr()) as *const u8), (49 as i32), ((b"CDM[%d] CPAS start failed rc=%d\0".as_ptr()) as *const u8), (*(core)).index, rc);
 };
        return rc;
    }
    return rc;
}

// source line 56
unsafe extern "C" fn cam_cdm_get_client_refcount(mut client: *mut cam_cdm_client) {
    mutex_lock((((&raw mut (*(client)).lock)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_get_client_refcount\0".as_ptr()) as *const u8), (60 as i32), ((b"CDM client get refcount=%d\0".as_ptr()) as *const u8), (*(client)).refcount);
 };
}
 };
    { let __lp = ((&raw mut (*(client)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
}

// source line 65
unsafe extern "C" fn cam_cdm_put_client_refcount(mut client: *mut cam_cdm_client) {
    mutex_lock((((&raw mut (*(client)).lock)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_put_client_refcount\0".as_ptr()) as *const u8), (69 as i32), ((b"CDM client put refcount=%d\0".as_ptr()) as *const u8), (*(client)).refcount);
 };
}
 };
    if (((*(client)).refcount) > ((0 as u32))) {
        { let __lp = ((&raw mut (*(client)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } else {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_put_client_refcount\0".as_ptr()) as *const u8), (73 as i32), ((b"Refcount put when zero\0".as_ptr()) as *const u8));
 };
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_camera_c0_cam_cdm_core_common_5();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_set_cam_hw_version(mut ver: u32, mut cam_version: *mut cam_hw_version) -> bool {
    match ((ver) as i128) {
        268435456 | 268500992 | 268566528 | 536870912 | 536936448 | 537001984 => '__kf_sw_1: {
            (*(cam_version)).major = ((ver) & ((4026531840 as u32)));
            (*(cam_version)).minor = ((ver) & ((((268369920 as i32)) as u32)));
            (*(cam_version)).incr = ((ver) & ((((65535 as i32)) as u32)));
            (*(cam_version)).reserved = (0 as u32);
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_set_cam_hw_version\0".as_ptr()) as *const u8), (95 as i32), ((b"CDM Version=%x not supported in util\0".as_ptr()) as *const u8), ver);
 };
            break '__kf_sw_1;
        },
    }
    return ((0 as i32)) != 0;
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_cpas_cb(mut client_handle: u32, mut userdata: *mut core::ffi::c_void, mut irq_data: *mut cam_cpas_irq_data) -> bool {
    if (!(!(irq_data).is_null())) {
        return ((0 as i32)) != 0;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_cpas_cb\0".as_ptr()) as *const u8), (107 as i32), ((b"CPAS error callback type=%d\0".as_ptr()) as *const u8), (*(irq_data)).irq_type);
 };
}
 };
    return ((0 as i32)) != 0;
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_get_ops(mut ver: u32, mut cam_version: *mut cam_hw_version, mut by_cam_version: bool) -> *mut cam_cdm_utils_ops {
    if ((((by_cam_version) as i32)) == ((0 as i32))) {
        match ((ver) as i128) {
            268435456 | 268500992 | 268566528 | 536870912 | 536936448 | 537001984 => '__kf_sw_1: {
                return (((&raw mut (CDM170_ops))) as *mut cam_cdm_utils_ops);
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_get_ops\0".as_ptr()) as *const u8), (126 as i32), ((b"CDM Version=%x not supported in util\0".as_ptr()) as *const u8), ver);
 };
            },
        }
    } else {
        if !(cam_version).is_null() {
            if (((((((((((*(cam_version)).major) == ((((1 as i32)) as u32)))) && ((((*(cam_version)).minor) == ((0 as u32)))))) && ((((*(cam_version)).incr) == ((0 as u32)))))) || ((((((((*(cam_version)).major) == ((((1 as i32)) as u32)))) && ((((*(cam_version)).minor) == ((((1 as i32)) as u32)))))) && ((((*(cam_version)).incr) == ((0 as u32)))))))) || ((((((((*(cam_version)).major) == ((((1 as i32)) as u32)))) && ((((*(cam_version)).minor) == ((((2 as i32)) as u32)))))) && ((((*(cam_version)).incr) == ((0 as u32))))))) {
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_get_ops\0".as_ptr()) as *const u8), (142 as i32), ((b"cam_hw_version=%x:%x:%x supported\0".as_ptr()) as *const u8), (*(cam_version)).major, (*(cam_version)).minor, (*(cam_version)).incr);
 };
}
 };
                return (((&raw mut (CDM170_ops))) as *mut cam_cdm_utils_ops);
            }
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_get_ops\0".as_ptr()) as *const u8), (148 as i32), ((b"cam_hw_version=%x:%x:%x not supported\0".as_ptr()) as *const u8), (*(cam_version)).major, (*(cam_version)).minor, (*(cam_version)).incr);
 };
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_find_request_by_bl_tag(mut tag: u32, mut bl_list: *mut list_head) -> *mut cam_cdm_bl_cb_request_entry {
    let mut node: *mut cam_cdm_bl_cb_request_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
    {
        node = { {
}
((((((((*(bl_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_cdm_bl_cb_request_entry = { {
}
(((((((((*(node)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cdm_bl_cb_request_entry) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).entry)) as *mut list_head)) as *const list_head), ((bl_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(node)).bl_tag) as u32)) == (tag)) {
                return node;
            }
        }
    }
    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_find_request_by_bl_tag\0".as_ptr()) as *const u8), (163 as i32), ((b"Could not find the bl request for tag=%x\0".as_ptr()) as *const u8), tag);
 };
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_get_caps(mut hw_priv: *mut core::ffi::c_void, mut get_hw_cap_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cdm_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut cdm_core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    if ((((((!(cdm_hw).is_null()) && (!((*(cdm_hw)).core_info).is_null()))) && (!(get_hw_cap_args).is_null()))) && ((((8u64)) == (((arg_size) as u64))))) {
        cdm_core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
        (*(((get_hw_cap_args) as *mut cam_iommu_handle))) = (*(cdm_core)).iommu_hdl;
        return (0 as i32);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_find_free_client_slot(mut hw: *mut cam_cdm) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(hw)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((i) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client))) {
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_find_free_client_slot\0".as_ptr()) as *const u8), (191 as i32), ((b"Found client slot %d\0".as_ptr()) as *const u8), i);
 };
}
 };
                return i;
            }
        }
    }
    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_find_free_client_slot\0".as_ptr()) as *const u8), (195 as i32), ((b"No more client slots\0".as_ptr()) as *const u8));
 };
    return ((16 as i32)).wrapping_neg();
}

// source line 200
unsafe extern "C" fn cam_cdm_get_last_client_idx(mut core: *mut cam_cdm) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut last_client: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((i) as isize))).is_null() {
                last_client = i;
            }
        }
    }
    return last_client;
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_notify_clients(mut cdm_hw: *mut cam_hw_info, mut status: u32, mut data: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut client: *mut cam_cdm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client);
    let mut node: *mut cam_cdm_bl_cb_request_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_cb_request_entry);
    let mut pf_args: cam_hw_dump_pf_args = { let mut __init: cam_hw_dump_pf_args = core::mem::zeroed();
__init.pf_smmu_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_pf_info);
__init };
    let mut client_idx: i32 = 0 as i32;
    let mut last_client: i32 = 0 as i32;
    if (!(!(cdm_hw).is_null())) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_notify_clients\0".as_ptr()) as *const u8), (223 as i32), ((b"CDM Notify called with NULL hw info\0".as_ptr()) as *const u8));
 };
        return;
    }
    core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            node = ((data) as *mut cam_cdm_bl_cb_request_entry);
            client_idx = (((((*(node)).client_hdl) & ((((255 as i32)) as u32)))) as i32);
            client = (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((client_idx) as isize));
            if (((!(!(client).is_null()))) || ((((*(client)).handle) != ((*(node)).client_hdl)))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_notify_clients\0".as_ptr()) as *const u8), (236 as i32), ((b"Invalid client %pK hdl=%x\0".as_ptr()) as *const u8), client, (*(node)).client_hdl);
 };
                return;
            }
            cam_cdm_get_client_refcount(client);
            mutex_lock((((&raw mut (*(client)).lock)) as *mut mutex));
            if (((*(client)).data).cam_cdm_callback).is_some() {
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_notify_clients\0".as_ptr()) as *const u8), (243 as i32), ((b"Calling client=%s cb cookie=%d\0".as_ptr()) as *const u8), (((&raw mut ((*(client)).data).identifier)) as *mut u8), (*(node)).cookie);
 };
}
 };
                ((((*(client)).data).cam_cdm_callback).unwrap_unchecked())((*(node)).client_hdl, (*(node)).userdata, (0 as u32), (((((&raw mut (*(node)).cookie)) as *mut u32)) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_notify_clients\0".as_ptr()) as *const u8), (248 as i32), ((b"Exit client cb cookie=%d\0".as_ptr()) as *const u8), (*(node)).cookie);
 };
}
 };
            } else {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_notify_clients\0".as_ptr()) as *const u8), (251 as i32), ((b"No cb registered for client hdl=%x\0".as_ptr()) as *const u8), (*(node)).client_hdl);
 };
            }
            mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
            cam_cdm_put_client_refcount(client);
            break '__kf_sw_1;
        },
        4 | 5 | 6 | 1 | 7 => '__kf_sw_1: {
            node = ((data) as *mut cam_cdm_bl_cb_request_entry);
            client_idx = (((((*(node)).client_hdl) & ((((255 as i32)) as u32)))) as i32);
            client = (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((client_idx) as isize));
            if (((!(!(client).is_null()))) || ((((*(client)).handle) != ((*(node)).client_hdl)))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_notify_clients\0".as_ptr()) as *const u8), (267 as i32), ((b"Invalid client %pK hdl=%x\0".as_ptr()) as *const u8), client, (*(node)).client_hdl);
 };
                return;
            }
            cam_cdm_get_client_refcount(client);
            mutex_lock((((&raw mut (*(client)).lock)) as *mut mutex));
            if (((*(client)).data).cam_cdm_callback).is_some() {
                ((((*(client)).data).cam_cdm_callback).unwrap_unchecked())((*(client)).handle, ((*(client)).data).userdata, status, (((((&raw mut (*(node)).cookie)) as *mut u32)) as *mut core::ffi::c_void));
            } else {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_notify_clients\0".as_ptr()) as *const u8), (281 as i32), ((b"No cb registered for client: name %s, hdl=%x\0".as_ptr()) as *const u8), (((&raw mut ((*(client)).data).identifier)) as *mut u8), (*(client)).handle);
 };
            }
            mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
            cam_cdm_put_client_refcount(client);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            last_client = cam_cdm_get_last_client_idx(core);
            (pf_args).pf_smmu_info = ((data) as *mut cam_smmu_pf_info);
            (pf_args).handle_sec_pf = ((1 as i32)) != 0;
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((256 as i32)))) { break '__kf_loop_2; }
                    client = (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((i) as isize));
                    if (!(!(client).is_null())) {
                        continue '__kf_loop_2;
                    }
                    cam_cdm_get_client_refcount(client);
                    if (((*(client)).data).cam_cdm_callback).is_some() {
                        if ((i) == (last_client)) {
                            ((pf_args).pf_context_info).force_send_pf_evt = ((1 as i32)) != 0;
                        }
                        mutex_lock((((&raw mut (*(client)).lock)) as *mut mutex));
                        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_notify_clients\0".as_ptr()) as *const u8), (307 as i32), ((b"Found client slot %d name %s\0".as_ptr()) as *const u8), i, (((&raw mut ((*(client)).data).identifier)) as *mut u8));
 };
}
 };
                        ((((*(client)).data).cam_cdm_callback).unwrap_unchecked())((*(client)).handle, ((*(client)).data).userdata, status, (((((&raw mut (pf_args))) as *mut cam_hw_dump_pf_args)) as *mut core::ffi::c_void));
                        if (((((((pf_args).pf_context_info).ctx_found) as i32)) != 0) || ((((((pf_args).pf_context_info).force_send_pf_evt) as i32)) != 0)) {
                            if ((pf_args).pf_context_info).ctx_found {
                                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_notify_clients\0".as_ptr()) as *const u8), (319 as i32), ((b"Page Fault found on client: [%s][%u]\0".as_ptr()) as *const u8), (((&raw mut ((*(client)).data).identifier)) as *mut u8), ((*(client)).data).cell_index);
 };
                            }
                            mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
                            cam_cdm_put_client_refcount(client);
                            break '__kf_loop_2;
                        }
                        mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
                    } else {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_notify_clients\0".as_ptr()) as *const u8), (327 as i32), ((b"No cb registered for client hdl=%x\0".as_ptr()) as *const u8), (*(client)).handle);
 };
                    }
                    cam_cdm_put_client_refcount(client);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_notify_clients\0".as_ptr()) as *const u8), (334 as i32), ((b"Invalid cdm cb status: %u\0".as_ptr()) as *const u8), status);
 };
        },
    }
}

// source line 338
unsafe extern "C" fn cam_cdm_stream_handle_init(mut hw_priv: *mut core::ffi::c_void, mut init: bool) -> i32 {
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    if init {
        rc = cam_hw_cdm_init(hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_handle_init\0".as_ptr()) as *const u8), (345 as i32), ((b"CDM HW init failed\0".as_ptr()) as *const u8));
 };
            return rc;
        }
    } else {
        rc = cam_hw_cdm_deinit(hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_handle_init\0".as_ptr()) as *const u8), (351 as i32), ((b"Deinit failed in streamoff\0".as_ptr()) as *const u8));
 };
        }
    }
    return rc;
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_stream_ops_internal(mut hw_priv: *mut core::ffi::c_void, mut start_args: *mut core::ffi::c_void, mut operation: bool) -> i32 {
    let mut cdm_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut rc: i32 = 0 as i32;
    let mut client_idx: i32 = 0 as i32;
    let mut client: *mut cam_cdm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client);
    let mut handle: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_end: {
        cdm_hw = ((hw_priv) as *mut cam_hw_info);
        rc = ((1 as i32)).wrapping_neg();
        handle = ((start_args) as *mut u32);
        if (!(!(hw_priv).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(core)).cdm_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (2 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (380 as i32), ((b"Attempt to stream %s failed. %s%u has encountered a page fault\0".as_ptr()) as *const u8), (if (((operation) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (((&raw mut (*(core)).name)) as *mut u8), (*(core)).id);
 };
            return ((11 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
        client_idx = (((((*(handle))) & ((((255 as i32)) as u32)))) as i32);
        client = (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((client_idx) as isize));
        if (!(!(client).is_null())) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (388 as i32), ((b"Invalid client %pK hdl=%x\0".as_ptr()) as *const u8), client, (*(handle)));
 };
            mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        cam_cdm_get_client_refcount(client);
        if (((*(handle))) != ((*(client)).handle)) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (394 as i32), ((b"client id given handle=%x invalid\0".as_ptr()) as *const u8), (*(handle)));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((((operation) as i32)) == ((1 as i32))) {
            if (((((1 as i32)) as u32)) == ((*(client)).stream_on)) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (401 as i32), ((b"Invalid CDM client is already streamed ON\0".as_ptr()) as *const u8));
 };
                break '__lbl_end;
            }
        } else {
            if (((*(client)).stream_on) == ((0 as u32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (407 as i32), ((b"Invalid CDM client is already streamed Off\0".as_ptr()) as *const u8));
 };
                break '__lbl_end;
            }
        }
        if ((((operation) as i32)) == ((1 as i32))) {
            if (!(((*(cdm_hw)).open_count) != 0)) {
                rc = cam_cdm_util_cpas_start(cdm_hw);
                if ((rc) != ((0 as i32))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (416 as i32), ((b"CPAS start failed\0".as_ptr()) as *const u8));
 };
                    break '__lbl_end;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (419 as i32), ((b"CDM init first time\0".as_ptr()) as *const u8));
 };
}
 };
                if (((*(core)).id) == ((0 as u32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (422 as i32), ((b"Virtual CDM HW init first time\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = (0 as i32);
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (425 as i32), ((b"CDM HW init first time\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = cam_cdm_stream_handle_init(hw_priv, ((1 as i32)) != 0);
                }
                if ((rc) == ((0 as i32))) {
                    { let __lp = ((&raw mut (*(cdm_hw)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    (*(client)).stream_on = (((1 as i32)) as u32);
                } else {
                    if (cam_cpas_stop((*(core)).cpas_handle)) != 0 {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (433 as i32), ((b"CPAS stop failed\0".as_ptr()) as *const u8));
 };
                    }
                }
            } else {
                { let __lp = ((&raw mut (*(cdm_hw)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (438 as i32), ((b"CDM HW already ON count=%d\0".as_ptr()) as *const u8), (*(cdm_hw)).open_count);
 };
}
 };
                rc = (0 as i32);
                (*(client)).stream_on = (((1 as i32)) as u32);
            }
        } else {
            if ((*(cdm_hw)).open_count) != 0 {
                { let __lp = ((&raw mut (*(cdm_hw)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (446 as i32), ((b"stream OFF CDM %d\0".as_ptr()) as *const u8), (*(cdm_hw)).open_count);
 };
}
 };
                if (!(((*(cdm_hw)).open_count) != 0)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (448 as i32), ((b"CDM Deinit now\0".as_ptr()) as *const u8));
 };
}
 };
                    if (((*(core)).id) == ((0 as u32))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (451 as i32), ((b"Virtual CDM HW Deinit\0".as_ptr()) as *const u8));
 };
}
 };
                        rc = (0 as i32);
                    } else {
                        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (454 as i32), ((b"CDM HW Deinit now\0".as_ptr()) as *const u8));
 };
}
 };
                        rc = cam_cdm_stream_handle_init(hw_priv, ((0 as i32)) != 0);
                    }
                    if ((rc) == ((0 as i32))) {
                        (*(client)).stream_on = (0 as u32);
                        rc = cam_cpas_stop((*(core)).cpas_handle);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (463 as i32), ((b"CPAS stop failed\0".as_ptr()) as *const u8));
 };
                        }
                    }
                } else {
                    (*(client)).stream_on = (0 as u32);
                    rc = (0 as i32);
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (470 as i32), ((b"Client stream off success =%d\0".as_ptr()) as *const u8), (*(cdm_hw)).open_count);
 };
}
 };
                }
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_stream_ops_internal\0".as_ptr()) as *const u8), (474 as i32), ((b"stream OFF CDM Invalid %d\0".as_ptr()) as *const u8), (*(cdm_hw)).open_count);
 };
}
 };
                rc = ((6 as i32)).wrapping_neg();
            }
        }
    } // label: end
    cam_cdm_put_client_refcount(client);
    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_pf_stream_off_all_clients(mut cdm_hw: *mut cam_hw_info) -> i32 {
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut client: *mut cam_cdm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    if (!(!(cdm_hw).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    if (!(((*(cdm_hw)).open_count) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_pf_stream_off_all_clients\0".as_ptr()) as *const u8), (497 as i32), ((b"%s%u already streamed off. Open count %d\0".as_ptr()) as *const u8), (((&raw mut (*(core)).name)) as *mut u8), (*(core)).id, (*(cdm_hw)).open_count);
 };
}
 };
        return ((1 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_pf_stream_off_all_clients\0".as_ptr()) as *const u8), (502 as i32), ((b"streaming off %s%u internally\0".as_ptr()) as *const u8), (((&raw mut (*(core)).name)) as *mut u8), (*(core)).id);
 };
}
 };
    rc = cam_hw_cdm_pf_deinit(((cdm_hw) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_pf_stream_off_all_clients\0".as_ptr()) as *const u8), (506 as i32), ((b"Deinit failed in stream off rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            client = (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((i) as isize));
            if (!(!(client).is_null())) {
                continue '__kf_loop_1;
            }
            mutex_lock((((&raw mut (*(client)).lock)) as *mut mutex));
            (*(client)).stream_on = (0 as u32);
            mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
        }
    }
    rc = cam_cpas_stop((*(core)).cpas_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_pf_stream_off_all_clients\0".as_ptr()) as *const u8), (520 as i32), ((b"CPAS stop failed in stream off rc %d\0".as_ptr()) as *const u8), rc);
 };
    }
    (*(cdm_hw)).open_count = (0 as u32);
    return rc;
}

// source line 527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_stream_start(mut hw_priv: *mut core::ffi::c_void, mut start_args: *mut core::ffi::c_void, mut size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(hw_priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_cdm_stream_ops_internal(hw_priv, start_args, ((1 as i32)) != 0);
    return rc;
}

// source line 540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_stream_stop(mut hw_priv: *mut core::ffi::c_void, mut start_args: *mut core::ffi::c_void, mut size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(hw_priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_cdm_stream_ops_internal(hw_priv, start_args, ((0 as i32)) != 0);
    return rc;
}

// source line 553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_process_cmd(mut hw_priv: *mut core::ffi::c_void, mut cmd: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cdm_hw: *mut cam_hw_info = ((hw_priv) as *mut cam_hw_info);
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((((!(!(hw_priv).is_null()))) || ((!(!(cmd_args).is_null()))))) || (((cmd) >= ((((8 as i32)) as u32))))) {
        return rc;
    }
    core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(core)).cdm_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(core)).cdm_status)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((cmd) != ((((1 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (576 as i32), ((b"%s%u has encountered a page fault, unable to service cmd %u\0".as_ptr()) as *const u8), (((&raw mut (*(core)).name)) as *mut u8), (*(core)).id, cmd);
 };
        return ((11 as i32)).wrapping_neg();
    }
    match ((cmd) as i128) {
        2 => '__kf_sw_1: {
            {
                let mut req: *mut cam_cdm_hw_intf_cmd_submit_bl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_hw_intf_cmd_submit_bl);
                let mut idx: i32 = 0 as i32;
                let mut client: *mut cam_cdm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client);
                if (((16u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (588 as i32), ((b"Invalid CDM cmd %d arg size=%x\0".as_ptr()) as *const u8), cmd, arg_size);
 };
                    break '__kf_sw_1;
                }
                req = ((cmd_args) as *mut cam_cdm_hw_intf_cmd_submit_bl);
                if (((((*((*(req)).data)).r#type) < ((0 as u32)))) || ((((*((*(req)).data)).r#type) > ((((2 as i32)) as u32))))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (595 as i32), ((b"Invalid req bl cmd addr type=%d\0".as_ptr()) as *const u8), (*((*(req)).data)).r#type);
 };
                    break '__kf_sw_1;
                }
                idx = (((((*(req)).handle) & ((((255 as i32)) as u32)))) as i32);
                client = (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize));
                if (((!(!(client).is_null()))) || ((((*(req)).handle) != ((*(client)).handle)))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (602 as i32), ((b"Invalid client %pK hdl=%x\0".as_ptr()) as *const u8), client, (*(req)).handle);
 };
                    break '__kf_sw_1;
                }
                cam_cdm_get_client_refcount(client);
                if ((((((*((*(req)).data)).flag) as i32)) != 0) && ((!((((*(client)).data).cam_cdm_callback).is_some())))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (609 as i32), ((b"CDM request cb without registering cb\0".as_ptr()) as *const u8));
 };
                    cam_cdm_put_client_refcount(client);
                    break '__kf_sw_1;
                }
                if (((*(client)).stream_on) != ((((1 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (615 as i32), ((b"Invalid CDM needs to be streamed ON first\0".as_ptr()) as *const u8));
 };
                    cam_cdm_put_client_refcount(client);
                    break '__kf_sw_1;
                }
                if (((*(core)).id) == ((0 as u32))) {
                    rc = cam_virtual_cdm_submit_bl(cdm_hw, req, client);
                } else {
                    rc = cam_hw_cdm_submit_bl(cdm_hw, req, client);
                }
                cam_cdm_put_client_refcount(client);
                break '__kf_sw_1;
            }
        },
        0 => '__kf_sw_1: {
            {
                let mut data: *mut cam_cdm_acquire_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_acquire_data);
                let mut idx: i32 = 0 as i32;
                let mut client: *mut cam_cdm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client);
                if (((264u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (634 as i32), ((b"Invalid CDM cmd %d arg size=%x\0".as_ptr()) as *const u8), cmd, arg_size);
 };
                    break '__kf_sw_1;
                }
                mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                data = ((cmd_args) as *mut cam_cdm_acquire_data);
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (641 as i32), ((b"Trying to acquire client=%s in hw idx=%d\0".as_ptr()) as *const u8), (((&raw mut (*(data)).identifier)) as *mut u8), (*(core)).index);
 };
}
 };
                if (((*(data)).priority) >= ((((4 as i32)) as u32))) {
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (647 as i32), ((b"Invalid priority requested %d\0".as_ptr()) as *const u8), (*(data)).priority);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (((((*(core)).id) != ((0 as u32)))) && (((((*((((&raw mut (*(core)).bl_fifo)) as *mut cam_cdm_bl_fifo)).wrapping_offset(((*(data)).priority) as isize))).bl_depth) == ((0 as u32))))) {
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (658 as i32), ((b"FIFO %d not supported for core %d\0".as_ptr()) as *const u8), (*(data)).priority, (*(core)).id);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                idx = cam_cdm_find_free_client_slot(core);
                if ((((idx) < ((0 as i32)))) || (!((*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize))).is_null())) {
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (668 as i32), ((b"Fail to client slots, client=%s in hw idx=%d\0".as_ptr()) as *const u8), (((&raw mut (*(data)).identifier)) as *mut u8), (*(core)).index);
 };
                    break '__kf_sw_1;
                }
                (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize)) = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((312u64), (3264 as u32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (672 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((312u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((312u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cdm_client);
                if (!(!((*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize))).is_null())) {
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    rc = ((12 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (((((*(core)).id) != ((0 as u32)))) && ((((((*(core)).num_active_clients) as i32)) == ((0 as i32))))) {
                    rc = cam_vmrm_soc_acquire_resources(((*(cdm_hw)).soc_info).hw_id);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (684 as i32), ((b"CDM[%u] acquire ownership failed\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).index);
 };
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize))) as *const core::ffi::c_void)); } });
                        mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                        break '__kf_sw_1;
                    }
                }
                { let __lp = ((&raw mut (*(core)).num_active_clients)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                client = (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize));
                {
                    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                    __mutex_init((((&raw mut (*(client)).lock)) as *mut mutex), ((b"&client->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                (*(data)).ops = (*(core)).ops;
                if (((*(core)).id) == ((0 as u32))) {
                    ((*(data)).cdm_version).major = (((1 as i32)) as u32);
                    ((*(data)).cdm_version).minor = (0 as u32);
                    ((*(data)).cdm_version).incr = (0 as u32);
                    ((*(data)).cdm_version).reserved = (0 as u32);
                    (*(data)).ops = cam_cdm_get_ops((0 as u32), (((&raw mut (*(data)).cdm_version)) as *mut cam_hw_version), ((1 as i32)) != 0);
                    if (!(!((*(data)).ops).is_null())) {
                        mutex_destroy((((&raw mut (*(client)).lock)) as *mut mutex));
                        mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize))) as *const core::ffi::c_void)); } });
                        (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client);
                        { let __lp = ((&raw mut (*(core)).num_active_clients)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                        rc = ((1 as i32)).wrapping_neg();
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (713 as i32), ((b"Invalid ops for virtual cdm\0".as_ptr()) as *const u8));
 };
                        break '__kf_sw_1;
                    }
                } else {
                    mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    (*(data)).cdm_version = (*(core)).version;
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                }
                cam_cdm_get_client_refcount(client);
                mutex_lock((((&raw mut (*(client)).lock)) as *mut mutex));
                memcpy((((((&raw mut (*(client)).data)) as *mut cam_cdm_acquire_data)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (264u64));
                (*(client)).handle = (((((((((*(core)).index) & ((((15 as i32)) as u32)))) << (((16 as i32)) as u32))) | ((((((*(data)).priority) & ((((15 as i32)) as u32)))) << (((8 as i32)) as u32))))) | (((((idx) & ((255 as i32)))) as u32)));
                (*(client)).stream_on = (0 as u32);
                (*(data)).handle = (*(client)).handle;
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (733 as i32), ((b"Acquired client=%s in hwidx=%d\0".as_ptr()) as *const u8), (((&raw mut (*(data)).identifier)) as *mut u8), (*(core)).index);
 };
}
 };
                mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
                rc = (0 as i32);
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                let mut handle: *mut u32 = ((cmd_args) as *mut u32);
                let mut idx: i32 = 0 as i32;
                let mut client: *mut cam_cdm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client);
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (746 as i32), ((b"Invalid CDM cmd %d size=%x for handle=%x\0".as_ptr()) as *const u8), cmd, arg_size, (*(handle)));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                idx = (((((*(handle))) & ((((255 as i32)) as u32)))) as i32);
                mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                client = (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize));
                if (((!(!(client).is_null()))) || ((((*(handle))) != ((*(client)).handle)))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (754 as i32), ((b"Invalid client %pK hdl=%x\0".as_ptr()) as *const u8), client, (*(handle)));
 };
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    break '__kf_sw_1;
                }
                cam_cdm_put_client_refcount(client);
                mutex_lock((((&raw mut (*(client)).lock)) as *mut mutex));
                if (((*(client)).refcount) != ((0 as u32))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (762 as i32), ((b"CDM Client refcount not zero %d\0".as_ptr()) as *const u8), (*(client)).refcount);
 };
                    rc = ((1 as i32)).wrapping_neg();
                    mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    break '__kf_sw_1;
                }
                (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client);
                mutex_unlock((((&raw mut (*(client)).lock)) as *mut mutex));
                mutex_destroy((((&raw mut (*(client)).lock)) as *mut mutex));
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((client) as *const core::ffi::c_void)); } } else { { kvfree(((client) as *const core::ffi::c_void)); } });
                if ((*(core)).num_active_clients) != 0 {
                    { let __lp = ((&raw mut (*(core)).num_active_clients)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                } else {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (777 as i32), ((b"Invalid active client decrement %u for %s%u\0".as_ptr()) as *const u8), (((*(core)).num_active_clients) as i32), (((&raw mut (*(core)).name)) as *mut u8), (*(core)).id);
 };
                }
                if (!(((*(core)).num_active_clients) != 0)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (780 as i32), ((b"Clear cdm status bits for %s%u\0".as_ptr()) as *const u8), (((&raw mut (*(core)).name)) as *mut u8), (*(core)).id);
 };
}
 };
                    (*(core)).cdm_status = (0 as u64);
                }
                if (((((*(core)).id) != ((0 as u32)))) && ((((((*(core)).num_active_clients) as i32)) == ((0 as i32))))) {
                    rc = cam_vmrm_soc_release_resources(((*(cdm_hw)).soc_info).hw_id);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (788 as i32), ((b"CDM[%u] vmrm soc release resources failed\0".as_ptr()) as *const u8), ((*(cdm_hw)).soc_info).index);
 };
                        mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                        break '__kf_sw_1;
                    }
                }
                mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                rc = (0 as i32);
                break '__kf_sw_1;
            }
        },
        3 => '__kf_sw_1: {
            {
                let mut handle: *mut u32 = ((cmd_args) as *mut u32);
                let mut idx: i32 = 0 as i32;
                let mut client: *mut cam_cdm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client);
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (806 as i32), ((b"Invalid CDM cmd %d size=%x for handle=%x\0".as_ptr()) as *const u8), cmd, arg_size, (*(handle)));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                idx = (((((*(handle))) & ((((255 as i32)) as u32)))) as i32);
                mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                client = (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize));
                if (!(!(client).is_null())) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (815 as i32), ((b"Client not present for handle %d\0".as_ptr()) as *const u8), (*(handle)));
 };
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    break '__kf_sw_1;
                }
                if (((*(handle))) != ((*(client)).handle)) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (823 as i32), ((b"handle mismatch, client handle %d index %d received handle %d\0".as_ptr()) as *const u8), (*(client)).handle, idx, (*(handle)));
 };
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    break '__kf_sw_1;
                }
                rc = cam_hw_cdm_reset_hw(cdm_hw, (*(handle)));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (831 as i32), ((b"CDM HW reset failed for handle 0x%x rc = %d\0".as_ptr()) as *const u8), (*(handle)), rc);
 };
                } else {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (0 as i32), (3 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (835 as i32), ((b"CDM HW reset done for handle 0x%x\0".as_ptr()) as *const u8), (*(handle)));
 };
 };
                }
                mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            {
                let mut handle: *mut u32 = ((cmd_args) as *mut u32);
                let mut idx: i32 = 0 as i32;
                let mut client: *mut cam_cdm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client);
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (848 as i32), ((b"Invalid CDM cmd %d size=%x for handle=%x\0".as_ptr()) as *const u8), cmd, arg_size, (*(handle)));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                idx = (((((*(handle))) & ((((255 as i32)) as u32)))) as i32);
                mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                client = (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize));
                if (!(!(client).is_null())) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (857 as i32), ((b"Client not present for handle %d\0".as_ptr()) as *const u8), (*(handle)));
 };
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    break '__kf_sw_1;
                }
                if (((*(handle))) != ((*(client)).handle)) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (865 as i32), ((b"handle mismatch, client handle %d index %d received handle %d\0".as_ptr()) as *const u8), (*(client)).handle, idx, (*(handle)));
 };
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    break '__kf_sw_1;
                }
                rc = cam_hw_cdm_flush_hw(cdm_hw, (*(handle)));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (874 as i32), ((b"CDM HW flush failed for handle 0x%x rc = %d\0".as_ptr()) as *const u8), (*(handle)), rc);
 };
                } else {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (0 as i32), (3 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (878 as i32), ((b"CDM HW flush done for handle 0x%x\0".as_ptr()) as *const u8), (*(handle)));
 };
 };
                }
                mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                let mut handle: *mut u32 = ((cmd_args) as *mut u32);
                let mut idx: i32 = 0 as i32;
                let mut client: *mut cam_cdm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client);
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (891 as i32), ((b"Invalid CDM cmd %d size=%x for handle=%x\0".as_ptr()) as *const u8), cmd, arg_size, (*(handle)));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                idx = (((((*(handle))) & ((((255 as i32)) as u32)))) as i32);
                mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                client = (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize));
                if (!(!(client).is_null())) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (901 as i32), ((b"Client not present for handle %d\0".as_ptr()) as *const u8), (*(handle)));
 };
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    break '__kf_sw_1;
                }
                if (((*(handle))) != ((*(client)).handle)) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (909 as i32), ((b"handle mismatch, client handle %d index %d received handle %d\0".as_ptr()) as *const u8), (*(client)).handle, idx, (*(handle)));
 };
                    mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                    break '__kf_sw_1;
                }
                rc = cam_hw_cdm_handle_error_info(cdm_hw, (*(handle)));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (918 as i32), ((b"CDM HW handle error failed for handle 0x%x rc = %d\0".as_ptr()) as *const u8), (*(handle)), rc);
 };
                } else {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (0 as i32), (3 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (922 as i32), ((b"CDM HW handle error done for handle 0x%x\0".as_ptr()) as *const u8), (*(handle)));
 };
 };
                }
                mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                let mut handle: *mut u32 = ((cmd_args) as *mut u32);
                let mut idx: i32 = 0 as i32;
                let mut client: *mut cam_cdm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_client);
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (936 as i32), ((b"Invalid CDM cmd %d size=%x for handle=%x\0".as_ptr()) as *const u8), cmd, arg_size, (*(handle)));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                idx = (((((*(handle))) & ((((255 as i32)) as u32)))) as i32);
                client = (*((((&raw mut (*(core)).clients)) as *mut *mut cam_cdm_client)).wrapping_offset((idx) as isize));
                if (!(!(client).is_null())) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (945 as i32), ((b"Client not present for handle %d\0".as_ptr()) as *const u8), (*(handle)));
 };
                    break '__kf_sw_1;
                }
                if (((*(handle))) != ((*(client)).handle)) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (952 as i32), ((b"handle mismatch, client handle %d index %d received handle %d\0".as_ptr()) as *const u8), (*(client)).handle, idx, (*(handle)));
 };
                    break '__kf_sw_1;
                }
                rc = cam_hw_cdm_hang_detect(cdm_hw, (*(handle)));
                break '__kf_sw_1;
            }
        },
        7 => '__kf_sw_1: {
            {
                let mut handle: *mut u32 = ((cmd_args) as *mut u32);
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (966 as i32), ((b"Invalid CDM cmd %d size=%x for handle=0x%x\0".as_ptr()) as *const u8), cmd, arg_size, (*(handle)));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                cam_hw_cdm_dump_core_debug_registers(cdm_hw, ((1 as i32)) != 0);
                mutex_unlock((((&raw mut (*(cdm_hw)).hw_mutex)) as *mut mutex));
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_process_cmd\0".as_ptr()) as *const u8), (976 as i32), ((b"CDM HW intf command not valid =%d\0".as_ptr()) as *const u8), cmd);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

