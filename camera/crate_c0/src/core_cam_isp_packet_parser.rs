// ===========================================================================
// LAYER 1: Module Core Logic — cam_isp_packet_parser
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/hw_utils/cam_isp_packet_parser.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 16
unsafe extern "C" fn cam_isp_add_update_entry(mut cdm_bl_type: u32, mut prepare: *mut cam_hw_prepare_update_args, mut kmd_buf_info: *mut cam_kmd_buf_info, mut update_size: u32) {
    let mut num_ent: u32 = 0 as u32;
    let mut curr_update_entry: *mut cam_hw_update_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_update_entry);
    num_ent = (*(prepare)).num_hw_update_entries;
    curr_update_entry = (((((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))) as *mut cam_hw_update_entry);
    (*(curr_update_entry)).handle = (*(kmd_buf_info)).handle;
    (*(curr_update_entry)).len = update_size;
    (*(curr_update_entry)).offset = (*(kmd_buf_info)).offset;
    (*(curr_update_entry)).flags = cdm_bl_type;
    (*(curr_update_entry)).addr = ((((*(kmd_buf_info)).cpu_addr).wrapping_offset(({ let __a: u32 = (*(kmd_buf_info)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as u64);
    { let __old = num_ent; let __nv = (__old).wrapping_add(1); num_ent = __nv; __old };
    { let __lp = ((&raw mut (*(kmd_buf_info)).used_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(update_size); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(kmd_buf_info)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(update_size); *__lp = __nv; __nv };
    (*(prepare)).num_hw_update_entries = num_ent;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_update_entry\0".as_ptr()) as *const u8), (43 as i32), ((b"Add new entry: num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), ((num_ent).wrapping_sub((((1 as i32)) as u32))), (*(curr_update_entry)).handle, (*(curr_update_entry)).len, (*(curr_update_entry)).offset);
 };
}
 };
}

// source line 46
unsafe extern "C" fn cam_isp_combine_update_entry(mut prepare: *mut cam_hw_prepare_update_args, mut kmd_buf_info: *mut cam_kmd_buf_info, mut update_size: u32) {
    let mut num_ent: u32 = 0 as u32;
    let mut prev_update_entry: *mut cam_hw_update_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_update_entry);
    num_ent = (*(prepare)).num_hw_update_entries;
    prev_update_entry = (((((*(prepare)).hw_update_entries).wrapping_offset((((num_ent).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut cam_hw_update_entry);
    { let __lp = ((&raw mut (*(prev_update_entry)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(update_size); *__lp = __nv; __nv };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_combine_update_entry\0".as_ptr()) as *const u8), (62 as i32), ((b"Combined with prev entry: num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), ((num_ent).wrapping_sub((((1 as i32)) as u32))), (*(prev_update_entry)).handle, (*(prev_update_entry)).len, (*(prev_update_entry)).offset);
 };
}
 };
    { let __lp = ((&raw mut (*(kmd_buf_info)).used_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(update_size); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(kmd_buf_info)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(update_size); *__lp = __nv; __nv };
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_update_hw_entry(mut cdm_bl_type: u32, mut prepare: *mut cam_hw_prepare_update_args, mut kmd_buf_info: *mut cam_kmd_buf_info, mut update_size: u32, mut combine: bool) {
    if combine {
        cam_isp_combine_update_entry(prepare, kmd_buf_info, update_size);
    } else {
        cam_isp_add_update_entry(cdm_bl_type, prepare, kmd_buf_info, update_size);
    }
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_add_change_base(mut prepare: *mut cam_hw_prepare_update_args, mut res_list_isp_src: *mut list_head, mut change_base_args: *mut cam_isp_change_base_args, mut kmd_buf_info: *mut cam_kmd_buf_info) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw_mgr_res: *mut cam_isp_hw_mgr_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_mgr_res);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut get_base: cam_isp_hw_get_cmd_update = core::mem::zeroed::<cam_isp_hw_get_cmd_update>();
    let mut num_ent: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    num_ent = (*(prepare)).num_hw_update_entries;
    if ((((num_ent).wrapping_add((((1 as i32)) as u32)))) >= ((*(prepare)).max_hw_update_entries)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_change_base\0".as_ptr()) as *const u8), (100 as i32), ((b"Insufficient  HW entries :%d %d\0".as_ptr()) as *const u8), num_ent, (*(prepare)).max_hw_update_entries);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        hw_mgr_res = { {
}
((((((((*(res_list_isp_src)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_hw_mgr_res) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_isp_hw_mgr_res = { {
}
(((((((((*(hw_mgr_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_hw_mgr_res) }; hw_mgr_res = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(hw_mgr_res)).list)) as *mut list_head)) as *const list_head), ((res_list_isp_src) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(hw_mgr_res)).res_type) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                    if (!(!((*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).is_null())) {
                        continue '__kf_loop_2;
                    }
                    res = (*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize));
                    if (((*((*(res)).hw_intf)).hw_idx) != ((*(change_base_args)).base_idx)) {
                        continue '__kf_loop_2;
                    }
                    (get_base).res = res;
                    (get_base).cdm_id = (*(change_base_args)).cdm_id;
                    (get_base).cmd_type = (0 as u32);
                    ((get_base).cmd).cmd_buf_addr = ((*(kmd_buf_info)).cpu_addr).wrapping_offset(({ let __a: u32 = (*(kmd_buf_info)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
                    ((get_base).cmd).size = (((*(kmd_buf_info)).size).wrapping_sub((*(kmd_buf_info)).used_bytes));
                    rc = ((((*((*(res)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(res)).hw_intf)).hw_priv, (0 as u32), (((((&raw mut (get_base))) as *mut cam_isp_hw_get_cmd_update)) as *mut core::ffi::c_void), (((56u64)) as u32));
                    if (rc) != 0 {
                        return rc;
                    }
                    cam_isp_add_update_entry((((1 as i32)) as u32), prepare, kmd_buf_info, ((get_base).cmd).used_bytes);
                    return (0 as i32);
                }
            }
        }
    }
    return rc;
}

// source line 142
unsafe extern "C" fn cam_isp_update_dual_config(mut cmd_desc: *mut cam_cmd_buf_desc, mut split_id: u32, mut base_idx: u32, mut res_list_isp_out: *mut cam_isp_hw_mgr_res, mut out_map: *mut u8, mut out_base: u32, mut out_max: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dual_config: *mut cam_isp_dual_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_dual_config);
    let mut hw_mgr_res: *mut cam_isp_hw_mgr_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_mgr_res);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut dual_isp_update_args: cam_isp_hw_dual_isp_update_args = core::mem::zeroed::<cam_isp_hw_dual_isp_update_args>();
    let mut port_id: u32 = 0 as u32;
    let mut ports_plane_idx: u32 = 0 as u32;
    let mut len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut cpu_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cpu_addr_local: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut packet_size: u64 = 0 as u64;
    let mut stripe_total: u64 = 0 as u64;
    '__lbl_put_ref: {
        '__lbl_end: {
            rc = ((22 as i32)).wrapping_neg();
            port_id = (0 as u32);
            len = (0 as u64);
            remain_len = (0 as u64);
            cpu_addr_local = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            packet_size = (0 as u64);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_update_dual_config\0".as_ptr()) as *const u8), (165 as i32), ((b"cmd des size %d, length: %d\0".as_ptr()) as *const u8), (*(cmd_desc)).size, (*(cmd_desc)).length);
 };
}
 };
            rc = cam_packet_util_get_cmd_mem_addr((*(cmd_desc)).mem_handle, (((&raw mut (cpu_addr))) as *mut *mut u32), (((&raw mut (len))) as *mut u64));
            if (rc) != 0 {
                return rc;
            }
            if ((((len) < ((40u64)))) || ((((((*(cmd_desc)).offset) as u64)) >= (((len).wrapping_sub((40u64))))))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_update_dual_config\0".as_ptr()) as *const u8), (175 as i32), ((b"not enough buffer provided\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_put_ref;
            }
            remain_len = ((len).wrapping_sub((((*(cmd_desc)).offset) as u64)));
            { let __old = cpu_addr; let __nv = __old.wrapping_offset(({ let __a: u32 = (*(cmd_desc)).offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cpu_addr = __nv; __nv };
            packet_size = (((*(cmd_desc)).length) as u64);
            if ((packet_size) <= (remain_len)) {
                rc = cam_common_mem_kdup((((((&raw mut (cpu_addr_local))) as *mut *mut u32)) as *mut *mut core::ffi::c_void), ((cpu_addr) as *mut core::ffi::c_void), packet_size);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_update_dual_config\0".as_ptr()) as *const u8), (188 as i32), ((b"Alloc and copy cmd desc fail\0".as_ptr()) as *const u8));
 };
                    break '__lbl_put_ref;
                }
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_update_dual_config\0".as_ptr()) as *const u8), (193 as i32), ((b"Invalid packet header size %u\0".as_ptr()) as *const u8), packet_size);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_put_ref;
            }
            dual_config = ((cpu_addr_local) as *mut cam_isp_dual_config);
            if ((((((packet_size) < ((24 as u64)))) || ((((__must_check_overflow({ let (__w, __hi) = (((((core::ptr::read_unaligned(((&raw mut (*(dual_config)).num_ports)) as *const u32)) as u64)) as u128)).overflowing_mul((((96 as u64)) as u128)); let __ov = __hi || (__w > (u64::MAX as u128)); core::ptr::write_unaligned(((((&raw mut (stripe_total))) as *mut u64)) as *mut u64, __w as u64); __ov })) as i32)) != 0))) || (((stripe_total) > (((packet_size).wrapping_sub((24 as u64))))))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_update_dual_config\0".as_ptr()) as *const u8), (209 as i32), ((b"not enough buffer for all the dual configs\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (core::ptr::read_unaligned(((&raw mut (*(dual_config)).num_ports)) as *const u32)))) { break '__kf_loop_1; }
                    if ((i) >= (((out_max) & ((((255 as i32)) as u32))))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_update_dual_config\0".as_ptr()) as *const u8), (219 as i32), ((b"failed update for i:%d > size_isp_out:%d\0".as_ptr()) as *const u8), i, ((out_max) & ((((255 as i32)) as u32))));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    {
                        j = (0 as u32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                            ports_plane_idx = ((((j).wrapping_mul(((core::ptr::read_unaligned(((&raw mut (*(dual_config)).num_ports)) as *const u32)).wrapping_mul((((3 as i32)) as u32)))))).wrapping_add(((i).wrapping_mul((((3 as i32)) as u32)))));
                            if ((((*((((&raw mut (*(dual_config)).stripes_flex)) as *mut cam_isp_dual_stripe_config)).wrapping_offset((ports_plane_idx) as isize))).port_id) == ((0 as u32))) {
                                continue '__kf_loop_2;
                            }
                            port_id = ((*((((&raw mut (*(dual_config)).stripes_flex)) as *mut cam_isp_dual_stripe_config)).wrapping_offset((ports_plane_idx) as isize))).port_id;
                            hw_mgr_res = ((((res_list_isp_out).wrapping_offset(((*(out_map).wrapping_offset((((port_id) & ((((255 as i32)) as u32)))) as isize))) as isize))) as *mut cam_isp_hw_mgr_res);
                            if (!(!(hw_mgr_res).is_null())) {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_update_dual_config\0".as_ptr()) as *const u8), (236 as i32), ((b"Invalid isp out resource i %d num_out_res %d\0".as_ptr()) as *const u8), i, core::ptr::read_unaligned(((&raw mut (*(dual_config)).num_ports)) as *const u32));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            if (!(!((*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((j) as isize))).is_null())) {
                                continue '__kf_loop_2;
                            }
                            if (((*((*((*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((j) as isize)))).hw_intf)).hw_idx) != (base_idx)) {
                                continue '__kf_loop_2;
                            }
                            res = (*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((j) as isize));
                            if (((((*(res)).res_id) < (out_base))) || ((((*(res)).res_id) >= (out_max)))) {
                                continue '__kf_loop_2;
                            }
                            (dual_isp_update_args).split_id = j;
                            (dual_isp_update_args).res = res;
                            (dual_isp_update_args).dual_cfg = dual_config;
                            rc = ((((*((*(res)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(res)).hw_intf)).hw_priv, (((8 as i32)) as u32), (((((&raw mut (dual_isp_update_args))) as *mut cam_isp_hw_dual_isp_update_args)) as *mut core::ffi::c_void), (((24u64)) as u32));
                            if (rc) != 0 {
                                break '__lbl_end;
                            }
                        }
                    }
                }
            }
        } // label: end
        cam_common_mem_free(((cpu_addr_local) as *mut core::ffi::c_void));
    } // label: put_ref
    cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
    return rc;
    0 as i32
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_add_cmd_buf_update(mut res: *mut cam_isp_resource_node, mut hw_intf: *mut cam_hw_intf, mut cmd_type: u32, mut hw_cmd_type: u32, mut cmd_buf_addr: *mut u32, mut kmd_buf_remain_size: u32, mut cmd_update_data: *mut core::ffi::c_void, mut bytes_used: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cmd_update: cam_isp_hw_get_cmd_update = core::mem::zeroed::<cam_isp_hw_get_cmd_update>();
    let mut total_used_bytes: u32 = (0 as u32);
    (cmd_update).cmd_type = hw_cmd_type;
    ((cmd_update).cmd).cmd_buf_addr = cmd_buf_addr;
    ((cmd_update).cmd).size = kmd_buf_remain_size;
    ((cmd_update).cmd).used_bytes = (0 as u32);
    (cmd_update).data = cmd_update_data;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_cmd_buf_update\0".as_ptr()) as *const u8), (295 as i32), ((b"cmd_type %u cmd buffer 0x%pK, size %d\0".as_ptr()) as *const u8), (cmd_update).cmd_type, ((cmd_update).cmd).cmd_buf_addr, ((cmd_update).cmd).size);
 };
}
 };
    (cmd_update).res = res;
    rc = ((((*(hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(hw_intf)).hw_priv, (cmd_update).cmd_type, (((((&raw mut (cmd_update))) as *mut cam_isp_hw_get_cmd_update)) as *mut core::ffi::c_void), (((56u64)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_cmd_buf_update\0".as_ptr()) as *const u8), (305 as i32), ((b"get buf cmd error:%d cmd %d\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx, (cmd_update).cmd_type);
 };
        rc = ((12 as i32)).wrapping_neg();
        return rc;
    }
    { let __old = total_used_bytes; let __nv = __old.wrapping_add(((cmd_update).cmd).used_bytes); total_used_bytes = __nv; __nv };
    (*(bytes_used)) = total_used_bytes;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_cmd_buf_update\0".as_ptr()) as *const u8), (312 as i32), ((b"total_used_bytes %u\0".as_ptr()) as *const u8), total_used_bytes);
 };
}
 };
    return rc;
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_add_command_buffers(mut prepare: *mut cam_hw_prepare_update_args, mut kmd_buf_info: *mut cam_kmd_buf_info, mut base_info: *mut cam_isp_ctx_base_info, mut blob_handler_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, *mut u8) -> i32>, mut res_list_isp_out: *mut cam_isp_hw_mgr_res, mut out_map: *mut u8, mut out_base: u32, mut out_max: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cmd_meta_data: u32 = 0 as u32;
    let mut num_ent: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut base_idx: u32 = 0 as u32;
    let mut split_id: u32 = 0 as u32;
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut hw_entry: *mut cam_hw_update_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_update_entry);
    split_id = (*(base_info)).split_id;
    base_idx = (*(base_info)).idx;
    hw_entry = (*(prepare)).hw_update_entries;
    cmd_desc = (((((((cam_packet::__fld_ptr_payload_flex((((*(prepare)).packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*((*(prepare)).packet)).cmd_buf_offset) as isize)) as *mut cam_cmd_buf_desc);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_command_buffers\0".as_ptr()) as *const u8), (346 as i32), ((b"split id = %d, number of command buffers:%d\0".as_ptr()) as *const u8), split_id, (*((*(prepare)).packet)).num_cmd_buf);
 };
}
 };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(prepare)).packet)).num_cmd_buf))) { break '__kf_loop_1; }
            rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
            if (rc) != 0 {
                return rc;
            }
            num_ent = (*(prepare)).num_hw_update_entries;
            if (!((((*(cmd_desc).wrapping_offset((i) as isize))).length) != 0)) {
                continue '__kf_loop_1;
            }
            if ((((num_ent).wrapping_add((((1 as i32)) as u32)))) >= ((*(prepare)).max_hw_update_entries)) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_command_buffers\0".as_ptr()) as *const u8), (360 as i32), ((b"Insufficient  HW entries :%d %d\0".as_ptr()) as *const u8), num_ent, (*(prepare)).max_hw_update_entries);
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
            if (rc) != 0 {
                return rc;
            }
            cmd_meta_data = ((*(cmd_desc).wrapping_offset((i) as isize))).meta_data;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_command_buffers\0".as_ptr()) as *const u8), (371 as i32), ((b"meta type: %d, split_id: %d\0".as_ptr()) as *const u8), cmd_meta_data, split_id);
 };
}
 };
            match ((cmd_meta_data) as i128) {
                0 | 1 | 4 => '__kf_sw_2: {
                    if ((split_id) == ((0 as u32))) {
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).len = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle = ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle;
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset = ((*(cmd_desc).wrapping_offset((i) as isize))).offset;
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_command_buffers\0".as_ptr()) as *const u8), (386 as i32), ((b"Meta_Left num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), num_ent, ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle, ((*(hw_entry).wrapping_offset((num_ent) as isize))).len, ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset);
 };
}
 };
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).flags = (((2 as i32)) as u32);
                        { let __old = num_ent; let __nv = (__old).wrapping_add(1); num_ent = __nv; __old };
                    }
                    break '__kf_sw_2;
                },
                2 | 5 => '__kf_sw_2: {
                    if ((split_id) == ((((1 as i32)) as u32))) {
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).len = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle = ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle;
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset = ((*(cmd_desc).wrapping_offset((i) as isize))).offset;
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_command_buffers\0".as_ptr()) as *const u8), (402 as i32), ((b"Meta_Right num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), num_ent, ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle, ((*(hw_entry).wrapping_offset((num_ent) as isize))).len, ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset);
 };
}
 };
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).flags = (((2 as i32)) as u32);
                        { let __old = num_ent; let __nv = (__old).wrapping_add(1); num_ent = __nv; __old };
                    }
                    break '__kf_sw_2;
                },
                3 | 6 => '__kf_sw_2: {
                    ((*(hw_entry).wrapping_offset((num_ent) as isize))).len = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                    ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle = ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle;
                    ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset = ((*(cmd_desc).wrapping_offset((i) as isize))).offset;
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_command_buffers\0".as_ptr()) as *const u8), (417 as i32), ((b"Meta_Common num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), num_ent, ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle, ((*(hw_entry).wrapping_offset((num_ent) as isize))).len, ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset);
 };
}
 };
                    ((*(hw_entry).wrapping_offset((num_ent) as isize))).flags = (((2 as i32)) as u32);
                    { let __old = num_ent; let __nv = (__old).wrapping_add(1); num_ent = __nv; __old };
                    break '__kf_sw_2;
                },
                9 => '__kf_sw_2: {
                    rc = cam_isp_update_dual_config(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), split_id, base_idx, res_list_isp_out, out_map, out_base, out_max);
                    if (rc) != 0 {
                        return rc;
                    }
                    break '__kf_sw_2;
                },
                10 => '__kf_sw_2: {
                    if ((split_id) == ((0 as u32))) {
                        let mut blob_info: cam_isp_generic_blob_info = core::mem::zeroed::<cam_isp_generic_blob_info>();
                        (blob_info).prepare = prepare;
                        (blob_info).base_info = base_info;
                        (blob_info).kmd_buf_info = kmd_buf_info;
                        (blob_info).entry_added = ((0 as i32)) != 0;
                        rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), blob_handler_cb, (((((&raw mut (blob_info))) as *mut cam_isp_generic_blob_info)) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_command_buffers\0".as_ptr()) as *const u8), (444 as i32), ((b"Failed in processing blobs %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        num_ent = (*(prepare)).num_hw_update_entries;
                    }
                    break '__kf_sw_2;
                },
                11 => '__kf_sw_2: {
                    if ((split_id) == ((((1 as i32)) as u32))) {
                        let mut blob_info: cam_isp_generic_blob_info = core::mem::zeroed::<cam_isp_generic_blob_info>();
                        (blob_info).prepare = prepare;
                        (blob_info).base_info = base_info;
                        (blob_info).kmd_buf_info = kmd_buf_info;
                        (blob_info).entry_added = ((0 as i32)) != 0;
                        rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), blob_handler_cb, (((((&raw mut (blob_info))) as *mut cam_isp_generic_blob_info)) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_command_buffers\0".as_ptr()) as *const u8), (466 as i32), ((b"Failed in processing blobs %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        num_ent = (*(prepare)).num_hw_update_entries;
                    }
                    break '__kf_sw_2;
                },
                12 => '__kf_sw_2: {
                    {
                        let mut blob_info: cam_isp_generic_blob_info = core::mem::zeroed::<cam_isp_generic_blob_info>();
                        (blob_info).prepare = prepare;
                        (blob_info).base_info = base_info;
                        (blob_info).kmd_buf_info = kmd_buf_info;
                        (blob_info).entry_added = ((0 as i32)) != 0;
                        rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), blob_handler_cb, (((((&raw mut (blob_info))) as *mut cam_isp_generic_blob_info)) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_command_buffers\0".as_ptr()) as *const u8), (486 as i32), ((b"Failed in processing blobs %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        num_ent = (*(prepare)).num_hw_update_entries;
                    }
                    break '__kf_sw_2;
                },
                14 | 15 | 13 => '__kf_sw_2: {
                    if ((split_id) == ((0 as u32))) {
                        if (((*(prepare)).num_reg_dump_buf) >= ((((10 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_command_buffers\0".as_ptr()) as *const u8), (500 as i32), ((b"Descriptor count out of bounds: %d\0".as_ptr()) as *const u8), (*(prepare)).num_reg_dump_buf);
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        (*((((&raw mut (*(prepare)).reg_dump_buf_desc)) as *mut cam_cmd_buf_desc)).wrapping_offset(((*(prepare)).num_reg_dump_buf) as isize)) = (*(cmd_desc).wrapping_offset((i) as isize));
                        { let __lp = ((&raw mut (*(prepare)).num_reg_dump_buf)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_command_buffers\0".as_ptr()) as *const u8), (511 as i32), ((b"Added command buffer: %d desc_count: %d\0".as_ptr()) as *const u8), ((*(cmd_desc).wrapping_offset((i) as isize))).meta_data, (*(prepare)).num_reg_dump_buf);
 };
}
 };
                    }
                    break '__kf_sw_2;
                },
                21 | 22 | 23 | 24 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                16 | 17 | 18 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_command_buffers\0".as_ptr()) as *const u8), (525 as i32), ((b"invalid cdm command meta data %d\0".as_ptr()) as *const u8), cmd_meta_data);
 };
                    return ((22 as i32)).wrapping_neg();
                },
            }
            (*(prepare)).num_hw_update_entries = num_ent;
        }
    }
    return rc;
}

