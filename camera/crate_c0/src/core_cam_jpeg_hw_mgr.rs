// ===========================================================================
// LAYER 1: Module Core Logic — cam_jpeg_hw_mgr
// Source: qcom/opensource/camera-kernel/drivers/cam_jpeg/jpeg_hw/cam_jpeg_hw_mgr.c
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
    pub static mut g_jpeg_hw_mgr: cam_jpeg_hw_mgr = unsafe { core::mem::zeroed() };
    pub static camnoc_misr_test: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(camnoc_misr_test_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static bug_on_misr_mismatch: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(bug_on_misr_mismatch_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static cam_jpeg_irq_line_test: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_jpeg_irq_line_test_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
}
use __globals::g_jpeg_hw_mgr;
use __globals::camnoc_misr_test;
use __globals::bug_on_misr_mismatch;
use __globals::cam_jpeg_irq_line_test;

// source line 58
#[inline(always)]
unsafe extern "C" fn cam_jpeg_mgr_move_req_to_free_list(mut p_cfg_req: *mut cam_jpeg_hw_cfg_req) {
    if (!(!(p_cfg_req).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_move_req_to_free_list\0".as_ptr()) as *const u8), (61 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return;
    }
    cam_mem_put_cpu_buf(((*(((*(p_cfg_req)).hw_cfg_args).hw_update_entries).wrapping_offset(((0 as i32)) as isize))).handle);
    list_add_tail((((&raw mut (*(p_cfg_req)).list)) as *mut list_head), (((&raw mut (g_jpeg_hw_mgr).free_req_list)) as *mut list_head));
}

// source line 69
unsafe extern "C" fn cam_jpeg_mgr_apply_evt_injection(mut buf_done_data: *mut cam_hw_done_event_data, mut ctx_data: *mut cam_jpeg_hw_ctx_data, mut signal_fence_buffer: *mut bool) {
    let mut evt_inject_params: *mut cam_hw_inject_evt_param = (((&raw mut (*(ctx_data)).evt_inject_params)) as *mut cam_hw_inject_evt_param);
    let mut inject_evt: cam_common_evt_inject_data = core::mem::zeroed::<cam_common_evt_inject_data>();
    (inject_evt).buf_done_data = ((buf_done_data) as *mut core::ffi::c_void);
    (inject_evt).evt_params = evt_inject_params;
    if ((*(ctx_data)).ctxt_event_cb).is_some() {
        (((*(ctx_data)).ctxt_event_cb).unwrap_unchecked())((*(ctx_data)).context_priv, (((1 as i32)) as u32), (((((&raw mut (inject_evt))) as *mut cam_common_evt_inject_data)) as *mut core::ffi::c_void));
    }
    if (((((*(evt_inject_params)).inject_id) as i32)) == ((0 as i32))) {
        (*(signal_fence_buffer)) = ((0 as i32)) != 0;
    }
    (*(evt_inject_params)).is_valid = ((0 as i32)) != 0;
}

// source line 88
unsafe extern "C" fn cam_jpeg_generic_blob_handler(mut user_data: *mut core::ffi::c_void, mut blob_type: u32, mut blob_size: u32, mut blob_data: *mut u8) -> i32 {
    if (((((!(!(blob_data).is_null()))) || ((!(!(user_data).is_null()))))) || ((!((blob_size) != 0)))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_generic_blob_handler\0".as_ptr()) as *const u8), (93 as i32), ((b"Invalid arguments. blob_data: %p user_data: %p blob_size: %u\0".as_ptr()) as *const u8), blob_data, user_data, blob_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_generic_blob_handler\0".as_ptr()) as *const u8), (97 as i32), ((b"blob_type: %u, blob_size: %u\0".as_ptr()) as *const u8), blob_type, blob_size);
 };
}
 };
    match ((blob_type) as i128) {
        1 => '__kf_sw_1: {
            (*(((user_data) as *mut u32))) = (*(((blob_data) as *mut u32)));
            { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_generic_blob_handler\0".as_ptr()) as *const u8), (102 as i32), ((b"Thumbnail max size: %u bytes\0".as_ptr()) as *const u8), (*(((user_data) as *mut u32))));
 };
}
 };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_generic_blob_handler\0".as_ptr()) as *const u8), (105 as i32), ((b"Invalid blob_tye: %u\0".as_ptr()) as *const u8), blob_type);
 };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 112
unsafe extern "C" fn cam_jpeg_add_command_buffers(mut packet: *mut cam_packet, mut prepare_args: *mut cam_hw_prepare_update_args, mut ctx_data: *mut cam_jpeg_hw_ctx_data) -> i32 {
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut jpeg_request_data: *mut cam_jpeg_request_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_request_data);
    let mut kmd_buf: cam_kmd_buf_info = core::mem::zeroed::<cam_kmd_buf_info>();
    let mut num_entry: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if (((((!(!(packet).is_null()))) || ((!(!(prepare_args).is_null()))))) || ((!(!(ctx_data).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_add_command_buffers\0".as_ptr()) as *const u8), (125 as i32), ((b"Invalid args: packet: 0x%p, prepare_args: 0x%p, ctx_data: 0x%p\0".as_ptr()) as *const u8), packet, prepare_args, ctx_data);
 };
        return ((22 as i32)).wrapping_neg();
    }
    jpeg_request_data = (((*(prepare_args)).r#priv) as *mut cam_jpeg_request_data);
    if (!(!(jpeg_request_data).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_add_command_buffers\0".as_ptr()) as *const u8), (132 as i32), ((b"prepare_args private is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cmd_desc = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).cmd_buf_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_cmd_buf_desc);
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_add_command_buffers\0".as_ptr()) as *const u8), (146 as i32), ((b"Pkt: %pK req_id: %u cmd_desc: %pK Size: %lu, num_cmd_buffs: %d dev_type: %u\0".as_ptr()) as *const u8), ((packet) as *mut core::ffi::c_void), ((*(packet)).header).request_id, ((cmd_desc) as *mut core::ffi::c_void), (24u64), (*(packet)).num_cmd_buf, ((*(ctx_data)).jpeg_dev_acquire_info).dev_type);
 };
}
 };
    num_entry = (*(prepare_args)).num_hw_update_entries;
    rc = cam_packet_util_get_kmd_buffer(packet, (((&raw mut (kmd_buf))) as *mut cam_kmd_buf_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_add_command_buffers\0".as_ptr()) as *const u8), (152 as i32), ((b"get kmd buf failed %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_add_command_buffers\0".as_ptr()) as *const u8), (157 as i32), ((b"KMD Buffer: used_bytes: %u handle: 0x%x offset: 0x%x\0".as_ptr()) as *const u8), (kmd_buf).used_bytes, (kmd_buf).handle, (kmd_buf).offset);
 };
}
 };
    ((*((*(prepare_args)).hw_update_entries).wrapping_offset((num_entry) as isize))).len = (kmd_buf).used_bytes;
    ((*((*(prepare_args)).hw_update_entries).wrapping_offset((num_entry) as isize))).handle = (((((kmd_buf).handle) as u32)) as i32);
    ((*((*(prepare_args)).hw_update_entries).wrapping_offset((num_entry) as isize))).offset = (kmd_buf).offset;
    { let __old = num_entry; let __nv = (__old).wrapping_add(1); num_entry = __nv; __old };
    (*(jpeg_request_data)).dev_type = ((*(ctx_data)).jpeg_dev_acquire_info).dev_type;
    (*(jpeg_request_data)).request_id = ((*(packet)).header).request_id;
    (*(jpeg_request_data)).thumbnail_threshold_size = (0 as u32);
    (*(jpeg_request_data)).out_size_mem_handle = (0 as i32);
    (*(jpeg_request_data)).out_size_offset = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_add_command_buffers\0".as_ptr()) as *const u8), (176 as i32), ((b"Change_Base HW_Entry. Offset: 0x%x Length: %u mem_handle: 0x%x num_entry: %d\0".as_ptr()) as *const u8), ((*((*(prepare_args)).hw_update_entries).wrapping_offset((num_entry) as isize))).offset, ((*((*(prepare_args)).hw_update_entries).wrapping_offset((num_entry) as isize))).len, ((*((*(prepare_args)).hw_update_entries).wrapping_offset((num_entry) as isize))).handle, num_entry);
 };
}
 };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(packet)).num_cmd_buf))) { break '__kf_loop_1; }
            rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
            if (rc) != 0 {
                return rc;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_add_command_buffers\0".as_ptr()) as *const u8), (187 as i32), ((b"Metadata: %u Offset: 0x%x Length: %u mem_handle: 0x%x num_entry: %d\0".as_ptr()) as *const u8), ((*(cmd_desc).wrapping_offset((i) as isize))).meta_data, ((*(cmd_desc).wrapping_offset((i) as isize))).offset, ((*(cmd_desc).wrapping_offset((i) as isize))).length, ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, num_entry);
 };
}
 };
            match ((((*(cmd_desc).wrapping_offset((i) as isize))).meta_data) as i128) {
                0 | 1 | 2 => '__kf_sw_2: {
                    ((*((*(prepare_args)).hw_update_entries).wrapping_offset((num_entry) as isize))).len = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                    ((*((*(prepare_args)).hw_update_entries).wrapping_offset((num_entry) as isize))).handle = ((((((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle) as u32)) as i32);
                    ((*((*(prepare_args)).hw_update_entries).wrapping_offset((num_entry) as isize))).offset = ((*(cmd_desc).wrapping_offset((i) as isize))).offset;
                    { let __old = num_entry; let __nv = (__old).wrapping_add(1); num_entry = __nv; __old };
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    (*(jpeg_request_data)).out_size_mem_handle = ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle;
                    (*(jpeg_request_data)).out_size_offset = ((*(cmd_desc).wrapping_offset((i) as isize))).offset;
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), Some(cam_jpeg_generic_blob_handler), (((((&raw mut (*(jpeg_request_data)).thumbnail_threshold_size)) as *mut u32)) as *mut core::ffi::c_void));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_add_command_buffers\0".as_ptr()) as *const u8), (212 as i32), ((b"Invalid metadata\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                },
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_add_command_buffers\0".as_ptr()) as *const u8), (217 as i32), ((b"num_entry: %u\0".as_ptr()) as *const u8), num_entry);
 };
}
 };
    (*(prepare_args)).num_hw_update_entries = num_entry;
    return rc;
}

// source line 223
unsafe extern "C" fn cam_jpeg_process_next_hw_update(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void, mut buf_data: *mut cam_hw_done_event_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_mgr);
    let mut cmd: *mut cam_hw_update_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_update_entry);
    let mut cdm_cmd: *mut cam_cdm_bl_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_request);
    let mut config_args: *mut cam_hw_config_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_config_args);
    let mut ctx_data: *mut cam_jpeg_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
    let mut dev_type: u32 = 0 as u32;
    let mut p_cfg_req: *mut cam_jpeg_hw_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    let mut cdm_cfg_to_insert: u32 = 0 as u32;
    let mut pass_num: u32 = 0 as u32;
    '__lbl_end_error: {
        hw_mgr = ((r#priv) as *mut cam_jpeg_hw_mgr);
        config_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_config_args);
        ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
        p_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
        cdm_cfg_to_insert = (0 as u32);
        if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_process_next_hw_update\0".as_ptr()) as *const u8), (238 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ctx_data = ((data) as *mut cam_jpeg_hw_ctx_data);
        dev_type = ((*(ctx_data)).jpeg_dev_acquire_info).dev_type;
        p_cfg_req = (*((((((((&raw mut (*(hw_mgr)).dev_hw_cfg_args)) as *mut [*mut cam_jpeg_hw_cfg_req; 1])).wrapping_offset((dev_type) as isize))) as *mut *mut cam_jpeg_hw_cfg_req)).wrapping_offset(((0 as i32)) as isize));
        if (!(!(p_cfg_req).is_null())) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_process_next_hw_update\0".as_ptr()) as *const u8), (247 as i32), ((b"cfg req is NULL for dev_type %u, device may have been flushed\0".as_ptr()) as *const u8), dev_type);
 };
            (*(buf_data)).evt_param = (((154 as i32)) as u32);
            return ((22 as i32)).wrapping_neg();
        }
        config_args = (((&raw mut (*(p_cfg_req)).hw_cfg_args)) as *mut cam_hw_config_args);
        if (!((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).reset).is_some())) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_process_next_hw_update\0".as_ptr()) as *const u8), (255 as i32), ((b"op reset null \0".as_ptr()) as *const u8));
 };
            (*(buf_data)).evt_param = (((154 as i32)) as u32);
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end_error;
        }
        rc = ((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).reset).unwrap_unchecked())((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_process_next_hw_update\0".as_ptr()) as *const u8), (264 as i32), ((b"jpeg hw reset failed %d\0".as_ptr()) as *const u8), rc);
 };
            (*(buf_data)).evt_param = (((156 as i32)) as u32);
            break '__lbl_end_error;
        }
        cdm_cmd = (*(ctx_data)).cdm_cmd;
        (*(cdm_cmd)).r#type = (0 as u32);
        (*(cdm_cmd)).flag = ((0 as i32)) != 0;
        (*(cdm_cmd)).userdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(cdm_cmd)).cookie = (0 as u64);
        (*(cdm_cmd)).cmd_arrary_count = (0 as u32);
        (*(cdm_cmd)).fast_complete = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
        rc = cam_jpeg_insert_cdm_change_base(config_args, ctx_data, hw_mgr);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_process_next_hw_update\0".as_ptr()) as *const u8), (281 as i32), ((b"insert change base failed %d\0".as_ptr()) as *const u8), rc);
 };
            (*(buf_data)).evt_param = (((157 as i32)) as u32);
            break '__lbl_end_error;
        }
        if (((*(p_cfg_req)).num_hw_entry_processed) == ((0 as u32))) {
            cdm_cfg_to_insert = (((1 as i32)) as u32);
            pass_num = (((1 as i32)) as u32);
        } else {
            cdm_cfg_to_insert = (((*(p_cfg_req)).num_hw_entry_processed).wrapping_add((((1 as i32)) as u32)));
            pass_num = (((2 as i32)) as u32);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_process_next_hw_update\0".as_ptr()) as *const u8), (301 as i32), ((b"processed %d total %d using cfg entry %d for %pK\0".as_ptr()) as *const u8), (*(p_cfg_req)).num_hw_entry_processed, (*(config_args)).num_hw_update_entries, cdm_cfg_to_insert, p_cfg_req);
 };
}
 };
        cmd = ((*(config_args)).hw_update_entries).wrapping_offset((cdm_cfg_to_insert) as isize);
        (((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset(((*(cdm_cmd)).cmd_arrary_count) as isize))).bl_addr).mem_handle = (*(cmd)).handle;
        ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset(((*(cdm_cmd)).cmd_arrary_count) as isize))).offset = (*(cmd)).offset;
        ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset(((*(cdm_cmd)).cmd_arrary_count) as isize))).len = (*(cmd)).len;
        { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_process_next_hw_update\0".as_ptr()) as *const u8), (314 as i32), ((b"Entry: %d, hdl: 0x%x, offset: 0x%x, len: %d\0".as_ptr()) as *const u8), (*(cdm_cmd)).cmd_arrary_count, (*(cmd)).handle, (*(cmd)).offset, (*(cmd)).len);
 };
}
 };
        { let __lp = ((&raw mut (*(cdm_cmd)).cmd_arrary_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        rc = cam_cdm_submit_bls(((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).cdm_handle, cdm_cmd);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_process_next_hw_update\0".as_ptr()) as *const u8), (321 as i32), ((b"Failed to apply the configs %d\0".as_ptr()) as *const u8), rc);
 };
            (*(buf_data)).evt_param = (((158 as i32)) as u32);
            break '__lbl_end_error;
        }
        if ((g_jpeg_hw_mgr).camnoc_misr_test) != 0 {
            rc = ((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).unwrap_unchecked())((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (((6 as i32)) as u32), (((((&raw mut (g_jpeg_hw_mgr).camnoc_misr_test)) as *mut u64)) as *mut core::ffi::c_void), (((8u64)) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_process_next_hw_update\0".as_ptr()) as *const u8), (335 as i32), ((b"Failed to apply the configs %d\0".as_ptr()) as *const u8), rc);
 };
                (*(buf_data)).evt_param = (((161 as i32)) as u32);
                break '__lbl_end_error;
            }
        }
        if (!((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).start).is_some())) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_process_next_hw_update\0".as_ptr()) as *const u8), (342 as i32), ((b"op start null \0".as_ptr()) as *const u8));
 };
            (*(buf_data)).evt_param = (((154 as i32)) as u32);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end_error;
        }
        { cam_print_log((2 as i32), (9 as i32), (0 as i32), ((b"cam_jpeg_process_next_hw_update\0".as_ptr()) as *const u8), (351 as i32), ((b"Start JPEG %s ctx %lld Req %llu Pass %d\0".as_ptr()) as *const u8), (if ((dev_type) == ((0 as u32))) { ((b"ENC\0".as_ptr()) as *mut u8) } else { ((b"DMA\0".as_ptr()) as *mut u8) }), ((ctx_data) as u64), (*(config_args)).request_id, pass_num);
 };
        rc = ((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).start).unwrap_unchecked())((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_process_next_hw_update\0".as_ptr()) as *const u8), (357 as i32), ((b"Failed to apply the configs %d\0".as_ptr()) as *const u8), rc);
 };
            (*(buf_data)).evt_param = (((159 as i32)) as u32);
            break '__lbl_end_error;
        }
        cam_cpas_notify_event(((b"JPEG Submit\0".as_ptr()) as *const u8), (((*(config_args)).request_id) as i32));
        return (0 as i32);
    } // label: end_error
    return rc;
    0 as i32
}

