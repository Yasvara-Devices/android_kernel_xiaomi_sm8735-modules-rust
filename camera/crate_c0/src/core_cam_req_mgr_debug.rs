// ===========================================================================
// LAYER 1: Module Core Logic — cam_req_mgr_debug
// Source: qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_debug.c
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
    pub static mut sess_info_buffer: [u8; 256] = [0 as u8; 256];
    pub static mut cam_debug_mgr_delay_detect: i32 = 0 as i32;
    pub static mut boot_stats_info: [u8; 8192] = [0 as u8; 8192];
    pub static mut cam_driver_bind_latency_in_usec: u64 = 0 as u64;
    pub static mut cam_bind_latency_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (cam_bind_latency_list))) as *mut list_head);
__init.prev = (((&raw mut (cam_bind_latency_list))) as *mut list_head);
__init } };
    pub static bubble_recovery: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(bubble_recovery_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
    pub static session_info: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(session_info_open);
__init.read = Some(session_info_read);
__init.write = Some(session_info_write);
__init } };
    pub static cam_boot_debug_info: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(cam_boot_info_read);
__init } };
    pub static mut debugfs_root: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}
use __globals::sess_info_buffer;
use __globals::cam_debug_mgr_delay_detect;
use __globals::boot_stats_info;
use __globals::cam_driver_bind_latency_in_usec;
use __globals::cam_bind_latency_list;
use __globals::bubble_recovery;
use __globals::session_info;
use __globals::cam_boot_debug_info;
use __globals::debugfs_root;