// source line 534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_add_command_buffers(mut prepare: *mut cam_hw_prepare_update_args, mut kmd_buf_info: *mut cam_kmd_buf_info, mut base_info: *mut cam_isp_ctx_base_info, mut blob_handler_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, *mut u8) -> i32>, mut res_list_sfe_out: *mut cam_isp_hw_mgr_res, mut out_map: *mut u8, mut out_base: u32, mut out_max: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cmd_meta_data: u32 = 0 as u32;
    let mut num_ent: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut split_id: u32 = 0 as u32;
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut hw_entry: *mut cam_hw_update_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_update_entry);
    split_id = (*(base_info)).split_id;
    hw_entry = (*(prepare)).hw_update_entries;
    cmd_desc = (((((((cam_packet::__fld_ptr_payload_flex((((*(prepare)).packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*((*(prepare)).packet)).cmd_buf_offset) as isize)) as *mut cam_cmd_buf_desc);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_sfe_add_command_buffers\0".as_ptr()) as *const u8), (562 as i32), ((b"split id = %d, number of command buffers:%d\0".as_ptr()) as *const u8), split_id, (*((*(prepare)).packet)).num_cmd_buf);
 };
}
 };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(prepare)).packet)).num_cmd_buf))) { break '__kf_loop_1; }
            rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
            if (rc) != 0 {
                return rc;
            }
            num_ent = (*(prepare)).num_hw_update_entries;
            if (!((((*(cmd_desc).wrapping_offset((i) as isize))).length) != 0)) {
                continue '__kf_loop_1;
            }
            if ((((num_ent).wrapping_add((((1 as i32)) as u32)))) >= ((*(prepare)).max_hw_update_entries)) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_add_command_buffers\0".as_ptr()) as *const u8), (576 as i32), ((b"Insufficient  HW entries :%d %d\0".as_ptr()) as *const u8), num_ent, (*(prepare)).max_hw_update_entries);
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
            if (rc) != 0 {
                return rc;
            }
            cmd_meta_data = ((*(cmd_desc).wrapping_offset((i) as isize))).meta_data;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_sfe_add_command_buffers\0".as_ptr()) as *const u8), (587 as i32), ((b"meta type: %d, split_id: %d\0".as_ptr()) as *const u8), cmd_meta_data, split_id);
 };
}
 };
            match ((cmd_meta_data) as i128) {
                21 => '__kf_sw_2: {
                    if ((split_id) == ((0 as u32))) {
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).len = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle = ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle;
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset = ((*(cmd_desc).wrapping_offset((i) as isize))).offset;
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_sfe_add_command_buffers\0".as_ptr()) as *const u8), (600 as i32), ((b"Meta_Left num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), num_ent, ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle, ((*(hw_entry).wrapping_offset((num_ent) as isize))).len, ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset);
 };
}
 };
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).flags = (((2 as i32)) as u32);
                        { let __old = num_ent; let __nv = (__old).wrapping_add(1); num_ent = __nv; __old };
                    }
                    break '__kf_sw_2;
                },
                22 => '__kf_sw_2: {
                    if ((split_id) == ((((1 as i32)) as u32))) {
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).len = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle = ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle;
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset = ((*(cmd_desc).wrapping_offset((i) as isize))).offset;
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_sfe_add_command_buffers\0".as_ptr()) as *const u8), (615 as i32), ((b"Meta_Right num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), num_ent, ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle, ((*(hw_entry).wrapping_offset((num_ent) as isize))).len, ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset);
 };
}
 };
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).flags = (((2 as i32)) as u32);
                        { let __old = num_ent; let __nv = (__old).wrapping_add(1); num_ent = __nv; __old };
                    }
                    break '__kf_sw_2;
                },
                23 => '__kf_sw_2: {
                    ((*(hw_entry).wrapping_offset((num_ent) as isize))).len = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                    ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle = ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle;
                    ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset = ((*(cmd_desc).wrapping_offset((i) as isize))).offset;
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_sfe_add_command_buffers\0".as_ptr()) as *const u8), (629 as i32), ((b"Meta_Common num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), num_ent, ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle, ((*(hw_entry).wrapping_offset((num_ent) as isize))).len, ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset);
 };
}
 };
                    ((*(hw_entry).wrapping_offset((num_ent) as isize))).flags = (((2 as i32)) as u32);
                    { let __old = num_ent; let __nv = (__old).wrapping_add(1); num_ent = __nv; __old };
                    break '__kf_sw_2;
                },
                24 => '__kf_sw_2: {
                    rc = cam_isp_update_dual_config(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), split_id, (*(base_info)).idx, res_list_sfe_out, out_map, out_base, out_max);
                    if (rc) != 0 {
                        return rc;
                    }
                    break '__kf_sw_2;
                },
                10 => '__kf_sw_2: {
                    if ((split_id) == ((0 as u32))) {
                        let mut blob_info: cam_isp_generic_blob_info = core::mem::zeroed::<cam_isp_generic_blob_info>();
                        (blob_info).prepare = prepare;
                        (blob_info).base_info = base_info;
                        (blob_info).kmd_buf_info = kmd_buf_info;
                        (blob_info).entry_added = ((0 as i32)) != 0;
                        rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), blob_handler_cb, (((((&raw mut (blob_info))) as *mut cam_isp_generic_blob_info)) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_add_command_buffers\0".as_ptr()) as *const u8), (656 as i32), ((b"Failed in processing blobs %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        num_ent = (*(prepare)).num_hw_update_entries;
                    }
                    break '__kf_sw_2;
                },
                11 => '__kf_sw_2: {
                    if ((split_id) == ((((1 as i32)) as u32))) {
                        let mut blob_info: cam_isp_generic_blob_info = core::mem::zeroed::<cam_isp_generic_blob_info>();
                        (blob_info).prepare = prepare;
                        (blob_info).base_info = base_info;
                        (blob_info).kmd_buf_info = kmd_buf_info;
                        (blob_info).entry_added = ((0 as i32)) != 0;
                        rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), blob_handler_cb, (((((&raw mut (blob_info))) as *mut cam_isp_generic_blob_info)) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_add_command_buffers\0".as_ptr()) as *const u8), (678 as i32), ((b"Failed in processing blobs %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        num_ent = (*(prepare)).num_hw_update_entries;
                    }
                    break '__kf_sw_2;
                },
                12 => '__kf_sw_2: {
                    {
                        let mut blob_info: cam_isp_generic_blob_info = core::mem::zeroed::<cam_isp_generic_blob_info>();
                        (blob_info).prepare = prepare;
                        (blob_info).base_info = base_info;
                        (blob_info).kmd_buf_info = kmd_buf_info;
                        (blob_info).entry_added = ((0 as i32)) != 0;
                        rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), blob_handler_cb, (((((&raw mut (blob_info))) as *mut cam_isp_generic_blob_info)) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_add_command_buffers\0".as_ptr()) as *const u8), (698 as i32), ((b"Failed in processing blobs %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        num_ent = (*(prepare)).num_hw_update_entries;
                    }
                    break '__kf_sw_2;
                },
                0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 13 | 14 | 15 | 16 | 17 | 18 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_add_command_buffers\0".as_ptr()) as *const u8), (723 as i32), ((b"invalid cdm command meta data %d\0".as_ptr()) as *const u8), cmd_meta_data);
 };
                    return ((22 as i32)).wrapping_neg();
                },
            }
            (*(prepare)).num_hw_update_entries = num_ent;
        }
    }
    return rc;
}