// source line 369
unsafe extern "C" fn cam_jpeg_mgr_bottom_half_irq(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dev_type: u64 = 0 as u64;
    let mut task_data: *mut cam_jpeg_process_irq_work_data_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_process_irq_work_data_t);
    let mut ctx_data: *mut cam_jpeg_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
    let mut cam_ctx: *mut cam_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
    let mut buf_data: cam_hw_done_event_data = core::mem::zeroed::<cam_hw_done_event_data>();
    let mut irq_cb: cam_jpeg_set_irq_cb = core::mem::zeroed::<cam_jpeg_set_irq_cb>();
    let mut irq_cb_data: *mut cam_jpeg_irq_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_irq_cb_data);
    let mut p_cfg_req: *mut cam_jpeg_hw_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut wq_task_data: *mut cam_jpeg_process_frame_work_data_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_process_frame_work_data_t);
    let mut jpeg_req: *mut cam_jpeg_request_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_request_data);
    let mut v4l2_msg: cam_req_mgr_message = core::mem::zeroed::<cam_req_mgr_message>();
    let mut req: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    let mut misr_args: cam_jpeg_misr_dump_args = core::mem::zeroed::<cam_jpeg_misr_dump_args>();
    let mut jpeg_done_evt: cam_jpeg_hw_buf_done_evt_data = core::mem::zeroed::<cam_jpeg_hw_buf_done_evt_data>();
    let mut inout_params: *mut cam_jpeg_config_inout_param_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_config_inout_param_info);
    let mut cmd_buf_kaddr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut kaddr: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    let mut inout_param_size: u64 = 0 as u64;
    '__lbl_err: {
        '__lbl_exit: {
            rc = (0 as i32);
            dev_type = (0 as u64);
            ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
            cam_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context);
            p_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
            v4l2_msg = { let mut __init: cam_req_mgr_message = core::mem::zeroed();
__init.session_hdl = (0 as i32);
__init };
            if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (395 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            task_data = ((data) as *mut cam_jpeg_process_irq_work_data_t);
            irq_cb_data = (((*(task_data)).data) as *mut cam_jpeg_irq_cb_data);
            ctx_data = (((*(irq_cb_data)).private_data) as *mut cam_jpeg_hw_ctx_data);
            if (!(!(ctx_data).is_null())) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (406 as i32), ((b"No ctx data found!\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (!((*(ctx_data)).in_use)) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (411 as i32), ((b"ctx is not in use\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            cam_ctx = (((*(ctx_data)).context_priv) as *mut cam_context);
            if (!(!(cam_ctx).is_null())) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (417 as i32), ((b"cam_ctx is null\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            dev_type = ((((*(ctx_data)).jpeg_dev_acquire_info).dev_type) as u64);
            mutex_lock((((&raw mut (g_jpeg_hw_mgr).hw_mgr_mutex)) as *mut mutex));
            p_cfg_req = (*((((((((&raw mut (g_jpeg_hw_mgr).dev_hw_cfg_args)) as *mut [*mut cam_jpeg_hw_cfg_req; 1])).wrapping_offset((dev_type) as isize))) as *mut *mut cam_jpeg_hw_cfg_req)).wrapping_offset(((0 as i32)) as isize));
            if (((((*((((((((&raw mut (g_jpeg_hw_mgr).device_in_use)) as *mut [u32; 1])).wrapping_offset((dev_type) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((0 as u32)))) || (((p_cfg_req) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req))))) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (429 as i32), ((b"irq for old request %d\0".as_ptr()) as *const u8), rc);
 };
                mutex_unlock((((&raw mut (g_jpeg_hw_mgr).hw_mgr_mutex)) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            { let __lp = ((&raw mut (*(p_cfg_req)).num_hw_entry_processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (436 as i32), ((b"dev_type: %u, hw_entry_processed %d\0".as_ptr()) as *const u8), dev_type, (*(p_cfg_req)).num_hw_entry_processed);
 };
}
 };
            if ((g_jpeg_hw_mgr).camnoc_misr_test) != 0 {
                (misr_args).req_id = (((*(p_cfg_req)).req_id) as u32);
                (misr_args).enable_bug = ((g_jpeg_hw_mgr).bug_on_misr) != 0;
                { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (442 as i32), ((b"req %lld bug is enabled for MISR :%d\0".as_ptr()) as *const u8), (misr_args).req_id, (((misr_args).enable_bug) as i32));
 };
}
 };
                rc = ((((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).unwrap_unchecked())((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (((7 as i32)) as u32), (((((&raw mut (misr_args))) as *mut cam_jpeg_misr_dump_args)) as *mut core::ffi::c_void), (((8u64)) as u32));
                if (rc) != 0 {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (9 as i32), (2 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (451 as i32), ((b"jpeg and camnoc hw misr enable failed %d\0".as_ptr()) as *const u8), rc);
 };
 };
                }
            }
            if ((dev_type) == ((((1 as i32)) as u64))) {
                if (((((*(task_data)).u).is_dma_frame_done) != 0) && ((((*(p_cfg_req)).num_hw_entry_processed) < ((((2 as i32)) as u32))))) {
                    rc = cam_jpeg_process_next_hw_update(r#priv, ((ctx_data) as *mut core::ffi::c_void), (((&raw mut (buf_data))) as *mut cam_hw_done_event_data));
                    if (!((rc) != 0)) {
                        mutex_unlock((((&raw mut (g_jpeg_hw_mgr).hw_mgr_mutex)) as *mut mutex));
                        return (0 as i32);
                    }
                }
            }
            jpeg_req = (*(irq_cb_data)).jpeg_req;
            inout_param_size = (8u64);
            if (((*(jpeg_req)).dev_type) == ((0 as u32))) {
                rc = cam_mem_get_cpu_buf((*(jpeg_req)).out_size_mem_handle, (((&raw mut (kaddr))) as *mut u64), (((&raw mut (len))) as *mut u64));
                if (!((rc) != 0)) {
                    if ((((inout_param_size) > (len))) || ((((((*(jpeg_req)).out_size_offset) as u64)) >= (((len).wrapping_sub(inout_param_size)))))) {
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (479 as i32), ((b"Inval off = %u cmd buf len = %zu inout_param_size = %d\0".as_ptr()) as *const u8), (*(jpeg_req)).out_size_offset, len, inout_param_size);
 };
                    } else {
                        cmd_buf_kaddr = ((kaddr) as *mut u32);
                        { let __old = cmd_buf_kaddr; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(jpeg_req)).out_size_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf_kaddr = __nv; __nv };
                        inout_params = ((cmd_buf_kaddr) as *mut cam_jpeg_config_inout_param_info);
                        (*(inout_params)).output_size = ((*(task_data)).u).output_encode_size;
                    }
                    cam_mem_put_cpu_buf((*(jpeg_req)).out_size_mem_handle);
                } else {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (490 as i32), ((b"Buffer pointer for inout param is null\0".as_ptr()) as *const u8));
 };
                }
                { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (494 as i32), ((b"Encoded Size %d Thresold Size: %u\0".as_ptr()) as *const u8), ((*(task_data)).u).output_encode_size, (*(jpeg_req)).thumbnail_threshold_size);
 };
}
 };
                if ((*(jpeg_req)).thumbnail_threshold_size) != 0 {
                    if ((((((*(task_data)).u).output_encode_size) as u32)) > ((*(jpeg_req)).thumbnail_threshold_size)) {
                        { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (499 as i32), ((b"Thumbnail max size: %u dev_type: %u\0".as_ptr()) as *const u8), (*(jpeg_req)).thumbnail_threshold_size, (*(jpeg_req)).dev_type);
 };
}
 };
                        (v4l2_msg).session_hdl = (*(cam_ctx)).session_hdl;
                        (((v4l2_msg).u).node_msg).request_id = (*(jpeg_req)).request_id;
                        (((v4l2_msg).u).node_msg).link_hdl = (*(cam_ctx)).link_hdl;
                        (((v4l2_msg).u).node_msg).device_hdl = (*(cam_ctx)).dev_hdl;
                        (((v4l2_msg).u).node_msg).event_type = (((1 as i32)) as u32);
                        (((v4l2_msg).u).node_msg).event_cause = (((1 as i32)) as u32);
                        cam_req_mgr_notify_message((((&raw mut (v4l2_msg))) as *mut cam_req_mgr_message), (((4 as i32)) as u32), (((134217728 as i32)) as u32));
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < (((*(p_cfg_req)).hw_cfg_args).num_out_map_entries))) { break '__kf_loop_1; }
                                cam_sync_put_obj_ref(((*(((*(p_cfg_req)).hw_cfg_args).out_map_entries).wrapping_offset((i) as isize))).sync_id);
                            }
                        }
                        spin_lock((((&raw mut (*(cam_ctx)).lock)) as *mut spinlock));
                        if (!((list_empty((((((&raw mut (*(cam_ctx)).active_req_list)) as *mut list_head)) as *const list_head))) != 0)) {
                            req = { {
}
((((((((*((((&raw mut (*(cam_ctx)).active_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ctx_request) };
                            cam_smmu_buffer_tracker_putref((((&raw mut (*(req)).buf_tracker)) as *mut list_head));
                            list_del_init((((&raw mut (*(req)).list)) as *mut list_head));
                            list_add_tail((((&raw mut (*(req)).list)) as *mut list_head), (((&raw mut (*(cam_ctx)).free_req_list)) as *mut list_head));
                            if !((*(req)).packet).is_null() {
                                cam_common_mem_free((*(req)).packet);
                                (*(req)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                            }
                        }
                        spin_unlock((((&raw mut (*(cam_ctx)).lock)) as *mut spinlock));
                        break '__lbl_exit;
                    }
                }
            }
            (buf_data).num_handles = ((*(p_cfg_req)).hw_cfg_args).num_out_map_entries;
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((buf_data).num_handles))) { break '__kf_loop_2; }
                    (*((((&raw mut (buf_data).resource_handle)) as *mut u32)).wrapping_offset((i) as isize)) = ((*(((*(p_cfg_req)).hw_cfg_args).out_map_entries).wrapping_offset((i) as isize))).resource_handle;
                }
            }
            (buf_data).request_id = (*(jpeg_req)).request_id;
            (jpeg_done_evt).evt_id = (0 as u32);
            (jpeg_done_evt).buf_done_data = (((((&raw mut (buf_data))) as *mut cam_hw_done_event_data)) as *mut core::ffi::c_void);
            (((*(ctx_data)).ctxt_event_cb).unwrap_unchecked())((*(ctx_data)).context_priv, (0 as u32), (((((&raw mut (jpeg_done_evt))) as *mut cam_jpeg_hw_buf_done_evt_data)) as *mut core::ffi::c_void));
        } // label: exit
        (irq_cb).jpeg_hw_mgr_cb = Some(cam_jpeg_hw_mgr_sched_bottom_half);
        ((irq_cb).irq_cb_data).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        ((irq_cb).irq_cb_data).jpeg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_request_data);
        (irq_cb).b_set_cb = (0 as u32);
        if (!((((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).is_some())) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (554 as i32), ((b"process_cmd null\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        rc = ((((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).unwrap_unchecked())((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (((1 as i32)) as u32), (((((&raw mut (irq_cb))) as *mut cam_jpeg_set_irq_cb)) as *mut core::ffi::c_void), (((32u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (563 as i32), ((b"CMD_SET_IRQ_CB failed %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_err;
        }
        if (((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).deinit).is_some() {
            rc = ((((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).deinit).unwrap_unchecked())((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (571 as i32), ((b"Failed to Deinit %lu HW\0".as_ptr()) as *const u8), dev_type);
 };
            }
        }
        (*((((((((&raw mut (g_jpeg_hw_mgr).device_in_use)) as *mut [u32; 1])).wrapping_offset((dev_type) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
        (*((((((((&raw mut (g_jpeg_hw_mgr).dev_hw_cfg_args)) as *mut [*mut cam_jpeg_hw_cfg_req; 1])).wrapping_offset((dev_type) as isize))) as *mut *mut cam_jpeg_hw_cfg_req)).wrapping_offset(((0 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
        task = cam_req_mgr_workq_get_task((g_jpeg_hw_mgr).work_process_frame);
        if (!(!(task).is_null())) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (579 as i32), ((b"no empty task\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        wq_task_data = (((*(task)).payload) as *mut cam_jpeg_process_frame_work_data_t);
        if (!(!(task_data).is_null())) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (586 as i32), ((b"task_data is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(wq_task_data)).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(wq_task_data)).request_id = (0 as u64);
        (*(wq_task_data)).r#type = (((1 as i32)) as u32);
        (*(task)).process_cb = Some(cam_jpeg_mgr_process_hw_update_entries);
        rc = cam_req_mgr_workq_enqueue_task(task, (((((&raw mut (g_jpeg_hw_mgr))) as *mut cam_jpeg_hw_mgr)) as *mut core::ffi::c_void), (0 as i32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_bottom_half_irq\0".as_ptr()) as *const u8), (598 as i32), ((b"could not enque task %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_err;
        }
        cam_jpeg_mgr_move_req_to_free_list(p_cfg_req);
    } // label: err
    mutex_unlock((((&raw mut (g_jpeg_hw_mgr).hw_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 608
unsafe extern "C" fn cam_jpeg_hw_mgr_sched_bottom_half(mut irq_status: u32, mut irq_data: i32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut task_data: *mut cam_jpeg_process_irq_work_data_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_process_irq_work_data_t);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (g_jpeg_hw_mgr).hw_mgr_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    task = cam_req_mgr_workq_get_task((g_jpeg_hw_mgr).work_process_irq_cb);
    if (!(!(task).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_hw_mgr_sched_bottom_half\0".as_ptr()) as *const u8), (618 as i32), ((b"no empty task\0".as_ptr()) as *const u8));
 };
        spin_unlock_irqrestore((((&raw mut (g_jpeg_hw_mgr).hw_mgr_lock)) as *mut spinlock), flags);
        return ((12 as i32)).wrapping_neg();
    }
    task_data = (((*(task)).payload) as *mut cam_jpeg_process_irq_work_data_t);
    (*(task_data)).data = data;
    (*(task_data)).irq_status = irq_status;
    ((*(task_data)).u).irq_data = irq_data;
    (*(task_data)).r#type = (((2 as i32)) as u32);
    (*(task)).process_cb = Some(cam_jpeg_mgr_bottom_half_irq);
    rc = cam_req_mgr_workq_enqueue_task(task, (((((&raw mut (g_jpeg_hw_mgr))) as *mut cam_jpeg_hw_mgr)) as *mut core::ffi::c_void), (0 as i32));
    spin_unlock_irqrestore((((&raw mut (g_jpeg_hw_mgr).hw_mgr_lock)) as *mut spinlock), flags);
    return rc;
}

// source line 637
unsafe extern "C" fn cam_jpeg_mgr_get_free_ctx(mut hw_mgr: *mut cam_jpeg_hw_mgr) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut num_ctx: i32 = (64 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_ctx))) { break '__kf_loop_1; }
            mutex_lock((((&raw mut ((*((((&raw mut (*(hw_mgr)).ctx_data)) as *mut cam_jpeg_hw_ctx_data)).wrapping_offset((i) as isize))).ctx_mutex)) as *mut mutex));
            if ((((((*((((&raw mut (*(hw_mgr)).ctx_data)) as *mut cam_jpeg_hw_ctx_data)).wrapping_offset((i) as isize))).in_use) as i32)) == ((0 as i32))) {
                ((*((((&raw mut (*(hw_mgr)).ctx_data)) as *mut cam_jpeg_hw_ctx_data)).wrapping_offset((i) as isize))).in_use = ((1 as i32)) != 0;
                mutex_unlock((((&raw mut ((*((((&raw mut (*(hw_mgr)).ctx_data)) as *mut cam_jpeg_hw_ctx_data)).wrapping_offset((i) as isize))).ctx_mutex)) as *mut mutex));
                break '__kf_loop_1;
            }
            mutex_unlock((((&raw mut ((*((((&raw mut (*(hw_mgr)).ctx_data)) as *mut cam_jpeg_hw_ctx_data)).wrapping_offset((i) as isize))).ctx_mutex)) as *mut mutex));
        }
    }
    return i;
}

// source line 656
unsafe extern "C" fn cam_jpeg_mgr_release_ctx(mut hw_mgr: *mut cam_jpeg_hw_mgr, mut ctx_data: *mut cam_jpeg_hw_ctx_data) -> i32 {
    if (!(!(ctx_data).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_release_ctx\0".as_ptr()) as *const u8), (660 as i32), ((b"invalid ctx_data %pK\0".as_ptr()) as *const u8), ctx_data);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx_data)).ctx_mutex)) as *mut mutex));
    if (!((*(ctx_data)).in_use)) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_release_ctx\0".as_ptr()) as *const u8), (666 as i32), ((b"ctx is already un-used: %pK\0".as_ptr()) as *const u8), ctx_data);
 };
        mutex_unlock((((&raw mut (*(ctx_data)).ctx_mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    (*(ctx_data)).in_use = ((0 as i32)) != 0;
    memset((((((&raw mut (*(ctx_data)).evt_inject_params)) as *mut cam_hw_inject_evt_param)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    mutex_unlock((((&raw mut (*(ctx_data)).ctx_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 679
unsafe extern "C" fn cam_jpeg_insert_cdm_change_base(mut config_args: *mut cam_hw_config_args, mut ctx_data: *mut cam_jpeg_hw_ctx_data, mut hw_mgr: *mut cam_jpeg_hw_mgr) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dev_type: u32 = 0 as u32;
    let mut cdm_cmd: *mut cam_cdm_bl_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_request);
    let mut size: u32 = 0 as u32;
    let mut mem_cam_base: u32 = 0 as u32;
    let mut iova_addr: u64 = 0 as u64;
    let mut ch_base_iova_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ch_base_len: u64 = 0 as u64;
    rc = cam_mem_get_cpu_buf(((*((*(config_args)).hw_update_entries).wrapping_offset(((0 as i32)) as isize))).handle, (((&raw mut (iova_addr))) as *mut u64), (((&raw mut (ch_base_len))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_insert_cdm_change_base\0".as_ptr()) as *const u8), (698 as i32), ((b"unable to get src buf info for cmd buf: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    if ((((((((*((*(config_args)).hw_update_entries).wrapping_offset(((0 as i32)) as isize))).offset) as u64)).wrapping_add((8 as u64)))) >= (ch_base_len)) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_insert_cdm_change_base\0".as_ptr()) as *const u8), (706 as i32), ((b"Not enough buf offset %d len %d\0".as_ptr()) as *const u8), ((*((*(config_args)).hw_update_entries).wrapping_offset(((0 as i32)) as isize))).offset, ch_base_len);
 };
        cam_mem_put_cpu_buf(((*((*(config_args)).hw_update_entries).wrapping_offset(((0 as i32)) as isize))).handle);
        return ((22 as i32)).wrapping_neg();
    }
    ch_base_iova_addr = ((iova_addr) as *mut u32);
    ch_base_iova_addr = (ch_base_iova_addr).wrapping_offset(({ let __a: u64 = ((((*((*(config_args)).hw_update_entries).wrapping_offset(((0 as i32)) as isize))).offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize);
    dev_type = ((*(ctx_data)).jpeg_dev_acquire_info).dev_type;
    mem_cam_base = (*((*((((((((&raw mut (*(hw_mgr)).cdm_reg_map)) as *mut [*mut cam_soc_reg_map; 1])).wrapping_offset((dev_type) as isize))) as *mut *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize)))).mem_cam_base;
    size = (((*(((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).cdm_ops)).cdm_required_size_changebase).unwrap_unchecked())();
    (((*(((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).cdm_ops)).cdm_write_changebase).unwrap_unchecked())(ch_base_iova_addr, mem_cam_base);
    cdm_cmd = (*(ctx_data)).cdm_cmd;
    (((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset(((*(cdm_cmd)).cmd_arrary_count) as isize))).bl_addr).mem_handle = ((*((*(config_args)).hw_update_entries).wrapping_offset(((0 as i32)) as isize))).handle;
    ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset(((*(cdm_cmd)).cmd_arrary_count) as isize))).offset = ((*((*(config_args)).hw_update_entries).wrapping_offset(((0 as i32)) as isize))).offset;
    ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset(((*(cdm_cmd)).cmd_arrary_count) as isize))).len = ((((((size) as u64)).wrapping_mul((4u64)))) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_insert_cdm_change_base\0".as_ptr()) as *const u8), (735 as i32), ((b"Entry: %d, hdl: 0x%x, offset: 0x%x, len: %d, addr: 0x%p\0".as_ptr()) as *const u8), (*(cdm_cmd)).cmd_arrary_count, (((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset(((*(cdm_cmd)).cmd_arrary_count) as isize))).bl_addr).mem_handle, ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset(((*(cdm_cmd)).cmd_arrary_count) as isize))).offset, ((*((((&raw mut (*(cdm_cmd)).cmd_flex)) as *mut cam_cdm_bl_cmd)).wrapping_offset(((*(cdm_cmd)).cmd_arrary_count) as isize))).len, ((iova_addr) as *mut core::ffi::c_void));
 };
}
 };
    { let __lp = ((&raw mut (*(cdm_cmd)).cmd_arrary_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(cdm_cmd)).gen_irq_arb = ((0 as i32)) != 0;
    { let __old = ch_base_iova_addr; let __nv = __old.wrapping_offset((size) as isize); ch_base_iova_addr = __nv; __nv };
    (*(ch_base_iova_addr)) = (0 as u32);
    { let __old = ch_base_iova_addr; let __nv = __old.wrapping_offset((size) as isize); ch_base_iova_addr = __nv; __nv };
    (*(ch_base_iova_addr)) = (0 as u32);
    cam_mem_put_cpu_buf(((*((*(config_args)).hw_update_entries).wrapping_offset(((0 as i32)) as isize))).handle);
    return rc;
}

// source line 750
unsafe extern "C" fn cam_jpeg_mgr_process_hw_update_entries(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut request_id: u64 = 0 as u64;
    let mut dev_type: u32 = 0 as u32;
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_mgr);
    let mut config_args: *mut cam_hw_config_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_config_args);
    let mut ctx_data: *mut cam_jpeg_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
    let mut jpeg_req: *mut cam_jpeg_request_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_request_data);
    let mut task_data: *mut cam_jpeg_process_frame_work_data_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_process_frame_work_data_t);
    let mut irq_cb: cam_jpeg_set_irq_cb = core::mem::zeroed::<cam_jpeg_set_irq_cb>();
    let mut p_cfg_req: *mut cam_jpeg_hw_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    let mut buf_data: cam_hw_done_event_data = core::mem::zeroed::<cam_hw_done_event_data>();
    let mut jpeg_done_evt: cam_jpeg_hw_buf_done_evt_data = core::mem::zeroed::<cam_jpeg_hw_buf_done_evt_data>();
    let mut event_inject: bool = false;
    let mut signal_fence_buffer: bool = false;
    '__lbl_end: {
        '__lbl_end_unusedev: {
            '__lbl_end_callcb: {
                i = (0 as i32);
                request_id = (0 as u64);
                hw_mgr = ((r#priv) as *mut cam_jpeg_hw_mgr);
                config_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_config_args);
                ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
                p_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
                event_inject = ((0 as i32)) != 0;
                signal_fence_buffer = ((1 as i32)) != 0;
                task_data = ((data) as *mut cam_jpeg_process_frame_work_data_t);
                if (((!(!(hw_mgr).is_null()))) || ((!(!(task_data).is_null())))) {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (771 as i32), ((b"Invalid arguments %pK %pK\0".as_ptr()) as *const u8), hw_mgr, task_data);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                if (list_empty((((((&raw mut (*(hw_mgr)).hw_config_req_list)) as *mut list_head)) as *const list_head))) != 0 {
                    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (778 as i32), ((b"no available request\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                p_cfg_req = { {
}
((((((((*((((&raw mut (*(hw_mgr)).hw_config_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_jpeg_hw_cfg_req) };
                if (!(!(p_cfg_req).is_null())) {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (786 as i32), ((b"no request\0".as_ptr()) as *const u8));
 };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (((0 as u32)) == ((*((((((((&raw mut (*(hw_mgr)).device_in_use)) as *mut [u32; 1])).wrapping_offset(((*(p_cfg_req)).dev_type) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) {
                    (*((((((((&raw mut (*(hw_mgr)).device_in_use)) as *mut [u32; 1])).wrapping_offset(((*(p_cfg_req)).dev_type) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
                    (*((((((((&raw mut (*(hw_mgr)).dev_hw_cfg_args)) as *mut [*mut cam_jpeg_hw_cfg_req; 1])).wrapping_offset(((*(p_cfg_req)).dev_type) as isize))) as *mut *mut cam_jpeg_hw_cfg_req)).wrapping_offset(((0 as i32)) as isize)) = p_cfg_req;
                    list_del_init((((&raw mut (*(p_cfg_req)).list)) as *mut list_head));
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (796 as i32), ((b"Not dequeing, just return\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                config_args = (((&raw mut (*(p_cfg_req)).hw_cfg_args)) as *mut cam_hw_config_args);
                request_id = (*(task_data)).request_id;
                jpeg_req = (((*(config_args)).r#priv) as *mut cam_jpeg_request_data);
                if ((request_id) != ((*(jpeg_req)).request_id)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (806 as i32), ((b"Probably received req from Bottom half. req %zd %zd\0".as_ptr()) as *const u8), request_id, (*(jpeg_req)).request_id);
 };
}
 };
                }
                if (!(((*(config_args)).num_hw_update_entries) != 0)) {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (810 as i32), ((b"No hw update enteries are available\0".as_ptr()) as *const u8));
 };
                    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end_unusedev;
                }
                ctx_data = (((*(config_args)).ctxt_to_hw_map) as *mut cam_jpeg_hw_ctx_data);
                if (!((*(ctx_data)).in_use)) {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (818 as i32), ((b"ctx is not in use\0".as_ptr()) as *const u8));
 };
                    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end_unusedev;
                }
                dev_type = ((*(ctx_data)).jpeg_dev_acquire_info).dev_type;
                { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (827 as i32), ((b"req_id: %u, dev_type: %u\0".as_ptr()) as *const u8), request_id, dev_type);
 };
}
 };
                if ((dev_type) != ((*(p_cfg_req)).dev_type)) {
                    { cam_print_log((3 as i32), (9 as i32), (2 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (830 as i32), ((b"dev types not same something wrong\0".as_ptr()) as *const u8));
 };
                }
                if (!((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).init).is_some())) {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (833 as i32), ((b"hw op init null \0".as_ptr()) as *const u8));
 };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_end_unusedev;
                }
                rc = ((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).init).unwrap_unchecked())((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, ((ctx_data) as *mut core::ffi::c_void), (((168u64)) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (842 as i32), ((b"Failed to Init %d HW\0".as_ptr()) as *const u8), dev_type);
 };
                    break '__lbl_end_unusedev;
                }
                if (((((((*(ctx_data)).evt_inject_params).is_valid) as i32)) != 0) && (((((*(ctx_data)).evt_inject_params).req_id) == (request_id)))) {
                    event_inject = ((1 as i32)) != 0;
                    break '__lbl_end_callcb;
                }
                (irq_cb).jpeg_hw_mgr_cb = Some(cam_jpeg_hw_mgr_sched_bottom_half);
                ((irq_cb).irq_cb_data).private_data = ((ctx_data) as *mut core::ffi::c_void);
                ((irq_cb).irq_cb_data).jpeg_req = jpeg_req;
                (irq_cb).b_set_cb = (((1 as i32)) as u32);
                if (!((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).is_some())) {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (857 as i32), ((b"op process_cmd null \0".as_ptr()) as *const u8));
 };
                    (buf_data).evt_param = (((154 as i32)) as u32);
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_end_callcb;
                }
                rc = ((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).unwrap_unchecked())((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (((1 as i32)) as u32), (((((&raw mut (irq_cb))) as *mut cam_jpeg_set_irq_cb)) as *mut core::ffi::c_void), (((32u64)) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (867 as i32), ((b"SET_IRQ_CB failed %d\0".as_ptr()) as *const u8), rc);
 };
                    (buf_data).evt_param = (((155 as i32)) as u32);
                    break '__lbl_end_callcb;
                }
                rc = cam_jpeg_process_next_hw_update(r#priv, ((ctx_data) as *mut core::ffi::c_void), (((&raw mut (buf_data))) as *mut cam_hw_done_event_data));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_process_hw_update_entries\0".as_ptr()) as *const u8), (875 as i32), ((b"next hw update failed %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_end_callcb;
                }
                (*(p_cfg_req)).submit_timestamp = ktime_get();
                mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                return rc;
            } // label: end_callcb
            mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
            if !(p_cfg_req).is_null() {
                (buf_data).num_handles = (*(config_args)).num_out_map_entries;
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((buf_data).num_handles))) { break '__kf_loop_1; }
                        (*((((&raw mut (buf_data).resource_handle)) as *mut u32)).wrapping_offset((i) as isize)) = ((*((*(config_args)).out_map_entries).wrapping_offset((i) as isize))).resource_handle;
                    }
                }
                (buf_data).request_id = (*(jpeg_req)).request_id;
                if event_inject {
                    cam_jpeg_mgr_apply_evt_injection((((&raw mut (buf_data))) as *mut cam_hw_done_event_data), ctx_data, (((&raw mut (signal_fence_buffer))) as *mut bool));
                }
                if signal_fence_buffer {
                    (jpeg_done_evt).evt_id = (((1 as i32)) as u32);
                    (jpeg_done_evt).buf_done_data = (((((&raw mut (buf_data))) as *mut cam_hw_done_event_data)) as *mut core::ffi::c_void);
                    (((*(ctx_data)).ctxt_event_cb).unwrap_unchecked())((*(ctx_data)).context_priv, (0 as u32), (((((&raw mut (jpeg_done_evt))) as *mut cam_jpeg_hw_buf_done_evt_data)) as *mut core::ffi::c_void));
                }
            }
        } // label: end_unusedev
        mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        (*((((((((&raw mut (*(hw_mgr)).device_in_use)) as *mut [u32; 1])).wrapping_offset(((*(p_cfg_req)).dev_type) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
        (*((((((((&raw mut (*(hw_mgr)).dev_hw_cfg_args)) as *mut [*mut cam_jpeg_hw_cfg_req; 1])).wrapping_offset(((*(p_cfg_req)).dev_type) as isize))) as *mut *mut cam_jpeg_hw_cfg_req)).wrapping_offset(((0 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    } // label: end
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 915
unsafe extern "C" fn cam_jpeg_mgr_config_hw(mut hw_mgr_priv: *mut core::ffi::c_void, mut config_hw_args: *mut core::ffi::c_void) -> i32 {
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_mgr);
    let mut config_args: *mut cam_hw_config_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_config_args);
    let mut ctx_data: *mut cam_jpeg_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
    let mut jpeg_req: *mut cam_jpeg_request_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_request_data);
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut task_data: *mut cam_jpeg_process_frame_work_data_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_process_frame_work_data_t);
    let mut p_cfg_req: *mut cam_jpeg_hw_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    let mut rc: i32 = 0 as i32;
    '__lbl_err_after_dq_free_list: {
        '__lbl_err_after_get_task: {
            hw_mgr = ((hw_mgr_priv) as *mut cam_jpeg_hw_mgr);
            config_args = ((config_hw_args) as *mut cam_hw_config_args);
            ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
            p_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
            if (((!(!(hw_mgr).is_null()))) || ((!(!(config_args).is_null())))) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_config_hw\0".as_ptr()) as *const u8), (928 as i32), ((b"Invalid arguments %pK %pK\0".as_ptr()) as *const u8), hw_mgr, config_args);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (!(((*(config_args)).num_hw_update_entries) != 0)) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_config_hw\0".as_ptr()) as *const u8), (933 as i32), ((b"No hw update enteries are available\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
            ctx_data = (((*(config_args)).ctxt_to_hw_map) as *mut cam_jpeg_hw_ctx_data);
            if (!((*(ctx_data)).in_use)) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_config_hw\0".as_ptr()) as *const u8), (941 as i32), ((b"ctx is not in use\0".as_ptr()) as *const u8));
 };
                mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            if (list_empty((((((&raw mut (*(hw_mgr)).free_req_list)) as *mut list_head)) as *const list_head))) != 0 {
                mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_config_hw\0".as_ptr()) as *const u8), (948 as i32), ((b"list empty\0".as_ptr()) as *const u8));
 };
                return ((12 as i32)).wrapping_neg();
            }
            p_cfg_req = { {
}
((((((((*((((&raw mut (*(hw_mgr)).free_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_jpeg_hw_cfg_req) };
            list_del_init((((&raw mut (*(p_cfg_req)).list)) as *mut list_head));
            (*(p_cfg_req)).hw_cfg_args = (*(config_args));
            (*(p_cfg_req)).dev_type = ((*(ctx_data)).jpeg_dev_acquire_info).dev_type;
            jpeg_req = (((*(config_args)).r#priv) as *mut cam_jpeg_request_data);
            (*(p_cfg_req)).req_id = (*(jpeg_req)).request_id;
            (*(p_cfg_req)).num_hw_entry_processed = (0 as u32);
            { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_config_hw\0".as_ptr()) as *const u8), (964 as i32), ((b"req_id: %u, dev_type: %d\0".as_ptr()) as *const u8), (*(p_cfg_req)).req_id, ((*(ctx_data)).jpeg_dev_acquire_info).dev_type);
 };
}
 };
            task = cam_req_mgr_workq_get_task((g_jpeg_hw_mgr).work_process_frame);
            if (!(!(task).is_null())) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_config_hw\0".as_ptr()) as *const u8), (967 as i32), ((b"no empty task\0".as_ptr()) as *const u8));
 };
                mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_err_after_dq_free_list;
            }
            task_data = (((*(task)).payload) as *mut cam_jpeg_process_frame_work_data_t);
            if (!(!(task_data).is_null())) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_config_hw\0".as_ptr()) as *const u8), (976 as i32), ((b"task_data is NULL\0".as_ptr()) as *const u8));
 };
                mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_after_dq_free_list;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_config_hw\0".as_ptr()) as *const u8), (983 as i32), ((b"cfge %pK num %d\0".as_ptr()) as *const u8), ((*(p_cfg_req)).hw_cfg_args).hw_update_entries, ((*(p_cfg_req)).hw_cfg_args).num_hw_update_entries);
 };
}
 };
            list_add_tail((((&raw mut (*(p_cfg_req)).list)) as *mut list_head), (((&raw mut (*(hw_mgr)).hw_config_req_list)) as *mut list_head));
            mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
            (*(task_data)).data = (*(config_args)).r#priv;
            (*(task_data)).request_id = (*(jpeg_req)).request_id;
            (*(task_data)).r#type = (((1 as i32)) as u32);
            (*(task)).process_cb = Some(cam_jpeg_mgr_process_hw_update_entries);
            rc = cam_req_mgr_workq_enqueue_task(task, (((((&raw mut (g_jpeg_hw_mgr))) as *mut cam_jpeg_hw_mgr)) as *mut core::ffi::c_void), (0 as i32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_config_hw\0".as_ptr()) as *const u8), (996 as i32), ((b"failed to enqueue task %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_err_after_get_task;
            }
            return rc;
        } // label: err_after_get_task
        list_del_init((((&raw mut (*(p_cfg_req)).list)) as *mut list_head));
    } // label: err_after_dq_free_list
    cam_jpeg_mgr_move_req_to_free_list(p_cfg_req);
    return rc;
    0 as i32
}

// source line 1009
unsafe extern "C" fn cam_jpeg_mgr_prepare_hw_update(mut hw_mgr_priv: *mut core::ffi::c_void, mut prepare_hw_update_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut prepare_args: *mut cam_hw_prepare_update_args = ((prepare_hw_update_args) as *mut cam_hw_prepare_update_args);
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = ((hw_mgr_priv) as *mut cam_jpeg_hw_mgr);
    let mut ctx_data: *mut cam_jpeg_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
    let mut packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut io_cfg_ptr: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    if (((!(!(prepare_args).is_null()))) || ((!(!(hw_mgr).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (1022 as i32), ((b"Invalid args %pK %pK\0".as_ptr()) as *const u8), prepare_args, hw_mgr);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    ctx_data = (((*(prepare_args)).ctxt_to_hw_map) as *mut cam_jpeg_hw_ctx_data);
    if (!((*(ctx_data)).in_use)) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (1029 as i32), ((b"ctx is not in use\0".as_ptr()) as *const u8));
 };
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    packet = (*(prepare_args)).packet;
    if (!(!(packet).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (1037 as i32), ((b"received packet is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((((*(packet)).header).op_code) & ((((255 as i32)) as u32)))) != ((0 as u32)))) && (((((((*(packet)).header).op_code) & ((((255 as i32)) as u32)))) != ((((1 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (1045 as i32), ((b"Invalid Opcode in pkt: %d\0".as_ptr()) as *const u8), ((((*(packet)).header).op_code) & ((((255 as i32)) as u32))));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_packet_util_validate_packet(packet, (*(prepare_args)).remain_len);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (1051 as i32), ((b"invalid packet %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    if (((((((((!(((*(packet)).num_cmd_buf) != 0))) || ((((*(packet)).num_cmd_buf) > ((((5 as i32)) as u32)))))) || ((!(((*(packet)).num_patches) != 0))))) || ((!(((*(packet)).num_io_configs) != 0))))) || ((((*(packet)).num_io_configs) > ((((2 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (1062 as i32), ((b"wrong number of cmd/patch/io_configs info: %u %u %u\0".as_ptr()) as *const u8), (*(packet)).num_cmd_buf, (*(packet)).num_patches, (*(packet)).num_io_configs);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_packet_util_process_patches(packet, (*(prepare_args)).buf_tracker, (*(hw_mgr)).iommu_hdl, ((1 as i32)).wrapping_neg(), ((0 as i32)) != 0);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (1069 as i32), ((b"Patch processing failed %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    io_cfg_ptr = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).io_configs_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_buf_io_cfg);
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (1080 as i32), ((b"Packet: %pK, io_cfg_ptr: %pK size: %lu req_id: %u dev_type: %d\0".as_ptr()) as *const u8), ((packet) as *mut core::ffi::c_void), ((io_cfg_ptr) as *mut core::ffi::c_void), (256u64), ((*(packet)).header).request_id, ((*(ctx_data)).jpeg_dev_acquire_info).dev_type);
 };
}
 };
    (*(prepare_args)).num_out_map_entries = (0 as u32);
    {
        { { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } }; { let __v: i32 = (0 as i32); k = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(packet)).num_io_configs))) { break '__kf_loop_1; }
            if ((((*(io_cfg_ptr).wrapping_offset((i) as isize))).direction) == ((((1 as i32)) as u32))) {
                ((*((*(prepare_args)).in_map_entries).wrapping_offset((j) as isize))).resource_handle = ((*(io_cfg_ptr).wrapping_offset((i) as isize))).resource_type;
                ((*((*(prepare_args)).in_map_entries).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize))).sync_id = ((*(io_cfg_ptr).wrapping_offset((i) as isize))).fence;
                { let __lp = ((&raw mut (*(prepare_args)).num_in_map_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                ((*((*(prepare_args)).out_map_entries).wrapping_offset((k) as isize))).resource_handle = ((*(io_cfg_ptr).wrapping_offset((i) as isize))).resource_type;
                ((*((*(prepare_args)).out_map_entries).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize))).sync_id = ((*(io_cfg_ptr).wrapping_offset((i) as isize))).fence;
                { let __lp = ((&raw mut (*(prepare_args)).num_out_map_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (1100 as i32), ((b"dir[%d]: %u, fence: %u resource_type %d \0".as_ptr()) as *const u8), i, ((*(io_cfg_ptr).wrapping_offset((i) as isize))).direction, ((*(io_cfg_ptr).wrapping_offset((i) as isize))).fence, ((*(io_cfg_ptr).wrapping_offset((i) as isize))).resource_type);
 };
}
 };
        }
    }
    rc = cam_jpeg_add_command_buffers(packet, prepare_args, ctx_data);
    if cam_presil_mode_enabled() {
        { cam_print_log((3 as i32), (9 as i32), (3 as i32), ((b"cam_jpeg_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (1107 as i32), ((b"Sending relevant buffers for request:%llu to presil\0".as_ptr()) as *const u8), ((*(packet)).header).request_id);
 };
        rc = cam_presil_send_buffers_from_packet(packet, (*(hw_mgr)).iommu_hdl, (*(hw_mgr)).cdm_iommu_hdl);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (1112 as i32), ((b"Error sending buffers for request:%llu to presil\0".as_ptr()) as *const u8), ((*(packet)).header).request_id);
 };
            return rc;
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (1118 as i32), ((b"will wait on input sync sync_id %d\0".as_ptr()) as *const u8), ((*((*(prepare_args)).in_map_entries).wrapping_offset(((0 as i32)) as isize))).sync_id);
 };
}
 };
    return rc;
}

// source line 1123
unsafe extern "C" fn cam_jpeg_mgr_stop_deinit_dev(mut hw_mgr: *mut cam_jpeg_hw_mgr, mut p_cfg_req: *mut cam_jpeg_hw_cfg_req, mut dev_type: u32) {
    let mut rc: i32 = (0 as i32);
    let mut irq_cb: cam_jpeg_set_irq_cb = core::mem::zeroed::<cam_jpeg_set_irq_cb>();
    (irq_cb).jpeg_hw_mgr_cb = Some(cam_jpeg_hw_mgr_sched_bottom_half);
    ((irq_cb).irq_cb_data).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((irq_cb).irq_cb_data).jpeg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_request_data);
    (irq_cb).b_set_cb = (0 as u32);
    if (((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).is_some() {
        rc = ((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).unwrap_unchecked())((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (((1 as i32)) as u32), (((((&raw mut (irq_cb))) as *mut cam_jpeg_set_irq_cb)) as *mut core::ffi::c_void), (((32u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_stop_deinit_dev\0".as_ptr()) as *const u8), (1140 as i32), ((b"SET_IRQ_CB fail %d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_stop_deinit_dev\0".as_ptr()) as *const u8), (1142 as i32), ((b"process_cmd null %d\0".as_ptr()) as *const u8), dev_type);
 };
    }
    if (((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).stop).is_some() {
        rc = ((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).stop).unwrap_unchecked())((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_stop_deinit_dev\0".as_ptr()) as *const u8), (1150 as i32), ((b"stop fail %d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_stop_deinit_dev\0".as_ptr()) as *const u8), (1152 as i32), ((b"op stop null %d\0".as_ptr()) as *const u8), dev_type);
 };
    }
    if (((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).deinit).is_some() {
        rc = ((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).deinit).unwrap_unchecked())((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_stop_deinit_dev\0".as_ptr()) as *const u8), (1161 as i32), ((b"Failed to Deinit %d HW %d\0".as_ptr()) as *const u8), dev_type, rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_stop_deinit_dev\0".as_ptr()) as *const u8), (1163 as i32), ((b"op deinit null %d\0".as_ptr()) as *const u8), dev_type);
 };
    }
    (*((((((((&raw mut (*(hw_mgr)).device_in_use)) as *mut [u32; 1])).wrapping_offset((dev_type) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    (*((((((((&raw mut (*(hw_mgr)).dev_hw_cfg_args)) as *mut [*mut cam_jpeg_hw_cfg_req; 1])).wrapping_offset((dev_type) as isize))) as *mut *mut cam_jpeg_hw_cfg_req)).wrapping_offset(((0 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
}

// source line 1170
unsafe extern "C" fn cam_jpeg_mgr_flush(mut hw_mgr_priv: *mut core::ffi::c_void, mut ctx_data: *mut cam_jpeg_hw_ctx_data) -> i32 {
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = ((hw_mgr_priv) as *mut cam_jpeg_hw_mgr);
    let mut dev_type: u32 = 0 as u32;
    let mut p_cfg_req: *mut cam_jpeg_hw_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    let mut cfg_req: *mut cam_jpeg_hw_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    let mut req_temp: *mut cam_jpeg_hw_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_flush\0".as_ptr()) as *const u8), (1178 as i32), ((b"E: JPEG flush ctx\0".as_ptr()) as *const u8));
 };
}
 };
    if (((!(!(hw_mgr).is_null()))) || ((!(!(ctx_data).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_flush\0".as_ptr()) as *const u8), (1181 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    dev_type = ((*(ctx_data)).jpeg_dev_acquire_info).dev_type;
    p_cfg_req = (*((((((((&raw mut (*(hw_mgr)).dev_hw_cfg_args)) as *mut [*mut cam_jpeg_hw_cfg_req; 1])).wrapping_offset((dev_type) as isize))) as *mut *mut cam_jpeg_hw_cfg_req)).wrapping_offset(((0 as i32)) as isize));
    if (((((*((((((((&raw mut (*(hw_mgr)).device_in_use)) as *mut [u32; 1])).wrapping_offset((dev_type) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32)))) && (((p_cfg_req) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req))))) {
        if ((((((*(p_cfg_req)).hw_cfg_args).ctxt_to_hw_map) as *mut cam_jpeg_hw_ctx_data)) == (ctx_data)) {
            cam_jpeg_mgr_stop_deinit_dev(hw_mgr, p_cfg_req, dev_type);
            list_del_init((((&raw mut (*(p_cfg_req)).list)) as *mut list_head));
            cam_jpeg_mgr_move_req_to_free_list(p_cfg_req);
        }
    }
    {
        { { let __v: *mut cam_jpeg_hw_cfg_req = { {
}
((((((((*((((&raw mut (*(hw_mgr)).hw_config_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_jpeg_hw_cfg_req) }; cfg_req = __v; __v }; { let __v: *mut cam_jpeg_hw_cfg_req = { {
}
(((((((((*(cfg_req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_jpeg_hw_cfg_req) }; req_temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_jpeg_hw_cfg_req = req_temp; cfg_req = __v; __v }; { let __v: *mut cam_jpeg_hw_cfg_req = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_jpeg_hw_cfg_req) }; req_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(cfg_req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hw_mgr)).hw_config_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((*(cfg_req)).hw_cfg_args).ctxt_to_hw_map) as *mut cam_jpeg_hw_ctx_data)) != (ctx_data)) {
                continue '__kf_loop_1;
            }
            list_del_init((((&raw mut (*(cfg_req)).list)) as *mut list_head));
            cam_jpeg_mgr_move_req_to_free_list(cfg_req);
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_flush\0".as_ptr()) as *const u8), (1210 as i32), ((b"X: JPEG flush ctx\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 1215
unsafe extern "C" fn cam_jpeg_mgr_flush_req(mut hw_mgr_priv: *mut core::ffi::c_void, mut ctx_data: *mut cam_jpeg_hw_ctx_data, mut flush_args: *mut cam_hw_flush_args) -> i32 {
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = ((hw_mgr_priv) as *mut cam_jpeg_hw_mgr);
    let mut cfg_req: *mut cam_jpeg_hw_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    let mut req_temp: *mut cam_jpeg_hw_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    let mut jpeg_req: *mut cam_jpeg_request_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_request_data);
    let mut request_id: u64 = (0 as u64);
    let mut dev_type: u32 = 0 as u32;
    let mut p_cfg_req: *mut cam_jpeg_hw_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    let mut b_req_found: bool = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_flush_req\0".as_ptr()) as *const u8), (1228 as i32), ((b"E: JPEG flush req\0".as_ptr()) as *const u8));
 };
}
 };
    if (((((!(!(hw_mgr).is_null()))) || ((!(!(ctx_data).is_null()))))) || ((!(!(flush_args).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_flush_req\0".as_ptr()) as *const u8), (1231 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(flush_args)).num_req_pending) != 0 {
        return (0 as i32);
    }
    jpeg_req = (((*((*(flush_args)).flush_req_active).wrapping_offset(((0 as i32)) as isize))) as *mut cam_jpeg_request_data);
    if (!(!(jpeg_req).is_null())) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_flush_req\0".as_ptr()) as *const u8), (1240 as i32), ((b"Request data is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    request_id = (*(jpeg_req)).request_id;
    if (!(((*(flush_args)).num_req_active) != 0)) {
        return (0 as i32);
    }
    if ((request_id) <= ((0 as u64))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_flush_req\0".as_ptr()) as *const u8), (1250 as i32), ((b"Invalid red id %ld\0".as_ptr()) as *const u8), request_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    dev_type = ((*(ctx_data)).jpeg_dev_acquire_info).dev_type;
    p_cfg_req = (*((((((((&raw mut (*(hw_mgr)).dev_hw_cfg_args)) as *mut [*mut cam_jpeg_hw_cfg_req; 1])).wrapping_offset((dev_type) as isize))) as *mut *mut cam_jpeg_hw_cfg_req)).wrapping_offset(((0 as i32)) as isize));
    if (((((*((((((((&raw mut (*(hw_mgr)).device_in_use)) as *mut [u32; 1])).wrapping_offset((dev_type) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32)))) && (((p_cfg_req) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req))))) {
        if ((((((((*(p_cfg_req)).hw_cfg_args).ctxt_to_hw_map) as *mut cam_jpeg_hw_ctx_data)) == (ctx_data))) && ((((*(p_cfg_req)).req_id) == (request_id)))) {
            cam_jpeg_mgr_stop_deinit_dev(hw_mgr, p_cfg_req, dev_type);
            list_del_init((((&raw mut (*(p_cfg_req)).list)) as *mut list_head));
            cam_jpeg_mgr_move_req_to_free_list(p_cfg_req);
            b_req_found = ((1 as i32)) != 0;
        }
    }
    {
        { { let __v: *mut cam_jpeg_hw_cfg_req = { {
}
((((((((*((((&raw mut (*(hw_mgr)).hw_config_req_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_jpeg_hw_cfg_req) }; cfg_req = __v; __v }; { let __v: *mut cam_jpeg_hw_cfg_req = { {
}
(((((((((*(cfg_req)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_jpeg_hw_cfg_req) }; req_temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_jpeg_hw_cfg_req = req_temp; cfg_req = __v; __v }; { let __v: *mut cam_jpeg_hw_cfg_req = { {
}
(((((((((*(req_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_jpeg_hw_cfg_req) }; req_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(cfg_req)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hw_mgr)).hw_config_req_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((*(cfg_req)).hw_cfg_args).ctxt_to_hw_map) as *mut cam_jpeg_hw_ctx_data)) != (ctx_data)) {
                continue '__kf_loop_1;
            }
            if (((*(cfg_req)).req_id) != (request_id)) {
                continue '__kf_loop_1;
            }
            list_del_init((((&raw mut (*(cfg_req)).list)) as *mut list_head));
            cam_jpeg_mgr_move_req_to_free_list(cfg_req);
            b_req_found = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
    }
    if (!(b_req_found)) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_flush_req\0".as_ptr()) as *const u8), (1286 as i32), ((b"req not found %ld\0".as_ptr()) as *const u8), request_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_flush_req\0".as_ptr()) as *const u8), (1290 as i32), ((b"X: JPEG flush req\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 1294
unsafe extern "C" fn cam_jpeg_mgr_hw_flush(mut hw_mgr_priv: *mut core::ffi::c_void, mut flush_hw_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut flush_args: *mut cam_hw_flush_args = ((flush_hw_args) as *mut cam_hw_flush_args);
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = ((hw_mgr_priv) as *mut cam_jpeg_hw_mgr);
    let mut ctx_data: *mut cam_jpeg_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
    if (((((!(!(hw_mgr).is_null()))) || ((!(!(flush_args).is_null()))))) || ((!(!((*(flush_args)).ctxt_to_hw_map).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_hw_flush\0".as_ptr()) as *const u8), (1302 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    ctx_data = (((*(flush_args)).ctxt_to_hw_map) as *mut cam_jpeg_hw_ctx_data);
    if (!((*(ctx_data)).in_use)) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_hw_flush\0".as_ptr()) as *const u8), (1309 as i32), ((b"ctx is not in use\0".as_ptr()) as *const u8));
 };
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(flush_args)).flush_type) >= ((((2 as i32)) as u32)))) || ((((*(flush_args)).flush_type) < ((0 as u32))))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_hw_flush\0".as_ptr()) as *const u8), (1317 as i32), ((b"Invalid flush type: %d\0".as_ptr()) as *const u8), (*(flush_args)).flush_type);
 };
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(flush_args)).flush_type) as i128) {
        1 => '__kf_sw_1: {
            rc = cam_jpeg_mgr_flush(hw_mgr_priv, ctx_data);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_hw_flush\0".as_ptr()) as *const u8), (1326 as i32), ((b"Flush failed %d\0".as_ptr()) as *const u8), rc);
 };
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            rc = cam_jpeg_mgr_flush_req(hw_mgr_priv, ctx_data, flush_args);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_hw_flush\0".as_ptr()) as *const u8), (1333 as i32), ((b"Invalid flush type: %d\0".as_ptr()) as *const u8), (*(flush_args)).flush_type);
 };
            mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        },
    }
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
}

// source line 1343
unsafe extern "C" fn cam_jpeg_mgr_hw_stop(mut hw_mgr_priv: *mut core::ffi::c_void, mut stop_hw_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut stop_args: *mut cam_hw_stop_args = ((stop_hw_args) as *mut cam_hw_stop_args);
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = ((hw_mgr_priv) as *mut cam_jpeg_hw_mgr);
    let mut ctx_data: *mut cam_jpeg_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
    if (((((!(!(hw_mgr).is_null()))) || ((!(!(stop_args).is_null()))))) || ((!(!((*(stop_args)).ctxt_to_hw_map).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_hw_stop\0".as_ptr()) as *const u8), (1352 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    ctx_data = (((*(stop_args)).ctxt_to_hw_map) as *mut cam_jpeg_hw_ctx_data);
    if (!((*(ctx_data)).in_use)) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_hw_stop\0".as_ptr()) as *const u8), (1359 as i32), ((b"ctx is not in use\0".as_ptr()) as *const u8));
 };
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_jpeg_mgr_flush(hw_mgr_priv, ctx_data);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_hw_stop\0".as_ptr()) as *const u8), (1366 as i32), ((b"flush failed %d\0".as_ptr()) as *const u8), rc);
 };
    }
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
}

// source line 1373
unsafe extern "C" fn cam_jpeg_mgr_release_hw(mut hw_mgr_priv: *mut core::ffi::c_void, mut release_hw_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut release_hw: *mut cam_hw_release_args = ((release_hw_args) as *mut cam_hw_release_args);
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = ((hw_mgr_priv) as *mut cam_jpeg_hw_mgr);
    let mut ctx_data: *mut cam_jpeg_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
    let mut dev_type: u32 = 0 as u32;
    if (((((!(!(hw_mgr).is_null()))) || ((!(!(release_hw).is_null()))))) || ((!(!((*(release_hw)).ctxt_to_hw_map).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_release_hw\0".as_ptr()) as *const u8), (1382 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    ctx_data = (((*(release_hw)).ctxt_to_hw_map) as *mut cam_jpeg_hw_ctx_data);
    if (!((*(ctx_data)).in_use)) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_release_hw\0".as_ptr()) as *const u8), (1389 as i32), ((b"ctx is not in use\0".as_ptr()) as *const u8));
 };
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    dev_type = ((*(ctx_data)).jpeg_dev_acquire_info).dev_type;
    if ((((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).ref_cnt) == ((0 as i32))) {
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_release_hw\0".as_ptr()) as *const u8), (1397 as i32), ((b"Error Unbalanced deinit\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut ((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).ref_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (!((((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).ref_cnt) != 0)) {
        if (cam_cdm_stream_off(((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).cdm_handle)) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_release_hw\0".as_ptr()) as *const u8), (1406 as i32), ((b"CDM stream off failed %d\0".as_ptr()) as *const u8), ((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).cdm_handle);
 };
        }
        cam_cdm_release(((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).cdm_handle);
    }
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    rc = cam_jpeg_mgr_release_ctx(hw_mgr, ctx_data);
    if (rc) != 0 {
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_release_hw\0".as_ptr()) as *const u8), (1417 as i32), ((b"JPEG release ctx failed\0".as_ptr()) as *const u8));
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx_data)).cdm_cmd) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx_data)).cdm_cmd) as *const core::ffi::c_void)); } });
        (*(ctx_data)).cdm_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_request);
        return ((22 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx_data)).cdm_cmd) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx_data)).cdm_cmd) as *const core::ffi::c_void)); } });
    (*(ctx_data)).cdm_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_bl_request);
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_release_hw\0".as_ptr()) as *const u8), (1426 as i32), ((b"handle %llu\0".as_ptr()) as *const u8), ctx_data);
 };
}
 };
    return rc;
}

// source line 1431
unsafe extern "C" fn cam_jpeg_mgr_acquire_hw(mut hw_mgr_priv: *mut core::ffi::c_void, mut acquire_hw_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx_id: i32 = 0 as i32;
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_mgr);
    let mut ctx_data: *mut cam_jpeg_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
    let mut args: *mut cam_hw_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_acquire_args);
    let mut jpeg_dev_acquire_info: cam_jpeg_acquire_dev_info = core::mem::zeroed::<cam_jpeg_acquire_dev_info>();
    let mut cdm_acquire: cam_cdm_acquire_data = core::mem::zeroed::<cam_cdm_acquire_data>();
    let mut dev_type: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_jpeg_release_ctx: {
        '__lbl_acq_cdm_hdl_failed: {
            '__lbl_start_cdm_hdl_failed: {
                '__lbl_copy_to_user_failed: {
                    rc = (0 as i32);
                    ctx_id = (0 as i32);
                    hw_mgr = ((hw_mgr_priv) as *mut cam_jpeg_hw_mgr);
                    ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
                    args = ((acquire_hw_args) as *mut cam_hw_acquire_args);
                    if (((!(!(hw_mgr_priv).is_null()))) || ((!(!(acquire_hw_args).is_null())))) {
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_acquire_hw\0".as_ptr()) as *const u8), (1444 as i32), ((b"Invalid params: %pK %pK\0".as_ptr()) as *const u8), hw_mgr_priv, acquire_hw_args);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (((*(args)).num_acq) > ((((1 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_acquire_hw\0".as_ptr()) as *const u8), (1451 as i32), ((b"number of resources are wrong: %u\0".as_ptr()) as *const u8), (*(args)).num_acq);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (copy_from_user((((((&raw mut (jpeg_dev_acquire_info))) as *mut cam_jpeg_acquire_dev_info)) as *mut core::ffi::c_void), (((((*(args)).acquire_info) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (40u64))) != 0 {
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_acquire_hw\0".as_ptr()) as *const u8), (1458 as i32), ((b"copy failed\0".as_ptr()) as *const u8));
 };
                        return ((14 as i32)).wrapping_neg();
                    }
                    mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                    ctx_id = cam_jpeg_mgr_get_free_ctx(hw_mgr);
                    if ((ctx_id) >= ((64 as i32))) {
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_acquire_hw\0".as_ptr()) as *const u8), (1465 as i32), ((b"No free ctx space in hw_mgr\0".as_ptr()) as *const u8));
 };
                        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                        return ((14 as i32)).wrapping_neg();
                    }
                    ctx_data = (((((((&raw mut (*(hw_mgr)).ctx_data)) as *mut cam_jpeg_hw_ctx_data)).wrapping_offset((ctx_id) as isize))) as *mut cam_jpeg_hw_ctx_data);
                    (*(ctx_data)).cdm_cmd = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((528 as u64), (3264 as u32), ((b"cam_jpeg_mgr_acquire_hw\0".as_ptr()) as *const u8), (1475 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((528 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((528 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cdm_bl_request);
                    if (!(!((*(ctx_data)).cdm_cmd).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_jpeg_release_ctx;
                    }
                    mutex_lock((((&raw mut (*(ctx_data)).ctx_mutex)) as *mut mutex));
                    (*(ctx_data)).jpeg_dev_acquire_info = jpeg_dev_acquire_info;
                    mutex_unlock((((&raw mut (*(ctx_data)).ctx_mutex)) as *mut mutex));
                    if ((((*(ctx_data)).jpeg_dev_acquire_info).dev_type) >= ((((2 as i32)) as u32))) {
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_acq_cdm_hdl_failed;
                    }
                    dev_type = ((*(ctx_data)).jpeg_dev_acquire_info).dev_type;
                    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_acquire_hw\0".as_ptr()) as *const u8), (1492 as i32), ((b"ctx_id: %u, dev_type: %u\0".as_ptr()) as *const u8), ctx_id, dev_type);
 };
}
 };
                    if (!((((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).ref_cnt) != 0)) {
                        if ((dev_type) == ((0 as u32))) {
                            memcpy((((((&raw mut (cdm_acquire).identifier)) as *mut u8)) as *mut core::ffi::c_void), ((b"jpegenc\0".as_ptr()) as *const core::ffi::c_void), (8u64));
                        } else {
                            memcpy((((((&raw mut (cdm_acquire).identifier)) as *mut u8)) as *mut core::ffi::c_void), ((b"jpegdma\0".as_ptr()) as *const core::ffi::c_void), (8u64));
                        }
                        (cdm_acquire).cell_index = (0 as u32);
                        (cdm_acquire).handle = (0 as u32);
                        (cdm_acquire).userdata = ((ctx_data) as *mut core::ffi::c_void);
                        if !((*((((((((&raw mut (*(hw_mgr)).cdm_reg_map)) as *mut [*mut cam_soc_reg_map; 1])).wrapping_offset((dev_type) as isize))) as *mut *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).is_null() {
                            (*((((&raw mut (cdm_acquire).base_array)) as *mut *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize)) = (*((((((((&raw mut (*(hw_mgr)).cdm_reg_map)) as *mut [*mut cam_soc_reg_map; 1])).wrapping_offset((dev_type) as isize))) as *mut *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize));
                        }
                        (cdm_acquire).base_array_cnt = (((1 as i32)) as u32);
                        (cdm_acquire).id = (0 as u32);
                        (cdm_acquire).cam_cdm_callback = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, u32, *mut core::ffi::c_void)>::None);
                        (cdm_acquire).priority = (0 as u32);
                        rc = cam_cdm_acquire((((&raw mut (cdm_acquire))) as *mut cam_cdm_acquire_data));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_acquire_hw\0".as_ptr()) as *const u8), (1517 as i32), ((b"Failed to acquire the CDM HW %d\0".as_ptr()) as *const u8), rc);
 };
                            rc = ((14 as i32)).wrapping_neg();
                            break '__lbl_acq_cdm_hdl_failed;
                        }
                        ((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).cdm_handle = (cdm_acquire).handle;
                        ((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).cdm_ops = (cdm_acquire).ops;
                        { let __lp = ((&raw mut ((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).ref_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    } else {
                        { let __lp = ((&raw mut ((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).ref_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    if ((((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).ref_cnt) == ((1 as i32))) {
                        if (cam_cdm_stream_on(((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).cdm_handle)) != 0 {
                            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_acquire_hw\0".as_ptr()) as *const u8), (1532 as i32), ((b"Can not start cdm (%d)!\0".as_ptr()) as *const u8), ((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).cdm_handle);
 };
                            rc = ((14 as i32)).wrapping_neg();
                            break '__lbl_start_cdm_hdl_failed;
                        }
                    }
                    mutex_lock((((&raw mut (*(ctx_data)).ctx_mutex)) as *mut mutex));
                    (*(ctx_data)).context_priv = (*(args)).context_data;
                    (*(args)).ctxt_to_hw_map = (((((((((&raw mut (*(hw_mgr)).ctx_data)) as *mut cam_jpeg_hw_ctx_data)).wrapping_offset((ctx_id) as isize))) as *mut cam_jpeg_hw_ctx_data)) as *mut core::ffi::c_void);
                    mutex_unlock((((&raw mut (*(ctx_data)).ctx_mutex)) as *mut mutex));
                    ((*((((&raw mut (*(hw_mgr)).ctx_data)) as *mut cam_jpeg_hw_ctx_data)).wrapping_offset((ctx_id) as isize))).ctxt_event_cb = (*(args)).event_cb;
                    ((*((((&raw mut (*(hw_mgr)).ctx_data)) as *mut cam_jpeg_hw_ctx_data)).wrapping_offset((ctx_id) as isize))).mini_dump_cb = (*(args)).mini_dump_cb;
                    if (copy_to_user((((*(args)).acquire_info) as *mut core::ffi::c_void), (((((&raw mut (jpeg_dev_acquire_info))) as *mut cam_jpeg_acquire_dev_info)) as *const core::ffi::c_void), (40u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                        break '__lbl_copy_to_user_failed;
                    }
                    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_acquire_hw\0".as_ptr()) as *const u8), (1555 as i32), ((b"success ctx_data= %pK\0".as_ptr()) as *const u8), ctx_data);
 };
}
 };
                    return rc;
                } // label: copy_to_user_failed
                if ((((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).ref_cnt) == ((1 as i32))) {
                    cam_cdm_stream_off(((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).cdm_handle);
                }
            } // label: start_cdm_hdl_failed
            if ((((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).ref_cnt) == ((1 as i32))) {
                cam_cdm_release(((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).cdm_handle);
            }
            { let __lp = ((&raw mut ((*((((((((&raw mut (*(hw_mgr)).cdm_info)) as *mut [cam_jpeg_hw_cdm_info_t; 1])).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_cdm_info_t)).wrapping_offset(((0 as i32)) as isize))).ref_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        } // label: acq_cdm_hdl_failed
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx_data)).cdm_cmd) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx_data)).cdm_cmd) as *const core::ffi::c_void)); } });
    } // label: jpeg_release_ctx
    cam_jpeg_mgr_release_ctx(hw_mgr, ctx_data);
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1575
unsafe extern "C" fn cam_jpeg_mgr_get_hw_caps(mut hw_mgr_priv: *mut core::ffi::c_void, mut hw_caps_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_mgr);
    let mut query_cap: *mut cam_query_cap_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_query_cap_cmd);
    '__lbl_copy_error: {
        hw_mgr = ((hw_mgr_priv) as *mut cam_jpeg_hw_mgr);
        query_cap = ((hw_caps_args) as *mut cam_query_cap_cmd);
        if (((!(!(hw_mgr_priv).is_null()))) || ((!(!(hw_caps_args).is_null())))) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_get_hw_caps\0".as_ptr()) as *const u8), (1583 as i32), ((b"Invalid params: %pK %pK\0".as_ptr()) as *const u8), hw_mgr_priv, hw_caps_args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((72u64)) != ((((*(query_cap)).size) as u64))) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_get_hw_caps\0".as_ptr()) as *const u8), (1590 as i32), ((b"Input query cap size:%u does not match expected query cap size: %u\0".as_ptr()) as *const u8), (*(query_cap)).size, (72u64));
 };
            return ((14 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        if (copy_to_user({ (1 as i32);
(((*(query_cap)).caps_handle) as *mut core::ffi::c_void) }, (((((&raw mut (g_jpeg_hw_mgr).jpeg_caps)) as *mut cam_jpeg_query_cap_cmd)) as *const core::ffi::c_void), (72u64))) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_get_hw_caps\0".as_ptr()) as *const u8), (1599 as i32), ((b"copy_to_user failed\0".as_ptr()) as *const u8));
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_copy_error;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_get_hw_caps\0".as_ptr()) as *const u8), (1603 as i32), ((b"Success\0".as_ptr()) as *const u8));
 };
}
 };
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        return (0 as i32);
    } // label: copy_error
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1613
unsafe extern "C" fn cam_req_mgr_process_workq_jpeg_command_queue(mut w: *mut work_struct) {
    cam_req_mgr_process_workq(w);
}

// source line 1618
unsafe extern "C" fn cam_req_mgr_process_workq_jpeg_message_queue(mut w: *mut work_struct) {
    cam_req_mgr_process_workq(w);
}

// source line 1623
unsafe extern "C" fn cam_jpeg_setup_workqs() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_work_process_frame_failed: {
        '__lbl_work_process_irq_cb_failed: {
            '__lbl_work_process_frame_data_failed: {
                '__lbl_work_process_irq_cb_data_failed: {
                    rc = cam_req_mgr_workq_create(((b"jpeg_command_queue\0".as_ptr()) as *mut u8), (30 as i32), (((&raw mut (g_jpeg_hw_mgr).work_process_frame)) as *mut *mut cam_req_mgr_core_workq), (0 as u32), (0 as i32), Some(cam_req_mgr_process_workq_jpeg_command_queue));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_setup_workqs\0".as_ptr()) as *const u8), (1634 as i32), ((b"unable to create a worker %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_work_process_frame_failed;
                    }
                    rc = cam_req_mgr_workq_create(((b"jpeg_message_queue\0".as_ptr()) as *mut u8), (30 as i32), (((&raw mut (g_jpeg_hw_mgr).work_process_irq_cb)) as *mut *mut cam_req_mgr_core_workq), (((1 as i32)) as u32), (0 as i32), Some(cam_req_mgr_process_workq_jpeg_message_queue));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_setup_workqs\0".as_ptr()) as *const u8), (1645 as i32), ((b"unable to create a worker %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_work_process_irq_cb_failed;
                    }
                    (g_jpeg_hw_mgr).process_frame_work_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((720 as u64), (3264 as u32), ((b"cam_jpeg_setup_workqs\0".as_ptr()) as *const u8), (1651 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((720 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((720 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_jpeg_process_frame_work_data_t);
                    if (!(!((g_jpeg_hw_mgr).process_frame_work_data).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_work_process_frame_data_failed;
                    }
                    (g_jpeg_hw_mgr).process_irq_cb_work_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((720 as u64), (3264 as u32), ((b"cam_jpeg_setup_workqs\0".as_ptr()) as *const u8), (1659 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((720 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((720 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_jpeg_process_irq_work_data_t);
                    if (!(!((g_jpeg_hw_mgr).process_irq_cb_work_data).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_work_process_irq_cb_data_failed;
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((30 as i32)))) { break '__kf_loop_1; }
                            ((*(((*((g_jpeg_hw_mgr).work_process_irq_cb)).task).pool).wrapping_offset((i) as isize))).payload = (((((((g_jpeg_hw_mgr).process_irq_cb_work_data).wrapping_offset((i) as isize))) as *mut cam_jpeg_process_irq_work_data_t)) as *mut core::ffi::c_void);
                        }
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((30 as i32)))) { break '__kf_loop_2; }
                            ((*(((*((g_jpeg_hw_mgr).work_process_frame)).task).pool).wrapping_offset((i) as isize))).payload = (((((((g_jpeg_hw_mgr).process_frame_work_data).wrapping_offset((i) as isize))) as *mut cam_jpeg_process_frame_work_data_t)) as *mut core::ffi::c_void);
                        }
                    }
                    INIT_LIST_HEAD((((&raw mut (g_jpeg_hw_mgr).hw_config_req_list)) as *mut list_head));
                    INIT_LIST_HEAD((((&raw mut (g_jpeg_hw_mgr).free_req_list)) as *mut list_head));
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((50 as i32)))) { break '__kf_loop_3; }
                            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (g_jpeg_hw_mgr).req_list)) as *mut cam_jpeg_hw_cfg_req)).wrapping_offset((i) as isize))).list)) as *mut list_head));
                            list_add_tail((((&raw mut ((*((((&raw mut (g_jpeg_hw_mgr).req_list)) as *mut cam_jpeg_hw_cfg_req)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (g_jpeg_hw_mgr).free_req_list)) as *mut list_head));
                        }
                    }
                    return rc;
                } // label: work_process_irq_cb_data_failed
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((g_jpeg_hw_mgr).process_frame_work_data) as *const core::ffi::c_void)); } } else { { kvfree((((g_jpeg_hw_mgr).process_frame_work_data) as *const core::ffi::c_void)); } });
            } // label: work_process_frame_data_failed
            cam_req_mgr_workq_destroy((((&raw mut (g_jpeg_hw_mgr).work_process_irq_cb)) as *mut *mut cam_req_mgr_core_workq));
        } // label: work_process_irq_cb_failed
        cam_req_mgr_workq_destroy((((&raw mut (g_jpeg_hw_mgr).work_process_frame)) as *mut *mut cam_req_mgr_core_workq));
    } // label: work_process_frame_failed
    return rc;
    0 as i32
}

// source line 1694
unsafe extern "C" fn cam_jpeg_init_devices(mut of_node: *mut device_node, mut p_num_enc_dev: *mut u32, mut p_num_dma_dev: *mut u32) -> i32 {
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut num_dev: u32 = 0 as u32;
    let mut num_dma_dev: u32 = 0 as u32;
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut child_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut child_pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut child_dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut enc_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut dma_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut enc_soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut dma_soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_num_dev_failed: {
        '__lbl_num_enc_failed: {
            '__lbl_num_dma_failed: {
                '__lbl_compat_hw_name_failed: {
                    name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                    child_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
                    child_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
                    child_dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                    enc_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                    dma_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                    enc_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
                    dma_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
                    if (((!(!(p_num_enc_dev).is_null()))) || ((!(!(p_num_dma_dev).is_null())))) {
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_num_dev_failed;
                    }
                    count = of_property_count_strings(((of_node) as *const device_node), ((b"compat-hw-name\0".as_ptr()) as *const u8));
                    if (!((count) != 0)) {
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_init_devices\0".as_ptr()) as *const u8), (1718 as i32), ((b"no compat hw found in dev tree, count = %d\0".as_ptr()) as *const u8), count);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_num_dev_failed;
                    }
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"num-jpeg-enc\0".as_ptr()) as *const u8), (((&raw mut (num_dev))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_init_devices\0".as_ptr()) as *const u8), (1725 as i32), ((b"read num enc devices failed %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_num_enc_failed;
                    }
                    (*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((0 as i32)) as isize)) = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((8u64)).wrapping_mul(((num_dev) as u64))), (3264 as u32), ((b"cam_jpeg_init_devices\0".as_ptr()) as *const u8), (1729 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((8u64)).wrapping_mul(((num_dev) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((8u64)).wrapping_mul(((num_dev) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut *mut cam_hw_intf);
                    if (!(!((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((0 as i32)) as isize))).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_init_devices\0".as_ptr()) as *const u8), (1732 as i32), ((b"getting number of dma dev nodes failed\0".as_ptr()) as *const u8));
 };
                        break '__lbl_num_enc_failed;
                    }
                    rc = of_property_read_u32(((of_node) as *const device_node), ((b"num-jpeg-dma\0".as_ptr()) as *const u8), (((&raw mut (num_dma_dev))) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_init_devices\0".as_ptr()) as *const u8), (1738 as i32), ((b"get num dma dev nodes failed %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_num_dma_failed;
                    }
                    (*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((1 as i32)) as isize)) = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((8u64)).wrapping_mul(((num_dma_dev) as u64))), (3264 as u32), ((b"cam_jpeg_init_devices\0".as_ptr()) as *const u8), (1743 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((((8u64)).wrapping_mul(((num_dma_dev) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((((8u64)).wrapping_mul(((num_dma_dev) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut *mut cam_hw_intf);
                    if (!(!((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_num_dma_failed;
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (count))) { break '__kf_loop_1; }
                            rc = of_property_read_string_index(((of_node) as *const device_node), ((b"compat-hw-name\0".as_ptr()) as *const u8), i, (((&raw mut (name))) as *mut *const u8));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_init_devices\0".as_ptr()) as *const u8), (1753 as i32), ((b"getting dev object name failed\0".as_ptr()) as *const u8));
 };
                                break '__lbl_compat_hw_name_failed;
                            }
                            child_node = of_find_node_by_name((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), name);
                            if (!(!(child_node).is_null())) {
                                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_init_devices\0".as_ptr()) as *const u8), (1760 as i32), ((b"error! Cannot find node in dtsi %s\0".as_ptr()) as *const u8), name);
 };
                                rc = ((19 as i32)).wrapping_neg();
                                break '__lbl_compat_hw_name_failed;
                            }
                            child_pdev = of_find_device_by_node(child_node);
                            if (!(!(child_pdev).is_null())) {
                                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_init_devices\0".as_ptr()) as *const u8), (1768 as i32), ((b"failed to find device on bus %s\0".as_ptr()) as *const u8), (*(child_node)).name);
 };
                                rc = ((19 as i32)).wrapping_neg();
                                of_node_put(child_node);
                                break '__lbl_compat_hw_name_failed;
                            }
                            child_dev_intf = ((platform_get_drvdata(((child_pdev) as *const platform_device))) as *mut cam_hw_intf);
                            if (!(!(child_dev_intf).is_null())) {
                                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_init_devices\0".as_ptr()) as *const u8), (1777 as i32), ((b"no child device\0".as_ptr()) as *const u8));
 };
                                of_node_put(child_node);
                                rc = ((19 as i32)).wrapping_neg();
                                break '__lbl_compat_hw_name_failed;
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_init_devices\0".as_ptr()) as *const u8), (1785 as i32), ((b"child_intf %pK type %d id %d\0".as_ptr()) as *const u8), child_dev_intf, (*(child_dev_intf)).hw_type, (*(child_dev_intf)).hw_idx);
 };
}
 };
                            if (((((((*(child_dev_intf)).hw_type) == ((0 as u32)))) && ((((*(child_dev_intf)).hw_idx) >= (num_dev))))) || ((((((*(child_dev_intf)).hw_type) == ((((1 as i32)) as u32)))) && ((((*(child_dev_intf)).hw_idx) >= (num_dma_dev)))))) {
                                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_init_devices\0".as_ptr()) as *const u8), (1791 as i32), ((b"index out of range\0".as_ptr()) as *const u8));
 };
                                rc = ((19 as i32)).wrapping_neg();
                                break '__lbl_compat_hw_name_failed;
                            }
                            (*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((*(child_dev_intf)).hw_type) as isize))).wrapping_offset(((*(child_dev_intf)).hw_idx) as isize)) = child_dev_intf;
                            of_node_put(child_node);
                        }
                    }
                    enc_hw = (((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((0 as i32)) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv) as *mut cam_hw_info);
                    enc_soc_info = (((&raw mut (*(enc_hw)).soc_info)) as *mut cam_hw_soc_info);
                    (*((((((((&raw mut (g_jpeg_hw_mgr).cdm_reg_map)) as *mut [*mut cam_soc_reg_map; 1])).wrapping_offset(((0 as i32)) as isize))) as *mut *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize)) = (((((((&raw mut (*(enc_soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_soc_reg_map);
                    dma_hw = (((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((1 as i32)) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv) as *mut cam_hw_info);
                    dma_soc_info = (((&raw mut (*(dma_hw)).soc_info)) as *mut cam_hw_soc_info);
                    (*((((((((&raw mut (g_jpeg_hw_mgr).cdm_reg_map)) as *mut [*mut cam_soc_reg_map; 1])).wrapping_offset(((1 as i32)) as isize))) as *mut *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize)) = (((((((&raw mut (*(dma_soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_soc_reg_map);
                    ((((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((0 as i32)) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).unwrap_unchecked())((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((0 as i32)) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (((3 as i32)) as u32), (((((((((&raw mut (g_jpeg_hw_mgr).num_pid)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
                    rc = ((((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((1 as i32)) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).unwrap_unchecked())((*((*((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((1 as i32)) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (((3 as i32)) as u32), (((((((((&raw mut (g_jpeg_hw_mgr).num_pid)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
                    (*(p_num_enc_dev)) = num_dev;
                    (*(p_num_dma_dev)) = num_dma_dev;
                    return rc;
                } // label: compat_hw_name_failed
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((1 as i32)) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((1 as i32)) as isize))) as *const core::ffi::c_void)); } });
            } // label: num_dma_failed
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((0 as i32)) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((((&raw mut (g_jpeg_hw_mgr).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((0 as i32)) as isize))) as *const core::ffi::c_void)); } });
        } // label: num_enc_failed
    } // label: num_dev_failed
    return rc;
    0 as i32
}

// source line 1839
unsafe extern "C" fn cam_jpeg_mgr_hw_dump(mut hw_mgr_priv: *mut core::ffi::c_void, mut dump_hw_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cur_time: i64 = 0 as i64;
    let mut remain_len: u64 = 0 as u64;
    let mut min_len: u32 = 0 as u32;
    let mut dev_type: u32 = 0 as u32;
    let mut diff: u64 = 0 as u64;
    let mut addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut start: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut cur_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut req_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_mgr);
    let mut dump_args: *mut cam_hw_dump_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_dump_args);
    let mut p_cfg_req: *mut cam_jpeg_hw_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    let mut ctx_data: *mut cam_jpeg_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
    let mut jpeg_dump_args: cam_jpeg_hw_dump_args = core::mem::zeroed::<cam_jpeg_hw_dump_args>();
    let mut hdr: *mut cam_jpeg_hw_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_dump_header);
    '__lbl_hw_dump: {
        if (((!(!(hw_mgr_priv).is_null()))) || ((!(!(dump_hw_args).is_null())))) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_hw_dump\0".as_ptr()) as *const u8), (1860 as i32), ((b"Invalid args %pK %pK\0".as_ptr()) as *const u8), hw_mgr_priv, dump_hw_args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_mgr = ((hw_mgr_priv) as *mut cam_jpeg_hw_mgr);
        dump_args = ((dump_hw_args) as *mut cam_hw_dump_args);
        ctx_data = (((*(dump_args)).ctxt_to_hw_map) as *mut cam_jpeg_hw_ctx_data);
        if (!(!(ctx_data).is_null())) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_hw_dump\0".as_ptr()) as *const u8), (1869 as i32), ((b"Invalid context\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        if (!((*(ctx_data)).in_use)) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_hw_dump\0".as_ptr()) as *const u8), (1876 as i32), ((b"ctx is not in use\0".as_ptr()) as *const u8));
 };
            mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        dev_type = ((*(ctx_data)).jpeg_dev_acquire_info).dev_type;
        if (((((1 as i32)) as u32)) == ((*((((((((&raw mut (*(hw_mgr)).device_in_use)) as *mut [u32; 1])).wrapping_offset((dev_type) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) {
            p_cfg_req = (*((((((((&raw mut (*(hw_mgr)).dev_hw_cfg_args)) as *mut [*mut cam_jpeg_hw_cfg_req; 1])).wrapping_offset((dev_type) as isize))) as *mut *mut cam_jpeg_hw_cfg_req)).wrapping_offset(((0 as i32)) as isize));
            if ((!(p_cfg_req).is_null()) && ((((*(p_cfg_req)).req_id) == ((*(dump_args)).request_id)))) {
                break '__lbl_hw_dump;
            }
        }
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        return (0 as i32);
    } // label: hw_dump
    cur_time = ktime_get();
    diff = ((ktime_us_delta((*(p_cfg_req)).submit_timestamp, cur_time)) as u64);
    cur_ts = ns_to_timespec64(cur_time);
    req_ts = ns_to_timespec64((*(p_cfg_req)).submit_timestamp);
    if ((diff) < ((((100000 as i32)) as u64))) {
        { cam_print_log((3 as i32), (9 as i32), (3 as i32), ((b"cam_jpeg_mgr_hw_dump\0".as_ptr()) as *const u8), (1906 as i32), ((b"No error req %lld req timestamp:[%lld.%06lld] curr timestamp:[%lld.%06lld]\0".as_ptr()) as *const u8), (*(dump_args)).request_id, (req_ts).tv_sec, { let __a: i64 = (req_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (cur_ts).tv_sec, { let __a: i64 = (cur_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        return (0 as i32);
    }
    { cam_print_log((3 as i32), (9 as i32), (3 as i32), ((b"cam_jpeg_mgr_hw_dump\0".as_ptr()) as *const u8), (1917 as i32), ((b"Error req %lld req timestamp:[%lld.%06lld] curr timestamp:[%lld.%06lld]\0".as_ptr()) as *const u8), (*(dump_args)).request_id, (req_ts).tv_sec, { let __a: i64 = (req_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (cur_ts).tv_sec, { let __a: i64 = (cur_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
    rc = cam_mem_get_cpu_buf((((*(dump_args)).buf_handle) as i32), (((&raw mut (jpeg_dump_args).cpu_addr)) as *mut u64), (((&raw mut (jpeg_dump_args).buf_len)) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_hw_dump\0".as_ptr()) as *const u8), (1922 as i32), ((b"Invalid handle %u rc %d\0".as_ptr()) as *const u8), (*(dump_args)).buf_handle, rc);
 };
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        return (rc).wrapping_neg();
    }
    if (((jpeg_dump_args).buf_len) <= ((*(dump_args)).offset)) {
        { cam_print_log((3 as i32), (9 as i32), (2 as i32), ((b"cam_jpeg_mgr_hw_dump\0".as_ptr()) as *const u8), (1929 as i32), ((b"dump offset overshoot len %zu offset %zu\0".as_ptr()) as *const u8), (jpeg_dump_args).buf_len, (*(dump_args)).offset);
 };
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        cam_mem_put_cpu_buf((((*(dump_args)).buf_handle) as i32));
        return ((28 as i32)).wrapping_neg();
    }
    remain_len = (((jpeg_dump_args).buf_len).wrapping_sub((*(dump_args)).offset));
    min_len = (((184 as u64)) as u32);
    if ((remain_len) < (((min_len) as u64))) {
        { cam_print_log((3 as i32), (9 as i32), (2 as i32), ((b"cam_jpeg_mgr_hw_dump\0".as_ptr()) as *const u8), (1940 as i32), ((b"dump buffer exhaust remain %zu min %u\0".as_ptr()) as *const u8), remain_len, min_len);
 };
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        cam_mem_put_cpu_buf((((*(dump_args)).buf_handle) as i32));
        return ((28 as i32)).wrapping_neg();
    }
    dst = ((((jpeg_dump_args).cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
    hdr = ((dst) as *mut cam_jpeg_hw_dump_header);
    scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"JPEG_REQ:\0".as_ptr()) as *const u8));
    (*(hdr)).word_size = (((8u64)) as u32);
    addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
    start = addr;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(dump_args)).request_id;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((req_ts).tv_sec) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (({ let __a: i64 = (req_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((cur_ts).tv_sec) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (({ let __a: i64 = (cur_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    (*(hdr)).size = (((((((*(hdr)).word_size) as i64)).wrapping_mul(((((((addr) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u64>().max(1) as isize))) as i64)))) as u64);
    { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
    (jpeg_dump_args).request_id = (*(dump_args)).request_id;
    (jpeg_dump_args).offset = (*(dump_args)).offset;
    if (((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).is_some() {
        rc = ((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).unwrap_unchecked())((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (((2 as i32)) as u32), (((((&raw mut (jpeg_dump_args))) as *mut cam_jpeg_hw_dump_args)) as *mut core::ffi::c_void), (((32u64)) as u32));
    }
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_mgr_hw_dump\0".as_ptr()) as *const u8), (1972 as i32), ((b"Offset before %u after %u\0".as_ptr()) as *const u8), (*(dump_args)).offset, (jpeg_dump_args).offset);
 };
}
 };
    (*(dump_args)).offset = (jpeg_dump_args).offset;
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    cam_mem_put_cpu_buf((((*(dump_args)).buf_handle) as i32));
    return rc;
    0 as i32
}

// source line 1979
unsafe extern "C" fn cam_jpeg_mgr_dump_pf_data(mut hw_mgr: *mut cam_jpeg_hw_mgr, mut hw_cmd_args: *mut cam_hw_cmd_args) {
    let mut ctx_data: *mut cam_jpeg_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
    let mut packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut jpeg_pid_mid_args: cam_jpeg_match_pid_args = core::mem::zeroed::<cam_jpeg_match_pid_args>();
    let mut pf_args: *mut cam_hw_dump_pf_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_dump_pf_args);
    let mut dev_type: u32 = 0 as u32;
    let mut hw_pid_support: bool = false;
    let mut rc: i32 = 0 as i32;
    let mut req_pf: *mut cam_ctx_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ctx_request);
    '__lbl_iodump: {
        hw_pid_support = ((1 as i32)) != 0;
        rc = (0 as i32);
        ctx_data = (((*(hw_cmd_args)).ctxt_to_hw_map) as *mut cam_jpeg_hw_ctx_data);
        pf_args = (*(((*(hw_cmd_args)).u).pf_cmd_args)).pf_args;
        req_pf = (((*((*(((*(hw_cmd_args)).u).pf_cmd_args)).pf_req_info)).req) as *mut cam_ctx_request);
        packet = (((*(req_pf)).packet) as *mut cam_packet);
        (jpeg_pid_mid_args).fault_mid = (*((*(pf_args)).pf_smmu_info)).mid;
        (jpeg_pid_mid_args).pid = (*((*(pf_args)).pf_smmu_info)).pid;
        dev_type = ((*(ctx_data)).jpeg_dev_acquire_info).dev_type;
        if (!(((*((((&raw mut (*(hw_mgr)).num_pid)) as *mut u32)).wrapping_offset((dev_type) as isize))) != 0)) {
            hw_pid_support = ((0 as i32)) != 0;
            break '__lbl_iodump;
        }
        rc = ((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).unwrap_unchecked())((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (((4 as i32)) as u32), (((((&raw mut (jpeg_pid_mid_args))) as *mut cam_jpeg_match_pid_args)) as *mut core::ffi::c_void), (((16u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_dump_pf_data\0".as_ptr()) as *const u8), (2011 as i32), ((b"CAM_JPEG_CMD_MATCH_PID_MID failed %d\0".as_ptr()) as *const u8), rc);
 };
            return;
        }
        if (!((jpeg_pid_mid_args).pid_match_found)) {
            { cam_print_log((3 as i32), (9 as i32), (3 as i32), ((b"cam_jpeg_mgr_dump_pf_data\0".as_ptr()) as *const u8), (2016 as i32), ((b"This context data is not matched with pf pid and mid\0".as_ptr()) as *const u8));
 };
            return;
        }
        ((*(pf_args)).pf_context_info).resource_type = (jpeg_pid_mid_args).match_res;
    } // label: iodump
    cam_packet_util_dump_io_bufs(packet, (*(hw_mgr)).iommu_hdl, (*(hw_mgr)).iommu_sec_hdl, pf_args, hw_pid_support);
    if ((((dev_type) == ((((1 as i32)) as u32)))) || (((dev_type) == ((0 as u32))))) {
        rc = ((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).unwrap_unchecked())((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((dev_type) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (((8 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_dump_pf_data\0".as_ptr()) as *const u8), (2033 as i32), ((b"Invalid process_cmd ops\0".as_ptr()) as *const u8));
 };
        }
    } else {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_dump_pf_data\0".as_ptr()) as *const u8), (2036 as i32), ((b"Invalid dev_type %d\0".as_ptr()) as *const u8), dev_type);
 };
    }
}

// source line 2040
unsafe extern "C" fn cam_jpeg_mgr_cmd(mut hw_mgr_priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw_cmd_args: *mut cam_hw_cmd_args = ((cmd_args) as *mut cam_hw_cmd_args);
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = ((hw_mgr_priv) as *mut cam_jpeg_hw_mgr);
    if (((!(!(hw_mgr_priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_cmd\0".as_ptr()) as *const u8), (2047 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(hw_cmd_args)).cmd_type) as i128) {
        1 => '__kf_sw_1: {
            cam_jpeg_mgr_dump_pf_data(hw_mgr, hw_cmd_args);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_cmd\0".as_ptr()) as *const u8), (2057 as i32), ((b"Invalid cmd :%d\0".as_ptr()) as *const u8), (*(hw_cmd_args)).cmd_type);
 };
        },
    }
    return rc;
}

// source line 2063
unsafe extern "C" fn cam_jpeg_hw_mgr_mini_dump_cb(mut dst: *mut core::ffi::c_void, mut len: u64, mut priv_data: *mut core::ffi::c_void) -> u64 {
    let mut md_req: *mut cam_jpeg_hw_mini_dump_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_mini_dump_req);
    let mut md: *mut cam_jpeg_hw_mgr_mini_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_mgr_mini_dump);
    let mut ctx_md: *mut cam_jpeg_hw_ctx_mini_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_mini_dump);
    let mut ctx: *mut cam_jpeg_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_ctx_data);
    let mut hw_mgr: *mut cam_jpeg_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_mgr);
    let mut req: *mut cam_jpeg_hw_cfg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_hw_cfg_req);
    let mut hw_dump_args: cam_hw_mini_dump_args = core::mem::zeroed::<cam_hw_mini_dump_args>();
    let mut dev_type: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut dumped_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    '__lbl_end: {
        i = (0 as u32);
        dumped_len = (0 as u64);
        remain_len = len;
        if (((!(!(dst).is_null()))) || (((len) < ((632u64))))) {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_hw_mgr_mini_dump_cb\0".as_ptr()) as *const u8), (2079 as i32), ((b"Invalid params dst %pk len %lu\0".as_ptr()) as *const u8), dst, len);
 };
            return (0 as u64);
        }
        md = ((dst) as *mut cam_jpeg_hw_mgr_mini_dump);
        (*(md)).num_context = (0 as u32);
        hw_mgr = (((&raw mut (g_jpeg_hw_mgr))) as *mut cam_jpeg_hw_mgr);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                if (((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((i) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).is_some() {
                    ((((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((i) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_ops).process_cmd).unwrap_unchecked())((*((*((*((((&raw mut (*(hw_mgr)).devices)) as *mut *mut *mut cam_hw_intf)).wrapping_offset((i) as isize))).wrapping_offset(((0 as i32)) as isize)))).hw_priv, (((5 as i32)) as u32), (((((((((&raw mut (*(md)).core)) as *mut cam_jpeg_mini_dump_core_info)).wrapping_offset((i) as isize))) as *mut cam_jpeg_mini_dump_core_info)) as *mut core::ffi::c_void), (((32u64)) as u32));
                }
            }
        }
        { let __old = dumped_len; let __nv = __old.wrapping_add((632u64)); dumped_len = __nv; __nv };
        remain_len = ((len).wrapping_sub(dumped_len));
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((64 as i32)) as u32)))) { break '__kf_loop_2; }
                ctx = (((((((&raw mut (*(hw_mgr)).ctx_data)) as *mut cam_jpeg_hw_ctx_data)).wrapping_offset((i) as isize))) as *mut cam_jpeg_hw_ctx_data);
                if (!((*(ctx)).in_use)) {
                    continue '__kf_loop_2;
                }
                if ((remain_len) < ((144u64))) {
                    break '__lbl_end;
                }
                { let __lp = ((&raw mut (*(md)).num_context)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                ctx_md = (((((dst) as *mut u8)).wrapping_offset((dumped_len) as isize)) as *mut cam_jpeg_hw_ctx_mini_dump);
                (*((((&raw mut (*(md)).ctx)) as *mut *mut cam_jpeg_hw_ctx_mini_dump)).wrapping_offset((i) as isize)) = ctx_md;
                (*(ctx_md)).in_use = (*(ctx)).in_use;
                memcpy((((((&raw mut (*(ctx_md)).acquire_info)) as *mut cam_jpeg_acquire_dev_info)) as *mut core::ffi::c_void), (((((&raw mut (*(ctx)).jpeg_dev_acquire_info)) as *mut cam_jpeg_acquire_dev_info)) as *const core::ffi::c_void), (40u64));
                dev_type = ((*(ctx)).jpeg_dev_acquire_info).dev_type;
                req = (*((((((((&raw mut (*(hw_mgr)).dev_hw_cfg_args)) as *mut [*mut cam_jpeg_hw_cfg_req; 1])).wrapping_offset((dev_type) as isize))) as *mut *mut cam_jpeg_hw_cfg_req)).wrapping_offset(((0 as i32)) as isize));
                if !(req).is_null() {
                    md_req = (((((((&raw mut (*(md)).cfg_req)) as *mut cam_jpeg_hw_mini_dump_req)).wrapping_offset((dev_type) as isize))) as *mut cam_jpeg_hw_mini_dump_req);
                    memcpy((((((&raw mut (*(md_req)).submit_timestamp)) as *mut i64)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).submit_timestamp)) as *mut i64)) as *const core::ffi::c_void), (8u64));
                    (*(md_req)).req_id = (*(req)).req_id;
                    (*(md_req)).dev_type = (*(req)).dev_type;
                    (*(md_req)).num_hw_entry_processed = (*(req)).num_hw_entry_processed;
                }
                (hw_dump_args).len = remain_len;
                (hw_dump_args).bytes_written = (0 as u64);
                (hw_dump_args).start_addr = (((((dst) as *mut u8)).wrapping_offset((dumped_len) as isize)) as *mut core::ffi::c_void);
                (((*(hw_mgr)).mini_dump_cb).unwrap_unchecked())((*(ctx)).context_priv, (((((&raw mut (hw_dump_args))) as *mut cam_hw_mini_dump_args)) as *mut core::ffi::c_void));
                if ((((dumped_len).wrapping_add((hw_dump_args).bytes_written))) >= (len)) {
                    break '__lbl_end;
                }
                { let __old = dumped_len; let __nv = __old.wrapping_add((hw_dump_args).bytes_written); dumped_len = __nv; __nv };
                remain_len = ((len).wrapping_sub(dumped_len));
            }
        }
    } // label: end
    return dumped_len;
    0 as u64
}

// source line 2139
unsafe extern "C" fn cam_jpeg_set_camnoc_misr_test(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    (g_jpeg_hw_mgr).camnoc_misr_test = val;
    return (0 as i32);
}

// source line 2145
unsafe extern "C" fn cam_jpeg_get_camnoc_misr_test(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    (*(val)) = (g_jpeg_hw_mgr).camnoc_misr_test;
    return (0 as i32);
}

// source line 64
unsafe extern "C" fn camnoc_misr_test_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%08llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_jpeg_get_camnoc_misr_test), Some(cam_jpeg_set_camnoc_misr_test), ((b"%08llu\0".as_ptr()) as *const u8));
}

// source line 2153
unsafe extern "C" fn cam_jpeg_set_bug_on_misr(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    (g_jpeg_hw_mgr).bug_on_misr = val;
    return (0 as i32);
}

// source line 2159
unsafe extern "C" fn cam_jpeg_get_bug_on_misr(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    (*(val)) = (g_jpeg_hw_mgr).bug_on_misr;
    return (0 as i32);
}

// source line 66
unsafe extern "C" fn bug_on_misr_mismatch_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%08llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_jpeg_get_bug_on_misr), Some(cam_jpeg_set_bug_on_misr), ((b"%08llu\0".as_ptr()) as *const u8));
}

// source line 2192
unsafe extern "C" fn cam_jpeg_test_irq_line() -> i32 {
    { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_test_irq_line\0".as_ptr()) as *const u8), (2194 as i32), ((b"IRQ line verification disabled!\0".as_ptr()) as *const u8));
 };
    return ((1 as i32)).wrapping_neg();
}

// source line 2209
unsafe extern "C" fn cam_jpeg_test_irq_line_at_probe() -> i32 {
    return (0 as i32);
}

// source line 2216
unsafe extern "C" fn cam_jpeg_set_irq_line_test(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    cam_jpeg_test_irq_line();
    return (0 as i32);
}

// source line 2222
unsafe extern "C" fn cam_jpeg_get_irq_line_test(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    return (0 as i32);
}

// source line 69
unsafe extern "C" fn cam_jpeg_irq_line_test_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%08llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_jpeg_get_irq_line_test), Some(cam_jpeg_set_irq_line_test), ((b"%08llu\0".as_ptr()) as *const u8));
}

// source line 2230
unsafe extern "C" fn cam_jpeg_mgr_create_debugfs_entry() -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    if (!(cam_debugfs_available())) {
        return (0 as i32);
    }
    rc = cam_debugfs_create_subdir(((b"jpeg\0".as_ptr()) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_create_debugfs_entry\0".as_ptr()) as *const u8), (2240 as i32), ((b"DebugFS could not create directory!\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    (g_jpeg_hw_mgr).dentry = dbgfileptr;
    debugfs_create_file_full(((b"camnoc_misr_test\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (g_jpeg_hw_mgr).dentry, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (camnoc_misr_test))) as *const file_operations));
    debugfs_create_file_full(((b"bug_on_misr_mismatch\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (g_jpeg_hw_mgr).dentry, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (bug_on_misr_mismatch))) as *const file_operations));
    debugfs_create_file_full(((b"test_irq_line\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (g_jpeg_hw_mgr).dentry, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_jpeg_irq_line_test))) as *const file_operations));
    return rc;
}

// source line 2258
unsafe extern "C" fn cam_jpeg_mgr_inject_evt(mut hw_mgr_priv: *mut core::ffi::c_void, mut evt_args: *mut core::ffi::c_void) {
    let mut ctx_data: *mut cam_jpeg_hw_ctx_data = ((hw_mgr_priv) as *mut cam_jpeg_hw_ctx_data);
    let mut evt_params: *mut cam_hw_inject_evt_param = ((evt_args) as *mut cam_hw_inject_evt_param);
    if (((!(!(ctx_data).is_null()))) || ((!(!(evt_params).is_null())))) {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_mgr_inject_evt\0".as_ptr()) as *const u8), (2265 as i32), ((b"Invalid parameters ctx data %s event params %s\0".as_ptr()) as *const u8), (if !(ctx_data).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(evt_params).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return;
    }
    memcpy((((((&raw mut (*(ctx_data)).evt_inject_params)) as *mut cam_hw_inject_evt_param)) as *mut core::ffi::c_void), ((evt_params) as *const core::ffi::c_void), (32u64));
    ((*(ctx_data)).evt_inject_params).is_valid = ((1 as i32)) != 0;
}

// source line 2275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_hw_mgr_init(mut of_node: *mut device_node, mut hw_mgr_hdl: *mut u64, mut iommu_hdl: *mut i32, mut mini_dump_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)>) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut num_dev: u32 = 0 as u32;
    let mut num_dma_dev: u32 = 0 as u32;
    let mut hw_mgr_intf: *mut cam_hw_mgr_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_mgr_intf);
    let mut cdm_handles: cam_iommu_handle = core::mem::zeroed::<cam_iommu_handle>();
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_smmu_get_failed: {
        '__lbl_cdm_iommu_failed: {
            hw_mgr_intf = ((hw_mgr_hdl) as *mut cam_hw_mgr_intf);
            if (((!(!(of_node).is_null()))) || ((!(!(hw_mgr_intf).is_null())))) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_hw_mgr_init\0".as_ptr()) as *const u8), (2287 as i32), ((b"Invalid args of_node %pK hw_mgr %pK\0".as_ptr()) as *const u8), of_node, hw_mgr_intf);
 };
                return ((22 as i32)).wrapping_neg();
            }
            memset(((hw_mgr_hdl) as *mut core::ffi::c_void), (0 as i32), (168u64));
            (*(hw_mgr_intf)).hw_mgr_priv = (((((&raw mut (g_jpeg_hw_mgr))) as *mut cam_jpeg_hw_mgr)) as *mut core::ffi::c_void);
            (*(hw_mgr_intf)).hw_get_caps = Some(cam_jpeg_mgr_get_hw_caps);
            (*(hw_mgr_intf)).hw_acquire = Some(cam_jpeg_mgr_acquire_hw);
            (*(hw_mgr_intf)).hw_release = Some(cam_jpeg_mgr_release_hw);
            (*(hw_mgr_intf)).hw_prepare_update = Some(cam_jpeg_mgr_prepare_hw_update);
            (*(hw_mgr_intf)).hw_config = Some(cam_jpeg_mgr_config_hw);
            (*(hw_mgr_intf)).hw_flush = Some(cam_jpeg_mgr_hw_flush);
            (*(hw_mgr_intf)).hw_stop = Some(cam_jpeg_mgr_hw_stop);
            (*(hw_mgr_intf)).hw_cmd = Some(cam_jpeg_mgr_cmd);
            (*(hw_mgr_intf)).hw_dump = Some(cam_jpeg_mgr_hw_dump);
            (*(hw_mgr_intf)).hw_inject_evt = Some(cam_jpeg_mgr_inject_evt);
            {
                __mutex_init((((&raw mut (g_jpeg_hw_mgr).hw_mgr_mutex)) as *mut mutex), ((b"&g_jpeg_hw_mgr.hw_mgr_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            {
                spinlock_check((((&raw mut (g_jpeg_hw_mgr).hw_mgr_lock)) as *mut spinlock));
                (*((((&raw mut (g_jpeg_hw_mgr).hw_mgr_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
                    __mutex_init((((&raw mut ((*((((&raw mut (g_jpeg_hw_mgr).ctx_data)) as *mut cam_jpeg_hw_ctx_data)).wrapping_offset((i) as isize))).ctx_mutex)) as *mut mutex), ((b"&g_jpeg_hw_mgr.ctx_data[i].ctx_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                }
            }
            rc = cam_jpeg_init_devices(of_node, (((&raw mut (num_dev))) as *mut u32), (((&raw mut (num_dma_dev))) as *mut u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_hw_mgr_init\0".as_ptr()) as *const u8), (2312 as i32), ((b"jpeg init devices %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_smmu_get_failed;
            }
            rc = cam_smmu_get_handle(((b"jpeg\0".as_ptr()) as *mut u8), (((&raw mut (g_jpeg_hw_mgr).iommu_hdl)) as *mut i32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_hw_mgr_init\0".as_ptr()) as *const u8), (2318 as i32), ((b"jpeg get iommu handle failed %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_smmu_get_failed;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_hw_mgr_init\0".as_ptr()) as *const u8), (2322 as i32), ((b"mmu handle :%d\0".as_ptr()) as *const u8), (g_jpeg_hw_mgr).iommu_hdl);
 };
}
 };
            rc = cam_cdm_get_iommu_handle(((b"jpegenc\0".as_ptr()) as *mut u8), (((&raw mut (cdm_handles))) as *mut cam_iommu_handle));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_hw_mgr_init\0".as_ptr()) as *const u8), (2326 as i32), ((b"acquire cdm iommu handle Fail  %d\0".as_ptr()) as *const u8), rc);
 };
                (g_jpeg_hw_mgr).cdm_iommu_hdl = ((1 as i32)).wrapping_neg();
                (g_jpeg_hw_mgr).cdm_iommu_hdl_secure = ((1 as i32)).wrapping_neg();
                break '__lbl_cdm_iommu_failed;
            }
            (g_jpeg_hw_mgr).cdm_iommu_hdl = (cdm_handles).non_secure;
            (g_jpeg_hw_mgr).cdm_iommu_hdl_secure = (cdm_handles).secure;
            (((g_jpeg_hw_mgr).jpeg_caps).dev_iommu_handle).non_secure = (g_jpeg_hw_mgr).iommu_hdl;
            (((g_jpeg_hw_mgr).jpeg_caps).dev_iommu_handle).secure = (g_jpeg_hw_mgr).iommu_sec_hdl;
            (((g_jpeg_hw_mgr).jpeg_caps).cdm_iommu_handle).non_secure = (g_jpeg_hw_mgr).cdm_iommu_hdl;
            (((g_jpeg_hw_mgr).jpeg_caps).cdm_iommu_handle).secure = (g_jpeg_hw_mgr).cdm_iommu_hdl_secure;
            ((g_jpeg_hw_mgr).jpeg_caps).num_enc = num_dev;
            ((g_jpeg_hw_mgr).jpeg_caps).num_dma = num_dma_dev;
            (((*((((&raw mut ((g_jpeg_hw_mgr).jpeg_caps).dev_ver)) as *mut cam_jpeg_dev_ver)).wrapping_offset(((0 as i32)) as isize))).hw_ver).major = (((4 as i32)) as u32);
            (((*((((&raw mut ((g_jpeg_hw_mgr).jpeg_caps).dev_ver)) as *mut cam_jpeg_dev_ver)).wrapping_offset(((0 as i32)) as isize))).hw_ver).minor = (((2 as i32)) as u32);
            (((*((((&raw mut ((g_jpeg_hw_mgr).jpeg_caps).dev_ver)) as *mut cam_jpeg_dev_ver)).wrapping_offset(((0 as i32)) as isize))).hw_ver).incr = (0 as u32);
            (((*((((&raw mut ((g_jpeg_hw_mgr).jpeg_caps).dev_ver)) as *mut cam_jpeg_dev_ver)).wrapping_offset(((0 as i32)) as isize))).hw_ver).reserved = (0 as u32);
            (((*((((&raw mut ((g_jpeg_hw_mgr).jpeg_caps).dev_ver)) as *mut cam_jpeg_dev_ver)).wrapping_offset(((1 as i32)) as isize))).hw_ver).major = (((4 as i32)) as u32);
            (((*((((&raw mut ((g_jpeg_hw_mgr).jpeg_caps).dev_ver)) as *mut cam_jpeg_dev_ver)).wrapping_offset(((1 as i32)) as isize))).hw_ver).minor = (((2 as i32)) as u32);
            (((*((((&raw mut ((g_jpeg_hw_mgr).jpeg_caps).dev_ver)) as *mut cam_jpeg_dev_ver)).wrapping_offset(((1 as i32)) as isize))).hw_ver).incr = (0 as u32);
            (((*((((&raw mut ((g_jpeg_hw_mgr).jpeg_caps).dev_ver)) as *mut cam_jpeg_dev_ver)).wrapping_offset(((1 as i32)) as isize))).hw_ver).reserved = (0 as u32);
            (g_jpeg_hw_mgr).mini_dump_cb = mini_dump_cb;
            rc = cam_jpeg_setup_workqs();
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_hw_mgr_init\0".as_ptr()) as *const u8), (2357 as i32), ((b"setup work qs failed  %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_cdm_iommu_failed;
            }
            if !(iommu_hdl).is_null() {
                (*(iommu_hdl)) = (g_jpeg_hw_mgr).iommu_hdl;
            }
            cam_common_register_mini_dump_cb(Some(cam_jpeg_hw_mgr_mini_dump_cb), ((b"CAM_JPEG\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            cam_jpeg_mgr_create_debugfs_entry();
            cam_jpeg_test_irq_line_at_probe();
            return (0 as i32);
        } // label: cdm_iommu_failed
        cam_smmu_destroy_handle((g_jpeg_hw_mgr).iommu_hdl);
        (g_jpeg_hw_mgr).iommu_hdl = (0 as i32);
    } // label: smmu_get_failed
    mutex_destroy((((&raw mut (g_jpeg_hw_mgr).hw_mgr_mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_2; }
            mutex_destroy((((&raw mut ((*((((&raw mut (g_jpeg_hw_mgr).ctx_data)) as *mut cam_jpeg_hw_ctx_data)).wrapping_offset((i) as isize))).ctx_mutex)) as *mut mutex));
        }
    }
    return rc;
    0 as i32
}