// source line 20
unsafe extern "C" fn cam_req_mgr_debug_set_bubble_recovery(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut core_dev: *mut cam_req_mgr_core_device = ((data) as *mut cam_req_mgr_core_device);
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    let mut rc: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(core_dev)).crm_lock)) as *mut mutex));
    if (!((list_empty((((((&raw mut (*(core_dev)).session_head)) as *mut list_head)) as *const list_head))) != 0)) {
        {
            session = { {
}
((((((((*((((&raw mut (*(core_dev)).session_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_core_session) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_req_mgr_core_session = { {
}
(((((((((*(session)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_core_session) }; session = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(session)).entry)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core_dev)).session_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                (*(session)).force_err_recovery = ((val) as i32);
            }
        }
    }
    mutex_unlock((((&raw mut (*(core_dev)).crm_lock)) as *mut mutex));
    return rc;
}

// source line 40
unsafe extern "C" fn cam_req_mgr_debug_get_bubble_recovery(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut core_dev: *mut cam_req_mgr_core_device = ((data) as *mut cam_req_mgr_core_device);
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    mutex_lock((((&raw mut (*(core_dev)).crm_lock)) as *mut mutex));
    if (!((list_empty((((((&raw mut (*(core_dev)).session_head)) as *mut list_head)) as *const list_head))) != 0)) {
        session = { {
}
((((((((*((((&raw mut (*(core_dev)).session_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_core_session) };
        (*(val)) = (((*(session)).force_err_recovery) as u64);
    }
    mutex_unlock((((&raw mut (*(core_dev)).crm_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 42
unsafe extern "C" fn bubble_recovery_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%lld\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_req_mgr_debug_get_bubble_recovery), Some(cam_req_mgr_debug_set_bubble_recovery), ((b"%lld\n\0".as_ptr()) as *const u8));
}

// source line 61
unsafe extern "C" fn session_info_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (*(inode)).i_private;
    return (0 as i32);
}

// source line 67
unsafe extern "C" fn session_info_read(mut t_file: *mut file, mut t_char: *mut u8, mut t_size_t: u64, mut t_loff_t: *mut i64) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut out_buffer: *mut u8 = (((&raw mut (sess_info_buffer))) as *mut u8);
    let mut line_buffer: [u8; 256] = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut core_dev: *mut cam_req_mgr_core_device = (((*(t_file)).private_data) as *mut cam_req_mgr_core_device);
    let mut session: *mut cam_req_mgr_core_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_core_session);
    memset(((out_buffer) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
    mutex_lock((((&raw mut (*(core_dev)).crm_lock)) as *mut mutex));
    if (!((list_empty((((((&raw mut (*(core_dev)).session_head)) as *mut list_head)) as *const list_head))) != 0)) {
        {
            session = { {
}
((((((((*((((&raw mut (*(core_dev)).session_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_core_session) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_req_mgr_core_session = { {
}
(((((((((*(session)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((40 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_core_session) }; session = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(session)).entry)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core_dev)).session_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                snprintf((((&raw mut (line_buffer))) as *mut u8), (256u64), ((b"session_hdl = %x \tnum_links = %d\n\0".as_ptr()) as *const u8), (*(session)).session_hdl, (*(session)).num_links);
                strlcat(out_buffer, (((((&raw mut (line_buffer))) as *mut u8)) as *const u8), (256u64));
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(session)).num_links))) { break '__kf_loop_2; }
                        snprintf((((&raw mut (line_buffer))) as *mut u8), (256u64), ((b"link_hdl[%d] = 0x%x, num_devs connected = %d\n\0".as_ptr()) as *const u8), i, (*((*((((&raw mut (*(session)).links)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).link_hdl, (*((*((((&raw mut (*(session)).links)) as *mut *mut cam_req_mgr_core_link)).wrapping_offset((i) as isize)))).num_devs);
                        strlcat(out_buffer, (((((&raw mut (line_buffer))) as *mut u8)) as *const u8), (256u64));
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(core_dev)).crm_lock)) as *mut mutex));
    return simple_read_from_buffer(((t_char) as *mut core::ffi::c_void), t_size_t, t_loff_t, ((out_buffer) as *const core::ffi::c_void), strlen(((out_buffer) as *const u8)));
}

// source line 107
unsafe extern "C" fn session_info_write(mut t_file: *mut file, mut t_char: *const u8, mut t_size_t: u64, mut t_loff_t: *mut i64) -> i64 {
    memset((((((&raw mut (sess_info_buffer))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
    return (0 as i64);
}

// source line 121
unsafe extern "C" fn cam_boot_info_read(mut t_file: *mut file, mut t_char: *mut u8, mut t_size_t: u64, mut t_loff_t: *mut i64) -> i64 {
    let mut out_buffer: *mut u8 = (((&raw mut (boot_stats_info))) as *mut u8);
    let mut node: *mut camera_submodule_bind_time_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_submodule_bind_time_node);
    let mut write_len: i32 = (0 as i32);
    memset(((out_buffer) as *mut core::ffi::c_void), (0 as i32), (((8192 as i32)) as u64));
    write_len = scnprintf(out_buffer, (((8192 as i32)) as u64), ((b"\nOverall Camera Driver Bind Latency: %lu usec\n\n---Individual Driver Bind Latency Break-up---\n\0".as_ptr()) as *const u8), cam_driver_bind_latency_in_usec);
    if (!((list_empty((((((&raw mut (cam_bind_latency_list))) as *mut list_head)) as *const list_head))) != 0)) {
        {
            node = { {
}
((((((((*((((&raw mut (cam_bind_latency_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut camera_submodule_bind_time_node) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut camera_submodule_bind_time_node = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut camera_submodule_bind_time_node) }; node = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (cam_bind_latency_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                { let __old = write_len; let __nv = __old.wrapping_add(scnprintf((out_buffer).wrapping_offset((write_len) as isize), (((((8192 as i32)).wrapping_sub(write_len))) as u64), ((b"driver_instance = %s \tbind latency = %lu usec\n\0".as_ptr()) as *const u8), (*(node)).name, (*(node)).bind_time_usec)); write_len = __nv; __nv };
            }
        }
    }
    return simple_read_from_buffer(((t_char) as *mut core::ffi::c_void), t_size_t, t_loff_t, ((out_buffer) as *const core::ffi::c_void), strlen(((out_buffer) as *const u8)));
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_debug_register(mut core_dev: *mut cam_req_mgr_core_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_end: {
        rc = (0 as i32);
        dbgfileptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        if (!(cam_debugfs_available())) {
            return (0 as i32);
        }
        rc = cam_debugfs_create_subdir(((b"req_mgr\0".as_ptr()) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (22 as i32), (1 as i32), ((b"cam_req_mgr_debug_register\0".as_ptr()) as *const u8), (164 as i32), ((b"DebugFS could not create directory!\0".as_ptr()) as *const u8));
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        debugfs_root = dbgfileptr;
        debugfs_create_file_full(((b"sessions_info\0".as_ptr()) as *const u8), (((420 as i32)) as u16), debugfs_root, ((core_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (session_info))) as *const file_operations));
        debugfs_create_file_full(((b"bubble_recovery\0".as_ptr()) as *const u8), (((420 as i32)) as u16), debugfs_root, ((core_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (bubble_recovery))) as *const file_operations));
        debugfs_create_bool(((b"recovery_on_apply_fail\0".as_ptr()) as *const u8), (((420 as i32)) as u16), debugfs_root, (((&raw mut (*(core_dev)).recovery_on_apply_fail)) as *mut bool));
        debugfs_create_bool(((b"disable_sensor_standby\0".as_ptr()) as *const u8), (((420 as i32)) as u16), debugfs_root, (((&raw mut (*(core_dev)).disable_sensor_standby)) as *mut bool));
        debugfs_create_u32(((b"delay_detect_count\0".as_ptr()) as *const u8), (((420 as i32)) as u16), debugfs_root, (((((&raw mut (cam_debug_mgr_delay_detect))) as *mut i32)) as *mut u32));
        debugfs_create_file_full(((b"cam_print_boot_stats\0".as_ptr()) as *const u8), (((420 as i32)) as u16), debugfs_root, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_boot_debug_info))) as *const file_operations));
        debugfs_create_bool(((b"simulate_skip\0".as_ptr()) as *const u8), (((420 as i32)) as u16), debugfs_root, (((&raw mut (*(core_dev)).simulate_skip_frame)) as *mut bool));
    } // label: end
    return rc;
    0 as i32
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_debug_unregister() -> i32 {
    debugfs_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    return (0 as i32);
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_debug_delay_detect() {
    { let __old = cam_debug_mgr_delay_detect; let __nv = __old.wrapping_add((1 as i32)); cam_debug_mgr_delay_detect = __nv; __nv };
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_debug_record_bind_time(mut time_in_usec: u64) {
    cam_driver_bind_latency_in_usec = time_in_usec;
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_debug_bind_latency_cleanup() {
    let mut node: *mut camera_submodule_bind_time_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_submodule_bind_time_node);
    let mut tmp: *mut camera_submodule_bind_time_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut camera_submodule_bind_time_node);
    {
        { { let __v: *mut camera_submodule_bind_time_node = { {
}
((((((((*((((&raw mut (cam_bind_latency_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut camera_submodule_bind_time_node) }; node = __v; __v }; { let __v: *mut camera_submodule_bind_time_node = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut camera_submodule_bind_time_node) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut camera_submodule_bind_time_node = tmp; node = __v; __v }; { let __v: *mut camera_submodule_bind_time_node = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut camera_submodule_bind_time_node) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (cam_bind_latency_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(node)).list)) as *mut list_head));
            kfree((((*(node)).name) as *const core::ffi::c_void));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((node) as *const core::ffi::c_void)); } } else { { kvfree(((node) as *const core::ffi::c_void)); } });
        }
    }
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_debug_record_bind_latency(mut driver_name: *const u8, mut time_in_usec: u64) {
    let mut new_node: *mut camera_submodule_bind_time_node = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (3264 as u32), ((b"cam_req_mgr_debug_record_bind_latency\0".as_ptr()) as *const u8), (219 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut camera_submodule_bind_time_node);
    if (!(!(new_node).is_null())) {
        { cam_print_log((3 as i32), (24 as i32), (2 as i32), ((b"cam_req_mgr_debug_record_bind_latency\0".as_ptr()) as *const u8), (223 as i32), ((b"%s: %u usec: Failed to allocate Bind Time node\0".as_ptr()) as *const u8), driver_name, time_in_usec);
 };
        return;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_req_mgr_debug_record_bind_latency\0".as_ptr()) as *const u8), (226 as i32), ((b"%s: bind latency: %u\0".as_ptr()) as *const u8), driver_name, time_in_usec);
 };
}
 };
    (*(new_node)).name = kstrdup(driver_name, (3264 as u32));
    if (!(!((*(new_node)).name).is_null())) {
        { cam_print_log((3 as i32), (24 as i32), (2 as i32), ((b"cam_req_mgr_debug_record_bind_latency\0".as_ptr()) as *const u8), (230 as i32), ((b"%s: %u usec: Failed to create driver_name\0".as_ptr()) as *const u8), driver_name, time_in_usec);
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((new_node) as *const core::ffi::c_void)); } } else { { kvfree(((new_node) as *const core::ffi::c_void)); } });
        return;
    }
    (*(new_node)).bind_time_usec = ((time_in_usec) as i64);
    list_add_tail((((&raw mut (*(new_node)).list)) as *mut list_head), (((&raw mut (cam_bind_latency_list))) as *mut list_head));
}