// source line 732
unsafe extern "C" fn cam_isp_validate_for_sfe_scratch(mut sfe_res_info: *mut cam_isp_sfe_scratch_buf_res_info, mut res_type: u32, mut out_base: u32) {
    let mut res_id_out: u32 = ((res_type) & ((((255 as i32)) as u32)));
    if ((res_id_out) < (((((out_base) & ((((255 as i32)) as u32)))).wrapping_add((*(sfe_res_info)).num_active_fe_rdis)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_validate_for_sfe_scratch\0".as_ptr()) as *const u8), (742 as i32), ((b"Buffer found for SFE port: 0x%x - skip scratch buffer\0".as_ptr()) as *const u8), res_type);
 };
}
 };
        { let __lp = ((&raw mut (*(sfe_res_info)).sfe_rdi_cfg_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((res_id_out) as u32))) as u32))); *__lp = __nv; __nv };
    }
}

// source line 747
unsafe extern "C" fn cam_isp_validate_for_ife_scratch(mut ife_res_info: *mut cam_isp_ife_scratch_buf_res_info, mut res_type: u32) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ife_res_info)).num_ports))) { break '__kf_loop_1; }
            if ((res_type) == ((*((((&raw mut (*(ife_res_info)).ife_scratch_resources)) as *mut u32)).wrapping_offset((i) as isize)))) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_validate_for_ife_scratch\0".as_ptr()) as *const u8), (757 as i32), ((b"Buffer found for IFE port: 0x%x - skip scratch buffer\0".as_ptr()) as *const u8), res_type);
 };
}
 };
                { let __lp = ((&raw mut (*(ife_res_info)).ife_scratch_cfg_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((i) as u32))) as u32))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 763
unsafe extern "C" fn cam_isp_io_buf_get_entries_util(mut buf_info: *mut cam_isp_io_buf_info, mut io_cfg: *mut cam_buf_io_cfg, mut hw_mgr_res: *mut *mut cam_isp_hw_mgr_res) -> i32 {
    let mut res_id: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut map_entries: *mut cam_hw_fence_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_fence_map_entry);
    let mut hw_mgr_res_temp: *mut cam_isp_hw_mgr_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_mgr_res);
    let mut found: bool = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_isp_io_buf_get_entries_util\0".as_ptr()) as *const u8), (778 as i32), ((b"req_id %llu resource_type:%d fence:%d direction %d format %d\0".as_ptr()) as *const u8), ((*((*((*(buf_info)).prepare)).packet)).header).request_id, (*(io_cfg)).resource_type, (*(io_cfg)).fence, (*(io_cfg)).direction, (*(io_cfg)).format);
 };
}
 };
    if (((*(io_cfg)).direction) == ((((2 as i32)) as u32))) {
        res_id = (((*(io_cfg)).resource_type) & ((((255 as i32)) as u32)));
        if (((((*(io_cfg)).resource_type) < ((*(buf_info)).out_base))) || ((((*(io_cfg)).resource_type) >= ((*(buf_info)).out_max)))) {
            return ((42 as i32)).wrapping_neg();
        }
        if (((((*((*(buf_info)).base)).hw_type) == ((((7 as i32)) as u32)))) && (((((*((*(buf_info)).scratch_check_cfg)).validate_for_sfe) as i32)) != 0)) {
            cam_isp_validate_for_sfe_scratch((((&raw mut (*((*(buf_info)).scratch_check_cfg)).sfe_scratch_res_info)) as *mut cam_isp_sfe_scratch_buf_res_info), (*(io_cfg)).resource_type, (*(buf_info)).out_base);
        } else {
            if (((((*((*(buf_info)).base)).hw_type) == ((((2 as i32)) as u32)))) && (((((*((*(buf_info)).scratch_check_cfg)).validate_for_ife) as i32)) != 0)) {
                cam_isp_validate_for_ife_scratch((((&raw mut (*((*(buf_info)).scratch_check_cfg)).ife_scratch_res_info)) as *mut cam_isp_ife_scratch_buf_res_info), (*(io_cfg)).resource_type);
            }
        }
        (*(hw_mgr_res)) = (((((*(buf_info)).res_list_isp_out).wrapping_offset(((*((*(buf_info)).out_map).wrapping_offset((res_id) as isize))) as isize))) as *mut cam_isp_hw_mgr_res);
        if (((*((*(hw_mgr_res)))).res_type) == ((0 as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_io_buf_get_entries_util\0".as_ptr()) as *const u8), (802 as i32), ((b"io res id:%d not valid\0".as_ptr()) as *const u8), (*(io_cfg)).resource_type);
 };
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        if (((*(io_cfg)).direction) == ((((1 as i32)) as u32))) {
            found = ((0 as i32)) != 0;
            res_id = (*(io_cfg)).resource_type;
            if (!(!((*(buf_info)).res_list_in_rd).is_null())) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_io_buf_get_entries_util\0".as_ptr()) as *const u8), (814 as i32), ((b"No BUS Read supported hw_type %d io_cfg %d req:%d type:%d fence:%d\0".as_ptr()) as *const u8), (*((*(buf_info)).base)).hw_type, (*((*((*(buf_info)).prepare)).packet)).num_io_configs, ((*((*((*(buf_info)).prepare)).packet)).header).request_id, (*(io_cfg)).resource_type, (*(io_cfg)).fence);
 };
}
 };
                return ((42 as i32)).wrapping_neg();
            }
            if (((*((*(buf_info)).base)).hw_type) != ((((7 as i32)) as u32))) {
                res_id = (((2 as i32)) as u32);
            }
            {
                { { let __lp = (hw_mgr_res) as *mut *mut cam_isp_hw_mgr_res; let __v: *mut cam_isp_hw_mgr_res = { {
}
((((((((*((*(buf_info)).res_list_in_rd)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_hw_mgr_res) }; *__lp = __v; __v }; { let __v: *mut cam_isp_hw_mgr_res = { {
}
(((((((((*((*(hw_mgr_res)))).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_hw_mgr_res) }; hw_mgr_res_temp = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __lp = (hw_mgr_res) as *mut *mut cam_isp_hw_mgr_res; let __v: *mut cam_isp_hw_mgr_res = hw_mgr_res_temp; *__lp = __v; __v }; { let __v: *mut cam_isp_hw_mgr_res = { {
}
(((((((((*(hw_mgr_res_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_hw_mgr_res) }; hw_mgr_res_temp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*((*(hw_mgr_res)))).list)) as *mut list_head)) as *const list_head), (((*(buf_info)).res_list_in_rd) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*((*(hw_mgr_res)))).res_id) == (res_id)) {
                        found = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
            if (!(found)) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_io_buf_get_entries_util\0".as_ptr()) as *const u8), (829 as i32), ((b"No Read resource\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_io_buf_get_entries_util\0".as_ptr()) as *const u8), (835 as i32), ((b"Invalid io config direction :%d\0".as_ptr()) as *const u8), (*(io_cfg)).direction);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (*(buf_info)).fill_fence {
        if (((((*(io_cfg)).direction) == ((((2 as i32)) as u32)))) && ((((*((*(buf_info)).prepare)).num_out_map_entries) < ((*((*(buf_info)).prepare)).max_out_map_entries)))) {
            num_entries = (*((*(buf_info)).prepare)).num_out_map_entries;
            map_entries = (((((*((*(buf_info)).prepare)).out_map_entries).wrapping_offset((num_entries) as isize))) as *mut cam_hw_fence_map_entry);
            { let __lp = ((&raw mut (*((*(buf_info)).prepare)).num_out_map_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if (((((*(io_cfg)).direction) == ((((1 as i32)) as u32)))) && ((((*((*(buf_info)).prepare)).num_in_map_entries) < ((*((*(buf_info)).prepare)).max_in_map_entries)))) {
                num_entries = (*((*(buf_info)).prepare)).num_in_map_entries;
                map_entries = (((((*((*(buf_info)).prepare)).in_map_entries).wrapping_offset((num_entries) as isize))) as *mut cam_hw_fence_map_entry);
                { let __lp = ((&raw mut (*((*(buf_info)).prepare)).num_in_map_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_io_buf_get_entries_util\0".as_ptr()) as *const u8), (859 as i32), ((b"dir: %d max_ln:%d max_out: %u in: %u out %u\0".as_ptr()) as *const u8), (*(io_cfg)).direction, (*((*(buf_info)).prepare)).max_in_map_entries, (*((*(buf_info)).prepare)).max_out_map_entries, (*((*(buf_info)).prepare)).num_in_map_entries, (*((*(buf_info)).prepare)).num_out_map_entries);
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
        (*(map_entries)).resource_handle = (*(io_cfg)).resource_type;
        (*(map_entries)).sync_id = (*(io_cfg)).fence;
        (*(map_entries)).early_sync_id = (*(io_cfg)).early_fence;
        if (((*(buf_info)).major_version) == ((((3 as i32)) as u32))) {
            (*(map_entries)).hw_ctxt_id = (*(io_cfg)).flag;
        } else {
            (*(map_entries)).hw_ctxt_id = (0 as u32);
        }
    }
    return (0 as i32);
}

// source line 875
unsafe extern "C" fn cam_isp_add_io_buffers_util(mut buf_info: *mut cam_isp_io_buf_info, mut io_cfg: *mut cam_buf_io_cfg, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut secure_mode_cmd: u32 = 0 as u32;
    let mut bus_update_cmd: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    let mut io_addr: [u64; 3] = core::mem::zeroed::<[u64; 3]>();
    let mut update_buf: cam_isp_hw_get_cmd_update = core::mem::zeroed::<cam_isp_hw_get_cmd_update>();
    let mut bus_port_update: cam_isp_hw_get_wm_update = core::mem::zeroed::<cam_isp_hw_get_wm_update>();
    let mut out_map_entry: *mut cam_hw_fence_map_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_fence_map_entry);
    let mut old_head_entry: *mut cam_smmu_buffer_tracker = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_buffer_tracker);
    let mut new_head_entry: *mut cam_smmu_buffer_tracker = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_buffer_tracker);
    let mut kmd_buf_remain_size: u32 = 0 as u32;
    let mut plane_id: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut image_buf_addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut image_buf_offset: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut size: u64 = 0 as u64;
    let mut mmu_hdl: i32 = 0 as i32;
    let mut is_buf_secure: bool = false;
    let mut secure_mode: cam_isp_hw_get_cmd_update = core::mem::zeroed::<cam_isp_hw_get_cmd_update>();
    let mut mode: u32 = (0 as u32);
    if (((*(io_cfg)).direction) == ((((2 as i32)) as u32))) {
        secure_mode_cmd = (((6 as i32)) as u32);
        bus_update_cmd = (((1 as i32)) as u32);
    } else {
        if (((*(io_cfg)).direction) == ((((1 as i32)) as u32))) {
            secure_mode_cmd = (((7 as i32)) as u32);
            bus_update_cmd = (((2 as i32)) as u32);
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (906 as i32), ((b"Invalid dir %d\0".as_ptr()) as *const u8), (*(io_cfg)).direction);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (!(!(res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (912 as i32), ((b"invalid res, io res id:%d split_id :%d\0".as_ptr()) as *const u8), (*(io_cfg)).resource_type, (*((*(buf_info)).base)).split_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(res)).res_state) < ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (917 as i32), ((b"Inactive res ID: 0x%x state: %d\0".as_ptr()) as *const u8), (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(res)).res_id) != ((*(io_cfg)).resource_type)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (923 as i32), ((b"err res id:%d io res id:%d\0".as_ptr()) as *const u8), (*(res)).res_id, (*(io_cfg)).resource_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    old_head_entry = { let mut head__: *mut list_head = (*((*(buf_info)).prepare)).buf_tracker;
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_smmu_buffer_tracker) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_buffer_tracker) }) };
    (secure_mode).cmd_type = secure_mode_cmd;
    (secure_mode).res = res;
    (secure_mode).data = (((((&raw mut (mode))) as *mut u32)) as *mut core::ffi::c_void);
    if (!(!((*(res)).hw_intf).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (934 as i32), ((b"Invalid hw intf for res: 0x%x\0".as_ptr()) as *const u8), (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = ((((*((*(res)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(res)).hw_intf)).hw_priv, secure_mode_cmd, (((((&raw mut (secure_mode))) as *mut cam_isp_hw_get_cmd_update)) as *mut core::ffi::c_void), (((56u64)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (943 as i32), ((b"Get secure mode failed cmd_type %d res_id %d\0".as_ptr()) as *const u8), secure_mode_cmd, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (io_addr))) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    {
        plane_id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = plane_id; let __nv = (__old).wrapping_add(1); plane_id = __nv; __old }; }
            if !(((plane_id) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset((plane_id) as isize))) != 0)) {
                break '__kf_loop_1;
            }
            is_buf_secure = cam_mem_is_secure_buf((*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset((plane_id) as isize)));
            if ((((mode) == ((((1 as i32)) as u32)))) && ((((is_buf_secure) as i32)) != 0)) {
                mmu_hdl = (*(buf_info)).sec_iommu_hdl;
            } else {
                if ((((mode) == ((0 as u32)))) && ((!(is_buf_secure)))) {
                    mmu_hdl = (*(buf_info)).iommu_hdl;
                } else {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (963 as i32), ((b"Invalid hdl: port mode[%u], buf mode[%u]\0".as_ptr()) as *const u8), mode, ((is_buf_secure) as i32));
 };
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            rc = cam_mem_get_io_buf((*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset((plane_id) as isize)), mmu_hdl, (((((((&raw mut (io_addr))) as *mut u64)).wrapping_offset((plane_id) as isize))) as *mut u64), (((&raw mut (size))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (if (((!((plane_id) != 0))) && ((((*(io_cfg)).direction) == ((((2 as i32)) as u32))))) { (*((*(buf_info)).prepare)).buf_tracker } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head) }));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (972 as i32), ((b"no io addr for plane%d\0".as_ptr()) as *const u8), plane_id);
 };
                rc = ((12 as i32)).wrapping_neg();
                return rc;
            }
            { let __lp = ((((((&raw mut (io_addr))) as *mut u64)).wrapping_offset((plane_id) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(io_cfg)).offsets)) as *mut u32)).wrapping_offset((plane_id) as isize))) as u64)); *__lp = __nv; __nv };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (980 as i32), ((b"get io_addr for plane %d: 0x%llx, mem_hdl=0x%x\0".as_ptr()) as *const u8), plane_id, (*((((&raw mut (io_addr))) as *mut u64)).wrapping_offset((plane_id) as isize)), (*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset((plane_id) as isize)));
 };
}
 };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (983 as i32), ((b"mmu_hdl=0x%x, size=%d, end=0x%x\0".as_ptr()) as *const u8), mmu_hdl, ((size) as i32), (((*((((&raw mut (io_addr))) as *mut u64)).wrapping_offset((plane_id) as isize))).wrapping_add(size)));
 };
}
 };
        }
    }
    if (!((plane_id) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (987 as i32), ((b"No valid planes for res%d\0".as_ptr()) as *const u8), (*(res)).res_id);
 };
        rc = ((12 as i32)).wrapping_neg();
        return rc;
    }
    if (((*((*(buf_info)).kmd_buf_info)).used_bytes) < ((*((*(buf_info)).kmd_buf_info)).size)) {
        kmd_buf_remain_size = (((*((*(buf_info)).kmd_buf_info)).size).wrapping_sub((*((*(buf_info)).kmd_buf_info)).used_bytes));
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (997 as i32), ((b"no free kmd memory for base %d\0".as_ptr()) as *const u8), (*((*(buf_info)).base)).idx);
 };
        rc = ((12 as i32)).wrapping_neg();
        return rc;
    }
    (update_buf).res = res;
    (update_buf).cmd_type = bus_update_cmd;
    ((update_buf).cmd).cmd_buf_addr = ((*((*(buf_info)).kmd_buf_info)).cpu_addr).wrapping_offset(({ let __a: u32 = (*((*(buf_info)).kmd_buf_info)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
    (bus_port_update).image_buf = (((&raw mut (io_addr))) as *mut u64);
    (bus_port_update).num_buf = plane_id;
    (bus_port_update).io_cfg = io_cfg;
    (bus_port_update).frame_header = (0 as u64);
    (bus_port_update).fh_enabled = ((0 as i32)) != 0;
    {
        plane_id = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = plane_id; let __nv = (__old).wrapping_add(1); plane_id = __nv; __old }; }
            if !(((plane_id) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
            (*((((&raw mut (bus_port_update).image_buf_offset)) as *mut u32)).wrapping_offset((plane_id) as isize)) = (0 as u32);
        }
    }
    if ((((((*((*(buf_info)).frame_hdr)).frame_header_enable) as i32)) != 0) && ((!(((*((*(buf_info)).frame_hdr)).frame_header_res_id) != 0)))) {
        (bus_port_update).frame_header = (*((*(buf_info)).frame_hdr)).frame_header_iova_addr;
        (bus_port_update).local_id = ((((*((*((*(buf_info)).prepare)).packet)).header).request_id) as u32);
    }
    ((update_buf).cmd).size = kmd_buf_remain_size;
    if (((*(io_cfg)).direction) == ((((2 as i32)) as u32))) {
        cam_isp_hw_get_cmd_update::__fld_set_wm_update((((&raw mut (update_buf))) as *mut cam_isp_hw_get_cmd_update), (((&raw mut (bus_port_update))) as *mut cam_isp_hw_get_wm_update));
    } else {
        if (((*(io_cfg)).direction) == ((((1 as i32)) as u32))) {
            cam_isp_hw_get_cmd_update::__fld_set_rm_update((((&raw mut (update_buf))) as *mut cam_isp_hw_get_cmd_update), (((&raw mut (bus_port_update))) as *mut cam_isp_hw_get_wm_update));
        }
    }
    (update_buf).use_scratch_cfg = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (1031 as i32), ((b"cmd buffer 0x%pK, size %d\0".as_ptr()) as *const u8), ((update_buf).cmd).cmd_buf_addr, ((update_buf).cmd).size);
 };
}
 };
    rc = ((((*((*(res)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(res)).hw_intf)).hw_priv, bus_update_cmd, (((((&raw mut (update_buf))) as *mut cam_isp_hw_get_cmd_update)) as *mut core::ffi::c_void), (((56u64)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (1039 as i32), ((b"get buf cmd error:%d\0".as_ptr()) as *const u8), (*(res)).res_id);
 };
        rc = ((12 as i32)).wrapping_neg();
        return rc;
    }
    if (bus_port_update).fh_enabled {
        (*((*(buf_info)).frame_hdr)).frame_header_res_id = (*(res)).res_id;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (1049 as i32), ((b"Frame header enabled for res: 0x%x iova: %pK\0".as_ptr()) as *const u8), (*((*(buf_info)).frame_hdr)).frame_header_res_id, (bus_port_update).frame_header);
 };
}
 };
    }
    { let __lp = ((&raw mut (*((*(buf_info)).kmd_buf_info)).used_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((update_buf).cmd).used_bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*((*(buf_info)).kmd_buf_info)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((update_buf).cmd).used_bytes); *__lp = __nv; __nv };
    if (((*(io_cfg)).direction) == ((((2 as i32)) as u32))) {
        if (*(buf_info)).fill_fence {
            num_entries = (((*((*(buf_info)).prepare)).num_out_map_entries).wrapping_sub((((1 as i32)) as u32)));
            out_map_entry = (((((*((*(buf_info)).prepare)).out_map_entries).wrapping_offset((num_entries) as isize))) as *mut cam_hw_fence_map_entry);
            if (!(!(out_map_entry).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (1061 as i32), ((b"out_map_entry is NULL\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                return rc;
            }
            image_buf_addr = (((&raw mut (*(out_map_entry)).image_buf_addr)) as *mut u64);
            image_buf_offset = (((&raw mut (bus_port_update).image_buf_offset)) as *mut u32);
            if (((*((*(buf_info)).base)).split_id) == ((0 as u32))) {
                {
                    plane_id = (0 as u32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = plane_id; let __nv = (__old).wrapping_add(1); plane_id = __nv; __old }; }
                        if !(((plane_id) < ((((3 as i32)) as u32)))) { break '__kf_loop_3; }
                        (*(image_buf_addr).wrapping_offset((plane_id) as isize)) = (((*((((&raw mut (io_addr))) as *mut u64)).wrapping_offset((plane_id) as isize))).wrapping_add((((*(image_buf_offset).wrapping_offset((plane_id) as isize))) as u64)));
                    }
                }
            }
            new_head_entry = { let mut head__: *mut list_head = (*((*(buf_info)).prepare)).buf_tracker;
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_smmu_buffer_tracker) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_buffer_tracker) }) };
            if ((!(new_head_entry).is_null()) && (((old_head_entry) != (new_head_entry)))) {
                (*(out_map_entry)).buffer_tracker = new_head_entry;
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_io_buffers_util\0".as_ptr()) as *const u8), (1083 as i32), ((b"[SMMU_BT] Tracking io_buf, buf_handle: 0x%x, fd: 0x%x, res_id: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((*(out_map_entry)).buffer_tracker)).ion_fd, (*(res)).res_id);
 };
}
 };
            }
        }
    }
    return rc;
}

// source line 1091
unsafe extern "C" fn cam_isp_add_io_buffers_mc(mut mc_io_cfg: *mut u64, mut io_info: *mut cam_isp_io_buf_info, mut num_ports: u8, mut ctxt_id: u32) -> i32 {
    let mut bytes_used: u32 = 0 as u32;
    let mut kmd_buf_remain_size: u32 = 0 as u32;
    let mut cmd_buf_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut hw_mgr_res: *mut cam_isp_hw_mgr_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_mgr_res);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut max_out: u8 = (0 as u8);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    if (((*((*(io_info)).kmd_buf_info)).used_bytes) < ((*((*(io_info)).kmd_buf_info)).size)) {
        kmd_buf_remain_size = (((*((*(io_info)).kmd_buf_info)).size).wrapping_sub((*((*(io_info)).kmd_buf_info)).used_bytes));
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_mc\0".as_ptr()) as *const u8), (1113 as i32), ((b"no free kmd memory for base=%d bytes_used=%u buf_size=%u\0".as_ptr()) as *const u8), (*((*(io_info)).base)).idx, (*((*(io_info)).kmd_buf_info)).used_bytes, (*((*(io_info)).kmd_buf_info)).size);
 };
        rc = ((12 as i32)).wrapping_neg();
        return rc;
    }
    cmd_buf_addr = ((*((*(io_info)).kmd_buf_info)).cpu_addr).wrapping_offset(({ let __a: u32 = (*((*(io_info)).kmd_buf_info)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
    rc = cam_isp_add_cmd_buf_update((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node), (*(io_info)).hw_intf, (((74 as i32)) as u32), (((74 as i32)) as u32), ((((cmd_buf_addr) as *mut core::ffi::c_void)) as *mut u32), kmd_buf_remain_size, (((((&raw mut (ctxt_id))) as *mut u32)) as *mut core::ffi::c_void), (((&raw mut (bytes_used))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_mc\0".as_ptr()) as *const u8), (1131 as i32), ((b"Adding MC context[%u] failed for base[%d]\0".as_ptr()) as *const u8), ctxt_id, (*((*(io_info)).base)).idx);
 };
        return rc;
    }
    { let __lp = ((&raw mut (*((*(io_info)).kmd_buf_info)).used_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(bytes_used); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*((*(io_info)).kmd_buf_info)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(bytes_used); *__lp = __nv; __nv };
    max_out = (((*(io_info)).out_max) as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_ports) as i32)))) { break '__kf_loop_1; }
            rc = cam_isp_io_buf_get_entries_util(io_info, (((*(mc_io_cfg).wrapping_offset((((((((max_out) as u32)).wrapping_mul(ctxt_id))).wrapping_add(((i) as u32)))) as isize))) as *mut cam_buf_io_cfg), (((&raw mut (hw_mgr_res))) as *mut *mut cam_isp_hw_mgr_res));
            if (!(!(hw_mgr_res).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_mc\0".as_ptr()) as *const u8), (1144 as i32), ((b"hw_mgr res is NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            res = (*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((*((*(io_info)).base)).split_id) as isize));
            if (!(!(res).is_null())) {
                continue '__kf_loop_1;
            }
            rc = cam_isp_add_io_buffers_util(io_info, (((*(mc_io_cfg).wrapping_offset((((((((max_out) as u32)).wrapping_mul(ctxt_id))).wrapping_add(((i) as u32)))) as isize))) as *mut cam_buf_io_cfg), res);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers_mc\0".as_ptr()) as *const u8), (1158 as i32), ((b"ctxt[%d] io_cfg[%d] add buf failed rc %d\0".as_ptr()) as *const u8), ctxt_id, i, rc);
 };
                return rc;
            }
        }
    }
    return rc;
}

// source line 1166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_add_io_buffers(mut io_info: *mut cam_isp_io_buf_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut hw_mgr_res: *mut cam_isp_hw_mgr_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_mgr_res);
    let mut i: u32 = 0 as u32;
    let mut curr_used_bytes: u32 = 0 as u32;
    let mut bytes_updated: u32 = 0 as u32;
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut ctxt_id: i32 = 0 as i32;
    let mut num_ports: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut max_out_res: u8 = 0 as u8;
    let mut mc_cfg: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut major_version: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        rc = (0 as i32);
        io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
        hw_mgr_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_mgr_res);
        curr_used_bytes = (0 as u32);
        bytes_updated = (0 as u32);
        res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
        ctxt_id = (0 as i32);
        num_ports = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        max_out_res = (0 as u8);
        mc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
        major_version = (0 as u32);
        io_cfg = (((((((cam_packet::__fld_ptr_payload_flex((((*((*(io_info)).prepare)).packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*((*((*(io_info)).prepare)).packet)).io_configs_offset) as isize)) as *mut cam_buf_io_cfg);
        curr_used_bytes = (*((*(io_info)).kmd_buf_info)).used_bytes;
        if (((((*((*(io_info)).prepare)).num_hw_update_entries).wrapping_add((((1 as i32)) as u32)))) >= ((*((*(io_info)).prepare)).max_hw_update_entries)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers\0".as_ptr()) as *const u8), (1191 as i32), ((b"Insufficient  HW entries :%d %d\0".as_ptr()) as *const u8), (*((*(io_info)).prepare)).num_hw_update_entries, (*((*(io_info)).prepare)).max_hw_update_entries);
 };
            return ((22 as i32)).wrapping_neg();
        }
        max_out_res = (((((*(io_info)).out_max) & ((((255 as i32)) as u32)))) as u8);
        major_version = (*(io_info)).major_version;
        if ((major_version) == ((((3 as i32)) as u32))) {
            if ((((max_out_res) as i32)) == ((0 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers\0".as_ptr()) as *const u8), (1200 as i32), ((b"Invalid max_out_res: 0\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            mc_cfg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((24 as u64)).wrapping_mul(((max_out_res) as u64))));
    {
    }
} else {
    _res = vzalloc_noprof((((24 as u64)).wrapping_mul(((max_out_res) as u64))));
}
_res } }) as *mut u64);
            if (!(!(mc_cfg).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers\0".as_ptr()) as *const u8), (1206 as i32), ((b"Memory allocation failed for MC cases\0".as_ptr()) as *const u8));
 };
                return ((12 as i32)).wrapping_neg();
            }
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*((*((*(io_info)).prepare)).packet)).num_io_configs))) { break '__kf_loop_1; }
                if ((major_version) == ((((3 as i32)) as u32))) {
                    if ((((((*(io_cfg).wrapping_offset((i) as isize))).flag) < ((((1 as i32)) as u32)))) || (((((*(io_cfg).wrapping_offset((i) as isize))).flag) > ((((4 as i32)) as u32))))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers\0".as_ptr()) as *const u8), (1217 as i32), ((b"Invalid hw context id: 0x%x for io cfg: %d\0".as_ptr()) as *const u8), ((*(io_cfg).wrapping_offset((i) as isize))).flag, i);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    ctxt_id = (({ let __v = (((((*(io_cfg).wrapping_offset((i) as isize))).flag) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }).wrapping_sub((1 as i32)));
                    if ((((ctxt_id) < ((0 as i32)))) || (((ctxt_id) >= ((3 as i32))))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers\0".as_ptr()) as *const u8), (1228 as i32), ((b"Invalid ctxt_id %d (valid: 0-%d) req_id %llu resource_type:%d\0".as_ptr()) as *const u8), ctxt_id, (2 as i32), ((*((*((*(io_info)).prepare)).packet)).header).request_id, ((*(io_cfg).wrapping_offset((i) as isize))).resource_type);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    if (((((*((((&raw mut (num_ports))) as *mut u8)).wrapping_offset((ctxt_id) as isize))) as i32)) >= (((max_out_res) as i32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers\0".as_ptr()) as *const u8), (1237 as i32), ((b"Port count %u exceeds max_out_res %u for ctxt_id %d\0".as_ptr()) as *const u8), (((*((((&raw mut (num_ports))) as *mut u8)).wrapping_offset((ctxt_id) as isize))) as i32), ((max_out_res) as i32), ctxt_id);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    (*(mc_cfg).wrapping_offset((((((((max_out_res) as i32)).wrapping_mul(ctxt_id))).wrapping_add((((*((((&raw mut (num_ports))) as *mut u8)).wrapping_offset((ctxt_id) as isize))) as i32)))) as isize)) = ((((((io_cfg).wrapping_offset((i) as isize))) as *mut cam_buf_io_cfg)) as u64);
                    { let __lp = ((((((&raw mut (num_ports))) as *mut u8)).wrapping_offset((ctxt_id) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                } else {
                    rc = cam_isp_io_buf_get_entries_util(io_info, ((((io_cfg).wrapping_offset((i) as isize))) as *mut cam_buf_io_cfg), (((&raw mut (hw_mgr_res))) as *mut *mut cam_isp_hw_mgr_res));
                    if ((rc) == (((42 as i32)).wrapping_neg())) {
                        rc = (0 as i32);
                        continue '__kf_loop_1;
                    } else {
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers\0".as_ptr()) as *const u8), (1250 as i32), ((b"io_cfg[%d] failed rc %d\0".as_ptr()) as *const u8), i, rc);
 };
                            return rc;
                        }
                    }
                    if (!(!(hw_mgr_res).is_null())) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers\0".as_ptr()) as *const u8), (1255 as i32), ((b"hw_mgr res is NULL\0".as_ptr()) as *const u8));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    res = (*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((*((*(io_info)).base)).split_id) as isize));
                    if (!(!(res).is_null())) {
                        continue '__kf_loop_1;
                    }
                    rc = cam_isp_add_io_buffers_util(io_info, ((((io_cfg).wrapping_offset((i) as isize))) as *mut cam_buf_io_cfg), res);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers\0".as_ptr()) as *const u8), (1265 as i32), ((b"io_cfg[%d] add buf failed rc %d\0".as_ptr()) as *const u8), i, rc);
 };
                        return rc;
                    }
                }
            }
        }
        if ((major_version) == ((((3 as i32)) as u32))) {
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
                    if (!(((*((((&raw mut (num_ports))) as *mut u8)).wrapping_offset((i) as isize))) != 0)) {
                        continue '__kf_loop_2;
                    }
                    rc = cam_isp_add_io_buffers_mc(mc_cfg, io_info, (*((((&raw mut (num_ports))) as *mut u8)).wrapping_offset((i) as isize)), i);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_io_buffers\0".as_ptr()) as *const u8), (1279 as i32), ((b"MC context[%u] failed for base[%d]\0".as_ptr()) as *const u8), i, (*((*(io_info)).base)).idx);
 };
                        break '__lbl_err;
                    }
                }
            }
            vfree(((mc_cfg) as *const core::ffi::c_void));
        }
        bytes_updated = (((*((*(io_info)).kmd_buf_info)).used_bytes).wrapping_sub(curr_used_bytes));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_io_buffers\0".as_ptr()) as *const u8), (1289 as i32), ((b"io_cfg_used_bytes %d, fill_fence %d\0".as_ptr()) as *const u8), bytes_updated, (((*(io_info)).fill_fence) as i32));
 };
}
 };
        if (bytes_updated) != 0 {
            { let __lp = ((&raw mut (*((*(io_info)).kmd_buf_info)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(bytes_updated); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*((*(io_info)).kmd_buf_info)).used_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(bytes_updated); *__lp = __nv; __nv };
            cam_isp_update_hw_entry((((3 as i32)) as u32), (*(io_info)).prepare, (*(io_info)).kmd_buf_info, bytes_updated, ((0 as i32)) != 0);
        }
        return rc;
    } // label: err
    if !(mc_cfg).is_null() {
        vfree(((mc_cfg) as *const core::ffi::c_void));
    }
    return rc;
    0 as i32
}

// source line 1312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_add_reg_update(mut prepare: *mut cam_hw_prepare_update_args, mut res_list_isp_src: *mut list_head, mut base_idx: u32, mut kmd_buf_info: *mut cam_kmd_buf_info, mut combine: bool) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut hw_mgr_res: *mut cam_isp_hw_mgr_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_mgr_res);
    let mut get_regup: cam_isp_hw_get_cmd_update = core::mem::zeroed::<cam_isp_hw_get_cmd_update>();
    let mut kmd_buf_remain_size: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut reg_update_size: u32 = 0 as u32;
    if (((((*(prepare)).num_hw_update_entries).wrapping_add((((1 as i32)) as u32)))) >= ((*(prepare)).max_hw_update_entries)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_reg_update\0".as_ptr()) as *const u8), (1330 as i32), ((b"Insufficient  HW entries :%d %d\0".as_ptr()) as *const u8), (*(prepare)).num_hw_update_entries, (*(prepare)).max_hw_update_entries);
 };
        return ((22 as i32)).wrapping_neg();
    }
    reg_update_size = (0 as u32);
    {
        hw_mgr_res = { {
}
((((((((*(res_list_isp_src)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_hw_mgr_res) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_isp_hw_mgr_res = { {
}
(((((((((*(hw_mgr_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_hw_mgr_res) }; hw_mgr_res = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(hw_mgr_res)).list)) as *mut list_head)) as *const list_head), ((res_list_isp_src) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(hw_mgr_res)).res_type) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                    if (!(!((*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).is_null())) {
                        continue '__kf_loop_2;
                    }
                    res = (*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize));
                    if (((*((*(res)).hw_intf)).hw_idx) != (base_idx)) {
                        continue '__kf_loop_2;
                    }
                    if (((*(kmd_buf_info)).size) > ((((*(kmd_buf_info)).used_bytes).wrapping_add(reg_update_size)))) {
                        kmd_buf_remain_size = (((*(kmd_buf_info)).size).wrapping_sub((((*(kmd_buf_info)).used_bytes).wrapping_add(reg_update_size))));
                    } else {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_reg_update\0".as_ptr()) as *const u8), (1356 as i32), ((b"no free mem %d %d %d\0".as_ptr()) as *const u8), base_idx, (*(kmd_buf_info)).size, (((*(kmd_buf_info)).used_bytes).wrapping_add(reg_update_size)));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        return rc;
                    }
                    ((get_regup).cmd).cmd_buf_addr = (((*(kmd_buf_info)).cpu_addr).wrapping_offset(({ let __a: u32 = (*(kmd_buf_info)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)).wrapping_offset(({ let __a: u32 = reg_update_size; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
                    ((get_regup).cmd).size = kmd_buf_remain_size;
                    (get_regup).cmd_type = (((3 as i32)) as u32);
                    (get_regup).res = res;
                    rc = ((((*((*(res)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(res)).hw_intf)).hw_priv, (((3 as i32)) as u32), (((((&raw mut (get_regup))) as *mut cam_isp_hw_get_cmd_update)) as *mut core::ffi::c_void), (((56u64)) as u32));
                    if (rc) != 0 {
                        return rc;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_reg_update\0".as_ptr()) as *const u8), (1377 as i32), ((b"Reg update added for res %d hw_id %d cdm_idx %d\0".as_ptr()) as *const u8), (*(res)).res_id, (*((*(res)).hw_intf)).hw_idx, base_idx);
 };
}
 };
                    { let __old = reg_update_size; let __nv = __old.wrapping_add(((get_regup).cmd).used_bytes); reg_update_size = __nv; __nv };
                }
            }
        }
    }
    if (reg_update_size) != 0 {
        cam_isp_update_hw_entry((((1 as i32)) as u32), prepare, kmd_buf_info, reg_update_size, combine);
        rc = (0 as i32);
    }
    return rc;
}

// source line 1391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_add_go_cmd(mut prepare: *mut cam_hw_prepare_update_args, mut res: *mut cam_isp_resource_node, mut kmd_buf_info: *mut cam_kmd_buf_info, mut combine: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut get_regup: cam_isp_hw_get_cmd_update = core::mem::zeroed::<cam_isp_hw_get_cmd_update>();
    let mut kmd_buf_remain_size: u32 = 0 as u32;
    let mut reg_update_size: u32 = 0 as u32;
    if (((((*(prepare)).num_hw_update_entries).wrapping_add((((1 as i32)) as u32)))) >= ((*(prepare)).max_hw_update_entries)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_go_cmd\0".as_ptr()) as *const u8), (1406 as i32), ((b"Insufficient  HW entries :%d %d\0".as_ptr()) as *const u8), (*(prepare)).num_hw_update_entries, (*(prepare)).max_hw_update_entries);
 };
        return ((22 as i32)).wrapping_neg();
    }
    reg_update_size = (0 as u32);
    if (((*(kmd_buf_info)).size) > ((((*(kmd_buf_info)).used_bytes).wrapping_add(reg_update_size)))) {
        kmd_buf_remain_size = (((*(kmd_buf_info)).size).wrapping_sub((((*(kmd_buf_info)).used_bytes).wrapping_add(reg_update_size))));
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_go_cmd\0".as_ptr()) as *const u8), (1420 as i32), ((b"no free mem %d %d\0".as_ptr()) as *const u8), (*(kmd_buf_info)).size, (((*(kmd_buf_info)).used_bytes).wrapping_add(reg_update_size)));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ((get_regup).cmd).cmd_buf_addr = (((*(kmd_buf_info)).cpu_addr).wrapping_offset(({ let __a: u32 = (*(kmd_buf_info)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)).wrapping_offset(({ let __a: u32 = reg_update_size; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
    ((get_regup).cmd).size = kmd_buf_remain_size;
    (get_regup).cmd_type = (((34 as i32)) as u32);
    (get_regup).res = res;
    rc = (((*(res)).process_cmd).unwrap_unchecked())((((*(res)).res_priv) as *mut cam_isp_resource_node), (((34 as i32)) as u32), (((((&raw mut (get_regup))) as *mut cam_isp_hw_get_cmd_update)) as *mut core::ffi::c_void), (((56u64)) as u32));
    if (rc) != 0 {
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_go_cmd\0".as_ptr()) as *const u8), (1438 as i32), ((b"GO_CMD added for RD res %d hw_id %d\0".as_ptr()) as *const u8), (*(res)).res_type, (*((*(res)).hw_intf)).hw_idx);
 };
}
 };
    { let __old = reg_update_size; let __nv = __old.wrapping_add(((get_regup).cmd).used_bytes); reg_update_size = __nv; __nv };
    if (reg_update_size) != 0 {
        cam_isp_update_hw_entry((((1 as i32)) as u32), prepare, kmd_buf_info, reg_update_size, combine);
    }
    return (0 as i32);
}

// source line 1449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_add_comp_wait(mut prepare: *mut cam_hw_prepare_update_args, mut res_list_isp_src: *mut list_head, mut base_idx: u32, mut kmd_buf_info: *mut cam_kmd_buf_info) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw_mgr_res: *mut cam_isp_hw_mgr_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_mgr_res);
    let mut add_wait: cam_isp_hw_get_cmd_update = core::mem::zeroed::<cam_isp_hw_get_cmd_update>();
    let mut hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut hw_res_valid: bool = ((0 as i32)) != 0;
    let mut kmd_buf_remain_size: u32 = 0 as u32;
    let mut num_ent: u32 = 0 as u32;
    let mut add_wait_size: u32 = 0 as u32;
    if (((*(prepare)).num_hw_update_entries) >= ((*(prepare)).max_hw_update_entries)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_comp_wait\0".as_ptr()) as *const u8), (1464 as i32), ((b"Insufficient  HW entries\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    add_wait_size = (0 as u32);
    {
        hw_mgr_res = { {
}
((((((((*(res_list_isp_src)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_hw_mgr_res) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_isp_hw_mgr_res = { {
}
(((((((((*(hw_mgr_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_hw_mgr_res) }; hw_mgr_res = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(hw_mgr_res)).list)) as *mut list_head)) as *const list_head), ((res_list_isp_src) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(hw_mgr_res)).res_type) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            if ((!((*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((0 as i32)) as isize))).is_null()) && (!((*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
                hw_res_valid = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (((!(!(hw_mgr_res).is_null()))) || ((!(hw_res_valid)))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_comp_wait\0".as_ptr()) as *const u8), (1480 as i32), ((b"No src with multi_vfe config\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_intf = (*((*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((0 as i32)) as isize)))).hw_intf;
    if (((*(kmd_buf_info)).size) > ((((*(kmd_buf_info)).used_bytes).wrapping_add(add_wait_size)))) {
        kmd_buf_remain_size = (((*(kmd_buf_info)).size).wrapping_sub((((*(kmd_buf_info)).used_bytes).wrapping_add(add_wait_size))));
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_comp_wait\0".as_ptr()) as *const u8), (1494 as i32), ((b"no free mem %d %d %d\0".as_ptr()) as *const u8), base_idx, (*(kmd_buf_info)).size, (((*(kmd_buf_info)).used_bytes).wrapping_add(add_wait_size)));
 };
        rc = ((22 as i32)).wrapping_neg();
        return rc;
    }
    ((add_wait).cmd).cmd_buf_addr = (((*(kmd_buf_info)).cpu_addr).wrapping_offset(({ let __a: u32 = (*(kmd_buf_info)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)).wrapping_offset(({ let __a: u32 = add_wait_size; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
    ((add_wait).cmd).size = kmd_buf_remain_size;
    (add_wait).cmd_type = (((28 as i32)) as u32);
    (add_wait).res = (*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((0 as i32)) as isize));
    rc = ((((*(hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(hw_intf)).hw_priv, (((28 as i32)) as u32), (((((&raw mut (add_wait))) as *mut cam_isp_hw_get_cmd_update)) as *mut core::ffi::c_void), (((56u64)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_comp_wait\0".as_ptr()) as *const u8), (1514 as i32), ((b"wait_comp_event addition failed for dual vfe\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    { let __old = add_wait_size; let __nv = __old.wrapping_add(((add_wait).cmd).used_bytes); add_wait_size = __nv; __nv };
    if (add_wait_size) != 0 {
        num_ent = (*(prepare)).num_hw_update_entries;
        ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).handle = (*(kmd_buf_info)).handle;
        ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).len = add_wait_size;
        ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).offset = (*(kmd_buf_info)).offset;
        ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).flags = (((3 as i32)) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_comp_wait\0".as_ptr()) as *const u8), (1533 as i32), ((b"num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), num_ent, ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).handle, ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).len, ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).offset);
 };
}
 };
        { let __old = num_ent; let __nv = (__old).wrapping_add(1); num_ent = __nv; __old };
        { let __lp = ((&raw mut (*(kmd_buf_info)).used_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(add_wait_size); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(kmd_buf_info)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(add_wait_size); *__lp = __nv; __nv };
        (*(prepare)).num_hw_update_entries = num_ent;
        rc = (0 as i32);
    }
    return rc;
}

// source line 1546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_add_wait_trigger(mut prepare: *mut cam_hw_prepare_update_args, mut res_list_isp_src: *mut list_head, mut base_idx: u32, mut kmd_buf_info: *mut cam_kmd_buf_info, mut trigger_cdm_en: bool) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw_mgr_res: *mut cam_isp_hw_mgr_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_mgr_res);
    let mut add_trigger: cam_isp_hw_get_cmd_update = core::mem::zeroed::<cam_isp_hw_get_cmd_update>();
    let mut hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut hw_res_valid: bool = ((0 as i32)) != 0;
    let mut kmd_buf_remain_size: u32 = 0 as u32;
    let mut num_ent: u32 = 0 as u32;
    let mut add_trigger_size: u32 = 0 as u32;
    if (((((*(prepare)).num_hw_update_entries).wrapping_add((((1 as i32)) as u32)))) >= ((*(prepare)).max_hw_update_entries)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_wait_trigger\0".as_ptr()) as *const u8), (1563 as i32), ((b"Insufficient  HW entries\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    add_trigger_size = (0 as u32);
    {
        hw_mgr_res = { {
}
((((((((*(res_list_isp_src)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_hw_mgr_res) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_isp_hw_mgr_res = { {
}
(((((((((*(hw_mgr_res)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_hw_mgr_res) }; hw_mgr_res = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(hw_mgr_res)).list)) as *mut list_head)) as *const list_head), ((res_list_isp_src) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(hw_mgr_res)).res_type) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            if ((!((*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((0 as i32)) as isize))).is_null()) && (!((*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
                hw_res_valid = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (((!(!(hw_mgr_res).is_null()))) || ((!(hw_res_valid)))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_wait_trigger\0".as_ptr()) as *const u8), (1580 as i32), ((b"No src with multi_vfe config\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_intf = (*((*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((1 as i32)) as isize)))).hw_intf;
    if (((*(kmd_buf_info)).size) > ((((*(kmd_buf_info)).used_bytes).wrapping_add(add_trigger_size)))) {
        kmd_buf_remain_size = (((*(kmd_buf_info)).size).wrapping_sub((((*(kmd_buf_info)).used_bytes).wrapping_add(add_trigger_size))));
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_wait_trigger\0".as_ptr()) as *const u8), (1594 as i32), ((b"no free mem %d %d %d\0".as_ptr()) as *const u8), base_idx, (*(kmd_buf_info)).size, (((*(kmd_buf_info)).used_bytes).wrapping_add(add_trigger_size)));
 };
        rc = ((22 as i32)).wrapping_neg();
        return rc;
    }
    ((add_trigger).cmd).cmd_buf_addr = (((*(kmd_buf_info)).cpu_addr).wrapping_offset(({ let __a: u32 = (*(kmd_buf_info)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)).wrapping_offset(({ let __a: u32 = add_trigger_size; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
    ((add_trigger).cmd).size = kmd_buf_remain_size;
    (add_trigger).cmd_type = (((29 as i32)) as u32);
    (add_trigger).res = (*((((&raw mut (*(hw_mgr_res)).hw_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((1 as i32)) as isize));
    rc = ((((*(hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(hw_intf)).hw_priv, (((29 as i32)) as u32), (((((&raw mut (add_trigger))) as *mut cam_isp_hw_get_cmd_update)) as *mut core::ffi::c_void), (((56u64)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_wait_trigger\0".as_ptr()) as *const u8), (1614 as i32), ((b"wait_trigger_event addition failed for dual vfe\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    { let __old = add_trigger_size; let __nv = __old.wrapping_add(((add_trigger).cmd).used_bytes); add_trigger_size = __nv; __nv };
    if (add_trigger_size) != 0 {
        num_ent = (*(prepare)).num_hw_update_entries;
        ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).handle = (*(kmd_buf_info)).handle;
        ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).len = add_trigger_size;
        ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).offset = (*(kmd_buf_info)).offset;
        ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).flags = (((3 as i32)) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_wait_trigger\0".as_ptr()) as *const u8), (1634 as i32), ((b"num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), num_ent, ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).handle, ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).len, ((*((*(prepare)).hw_update_entries).wrapping_offset((num_ent) as isize))).offset);
 };
}
 };
        { let __old = num_ent; let __nv = (__old).wrapping_add(1); num_ent = __nv; __old };
        { let __lp = ((&raw mut (*(kmd_buf_info)).used_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(add_trigger_size); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(kmd_buf_info)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(add_trigger_size); *__lp = __nv; __nv };
        (*(prepare)).num_hw_update_entries = num_ent;
        rc = (0 as i32);
    }
    return rc;
}

// source line 1647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_add_csid_command_buffers(mut prepare: *mut cam_hw_prepare_update_args, mut kmd_buf_info: *mut cam_kmd_buf_info, mut blob_handler_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, *mut u8) -> i32>, mut base_info: *mut cam_isp_ctx_base_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cmd_meta_data: u32 = 0 as u32;
    let mut num_ent: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut split_id: u32 = 0 as u32;
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut hw_entry: *mut cam_hw_update_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_update_entry);
    split_id = (*(base_info)).split_id;
    hw_entry = (*(prepare)).hw_update_entries;
    cmd_desc = (((((((cam_packet::__fld_ptr_payload_flex((((*(prepare)).packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*((*(prepare)).packet)).cmd_buf_offset) as isize)) as *mut cam_cmd_buf_desc);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_csid_command_buffers\0".as_ptr()) as *const u8), (1671 as i32), ((b"split id = %d, number of command buffers:%d\0".as_ptr()) as *const u8), split_id, (*((*(prepare)).packet)).num_cmd_buf);
 };
}
 };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(prepare)).packet)).num_cmd_buf))) { break '__kf_loop_1; }
            rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
            if (rc) != 0 {
                return rc;
            }
            num_ent = (*(prepare)).num_hw_update_entries;
            if (!((((*(cmd_desc).wrapping_offset((i) as isize))).length) != 0)) {
                continue '__kf_loop_1;
            }
            if ((((num_ent).wrapping_add((((1 as i32)) as u32)))) >= ((*(prepare)).max_hw_update_entries)) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_csid_command_buffers\0".as_ptr()) as *const u8), (1685 as i32), ((b"Insufficient  HW entries :%d %d\0".as_ptr()) as *const u8), num_ent, (*(prepare)).max_hw_update_entries);
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
            if (rc) != 0 {
                return rc;
            }
            cmd_meta_data = ((*(cmd_desc).wrapping_offset((i) as isize))).meta_data;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_csid_command_buffers\0".as_ptr()) as *const u8), (1696 as i32), ((b"meta type: %d, split_id: %d\0".as_ptr()) as *const u8), cmd_meta_data, split_id);
 };
}
 };
            match ((cmd_meta_data) as i128) {
                0 | 1 | 4 | 2 | 5 | 3 | 6 | 9 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                10 => '__kf_sw_2: {
                    if ((split_id) == ((0 as u32))) {
                        let mut blob_info: cam_isp_generic_blob_info = core::mem::zeroed::<cam_isp_generic_blob_info>();
                        (*(prepare)).num_hw_update_entries = num_ent;
                        (blob_info).prepare = prepare;
                        (blob_info).base_info = base_info;
                        (blob_info).kmd_buf_info = kmd_buf_info;
                        rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), blob_handler_cb, (((((&raw mut (blob_info))) as *mut cam_isp_generic_blob_info)) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_csid_command_buffers\0".as_ptr()) as *const u8), (1724 as i32), ((b"Failed in processing blobs %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).flags = (((2 as i32)) as u32);
                        num_ent = (*(prepare)).num_hw_update_entries;
                    }
                    break '__kf_sw_2;
                },
                11 => '__kf_sw_2: {
                    if ((split_id) == ((((1 as i32)) as u32))) {
                        let mut blob_info: cam_isp_generic_blob_info = core::mem::zeroed::<cam_isp_generic_blob_info>();
                        (*(prepare)).num_hw_update_entries = num_ent;
                        (blob_info).prepare = prepare;
                        (blob_info).base_info = base_info;
                        (blob_info).kmd_buf_info = kmd_buf_info;
                        rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), blob_handler_cb, (((((&raw mut (blob_info))) as *mut cam_isp_generic_blob_info)) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_csid_command_buffers\0".as_ptr()) as *const u8), (1747 as i32), ((b"Failed in processing blobs %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).flags = (((2 as i32)) as u32);
                        num_ent = (*(prepare)).num_hw_update_entries;
                    }
                    break '__kf_sw_2;
                },
                12 => '__kf_sw_2: {
                    {
                        let mut blob_info: cam_isp_generic_blob_info = core::mem::zeroed::<cam_isp_generic_blob_info>();
                        (*(prepare)).num_hw_update_entries = num_ent;
                        (blob_info).prepare = prepare;
                        (blob_info).base_info = base_info;
                        (blob_info).kmd_buf_info = kmd_buf_info;
                        rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), blob_handler_cb, (((((&raw mut (blob_info))) as *mut cam_isp_generic_blob_info)) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_csid_command_buffers\0".as_ptr()) as *const u8), (1768 as i32), ((b"Failed in processing blobs %d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).flags = (((2 as i32)) as u32);
                        num_ent = (*(prepare)).num_hw_update_entries;
                    }
                    break '__kf_sw_2;
                },
                14 | 15 | 13 | 21 | 22 | 23 | 24 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                16 => '__kf_sw_2: {
                    if ((split_id) == ((0 as u32))) {
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).len = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle = ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle;
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset = ((*(cmd_desc).wrapping_offset((i) as isize))).offset;
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_csid_command_buffers\0".as_ptr()) as *const u8), (1793 as i32), ((b"Meta_Left num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), num_ent, ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle, ((*(hw_entry).wrapping_offset((num_ent) as isize))).len, ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset);
 };
}
 };
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).flags = (((2 as i32)) as u32);
                        { let __old = num_ent; let __nv = (__old).wrapping_add(1); num_ent = __nv; __old };
                    }
                    break '__kf_sw_2;
                },
                17 => '__kf_sw_2: {
                    if ((split_id) == ((((1 as i32)) as u32))) {
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).len = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle = ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle;
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset = ((*(cmd_desc).wrapping_offset((i) as isize))).offset;
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_csid_command_buffers\0".as_ptr()) as *const u8), (1808 as i32), ((b"Meta_Right num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), num_ent, ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle, ((*(hw_entry).wrapping_offset((num_ent) as isize))).len, ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset);
 };
}
 };
                        ((*(hw_entry).wrapping_offset((num_ent) as isize))).flags = (((2 as i32)) as u32);
                        { let __old = num_ent; let __nv = (__old).wrapping_add(1); num_ent = __nv; __old };
                    }
                    break '__kf_sw_2;
                },
                18 => '__kf_sw_2: {
                    ((*(hw_entry).wrapping_offset((num_ent) as isize))).len = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                    ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle = ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle;
                    ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset = ((*(cmd_desc).wrapping_offset((i) as isize))).offset;
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_csid_command_buffers\0".as_ptr()) as *const u8), (1822 as i32), ((b"Meta_Common num_ent=%d handle=0x%x, len=%u, offset=%u\0".as_ptr()) as *const u8), num_ent, ((*(hw_entry).wrapping_offset((num_ent) as isize))).handle, ((*(hw_entry).wrapping_offset((num_ent) as isize))).len, ((*(hw_entry).wrapping_offset((num_ent) as isize))).offset);
 };
}
 };
                    ((*(hw_entry).wrapping_offset((num_ent) as isize))).flags = (((2 as i32)) as u32);
                    { let __old = num_ent; let __nv = (__old).wrapping_add(1); num_ent = __nv; __old };
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_csid_command_buffers\0".as_ptr()) as *const u8), (1828 as i32), ((b"invalid cdm command meta data %d\0".as_ptr()) as *const u8), cmd_meta_data);
 };
                    return ((22 as i32)).wrapping_neg();
                },
            }
            (*(prepare)).num_hw_update_entries = num_ent;
        }
    }
    return rc;
}

// source line 1837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_add_csid_reg_update(mut prepare: *mut cam_hw_prepare_update_args, mut kmd_buf_info: *mut cam_kmd_buf_info, mut args: *mut core::ffi::c_void, mut combine: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut add_toggled_entry: bool = false;
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut kmd_buf_remain_size: u32 = 0 as u32;
    let mut reg_update_size: u32 = (0 as u32);
    let mut rup_args: *mut cam_isp_csid_reg_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_csid_reg_update_args);
    if (((((*(prepare)).num_hw_update_entries).wrapping_add((((1 as i32)) as u32)))) >= ((*(prepare)).max_hw_update_entries)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_csid_reg_update\0".as_ptr()) as *const u8), (1853 as i32), ((b"Insufficient  HW entries :%d %d\0".as_ptr()) as *const u8), (*(prepare)).num_hw_update_entries, (*(prepare)).max_hw_update_entries);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rup_args = ((args) as *mut cam_isp_csid_reg_update_args);
    add_toggled_entry = (*(rup_args)).add_toggled_mup_entry;
    if (!(((*(rup_args)).num_res) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_csid_reg_update\0".as_ptr()) as *const u8), (1860 as i32), ((b"No Res for Reg Update\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(kmd_buf_info)).size) <= ((((*(kmd_buf_info)).used_bytes).wrapping_add(reg_update_size)))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_csid_reg_update\0".as_ptr()) as *const u8), (1869 as i32), ((b"no free mem %u %u %u\0".as_ptr()) as *const u8), (*(kmd_buf_info)).size, (((*(kmd_buf_info)).used_bytes).wrapping_add(reg_update_size)));
 };
        return ((22 as i32)).wrapping_neg();
    }
    kmd_buf_remain_size = (((*(kmd_buf_info)).size).wrapping_sub((((*(kmd_buf_info)).used_bytes).wrapping_add(reg_update_size))));
    ((*(rup_args)).cmd).used_bytes = (0 as u32);
    ((*(rup_args)).cmd).cmd_buf_addr = (((*(kmd_buf_info)).cpu_addr).wrapping_offset(({ let __a: u32 = (*(kmd_buf_info)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)).wrapping_offset(({ let __a: u32 = reg_update_size; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
    ((*(rup_args)).cmd).size = kmd_buf_remain_size;
    (*(rup_args)).reg_write = ((0 as i32)) != 0;
    (*(rup_args)).add_toggled_mup_entry = ((0 as i32)) != 0;
    res = (*((((&raw mut (*(rup_args)).res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((0 as i32)) as isize));
    rc = ((((*((*(res)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(res)).hw_intf)).hw_priv, (((3 as i32)) as u32), ((rup_args) as *mut core::ffi::c_void), (((136u64)) as u32));
    if (rc) != 0 {
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_csid_reg_update\0".as_ptr()) as *const u8), (1894 as i32), ((b"Reg update added for res %d hw_id %d\0".as_ptr()) as *const u8), (*(res)).res_id, (*((*(res)).hw_intf)).hw_idx);
 };
}
 };
    { let __old = reg_update_size; let __nv = __old.wrapping_add(((*(rup_args)).cmd).used_bytes); reg_update_size = __nv; __nv };
    if (reg_update_size) != 0 {
        cam_isp_update_hw_entry((((1 as i32)) as u32), prepare, kmd_buf_info, reg_update_size, combine);
    }
    if add_toggled_entry {
        kmd_buf_remain_size = (((*(kmd_buf_info)).size).wrapping_sub((((*(kmd_buf_info)).used_bytes).wrapping_add(reg_update_size))));
        if (((*(kmd_buf_info)).size) <= ((((*(kmd_buf_info)).used_bytes).wrapping_add(reg_update_size)))) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_isp_add_csid_reg_update\0".as_ptr()) as *const u8), (1910 as i32), ((b"no free mem %u %u %u\0".as_ptr()) as *const u8), (*(kmd_buf_info)).size, (((*(kmd_buf_info)).used_bytes).wrapping_add(reg_update_size)));
 };
            return (0 as i32);
        }
        ((*(rup_args)).cmd).used_bytes = (0 as u32);
        ((*(rup_args)).cmd).cmd_buf_addr = (((*(kmd_buf_info)).cpu_addr).wrapping_offset(({ let __a: u32 = (*(kmd_buf_info)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)).wrapping_offset(({ let __a: u32 = reg_update_size; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
        ((*(rup_args)).cmd).size = kmd_buf_remain_size;
        (*(rup_args)).reg_write = ((0 as i32)) != 0;
        (*(rup_args)).add_toggled_mup_entry = ((1 as i32)) != 0;
        res = (*((((&raw mut (*(rup_args)).res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((0 as i32)) as isize));
        reg_update_size = (0 as u32);
        rc = ((((*((*(res)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(res)).hw_intf)).hw_priv, (((3 as i32)) as u32), ((rup_args) as *mut core::ffi::c_void), (((136u64)) as u32));
        if (!((rc) != 0)) {
            { let __old = reg_update_size; let __nv = __old.wrapping_add(((*(rup_args)).cmd).used_bytes); reg_update_size = __nv; __nv };
            if (reg_update_size) != 0 {
                cam_isp_update_hw_entry((((4 as i32)) as u32), prepare, kmd_buf_info, reg_update_size, ((0 as i32)) != 0);
            }
        }
    }
    return (0 as i32);
}

// source line 1937
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_add_csid_offline_cmd(mut prepare: *mut cam_hw_prepare_update_args, mut res: *mut cam_isp_resource_node, mut kmd_buf_info: *mut cam_kmd_buf_info, mut combine: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut kmd_buf_remain_size: u32 = 0 as u32;
    let mut go_cmd_size: u32 = 0 as u32;
    let mut go_args: cam_ife_csid_offline_cmd_update_args = core::mem::zeroed::<cam_ife_csid_offline_cmd_update_args>();
    if (((((*(prepare)).num_hw_update_entries).wrapping_add((((1 as i32)) as u32)))) >= ((*(prepare)).max_hw_update_entries)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_csid_offline_cmd\0".as_ptr()) as *const u8), (1951 as i32), ((b"Insufficient  HW entries :%d %d\0".as_ptr()) as *const u8), (*(prepare)).num_hw_update_entries, (*(prepare)).max_hw_update_entries);
 };
        return ((22 as i32)).wrapping_neg();
    }
    go_cmd_size = (0 as u32);
    if (((*(kmd_buf_info)).size) > ((((*(kmd_buf_info)).used_bytes).wrapping_add(go_cmd_size)))) {
        kmd_buf_remain_size = (((*(kmd_buf_info)).size).wrapping_sub((((*(kmd_buf_info)).used_bytes).wrapping_add(go_cmd_size))));
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_isp_add_csid_offline_cmd\0".as_ptr()) as *const u8), (1965 as i32), ((b"no free mem %d %d\0".as_ptr()) as *const u8), (*(kmd_buf_info)).size, (((*(kmd_buf_info)).used_bytes).wrapping_add(go_cmd_size)));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ((go_args).cmd).cmd_buf_addr = (((*(kmd_buf_info)).cpu_addr).wrapping_offset(({ let __a: u32 = (*(kmd_buf_info)).used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)).wrapping_offset(({ let __a: u32 = go_cmd_size; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
    ((go_args).cmd).size = kmd_buf_remain_size;
    (go_args).res = res;
    rc = ((((*((*(res)).hw_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(res)).hw_intf)).hw_priv, (((50 as i32)) as u32), (((((&raw mut (go_args))) as *mut cam_ife_csid_offline_cmd_update_args)) as *mut core::ffi::c_void), (((24u64)) as u32));
    if (rc) != 0 {
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_add_csid_offline_cmd\0".as_ptr()) as *const u8), (1984 as i32), ((b"offline cmd update added for CSID: %u res: %d\0".as_ptr()) as *const u8), (*((*(res)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
    { let __old = go_cmd_size; let __nv = __old.wrapping_add(((go_args).cmd).used_bytes); go_cmd_size = __nv; __nv };
    if (go_cmd_size) != 0 {
        cam_isp_update_hw_entry((((1 as i32)) as u32), prepare, kmd_buf_info, go_cmd_size, combine);
    }
    return (0 as i32);
}

// source line 1995
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_isp_get_cmd_buf_count(mut prepare: *mut cam_hw_prepare_update_args, mut cmd_buf_count: *mut cam_isp_cmd_buf_count) -> i32 {
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut cmd_meta_data: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    cmd_desc = (((((((cam_packet::__fld_ptr_payload_flex((((*(prepare)).packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*((*(prepare)).packet)).cmd_buf_offset) as isize)) as *mut cam_cmd_buf_desc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(prepare)).packet)).num_cmd_buf))) { break '__kf_loop_1; }
            rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
            if (rc) != 0 {
                return rc;
            }
            if (!((((*(cmd_desc).wrapping_offset((i) as isize))).length) != 0)) {
                continue '__kf_loop_1;
            }
            rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
            if (rc) != 0 {
                return rc;
            }
            cmd_meta_data = ((*(cmd_desc).wrapping_offset((i) as isize))).meta_data;
            match ((cmd_meta_data) as i128) {
                0 | 1 | 4 | 2 | 5 | 3 | 6 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(cmd_buf_count)).isp_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_sw_2;
                },
                16 | 17 | 18 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(cmd_buf_count)).csid_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_sw_2;
                },
                21 | 22 | 23 => '__kf_sw_2: {
                    { let __lp = ((&raw mut (*(cmd_buf_count)).sfe_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_isp_get_cmd_buf_count\0".as_ptr()) as *const u8), (2051 as i32), ((b"Number of cmd buffers: isp:%u csid:%u sfe:%u\0".as_ptr()) as *const u8), (*(cmd_buf_count)).isp_cnt, (*(cmd_buf_count)).csid_cnt, (*(cmd_buf_count)).sfe_cnt);
 };
}
 };
    return rc;
}

