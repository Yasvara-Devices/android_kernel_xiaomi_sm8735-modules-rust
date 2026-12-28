// ===========================================================================
// LAYER 1: Module Core Logic — cam_icp_hw_mgr
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/icp_hw/icp_hw_mgr/cam_icp_hw_mgr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t78_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_camera_c0_t78_trace_cam_icp_fw_dbg"]
    fn trace_cam_icp_fw_dbg(dbg_message: *mut u8, timestamp: u64, dev_name: *mut u8);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut frame_in_process_sem: rw_semaphore = unsafe { { let mut __init: rw_semaphore = core::mem::zeroed();
__init.count.counter = (0 as i64);
__init.owner.counter = (0 as i64);
__init.osq.tail.counter = (0 as i32);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rwsem_waiter);
__init } };
    pub static mut g_icp_hw_mgr: [*mut cam_icp_hw_mgr; 2] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr); 2];
    #[unsafe(no_mangle)]
    pub static mut icp_cpas_mask: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((4 as i32)) as u32);
__init } };
    pub static cam_icp_debug_default_clk: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_icp_debug_default_clk_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
    pub static cam_icp_debug_fs: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_icp_debug_fs_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
    pub static cam_icp_debug_type_fs: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_icp_debug_type_fs_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
    pub static cam_icp_debug_fw_dump: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_icp_debug_fw_dump_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static cam_icp_debug_fw_ramdump: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_icp_debug_fw_ramdump_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static cam_icp_irq_line_test: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_icp_irq_line_test_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
}
pub use __globals::frame_in_process_sem;
use __globals::g_icp_hw_mgr;
pub use __globals::icp_cpas_mask;
use __globals::cam_icp_debug_default_clk;
use __globals::cam_icp_debug_fs;
use __globals::cam_icp_debug_type_fs;
use __globals::cam_icp_debug_fw_dump;
use __globals::cam_icp_debug_fw_ramdump;
use __globals::cam_icp_irq_line_test;

// source line 76
unsafe extern "C" fn cam_icp_dump_io_cfg(mut ctx_data: *mut cam_icp_hw_ctx_data, mut buf_handle: i32, mut size: u32) -> i32 {
    let mut vaddr_ptr: u64 = 0 as u64;
    let mut ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut io_size: u32 = 0 as u32;
    let mut len: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut buf: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut used: i32 = (0 as i32);
    rc = cam_mem_get_cpu_buf(buf_handle, (((&raw mut (vaddr_ptr))) as *mut u64), (((&raw mut (len))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_dump_io_cfg\0".as_ptr()) as *const u8), (90 as i32), ((b"%s: Unable to get io_cfg buf address\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        return rc;
    }
    io_size = (({ let __a: u64 = ((size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    ptr = ((vaddr_ptr) as *mut u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (io_size))) { break '__kf_loop_1; }
            { let __old = used; let __nv = __old.wrapping_add(snprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((used) as isize), (((512u64)).wrapping_sub(((used) as u64))), ((b"0X%08X-\0".as_ptr()) as *const u8), (*(ptr).wrapping_offset((i) as isize)))); used = __nv; __nv };
            if (!(({ let __a: i32 = i; let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_dump_io_cfg\0".as_ptr()) as *const u8), (100 as i32), ((b"%s: %s\0".as_ptr()) as *const u8), ((b"cam_icp_dump_io_cfg\0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
 };
}
 };
                used = (0 as i32);
            }
        }
    }
    cam_mem_put_cpu_buf(buf_handle);
    return rc;
}

// source line 108
unsafe extern "C" fn cam_icp_dev_type_to_name(mut dev_type: u32) -> *const u8 {
    match ((dev_type) as i128) {
        1 => '__kf_sw_1: {
            return ((b"BPS\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"BPS_RT\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"BPS_SEMI_RT\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"IPE\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"IPE_RT\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"IPE_SEMI_RT\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"OFE\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"OFE_RT\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"OFE_SEMI_RT\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid dev type\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 134
#[inline(always)]
unsafe extern "C" fn cam_icp_get_camera_device_type(mut hw_type: u32) -> u32 {
    match ((hw_type) as i128) {
        2 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_camera_device_type\0".as_ptr()) as *const u8), (145 as i32), ((b"Invalid hardware type: %u\0".as_ptr()) as *const u8), hw_type);
 };
        },
    }
    return (((6 as i32)) as u32);
}

// source line 151
#[inline(always)]
unsafe extern "C" fn cam_get_cpas_out_port_id(mut hw_dev_type: u32, mut port_id: u32, mut cpas_port_id: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((hw_dev_type) == ((((2 as i32)) as u32))) {
        match ((port_id) as i128) {
            8 => '__kf_sw_1: {
                (*(cpas_port_id)) = (0 as u32);
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                (*(cpas_port_id)) = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            10 => '__kf_sw_1: {
                (*(cpas_port_id)) = (((2 as i32)) as u32);
                break '__kf_sw_1;
            },
            11 => '__kf_sw_1: {
                (*(cpas_port_id)) = (((3 as i32)) as u32);
                break '__kf_sw_1;
            },
            12 => '__kf_sw_1: {
                (*(cpas_port_id)) = (((4 as i32)) as u32);
                break '__kf_sw_1;
            },
            13 => '__kf_sw_1: {
                (*(cpas_port_id)) = (((5 as i32)) as u32);
                break '__kf_sw_1;
            },
            51 => '__kf_sw_1: {
                (*(cpas_port_id)) = (((6 as i32)) as u32);
                break '__kf_sw_1;
            },
            61 => '__kf_sw_1: {
                (*(cpas_port_id)) = (((7 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_get_cpas_out_port_id\0".as_ptr()) as *const u8), (183 as i32), ((b"Invalid IPE output port ID: %u\0".as_ptr()) as *const u8), port_id);
 };
                rc = ((22 as i32)).wrapping_neg();
            },
        }
    } else {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_get_cpas_out_port_id\0".as_ptr()) as *const u8), (188 as i32), ((b"Dynamic port config is not supported on this device %d\0".as_ptr()) as *const u8), hw_dev_type);
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 195
#[inline(always)]
unsafe extern "C" fn cam_icp_dump_debug_info(mut hw_mgr: *mut cam_icp_hw_mgr, mut skip_dump: bool) {
    let mut icp_dev_intf: *mut cam_hw_intf = (*(hw_mgr)).icp_dev_intf;
    let mut dump_type: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if skip_dump {
        return;
    }
    if (!(!(icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_dump_debug_info\0".as_ptr()) as *const u8), (207 as i32), ((b"[%s] ICP device interface is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return;
    }
    dump_type = (((1 as u64)) as u32);
    cam_icp_mgr_process_dbg_buf(hw_mgr);
    cam_hfi_queue_dump((*(hw_mgr)).hfi_handle, ((0 as i32)) != 0);
    rc = ((((*(icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((15 as i32)) as u32), (((((&raw mut (dump_type))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_dump_debug_info\0".as_ptr()) as *const u8), (218 as i32), ((b"[%s] Fail to dump debug info\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
    }
}

// source line 221
unsafe extern "C" fn cam_icp_send_ubwc_cfg(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut icp_dev_intf: *mut cam_hw_intf = (*(hw_mgr)).icp_dev_intf;
    let mut ubwc_cmd: cam_icp_ubwc_cfg_cmd = core::mem::zeroed::<cam_icp_ubwc_cfg_cmd>();
    let mut rc: i32 = 0 as i32;
    if (!(!(icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_send_ubwc_cfg\0".as_ptr()) as *const u8), (229 as i32), ((b"[%s] ICP device interface is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (ubwc_cmd).ubwc_cfg_dev_mask = (*(hw_mgr)).hw_cap_mask;
    (ubwc_cmd).disable_ubwc_comp = (*(hw_mgr)).disable_ubwc_comp;
    rc = ((((*(icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((10 as i32)) as u32), (((((&raw mut (ubwc_cmd))) as *mut cam_icp_ubwc_cfg_cmd)) as *mut core::ffi::c_void), (((8u64)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_send_ubwc_cfg\0".as_ptr()) as *const u8), (239 as i32), ((b"[%s] Fail to submit UBWC config\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
    }
    return rc;
}

// source line 244
unsafe extern "C" fn cam_icp_hw_mgr_clk_info_update(mut ctx_data: *mut cam_icp_hw_ctx_data) {
    let mut dev_clk_info: *mut cam_icp_clk_info = (((&raw mut (*((*(ctx_data)).device_info)).clk_info)) as *mut cam_icp_clk_info);
    if (((*(dev_clk_info)).base_clk) >= (((*(ctx_data)).clk_info).base_clk)) {
        { let __lp = ((&raw mut (*(dev_clk_info)).base_clk)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((*(ctx_data)).clk_info).base_clk); *__lp = __nv; __nv };
    }
}

// source line 254
unsafe extern "C" fn cam_icp_hw_mgr_reset_clk_info(mut hw_mgr: *mut cam_icp_hw_mgr) {
    let mut clk_info: *mut cam_icp_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_info);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_1; }
            clk_info = (((&raw mut ((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).clk_info)) as *mut cam_icp_clk_info);
            (*(clk_info)).base_clk = (0 as u32);
            (*(clk_info)).curr_clk = (((*(hw_mgr)).icp_svs_clk) as u32);
            (*(clk_info)).threshold = (((5 as i32)) as u32);
            (*(clk_info)).over_clked = (0 as u32);
            (*(clk_info)).uncompressed_bw = (((1024 as i32)) as u64);
            (*(clk_info)).compressed_bw = (((1024 as i32)) as u64);
        }
    }
    (*(hw_mgr)).icp_default_clk = (*(hw_mgr)).icp_svs_clk;
}

// source line 273
unsafe extern "C" fn cam_icp_get_actual_clk_rate_idx(mut ctx_data: *mut cam_icp_hw_ctx_data, mut base_clk: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut ((*(ctx_data)).clk_info).clk_rate)) as *mut i32)).wrapping_offset((i) as isize))) as u32)) >= (base_clk)) {
                return i;
            }
        }
    }
    return i;
}

// source line 290
unsafe extern "C" fn cam_icp_is_over_clk(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut hw_mgr_clk_info: *mut cam_icp_clk_info) -> bool {
    let mut base_clk_idx: i32 = 0 as i32;
    let mut curr_clk_idx: i32 = 0 as i32;
    base_clk_idx = cam_icp_get_actual_clk_rate_idx(ctx_data, (*(hw_mgr_clk_info)).base_clk);
    curr_clk_idx = cam_icp_get_actual_clk_rate_idx(ctx_data, (*(hw_mgr_clk_info)).curr_clk);
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_is_over_clk\0".as_ptr()) as *const u8), (305 as i32), ((b"%s: bc_idx = %d cc_idx = %d %d %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), base_clk_idx, curr_clk_idx, (*(hw_mgr_clk_info)).base_clk, (*(hw_mgr_clk_info)).curr_clk);
 };
}
 };
    if ((curr_clk_idx) > (base_clk_idx)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 313
unsafe extern "C" fn cam_icp_get_lower_clk_rate(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut base_clk: u32) -> i32 {
    let mut i: i32 = cam_icp_get_actual_clk_rate_idx(ctx_data, base_clk);
    if ((i) > ((0 as i32))) {
        return (*((((&raw mut ((*(ctx_data)).clk_info).clk_rate)) as *mut i32)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize));
    }
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_get_lower_clk_rate\0".as_ptr()) as *const u8), (323 as i32), ((b"%s: Already clk at lower level\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
    return ((base_clk) as i32);
}

// source line 327
unsafe extern "C" fn cam_icp_get_next_clk_rate(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut base_clk: u32) -> i32 {
    let mut i: i32 = cam_icp_get_actual_clk_rate_idx(ctx_data, base_clk);
    if ((i) < ((8 as i32))) {
        return (*((((&raw mut ((*(ctx_data)).clk_info).clk_rate)) as *mut i32)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize));
    }
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_get_next_clk_rate\0".as_ptr()) as *const u8), (337 as i32), ((b"%s: Already clk at higher level\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
    return ((base_clk) as i32);
}

// source line 342
unsafe extern "C" fn cam_icp_get_actual_clk_rate(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut base_clk: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut ((*(ctx_data)).clk_info).clk_rate)) as *mut i32)).wrapping_offset((i) as isize))) as u32)) >= (base_clk)) {
                return (*((((&raw mut ((*(ctx_data)).clk_info).clk_rate)) as *mut i32)).wrapping_offset((i) as isize));
            }
        }
    }
    return ((base_clk) as i32);
}

// source line 354
unsafe extern "C" fn cam_icp_get_supported_clk_rates(mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    dev_intf = (*((*((*(ctx_data)).device_info)).dev_intf).wrapping_offset(((0 as i32)) as isize));
    if (!(!(dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_supported_clk_rates\0".as_ptr()) as *const u8), (364 as i32), ((b"%s Invalid device intf for %s\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((*(ctx_data)).device_info)).dev_name);
 };
        return ((22 as i32)).wrapping_neg();
    }
    dev = (((*(dev_intf)).hw_priv) as *mut cam_hw_info);
    soc_info = (((&raw mut (*(dev)).soc_info)) as *mut cam_hw_soc_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(ctx_data)).clk_info).clk_rate)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize));
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_get_supported_clk_rates\0".as_ptr()) as *const u8), (375 as i32), ((b"%s: clk_info[%d] = %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), i, (*((((&raw mut ((*(ctx_data)).clk_info).clk_rate)) as *mut i32)).wrapping_offset((i) as isize)));
 };
}
 };
        }
    }
    return (0 as i32);
}

// source line 381
unsafe extern "C" fn cam_icp_get_frame_process_idx_from_req_id(mut ctx_data: *mut cam_icp_hw_ctx_data, mut req_id: u64) -> i32 {
    let mut frame_process: *mut hfi_frame_process_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_frame_process_info);
    let mut i: i32 = 0 as i32;
    frame_process = (((&raw mut (*(ctx_data)).hfi_frame_process)) as *mut hfi_frame_process_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((40 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(frame_process)).request_id)) as *mut u64)).wrapping_offset((i) as isize))) == (req_id)) {
                break '__kf_loop_1;
            }
        }
    }
    return i;
}

// source line 396
unsafe extern "C" fn cam_icp_ctx_clk_info_init(mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut i: i32 = 0 as i32;
    ((*(ctx_data)).clk_info).curr_fc = (0 as u32);
    ((*(ctx_data)).clk_info).base_clk = (0 as u32);
    ((*(ctx_data)).clk_info).uncompressed_bw = (0 as u64);
    ((*(ctx_data)).clk_info).compressed_bw = (0 as u64);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw = (0 as u64);
            ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw = (0 as u64);
            ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw = (0 as u64);
        }
    }
    cam_icp_get_supported_clk_rates(ctx_data);
    return (0 as i32);
}

// source line 415
unsafe extern "C" fn cam_icp_frame_pending(mut ctx_data: *mut cam_icp_hw_ctx_data) -> bool {
    return (!(bitmap_empty(((((*(ctx_data)).hfi_frame_process).bitmap) as *const u64), (((40 as i32)) as u32))));
}

// source line 421
unsafe extern "C" fn cam_icp_ctx_timer_reset(mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    if ((!(ctx_data).is_null()) && (!((*(ctx_data)).watch_dog).is_null())) {
        { let __lp = ((&raw mut (*(ctx_data)).watch_dog_reset_counter)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_ctx_timer_reset\0".as_ptr()) as *const u8), (426 as i32), ((b"%s: reset timer : counter=%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).watch_dog_reset_counter);
 };
}
 };
        crm_timer_reset((*(ctx_data)).watch_dog);
    }
    return (0 as i32);
}

// source line 433
unsafe extern "C" fn cam_icp_device_timer_reset(mut hw_mgr: *mut cam_icp_hw_mgr, mut dev_info: *mut cam_icp_hw_device_info) {
    let mut clk_info: *mut cam_icp_clk_info = (((&raw mut (*(dev_info)).clk_info)) as *mut cam_icp_clk_info);
    if !((*(clk_info)).watch_dog).is_null() {
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_device_timer_reset\0".as_ptr()) as *const u8), (440 as i32), ((b"[%s] reset timer for device: %s\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(dev_info)).dev_name);
 };
}
 };
        crm_timer_reset((*(clk_info)).watch_dog);
        { let __lp = ((&raw mut (*(clk_info)).watch_dog_reset_counter)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}

// source line 446
unsafe extern "C" fn cam_icp_deinit_idle_clk(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut task_data: *mut clk_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk_work_data);
    let mut dev_info: *mut cam_icp_hw_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
    let mut clk_info: *mut cam_icp_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_info);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut clk_upd_cmd: cam_icp_dev_clk_update_cmd = core::mem::zeroed::<cam_icp_dev_clk_update_cmd>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut busy: bool = false;
    '__lbl_done: {
        hw_mgr = ((r#priv) as *mut cam_icp_hw_mgr);
        task_data = ((data) as *mut clk_work_data);
        dev_info = (((*(task_data)).data) as *mut cam_icp_hw_device_info);
        clk_info = (((&raw mut (*(dev_info)).clk_info)) as *mut cam_icp_clk_info);
        ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
        dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
        rc = (0 as i32);
        busy = ((0 as i32)) != 0;
        mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        (*(clk_info)).base_clk = (0 as u32);
        (*(clk_info)).curr_clk = (0 as u32);
        (*(clk_info)).over_clked = (0 as u32);
        {
            ctx_data = { {
}
((((((((*((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_icp_hw_ctx_data = { {
}
(((((((((*(ctx_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) }; ctx_data = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(ctx_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
                if (((*(ctx_data)).state) == ((((2 as i32)) as u32))) {
                    if (((*((*(ctx_data)).device_info)).hw_dev_type) == ((*(dev_info)).hw_dev_type)) {
                        busy = cam_icp_frame_pending(ctx_data);
                        if busy {
                            mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
                            break '__kf_loop_1;
                        }
                        cam_icp_ctx_clk_info_init(ctx_data);
                    }
                }
                mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
            }
        }
        if busy {
            cam_icp_device_timer_reset(hw_mgr, dev_info);
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        if (!(!(ctx_data).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_deinit_idle_clk\0".as_ptr()) as *const u8), (487 as i32), ((b"[%s] No acquired ctx data found\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (clk_upd_cmd).dev_pc_enable = (*(hw_mgr)).dev_pc_flag;
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_deinit_idle_clk\0".as_ptr()) as *const u8), (495 as i32), ((b"[%s] Disable %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(dev_info)).dev_name);
 };
}
 };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(dev_info)).hw_dev_cnt))) { break '__kf_loop_2; }
                dev_intf = (*((*(dev_info)).dev_intf).wrapping_offset((i) as isize));
                if (!(!(dev_intf).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_deinit_idle_clk\0".as_ptr()) as *const u8), (501 as i32), ((b"[%s] Device intf for %s[%u] is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(dev_info)).dev_name, i);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_done;
                }
                ((((*(dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(dev_intf)).hw_priv, (((7 as i32)) as u32), (((((&raw mut (clk_upd_cmd))) as *mut cam_icp_dev_clk_update_cmd)) as *mut core::ffi::c_void), (((12u64)) as u32));
            }
        }
    } // label: done
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 514
#[inline(always)]
unsafe extern "C" fn cam_icp_validate_bw_path_idx(mut path_idx: i32, mut path_data_type: u32) -> bool {
    if ((path_idx) < ((0 as i32))) {
        return ((1 as i32)) != 0;
    } else {
        if ((path_idx) >= ((12 as i32))) {
            { cam_print_log((3 as i32), (25 as i32), (2 as i32), ((b"cam_icp_validate_bw_path_idx\0".as_ptr()) as *const u8), (525 as i32), ((b"Invalid path: %u IPE start offset: %d, OFE start offset: %d max: %d\0".as_ptr()) as *const u8), path_data_type, (32 as i32), (160 as i32), (12 as i32));
 };
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    }
    false
}

// source line 532
#[inline(always)]
unsafe extern "C" fn cam_icp_get_axi_path_index(mut axi_path: *mut cam_cpas_axi_per_path_bw_vote, mut hw_dev_type: u32) -> i32 {
    match ((hw_dev_type) as i128) {
        3 => '__kf_sw_1: {
            return (((*(axi_path)).transac_type) as i32);
        },
        2 => '__kf_sw_1: {
            return (((((*(axi_path)).path_data_type).wrapping_sub((((32 as i32)) as u32)))) as i32);
        },
        4 => '__kf_sw_1: {
            return (((((*(axi_path)).path_data_type).wrapping_sub((((160 as i32)) as u32)))) as i32);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_axi_path_index\0".as_ptr()) as *const u8), (545 as i32), ((b"Invalid hw dev type not supported: %u\0".as_ptr()) as *const u8), hw_dev_type);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 550
#[inline(always)]
unsafe extern "C" fn cam_icp_get_bw_device_share_ratio(mut hw_mgr: *mut cam_icp_hw_mgr, mut dev_info: *mut cam_icp_hw_device_info) -> i32 {
    let mut device_share_ratio: u32 = (((1 as i32)) as u32);
    let mut num_dev: u32 = 0 as u32;
    num_dev = (*(dev_info)).hw_dev_cnt;
    if ((num_dev) > ((((1 as i32)) as u32))) {
        device_share_ratio = (((2 as i32)) as u32);
        if ((num_dev) > ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_bw_device_share_ratio\0".as_ptr()) as *const u8), (567 as i32), ((b"[%s] Number of devices %u not supported for geting bw device share ratio\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), num_dev);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return ((device_share_ratio) as i32);
}

// source line 575
unsafe extern "C" fn cam_icp_remove_ctx_bw(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dev_info: *mut cam_icp_hw_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut temp: u64 = 0 as u64;
    let mut total_ab_bw: u64 = (0 as u64);
    let mut clk_info: *mut cam_icp_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_info);
    let mut clk_update: cam_icp_cpas_vote = core::mem::zeroed::<cam_icp_cpas_vote>();
    let mut i: i32 = (0 as i32);
    let mut device_share_ratio: i32 = 0 as i32;
    let mut hw_dev_type: u32 = 0 as u32;
    if (!(!((*(ctx_data)).icp_dev_acquire_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_remove_ctx_bw\0".as_ptr()) as *const u8), (588 as i32), ((b"%s: NULL acquire info\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_remove_ctx_bw\0".as_ptr()) as *const u8), (597 as i32), ((b"%s: ubw = %lld cbw = %lld curr_fc = %u bc = %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(ctx_data)).clk_info).uncompressed_bw, ((*(ctx_data)).clk_info).compressed_bw, ((*(ctx_data)).clk_info).curr_fc, ((*(ctx_data)).clk_info).base_clk);
 };
}
 };
    if (!(((*(ctx_data)).clk_info).bw_included)) {
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_remove_ctx_bw\0".as_ptr()) as *const u8), (601 as i32), ((b"%s: BW vote already removed\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
        return (0 as i32);
    }
    dev_info = (*(ctx_data)).device_info;
    clk_info = (((&raw mut (*(dev_info)).clk_info)) as *mut cam_icp_clk_info);
    hw_dev_type = (*(dev_info)).hw_dev_type;
    device_share_ratio = cam_icp_get_bw_device_share_ratio(hw_mgr, dev_info);
    if ((device_share_ratio) < ((0 as i32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_remove_ctx_bw\0".as_ptr()) as *const u8), (612 as i32), ((b"%s: Fail to get device share ratio\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(ctx_data)).bw_config_version) == ((((1 as i32)) as u32))) {
        ((clk_update).axi_vote).num_paths = (((1 as i32)) as u32);
        if ((hw_dev_type) == ((((3 as i32)) as u32))) {
            ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((256 as i32)) as u32);
            ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
        } else {
            if ((hw_dev_type) == ((((2 as i32)) as u32))) {
                ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((34 as i32)) as u32);
                ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
            } else {
                ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((163 as i32)) as u32);
                ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
            }
        }
        { let __lp = ((&raw mut (*(clk_info)).compressed_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((*(ctx_data)).clk_info).compressed_bw); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(clk_info)).uncompressed_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((*(ctx_data)).clk_info).uncompressed_bw); *__lp = __nv; __nv };
        total_ab_bw = (*(clk_info)).compressed_bw;
        ((*(ctx_data)).clk_info).uncompressed_bw = (0 as u64);
        ((*(ctx_data)).clk_info).compressed_bw = (0 as u64);
        ((*(ctx_data)).clk_info).curr_fc = (0 as u32);
        ((*(ctx_data)).clk_info).base_clk = (0 as u32);
        ((clk_update).axi_vote).num_paths = (((1 as i32)) as u32);
        temp = (*(clk_info)).uncompressed_bw;
        { let mut __base: u32 = ((device_share_ratio) as u32);
let mut __rem: u32 = (({ let __a: u64 = temp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
temp = { let __a: u64 = temp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
        ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = temp;
        temp = (*(clk_info)).compressed_bw;
        { let mut __base: u32 = ((device_share_ratio) as u32);
let mut __rem: u32 = (({ let __a: u64 = temp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
temp = { let __a: u64 = temp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
        ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = temp;
        ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = temp;
    } else {
        let mut path_index: i32 = 0 as i32;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(ctx_data)).clk_info).num_paths))) { break '__kf_loop_1; }
                path_index = cam_icp_get_axi_path_index((((((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_per_path_bw_vote), hw_dev_type);
                if cam_icp_validate_bw_path_idx(path_index, ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type) {
                    continue '__kf_loop_1;
                }
                { let __lp = ((&raw mut ((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).camnoc_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).mnoc_ab_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).mnoc_ib_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw); *__lp = __nv; __nv };
                { let __old = total_ab_bw; let __nv = __old.wrapping_add(((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).mnoc_ab_bw); total_ab_bw = __nv; __nv };
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_remove_ctx_bw\0".as_ptr()) as *const u8), (691 as i32), ((b"%s: Removing ctx bw from path_type: %s, transac_type: %s, camnoc_bw = %lld mnoc_ab_bw = %lld, mnoc_ib_bw = %lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), cam_cpas_axi_util_path_type_to_string(((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type), cam_cpas_axi_util_trans_type_to_string(((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type), ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw, ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw, ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw);
 };
}
 };
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_remove_ctx_bw\0".as_ptr()) as *const u8), (702 as i32), ((b"%s: Final HW bw for path_type: %s, transac_type: %s, camnoc_bw = %lld mnoc_ab_bw = %lld, mnoc_ib_bw = %lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), cam_cpas_axi_util_path_type_to_string(((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type), cam_cpas_axi_util_trans_type_to_string(((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type), ((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw, ((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw, ((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw);
 };
}
 };
            }
        }
        memset((((((((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_per_path_bw_vote)) as *mut core::ffi::c_void), (0 as i32), (480 as u64));
        ((*(ctx_data)).clk_info).curr_fc = (0 as u32);
        ((*(ctx_data)).clk_info).base_clk = (0 as u32);
        ((clk_update).axi_vote).num_paths = (*(clk_info)).num_paths;
        memcpy((((((((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_per_path_bw_vote)) as *mut core::ffi::c_void), (((((((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_per_path_bw_vote)) as *const core::ffi::c_void), ((((((clk_update).axi_vote).num_paths) as u64)).wrapping_mul((40u64))));
        if ((device_share_ratio) > ((1 as i32))) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (((clk_update).axi_vote).num_paths))) { break '__kf_loop_2; }
                    { let mut __base: u32 = ((device_share_ratio) as u32);
let mut __rem: u32 = (({ let __a: u64 = ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw = { let __a: u64 = ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
                    { let mut __base: u32 = ((device_share_ratio) as u32);
let mut __rem: u32 = (({ let __a: u64 = ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw = { let __a: u64 = ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
                    { let mut __base: u32 = ((device_share_ratio) as u32);
let mut __rem: u32 = (({ let __a: u64 = ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw = { let __a: u64 = ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
                }
            }
        }
    }
    (clk_update).axi_vote_valid = (((1 as i32)) as u32);
    if ((total_ab_bw) == ((0 as u64))) {
        ((clk_update).ahb_vote).r#type = (0 as u32);
        (((clk_update).ahb_vote).vote).level = (((2 as i32)) as u32);
        (clk_update).ahb_vote_valid = (((1 as i32)) as u32);
    } else {
        (clk_update).ahb_vote_valid = (0 as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(dev_info)).hw_dev_cnt))) { break '__kf_loop_3; }
            dev_intf = (*((*(dev_info)).dev_intf).wrapping_offset((i) as isize));
            if (!(!(dev_intf).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_remove_ctx_bw\0".as_ptr()) as *const u8), (753 as i32), ((b"%s: Device intf for %s[%u] is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(dev_info)).dev_name, i);
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = ((((*(dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(dev_intf)).hw_priv, (((3 as i32)) as u32), (((((&raw mut (clk_update))) as *mut cam_icp_cpas_vote)) as *mut core::ffi::c_void), (((632u64)) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_icp_remove_ctx_bw\0".as_ptr()) as *const u8), (761 as i32), ((b"%s: Failed in updating cpas vote for %s cell idx: %u, rc=%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(dev_info)).dev_name, i, rc);
 };
            }
        }
    }
    ((*(ctx_data)).clk_info).bw_included = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_remove_ctx_bw\0".as_ptr()) as *const u8), (768 as i32), ((b"%s: X :curr_fc = %u bc = %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(ctx_data)).clk_info).curr_fc, ((*(ctx_data)).clk_info).base_clk);
 };
}
 };
    return rc;
}

// source line 774
unsafe extern "C" fn cam_icp_ctx_timer(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut task_data: *mut clk_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk_work_data);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut rc: i32 = 0 as i32;
    let mut ctx_id: i32 = 0 as i32;
    '__lbl_end: {
        task_data = ((data) as *mut clk_work_data);
        hw_mgr = ((r#priv) as *mut cam_icp_hw_mgr);
        ctx_info = (((*(task_data)).data) as *mut cam_icp_hw_ctx_info);
        rc = (0 as i32);
        if (!(!(ctx_info).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_ctx_timer\0".as_ptr()) as *const u8), (784 as i32), ((b"Null ICP ctx info\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ctx_id = (((*(ctx_info)).ctx_id) as i32);
        ctx_data = (*(ctx_info)).ctx_data;
        if (!(!(ctx_data).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_ctx_timer\0".as_ptr()) as *const u8), (791 as i32), ((b"ctx_data is NULL, failed to update clk\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
        if (((!((((generic_test_bit(((ctx_id) as u64), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_bitmap)) as *mut u64)) as *const u64))) as i32)) != 0))) || ((((*(ctx_info)).ctx_acquired_timestamp) != ((*((((&raw mut (*(hw_mgr)).ctx_acquired_timestamp)) as *mut u64)).wrapping_offset((ctx_id) as isize)))))) {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_ctx_timer\0".as_ptr()) as *const u8), (800 as i32), ((b"ctx data is released before accessing it, ctx_id: %u\0".as_ptr()) as *const u8), ctx_id);
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_ctx_timer\0".as_ptr()) as *const u8), (810 as i32), ((b"%s: ubw = %lld cbw = %lld curr_fc = %u bc = %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(ctx_data)).clk_info).uncompressed_bw, ((*(ctx_data)).clk_info).compressed_bw, ((*(ctx_data)).clk_info).curr_fc, ((*(ctx_data)).clk_info).base_clk);
 };
}
 };
        if (((((*(ctx_data)).state) != ((((2 as i32)) as u32)))) || ((((*(ctx_data)).watch_dog_reset_counter) == ((0 as u32))))) {
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_ctx_timer\0".as_ptr()) as *const u8), (816 as i32), ((b"%s: state %d, counter=%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).state, (*(ctx_data)).watch_dog_reset_counter);
 };
}
 };
            break '__lbl_end;
        }
        if cam_icp_frame_pending(ctx_data) {
            cam_icp_ctx_timer_reset(ctx_data);
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        cam_icp_remove_ctx_bw(hw_mgr, ctx_data);
    } // label: end
    mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 834
unsafe extern "C" fn cam_icp_ctx_timer_cb(mut timer_data: *mut timer_list) {
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut task_data: *mut clk_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk_work_data);
    let mut timer: *mut cam_req_mgr_timer = { {
}
(((((((timer_data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_timer) };
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (((*(timer)).parent) as *mut cam_icp_hw_ctx_data);
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (((*(ctx_data)).hw_mgr_priv) as *mut cam_icp_hw_mgr);
    ctx_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (2080 as u32), ((b"cam_icp_ctx_timer_cb\0".as_ptr()) as *const u8), (846 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_hw_ctx_info);
    if (!(!(ctx_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_ctx_timer_cb\0".as_ptr()) as *const u8), (848 as i32), ((b"Failed in allocating ICP ctx info\0".as_ptr()) as *const u8));
 };
        return;
    }
    (*(ctx_info)).ctx_data = ctx_data;
    (*(ctx_info)).ctx_id = (*(ctx_data)).ctx_id;
    (*(ctx_info)).ctx_acquired_timestamp = (*((((&raw mut (*(hw_mgr)).ctx_acquired_timestamp)) as *mut u64)).wrapping_offset(((*(ctx_data)).ctx_id) as isize));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(hw_mgr)).hw_mgr_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    task = cam_req_mgr_workq_get_task((*(hw_mgr)).timer_work);
    if (!(!(task).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_ctx_timer_cb\0".as_ptr()) as *const u8), (859 as i32), ((b"%s: empty task\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
        spin_unlock_irqrestore((((&raw mut (*(hw_mgr)).hw_mgr_lock)) as *mut spinlock), flags);
        return;
    }
    task_data = (((*(task)).payload) as *mut clk_work_data);
    (*(task_data)).data = ((ctx_info) as *mut core::ffi::c_void);
    (*(task_data)).r#type = (((2 as i32)) as u32);
    (*(task)).process_cb = Some(cam_icp_ctx_timer);
    rc = cam_req_mgr_workq_enqueue_task(task, ((hw_mgr) as *mut core::ffi::c_void), (0 as i32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_ctx_timer_cb\0".as_ptr()) as *const u8), (872 as i32), ((b"Failed at enqueuing task to workq, ctx_id: %d\0".as_ptr()) as *const u8), (*(ctx_info)).ctx_id);
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
    }
    spin_unlock_irqrestore((((&raw mut (*(hw_mgr)).hw_mgr_lock)) as *mut spinlock), flags);
}

// source line 879
unsafe extern "C" fn cam_icp_device_timer_cb(mut timer_data: *mut timer_list) {
    let mut flags: u64 = 0 as u64;
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut task_data: *mut clk_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk_work_data);
    let mut timer: *mut cam_req_mgr_timer = { {
}
(((((((timer_data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_timer) };
    let mut dev_info: *mut cam_icp_hw_device_info = (((*(timer)).parent) as *mut cam_icp_hw_device_info);
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((((*(dev_info)).clk_info).timeout_cb_data) as *mut cam_icp_hw_mgr);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(hw_mgr)).hw_mgr_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    task = cam_req_mgr_workq_get_task((*(hw_mgr)).timer_work);
    if (!(!(task).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_device_timer_cb\0".as_ptr()) as *const u8), (892 as i32), ((b"[%s] empty task\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        spin_unlock_irqrestore((((&raw mut (*(hw_mgr)).hw_mgr_lock)) as *mut spinlock), flags);
        return;
    }
    task_data = (((*(task)).payload) as *mut clk_work_data);
    (*(task_data)).data = (*(timer)).parent;
    (*(task_data)).r#type = (((2 as i32)) as u32);
    (*(task)).process_cb = Some(cam_icp_deinit_idle_clk);
    cam_req_mgr_workq_enqueue_task(task, ((hw_mgr) as *mut core::ffi::c_void), (0 as i32));
    spin_unlock_irqrestore((((&raw mut (*(hw_mgr)).hw_mgr_lock)) as *mut spinlock), flags);
}

// source line 906
unsafe extern "C" fn cam_icp_get_svs_clk_info(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut src_clk_idx: i32 = 0 as i32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    if ({ (((((*(hw_mgr)).hw_cap_mask) as u64)) & ((4 as u64))) }) != 0 {
        dev_intf = (*(((*((*(hw_mgr)).dev_info).wrapping_offset(((*((((&raw mut (*(hw_mgr)).dev_info_idx)) as *mut i8)).wrapping_offset(((2 as i32)) as isize))) as isize))).dev_intf).wrapping_offset(((0 as i32)) as isize));
        if (!(!(dev_intf).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_svs_clk_info\0".as_ptr()) as *const u8), (916 as i32), ((b"[%s] IPE dev intf is invalid\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        if ({ (((((*(hw_mgr)).hw_cap_mask) as u64)) & ((16 as u64))) }) != 0 {
            dev_intf = (*(((*((*(hw_mgr)).dev_info).wrapping_offset(((*((((&raw mut (*(hw_mgr)).dev_info_idx)) as *mut i8)).wrapping_offset(((4 as i32)) as isize))) as isize))).dev_intf).wrapping_offset(((0 as i32)) as isize));
            if (!(!(dev_intf).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_svs_clk_info\0".as_ptr()) as *const u8), (922 as i32), ((b"[%s] OFE dev inf is invalid\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
        } else {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_svs_clk_info\0".as_ptr()) as *const u8), (927 as i32), ((b"[%s] No supported device to get svs clock info\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            return ((19 as i32)).wrapping_neg();
        }
    }
    dev = (((*(dev_intf)).hw_priv) as *mut cam_hw_info);
    soc_info = (((&raw mut (*(dev)).soc_info)) as *mut cam_hw_soc_info);
    src_clk_idx = (*(soc_info)).src_clk_idx;
    (*(hw_mgr)).icp_svs_clk = (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((4 as i32)) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize))) as u64);
    if (((*(hw_mgr)).icp_svs_clk) <= ((0 as u64))) {
        (*(hw_mgr)).icp_svs_clk = (((400000000 as i32)) as u64);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_get_svs_clk_info\0".as_ptr()) as *const u8), (939 as i32), ((b"[%s] icp_svs_clk = %lld\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(hw_mgr)).icp_svs_clk);
 };
}
 };
    return (0 as i32);
}

// source line 943
unsafe extern "C" fn cam_icp_clk_info_init(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut clk_info: *mut cam_icp_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_1; }
            clk_info = (((&raw mut ((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).clk_info)) as *mut cam_icp_clk_info);
            (*(clk_info)).base_clk = (((*(hw_mgr)).icp_svs_clk) as u32);
            (*(clk_info)).curr_clk = (((*(hw_mgr)).icp_svs_clk) as u32);
            (*(clk_info)).threshold = (((5 as i32)) as u32);
            (*(clk_info)).over_clked = (0 as u32);
            (*(clk_info)).uncompressed_bw = (((1024 as i32)) as u64);
            (*(clk_info)).compressed_bw = (((1024 as i32)) as u64);
            memset((((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)) as *mut core::ffi::c_void), (0 as i32), (480 as u64));
            (*(clk_info)).watch_dog_reset_counter = (0 as u32);
        }
    }
    (*(hw_mgr)).icp_default_clk = (*(hw_mgr)).icp_svs_clk;
    return (0 as i32);
}

// source line 968
unsafe extern "C" fn cam_icp_ctx_timer_start(mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = crm_timer_init((((&raw mut (*(ctx_data)).watch_dog)) as *mut *mut cam_req_mgr_timer), (200 as i32), ((ctx_data) as *mut core::ffi::c_void), Some(cam_icp_ctx_timer_cb));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_ctx_timer_start\0".as_ptr()) as *const u8), (975 as i32), ((b"%s: Failed to start timer\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
    }
    (*(ctx_data)).watch_dog_reset_counter = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_ctx_timer_start\0".as_ptr()) as *const u8), (979 as i32), ((b"%s: start timer\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
    return rc;
}

// source line 983
unsafe extern "C" fn cam_icp_device_timer_start(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut clk_info: *mut cam_icp_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_1; }
            clk_info = (((&raw mut ((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).clk_info)) as *mut cam_icp_clk_info);
            if (!(!((*(clk_info)).watch_dog).is_null())) {
                (*(clk_info)).timeout_cb_data = ((hw_mgr) as *mut core::ffi::c_void);
                rc = crm_timer_init((((&raw mut (*(clk_info)).watch_dog)) as *mut *mut cam_req_mgr_timer), (400 as i32), (((((((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))) as *mut cam_icp_hw_device_info)) as *mut core::ffi::c_void), Some(cam_icp_device_timer_cb));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_device_timer_start\0".as_ptr()) as *const u8), (997 as i32), ((b"[%s] Failed to start %s timer\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), ((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).dev_name);
 };
                }
                (*(clk_info)).watch_dog_reset_counter = (0 as u32);
            }
        }
    }
    return rc;
}

// source line 1005
unsafe extern "C" fn cam_icp_ctx_timer_stop(mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    if !((*(ctx_data)).watch_dog).is_null() {
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_ctx_timer_stop\0".as_ptr()) as *const u8), (1008 as i32), ((b"%s: stop timer\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
        (*(ctx_data)).watch_dog_reset_counter = (0 as u32);
        crm_timer_exit((((&raw mut (*(ctx_data)).watch_dog)) as *mut *mut cam_req_mgr_timer));
        (*(ctx_data)).watch_dog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_timer);
    }
    return (0 as i32);
}

// source line 1017
unsafe extern "C" fn cam_icp_device_timer_stop(mut hw_mgr: *mut cam_icp_hw_mgr) {
    let mut dev_info: *mut cam_icp_hw_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
    let mut clk_info: *mut cam_icp_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_info);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_1; }
            dev_info = (((((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))) as *mut cam_icp_hw_device_info);
            clk_info = (((&raw mut (*(dev_info)).clk_info)) as *mut cam_icp_clk_info);
            if (((!((((*(dev_info)).dev_ctx_info).dev_ctxt_cnt) != 0))) && (!((*(clk_info)).watch_dog).is_null())) {
                (*(clk_info)).watch_dog_reset_counter = (0 as u32);
                crm_timer_exit((((&raw mut (*(clk_info)).watch_dog)) as *mut *mut cam_req_mgr_timer));
                (*(clk_info)).watch_dog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_timer);
            }
        }
    }
}

// source line 1034
unsafe extern "C" fn cam_icp_mgr_calc_base_clk(mut frame_cycles: u32, mut budget: u64) -> u32 {
    let mut base_clk: u64 = 0 as u64;
    let mut mul: u64 = (((1000000000 as i32)) as u64);
    base_clk = ((((frame_cycles) as u64)).wrapping_mul(mul));
    { let mut __base: u32 = ((budget) as u32);
let mut __rem: u32 = (({ let __a: u64 = base_clk; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
base_clk = { let __a: u64 = base_clk; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_mgr_calc_base_clk\0".as_ptr()) as *const u8), (1045 as i32), ((b"budget = %lld fc = %d ib = %lld base_clk = %lld\0".as_ptr()) as *const u8), budget, frame_cycles, ((((((frame_cycles) as u64)).wrapping_mul(mul))) as i64), base_clk);
 };
}
 };
    return ((base_clk) as u32);
}

// source line 1050
unsafe extern "C" fn cam_icp_busy_prev_reqs(mut frm_process: *mut hfi_frame_process_info, mut req_id: u64) -> bool {
    let mut i: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); cnt = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((40 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(frm_process)).request_id)) as *mut u64)).wrapping_offset((i) as isize))) != 0) && (((((*((((&raw mut (*(frm_process)).fw_process_flag)) as *mut bool)).wrapping_offset((i) as isize))) as i32)) != 0)) {
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_busy_prev_reqs\0".as_ptr()) as *const u8), (1060 as i32), ((b"r id = %lld busy = %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(frm_process)).request_id)) as *mut u64)).wrapping_offset((i) as isize)), (((*((((&raw mut (*(frm_process)).fw_process_flag)) as *mut bool)).wrapping_offset((i) as isize))) as i32));
 };
}
 };
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            }
        }
    }
    if ((cnt) > ((1 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1070
unsafe extern "C" fn cam_icp_calc_total_clk(mut hw_mgr: *mut cam_icp_hw_mgr, mut dev_clk_info: *mut cam_icp_clk_info, mut hw_dev_type: u32) -> i32 {
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    (*(dev_clk_info)).base_clk = (0 as u32);
    {
        ctx_data = { {
}
((((((((*((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_icp_hw_ctx_data = { {
}
(((((((((*(ctx_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) }; ctx_data = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ctx_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(ctx_data)).state) == ((((2 as i32)) as u32)))) && ((((*((*(ctx_data)).device_info)).hw_dev_type) == (hw_dev_type)))) {
                { let __lp = ((&raw mut (*(dev_clk_info)).base_clk)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(ctx_data)).clk_info).base_clk); *__lp = __nv; __nv };
            }
        }
    }
    return (0 as i32);
}

// source line 1085
unsafe extern "C" fn cam_icp_update_clk_busy(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut dev_clk_info: *mut cam_icp_clk_info, mut request_clk_info: *mut cam_icp_clk_bw_request, mut base_clk: u32) -> bool {
    let mut next_clk_level: u32 = 0 as u32;
    let mut actual_clk: u32 = 0 as u32;
    let mut rc: bool = ((0 as i32)) != 0;
    ((*(ctx_data)).clk_info).base_clk = base_clk;
    (*(dev_clk_info)).over_clked = (0 as u32);
    if (((*(request_clk_info)).frame_cycles) > (((*(ctx_data)).clk_info).curr_fc)) {
        cam_icp_calc_total_clk(hw_mgr, dev_clk_info, (*((*(ctx_data)).device_info)).hw_dev_type);
        actual_clk = ((cam_icp_get_actual_clk_rate(hw_mgr, ctx_data, base_clk)) as u32);
        if (((*(dev_clk_info)).base_clk) > (actual_clk)) {
            (*(dev_clk_info)).curr_clk = (*(dev_clk_info)).base_clk;
        } else {
            next_clk_level = ((cam_icp_get_next_clk_rate(hw_mgr, ctx_data, (*(dev_clk_info)).curr_clk)) as u32);
            (*(dev_clk_info)).curr_clk = next_clk_level;
        }
        rc = ((1 as i32)) != 0;
    } else {
        next_clk_level = ((cam_icp_get_next_clk_rate(hw_mgr, ctx_data, (*(dev_clk_info)).curr_clk)) as u32);
        if (((*(dev_clk_info)).curr_clk) < (next_clk_level)) {
            (*(dev_clk_info)).curr_clk = next_clk_level;
            rc = ((1 as i32)) != 0;
        }
    }
    ((*(ctx_data)).clk_info).curr_fc = (*(request_clk_info)).frame_cycles;
    return rc;
}

// source line 1139
unsafe extern "C" fn cam_icp_update_clk_overclk_free(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut dev_clk_info: *mut cam_icp_clk_info, mut request_clk_info: *mut cam_icp_clk_bw_request, mut base_clk: u32) -> bool {
    let mut rc: i32 = (0 as i32);
    if (((*(dev_clk_info)).over_clked) < ((*(dev_clk_info)).threshold)) {
        { let __lp = ((&raw mut (*(dev_clk_info)).over_clked)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        rc = (0 as i32);
    } else {
        (*(dev_clk_info)).curr_clk = ((cam_icp_get_lower_clk_rate(hw_mgr, ctx_data, (*(dev_clk_info)).curr_clk)) as u32);
        if (((*(dev_clk_info)).curr_clk) > ((*(dev_clk_info)).base_clk)) {
            if cam_icp_is_over_clk(hw_mgr, ctx_data, dev_clk_info) {
                (*(dev_clk_info)).over_clked = (0 as u32);
            }
        } else {
            if (((*(dev_clk_info)).curr_clk) < ((*(dev_clk_info)).base_clk)) {
                (*(dev_clk_info)).curr_clk = ((cam_icp_get_next_clk_rate(hw_mgr, ctx_data, (*(dev_clk_info)).curr_clk)) as u32);
                (*(dev_clk_info)).over_clked = (0 as u32);
            } else {
                if (((*(dev_clk_info)).curr_clk) == ((*(dev_clk_info)).base_clk)) {
                    (*(dev_clk_info)).over_clked = (0 as u32);
                }
            }
        }
        rc = (1 as i32);
    }
    return (rc) != 0;
}

// source line 1187
unsafe extern "C" fn cam_icp_update_clk_free(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut hw_mgr_clk_info: *mut cam_icp_clk_info, mut clk_info: *mut cam_icp_clk_bw_request, mut base_clk: u32) -> bool {
    let mut rc: i32 = (0 as i32);
    let mut over_clocked: bool = ((0 as i32)) != 0;
    ((*(ctx_data)).clk_info).curr_fc = (*(clk_info)).frame_cycles;
    ((*(ctx_data)).clk_info).base_clk = base_clk;
    cam_icp_calc_total_clk(hw_mgr, hw_mgr_clk_info, (*((*(ctx_data)).device_info)).hw_dev_type);
    over_clocked = cam_icp_is_over_clk(hw_mgr, ctx_data, hw_mgr_clk_info);
    if (((((*(hw_mgr_clk_info)).curr_clk) > ((*(hw_mgr_clk_info)).base_clk))) && ((((over_clocked) as i32)) != 0)) {
        rc = ((cam_icp_update_clk_overclk_free(hw_mgr, ctx_data, hw_mgr_clk_info, clk_info, base_clk)) as i32);
    } else {
        if (((*(hw_mgr_clk_info)).curr_clk) > ((*(hw_mgr_clk_info)).base_clk)) {
            (*(hw_mgr_clk_info)).over_clked = (0 as u32);
            rc = (0 as i32);
        } else {
            if (((*(hw_mgr_clk_info)).curr_clk) < ((*(hw_mgr_clk_info)).base_clk)) {
                (*(hw_mgr_clk_info)).curr_clk = ((cam_icp_get_actual_clk_rate(hw_mgr, ctx_data, (*(hw_mgr_clk_info)).base_clk)) as u32);
                rc = (1 as i32);
            }
        }
    }
    return (rc) != 0;
}

// source line 1232
unsafe extern "C" fn cam_icp_debug_clk_update(mut hw_mgr: *mut cam_icp_hw_mgr, mut hw_mgr_clk_info: *mut cam_icp_clk_info) -> bool {
    if ((((*(hw_mgr)).icp_debug_clk) != 0) && ((((*(hw_mgr)).icp_debug_clk) != ((((*(hw_mgr_clk_info)).curr_clk) as u64))))) {
        (*(hw_mgr_clk_info)).base_clk = (((*(hw_mgr)).icp_debug_clk) as u32);
        (*(hw_mgr_clk_info)).curr_clk = (((*(hw_mgr)).icp_debug_clk) as u32);
        (*(hw_mgr_clk_info)).uncompressed_bw = (*(hw_mgr)).icp_debug_clk;
        (*(hw_mgr_clk_info)).compressed_bw = (*(hw_mgr)).icp_debug_clk;
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_debug_clk_update\0".as_ptr()) as *const u8), (1243 as i32), ((b"[%s] bc = %d cc = %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(hw_mgr_clk_info)).base_clk, (*(hw_mgr_clk_info)).curr_clk);
 };
}
 };
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1250
unsafe extern "C" fn cam_icp_default_clk_update(mut hw_mgr: *mut cam_icp_hw_mgr, mut hw_mgr_clk_info: *mut cam_icp_clk_info) -> bool {
    if (((*(hw_mgr)).icp_default_clk) != ((((*(hw_mgr_clk_info)).curr_clk) as u64))) {
        (*(hw_mgr_clk_info)).base_clk = (((*(hw_mgr)).icp_default_clk) as u32);
        (*(hw_mgr_clk_info)).curr_clk = (((*(hw_mgr)).icp_default_clk) as u32);
        (*(hw_mgr_clk_info)).uncompressed_bw = (*(hw_mgr)).icp_default_clk;
        (*(hw_mgr_clk_info)).compressed_bw = (*(hw_mgr)).icp_default_clk;
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_default_clk_update\0".as_ptr()) as *const u8), (1260 as i32), ((b"[%s] bc = %d cc = %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(hw_mgr_clk_info)).base_clk, (*(hw_mgr_clk_info)).curr_clk);
 };
}
 };
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1267
unsafe extern "C" fn cam_icp_update_bw_v2(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut hw_mgr_clk_info: *mut cam_icp_clk_info, mut clk_info: *mut cam_icp_clk_bw_req_internal_v2, mut busy: bool) -> bool {
    let mut i: i32 = 0 as i32;
    let mut path_index: i32 = 0 as i32;
    let mut update_required: bool = ((1 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(clk_info)).num_paths))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_update_bw_v2\0".as_ptr()) as *const u8), (1284 as i32), ((b"%s: clk_info camnoc = %lld busy = %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw, ((busy) as i32));
 };
}
 };
        }
    }
    if (((*(clk_info)).num_paths) == (((*(ctx_data)).clk_info).num_paths)) {
        update_required = ((0 as i32)) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(clk_info)).num_paths))) { break '__kf_loop_2; }
                if ((((((((((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type) == (((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type))) && (((((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type) == (((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type))))) && (((((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw) == (((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw))))) && (((((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw) == (((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw)))) {
                    continue '__kf_loop_2;
                } else {
                    update_required = ((1 as i32)) != 0;
                    break '__kf_loop_2;
                }
            }
        }
    }
    if (!(update_required)) {
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_update_bw_v2\0".as_ptr()) as *const u8), (1308 as i32), ((b"%s: Incoming BW hasn't changed, no update required, num_paths=%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(clk_info)).num_paths);
 };
}
 };
        return ((0 as i32)) != 0;
    }
    if busy {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(clk_info)).num_paths))) { break '__kf_loop_3; }
                if ((((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw) > (((*((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw)) {
                    return ((0 as i32)) != 0;
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(ctx_data)).clk_info).num_paths))) { break '__kf_loop_4; }
            path_index = cam_icp_get_axi_path_index((((((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_per_path_bw_vote), (*((*(ctx_data)).device_info)).hw_dev_type);
            if cam_icp_validate_bw_path_idx(path_index, ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type) {
                continue '__kf_loop_4;
            }
            { let __lp = ((&raw mut ((*((((&raw mut (*(hw_mgr_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).camnoc_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (*(hw_mgr_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).mnoc_ab_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (*(hw_mgr_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).mnoc_ib_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub(((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw); *__lp = __nv; __nv };
        }
    }
    ((*(ctx_data)).clk_info).num_paths = (*(clk_info)).num_paths;
    memcpy((((((((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_per_path_bw_vote)) as *mut core::ffi::c_void), (((((((((&raw mut (*(clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_per_path_bw_vote)) as *const core::ffi::c_void), (((((*(clk_info)).num_paths) as u64)).wrapping_mul((40u64))));
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(ctx_data)).clk_info).num_paths))) { break '__kf_loop_5; }
            path_index = cam_icp_get_axi_path_index((((((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_per_path_bw_vote), (*((*(ctx_data)).device_info)).hw_dev_type);
            if cam_icp_validate_bw_path_idx(path_index, ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type) {
                continue '__kf_loop_5;
            }
            ((*((((&raw mut (*(hw_mgr_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).path_data_type = ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type;
            ((*((((&raw mut (*(hw_mgr_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).transac_type = ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type;
            { let __lp = ((&raw mut ((*((((&raw mut (*(hw_mgr_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).camnoc_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (*(hw_mgr_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).mnoc_ab_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw); *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*((((&raw mut (*(hw_mgr_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).mnoc_ib_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw); *__lp = __nv; __nv };
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_update_bw_v2\0".as_ptr()) as *const u8), (1378 as i32), ((b"%s: Consolidate Path Vote: i[%d] path_idx[%d] : [%s %s] [%lld %lld]\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), i, path_index, cam_cpas_axi_util_trans_type_to_string(((*((((&raw mut (*(hw_mgr_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).transac_type), cam_cpas_axi_util_path_type_to_string(((*((((&raw mut (*(hw_mgr_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).path_data_type), ((*((((&raw mut (*(hw_mgr_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).camnoc_bw, ((*((((&raw mut (*(hw_mgr_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((path_index) as isize))).mnoc_ab_bw);
 };
}
 };
        }
    }
    ((*(ctx_data)).clk_info).bw_included = ((1 as i32)) != 0;
    if (((*(hw_mgr_clk_info)).num_paths) < (((*(ctx_data)).clk_info).num_paths)) {
        (*(hw_mgr_clk_info)).num_paths = ((*(ctx_data)).clk_info).num_paths;
    }
    return ((1 as i32)) != 0;
}

// source line 1389
unsafe extern "C" fn cam_icp_update_bw(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut hw_mgr_clk_info: *mut cam_icp_clk_info, mut clk_info: *mut cam_icp_clk_bw_request, mut busy: bool) -> bool {
    let mut ctx: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_update_bw\0".as_ptr()) as *const u8), (1404 as i32), ((b"%s: ubw ctx = %lld clk_info ubw = %lld busy = %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(ctx_data)).clk_info).uncompressed_bw, (*(clk_info)).uncompressed_bw, ((busy) as i32));
 };
}
 };
    if (((((*(clk_info)).uncompressed_bw) == (((*(ctx_data)).clk_info).uncompressed_bw))) && (((((*(ctx_data)).clk_info).uncompressed_bw) == ((*(hw_mgr_clk_info)).uncompressed_bw)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_update_bw\0".as_ptr()) as *const u8), (1410 as i32), ((b"%s: Update not required bw=%lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(ctx_data)).clk_info).uncompressed_bw);
 };
}
 };
        return ((0 as i32)) != 0;
    }
    if (((((busy) as i32)) != 0) && (((((*(ctx_data)).clk_info).uncompressed_bw) > ((*(clk_info)).uncompressed_bw)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_update_bw\0".as_ptr()) as *const u8), (1421 as i32), ((b"%s: Busy, Update not required existing=%lld, new=%lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(ctx_data)).clk_info).uncompressed_bw, (*(clk_info)).uncompressed_bw);
 };
}
 };
        return ((0 as i32)) != 0;
    }
    ((*(ctx_data)).clk_info).uncompressed_bw = (*(clk_info)).uncompressed_bw;
    ((*(ctx_data)).clk_info).compressed_bw = (*(clk_info)).compressed_bw;
    (*(hw_mgr_clk_info)).uncompressed_bw = (0 as u64);
    (*(hw_mgr_clk_info)).compressed_bw = (0 as u64);
    {
        ctx = { {
}
((((((((*((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_icp_hw_ctx_data = { {
}
(((((((((*(ctx)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) }; ctx = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ctx)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(ctx)).state) == ((((2 as i32)) as u32)))) && ((((*((*(ctx_data)).device_info)).hw_dev_type) == ((*((*(ctx)).device_info)).hw_dev_type)))) {
                { let __lp = ((&raw mut (*(hw_mgr_clk_info)).uncompressed_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(ctx)).clk_info).uncompressed_bw); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(hw_mgr_clk_info)).compressed_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*(ctx)).clk_info).compressed_bw); *__lp = __nv; __nv };
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_update_bw\0".as_ptr()) as *const u8), (1443 as i32), ((b"%s: Current context=[%lld %lld] Total=[%lld %lld]\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(ctx)).clk_info).uncompressed_bw, ((*(ctx)).clk_info).compressed_bw, (*(hw_mgr_clk_info)).uncompressed_bw, (*(hw_mgr_clk_info)).compressed_bw);
 };
}
 };
            }
        }
    }
    ((*(ctx_data)).clk_info).bw_included = ((1 as i32)) != 0;
    return ((1 as i32)) != 0;
}

// source line 1452
unsafe extern "C" fn cam_icp_check_clk_update(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut idx: i32) -> bool {
    let mut busy: bool = false;
    let mut rc: bool = ((0 as i32)) != 0;
    let mut base_clk: u32 = 0 as u32;
    let mut request_clk_info: *mut cam_icp_clk_bw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_bw_request);
    let mut frame_info: *mut hfi_frame_process_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_frame_process_info);
    let mut req_id: u64 = 0 as u64;
    let mut dev_info: *mut cam_icp_hw_device_info = (*(ctx_data)).device_info;
    let mut dev_clk_info: *mut cam_icp_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_info);
    cam_icp_ctx_timer_reset(ctx_data);
    cam_icp_device_timer_reset(hw_mgr, dev_info);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_check_clk_update\0".as_ptr()) as *const u8), (1465 as i32), ((b"Reset %s device timer\0".as_ptr()) as *const u8), (*(dev_info)).dev_name);
 };
}
 };
    dev_clk_info = (((&raw mut (*(dev_info)).clk_info)) as *mut cam_icp_clk_info);
    if ((*(hw_mgr)).icp_debug_clk) != 0 {
        return cam_icp_debug_clk_update(hw_mgr, dev_clk_info);
    }
    frame_info = (((&raw mut (*(ctx_data)).hfi_frame_process)) as *mut hfi_frame_process_info);
    req_id = (*((((&raw mut (*(frame_info)).request_id)) as *mut u64)).wrapping_offset((idx) as isize));
    busy = cam_icp_busy_prev_reqs(frame_info, req_id);
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_check_clk_update\0".as_ptr()) as *const u8), (1477 as i32), ((b"%s: busy = %d req_id = %lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((busy) as i32), req_id);
 };
}
 };
    request_clk_info = (((((((&raw mut ((*(ctx_data)).hfi_frame_process).clk_info)) as *mut cam_icp_clk_bw_request)).wrapping_offset((idx) as isize))) as *mut cam_icp_clk_bw_request);
    if (!(((*(request_clk_info)).frame_cycles) != 0)) {
        return cam_icp_default_clk_update(hw_mgr, dev_clk_info);
    }
    ((*(ctx_data)).clk_info).rt_flag = (*(request_clk_info)).rt_flag;
    if (((!((((*(ctx_data)).clk_info).rt_flag) != 0))) && ((((*(dev_info)).hw_dev_type) != ((((3 as i32)) as u32))))) {
        base_clk = (((*((((&raw mut ((*(ctx_data)).clk_info).clk_rate)) as *mut i32)).wrapping_offset(((8 as i32)) as isize))) as u32);
    } else {
        base_clk = cam_icp_mgr_calc_base_clk((*(request_clk_info)).frame_cycles, (*(request_clk_info)).budget_ns);
    }
    if busy {
        rc = cam_icp_update_clk_busy(hw_mgr, ctx_data, dev_clk_info, request_clk_info, base_clk);
    } else {
        rc = cam_icp_update_clk_free(hw_mgr, ctx_data, dev_clk_info, request_clk_info, base_clk);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_check_clk_update\0".as_ptr()) as *const u8), (1502 as i32), ((b"%s: bc = %d cc = %d busy = %d overclk = %d uc = %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(dev_clk_info)).base_clk, (*(dev_clk_info)).curr_clk, ((busy) as i32), (*(dev_clk_info)).over_clked, ((rc) as i32));
 };
}
 };
    return rc;
}

// source line 1507
unsafe extern "C" fn cam_icp_check_bw_update(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut idx: i32) -> bool {
    let mut busy: bool = false;
    let mut bw_updated: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    let mut request_clk_info: *mut cam_icp_clk_bw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_bw_request);
    let mut request_clk_info_v2: *mut cam_icp_clk_bw_req_internal_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_bw_req_internal_v2);
    let mut dev_clk_info: *mut cam_icp_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_info);
    let mut frame_info: *mut hfi_frame_process_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_frame_process_info);
    let mut req_id: u64 = 0 as u64;
    dev_clk_info = (((&raw mut (*((*(ctx_data)).device_info)).clk_info)) as *mut cam_icp_clk_info);
    frame_info = (((&raw mut (*(ctx_data)).hfi_frame_process)) as *mut hfi_frame_process_info);
    req_id = (*((((&raw mut (*(frame_info)).request_id)) as *mut u64)).wrapping_offset((idx) as isize));
    busy = cam_icp_busy_prev_reqs(frame_info, req_id);
    if (((*(ctx_data)).bw_config_version) == ((((1 as i32)) as u32))) {
        request_clk_info = (((((((&raw mut ((*(ctx_data)).hfi_frame_process).clk_info)) as *mut cam_icp_clk_bw_request)).wrapping_offset((idx) as isize))) as *mut cam_icp_clk_bw_request);
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_check_bw_update\0".as_ptr()) as *const u8), (1528 as i32), ((b"%s: Req[%lld] Current camno=%lld, mnoc=%lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), req_id, (*(dev_clk_info)).uncompressed_bw, (*(dev_clk_info)).compressed_bw);
 };
}
 };
        bw_updated = cam_icp_update_bw(hw_mgr, ctx_data, dev_clk_info, request_clk_info, busy);
    } else {
        if (((*(ctx_data)).bw_config_version) == ((((2 as i32)) as u32))) {
            request_clk_info_v2 = (((((((&raw mut ((*(ctx_data)).hfi_frame_process).clk_info_v2)) as *mut cam_icp_clk_bw_req_internal_v2)).wrapping_offset((idx) as isize))) as *mut cam_icp_clk_bw_req_internal_v2);
            if (((((*(request_clk_info_v2)).num_paths) > ((((12 as i32)) as u32)))) || ((((*(dev_clk_info)).num_paths) > ((((12 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_check_bw_update\0".as_ptr()) as *const u8), (1538 as i32), ((b"Invalid num of clk path req num path:%d, dev num path:%d\0".as_ptr()) as *const u8), (*(request_clk_info_v2)).num_paths, (*(dev_clk_info)).num_paths);
 };
                return ((0 as i32)) != 0;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_check_bw_update\0".as_ptr()) as *const u8), (1543 as i32), ((b"%s: index=%d, num_paths=%d, ctx_data=%pK\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), idx, (*(request_clk_info_v2)).num_paths, ctx_data);
 };
}
 };
            bw_updated = cam_icp_update_bw_v2(hw_mgr, ctx_data, dev_clk_info, request_clk_info_v2, busy);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(dev_clk_info)).num_paths))) { break '__kf_loop_1; }
                    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_check_bw_update\0".as_ptr()) as *const u8), (1558 as i32), ((b"%s: Final path_type: %s, transac_type: %s, camnoc_bw = %lld mnoc_ab_bw = %lld, mnoc_ib_bw = %lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), cam_cpas_axi_util_path_type_to_string(((*((((&raw mut (*(dev_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type), cam_cpas_axi_util_trans_type_to_string(((*((((&raw mut (*(dev_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type), ((*((((&raw mut (*(dev_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw, ((*((((&raw mut (*(dev_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw, ((*((((&raw mut (*(dev_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw);
 };
}
 };
                }
            }
        } else {
            { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_icp_check_bw_update\0".as_ptr()) as *const u8), (1562 as i32), ((b"%s: Invalid bw config version: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(ctx_data)).bw_config_version);
 };
            return ((0 as i32)) != 0;
        }
    }
    return bw_updated;
}

// source line 1569
unsafe extern "C" fn cam_icp_update_clk_util(mut curr_clk_rate: u32, mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut clk_upd_cmd: cam_icp_dev_clk_update_cmd = core::mem::zeroed::<cam_icp_dev_clk_update_cmd>();
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    (clk_upd_cmd).curr_clk_rate = curr_clk_rate;
    (clk_upd_cmd).dev_pc_enable = (*(hw_mgr)).dev_pc_flag;
    (clk_upd_cmd).clk_level = ((1 as i32)).wrapping_neg();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(ctx_data)).device_info)).hw_dev_cnt))) { break '__kf_loop_1; }
            dev_intf = (*((*((*(ctx_data)).device_info)).dev_intf).wrapping_offset((i) as isize));
            if (!(!(dev_intf).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_update_clk_util\0".as_ptr()) as *const u8), (1586 as i32), ((b"Device intf for %s[%u] is NULL\0".as_ptr()) as *const u8), (*((*(ctx_data)).device_info)).dev_name, i);
 };
                return ((22 as i32)).wrapping_neg();
            }
            ((((*(dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(dev_intf)).hw_priv, (((6 as i32)) as u32), (((((&raw mut (clk_upd_cmd))) as *mut cam_icp_dev_clk_update_cmd)) as *mut core::ffi::c_void), (((12u64)) as u32));
        }
    }
    if (((*((*(ctx_data)).device_info)).hw_dev_type) != ((((3 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_update_clk_util\0".as_ptr()) as *const u8), (1597 as i32), ((b"%s: Update ICP clk to level [%d]\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (clk_upd_cmd).clk_level);
 };
}
 };
        dev_intf = (*(hw_mgr)).icp_dev_intf;
        if (!(!(dev_intf).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_update_clk_util\0".as_ptr()) as *const u8), (1600 as i32), ((b"Device interface is NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ((((*(dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(dev_intf)).hw_priv, (((12 as i32)) as u32), (((((&raw mut (clk_upd_cmd).clk_level)) as *mut i32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    }
    return (0 as i32);
}

// source line 1610
unsafe extern "C" fn cam_icp_update_clk_rate(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut curr_clk_rate: u32 = 0 as u32;
    let mut dev_clk_info: *mut cam_icp_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_info);
    let mut tmp_buff: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    dev_clk_info = (((&raw mut (*((*(ctx_data)).device_info)).clk_info)) as *mut cam_icp_clk_info);
    scnprintf((((&raw mut (tmp_buff))) as *mut u8), (64u64), ((b"%s Before clk update rate=%u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(dev_clk_info)).prev_clk);
    cam_cpas_notify_event((((((&raw mut (tmp_buff))) as *mut u8)) as *const u8), (((*(dev_clk_info)).prev_clk) as i32));
    curr_clk_rate = (*(dev_clk_info)).curr_clk;
    (*(dev_clk_info)).prev_clk = curr_clk_rate;
    scnprintf((((&raw mut (tmp_buff))) as *mut u8), (64u64), ((b"%s After clk update rate=%u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), curr_clk_rate);
    cam_cpas_notify_event((((((&raw mut (tmp_buff))) as *mut u8)) as *const u8), ((curr_clk_rate) as i32));
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_update_clk_rate\0".as_ptr()) as *const u8), (1631 as i32), ((b"%s: clk_rate %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), curr_clk_rate);
 };
}
 };
    if (atomic_read((((((&raw mut (*(hw_mgr)).abort_in_process)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        return (0 as i32);
    }
    return cam_icp_update_clk_util(curr_clk_rate, hw_mgr, ctx_data);
}

// source line 1639
unsafe extern "C" fn cam_icp_update_cpas_vote(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut device_share_ratio: i32 = 0 as i32;
    let mut temp: u64 = 0 as u64;
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut dev_clk_info: *mut cam_icp_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_info);
    let mut clk_update: cam_icp_cpas_vote = { let mut __init: cam_icp_cpas_vote = core::mem::zeroed();
__init };
    let mut hw_dev_type: u32 = 0 as u32;
    dev_clk_info = (((&raw mut (*((*(ctx_data)).device_info)).clk_info)) as *mut cam_icp_clk_info);
    hw_dev_type = (*((*(ctx_data)).device_info)).hw_dev_type;
    device_share_ratio = cam_icp_get_bw_device_share_ratio(hw_mgr, (*(ctx_data)).device_info);
    if ((device_share_ratio) < ((0 as i32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_update_cpas_vote\0".as_ptr()) as *const u8), (1656 as i32), ((b"%s: Fail to get device share ratio\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ((clk_update).ahb_vote).r#type = (((1 as i32)) as u32);
    (((clk_update).ahb_vote).vote).freq = (0 as u64);
    (clk_update).ahb_vote_valid = (0 as u32);
    if (((*(ctx_data)).bw_config_version) == ((((1 as i32)) as u32))) {
        ((clk_update).axi_vote).num_paths = (((1 as i32)) as u32);
        if ((hw_dev_type) == ((((3 as i32)) as u32))) {
            ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((256 as i32)) as u32);
            ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
        } else {
            if ((hw_dev_type) == ((((2 as i32)) as u32))) {
                ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((34 as i32)) as u32);
                ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
            } else {
                ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((163 as i32)) as u32);
                ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
            }
        }
        temp = (*(dev_clk_info)).uncompressed_bw;
        { let mut __base: u32 = ((device_share_ratio) as u32);
let mut __rem: u32 = (({ let __a: u64 = temp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
temp = { let __a: u64 = temp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
        ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = temp;
        temp = (*(dev_clk_info)).compressed_bw;
        { let mut __base: u32 = ((device_share_ratio) as u32);
let mut __rem: u32 = (({ let __a: u64 = temp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
temp = { let __a: u64 = temp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
        ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = temp;
        ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = temp;
    } else {
        ((clk_update).axi_vote).num_paths = (*(dev_clk_info)).num_paths;
        memcpy((((((((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_per_path_bw_vote)) as *mut core::ffi::c_void), (((((((((&raw mut (*(dev_clk_info)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_per_path_bw_vote)) as *const core::ffi::c_void), ((((((clk_update).axi_vote).num_paths) as u64)).wrapping_mul((40u64))));
        if ((device_share_ratio) > ((1 as i32))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (((clk_update).axi_vote).num_paths))) { break '__kf_loop_1; }
                    { let mut __base: u32 = ((device_share_ratio) as u32);
let mut __rem: u32 = (({ let __a: u64 = ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw = { let __a: u64 = ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
                    { let mut __base: u32 = ((device_share_ratio) as u32);
let mut __rem: u32 = (({ let __a: u64 = ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw = { let __a: u64 = ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
                    { let mut __base: u32 = ((device_share_ratio) as u32);
let mut __rem: u32 = (({ let __a: u64 = ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw = { let __a: u64 = ((*((((&raw mut ((clk_update).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
                }
            }
        }
    }
    (clk_update).axi_vote_valid = (((1 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(ctx_data)).device_info)).hw_dev_cnt))) { break '__kf_loop_2; }
            dev_intf = (*((*((*(ctx_data)).device_info)).dev_intf).wrapping_offset((i) as isize));
            if (!(!(dev_intf).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_update_cpas_vote\0".as_ptr()) as *const u8), (1725 as i32), ((b"Device intf for %s[%u] is NULL\0".as_ptr()) as *const u8), (*((*(ctx_data)).device_info)).dev_name, i);
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = ((((*(dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(dev_intf)).hw_priv, (((3 as i32)) as u32), (((((&raw mut (clk_update))) as *mut cam_icp_cpas_vote)) as *mut core::ffi::c_void), (((632u64)) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_icp_update_cpas_vote\0".as_ptr()) as *const u8), (1733 as i32), ((b"%s: Failed in updating cpas vote for %s cell idx: %u, rc=%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((*(ctx_data)).device_info)).dev_name, i, rc);
 };
            }
        }
    }
    return rc;
}

// source line 1740
unsafe extern "C" fn cam_icp_cpas_reset_sys_cache(mut ctx_data: *mut cam_icp_hw_ctx_data) {
    let mut i: i32 = 0 as i32;
    let mut sys_cache_cfg: *mut cam_icp_sys_cache_cfg = (((&raw mut (*(ctx_data)).sys_cache_cfg)) as *mut cam_icp_sys_cache_cfg);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sys_cache_cfg)).num))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).activated {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_cpas_reset_sys_cache\0".as_ptr()) as *const u8), (1750 as i32), ((b"probably scid = %d  deactivation failed\0".as_ptr()) as *const u8), ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).scid_id);
 };
            }
            ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).scid_id = (0 as u32);
            ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).staling_distance = (0 as u32);
            ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).llcc_staling_mode = (0 as u32);
            ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).llcc_staling_op_type = (0 as u32);
            ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).activated = ((0 as i32)) != 0;
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_cpas_reset_sys_cache\0".as_ptr()) as *const u8), (1760 as i32), ((b"resetting completed of total number of sys cache %d\0".as_ptr()) as *const u8), (*(sys_cache_cfg)).num);
 };
}
 };
    (*(sys_cache_cfg)).num = (0 as u32);
}

// source line 1764
unsafe extern "C" fn cam_icp_cpas_deactivate_llcc(mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut rc1: i32 = (0 as i32);
    let mut sys_cache_cfg: *mut cam_icp_sys_cache_cfg = (((&raw mut (*(ctx_data)).sys_cache_cfg)) as *mut cam_icp_sys_cache_cfg);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sys_cache_cfg)).num))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).activated {
                rc = cam_cpas_deactivate_llcc(((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).scid_id);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_cpas_deactivate_llcc\0".as_ptr()) as *const u8), (1778 as i32), ((b"llcc staling activation is failing cache: %d rc = %d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).scid_id, rc);
 };
                    rc1 = rc;
                } else {
                    ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).activated = ((0 as i32)) != 0;
                }
            }
        }
    }
    cam_icp_cpas_reset_sys_cache(ctx_data);
    return rc1;
}

// source line 1790
unsafe extern "C" fn cam_icp_mgr_dev_clk_update(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut idx: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if cam_icp_check_clk_update(hw_mgr, ctx_data, idx) {
        rc = cam_icp_update_clk_rate(hw_mgr, ctx_data);
    }
    if cam_icp_check_bw_update(hw_mgr, ctx_data, idx) {
        { let __old = rc; let __nv = (__old | (cam_icp_update_cpas_vote(hw_mgr, ctx_data))); rc = __nv; __nv };
    }
    return rc;
}

// source line 1804
#[inline(always)]
unsafe extern "C" fn cam_icp_mgr_get_core_info_mask(mut hw_dev_type: u32, mut dev_num: u32, mut core_info_mask: *mut u32) -> i32 {
    if ((dev_num) > ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_core_info_mask\0".as_ptr()) as *const u8), (1808 as i32), ((b"%u devices core info mask is not supported\0".as_ptr()) as *const u8), dev_num);
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((hw_dev_type) as i128) {
        3 => '__kf_sw_1: {
            (*(core_info_mask)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(core_info_mask)) = (((65536 as i32)) as u32);
            if ((dev_num) > ((((1 as i32)) as u32))) {
                { let __lp = (core_info_mask) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as i32)) as u32))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(core_info_mask)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_core_info_mask\0".as_ptr()) as *const u8), (1826 as i32), ((b"Invalid hw device type: %u\0".as_ptr()) as *const u8), hw_dev_type);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 1833
unsafe extern "C" fn cam_icp_mgr_device_resume(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut dev_info: *mut cam_icp_hw_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut dbg_prop: *mut hfi_cmd_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_prop);
    let mut core_info_mask: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut hw_dev_type: u32 = 0 as u32;
    let mut prop_ref_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_free_dbg_prop: {
            dev_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
            dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
            dbg_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_prop);
            core_info_mask = (0 as u32);
            rc = (0 as i32);
            hw_dev_type = (*((*(ctx_data)).device_info)).hw_dev_type;
            dev_info = (*(ctx_data)).device_info;
            if ({ let __lp = ((&raw mut ((*(dev_info)).dev_ctx_info).dev_ctxt_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) != 0 {
                break '__lbl_end;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(dev_info)).hw_dev_cnt))) { break '__kf_loop_1; }
                    dev_intf = (*((*(dev_info)).dev_intf).wrapping_offset((i) as isize));
                    if (!(!(dev_intf).is_null())) {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_device_resume\0".as_ptr()) as *const u8), (1854 as i32), ((b"Device intf for %s[%u] is NULL\0".as_ptr()) as *const u8), (*(dev_info)).dev_name, i);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    rc = ((((*(dev_intf)).hw_ops).init).unwrap_unchecked())((*(dev_intf)).hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_device_resume\0".as_ptr()) as *const u8), (1861 as i32), ((b"Fail to resume device %s[%u]\0".as_ptr()) as *const u8), (*(dev_info)).dev_name, i);
 };
                    }
                    if (*(hw_mgr)).dev_pc_flag {
                        ((((*(dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(dev_intf)).hw_priv, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                    }
                }
            }
            rc = cam_icp_mgr_get_core_info_mask(hw_dev_type, (*(dev_info)).hw_dev_cnt, (((&raw mut (core_info_mask))) as *mut u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_device_resume\0".as_ptr()) as *const u8), (1873 as i32), ((b"%s Fail to get core info mask for hw dev: %s ctx id: %u rc:%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(dev_info)).dev_name, (*(ctx_data)).ctx_id, rc);
 };
            }
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_mgr_device_resume\0".as_ptr()) as *const u8), (1877 as i32), ((b"%s core_info 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core_info_mask);
 };
}
 };
            size = (((24 as u64)) as u32);
            dbg_prop = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((size) as u64), (3264 as u32), ((b"cam_icp_mgr_device_resume\0".as_ptr()) as *const u8), (1880 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut hfi_cmd_prop);
            if (!(!(dbg_prop).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_device_resume\0".as_ptr()) as *const u8), (1883 as i32), ((b"%s Allocate command prop failed\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).size)) as *mut u32, size);
            core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).pkt_type)) as *mut u32, (((65539 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(dbg_prop)).num_prop)) as *mut u32, (((1 as i32)) as u32));
            prop_ref_data = (((((((&raw mut (*(dbg_prop)).prop_data_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
            match ((hw_dev_type) as i128) {
                2 | 3 => '__kf_sw_2: {
                    (*(prop_ref_data).wrapping_offset(((0 as i32)) as isize)) = (((5 as i32)) as u32);
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    (*(prop_ref_data).wrapping_offset(((0 as i32)) as isize)) = (((12 as i32)) as u32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_device_resume\0".as_ptr()) as *const u8), (1904 as i32), ((b"%s Invalid hw dev type: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), hw_dev_type);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_dbg_prop;
                },
            }
            (*(prop_ref_data).wrapping_offset(((1 as i32)) as isize)) = (((*(hw_mgr)).dev_pc_flag) as u32);
            (*(prop_ref_data).wrapping_offset(((2 as i32)) as isize)) = core_info_mask;
            hfi_write_cmd((*(hw_mgr)).hfi_handle, ((dbg_prop) as *mut core::ffi::c_void));
        } // label: free_dbg_prop
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((dbg_prop) as *const core::ffi::c_void)); } } else { { kvfree(((dbg_prop) as *const core::ffi::c_void)); } });
    } // label: end
    return rc;
    0 as i32
}

// source line 1921
unsafe extern "C" fn cam_icp_mgr_dev_power_collapse(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut dev_type: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dev_info: *mut cam_icp_hw_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut hw_dev_type: u32 = 0 as u32;
    let mut hw_id: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        dev_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
        dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
        if (!(!(ctx_data).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_dev_power_collapse\0".as_ptr()) as *const u8), (1931 as i32), ((b"Invalid ctx data is NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        dev_info = (*(ctx_data)).device_info;
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_mgr_dev_power_collapse\0".as_ptr()) as *const u8), (1939 as i32), ((b"%s: device %s ctx cnt: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(dev_info)).dev_name, ((*(dev_info)).dev_ctx_info).dev_ctxt_cnt);
 };
}
 };
        if ({ let __lp = ((&raw mut ((*(dev_info)).dev_ctx_info).dev_ctxt_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0 {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(dev_info)).hw_dev_cnt))) { break '__kf_loop_1; }
                dev_intf = (*((*(dev_info)).dev_intf).wrapping_offset((i) as isize));
                if (!(!(dev_intf).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_dev_power_collapse\0".as_ptr()) as *const u8), (1948 as i32), ((b"%s Device intf for %s[%u] is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(dev_info)).dev_name, i);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if ((((((*(hw_mgr)).dev_pc_flag) as i32)) != 0) && ((!((atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
                    ((((*(dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(dev_intf)).hw_priv, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                }
                ((((*(dev_intf)).hw_ops).deinit).unwrap_unchecked())((*(dev_intf)).hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
            }
        }
        hw_dev_type = (*(dev_info)).hw_dev_type;
        match ((hw_dev_type) as i128) {
            3 => '__kf_sw_2: {
                hw_id = (((14592 as i32)) as u32);
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                hw_id = (((14336 as i32)) as u32);
                break '__kf_sw_2;
            },
            4 => '__kf_sw_2: {
                hw_id = (((14848 as i32)) as u32);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_dev_power_collapse\0".as_ptr()) as *const u8), (1970 as i32), ((b"Invalid hw dev type: %d\0".as_ptr()) as *const u8), hw_dev_type);
 };
                return ((22 as i32)).wrapping_neg();
            },
        }
        rc = cam_vmrm_soc_release_resources(hw_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_dev_power_collapse\0".as_ptr()) as *const u8), (1976 as i32), ((b"hw id %x vmrm soc release resources failed\0".as_ptr()) as *const u8), hw_id);
 };
            return rc;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1984
unsafe extern "C" fn cam_icp_mgr_dev_get_gdsc_control(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    if (!((*(hw_mgr)).dev_pc_flag)) {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).hw_dev_cnt))) { break '__kf_loop_2; }
                    dev_intf = (*(((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).dev_intf).wrapping_offset((j) as isize));
                    if (!(!(dev_intf).is_null())) {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_dev_get_gdsc_control\0".as_ptr()) as *const u8), (1998 as i32), ((b"Device intf for %s[%u] is NULL\0".as_ptr()) as *const u8), ((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).dev_name, j);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    rc = ((((*(dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(dev_intf)).hw_priv, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                }
            }
        }
    }
    return rc;
}

// source line 2009
unsafe extern "C" fn cam_icp_set_dbg_default_clk(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((data) as *mut cam_icp_hw_mgr);
    (*(hw_mgr)).icp_debug_clk = val;
    return (0 as i32);
}

// source line 2017
unsafe extern "C" fn cam_icp_get_dbg_default_clk(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((data) as *mut cam_icp_hw_mgr);
    (*(val)) = (*(hw_mgr)).icp_debug_clk;
    return (0 as i32);
}

// source line 73
unsafe extern "C" fn cam_icp_debug_default_clk_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%16llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_icp_get_dbg_default_clk), Some(cam_icp_set_dbg_default_clk), ((b"%16llu\0".as_ptr()) as *const u8));
}

// source line 2029
unsafe extern "C" fn cam_icp_set_icp_dbg_lvl(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((data) as *mut cam_icp_hw_mgr);
    (*(hw_mgr)).icp_dbg_lvl = val;
    return (0 as i32);
}

// source line 2037
unsafe extern "C" fn cam_icp_get_icp_dbg_lvl(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((data) as *mut cam_icp_hw_mgr);
    (*(val)) = (*(hw_mgr)).icp_dbg_lvl;
    return (0 as i32);
}

// source line 75
unsafe extern "C" fn cam_icp_debug_fs_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%08llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_icp_get_icp_dbg_lvl), Some(cam_icp_set_icp_dbg_lvl), ((b"%08llu\0".as_ptr()) as *const u8));
}

// source line 2048
unsafe extern "C" fn cam_icp_set_icp_dbg_type(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((data) as *mut cam_icp_hw_mgr);
    if ((val) <= ((((2 as i32)) as u64))) {
        (*(hw_mgr)).icp_debug_type = val;
    }
    return (0 as i32);
}

// source line 2058
unsafe extern "C" fn cam_icp_get_icp_dbg_type(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((data) as *mut cam_icp_hw_mgr);
    (*(val)) = (*(hw_mgr)).icp_debug_type;
    return (0 as i32);
}

// source line 77
unsafe extern "C" fn cam_icp_debug_type_fs_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%08llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_icp_get_icp_dbg_type), Some(cam_icp_set_icp_dbg_type), ((b"%08llu\0".as_ptr()) as *const u8));
}

// source line 2069
unsafe extern "C" fn cam_icp_set_icp_fw_hang_dump_lvl(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((data) as *mut cam_icp_hw_mgr);
    if ((val) < ((((3 as i32)) as u64))) {
        (*(hw_mgr)).icp_fw_dump_lvl = val;
    }
    return (0 as i32);
}

// source line 2079
unsafe extern "C" fn cam_icp_get_icp_fw_hang_dump_lvl(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((data) as *mut cam_icp_hw_mgr);
    (*(val)) = (*(hw_mgr)).icp_fw_dump_lvl;
    return (0 as i32);
}

// source line 79
unsafe extern "C" fn cam_icp_debug_fw_dump_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%08llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_icp_get_icp_fw_hang_dump_lvl), Some(cam_icp_set_icp_fw_hang_dump_lvl), ((b"%08llu\0".as_ptr()) as *const u8));
}

// source line 2090
unsafe extern "C" fn cam_icp_set_icp_fw_ramdump_lvl(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((data) as *mut cam_icp_hw_mgr);
    if ((val) < ((((2 as i32)) as u64))) {
        (*(hw_mgr)).icp_fw_ramdump_lvl = ((val) as u32);
    }
    return (0 as i32);
}

// source line 2099
unsafe extern "C" fn cam_icp_get_icp_fw_ramdump_lvl(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((data) as *mut cam_icp_hw_mgr);
    (*(val)) = (((*(hw_mgr)).icp_fw_ramdump_lvl) as u64);
    return (0 as i32);
}

// source line 81
unsafe extern "C" fn cam_icp_debug_fw_ramdump_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%08llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_icp_get_icp_fw_ramdump_lvl), Some(cam_icp_set_icp_fw_ramdump_lvl), ((b"%08llu\0".as_ptr()) as *const u8));
}

// source line 2238
unsafe extern "C" fn cam_icp_test_irq_line(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_test_irq_line\0".as_ptr()) as *const u8), (2240 as i32), ((b"[%s] IRQ line verification disabled\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
    return ((1 as i32)).wrapping_neg();
}

// source line 2255
unsafe extern "C" fn cam_icp_test_irq_line_at_probe(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    return (0 as i32);
}

// source line 2262
unsafe extern "C" fn cam_icp_set_irq_line_test(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    cam_icp_test_irq_line(((data) as *mut cam_icp_hw_mgr));
    return (0 as i32);
}

// source line 2268
unsafe extern "C" fn cam_icp_get_irq_line_test(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    return (0 as i32);
}

// source line 84
unsafe extern "C" fn cam_icp_irq_line_test_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%08llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_icp_get_irq_line_test), Some(cam_icp_set_irq_line_test), ((b"%08llu\0".as_ptr()) as *const u8));
}

// source line 2276
unsafe extern "C" fn cam_icp_hw_mgr_create_debugfs_entry(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_end: {
        rc = (0 as i32);
        dbgfileptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        if (!(cam_debugfs_available())) {
            return (0 as i32);
        }
        rc = cam_debugfs_create_subdir((((((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8)) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_create_debugfs_entry\0".as_ptr()) as *const u8), (2286 as i32), ((b"[%s] DebugFS could not create directory\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(hw_mgr)).dentry = dbgfileptr;
        debugfs_create_bool(((b"icp_pc\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(hw_mgr)).dentry, (((&raw mut (*(hw_mgr)).icp_pc_flag)) as *mut bool));
        debugfs_create_bool(((b"dev_interframe_pc\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(hw_mgr)).dentry, (((&raw mut (*(hw_mgr)).dev_pc_flag)) as *mut bool));
        debugfs_create_file_full(((b"icp_debug_clk\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(hw_mgr)).dentry, ((hw_mgr) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_icp_debug_default_clk))) as *const file_operations));
        debugfs_create_bool(((b"icp_jtag_debug\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(hw_mgr)).dentry, (((&raw mut (*(hw_mgr)).icp_jtag_debug)) as *mut bool));
        debugfs_create_file_full(((b"icp_debug_type\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(hw_mgr)).dentry, ((hw_mgr) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_icp_debug_type_fs))) as *const file_operations));
        debugfs_create_file_full(((b"icp_debug_lvl\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(hw_mgr)).dentry, ((hw_mgr) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_icp_debug_fs))) as *const file_operations));
        debugfs_create_file_full(((b"icp_fw_dump_lvl\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(hw_mgr)).dentry, ((hw_mgr) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_icp_debug_fw_dump))) as *const file_operations));
        debugfs_create_file_full(((b"icp_fw_ramdump_lvl\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(hw_mgr)).dentry, ((hw_mgr) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_icp_debug_fw_ramdump))) as *const file_operations));
        debugfs_create_bool(((b"disable_ubwc_comp\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(hw_mgr)).dentry, (((&raw mut (*(hw_mgr)).disable_ubwc_comp)) as *mut bool));
        debugfs_create_file_full(((b"test_irq_line\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(hw_mgr)).dentry, ((hw_mgr) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_icp_irq_line_test))) as *const file_operations));
    } // label: end
    (*(hw_mgr)).icp_fw_dump_lvl = (((1 as i32)) as u64);
    (*(hw_mgr)).icp_fw_ramdump_lvl = (0 as u32);
    return rc;
    0 as i32
}

// source line 2339
unsafe extern "C" fn cam_icp_mgr_process_cmd(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut task_data: *mut hfi_cmd_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_work_data);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_cmd\0".as_ptr()) as *const u8), (2346 as i32), ((b"Invalid params%pK %pK\0".as_ptr()) as *const u8), data, r#priv);
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_mgr = ((r#priv) as *mut cam_icp_hw_mgr);
    if (atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    task_data = ((data) as *mut hfi_cmd_work_data);
    rc = hfi_write_cmd((*(hw_mgr)).hfi_handle, (*(task_data)).data);
    return rc;
}

// source line 2363
unsafe extern "C" fn cam_icp_mgr_cleanup_ctx(mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut hfi_frame_process: *mut hfi_frame_process_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_frame_process_info);
    let mut icp_evt_data: cam_icp_hw_buf_done_evt_data = core::mem::zeroed::<cam_icp_hw_buf_done_evt_data>();
    let mut buf_data: cam_hw_done_event_data = { let mut __init: cam_hw_done_event_data = core::mem::zeroed();
__init.num_handles = (0 as u32);
__init };
    hfi_frame_process = (((&raw mut (*(ctx_data)).hfi_frame_process)) as *mut hfi_frame_process_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((40 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((i) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            (buf_data).request_id = (*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((i) as isize));
            (icp_evt_data).evt_id = (((1 as i32)) as u32);
            (icp_evt_data).buf_done_data = (((((&raw mut (buf_data))) as *mut cam_hw_done_event_data)) as *mut core::ffi::c_void);
            (((*(ctx_data)).ctxt_event_cb).unwrap_unchecked())((*(ctx_data)).context_priv, (0 as u32), (((((&raw mut (icp_evt_data))) as *mut cam_icp_hw_buf_done_evt_data)) as *mut core::ffi::c_void));
            (*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((i) as isize)) = (0 as u64);
            if (((*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((i) as isize))) > ((0 as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_cleanup_ctx\0".as_ptr()) as *const u8), (2383 as i32), ((b"%s: Delete merged sync in object: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
                cam_sync_destroy((((*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((i) as isize))) as i32));
                (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
            }
            (*((((&raw mut (*(hfi_frame_process)).fw_process_flag)) as *mut bool)).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
            clear_bit(((i) as i64), ((((*(ctx_data)).hfi_frame_process).bitmap) as *mut u64));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((40 as i32)))) { break '__kf_loop_2; }
            if (!(((*((((&raw mut (*(hfi_frame_process)).in_free_resource)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                continue '__kf_loop_2;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_cleanup_ctx\0".as_ptr()) as *const u8), (2398 as i32), ((b"%s: Delete merged sync in object: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_free_resource)) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
            cam_sync_destroy((((*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_free_resource)) as *mut u32)).wrapping_offset((i) as isize))) as i32));
            (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_free_resource)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
        }
    }
    (*(ctx_data)).abort_timed_out = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 2408
unsafe extern "C" fn cam_icp_handle_err_type_to_evt_param(mut error_type: u32) -> u32 {
    match ((error_type) as i128) {
        2 => '__kf_sw_1: {
            return (((105 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((103 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((106 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((107 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((108 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((109 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((110 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((111 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((112 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((113 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((114 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((115 as i32)) as u32);
        },
        1000 => '__kf_sw_1: {
            return (((116 as i32)) as u32);
        },
        1001 => '__kf_sw_1: {
            return (((117 as i32)) as u32);
        },
        1002 => '__kf_sw_1: {
            return (((118 as i32)) as u32);
        },
        1003 => '__kf_sw_1: {
            return (((119 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((102 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 2448
unsafe extern "C" fn cam_icp_error_handle_id_to_type(mut error_handle: u32) -> *const u8 {
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    match ((error_handle) as i128) {
        0 => '__kf_sw_1: {
            name = ((b"SUCCESS\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            name = ((b"EFAILED\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            name = ((b"ENOMEMORY\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            name = ((b"EBADSTATE\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            name = ((b"EBADPARM\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            name = ((b"EBADITEM\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            name = ((b"EINVALIDFORMAT\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            name = ((b"EUNSUPPORTED\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            name = ((b"EOUTOFBOUND\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            name = ((b"ETIMEDOUT\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            name = ((b"EABORTED\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            name = ((b"EHWVIOLATION\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            name = ((b"ECDMERROR\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        1000 => '__kf_sw_1: {
            name = ((b"HFI_ERR_COMMAND_SIZE\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        1001 => '__kf_sw_1: {
            name = ((b"HFI_ERR_MESSAGE_SIZE\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        1002 => '__kf_sw_1: {
            name = ((b"HFI_QUEUE_EMPTY\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        1003 => '__kf_sw_1: {
            name = ((b"HFI_QUEUE_FULL\0".as_ptr()) as *const u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            break '__kf_sw_1;
        },
    }
    return name;
}

// source line 2512
#[inline(always)]
unsafe extern "C" fn cam_icp_mgr_apply_evt_injection(mut buf_done_data: *mut cam_hw_done_event_data, mut ctx_data: *mut cam_icp_hw_ctx_data, mut signal_fence_buffer: *mut bool) {
    let mut evt_params: *mut cam_hw_inject_evt_param = (((&raw mut (*(ctx_data)).evt_inject_params)) as *mut cam_hw_inject_evt_param);
    let mut inject_evt: cam_common_evt_inject_data = core::mem::zeroed::<cam_common_evt_inject_data>();
    (inject_evt).buf_done_data = ((buf_done_data) as *mut core::ffi::c_void);
    (inject_evt).evt_params = evt_params;
    if ((*(ctx_data)).ctxt_event_cb).is_some() {
        (((*(ctx_data)).ctxt_event_cb).unwrap_unchecked())((*(ctx_data)).context_priv, (((2 as i32)) as u32), (((((&raw mut (inject_evt))) as *mut cam_common_evt_inject_data)) as *mut core::ffi::c_void));
    }
    if ((((((*(ctx_data)).evt_inject_params).inject_id) as i32)) == ((0 as i32))) {
        (*(signal_fence_buffer)) = ((0 as i32)) != 0;
    }
    (*(evt_params)).is_valid = ((0 as i32)) != 0;
}

// source line 2532
unsafe extern "C" fn cam_icp_mgr_dump_active_req_info(mut hw_mgr: *mut cam_icp_hw_mgr) {
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut log_info: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut buf_size: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    let mut total_active_streams: u32 = (0 as u32);
    let mut total_active_requests: u32 = (0 as u32);
    let mut j: i32 = 0 as i32;
    buf_size = (256u64);
    mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    {
        ctx_data = { {
}
((((((((*((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_icp_hw_ctx_data = { {
}
(((((((((*(ctx_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) }; ctx_data = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ctx_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
            if (((*(ctx_data)).state) != ((((2 as i32)) as u32))) {
                mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
                continue '__kf_loop_1;
            }
            len = (0 as u64);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((40 as i32)))) { break '__kf_loop_2; }
                    if (!(((*((((&raw mut ((*(ctx_data)).hfi_frame_process).request_id)) as *mut u64)).wrapping_offset((j) as isize))) != 0)) {
                        continue '__kf_loop_2;
                    }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_info))) as *mut u8)).wrapping_offset((len) as isize), ((buf_size).wrapping_sub(len)), ((b" %llu\0".as_ptr()) as *const u8), (*((((&raw mut ((*(ctx_data)).hfi_frame_process).request_id)) as *mut u64)).wrapping_offset((j) as isize)))) as u64)); len = __nv; __nv };
                    { let __old = total_active_requests; let __nv = (__old).wrapping_add(1); total_active_requests = __nv; __old };
                }
            }
            { let __old = total_active_streams; let __nv = (__old).wrapping_add(1); total_active_streams = __nv; __old };
            { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_mgr_dump_active_req_info\0".as_ptr()) as *const u8), (2561 as i32), ((b"%s: Active Requests IDs: %s\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (if (len) != 0 { (((&raw mut (log_info))) as *mut u8) } else { ((b" None\0".as_ptr()) as *mut u8) }));
 };
            mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
        }
    }
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_mgr_dump_active_req_info\0".as_ptr()) as *const u8), (2567 as i32), ((b"%s: Total Active streams: %u, Total active requests: %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), total_active_streams, total_active_requests);
 };
}

// source line 2570
unsafe extern "C" fn cam_icp_mgr_compute_fw_avg_response_time(mut ctx_data: *mut cam_icp_hw_ctx_data, mut request_idx: u32) {
    let mut perf_stats: *mut cam_icp_ctx_perf_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_ctx_perf_stats);
    let mut delta: u64 = ((ktime_ms_delta(ktime_get(), (*((((&raw mut ((*(ctx_data)).hfi_frame_process).submit_timestamp)) as *mut i64)).wrapping_offset((request_idx) as isize)))) as u64);
    perf_stats = (((&raw mut (*(ctx_data)).perf_stats)) as *mut cam_icp_ctx_perf_stats);
    { let __lp = ((&raw mut (*(perf_stats)).total_resp_time)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(delta); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(perf_stats)).total_requests)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_mgr_compute_fw_avg_response_time\0".as_ptr()) as *const u8), (2587 as i32), ((b"%s: Avg response time: current_req: %llu total_processed_requests: %llu avg_time: %llums\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((((&raw mut ((*(ctx_data)).hfi_frame_process).request_id)) as *mut u64)).wrapping_offset((request_idx) as isize)), (*(perf_stats)).total_requests, { let __a: u64 = (*(perf_stats)).total_resp_time; let __b: u64 = (*(perf_stats)).total_requests; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
}

// source line 2590
unsafe extern "C" fn cam_icp_mgr_handle_frame_process(mut hw_mgr: *mut cam_icp_hw_mgr, mut msg_ptr: *mut u32, mut flag: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut ctx_id: i32 = 0 as i32;
    let mut idx: u32 = 0 as u32;
    let mut event_id: u32 = 0 as u32;
    let mut request_id: u64 = 0 as u64;
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut ioconfig_ack: *mut hfi_msg_dev_async_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_dev_async_ack);
    let mut hfi_frame_process: *mut hfi_frame_process_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_frame_process_info);
    let mut buf_data: cam_hw_done_event_data = core::mem::zeroed::<cam_hw_done_event_data>();
    let mut icp_done_evt: cam_icp_hw_buf_done_evt_data = core::mem::zeroed::<cam_icp_hw_buf_done_evt_data>();
    let mut icp_err_evt: cam_icp_hw_error_evt_data = core::mem::zeroed::<cam_icp_hw_error_evt_data>();
    let mut mem_regions: *mut cam_hangdump_mem_regions = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hangdump_mem_regions);
    let mut signal_fence_buffer: bool = false;
    '__lbl_end: {
        rc = (0 as i32);
        ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
        ioconfig_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_dev_async_ack);
        buf_data = { let mut __init: cam_hw_done_event_data = core::mem::zeroed();
__init.num_handles = (0 as u32);
__init };
        icp_err_evt = { let mut __init: cam_icp_hw_error_evt_data = core::mem::zeroed();
__init.req_id = (0 as u64);
__init };
        mem_regions = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hangdump_mem_regions);
        signal_fence_buffer = ((1 as i32)) != 0;
        ioconfig_ack = ((msg_ptr) as *mut hfi_msg_dev_async_ack);
        request_id = core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).user_data2)) as *const u64);
        ctx_info = ((((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).user_data1)) as *const u64)) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_info);
        if (!(!(ctx_info).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2612 as i32), ((b"Invalid Context req %llu\0".as_ptr()) as *const u8), request_id);
 };
            return ((22 as i32)).wrapping_neg();
        }
        ctx_data = (*(ctx_info)).ctx_data;
        ctx_id = (((*(ctx_info)).ctx_id) as i32);
        mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
        if (!((((generic_test_bit((((*(ctx_info)).ctx_id) as u64), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_bitmap)) as *mut u64)) as *const u64))) as i32)) != 0)) {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2621 as i32), ((b"ctx data is released before accessing it, ctx_id: %u\0".as_ptr()) as *const u8), ctx_id);
 };
            mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
            break '__lbl_end;
        }
        cam_icp_ctx_timer_reset(ctx_data);
        if (((*(ctx_data)).state) != ((((2 as i32)) as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2629 as i32), ((b"%s: is in %d state\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).state);
 };
}
 };
            mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2636 as i32), ((b"%s: request_id: %lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), request_id);
 };
}
 };
        cam_icp_device_timer_reset(hw_mgr, (*(ctx_data)).device_info);
        hfi_frame_process = (((&raw mut (*(ctx_data)).hfi_frame_process)) as *mut hfi_frame_process_info);
        idx = ((cam_icp_get_frame_process_idx_from_req_id(ctx_data, request_id)) as u32);
        if ((idx) >= ((((40 as i32)) as u32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2645 as i32), ((b"%s: pkt not found for req_id =%lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), request_id);
 };
            rc = ((22 as i32)).wrapping_neg();
            mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
            break '__lbl_end;
        }
        cam_icp_mgr_compute_fw_avg_response_time(ctx_data, idx);
        if ((flag) == ((1 as i32))) {
            if ((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32)) == ((((10 as i32)) as u32))) {
                { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2657 as i32), ((b"%s: req %llu has been aborted[flushed]\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), request_id);
 };
                event_id = (((2 as i32)) as u32);
            } else {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2664 as i32), ((b"%s: Done with error: %u err_type= [%s] for req %llu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32), cam_icp_error_handle_id_to_type(core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32)), request_id);
 };
                event_id = (((1 as i32)) as u32);
            }
            (buf_data).evt_param = cam_icp_handle_err_type_to_evt_param(core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32));
        } else {
            event_id = (0 as u32);
        }
        if cam_presil_mode_enabled() {
            mem_regions = (((((*(hfi_frame_process)).hangdump_mem_regions).wrapping_offset((idx) as isize))) as *mut cam_hangdump_mem_regions);
            { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2675 as i32), ((b"Hangdump Num Regions %d\0".as_ptr()) as *const u8), (*(mem_regions)).num_mem_regions);
 };
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(mem_regions)).num_mem_regions))) { break '__kf_loop_1; }
                    { cam_print_log((3 as i32), (27 as i32), (3 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2680 as i32), ((b"Hangdump Mem %d handle 0x%08x offset 0x%08x len %u\0".as_ptr()) as *const u8), i, ((*((((&raw mut (*(mem_regions)).mem_info_array)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).mem_handle, ((*((((&raw mut (*(mem_regions)).mem_info_array)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).offset, ((*((((&raw mut (*(mem_regions)).mem_info_array)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).size);
 };
                    cam_mem_mgr_retrieve_buffer_from_presil(((*((((&raw mut (*(mem_regions)).mem_info_array)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).mem_handle, ((*((((&raw mut (*(mem_regions)).mem_info_array)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).size, ((*((((&raw mut (*(mem_regions)).mem_info_array)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).offset, (*(hw_mgr)).iommu_hdl);
                }
            }
        }
        { cam_print_log((2 as i32), (8 as i32), (0 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2691 as i32), ((b"%s: BufDone Req %llu event_id %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((idx) as isize)), event_id);
 };
        (buf_data).request_id = (*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((idx) as isize));
        if (((((((*(ctx_data)).evt_inject_params).is_valid) as i32)) != 0) && (((((*(ctx_data)).evt_inject_params).req_id) == (request_id)))) {
            cam_icp_mgr_apply_evt_injection((((&raw mut (buf_data))) as *mut cam_hw_done_event_data), ctx_data, (((&raw mut (signal_fence_buffer))) as *mut bool));
        }
        if signal_fence_buffer {
            (icp_done_evt).evt_id = event_id;
            (icp_done_evt).buf_done_data = (((((&raw mut (buf_data))) as *mut cam_hw_done_event_data)) as *mut core::ffi::c_void);
            if ((*(ctx_data)).ctxt_event_cb).is_some() {
                (((*(ctx_data)).ctxt_event_cb).unwrap_unchecked())((*(ctx_data)).context_priv, (0 as u32), (((((&raw mut (icp_done_evt))) as *mut cam_icp_hw_buf_done_evt_data)) as *mut core::ffi::c_void));
            }
        }
        (*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((idx) as isize)) = (0 as u64);
        if (((*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize))) > ((0 as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2710 as i32), ((b"%s: Delete merged sync in object: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize)));
 };
}
 };
            cam_sync_destroy((((*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize))) as i32));
            (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize)) = (0 as u32);
        }
        clear_bit(((idx) as i64), ((((*(ctx_data)).hfi_frame_process).bitmap) as *mut u64));
        (*((((&raw mut (*(hfi_frame_process)).fw_process_flag)) as *mut bool)).wrapping_offset((idx) as isize)) = ((0 as i32)) != 0;
        mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
        if ((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32)) == ((((2 as i32)) as u32))) {
            cam_icp_mgr_dump_active_req_info(hw_mgr);
            (icp_err_evt).err_type = (0 as u32);
            (icp_err_evt).req_id = request_id;
            mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
            if ((*(ctx_data)).ctxt_event_cb).is_some() {
                (((*(ctx_data)).ctxt_event_cb).unwrap_unchecked())((*(ctx_data)).context_priv, (((1 as i32)) as u32), (((((&raw mut (icp_err_evt))) as *mut cam_icp_hw_error_evt_data)) as *mut core::ffi::c_void));
            }
            mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
        }
        if cam_presil_mode_enabled() {
            if (!((atomic_read((((((&raw mut (*(hw_mgr)).frame_in_process)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                { cam_print_log((3 as i32), (27 as i32), (1 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2735 as i32), ((b"%s: presil: frame_in_process not set\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
            } else {
                (*(hw_mgr)).frame_in_process_ctx_id = ((1 as i32)).wrapping_neg();
                atomic_set((((&raw mut (*(hw_mgr)).frame_in_process)) as *mut atomic_t), (0 as i32));
                up_write((((&raw mut (frame_in_process_sem))) as *mut rw_semaphore));
                { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_icp_mgr_handle_frame_process\0".as_ptr()) as *const u8), (2741 as i32), ((b"%s: presil: unlocked frame_in_process\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
            }
        }
    } // label: end
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 2750
unsafe extern "C" fn cam_icp_mgr_process_msg_frame_process(mut hw_mgr: *mut cam_icp_hw_mgr, mut msg_ptr: *mut u32) -> i32 {
    let mut ioconfig_ack: *mut hfi_msg_dev_async_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_dev_async_ack);
    let mut frame_done: *mut hfi_msg_frame_process_done = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_frame_process_done);
    let mut rc: i32 = 0 as i32;
    let mut flag: i32 = 0 as i32;
    '__lbl_end: {
        ioconfig_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_dev_async_ack);
        rc = (0 as i32);
        flag = (0 as i32);
        if (!(!(msg_ptr).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_frame_process\0".as_ptr()) as *const u8), (2759 as i32), ((b"msg ptr is NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ioconfig_ack = ((msg_ptr) as *mut hfi_msg_dev_async_ack);
        if ((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32)) != ((0 as u32))) {
            flag = (1 as i32);
            if ((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32)) == ((((10 as i32)) as u32))) {
                rc = (0 as i32);
            } else {
                rc = ((5 as i32)).wrapping_neg();
            }
            break '__lbl_end;
        }
        frame_done = (((((&raw mut (*(ioconfig_ack)).msg_data_flex)) as *mut u32)) as *mut hfi_msg_frame_process_done);
        if (!(!(frame_done).is_null())) {
            flag = (1 as i32);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((*(frame_done)).result) != 0 {
            flag = (1 as i32);
        }
    } // label: end
    cam_icp_mgr_handle_frame_process(hw_mgr, msg_ptr, flag);
    return rc;
    0 as i32
}

// source line 2789
unsafe extern "C" fn cam_icp_mgr_process_msg_config_io(mut hw_mgr: *mut cam_icp_hw_mgr, mut msg_ptr: *mut u32) -> i32 {
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    let mut ioconfig_ack: *mut hfi_msg_dev_async_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_dev_async_ack);
    let mut rc: i32 = 0 as i32;
    let mut ctx_id: i32 = 0 as i32;
    let mut ipe_config_ack: *mut hfi_msg_ipe_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_ipe_config);
    let mut bps_config_ack: *mut hfi_msg_bps_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_bps_config);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(msg_ptr).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_config_io\0".as_ptr()) as *const u8), (2799 as i32), ((b"msg ptr is NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ioconfig_ack = ((msg_ptr) as *mut hfi_msg_dev_async_ack);
        ctx_info = ((((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).user_data1)) as *const u64)) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_info);
        if (!(!(ctx_info).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_config_io\0".as_ptr()) as *const u8), (2808 as i32), ((b"wrong ctx info from IPE/BPS config io response\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ctx_id = (((*(ctx_info)).ctx_id) as i32);
        if (*(ctx_info)).need_lock {
            mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
        }
        if (!((((generic_test_bit(((ctx_id) as u64), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_bitmap)) as *mut u64)) as *const u64))) as i32)) != 0)) {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_process_msg_config_io\0".as_ptr()) as *const u8), (2818 as i32), ((b"ctx data is released before accessing it, ctx_id: %u\0".as_ptr()) as *const u8), ctx_id);
 };
            break '__lbl_end;
        }
        if ((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).opcode)) as *const u32)) == ((((5 as i32)) as u32))) {
            ipe_config_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_ipe_config);
            ipe_config_ack = (((((&raw mut (*(ioconfig_ack)).msg_data_flex)) as *mut u32)) as *mut hfi_msg_ipe_config);
            if (core::ptr::read_unaligned(((&raw mut (*(ipe_config_ack)).rc)) as *const u32)) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_config_io\0".as_ptr()) as *const u8), (2833 as i32), ((b"rc = %d failed with\nerr_no = [%u] err_type = [%s]\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(ipe_config_ack)).rc)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32), cam_icp_error_handle_id_to_type(core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32)));
 };
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            ctx_data = (*(ctx_info)).ctx_data;
            if (!(!(ctx_data).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_config_io\0".as_ptr()) as *const u8), (2840 as i32), ((b"wrong ctx data from IPE config io response\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_msg_config_io\0".as_ptr()) as *const u8), (2846 as i32), ((b"%s: received IPE config io response\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
            (*(ctx_data)).scratch_mem_size = core::ptr::read_unaligned(((&raw mut (*(ipe_config_ack)).scratch_mem_size)) as *const u32);
        } else {
            if ((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).opcode)) as *const u32)) == ((((1 as i32)) as u32))) {
                bps_config_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_bps_config);
                bps_config_ack = (((((&raw mut (*(ioconfig_ack)).msg_data_flex)) as *mut u32)) as *mut hfi_msg_bps_config);
                if (core::ptr::read_unaligned(((&raw mut (*(bps_config_ack)).rc)) as *const u32)) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_config_io\0".as_ptr()) as *const u8), (2855 as i32), ((b"rc : %u, opcode :%u\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(bps_config_ack)).rc)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).opcode)) as *const u32));
 };
                    rc = ((5 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                ctx_data = (*(ctx_info)).ctx_data;
                if (!(!(ctx_data).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_config_io\0".as_ptr()) as *const u8), (2862 as i32), ((b"wrong ctx data from BPS config io response\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_msg_config_io\0".as_ptr()) as *const u8), (2868 as i32), ((b"%s: received BPS config io response\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
            } else {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_config_io\0".as_ptr()) as *const u8), (2870 as i32), ((b"Invalid OPCODE: %u\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).opcode)) as *const u32));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        complete((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
    } // label: end
    if (*(ctx_info)).need_lock {
        mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 2883
unsafe extern "C" fn cam_icp_mgr_process_msg_create_handle(mut hw_mgr: *mut cam_icp_hw_mgr, mut msg_ptr: *mut u32) -> i32 {
    let mut create_handle_ack: *mut hfi_msg_create_handle_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_create_handle_ack);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut rc: i32 = 0 as i32;
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    '__lbl_end: {
        create_handle_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_create_handle_ack);
        ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
        rc = (0 as i32);
        create_handle_ack = ((msg_ptr) as *mut hfi_msg_create_handle_ack);
        if (!(!(create_handle_ack).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_create_handle\0".as_ptr()) as *const u8), (2894 as i32), ((b"Invalid create_handle_ack\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ctx_info = ((core::ptr::read_unaligned(((&raw mut (*(create_handle_ack)).user_data1)) as *const u64)) as *mut cam_icp_hw_ctx_info);
        if (!(!(ctx_info).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_create_handle\0".as_ptr()) as *const u8), (2901 as i32), ((b"Invalid ctx_info\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!((((generic_test_bit((((*(ctx_info)).ctx_id) as u64), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_bitmap)) as *mut u64)) as *const u64))) as i32)) != 0)) {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_process_msg_create_handle\0".as_ptr()) as *const u8), (2907 as i32), ((b"ctx data is released before accessing it, ctx_id: %u\0".as_ptr()) as *const u8), (*(ctx_info)).ctx_id);
 };
            break '__lbl_end;
        }
        ctx_data = (*(ctx_info)).ctx_data;
        if (!(!(ctx_data).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_create_handle\0".as_ptr()) as *const u8), (2913 as i32), ((b"Invalid ctx_data, ctx_id: %d\0".as_ptr()) as *const u8), (*(ctx_info)).ctx_id);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*(ctx_data)).state) == ((((1 as i32)) as u32))) {
            (*(ctx_data)).fw_handle = core::ptr::read_unaligned(((&raw mut (*(create_handle_ack)).fw_handle)) as *const u32);
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_msg_create_handle\0".as_ptr()) as *const u8), (2921 as i32), ((b"%s: fw_handle = %x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).fw_handle);
 };
}
 };
        } else {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_process_msg_create_handle\0".as_ptr()) as *const u8), (2925 as i32), ((b"%s: This ctx is no longer in use current state: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).state);
 };
            (*(ctx_data)).fw_handle = (0 as u32);
            rc = ((1 as i32)).wrapping_neg();
        }
        complete((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
    } // label: end
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 2936
unsafe extern "C" fn cam_icp_mgr_process_msg_ping_ack(mut hw_mgr: *mut cam_icp_hw_mgr, mut msg_ptr: *mut u32) -> i32 {
    let mut ping_ack: *mut hfi_msg_ping_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_ping_ack);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        ping_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_ping_ack);
        ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
        rc = (0 as i32);
        ping_ack = ((msg_ptr) as *mut hfi_msg_ping_ack);
        if (!(!(ping_ack).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_ping_ack\0".as_ptr()) as *const u8), (2947 as i32), ((b"Empty ping ack message\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ctx_info = ((((core::ptr::read_unaligned(((&raw mut (*(ping_ack)).user_data)) as *const u64)) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_info);
        if (!(!(ctx_info).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_ping_ack\0".as_ptr()) as *const u8), (2954 as i32), ((b"Invalid ctx_info\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!((((generic_test_bit((((*(ctx_info)).ctx_id) as u64), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_bitmap)) as *mut u64)) as *const u64))) as i32)) != 0)) {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_process_msg_ping_ack\0".as_ptr()) as *const u8), (2960 as i32), ((b"ctx data is released before accessing it, ctx_id: %u\0".as_ptr()) as *const u8), (*(ctx_info)).ctx_id);
 };
            break '__lbl_end;
        }
        ctx_data = (*(ctx_info)).ctx_data;
        if (!(!(ctx_data).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_ping_ack\0".as_ptr()) as *const u8), (2966 as i32), ((b"Invalid ctx_data, ctx_id: %d\0".as_ptr()) as *const u8), (*(ctx_info)).ctx_id);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*(ctx_data)).state) == ((((1 as i32)) as u32))) {
            complete((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
        }
    } // label: end
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 2979
unsafe extern "C" fn cam_icp_mgr_process_ipebps_indirect_ack_msg(mut hw_mgr: *mut cam_icp_hw_mgr, mut msg_ptr: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    match (((*(msg_ptr).wrapping_offset(((2 as i32)) as isize))) as i128) {
        5 | 1 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_ipebps_indirect_ack_msg\0".as_ptr()) as *const u8), (2988 as i32), ((b"received IPE/BPS_CONFIG_IO:\0".as_ptr()) as *const u8));
 };
}
 };
            rc = cam_icp_mgr_process_msg_config_io(hw_mgr, msg_ptr);
            if (rc) != 0 {
                return rc;
            }
            break '__kf_sw_1;
        },
        6 | 2 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_ipebps_indirect_ack_msg\0".as_ptr()) as *const u8), (2995 as i32), ((b"received IPE/BPS_FRAME_PROCESS:\0".as_ptr()) as *const u8));
 };
}
 };
            rc = cam_icp_mgr_process_msg_frame_process(hw_mgr, msg_ptr);
            if (rc) != 0 {
                return rc;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_ipebps_indirect_ack_msg\0".as_ptr()) as *const u8), (3002 as i32), ((b"Invalid opcode : %u\0".as_ptr()) as *const u8), (*(msg_ptr).wrapping_offset(((2 as i32)) as isize)));
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 3009
#[inline(always)]
unsafe extern "C" fn cam_icp_mgr_process_msg_ofe_config_io(mut hw_mgr: *mut cam_icp_hw_mgr, mut msg_ptr: *mut u32) -> i32 {
    let mut ioconfig_ack: *mut hfi_msg_dev_async_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_dev_async_ack);
    let mut ofe_config_ack: *mut hfi_msg_ofe_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_ofe_config);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    let mut rc: i32 = 0 as i32;
    let mut ctx_id: i32 = 0 as i32;
    '__lbl_end: {
        ioconfig_ack = ((msg_ptr) as *mut hfi_msg_dev_async_ack);
        ofe_config_ack = (((((&raw mut (*(ioconfig_ack)).msg_data_flex)) as *mut u32)) as *mut hfi_msg_ofe_config);
        rc = (0 as i32);
        ctx_info = ((((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).user_data1)) as *const u64)) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_info);
        if (!(!(ctx_info).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_ofe_config_io\0".as_ptr()) as *const u8), (3024 as i32), ((b"wrong ctx info from OFE config io response\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ctx_id = (((*(ctx_info)).ctx_id) as i32);
        ctx_data = (*(ctx_info)).ctx_data;
        if (!(!(ctx_data).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_ofe_config_io\0".as_ptr()) as *const u8), (3032 as i32), ((b"wrong ctx data from OFE config io response, ctx_id: %u\0".as_ptr()) as *const u8), ctx_id);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (*(ctx_info)).need_lock {
            mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
        }
        if (!((((generic_test_bit(((ctx_id) as u64), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_bitmap)) as *mut u64)) as *const u64))) as i32)) != 0)) {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_process_msg_ofe_config_io\0".as_ptr()) as *const u8), (3041 as i32), ((b"ctx data is released before accessing it, ctx_id: %u\0".as_ptr()) as *const u8), ctx_id);
 };
            break '__lbl_end;
        }
        if (core::ptr::read_unaligned(((&raw mut (*(ofe_config_ack)).rc)) as *const u32)) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg_ofe_config_io\0".as_ptr()) as *const u8), (3049 as i32), ((b"rc : %u, error type: %u error: [%s] opcode :%u\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(ofe_config_ack)).rc)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32), cam_icp_error_handle_id_to_type(core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32)), core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).opcode)) as *const u32));
 };
            rc = ((5 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_msg_ofe_config_io\0".as_ptr()) as *const u8), (3055 as i32), ((b"%s: received OFE config io response\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
        complete((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
    } // label: end
    if (*(ctx_info)).need_lock {
        mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 3065
unsafe extern "C" fn cam_icp_mgr_process_ofe_direct_ack_msg(mut hw_mgr: *mut cam_icp_hw_mgr, mut msg_ptr: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx_id: u32 = 0 as u32;
    let mut ioconfig_ack: *mut hfi_msg_dev_async_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_dev_async_ack);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    '__lbl_end: {
        rc = (0 as i32);
        ioconfig_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_dev_async_ack);
        ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
        ioconfig_ack = ((msg_ptr) as *mut hfi_msg_dev_async_ack);
        ctx_id = ((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).user_data2)) as *const u64)) as u32);
        if (!((((generic_test_bit(((ctx_id) as u64), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_bitmap)) as *mut u64)) as *const u64))) as i32)) != 0)) {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_process_ofe_direct_ack_msg\0".as_ptr()) as *const u8), (3080 as i32), ((b"ctx data is released before accessing it, ctx_id: %u\0".as_ptr()) as *const u8), ctx_id);
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ctx_data = ((((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).user_data1)) as *const u64)) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data);
        match (((*(msg_ptr).wrapping_offset(((2 as i32)) as isize))) as i128) {
            3 => '__kf_sw_1: {
                {
                    if cam_presil_mode_enabled() {
                        if (atomic_read((((((&raw mut (*(hw_mgr)).frame_in_process)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                            if (((((*(hw_mgr)).frame_in_process_ctx_id) as u32)) == ((*(ctx_data)).ctx_id)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_icp_mgr_process_ofe_direct_ack_msg\0".as_ptr()) as *const u8), (3093 as i32), ((b"presil: frame process abort ctx %d\0".as_ptr()) as *const u8), (*(hw_mgr)).frame_in_process_ctx_id);
 };
}
 };
                                (*(hw_mgr)).frame_in_process_ctx_id = ((1 as i32)).wrapping_neg();
                                atomic_set((((&raw mut (*(hw_mgr)).frame_in_process)) as *mut atomic_t), (0 as i32));
                                up_write((((&raw mut (frame_in_process_sem))) as *mut rw_semaphore));
                            } else {
                                { cam_print_log((3 as i32), (27 as i32), (2 as i32), ((b"cam_icp_mgr_process_ofe_direct_ack_msg\0".as_ptr()) as *const u8), (3100 as i32), ((b"presil: abort mismatch %d %d\0".as_ptr()) as *const u8), (*(hw_mgr)).frame_in_process_ctx_id, (*(ctx_data)).ctx_id);
 };
                            }
                        }
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_ofe_direct_ack_msg\0".as_ptr()) as *const u8), (3106 as i32), ((b"received OFE Abort done msg ctx_state: %u\0".as_ptr()) as *const u8), (*(ctx_data)).state);
 };
}
 };
                    complete((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
                    break '__kf_sw_1;
                }
            },
            4 => '__kf_sw_1: {
                {
                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_ofe_direct_ack_msg\0".as_ptr()) as *const u8), (3111 as i32), ((b"received OFE destroy done msg: %u\0".as_ptr()) as *const u8), (*(ctx_data)).state);
 };
}
 };
                    if (((((*(ctx_data)).state) == ((((3 as i32)) as u32)))) || ((((*(ctx_data)).state) == ((((1 as i32)) as u32))))) {
                        complete((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
                    }
                    break '__kf_sw_1;
                }
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_ofe_direct_ack_msg\0".as_ptr()) as *const u8), (3119 as i32), ((b"Invalid opcode : %u\0".as_ptr()) as *const u8), (*(msg_ptr).wrapping_offset(((2 as i32)) as isize)));
 };
                return ((22 as i32)).wrapping_neg();
            },
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 3127
unsafe extern "C" fn cam_icp_mgr_process_ofe_indirect_ack_msg(mut hw_mgr: *mut cam_icp_hw_mgr, mut msg_ptr: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    match (((*(msg_ptr).wrapping_offset(((2 as i32)) as isize))) as i128) {
        1 => '__kf_sw_1: {
            {
                rc = cam_icp_mgr_process_msg_ofe_config_io(hw_mgr, msg_ptr);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_ofe_indirect_ack_msg\0".as_ptr()) as *const u8), (3141 as i32), ((b"received OFE_FRAME_PROCESS:\0".as_ptr()) as *const u8));
 };
}
 };
            rc = cam_icp_mgr_process_msg_frame_process(hw_mgr, msg_ptr);
            if (rc) != 0 {
                return rc;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_ofe_indirect_ack_msg\0".as_ptr()) as *const u8), (3148 as i32), ((b"Invalid opcode : %u\0".as_ptr()) as *const u8), (*(msg_ptr).wrapping_offset(((2 as i32)) as isize)));
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 3155
unsafe extern "C" fn cam_icp_mgr_process_direct_ack_msg(mut hw_mgr: *mut cam_icp_hw_mgr, mut msg_ptr: *mut u32) -> i32 {
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut ioconfig_ack: *mut hfi_msg_dev_async_ack = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_dev_async_ack);
    let mut rc: i32 = (0 as i32);
    if (!(!(msg_ptr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(msg_ptr).wrapping_offset(((2 as i32)) as isize))) as i128) {
        7 | 3 => '__kf_sw_1: {
            ioconfig_ack = ((msg_ptr) as *mut hfi_msg_dev_async_ack);
            ctx_data = ((((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).user_data1)) as *const u64)) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data);
            if cam_presil_mode_enabled() {
                if (atomic_read((((((&raw mut (*(hw_mgr)).frame_in_process)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                    if (((((*(hw_mgr)).frame_in_process_ctx_id) as u32)) == ((*(ctx_data)).ctx_id)) {
                        { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_icp_mgr_process_direct_ack_msg\0".as_ptr()) as *const u8), (3176 as i32), ((b"%s: presil: frame process abort\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
                        (*(hw_mgr)).frame_in_process_ctx_id = ((1 as i32)).wrapping_neg();
                        atomic_set((((&raw mut (*(hw_mgr)).frame_in_process)) as *mut atomic_t), (0 as i32));
                        up_write((((&raw mut (frame_in_process_sem))) as *mut rw_semaphore));
                    } else {
                        { cam_print_log((3 as i32), (27 as i32), (2 as i32), ((b"cam_icp_mgr_process_direct_ack_msg\0".as_ptr()) as *const u8), (3184 as i32), ((b"%s: presil: abort mismatch frame_in_process_ctx_id: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(hw_mgr)).frame_in_process_ctx_id);
 };
                    }
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_direct_ack_msg\0".as_ptr()) as *const u8), (3190 as i32), ((b"%s: received ABORT: ctx_state =%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).state);
 };
}
 };
            complete((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
            break '__kf_sw_1;
        },
        8 | 4 => '__kf_sw_1: {
            ioconfig_ack = ((msg_ptr) as *mut hfi_msg_dev_async_ack);
            ctx_data = ((((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).user_data1)) as *const u64)) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data);
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_direct_ack_msg\0".as_ptr()) as *const u8), (3199 as i32), ((b"%s: received DESTROY: ctx_state =%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).state);
 };
}
 };
            if (((((*(ctx_data)).state) == ((((3 as i32)) as u32)))) || ((((*(ctx_data)).state) == ((((1 as i32)) as u32))))) {
                complete((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
            }
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            ioconfig_ack = ((msg_ptr) as *mut hfi_msg_dev_async_ack);
            ctx_data = ((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).user_data1)) as *const u64)) as *mut cam_icp_hw_ctx_data);
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_direct_ack_msg\0".as_ptr()) as *const u8), (3214 as i32), ((b"%s: received\nMAP ACK:ctx_state =%d\nfailed with err_no = [%u] err_type = [%s]\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).state, core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32), cam_icp_error_handle_id_to_type(core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32)));
 };
}
 };
            complete((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            ioconfig_ack = ((msg_ptr) as *mut hfi_msg_dev_async_ack);
            ctx_data = ((core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).user_data1)) as *const u64)) as *mut cam_icp_hw_ctx_data);
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_direct_ack_msg\0".as_ptr()) as *const u8), (3226 as i32), ((b"%s: received UNMAP ACK:ctx_state =%d\nfailed with err_no = [%u] err_type = [%s]\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).state, core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32), cam_icp_error_handle_id_to_type(core::ptr::read_unaligned(((&raw mut (*(ioconfig_ack)).err_type)) as *const u32)));
 };
}
 };
            complete((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_direct_ack_msg\0".as_ptr()) as *const u8), (3231 as i32), ((b"Invalid opcode : %u\0".as_ptr()) as *const u8), (*(msg_ptr).wrapping_offset(((2 as i32)) as isize)));
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 3237
unsafe extern "C" fn cam_icp_mgr_trigger_recovery(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut found_active: bool = ((0 as i32)) != 0;
    let mut sfr_buffer: *mut sfr_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sfr_buf);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut icp_err_evt: cam_icp_hw_error_evt_data = { let mut __init: cam_icp_hw_error_evt_data = core::mem::zeroed();
__init.req_id = (0 as u64);
__init };
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_trigger_recovery\0".as_ptr()) as *const u8), (3245 as i32), ((b"[%s] Enter\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    if (atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_trigger_recovery\0".as_ptr()) as *const u8), (3248 as i32), ((b"%s SSR is set\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return rc;
    }
    atomic_set((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t), (1 as i32));
    cam_icp_mgr_dev_get_gdsc_control(hw_mgr);
    sfr_buffer = (((((*(hw_mgr)).hfi_mem).sfr_buf).kva) as *mut sfr_buf);
    { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_trigger_recovery\0".as_ptr()) as *const u8), (3257 as i32), ((b"[%s] hw_mgr[%u] SFR:%s\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(hw_mgr)).hw_mgr_id, (((&raw mut (*(sfr_buffer)).msg)) as *mut u8));
 };
    cam_icp_dump_debug_info(hw_mgr, ((0 as i32)) != 0);
    cam_icp_mgr_dump_active_req_info(hw_mgr);
    mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    {
        ctx_data = { {
}
((((((((*((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_icp_hw_ctx_data = { {
}
(((((((((*(ctx_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) }; ctx_data = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ctx_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
            if (((*(ctx_data)).state) != ((((2 as i32)) as u32))) {
                mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
                continue '__kf_loop_1;
            }
            (icp_err_evt).err_type = (((1 as i32)) as u32);
            (((*(ctx_data)).ctxt_event_cb).unwrap_unchecked())((*(ctx_data)).context_priv, (((1 as i32)) as u32), (((((&raw mut (icp_err_evt))) as *mut cam_icp_hw_error_evt_data)) as *mut core::ffi::c_void));
            mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
            found_active = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
    }
    if (!(found_active)) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_trigger_recovery\0".as_ptr()) as *const u8), (3281 as i32), ((b"[%s] Fail to report system failure to userspace due to no active ctx\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
    }
    if (((!((atomic_read((((((&raw mut (*(hw_mgr)).load_in_process)) as *mut atomic_t)) as *const atomic_t))) != 0))) && ((atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        rc = cam_icp_mgr_restart_icp(hw_mgr);
        if (!((rc) != 0)) {
            atomic_set((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t), (0 as i32));
        }
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_trigger_recovery\0".as_ptr()) as *const u8), (3295 as i32), ((b"[%s] recovery success: %s\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (if (!((atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0)) { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    }
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
}

// source line 3302
unsafe extern "C" fn cam_icp_mgr_process_fatal_error(mut hw_mgr: *mut cam_icp_hw_mgr, mut msg_ptr: *mut u32) -> i32 {
    let mut event_notify: *mut hfi_msg_event_notify = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_event_notify);
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_fatal_error\0".as_ptr()) as *const u8), (3308 as i32), ((b"%s: Enter\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    event_notify = ((msg_ptr) as *mut hfi_msg_event_notify);
    if (!(!(event_notify).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_fatal_error\0".as_ptr()) as *const u8), (3312 as i32), ((b"[%s] Empty event message\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_fatal_error\0".as_ptr()) as *const u8), (3318 as i32), ((b"[%s] evt_id: %u evt_data1: %u evt_data2: %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(event_notify)).event_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(event_notify)).event_data1)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(event_notify)).event_data2)) as *const u32));
 };
}
 };
    if ((core::ptr::read_unaligned(((&raw mut (*(event_notify)).event_id)) as *const u32)) == ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_mgr_process_fatal_error\0".as_ptr()) as *const u8), (3322 as i32), ((b"[%s] received HFI_EVENT_SYS_ERROR\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        if ((core::ptr::read_unaligned(((&raw mut (*(event_notify)).event_data1)) as *const u32)) == ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_fatal_error\0".as_ptr()) as *const u8), (3325 as i32), ((b"[%s] received HFI_ERR_SYS_FATAL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            {
                __kabi_asm_camera_c0_cam_icp_hw_mgr_8();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
        rc = cam_icp_mgr_trigger_recovery(hw_mgr);
    }
    return rc;
}

// source line 3334
unsafe extern "C" fn cam_icp_mgr_process_dbg_buf(mut hw_mgr: *mut cam_icp_hw_mgr) {
    let mut msg_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut pkt_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut dbg_msg: *mut hfi_msg_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_debug);
    let mut read_in_words: u32 = 0 as u32;
    let mut remain_len: u32 = 0 as u32;
    let mut pre_remain_len: u32 = 0 as u32;
    let mut buf_word_size: u32 = 0 as u32;
    let mut pre_buf_word_size: u32 = 0 as u32;
    let mut timestamp: u64 = 0 as u64;
    let mut msg_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dbg_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_buf: {
        msg_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        pkt_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        dbg_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_debug);
        read_in_words = (0 as u32);
        pre_remain_len = (0 as u32);
        buf_word_size = (((4096 as i32)) as u32);
        pre_buf_word_size = (0 as u32);
        timestamp = (0 as u64);
        dbg_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        rc = (0 as i32);
        if (!(!(hw_mgr).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_dbg_buf\0".as_ptr()) as *const u8), (3348 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
            return;
        }
        dbg_buf = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((16384 as u64), (3264 as u32), ((b"cam_icp_mgr_process_dbg_buf\0".as_ptr()) as *const u8), (3352 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((16384 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((16384 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof((((4096 as i32)) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof((((4096 as i32)) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut u32);
        if (!(!(dbg_buf).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_dbg_buf\0".as_ptr()) as *const u8), (3354 as i32), ((b"%s Failed to allocate dbg_buf\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            return;
        }
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                rc = hfi_read_message((*(hw_mgr)).hfi_handle, (dbg_buf).wrapping_offset((((pre_remain_len) >> (((2 as i32)) as u32))) as isize), (((2 as i32)) as u8), ((buf_word_size) as u64), (((&raw mut (read_in_words))) as *mut u32));
                if (rc) != 0 {
                    break '__lbl_free_buf;
                }
                remain_len = ((pre_remain_len).wrapping_add(((read_in_words) << (((2 as i32)) as u32))));
                pre_remain_len = (0 as u32);
                pre_buf_word_size = buf_word_size;
                msg_ptr = dbg_buf;
                buf_word_size = (((4096 as i32)) as u32);
                '__kf_loop_2: while (remain_len) != 0 {
                    pkt_ptr = msg_ptr;
                    if ((pkt_ptr) >= ((dbg_buf).wrapping_offset(((4096 as i32)) as isize))) {
                        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_process_dbg_buf\0".as_ptr()) as *const u8), (3377 as i32), ((b"Error message: pkt_ptr:%p overflows assigned memory for dbg_buf: %p\0".as_ptr()) as *const u8), pkt_ptr, dbg_buf);
 };
                        break '__lbl_free_buf;
                    }
                    if ((((remain_len) > ((((16384 as i32)) as u32)))) || ((((*(pkt_ptr).wrapping_offset(((1 as i32)) as isize))) != ((((131075 as i32)) as u32))))) {
                        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_process_dbg_buf\0".as_ptr()) as *const u8), (3387 as i32), ((b"Error message: remain_len:%u, dbg_buf:%p pkt_ptr:%p pkt_size:%u pkt_type:0x%x read_in_words:%d\0".as_ptr()) as *const u8), remain_len, dbg_buf, pkt_ptr, (*(pkt_ptr).wrapping_offset(((0 as i32)) as isize)), (*(pkt_ptr).wrapping_offset(((1 as i32)) as isize)), read_in_words);
 };
                        break '__lbl_free_buf;
                    }
                    if ((remain_len) < ((*(pkt_ptr).wrapping_offset(((0 as i32)) as isize)))) {
                        memcpy(((dbg_buf) as *mut core::ffi::c_void), ((msg_ptr) as *const core::ffi::c_void), ((remain_len) as u64));
                        pre_remain_len = remain_len;
                        { let __old = buf_word_size; let __nv = __old.wrapping_sub(((pre_remain_len) >> (((2 as i32)) as u32))); buf_word_size = __nv; __nv };
                        break '__kf_loop_2;
                    }
                    if (((*(pkt_ptr).wrapping_offset(((1 as i32)) as isize))) == ((((131075 as i32)) as u32))) {
                        dbg_msg = ((pkt_ptr) as *mut hfi_msg_debug);
                        msg_data = (((((&raw mut (*(dbg_msg)).msg_data_flex)) as *mut [u8; 0])) as *mut u8);
                        timestamp = ((((((((core::ptr::read_unaligned(((&raw mut (*(dbg_msg)).timestamp_hi)) as *const u32)) as u64)) << (((32 as i32)) as u32))) | (((core::ptr::read_unaligned(((&raw mut (*(dbg_msg)).timestamp_lo)) as *const u32)) as u64)))) >> (((16 as i32)) as u32));
                        trace_cam_icp_fw_dbg(msg_data, { let __a: u64 = timestamp; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
                        if (!(((*(hw_mgr)).icp_dbg_lvl) != 0)) {
                            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_dbg_buf\0".as_ptr()) as *const u8), (3413 as i32), ((b"[%s]: FW_DBG:%s\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), msg_data);
 };
}
 };
                        }
                    }
                    { let __old = remain_len; let __nv = __old.wrapping_sub((*(pkt_ptr).wrapping_offset(((0 as i32)) as isize))); remain_len = __nv; __nv };
                    if ((remain_len) > ((0 as u32))) {
                        { let __old = msg_ptr; let __nv = __old.wrapping_offset(((((*(pkt_ptr).wrapping_offset(((0 as i32)) as isize))) >> (((2 as i32)) as u32))) as isize); msg_ptr = __nv; __nv };
                    } else {
                        break '__kf_loop_2;
                    }
                }
            }
            if !(((read_in_words) >= (pre_buf_word_size))) { break '__kf_loop_1; }
        }
    } // label: free_buf
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((dbg_buf) as *const core::ffi::c_void)); } } else { { kvfree(((dbg_buf) as *const core::ffi::c_void)); } });
}

// source line 3430
unsafe extern "C" fn cam_icp_process_msg_pkt_type(mut hw_mgr: *mut cam_icp_hw_mgr, mut msg_ptr: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    match (((*(msg_ptr).wrapping_offset(((1 as i32)) as isize))) as i128) {
        131073 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_msg_pkt_type\0".as_ptr()) as *const u8), (3438 as i32), ((b"[%s] received SYS_INIT_DONE\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
            complete((((&raw mut (*(hw_mgr)).icp_complete)) as *mut completion));
            break '__kf_sw_1;
        },
        131074 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_msg_pkt_type\0".as_ptr()) as *const u8), (3444 as i32), ((b"[%s] HFI_MSG_SYS_PC_PREP_DONE is received\n\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
            complete((((&raw mut (*(hw_mgr)).icp_complete)) as *mut completion));
            break '__kf_sw_1;
        },
        131078 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_msg_pkt_type\0".as_ptr()) as *const u8), (3449 as i32), ((b"[%s] received SYS_PING_ACK\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
            rc = cam_icp_mgr_process_msg_ping_ack(hw_mgr, msg_ptr);
            break '__kf_sw_1;
        },
        16908296 | 67239944 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_msg_pkt_type\0".as_ptr()) as *const u8), (3456 as i32), ((b"[%s] received IPE/BPS/OFE CREATE_HANDLE_ACK\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
            rc = cam_icp_mgr_process_msg_create_handle(hw_mgr, msg_ptr);
            break '__kf_sw_1;
        },
        16908302 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_msg_pkt_type\0".as_ptr()) as *const u8), (3462 as i32), ((b"[%s] received IPE/BPS ASYNC_INDIRECT_ACK\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
            rc = cam_icp_mgr_process_ipebps_indirect_ack_msg(hw_mgr, msg_ptr);
            break '__kf_sw_1;
        },
        67239946 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_msg_pkt_type\0".as_ptr()) as *const u8), (3468 as i32), ((b"[%s] received OFE ASYNC DIRECT COMMAND ACK\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
            rc = cam_icp_mgr_process_ofe_direct_ack_msg(hw_mgr, msg_ptr);
            break '__kf_sw_1;
        },
        67239950 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_msg_pkt_type\0".as_ptr()) as *const u8), (3474 as i32), ((b"[%s] received OFE ASYNC INDIRECT COMMAND ACK\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
            rc = cam_icp_mgr_process_ofe_indirect_ack_msg(hw_mgr, msg_ptr);
            break '__kf_sw_1;
        },
        16908298 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_msg_pkt_type\0".as_ptr()) as *const u8), (3479 as i32), ((b"[%s] received ASYNC_DIRECT_ACK\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
            rc = cam_icp_mgr_process_direct_ack_msg(hw_mgr, msg_ptr);
            break '__kf_sw_1;
        },
        131080 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_msg_pkt_type\0".as_ptr()) as *const u8), (3484 as i32), ((b"[%s] received EVENT_NOTIFY\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
            rc = cam_icp_mgr_process_fatal_error(hw_mgr, msg_ptr);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_process_msg_pkt_type\0".as_ptr()) as *const u8), (3488 as i32), ((b"[%s] failed in processing evt notify\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            }
            break '__kf_sw_1;
        },
        50464769 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_msg_pkt_type\0".as_ptr()) as *const u8), (3492 as i32), ((b"received DBG_SYNX_TEST\0".as_ptr()) as *const u8));
 };
}
 };
            complete((((&raw mut (*(hw_mgr)).icp_complete)) as *mut completion));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_process_msg_pkt_type\0".as_ptr()) as *const u8), (3498 as i32), ((b"[%s] invalid msg : %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(msg_ptr).wrapping_offset(((1 as i32)) as isize)));
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 3505
unsafe extern "C" fn cam_icp_mgr_process_msg(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut read_in_words: u32 = (0 as u32);
    let mut remain_len: u32 = 0 as u32;
    let mut pre_remain_len: u32 = (0 as u32);
    let mut msg_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut buf_word_size: u32 = (((512 as i32)) as u32);
    let mut pre_buf_word_size: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (!(!(hw_mgr).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg\0".as_ptr()) as *const u8), (3515 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            rc = hfi_read_message((*(hw_mgr)).hfi_handle, ((((&raw mut (*(hw_mgr)).msg_buf)) as *mut u32)).wrapping_offset((((pre_remain_len) >> (((2 as i32)) as u32))) as isize), (((1 as i32)) as u8), ((buf_word_size) as u64), (((&raw mut (read_in_words))) as *mut u32));
            if (rc) != 0 {
                if ((rc) != (((42 as i32)).wrapping_neg())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_msg\0".as_ptr()) as *const u8), (3525 as i32), ((b"Unable to read msg q rc %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
                }
                break '__kf_loop_1;
            }
            remain_len = ((pre_remain_len).wrapping_add(((read_in_words) << (((2 as i32)) as u32))));
            pre_remain_len = (0 as u32);
            pre_buf_word_size = buf_word_size;
            msg_ptr = (((&raw mut (*(hw_mgr)).msg_buf)) as *mut u32);
            buf_word_size = (((512 as i32)) as u32);
            '__kf_loop_2: while (remain_len) != 0 {
                if ((remain_len) < ((*(msg_ptr).wrapping_offset(((0 as i32)) as isize)))) {
                    memcpy((((((&raw mut (*(hw_mgr)).msg_buf)) as *mut u32)) as *mut core::ffi::c_void), ((msg_ptr) as *const core::ffi::c_void), ((remain_len) as u64));
                    pre_remain_len = remain_len;
                    { let __old = buf_word_size; let __nv = __old.wrapping_sub(((pre_remain_len) >> (((2 as i32)) as u32))); buf_word_size = __nv; __nv };
                    break '__kf_loop_2;
                }
                rc = cam_icp_process_msg_pkt_type(hw_mgr, msg_ptr);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_msg\0".as_ptr()) as *const u8), (3551 as i32), ((b"Failed to process MSG\0".as_ptr()) as *const u8));
 };
                }
                { let __old = remain_len; let __nv = __old.wrapping_sub((*(msg_ptr).wrapping_offset(((0 as i32)) as isize))); remain_len = __nv; __nv };
                if ((remain_len) > ((0 as u32))) {
                    { let __old = msg_ptr; let __nv = __old.wrapping_offset(((((*(msg_ptr).wrapping_offset(((0 as i32)) as isize))) >> (((2 as i32)) as u32))) as isize); msg_ptr = __nv; __nv };
                } else {
                    break '__kf_loop_2;
                }
            }
        }
        if !(((read_in_words) >= (pre_buf_word_size))) { break '__kf_loop_1; }
    }
    return rc;
}

// source line 3565
unsafe extern "C" fn cam_icp_mgr_process_cb(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut task_data: *mut hfi_msg_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_work_data);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut rc: i32 = (0 as i32);
    if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_cb\0".as_ptr()) as *const u8), (3572 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    task_data = ((data) as *mut hfi_msg_work_data);
    hw_mgr = ((r#priv) as *mut cam_icp_hw_mgr);
    rc = cam_icp_mgr_process_msg(hw_mgr);
    if (((rc) != 0) && (((rc) != (((42 as i32)).wrapping_neg())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_cb\0".as_ptr()) as *const u8), (3581 as i32), ((b"Failed to process MSG\0".as_ptr()) as *const u8));
 };
    }
    cam_icp_mgr_process_dbg_buf(hw_mgr);
    if (*(task_data)).recover {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_icp_mgr_process_cb\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_cb\0".as_ptr()) as *const u8), (3586 as i32), ((b"issuing device recovery...\0".as_ptr()) as *const u8));
 };
 };
        rc = cam_icp_mgr_trigger_recovery(hw_mgr);
    }
    return rc;
}

// source line 3593
unsafe extern "C" fn cam_icp_hw_mgr_cb(mut data: *mut core::ffi::c_void, mut recover: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((data) as *mut cam_icp_hw_mgr);
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut task_data: *mut hfi_msg_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_msg_work_data);
    if (!(!(data).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_cb\0".as_ptr()) as *const u8), (3602 as i32), ((b"irq cb data is NULL\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(hw_mgr)).hw_mgr_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    task = cam_req_mgr_workq_get_task((*(hw_mgr)).msg_work);
    if (!(!(task).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_cb\0".as_ptr()) as *const u8), (3609 as i32), ((b"no empty task\0".as_ptr()) as *const u8));
 };
        spin_unlock_irqrestore((((&raw mut (*(hw_mgr)).hw_mgr_lock)) as *mut spinlock), flags);
        return ((12 as i32)).wrapping_neg();
    }
    task_data = (((*(task)).payload) as *mut hfi_msg_work_data);
    (*(task_data)).data = ((hw_mgr) as *mut core::ffi::c_void);
    (*(task_data)).recover = recover;
    (*(task_data)).r#type = (((2 as i32)) as u32);
    (*(task)).process_cb = Some(cam_icp_mgr_process_cb);
    rc = cam_req_mgr_workq_enqueue_task(task, ((hw_mgr) as *mut core::ffi::c_void), (0 as i32));
    spin_unlock_irqrestore((((&raw mut (*(hw_mgr)).hw_mgr_lock)) as *mut spinlock), flags);
    return rc;
}

// source line 3626
unsafe extern "C" fn cam_icp_free_fw_mem(mut hw_mgr: *mut cam_icp_hw_mgr) {
    if (*(hw_mgr)).icp_use_pil {
        return;
    }
    if cam_presil_mode_enabled() {
        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_free_fw_mem\0".as_ptr()) as *const u8), (3633 as i32), ((b"PRESIL-ICP-B2B-HFI-INIT No Shutdown No Deinit No HFIfreeMem\0".as_ptr()) as *const u8));
 };
        return;
    }
    cam_smmu_dealloc_firmware((*(hw_mgr)).iommu_hdl);
}

// source line 3640
unsafe extern "C" fn cam_icp_free_hfi_mem(mut hw_mgr: *mut cam_icp_hw_mgr) {
    let mut rc: i32 = 0 as i32;
    cam_icp_free_fw_mem(hw_mgr);
    if ((*(hw_mgr)).hfi_mem).fw_uncached_region {
        rc = cam_mem_mgr_free_memory_region((((&raw mut ((*(hw_mgr)).hfi_mem).fw_uncached_generic)) as *mut cam_mem_mgr_memory_desc));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_free_hfi_mem\0".as_ptr()) as *const u8), (3651 as i32), ((b"[%s] failed to unreserve fwuncached region\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        }
        ((*(hw_mgr)).hfi_mem).fw_uncached_region = ((0 as i32)) != 0;
    } else {
        rc = cam_mem_mgr_free_memory_region((((&raw mut ((*(hw_mgr)).hfi_mem).sec_heap)) as *mut cam_mem_mgr_memory_desc));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_free_hfi_mem\0".as_ptr()) as *const u8), (3657 as i32), ((b"[%s] failed to unreserve sec heap\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        }
        cam_mem_mgr_release_mem((((&raw mut ((*(hw_mgr)).hfi_mem).qtbl)) as *mut cam_mem_mgr_memory_desc));
        cam_mem_mgr_release_mem((((&raw mut ((*(hw_mgr)).hfi_mem).cmd_q)) as *mut cam_mem_mgr_memory_desc));
        cam_mem_mgr_release_mem((((&raw mut ((*(hw_mgr)).hfi_mem).msg_q)) as *mut cam_mem_mgr_memory_desc));
        cam_mem_mgr_release_mem((((&raw mut ((*(hw_mgr)).hfi_mem).dbg_q)) as *mut cam_mem_mgr_memory_desc));
        cam_mem_mgr_release_mem((((&raw mut ((*(hw_mgr)).hfi_mem).sfr_buf)) as *mut cam_mem_mgr_memory_desc));
    }
    cam_smmu_unmap_phy_mem_region((*(hw_mgr)).iommu_hdl, (((5 as i32)) as u32), (0 as u32));
    if (*(hw_mgr)).fw_based_sys_caching {
        cam_smmu_unmap_phy_mem_region((*(hw_mgr)).iommu_hdl, (((7 as i32)) as u32), (((5 as i32)) as u32));
    }
    if (*(hw_mgr)).synx_signaling_en {
        cam_smmu_unmap_phy_mem_region((*(hw_mgr)).iommu_hdl, (((6 as i32)) as u32), (((3 as i32)) as u32));
        cam_smmu_unmap_phy_mem_region((*(hw_mgr)).iommu_hdl, (((7 as i32)) as u32), (((1 as i32)) as u32));
        cam_smmu_unmap_phy_mem_region((*(hw_mgr)).iommu_hdl, (((7 as i32)) as u32), (((2 as i32)) as u32));
        cam_smmu_unmap_phy_mem_region((*(hw_mgr)).iommu_hdl, (((7 as i32)) as u32), (((4 as i32)) as u32));
    }
}

// source line 3685
unsafe extern "C" fn cam_icp_alloc_secheap_mem(mut hw_mgr: *mut cam_icp_hw_mgr, mut secheap: *mut cam_mem_mgr_memory_desc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut alloc: cam_mem_mgr_request_desc = core::mem::zeroed::<cam_mem_mgr_request_desc>();
    let mut out: cam_mem_mgr_memory_desc = core::mem::zeroed::<cam_mem_mgr_memory_desc>();
    let mut secheap_info: cam_smmu_region_info = core::mem::zeroed::<cam_smmu_region_info>();
    rc = cam_smmu_get_region_info((*(hw_mgr)).iommu_hdl, (((4 as i32)) as u32), (((&raw mut (secheap_info))) as *mut cam_smmu_region_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_alloc_secheap_mem\0".as_ptr()) as *const u8), (3696 as i32), ((b"[%s] Unable to get secheap memory info\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return rc;
    }
    (alloc).size = (secheap_info).iova_len;
    (alloc).align = (0 as u64);
    (alloc).flags = (0 as u32);
    (alloc).smmu_hdl = (*(hw_mgr)).iommu_hdl;
    rc = cam_mem_mgr_reserve_memory_region((((&raw mut (alloc))) as *mut cam_mem_mgr_request_desc), (((4 as i32)) as u32), (((&raw mut (out))) as *mut cam_mem_mgr_memory_desc));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_alloc_secheap_mem\0".as_ptr()) as *const u8), (3708 as i32), ((b"[%s] Unable to reserve secheap memory\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return rc;
    }
    (*(secheap)) = out;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_alloc_secheap_mem\0".as_ptr()) as *const u8), (3714 as i32), ((b"[%s] kva: %llX, iova: %x, hdl: %x, len: %lld\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (out).kva, (out).iova, (out).mem_handle, (out).len);
 };
}
 };
    return rc;
}

// source line 3719
unsafe extern "C" fn cam_icp_alloc_shared_mem(mut hw_mgr: *mut cam_icp_hw_mgr, mut size_requested: u64, mut alloc_out: *mut cam_mem_mgr_memory_desc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut alloc: cam_mem_mgr_request_desc = core::mem::zeroed::<cam_mem_mgr_request_desc>();
    let mut out: cam_mem_mgr_memory_desc = core::mem::zeroed::<cam_mem_mgr_memory_desc>();
    (alloc).size = size_requested;
    (alloc).align = (0 as u64);
    (alloc).flags = (((2049 as i32)) as u32);
    (alloc).smmu_hdl = (*(hw_mgr)).iommu_hdl;
    rc = cam_mem_mgr_request_mem((((&raw mut (alloc))) as *mut cam_mem_mgr_request_desc), (((&raw mut (out))) as *mut cam_mem_mgr_memory_desc));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_alloc_shared_mem\0".as_ptr()) as *const u8), (3735 as i32), ((b"[%s] Failed in alloc shared mem rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        return rc;
    }
    (*(alloc_out)) = out;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_alloc_shared_mem\0".as_ptr()) as *const u8), (3742 as i32), ((b"[%s] kva: %llX, iova: %x, hdl: %x, len: %lld\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (out).kva, (out).iova, (out).mem_handle, (out).len);
 };
}
 };
    return rc;
}

// source line 3747
unsafe extern "C" fn cam_icp_allocate_fw_mem(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut kvaddr: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    if (*(hw_mgr)).icp_use_pil {
        return (0 as i32);
    }
    if cam_presil_mode_enabled() {
        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_allocate_fw_mem\0".as_ptr()) as *const u8), (3758 as i32), ((b"PRESIL-ICP-B2B-HFI-INIT No Shutdown No Deinit No HFIfreeMem\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    rc = cam_smmu_alloc_firmware((*(hw_mgr)).iommu_hdl, (((&raw mut (iova))) as *mut u64), (((&raw mut (kvaddr))) as *mut u64), (((&raw mut (len))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_fw_mem\0".as_ptr()) as *const u8), (3766 as i32), ((b"[%s] Failed in alloc firmware rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        return ((12 as i32)).wrapping_neg();
    }
    (((*(hw_mgr)).hfi_mem).fw_buf).len = len;
    (((*(hw_mgr)).hfi_mem).fw_buf).kva = kvaddr;
    (((*(hw_mgr)).hfi_mem).fw_buf).iova = ((iova) as u32);
    (((*(hw_mgr)).hfi_mem).fw_buf).smmu_hdl = (*(hw_mgr)).iommu_hdl;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_allocate_fw_mem\0".as_ptr()) as *const u8), (3777 as i32), ((b"[%s], kva: %zX, iova: %llx, len: %zu\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), kvaddr, iova, len);
 };
}
 };
    return rc;
}

// source line 3782
unsafe extern "C" fn cam_icp_allocate_qdss_mem(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    rc = cam_smmu_map_phy_mem_region((*(hw_mgr)).iommu_hdl, (((5 as i32)) as u32), (0 as u32), (((&raw mut (iova))) as *mut u64), (((&raw mut (len))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_qdss_mem\0".as_ptr()) as *const u8), (3792 as i32), ((b"[%s] Failed in alloc qdss mem rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        return rc;
    }
    (((*(hw_mgr)).hfi_mem).qdss_buf).len = len;
    (((*(hw_mgr)).hfi_mem).qdss_buf).iova = ((iova) as u32);
    (((*(hw_mgr)).hfi_mem).qdss_buf).smmu_hdl = (*(hw_mgr)).iommu_hdl;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_allocate_qdss_mem\0".as_ptr()) as *const u8), (3801 as i32), ((b"[%s] iova: %llx, len: %zu\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), iova, len);
 };
}
 };
    return rc;
}

// source line 3806
unsafe extern "C" fn cam_icp_allocate_llcc_register_mem(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    rc = cam_smmu_map_phy_mem_region((*(hw_mgr)).iommu_hdl, (((7 as i32)) as u32), (((5 as i32)) as u32), (((&raw mut (iova))) as *mut u64), (((&raw mut (len))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_llcc_register_mem\0".as_ptr()) as *const u8), (3817 as i32), ((b"[%s] Failed in alloc llcc mem rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        return rc;
    }
    (((*(hw_mgr)).hfi_mem).llcc_reg).len = len;
    (((*(hw_mgr)).hfi_mem).llcc_reg).iova = ((iova) as u32);
    (((*(hw_mgr)).hfi_mem).llcc_reg).smmu_hdl = (*(hw_mgr)).iommu_hdl;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_allocate_llcc_register_mem\0".as_ptr()) as *const u8), (3826 as i32), ((b"[%s] iova: %llx, len: %zu\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), iova, len);
 };
}
 };
    return rc;
}

// source line 3831
unsafe extern "C" fn cam_icp_allocate_global_sync_mem(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    rc = cam_smmu_map_phy_mem_region((*(hw_mgr)).iommu_hdl, (((6 as i32)) as u32), (((3 as i32)) as u32), (((&raw mut (iova))) as *mut u64), (((&raw mut (len))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_global_sync_mem\0".as_ptr()) as *const u8), (3843 as i32), ((b"[%s] Failed in allocating global sync ipc mem rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        return rc;
    }
    (((*(hw_mgr)).hfi_mem).fw_uncached_global_sync).len = len;
    (((*(hw_mgr)).hfi_mem).fw_uncached_global_sync).iova = ((iova) as u32);
    (((*(hw_mgr)).hfi_mem).fw_uncached_global_sync).smmu_hdl = (*(hw_mgr)).iommu_hdl;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_allocate_global_sync_mem\0".as_ptr()) as *const u8), (3852 as i32), ((b"[%s] iova: %llx, len: %zu\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), iova, len);
 };
}
 };
    return rc;
}

// source line 3857
unsafe extern "C" fn cam_icp_allocate_device_synx_hwmutex_mem(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    rc = cam_smmu_map_phy_mem_region((*(hw_mgr)).iommu_hdl, (((7 as i32)) as u32), (((1 as i32)) as u32), (((&raw mut (iova))) as *mut u64), (((&raw mut (len))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_device_synx_hwmutex_mem\0".as_ptr()) as *const u8), (3868 as i32), ((b"Failed in allocating hwmutex mem rc %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (((*(hw_mgr)).hfi_mem).synx_hwmutex).len = len;
    (((*(hw_mgr)).hfi_mem).synx_hwmutex).iova = ((iova) as u32);
    (((*(hw_mgr)).hfi_mem).synx_hwmutex).smmu_hdl = (*(hw_mgr)).iommu_hdl;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_allocate_device_synx_hwmutex_mem\0".as_ptr()) as *const u8), (3877 as i32), ((b"[%s] iova: %llx, len: %zu\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), iova, len);
 };
}
 };
    return rc;
}

// source line 3882
unsafe extern "C" fn cam_icp_allocate_device_global_cnt_mem(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    rc = cam_smmu_map_phy_mem_region((*(hw_mgr)).iommu_hdl, (((7 as i32)) as u32), (((4 as i32)) as u32), (((&raw mut (iova))) as *mut u64), (((&raw mut (len))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_device_global_cnt_mem\0".as_ptr()) as *const u8), (3894 as i32), ((b"Failed in allocating global cntr mem rc %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (((*(hw_mgr)).hfi_mem).global_cntr).len = len;
    (((*(hw_mgr)).hfi_mem).global_cntr).iova = ((iova) as u32);
    (((*(hw_mgr)).hfi_mem).global_cntr).smmu_hdl = (*(hw_mgr)).iommu_hdl;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_allocate_device_global_cnt_mem\0".as_ptr()) as *const u8), (3903 as i32), ((b"[%s] iova: %llx, len: %zu\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), iova, len);
 };
}
 };
    return rc;
}

// source line 3908
unsafe extern "C" fn cam_icp_allocate_device_ipc_hwmutex_mem(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    rc = cam_smmu_map_phy_mem_region((*(hw_mgr)).iommu_hdl, (((7 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (iova))) as *mut u64), (((&raw mut (len))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_device_ipc_hwmutex_mem\0".as_ptr()) as *const u8), (3920 as i32), ((b"Failed in allocating hwmutex mem rc %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (((*(hw_mgr)).hfi_mem).ipc_hwmutex).len = len;
    (((*(hw_mgr)).hfi_mem).ipc_hwmutex).iova = ((iova) as u32);
    (((*(hw_mgr)).hfi_mem).ipc_hwmutex).smmu_hdl = (*(hw_mgr)).iommu_hdl;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_allocate_device_ipc_hwmutex_mem\0".as_ptr()) as *const u8), (3929 as i32), ((b"[%s] iova: %llx, len: %zu\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), iova, len);
 };
}
 };
    return rc;
}

// source line 3934
unsafe extern "C" fn cam_icp_allocate_mem_for_fence_signaling(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_unmap_global_sync: {
        '__lbl_unmap_synx_hwmutex: {
            '__lbl_unmap_ipc_mutex: {
                rc = cam_icp_allocate_global_sync_mem(hw_mgr);
                if (rc) != 0 {
                    return rc;
                }
                rc = cam_icp_allocate_device_synx_hwmutex_mem(hw_mgr);
                if (rc) != 0 {
                    break '__lbl_unmap_global_sync;
                }
                rc = cam_icp_allocate_device_ipc_hwmutex_mem(hw_mgr);
                if (rc) != 0 {
                    break '__lbl_unmap_synx_hwmutex;
                }
                rc = cam_icp_allocate_device_global_cnt_mem(hw_mgr);
                if (rc) != 0 {
                    break '__lbl_unmap_ipc_mutex;
                }
                return (0 as i32);
            } // label: unmap_ipc_mutex
            cam_smmu_unmap_phy_mem_region((*(hw_mgr)).iommu_hdl, (((7 as i32)) as u32), (((2 as i32)) as u32));
        } // label: unmap_synx_hwmutex
        cam_smmu_unmap_phy_mem_region((*(hw_mgr)).iommu_hdl, (((7 as i32)) as u32), (((1 as i32)) as u32));
    } // label: unmap_global_sync
    cam_smmu_unmap_phy_mem_region((*(hw_mgr)).iommu_hdl, (((6 as i32)) as u32), (((3 as i32)) as u32));
    return rc;
    0 as i32
}

// source line 3973
unsafe extern "C" fn cam_icp_get_io_mem_info(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut discard_iova_len: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    let mut discard_iova_start: u64 = 0 as u64;
    rc = cam_smmu_get_io_region_info((*(hw_mgr)).iommu_hdl, (((&raw mut (iova))) as *mut u64), (((&raw mut (len))) as *mut u64), (((&raw mut (discard_iova_start))) as *mut u64), (((&raw mut (discard_iova_len))) as *mut u64));
    if (rc) != 0 {
        return rc;
    }
    (((*(hw_mgr)).hfi_mem).io_mem).iova_len = len;
    (((*(hw_mgr)).hfi_mem).io_mem).iova_start = iova;
    (((*(hw_mgr)).hfi_mem).io_mem).discard_iova_start = discard_iova_start;
    (((*(hw_mgr)).hfi_mem).io_mem).discard_iova_len = discard_iova_len;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_get_io_mem_info\0".as_ptr()) as *const u8), (3990 as i32), ((b"[%s] iova: %llx, len: %zu discard iova %llx len %llx\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), iova, len, discard_iova_start, discard_iova_len);
 };
}
 };
    return rc;
}

// source line 3995
unsafe extern "C" fn cam_icp_allocate_hfi_mem(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fwuncached_region_info: cam_smmu_region_info = core::mem::zeroed::<cam_smmu_region_info>();
    let mut fwuncached_region_exists: bool = false;
    let mut qtbl_size: u64 = 0 as u64;
    let mut cmdq_size: u64 = 0 as u64;
    let mut msgq_size: u64 = 0 as u64;
    let mut dbgq_size: u64 = 0 as u64;
    let mut sfr_size: u64 = 0 as u64;
    let mut sec_heap_size: u64 = 0 as u64;
    let mut alloc: cam_mem_mgr_request_desc = core::mem::zeroed::<cam_mem_mgr_request_desc>();
    let mut out: cam_mem_mgr_memory_desc = core::mem::zeroed::<cam_mem_mgr_memory_desc>();
    let mut offset: u32 = 0 as u32;
    '__lbl_fw_alloc_failed: {
        '__lbl_qtbl_alloc_failed: {
            '__lbl_cmd_q_alloc_failed: {
                '__lbl_msg_q_alloc_failed: {
                    '__lbl_dbg_q_alloc_failed: {
                        '__lbl_sfr_buf_alloc_failed: {
                            '__lbl_sec_heap_alloc_failed: {
                                '__lbl_get_io_mem_failed: {
                                    fwuncached_region_info = { let mut __init: cam_smmu_region_info = core::mem::zeroed();
__init.iova_start = (0 as u64);
__init };
                                    fwuncached_region_exists = ((0 as i32)) != 0;
                                    rc = cam_smmu_get_region_info((*(hw_mgr)).iommu_hdl, (((1 as i32)) as u32), (((&raw mut ((*(hw_mgr)).hfi_mem).shmem)) as *mut cam_smmu_region_info));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4006 as i32), ((b"[%s] Unable to get shared memory info rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                        return rc;
                                    }
                                    rc = cam_icp_allocate_fw_mem(hw_mgr);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4013 as i32), ((b"[%s] Unable to allocate FW memory rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                        return rc;
                                    }
                                    rc = cam_icp_allocate_qdss_mem(hw_mgr);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4020 as i32), ((b"[%s] Unable to allocate qdss memory rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                        break '__lbl_fw_alloc_failed;
                                    }
                                    qtbl_size = (8192 as u64);
                                    cmdq_size = (12288 as u64);
                                    msgq_size = (12288 as u64);
                                    dbgq_size = (106496 as u64);
                                    sfr_size = (8192 as u64);
                                    sec_heap_size = (1052672 as u64);
                                    rc = cam_smmu_get_region_info((*(hw_mgr)).iommu_hdl, (((6 as i32)) as u32), (((&raw mut (fwuncached_region_info))) as *mut cam_smmu_region_info));
                                    if (!((rc) != 0)) {
                                        fwuncached_region_exists = ((1 as i32)) != 0;
                                    }
                                    if fwuncached_region_exists {
                                        (alloc).size = ((((((((((qtbl_size).wrapping_add(cmdq_size))).wrapping_add(msgq_size))).wrapping_add(dbgq_size))).wrapping_add(sfr_size))).wrapping_add(sec_heap_size));
                                        (alloc).align = (0 as u64);
                                        (alloc).flags = (((8 as i32)) as u32);
                                        (alloc).smmu_hdl = (*(hw_mgr)).iommu_hdl;
                                        rc = cam_mem_mgr_reserve_memory_region((((&raw mut (alloc))) as *mut cam_mem_mgr_request_desc), (((6 as i32)) as u32), (((&raw mut (out))) as *mut cam_mem_mgr_memory_desc));
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4058 as i32), ((b"[%s] Unable to reserve fw uncached memory rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                            break '__lbl_qtbl_alloc_failed;
                                        }
                                        ((*(hw_mgr)).hfi_mem).fw_uncached_region = ((1 as i32)) != 0;
                                        ((*(hw_mgr)).hfi_mem).fw_uncached = fwuncached_region_info;
                                        ((*(hw_mgr)).hfi_mem).fw_uncached_generic = out;
                                        offset = (0 as u32);
                                        (((*(hw_mgr)).hfi_mem).sec_heap).iova = (((out).iova).wrapping_add(offset));
                                        (((*(hw_mgr)).hfi_mem).sec_heap).kva = (((out).kva).wrapping_add(((offset) as u64)));
                                        (((*(hw_mgr)).hfi_mem).sec_heap).len = sec_heap_size;
                                        (((*(hw_mgr)).hfi_mem).sec_heap).smmu_hdl = (out).smmu_hdl;
                                        (((*(hw_mgr)).hfi_mem).sec_heap).mem_handle = (out).mem_handle;
                                        (((*(hw_mgr)).hfi_mem).sec_heap).region = (out).region;
                                        { let __old = offset; let __nv = __old.wrapping_add(((sec_heap_size) as u32)); offset = __nv; __nv };
                                        (((*(hw_mgr)).hfi_mem).qtbl).iova = (((out).iova).wrapping_add(offset));
                                        (((*(hw_mgr)).hfi_mem).qtbl).kva = (((out).kva).wrapping_add(((offset) as u64)));
                                        (((*(hw_mgr)).hfi_mem).qtbl).len = qtbl_size;
                                        (((*(hw_mgr)).hfi_mem).qtbl).smmu_hdl = (out).smmu_hdl;
                                        (((*(hw_mgr)).hfi_mem).qtbl).mem_handle = (out).mem_handle;
                                        (((*(hw_mgr)).hfi_mem).qtbl).region = (out).region;
                                        { let __old = offset; let __nv = __old.wrapping_add(((qtbl_size) as u32)); offset = __nv; __nv };
                                        (((*(hw_mgr)).hfi_mem).cmd_q).iova = (((out).iova).wrapping_add(offset));
                                        (((*(hw_mgr)).hfi_mem).cmd_q).kva = (((out).kva).wrapping_add(((offset) as u64)));
                                        (((*(hw_mgr)).hfi_mem).cmd_q).len = cmdq_size;
                                        (((*(hw_mgr)).hfi_mem).cmd_q).smmu_hdl = (out).smmu_hdl;
                                        (((*(hw_mgr)).hfi_mem).cmd_q).mem_handle = (out).mem_handle;
                                        (((*(hw_mgr)).hfi_mem).cmd_q).region = (out).region;
                                        { let __old = offset; let __nv = __old.wrapping_add(((cmdq_size) as u32)); offset = __nv; __nv };
                                        (((*(hw_mgr)).hfi_mem).msg_q).iova = (((out).iova).wrapping_add(offset));
                                        (((*(hw_mgr)).hfi_mem).msg_q).kva = (((out).kva).wrapping_add(((offset) as u64)));
                                        (((*(hw_mgr)).hfi_mem).msg_q).len = msgq_size;
                                        (((*(hw_mgr)).hfi_mem).msg_q).smmu_hdl = (out).smmu_hdl;
                                        (((*(hw_mgr)).hfi_mem).msg_q).mem_handle = (out).mem_handle;
                                        (((*(hw_mgr)).hfi_mem).msg_q).region = (out).region;
                                        { let __old = offset; let __nv = __old.wrapping_add(((msgq_size) as u32)); offset = __nv; __nv };
                                        (((*(hw_mgr)).hfi_mem).dbg_q).iova = (((out).iova).wrapping_add(offset));
                                        (((*(hw_mgr)).hfi_mem).dbg_q).kva = (((out).kva).wrapping_add(((offset) as u64)));
                                        (((*(hw_mgr)).hfi_mem).dbg_q).len = dbgq_size;
                                        (((*(hw_mgr)).hfi_mem).dbg_q).smmu_hdl = (out).smmu_hdl;
                                        (((*(hw_mgr)).hfi_mem).dbg_q).mem_handle = (out).mem_handle;
                                        (((*(hw_mgr)).hfi_mem).dbg_q).region = (out).region;
                                        { let __old = offset; let __nv = __old.wrapping_add(((dbgq_size) as u32)); offset = __nv; __nv };
                                        (((*(hw_mgr)).hfi_mem).sfr_buf).iova = (((out).iova).wrapping_add(offset));
                                        (((*(hw_mgr)).hfi_mem).sfr_buf).kva = (((out).kva).wrapping_add(((offset) as u64)));
                                        (((*(hw_mgr)).hfi_mem).sfr_buf).len = sfr_size;
                                        (((*(hw_mgr)).hfi_mem).sfr_buf).smmu_hdl = (out).smmu_hdl;
                                        (((*(hw_mgr)).hfi_mem).sfr_buf).mem_handle = (out).mem_handle;
                                        (((*(hw_mgr)).hfi_mem).sfr_buf).region = (out).region;
                                        { let __old = offset; let __nv = __old.wrapping_add(((sfr_size) as u32)); offset = __nv; __nv };
                                        if ((((offset) as u64)) > ((out).len)) {
                                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4126 as i32), ((b"[%s] FW uncached region size %lld not enough, required %lld\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), offset, (out).len);
 };
                                            cam_mem_mgr_free_memory_region((((&raw mut ((*(hw_mgr)).hfi_mem).fw_uncached_generic)) as *mut cam_mem_mgr_memory_desc));
                                            break '__lbl_qtbl_alloc_failed;
                                        }
                                    } else {
                                        rc = cam_icp_alloc_shared_mem(hw_mgr, qtbl_size, (((&raw mut ((*(hw_mgr)).hfi_mem).qtbl)) as *mut cam_mem_mgr_memory_desc));
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4134 as i32), ((b"[%s] Unable to allocate qtbl memory, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                            break '__lbl_qtbl_alloc_failed;
                                        }
                                        rc = cam_icp_alloc_shared_mem(hw_mgr, cmdq_size, (((&raw mut ((*(hw_mgr)).hfi_mem).cmd_q)) as *mut cam_mem_mgr_memory_desc));
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4141 as i32), ((b"[%s] Unable to allocate cmd q memory rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                            break '__lbl_cmd_q_alloc_failed;
                                        }
                                        rc = cam_icp_alloc_shared_mem(hw_mgr, msgq_size, (((&raw mut ((*(hw_mgr)).hfi_mem).msg_q)) as *mut cam_mem_mgr_memory_desc));
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4148 as i32), ((b"[%s] Unable to allocate msg q memory rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                            break '__lbl_msg_q_alloc_failed;
                                        }
                                        rc = cam_icp_alloc_shared_mem(hw_mgr, dbgq_size, (((&raw mut ((*(hw_mgr)).hfi_mem).dbg_q)) as *mut cam_mem_mgr_memory_desc));
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4155 as i32), ((b"[%s] Unable to allocate dbg q memory rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                            break '__lbl_dbg_q_alloc_failed;
                                        }
                                        rc = cam_icp_alloc_shared_mem(hw_mgr, sfr_size, (((&raw mut ((*(hw_mgr)).hfi_mem).sfr_buf)) as *mut cam_mem_mgr_memory_desc));
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4162 as i32), ((b"[%s] Unable to allocate sfr buffer rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                            break '__lbl_sfr_buf_alloc_failed;
                                        }
                                        rc = cam_icp_alloc_secheap_mem(hw_mgr, (((&raw mut ((*(hw_mgr)).hfi_mem).sec_heap)) as *mut cam_mem_mgr_memory_desc));
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4169 as i32), ((b"[%s] Unable to allocate sec heap memory rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                            break '__lbl_sec_heap_alloc_failed;
                                        }
                                    }
                                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4179 as i32), ((b"[%s] Shared Region [0x%x %lld] FW Uncached nested Region [0x%x %lld]\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (((*(hw_mgr)).hfi_mem).shmem).iova_start, (((*(hw_mgr)).hfi_mem).shmem).iova_len, (fwuncached_region_info).iova_start, (fwuncached_region_info).iova_len);
 };
}
 };
                                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4197 as i32), ((b"[%s] FwUncached[0x%x %lld] FwUncached_Generic[0x%x %p %lld] QTbl[0x%x %p %lld] CmdQ[0x%x %p %lld] MsgQ[0x%x %p %lld]\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (((*(hw_mgr)).hfi_mem).fw_uncached).iova_start, (((*(hw_mgr)).hfi_mem).fw_uncached).iova_len, (((*(hw_mgr)).hfi_mem).fw_uncached_generic).iova, (((*(hw_mgr)).hfi_mem).fw_uncached_generic).kva, (((*(hw_mgr)).hfi_mem).fw_uncached_generic).len, (((*(hw_mgr)).hfi_mem).qtbl).iova, (((*(hw_mgr)).hfi_mem).qtbl).kva, (((*(hw_mgr)).hfi_mem).qtbl).len, (((*(hw_mgr)).hfi_mem).cmd_q).iova, (((*(hw_mgr)).hfi_mem).cmd_q).kva, (((*(hw_mgr)).hfi_mem).cmd_q).len, (((*(hw_mgr)).hfi_mem).msg_q).iova, (((*(hw_mgr)).hfi_mem).msg_q).kva, (((*(hw_mgr)).hfi_mem).msg_q).len);
 };
}
 };
                                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4210 as i32), ((b"[%s] DbgQ[0x%x %p %lld] SFR[0x%x %p %lld] SecHeap[0x%x %p %lld]\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (((*(hw_mgr)).hfi_mem).dbg_q).iova, (((*(hw_mgr)).hfi_mem).dbg_q).kva, (((*(hw_mgr)).hfi_mem).dbg_q).len, (((*(hw_mgr)).hfi_mem).sfr_buf).iova, (((*(hw_mgr)).hfi_mem).sfr_buf).kva, (((*(hw_mgr)).hfi_mem).sfr_buf).len, (((*(hw_mgr)).hfi_mem).sec_heap).iova, (((*(hw_mgr)).hfi_mem).sec_heap).kva, (((*(hw_mgr)).hfi_mem).sec_heap).len);
 };
}
 };
                                    rc = cam_icp_get_io_mem_info(hw_mgr);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4215 as i32), ((b"[%s] Unable to get I/O region info rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                        if fwuncached_region_exists {
                                            cam_mem_mgr_free_memory_region((((&raw mut ((*(hw_mgr)).hfi_mem).fw_uncached_generic)) as *mut cam_mem_mgr_memory_desc));
                                            break '__lbl_qtbl_alloc_failed;
                                        } else {
                                            break '__lbl_get_io_mem_failed;
                                        }
                                    }
                                    if ((((((*(hw_mgr)).fw_based_sys_caching) as i32)) != 0) || (((((*(hw_mgr)).synx_signaling_en) as i32)) != 0)) {
                                        rc = cam_smmu_get_region_info((*(hw_mgr)).iommu_hdl, (((7 as i32)) as u32), (((&raw mut ((*(hw_mgr)).hfi_mem).device)) as *mut cam_smmu_region_info));
                                        if (!((rc) != 0)) {
                                            if (*(hw_mgr)).fw_based_sys_caching {
                                                rc = cam_icp_allocate_llcc_register_mem(hw_mgr);
                                                if (rc) != 0 {
                                                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4233 as i32), ((b"[%s] Unable to allocate llcc memory rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                                    if fwuncached_region_exists {
                                                        cam_mem_mgr_free_memory_region((((&raw mut ((*(hw_mgr)).hfi_mem).fw_uncached_generic)) as *mut cam_mem_mgr_memory_desc));
                                                        break '__lbl_qtbl_alloc_failed;
                                                    } else {
                                                        break '__lbl_get_io_mem_failed;
                                                    }
                                                }
                                            }
                                            if (*(hw_mgr)).synx_signaling_en {
                                                rc = cam_icp_allocate_mem_for_fence_signaling(hw_mgr);
                                                if (rc) != 0 {
                                                    if (*(hw_mgr)).fw_based_sys_caching {
                                                        cam_smmu_unmap_phy_mem_region((*(hw_mgr)).iommu_hdl, (((7 as i32)) as u32), (((5 as i32)) as u32));
                                                    }
                                                    if fwuncached_region_exists {
                                                        cam_mem_mgr_free_memory_region((((&raw mut ((*(hw_mgr)).hfi_mem).fw_uncached_generic)) as *mut cam_mem_mgr_memory_desc));
                                                        break '__lbl_qtbl_alloc_failed;
                                                    } else {
                                                        break '__lbl_get_io_mem_failed;
                                                    }
                                                }
                                            }
                                        } else {
                                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_allocate_hfi_mem\0".as_ptr()) as *const u8), (4264 as i32), ((b"[%s] Unable to get device memory info rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                            if fwuncached_region_exists {
                                                cam_mem_mgr_free_memory_region((((&raw mut ((*(hw_mgr)).hfi_mem).fw_uncached_generic)) as *mut cam_mem_mgr_memory_desc));
                                                break '__lbl_qtbl_alloc_failed;
                                            } else {
                                                break '__lbl_get_io_mem_failed;
                                            }
                                        }
                                    }
                                    return rc;
                                } // label: get_io_mem_failed
                                cam_mem_mgr_free_memory_region((((&raw mut ((*(hw_mgr)).hfi_mem).sec_heap)) as *mut cam_mem_mgr_memory_desc));
                            } // label: sec_heap_alloc_failed
                            cam_mem_mgr_release_mem((((&raw mut ((*(hw_mgr)).hfi_mem).sfr_buf)) as *mut cam_mem_mgr_memory_desc));
                        } // label: sfr_buf_alloc_failed
                        cam_mem_mgr_release_mem((((&raw mut ((*(hw_mgr)).hfi_mem).dbg_q)) as *mut cam_mem_mgr_memory_desc));
                    } // label: dbg_q_alloc_failed
                    cam_mem_mgr_release_mem((((&raw mut ((*(hw_mgr)).hfi_mem).msg_q)) as *mut cam_mem_mgr_memory_desc));
                } // label: msg_q_alloc_failed
                cam_mem_mgr_release_mem((((&raw mut ((*(hw_mgr)).hfi_mem).cmd_q)) as *mut cam_mem_mgr_memory_desc));
            } // label: cmd_q_alloc_failed
            cam_mem_mgr_release_mem((((&raw mut ((*(hw_mgr)).hfi_mem).qtbl)) as *mut cam_mem_mgr_memory_desc));
        } // label: qtbl_alloc_failed
        cam_smmu_unmap_phy_mem_region((*(hw_mgr)).iommu_hdl, (((5 as i32)) as u32), (0 as u32));
    } // label: fw_alloc_failed
    cam_icp_free_fw_mem(hw_mgr);
    return rc;
    0 as i32
}

// source line 4296
unsafe extern "C" fn cam_icp_mgr_allocate_ctx(mut hw_mgr: *mut cam_icp_hw_mgr, mut icp_ctx_data: *mut *mut cam_icp_hw_ctx_data, mut icp_ctx_id: *mut u32) -> i32 {
    let mut cur_ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut next_list_head: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_add_ctx_data: {
        next_list_head = (((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head);
        i = (0 as u32);
        ctx_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((30136u64), (3264 as u32), ((b"cam_icp_mgr_allocate_ctx\0".as_ptr()) as *const u8), (4306 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((30136u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((30136u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_hw_ctx_data);
        if (!(!(ctx_data).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_allocate_ctx\0".as_ptr()) as *const u8), (4308 as i32), ((b"Failed to allocate ctx data in the queue\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        (*(icp_ctx_data)) = ctx_data;
        if (list_empty((((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head)) as *const list_head))) != 0 {
            break '__lbl_add_ctx_data;
        }
        {
            cur_ctx_data = { {
}
((((((((*((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_icp_hw_ctx_data = { {
}
(((((((((*(cur_ctx_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) }; cur_ctx_data = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(cur_ctx_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((i) != ((*(cur_ctx_data)).ctx_id)) {
                    next_list_head = (((&raw mut (*(cur_ctx_data)).list)) as *mut list_head);
                    break '__lbl_add_ctx_data;
                }
                { let __old = i; let __nv = __old.wrapping_add((((1 as i32)) as u32)); i = __nv; __nv };
            }
        }
    } // label: add_ctx_data
    (*(icp_ctx_id)) = i;
    (*(ctx_data)).ctx_id = i;
    (*(ctx_data)).state = (((1 as i32)) as u32);
    if cam_presil_mode_enabled() {
        size = (((6560 as u64)) as u32);
        ((*(ctx_data)).hfi_frame_process).hangdump_mem_regions = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((size) as u64), (3264 as u32), ((b"cam_icp_mgr_allocate_ctx\0".as_ptr()) as *const u8), (4333 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_hangdump_mem_regions);
    }
    list_add_tail((((&raw mut (*(ctx_data)).list)) as *mut list_head), next_list_head);
    (*((((&raw mut (*(hw_mgr)).ctx_acquired_timestamp)) as *mut u64)).wrapping_offset((i) as isize)) = ktime_get_boottime_ns();
    set_bit(((i) as i64), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_bitmap)) as *mut u64)) as *mut u64));
    return (0 as i32);
    0 as i32
}

// source line 4343
#[inline(always)]
unsafe extern "C" fn cam_icp_mgr_put_ctx(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data) {
    clear_bit((((*(ctx_data)).ctx_id) as i64), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_bitmap)) as *mut u64)) as *mut u64));
    if cam_presil_mode_enabled() {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(ctx_data)).hfi_frame_process).hangdump_mem_regions) as *const core::ffi::c_void)); } } else { { kvfree(((((*(ctx_data)).hfi_frame_process).hangdump_mem_regions) as *const core::ffi::c_void)); } });
        ((*(ctx_data)).hfi_frame_process).hangdump_mem_regions = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hangdump_mem_regions);
    }
    list_del((((&raw mut (*(ctx_data)).list)) as *mut list_head));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_data) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_data) as *const core::ffi::c_void)); } });
    ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
}

// source line 4359
unsafe extern "C" fn cam_icp_mgr_send_pc_prep(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut icp_dev_intf: *mut cam_hw_intf = (*(hw_mgr)).icp_dev_intf;
    let mut rem_jiffies: u64 = 0 as u64;
    let mut timeout: i32 = (5000 as i32);
    if (!(!(icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_pc_prep\0".as_ptr()) as *const u8), (4368 as i32), ((b"[%s] device interface is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    reinit_completion((((&raw mut (*(hw_mgr)).icp_complete)) as *mut completion));
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_send_pc_prep\0".as_ptr()) as *const u8), (4374 as i32), ((b"[%s] Sending pc prep command\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    rc = ((((*(icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((11 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    if (rc) != 0 {
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_send_pc_prep\0".as_ptr()) as *const u8), (4380 as i32), ((b"[%s] Wait for PC_PREP_DONE Message\n\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    rem_jiffies = { let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut rem_jiffies: u64 = 0 as u64;
start_time = ns_to_timespec64(ktime_get());
rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(hw_mgr)).icp_complete)) as *mut completion), msecs_to_jiffies(((timeout) as u32)));
if (!((rem_jiffies) != 0)) {
    end_time = ns_to_timespec64(ktime_get());
    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_pc_prep\0".as_ptr()) as *const u8), (4384 as i32), ((b"[%s] FW response timeout for PC PREP handle command (timeout: %ums start: timestamp:[%lld:%06lld] end: timestamp:[%lld:%06lld])\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), jiffies_to_msecs(msecs_to_jiffies(((timeout) as u32))), (start_time).tv_sec, { let __a: i64 = (start_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (end_time).tv_sec, { let __a: i64 = (end_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
rem_jiffies };
    if (!((rem_jiffies) != 0)) {
        rc = ((110 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_send_pc_prep\0".as_ptr()) as *const u8), (4387 as i32), ((b"[%s] Done Waiting for PC_PREP Message\n\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    return rc;
}

// source line 4392
unsafe extern "C" fn cam_icp_device_deint(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut dev_info: *mut cam_icp_hw_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_1; }
            dev_info = (((((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))) as *mut cam_icp_hw_device_info);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(dev_info)).hw_dev_cnt))) { break '__kf_loop_2; }
                    dev_intf = (*((*(dev_info)).dev_intf).wrapping_offset((j) as isize));
                    if (!(!(dev_intf).is_null())) {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_device_deint\0".as_ptr()) as *const u8), (4404 as i32), ((b"[%s] Device intf for %s[%u] is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(dev_info)).dev_name, j);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    rc = ((((*(dev_intf)).hw_ops).deinit).unwrap_unchecked())((*(dev_intf)).hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_device_deint\0".as_ptr()) as *const u8), (4410 as i32), ((b"[%s] %s[%u] failed to deinit rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(dev_info)).dev_name, j, rc);
 };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 4418
unsafe extern "C" fn cam_icp_mgr_hw_close_u(mut hw_priv: *mut core::ffi::c_void, mut hw_close_args: *mut core::ffi::c_void) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((hw_priv) as *mut cam_icp_hw_mgr);
    let mut hw_args: cam_icp_mgr_hw_args = { let mut __init: cam_icp_mgr_hw_args = core::mem::zeroed();
__init.icp_pc = ((0 as i32)) != 0;
__init };
    let mut close_args: *mut cam_icp_mgr_hw_args = ((hw_close_args) as *mut cam_icp_mgr_hw_args);
    let mut rc: i32 = (0 as i32);
    if (!(!(hw_mgr).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_close_u\0".as_ptr()) as *const u8), (4426 as i32), ((b"Null hw mgr\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    if (!(!(close_args).is_null())) {
        (hw_args).hfi_setup = (*(hw_mgr)).hfi_init_done;
        (hw_args).use_proxy_boot_up = ((0 as i32)) != 0;
        (hw_args).icp_pc = (*(hw_mgr)).icp_pc_flag;
        close_args = (((&raw mut (hw_args))) as *mut cam_icp_mgr_hw_args);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hw_close_u\0".as_ptr()) as *const u8), (4438 as i32), ((b"[%s] UMD calls close\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    rc = cam_icp_mgr_hw_close(((hw_mgr) as *mut core::ffi::c_void), ((close_args) as *mut core::ffi::c_void));
    atomic_set((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t), (0 as i32));
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
}

// source line 4447
unsafe extern "C" fn cam_icp_mgr_hw_close_k(mut hw_priv: *mut core::ffi::c_void, mut hw_close_args: *mut core::ffi::c_void) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((hw_priv) as *mut cam_icp_hw_mgr);
    let mut hw_args: cam_icp_mgr_hw_args = core::mem::zeroed::<cam_icp_mgr_hw_args>();
    let mut close_args: *mut cam_icp_mgr_hw_args = ((hw_close_args) as *mut cam_icp_mgr_hw_args);
    if (!(!(hw_mgr).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_close_k\0".as_ptr()) as *const u8), (4454 as i32), ((b"Null hw mgr\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    if (!(!(close_args).is_null())) {
        (hw_args).hfi_setup = (*(hw_mgr)).hfi_init_done;
        (hw_args).use_proxy_boot_up = ((0 as i32)) != 0;
        (hw_args).icp_pc = (*(hw_mgr)).icp_pc_flag;
        close_args = (((&raw mut (hw_args))) as *mut cam_icp_mgr_hw_args);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hw_close_k\0".as_ptr()) as *const u8), (4465 as i32), ((b"[%s] KMD calls close\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    return cam_icp_mgr_hw_close(((hw_mgr) as *mut core::ffi::c_void), ((close_args) as *mut core::ffi::c_void));
}

// source line 4471
unsafe extern "C" fn cam_icp_mgr_proc_resume(mut hw_mgr: *mut cam_icp_hw_mgr, mut use_proxy_boot_up: bool) -> i32 {
    let mut icp_dev_intf: *mut cam_hw_intf = (*(hw_mgr)).icp_dev_intf;
    let mut rc: i32 = (0 as i32);
    if (!(!(icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_proc_resume\0".as_ptr()) as *const u8), (4477 as i32), ((b"ICP device interface is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_proc_resume\0".as_ptr()) as *const u8), (4482 as i32), ((b"%s use_proxy_boot_up:%s\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (if (((use_proxy_boot_up) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    if (!(use_proxy_boot_up)) {
        rc = ((((*(icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((3 as i32)) as u32), (((((&raw mut (*(hw_mgr)).icp_jtag_debug)) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
    } else {
        rc = cam_icp_vm_send_msg(hw_mgr, (((1 as i32)) as u32), (((12 as i32)) as u32), ((1 as i32)) != 0);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_proc_resume\0".as_ptr()) as *const u8), (4492 as i32), ((b"[%s] Failed in sending icp resume command to PVM rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
            return rc;
        }
    }
    if (!((rc) != 0)) {
        (*(hw_mgr)).icp_resumed = ((1 as i32)) != 0;
    }
    return rc;
}

// source line 4503
unsafe extern "C" fn cam_icp_mgr_proc_suspend(mut hw_mgr: *mut cam_icp_hw_mgr, mut use_proxy_boot_up: bool) {
    let mut icp_dev_intf: *mut cam_hw_intf = (*(hw_mgr)).icp_dev_intf;
    let mut rc: i32 = (0 as i32);
    if (!(!(icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_proc_suspend\0".as_ptr()) as *const u8), (4509 as i32), ((b"ICP device interface is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_proc_suspend\0".as_ptr()) as *const u8), (4514 as i32), ((b"%s use_proxy_boot_up:%d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (if (((use_proxy_boot_up) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    if (!(use_proxy_boot_up)) {
        rc = ((((*(icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    } else {
        rc = cam_icp_vm_send_msg(hw_mgr, (((1 as i32)) as u32), (((11 as i32)) as u32), ((1 as i32)) != 0);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_proc_suspend\0".as_ptr()) as *const u8), (4525 as i32), ((b"[%s] Failed in sending icp power_collapse command to PVM rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        }
    }
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_proc_suspend\0".as_ptr()) as *const u8), (4531 as i32), ((b"[%s] Fail to suspend processor rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
    }
    (*(hw_mgr)).icp_resumed = ((0 as i32)) != 0;
}

// source line 4536
unsafe extern "C" fn __power_collapse(mut hw_mgr: *mut cam_icp_hw_mgr, mut pc_args: *mut cam_icp_mgr_hw_args) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(pc_args).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__power_collapse\0".as_ptr()) as *const u8), (4541 as i32), ((b"pc_args cannot be NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((*(pc_args)).use_proxy_boot_up))) && ((((!((*(hw_mgr)).icp_pc_flag))) || ((atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
        cam_icp_mgr_proc_suspend(hw_mgr, (*(pc_args)).use_proxy_boot_up);
        rc = cam_icp_mgr_hw_close_k(((hw_mgr) as *mut core::ffi::c_void), ((pc_args) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__power_collapse\0".as_ptr()) as *const u8), (4552 as i32), ((b"[%s] Failed in hw close rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        }
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"__power_collapse\0".as_ptr()) as *const u8), (4555 as i32), ((b"[%s] Sending PC prep ICP PC enabled\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
        if (*(pc_args)).hfi_setup {
            rc = cam_icp_mgr_send_pc_prep(hw_mgr);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"__power_collapse\0".as_ptr()) as *const u8), (4561 as i32), ((b"[%s] Failed in send pc prep rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
            }
        }
        cam_icp_mgr_proc_suspend(hw_mgr, (*(pc_args)).use_proxy_boot_up);
    }
    return rc;
}

// source line 4570
unsafe extern "C" fn cam_icp_mgr_icp_power_collapse(mut hw_mgr: *mut cam_icp_hw_mgr, mut args: *mut core::ffi::c_void) -> i32 {
    let mut icp_dev_intf: *mut cam_hw_intf = (*(hw_mgr)).icp_dev_intf;
    let mut pc_args: *mut cam_icp_mgr_hw_args = ((args) as *mut cam_icp_mgr_hw_args);
    let mut rc: i32 = 0 as i32;
    let mut send_freq_info: bool = ((1 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_mgr_icp_power_collapse\0".as_ptr()) as *const u8), (4579 as i32), ((b"[%s] ENTER\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    if (!(!(icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_icp_power_collapse\0".as_ptr()) as *const u8), (4581 as i32), ((b"[%s] ICP device interface is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = __power_collapse(hw_mgr, pc_args);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_icp_power_collapse\0".as_ptr()) as *const u8), (4588 as i32), ((b"[%s] Fail to power collapse ICP rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
    }
    if (!((*(pc_args)).skip_icp_init)) {
        rc = ((((*(icp_dev_intf)).hw_ops).deinit).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((((&raw mut (send_freq_info))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_icp_power_collapse\0".as_ptr()) as *const u8), (4594 as i32), ((b"[%s] Fail to deinit ICP\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_mgr_icp_power_collapse\0".as_ptr()) as *const u8), (4597 as i32), ((b"[%s] EXIT\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    return rc;
}

// source line 4602
unsafe extern "C" fn cam_icp_mgr_proc_boot(mut hw_mgr: *mut cam_icp_hw_mgr, mut use_proxy_boot_up: bool) -> i32 {
    let mut icp_dev_intf: *mut cam_hw_intf = (*(hw_mgr)).icp_dev_intf;
    let mut args: cam_icp_boot_args = core::mem::zeroed::<cam_icp_boot_args>();
    let mut rc: i32 = (0 as i32);
    let mut boot_cmd: u32 = (((if (((use_proxy_boot_up) as i32)) != 0 { (17 as i32) } else { (1 as i32) })) as u32);
    if (!(!(icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_proc_boot\0".as_ptr()) as *const u8), (4611 as i32), ((b"[%s] invalid device interface\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(hw_mgr)).icp_use_pil)) {
        ((args).firmware).iova = (((*(hw_mgr)).hfi_mem).fw_buf).iova;
        ((args).firmware).kva = (((*(hw_mgr)).hfi_mem).fw_buf).kva;
        ((args).firmware).len = (((*(hw_mgr)).hfi_mem).fw_buf).len;
        (args).use_sec_pil = ((0 as i32)) != 0;
    } else {
        (args).use_sec_pil = ((1 as i32)) != 0;
    }
    ((args).irq_cb).data = ((hw_mgr) as *mut core::ffi::c_void);
    ((args).irq_cb).cb = Some(cam_icp_hw_mgr_cb);
    (args).debug_enabled = (*(hw_mgr)).icp_jtag_debug;
    rc = ((((*(icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, boot_cmd, (((((&raw mut (args))) as *mut cam_icp_boot_args)) as *mut core::ffi::c_void), (((48u64)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_proc_boot\0".as_ptr()) as *const u8), (4632 as i32), ((b"[%s] processor boot failed rc=%d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        return rc;
    }
    if use_proxy_boot_up {
        rc = cam_icp_vm_send_msg(hw_mgr, (((1 as i32)) as u32), (((12 as i32)) as u32), ((1 as i32)) != 0);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_proc_boot\0".as_ptr()) as *const u8), (4640 as i32), ((b"[%s] Failed in sending icp boot up command to PVM rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
            return rc;
        }
    }
    (*(hw_mgr)).icp_resumed = ((1 as i32)) != 0;
    return rc;
}

// source line 4650
unsafe extern "C" fn cam_icp_mgr_proc_shutdown(mut hw_mgr: *mut cam_icp_hw_mgr, mut use_proxy_boot_up: bool, mut skip_icp_init: bool) {
    let mut icp_dev_intf: *mut cam_hw_intf = (*(hw_mgr)).icp_dev_intf;
    let mut send_freq_info: bool = ((0 as i32)) != 0;
    let mut fw_dump: bool = (atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0;
    let mut shutdown_cmd: u32 = (((if (((use_proxy_boot_up) as i32)) != 0 { (18 as i32) } else { (0 as i32) })) as u32);
    let mut rc: i32 = 0 as i32;
    if (!(!(icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_proc_shutdown\0".as_ptr()) as *const u8), (4660 as i32), ((b"[%s] ICP device interface is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return;
    }
    if (!(skip_icp_init)) {
        ((((*(icp_dev_intf)).hw_ops).init).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((((&raw mut (send_freq_info))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
    }
    ((((*(icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, shutdown_cmd, (((((&raw mut (fw_dump))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
    if use_proxy_boot_up {
        rc = cam_icp_vm_send_msg(hw_mgr, (((1 as i32)) as u32), (((13 as i32)) as u32), ((1 as i32)) != 0);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_proc_shutdown\0".as_ptr()) as *const u8), (4674 as i32), ((b"[%s] Failed in sending icp boot up command to PVM rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        }
    }
    if (!(skip_icp_init)) {
        ((((*(icp_dev_intf)).hw_ops).deinit).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((((&raw mut (send_freq_info))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
    }
    if (*(hw_mgr)).synx_signaling_en {
        cam_sync_synx_core_recovery((*(hw_mgr)).synx_core_id);
    }
    (*(hw_mgr)).icp_resumed = ((0 as i32)) != 0;
}

// source line 4688
unsafe extern "C" fn cam_icp_mgr_populate_hfi_mem_info(mut hw_mgr: *mut cam_icp_hw_mgr, mut hfi_mem: *mut hfi_mem_info) {
    ((*(hfi_mem)).qtbl).kva = (((*(hw_mgr)).hfi_mem).qtbl).kva;
    ((*(hfi_mem)).qtbl).iova = (((*(hw_mgr)).hfi_mem).qtbl).iova;
    ((*(hfi_mem)).qtbl).len = (((*(hw_mgr)).hfi_mem).qtbl).len;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_populate_hfi_mem_info\0".as_ptr()) as *const u8), (4696 as i32), ((b"[%s] qtbl kva = %llx IOVA = %x length = %lld\n\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), ((*(hfi_mem)).qtbl).kva, ((*(hfi_mem)).qtbl).iova, ((*(hfi_mem)).qtbl).len);
 };
}
 };
    ((*(hfi_mem)).cmd_q).kva = (((*(hw_mgr)).hfi_mem).cmd_q).kva;
    ((*(hfi_mem)).cmd_q).iova = (((*(hw_mgr)).hfi_mem).cmd_q).iova;
    ((*(hfi_mem)).cmd_q).len = (((*(hw_mgr)).hfi_mem).cmd_q).len;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_populate_hfi_mem_info\0".as_ptr()) as *const u8), (4702 as i32), ((b"[%s] cmd_q kva = %llx IOVA = %x length = %lld\n\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), ((*(hfi_mem)).cmd_q).kva, ((*(hfi_mem)).cmd_q).iova, ((*(hfi_mem)).cmd_q).len);
 };
}
 };
    ((*(hfi_mem)).msg_q).kva = (((*(hw_mgr)).hfi_mem).msg_q).kva;
    ((*(hfi_mem)).msg_q).iova = (((*(hw_mgr)).hfi_mem).msg_q).iova;
    ((*(hfi_mem)).msg_q).len = (((*(hw_mgr)).hfi_mem).msg_q).len;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_populate_hfi_mem_info\0".as_ptr()) as *const u8), (4708 as i32), ((b"[%s] msg_q kva = %llx IOVA = %x length = %lld\n\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), ((*(hfi_mem)).msg_q).kva, ((*(hfi_mem)).msg_q).iova, ((*(hfi_mem)).msg_q).len);
 };
}
 };
    ((*(hfi_mem)).dbg_q).kva = (((*(hw_mgr)).hfi_mem).dbg_q).kva;
    ((*(hfi_mem)).dbg_q).iova = (((*(hw_mgr)).hfi_mem).dbg_q).iova;
    ((*(hfi_mem)).dbg_q).len = (((*(hw_mgr)).hfi_mem).dbg_q).len;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_populate_hfi_mem_info\0".as_ptr()) as *const u8), (4714 as i32), ((b"[%s] dbg_q kva = %llx IOVA = %x length = %lld\n\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), ((*(hfi_mem)).dbg_q).kva, ((*(hfi_mem)).dbg_q).iova, ((*(hfi_mem)).dbg_q).len);
 };
}
 };
    ((*(hfi_mem)).sfr_buf).kva = (((*(hw_mgr)).hfi_mem).sfr_buf).kva;
    ((*(hfi_mem)).sfr_buf).iova = (((*(hw_mgr)).hfi_mem).sfr_buf).iova;
    ((*(hfi_mem)).sfr_buf).len = (((*(hw_mgr)).hfi_mem).sfr_buf).len;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_populate_hfi_mem_info\0".as_ptr()) as *const u8), (4721 as i32), ((b"[%s] sfr kva = %llx IOVA = %x length = %lld\n\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), ((*(hfi_mem)).sfr_buf).kva, ((*(hfi_mem)).sfr_buf).iova, ((*(hfi_mem)).sfr_buf).len);
 };
}
 };
    ((*(hfi_mem)).sec_heap).kva = (((*(hw_mgr)).hfi_mem).sec_heap).kva;
    ((*(hfi_mem)).sec_heap).iova = (((*(hw_mgr)).hfi_mem).sec_heap).iova;
    ((*(hfi_mem)).sec_heap).len = (((*(hw_mgr)).hfi_mem).sec_heap).len;
    ((*(hfi_mem)).shmem).iova = (((((*(hw_mgr)).hfi_mem).shmem).iova_start) as u32);
    ((*(hfi_mem)).shmem).len = (((*(hw_mgr)).hfi_mem).shmem).iova_len;
    ((*(hfi_mem)).qdss).iova = (((*(hw_mgr)).hfi_mem).qdss_buf).iova;
    ((*(hfi_mem)).qdss).len = (((*(hw_mgr)).hfi_mem).qdss_buf).len;
    if ((((((*(hw_mgr)).synx_signaling_en) as i32)) != 0) || (((((*(hw_mgr)).fw_based_sys_caching) as i32)) != 0)) {
        ((*(hfi_mem)).device_mem).iova = (((((*(hw_mgr)).hfi_mem).device).iova_start) as u32);
        ((*(hfi_mem)).device_mem).len = (((*(hw_mgr)).hfi_mem).device).iova_len;
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_populate_hfi_mem_info\0".as_ptr()) as *const u8), (4738 as i32), ((b"device memory [iova = 0x%llx len = 0x%llx]\0".as_ptr()) as *const u8), ((*(hfi_mem)).device_mem).iova, ((*(hfi_mem)).device_mem).len);
 };
}
 };
    }
    if ((((((*(hw_mgr)).hfi_mem).io_mem).discard_iova_start) != 0) && (((((*(hw_mgr)).hfi_mem).io_mem).discard_iova_len) != 0)) {
        ((*(hfi_mem)).io_mem).iova = (((((*(hw_mgr)).hfi_mem).io_mem).iova_start) as u32);
        ((*(hfi_mem)).io_mem).len = (((((*(hw_mgr)).hfi_mem).io_mem).discard_iova_start).wrapping_sub((((*(hw_mgr)).hfi_mem).io_mem).iova_start));
        ((*(hfi_mem)).io_mem2).iova = (((((((*(hw_mgr)).hfi_mem).io_mem).discard_iova_start).wrapping_add((((*(hw_mgr)).hfi_mem).io_mem).discard_iova_len))) as u32);
        ((*(hfi_mem)).io_mem2).len = (((((((*(hw_mgr)).hfi_mem).io_mem).iova_start).wrapping_add((((*(hw_mgr)).hfi_mem).io_mem).iova_len))).wrapping_sub(((((*(hfi_mem)).io_mem2).iova) as u64)));
    } else {
        ((*(hfi_mem)).io_mem).iova = (((((*(hw_mgr)).hfi_mem).io_mem).iova_start) as u32);
        ((*(hfi_mem)).io_mem).len = (((*(hw_mgr)).hfi_mem).io_mem).iova_len;
        ((*(hfi_mem)).io_mem2).iova = (0 as u32);
        ((*(hfi_mem)).io_mem2).len = (0 as u64);
    }
    ((*(hfi_mem)).fw_uncached).iova = (((((*(hw_mgr)).hfi_mem).fw_uncached).iova_start) as u32);
    ((*(hfi_mem)).fw_uncached).len = (((*(hw_mgr)).hfi_mem).fw_uncached).iova_len;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_populate_hfi_mem_info\0".as_ptr()) as *const u8), (4776 as i32), ((b"[%s] IO region1 IOVA = %X length = %lld, IO region2 IOVA = %X length = %lld\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), ((*(hfi_mem)).io_mem).iova, ((*(hfi_mem)).io_mem).len, ((*(hfi_mem)).io_mem2).iova, ((*(hfi_mem)).io_mem2).len);
 };
}
 };
}

// source line 4779
unsafe extern "C" fn cam_icp_mgr_hfi_resume(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    return cam_hfi_resume((*(hw_mgr)).hfi_handle);
}

// source line 4784
unsafe extern "C" fn cam_icp_mgr_populate_abort_cmd(mut ctx_data: *mut cam_icp_hw_ctx_data, mut abort_cmd_ptr: *mut *mut hfi_cmd_dev_async) -> i32 {
    let mut abort_cmd: *mut hfi_cmd_dev_async = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_dev_async);
    let mut opcode: u32 = 0 as u32;
    let mut pkt_type: u32 = 0 as u32;
    let mut packet_size: u64 = (40u64);
    match (((*((*(ctx_data)).device_info)).hw_dev_type) as i128) {
        3 => '__kf_sw_1: {
            pkt_type = (((16842762 as i32)) as u32);
            packet_size = ((((packet_size).wrapping_add((16u64)))).wrapping_sub((4u64)));
            opcode = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            pkt_type = (((16842762 as i32)) as u32);
            packet_size = ((((packet_size).wrapping_add((16u64)))).wrapping_sub((4u64)));
            opcode = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            pkt_type = (((67174410 as i32)) as u32);
            packet_size = ((((packet_size).wrapping_add((16u64)))).wrapping_sub((4u64)));
            opcode = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_populate_abort_cmd\0".as_ptr()) as *const u8), (4815 as i32), ((b"%s: Invalid device type not supported: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((*(ctx_data)).device_info)).hw_dev_type);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    abort_cmd = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(packet_size, (3264 as u32), ((b"cam_icp_mgr_populate_abort_cmd\0".as_ptr()) as *const u8), (4819 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(packet_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(packet_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut hfi_cmd_dev_async);
    if (!(!(abort_cmd).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_populate_abort_cmd\0".as_ptr()) as *const u8), (4824 as i32), ((b"%s: abort pkt size = %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((packet_size) as i32));
 };
}
 };
    core::ptr::write_unaligned(((&raw mut (*(abort_cmd)).size)) as *mut u32, ((packet_size) as u32));
    core::ptr::write_unaligned(((&raw mut (*(abort_cmd)).pkt_type)) as *mut u32, pkt_type);
    core::ptr::write_unaligned(((&raw mut (*(abort_cmd)).opcode)) as *mut u32, opcode);
    core::ptr::write_unaligned(((&raw mut (*(abort_cmd)).num_fw_handles)) as *mut u32, (((1 as i32)) as u32));
    (*((((&raw mut (*(abort_cmd)).fw_handles_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(ctx_data)).fw_handle;
    core::ptr::write_unaligned(((&raw mut (*(abort_cmd)).user_data1)) as *mut u64, ((ctx_data) as u64));
    core::ptr::write_unaligned(((&raw mut (*(abort_cmd)).user_data2)) as *mut u64, (((*(ctx_data)).ctx_id) as u64));
    (*(abort_cmd_ptr)) = abort_cmd;
    return (0 as i32);
}

// source line 4839
unsafe extern "C" fn cam_icp_mgr_abort_handle_wq(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut task_data: *mut hfi_cmd_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_work_data);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut abort_cmd: *mut hfi_cmd_dev_async = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_dev_async);
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    '__lbl_free_ctx_info: {
        '__lbl_free_abort_cmd: {
            rc = (0 as i32);
            task_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_work_data);
            if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_abort_handle_wq\0".as_ptr()) as *const u8), (4850 as i32), ((b"Invalid params %pK %pK\0".as_ptr()) as *const u8), data, r#priv);
 };
                return ((22 as i32)).wrapping_neg();
            }
            task_data = ((data) as *mut hfi_cmd_work_data);
            ctx_info = (((*(task_data)).data) as *mut cam_icp_hw_ctx_info);
            if (!(!(ctx_info).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_abort_handle_wq\0".as_ptr()) as *const u8), (4858 as i32), ((b"Invalid ctx_info\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            hw_mgr = (*(ctx_info)).hw_mgr;
            if (!((((generic_test_bit((((*(ctx_info)).ctx_id) as u64), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_bitmap)) as *mut u64)) as *const u64))) as i32)) != 0)) {
                { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_abort_handle_wq\0".as_ptr()) as *const u8), (4865 as i32), ((b"ctx data is released before accessing it, ctx_id: %u\0".as_ptr()) as *const u8), (*(ctx_info)).ctx_id);
 };
                break '__lbl_free_ctx_info;
            }
            ctx_data = (*(ctx_info)).ctx_data;
            if (!(!(ctx_data).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_abort_handle_wq\0".as_ptr()) as *const u8), (4871 as i32), ((b"Invalid ctx_data, ctx_id: %d\0".as_ptr()) as *const u8), (*(ctx_info)).ctx_id);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_free_ctx_info;
            }
            rc = cam_icp_mgr_populate_abort_cmd(ctx_data, (((&raw mut (abort_cmd))) as *mut *mut hfi_cmd_dev_async));
            if (rc) != 0 {
                break '__lbl_free_ctx_info;
            }
            rc = hfi_write_cmd((*(hw_mgr)).hfi_handle, ((abort_cmd) as *mut core::ffi::c_void));
            if (rc) != 0 {
                break '__lbl_free_abort_cmd;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_abort_handle_wq\0".as_ptr()) as *const u8), (4885 as i32), ((b"%s: fw_handle = 0x%x ctx_data = %pK\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).fw_handle, ctx_data);
 };
}
 };
        } // label: free_abort_cmd
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((abort_cmd) as *const core::ffi::c_void)); } } else { { kvfree(((abort_cmd) as *const core::ffi::c_void)); } });
    } // label: free_ctx_info
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 4894
unsafe extern "C" fn cam_icp_mgr_abort_handle(mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rem_jiffies: u64 = (0 as u64);
    let mut timeout: i32 = (2000 as i32);
    let mut abort_cmd: *mut hfi_cmd_dev_async = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_dev_async);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (((*(ctx_data)).hw_mgr_priv) as *mut cam_icp_hw_mgr);
    if (atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        return (0 as i32);
    }
    rc = cam_icp_mgr_populate_abort_cmd(ctx_data, (((&raw mut (abort_cmd))) as *mut *mut hfi_cmd_dev_async));
    if (rc) != 0 {
        return rc;
    }
    reinit_completion((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
    rc = hfi_write_cmd((*(hw_mgr)).hfi_handle, ((abort_cmd) as *mut core::ffi::c_void));
    if (rc) != 0 {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((abort_cmd) as *const core::ffi::c_void)); } } else { { kvfree(((abort_cmd) as *const core::ffi::c_void)); } });
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_abort_handle\0".as_ptr()) as *const u8), (4917 as i32), ((b"%s: fw_handle = 0x%x ctx_data = %pK\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).fw_handle, ctx_data);
 };
}
 };
    rem_jiffies = { let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut rem_jiffies: u64 = 0 as u64;
start_time = ns_to_timespec64(ktime_get());
rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion), msecs_to_jiffies(((timeout) as u32)));
if (!((rem_jiffies) != 0)) {
    end_time = ns_to_timespec64(ktime_get());
    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_abort_handle\0".as_ptr()) as *const u8), (4922 as i32), ((b"%s: FW response timeout for Abort handle command (timeout: %ums start: timestamp:[%lld:%06lld] end: timestamp:[%lld:%06lld])\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), jiffies_to_msecs(msecs_to_jiffies(((timeout) as u32))), (start_time).tv_sec, { let __a: i64 = (start_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (end_time).tv_sec, { let __a: i64 = (end_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
rem_jiffies };
    if (!((rem_jiffies) != 0)) {
        rc = ((110 as i32)).wrapping_neg();
        cam_icp_dump_debug_info((((*(ctx_data)).hw_mgr_priv) as *mut cam_icp_hw_mgr), ((0 as i32)) != 0);
        (*(ctx_data)).abort_timed_out = ((1 as i32)) != 0;
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((abort_cmd) as *const core::ffi::c_void)); } } else { { kvfree(((abort_cmd) as *const core::ffi::c_void)); } });
    return rc;
}

// source line 4933
unsafe extern "C" fn cam_icp_mgr_destroy_handle(mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut opcode: i32 = 0 as i32;
    let mut pkt_type: i32 = 0 as i32;
    let mut timeout: i32 = (1000 as i32);
    let mut rem_jiffies: u64 = 0 as u64;
    let mut packet_size: u64 = 0 as u64;
    let mut destroy_cmd: *mut hfi_cmd_dev_async = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_dev_async);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (((*(ctx_data)).hw_mgr_priv) as *mut cam_icp_hw_mgr);
    if (atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        return (0 as i32);
    }
    packet_size = (40u64);
    match (((*((*(ctx_data)).device_info)).hw_dev_type) as i128) {
        3 => '__kf_sw_1: {
            pkt_type = (16842762 as i32);
            packet_size = ((((packet_size).wrapping_add((8u64)))).wrapping_sub((4u64)));
            opcode = (4 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            pkt_type = (16842762 as i32);
            packet_size = ((((packet_size).wrapping_add((8u64)))).wrapping_sub((4u64)));
            opcode = (8 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            pkt_type = (67174410 as i32);
            packet_size = ((((packet_size).wrapping_add((8u64)))).wrapping_sub((4u64)));
            opcode = (4 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_destroy_handle\0".as_ptr()) as *const u8), (4969 as i32), ((b"%s: Invalid hw dev type not supported: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((*(ctx_data)).device_info)).hw_dev_type);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    destroy_cmd = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(packet_size, (3264 as u32), ((b"cam_icp_mgr_destroy_handle\0".as_ptr()) as *const u8), (4973 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(packet_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(packet_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut hfi_cmd_dev_async);
    if (!(!(destroy_cmd).is_null())) {
        rc = ((12 as i32)).wrapping_neg();
        return rc;
    }
    core::ptr::write_unaligned(((&raw mut (*(destroy_cmd)).size)) as *mut u32, ((packet_size) as u32));
    core::ptr::write_unaligned(((&raw mut (*(destroy_cmd)).pkt_type)) as *mut u32, ((pkt_type) as u32));
    core::ptr::write_unaligned(((&raw mut (*(destroy_cmd)).opcode)) as *mut u32, ((opcode) as u32));
    core::ptr::write_unaligned(((&raw mut (*(destroy_cmd)).num_fw_handles)) as *mut u32, (((1 as i32)) as u32));
    (*((((&raw mut (*(destroy_cmd)).fw_handles_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(ctx_data)).fw_handle;
    core::ptr::write_unaligned(((&raw mut (*(destroy_cmd)).user_data1)) as *mut u64, ((ctx_data) as u64));
    core::ptr::write_unaligned(((&raw mut (*(destroy_cmd)).user_data2)) as *mut u64, (((*(ctx_data)).ctx_id) as u64));
    reinit_completion((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
    rc = hfi_write_cmd((*(hw_mgr)).hfi_handle, ((destroy_cmd) as *mut core::ffi::c_void));
    if (rc) != 0 {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((destroy_cmd) as *const core::ffi::c_void)); } } else { { kvfree(((destroy_cmd) as *const core::ffi::c_void)); } });
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_destroy_handle\0".as_ptr()) as *const u8), (4995 as i32), ((b"%s: fw_handle = 0x%x ctx_data = %pK\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).fw_handle, ctx_data);
 };
}
 };
    rem_jiffies = { let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut rem_jiffies: u64 = 0 as u64;
start_time = ns_to_timespec64(ktime_get());
rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion), msecs_to_jiffies(((timeout) as u32)));
if (!((rem_jiffies) != 0)) {
    end_time = ns_to_timespec64(ktime_get());
    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_destroy_handle\0".as_ptr()) as *const u8), (5000 as i32), ((b"%s: FW response timeout for Destroy handle command (timeout: %ums start: timestamp:[%lld:%06lld] end: timestamp:[%lld:%06lld])\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), jiffies_to_msecs(msecs_to_jiffies(((timeout) as u32))), (start_time).tv_sec, { let __a: i64 = (start_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (end_time).tv_sec, { let __a: i64 = (end_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
rem_jiffies };
    if (!((rem_jiffies) != 0)) {
        rc = ((110 as i32)).wrapping_neg();
        cam_icp_dump_debug_info(hw_mgr, (*(ctx_data)).abort_timed_out);
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((destroy_cmd) as *const core::ffi::c_void)); } } else { { kvfree(((destroy_cmd) as *const core::ffi::c_void)); } });
    return rc;
}

// source line 5009
unsafe extern "C" fn cam_icp_handle_secure_port_config(mut ctx_data: *mut cam_icp_hw_ctx_data, mut protect: bool) -> i32 {
    let mut cp_config: cam_cpas_cp_mapping_config_info = { let mut __init: cam_cpas_cp_mapping_config_info = core::mem::zeroed();
__init.device_type = (0 as u32);
__init };
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut has_non_secure_ports: bool = ((0 as i32)) != 0;
    let mut rc: i32 = 0 as i32;
    if (((*(ctx_data)).acquire_dev_api_version) == ((((1 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_handle_secure_port_config\0".as_ptr()) as *const u8), (5019 as i32), ((b"%s: Legacy acquire with all secure ports: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).state);
 };
}
 };
        return (0 as i32);
    }
    (cp_config).device_type = cam_icp_get_camera_device_type((*((*(ctx_data)).device_info)).hw_dev_type);
    if (!(({ (((((((cp_config).device_type) >= ((0 as u32)))) && ((((cp_config).device_type) < ((((6 as i32)) as u32)))))) as i32) }) != 0)) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_handle_secure_port_config\0".as_ptr()) as *const u8), (5028 as i32), ((b"Invalid CPAS camera device type %d\0".as_ptr()) as *const u8), (cp_config).device_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(ctx_data)).device_info)).hw_dev_cnt))) { break '__kf_loop_1; }
            { let __lp = ((&raw mut (cp_config).hw_instance_id_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((i) as u32))) as u32))); *__lp = __nv; __nv };
        }
    }
    (cp_config).protect = protect;
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((65 as i32)))) { break '__kf_loop_2; }
            let mut cpas_port_id: u32 = 0 as u32;
            if (!((*((((&raw mut (*(ctx_data)).port_security_map)) as *mut bool)).wrapping_offset((i) as isize)))) {
                rc = cam_get_cpas_out_port_id((*((*(ctx_data)).device_info)).hw_dev_type, ((i) as u32), (((&raw mut (cpas_port_id))) as *mut u32));
                if (!((rc) != 0)) {
                    (*((((&raw mut (cp_config).port_ids)) as *mut u32)).wrapping_offset((j) as isize)) = cpas_port_id;
                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_handle_secure_port_config\0".as_ptr()) as *const u8), (5050 as i32), ((b"%s: Secure usecase on device %d has non-secure port %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((*(ctx_data)).device_info)).hw_dev_type, i);
 };
}
 };
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                } else {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_handle_secure_port_config\0".as_ptr()) as *const u8), (5055 as i32), ((b"%s: Invalid port for the device type requested - %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).state);
 };
                    return rc;
                }
                has_non_secure_ports = ((1 as i32)) != 0;
            }
        }
    }
    (cp_config).num_ports = ((j) as u32);
    if has_non_secure_ports {
        rc = cam_cpas_config_cp_mapping_ctrl((((&raw mut (cp_config))) as *mut cam_cpas_cp_mapping_config_info));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_handle_secure_port_config\0".as_ptr()) as *const u8), (5067 as i32), ((b"%s: Unable to configure the output ports for the usecase:%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).state);
 };
            return rc;
        }
    }
    return (0 as i32);
}

// source line 5076
unsafe extern "C" fn cam_icp_mgr_release_ctx(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut perf_stats: *mut cam_icp_ctx_perf_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_ctx_perf_stats);
    let mut i: i32 = (0 as i32);
    let mut ctx_id: i32 = 0 as i32;
    ctx_id = (((*(ctx_data)).ctx_id) as i32);
    mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
    perf_stats = (((&raw mut (*(ctx_data)).perf_stats)) as *mut cam_icp_ctx_perf_stats);
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_mgr_release_ctx\0".as_ptr()) as *const u8), (5090 as i32), ((b"Avg response time on %s: total_processed_requests: %llu avg_time: %llums\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(perf_stats)).total_requests, (if ((*(perf_stats)).total_requests) != 0 { { let __a: u64 = (*(perf_stats)).total_resp_time; let __b: u64 = (*(perf_stats)).total_requests; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { (0 as u64) }));
 };
}
 };
    memset((((((&raw mut (*(ctx_data)).evt_inject_params)) as *mut cam_hw_inject_evt_param)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    cam_icp_remove_ctx_bw(hw_mgr, ctx_data);
    if (((*(ctx_data)).state) != ((((2 as i32)) as u32))) {
        mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_release_ctx\0".as_ptr()) as *const u8), (5100 as i32), ((b"%s: Not in right state to release: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).state);
 };
}
 };
        return (0 as i32);
    }
    cam_icp_mgr_dev_power_collapse(hw_mgr, ctx_data, (0 as i32));
    (*(ctx_data)).state = (((3 as i32)) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_release_ctx\0".as_ptr()) as *const u8), (5108 as i32), ((b"%s: E: Recovery: %s\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (if (atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    cam_icp_mgr_abort_handle(ctx_data);
    cam_icp_mgr_destroy_handle(ctx_data);
    if ((core::ptr::read_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).secure_mode)) as *const u32)) == ((((1 as i32)) as u32))) {
        if (!(({ let __lp = ((((((&raw mut (*(hw_mgr)).num_secure_contexts)) as *mut u32)).wrapping_offset(((*((*(ctx_data)).device_info)).hw_dev_type) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0)) {
            cam_icp_handle_secure_port_config(ctx_data, ((1 as i32)) != 0);
        }
    }
    cam_icp_mgr_cleanup_ctx(ctx_data);
    cam_icp_cpas_deactivate_llcc(ctx_data);
    (*(ctx_data)).fw_handle = (0 as u32);
    (*(ctx_data)).scratch_mem_size = (0 as u32);
    (*(ctx_data)).last_flush_req = (0 as u64);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((40 as i32)))) { break '__kf_loop_1; }
            clear_bit(((i) as i64), ((((*(ctx_data)).hfi_frame_process).bitmap) as *mut u64));
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(ctx_data)).hfi_frame_process).bitmap) as *const core::ffi::c_void)); } } else { { kvfree(((((*(ctx_data)).hfi_frame_process).bitmap) as *const core::ffi::c_void)); } });
    ((*(ctx_data)).hfi_frame_process).bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    cam_icp_hw_mgr_clk_info_update(ctx_data);
    ((*(ctx_data)).clk_info).curr_fc = (0 as u32);
    ((*(ctx_data)).clk_info).base_clk = (0 as u32);
    { let __lp = ((&raw mut (*(hw_mgr)).ctxt_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx_data)).icp_dev_acquire_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx_data)).icp_dev_acquire_info) as *const core::ffi::c_void)); } });
    (*(ctx_data)).icp_dev_acquire_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_acquire_dev_info_unified);
    cam_icp_ctx_timer_stop(ctx_data);
    (*(ctx_data)).hw_mgr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_release_ctx\0".as_ptr()) as *const u8), (5141 as i32), ((b"[%s] X: ctx_id = %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(ctx_data)).ctx_id);
 };
}
 };
    (*((((&raw mut (*(hw_mgr)).ctx_acquired_timestamp)) as *mut u64)).wrapping_offset((ctx_id) as isize)) = (0 as u64);
    cam_icp_mgr_put_ctx(hw_mgr, ctx_data);
    mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
    return (0 as i32);
}

// source line 5151
unsafe extern "C" fn cam_icp_hw_mgr_mini_dump_cb(mut dst: *mut core::ffi::c_void, mut len: u64, mut priv_data: *mut core::ffi::c_void) -> u64 {
    let mut md: *mut cam_icp_hw_mini_dump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mini_dump_info);
    let mut ctx_md: *mut cam_icp_hw_ctx_mini_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_mini_dump);
    let mut ctx: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut hw_dump_args: cam_hw_mini_dump_args = core::mem::zeroed::<cam_hw_mini_dump_args>();
    let mut icp_dump_args: cam_icp_hw_dump_args = core::mem::zeroed::<cam_icp_hw_dump_args>();
    let mut icp_dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut dumped_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut hw_mgr_idx: u32 = 0 as u32;
    '__lbl_end: {
        hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
        icp_dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
        i = (0 as u32);
        j = (0 as u32);
        dumped_len = (0 as u64);
        remain_len = len;
        rc = (0 as i32);
        if (((!(!(dst).is_null()))) || (((len) < ((35848u64))))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_mini_dump_cb\0".as_ptr()) as *const u8), (5168 as i32), ((b"Invalid params dst %pk len %lu\0".as_ptr()) as *const u8), dst, len);
 };
            return (0 as u64);
        }
        hw_mgr_idx = (*(((priv_data) as *mut u32)));
        if ((hw_mgr_idx) >= ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_mini_dump_cb\0".as_ptr()) as *const u8), (5174 as i32), ((b"Invalid index to hw mgr: %u\0".as_ptr()) as *const u8), hw_mgr_idx);
 };
            return (0 as u64);
        }
        hw_mgr = (*((((&raw mut (g_icp_hw_mgr))) as *mut *mut cam_icp_hw_mgr)).wrapping_offset((hw_mgr_idx) as isize));
        if (!(!(hw_mgr).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_mini_dump_cb\0".as_ptr()) as *const u8), (5180 as i32), ((b"Uninitialized hw mgr for subdev: %u\0".as_ptr()) as *const u8), hw_mgr_idx);
 };
            return (0 as u64);
        }
        md = ((dst) as *mut cam_icp_hw_mini_dump_info);
        (*(md)).num_context = (0 as u32);
        cam_hfi_mini_dump((*(hw_mgr)).hfi_handle, (((&raw mut (*(md)).hfi_info)) as *mut hfi_mini_dump_info));
        memcpy((((((&raw mut (*(md)).hw_mgr_name)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8)) as *const core::ffi::c_void), strlen((((((&raw mut (*(md)).hw_mgr_name)) as *mut u8)) as *const u8)));
        memcpy((((((&raw mut (*(md)).hfi_mem_info)) as *mut icp_hfi_mem_info)) as *mut core::ffi::c_void), (((((&raw mut (*(hw_mgr)).hfi_mem)) as *mut icp_hfi_mem_info)) as *const core::ffi::c_void), (824u64));
        memcpy((((((&raw mut (*(md)).dev_info)) as *mut [cam_icp_hw_device_info; 3])) as *mut core::ffi::c_void), (((*(hw_mgr)).dev_info) as *const core::ffi::c_void), (((((*(hw_mgr)).num_dev_info) as u64)).wrapping_mul((584u64))));
        (*(md)).num_device_info = (*(hw_mgr)).num_dev_info;
        (*(md)).recovery = ((atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) as u32);
        (*(md)).icp_booted = (*(hw_mgr)).icp_booted;
        (*(md)).icp_resumed = (*(hw_mgr)).icp_resumed;
        (*(md)).disable_ubwc_comp = (*(hw_mgr)).disable_ubwc_comp;
        (*(md)).icp_pc_flag = (*(hw_mgr)).icp_pc_flag;
        (*(md)).icp_use_pil = (*(hw_mgr)).icp_use_pil;
        { let __old = dumped_len; let __nv = __old.wrapping_add((35848u64)); dumped_len = __nv; __nv };
        remain_len = ((len).wrapping_sub(dumped_len));
        {
            ctx = { {
}
((((((((*((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_icp_hw_ctx_data = { {
}
(((((((((*(ctx)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) }; ctx = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(ctx)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((i) >= ((((54 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_hw_mgr_mini_dump_cb\0".as_ptr()) as *const u8), (5204 as i32), ((b"Mini dump can not hold that much ctx data\0".as_ptr()) as *const u8));
 };
                    break '__kf_loop_1;
                }
                if (((*(ctx)).state) == ((((3 as i32)) as u32))) {
                    continue '__kf_loop_1;
                }
                if ((remain_len) < ((3776u64))) {
                    break '__lbl_end;
                }
                { let __lp = ((&raw mut (*(md)).num_context)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                ctx_md = (((((dst) as *mut u8)).wrapping_offset((dumped_len) as isize)) as *mut cam_icp_hw_ctx_mini_dump);
                (*((((&raw mut (*(md)).ctx)) as *mut *mut cam_icp_hw_ctx_mini_dump)).wrapping_offset((i) as isize)) = ctx_md;
                (*(ctx_md)).state = (((*(ctx)).state) as u8);
                (*(ctx_md)).ctx_id = (((*(ctx)).ctx_id) as u8);
                memcpy((((((&raw mut (*(ctx_md)).ctx_id_string)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ctx)).ctx_id_string)) as *mut u8)) as *const core::ffi::c_void), strlen((((((&raw mut (*(ctx)).ctx_id_string)) as *mut u8)) as *const u8)));
                if !((*(ctx)).icp_dev_acquire_info).is_null() {
                    ((*(ctx_md)).acquire).acquire_dev_api_version = (*(ctx)).acquire_dev_api_version;
                    ((*(ctx_md)).acquire).secure_mode = ((core::ptr::read_unaligned(((&raw mut (*((*(ctx)).icp_dev_acquire_info)).secure_mode)) as *const u32)) as u8);
                    ((*(ctx_md)).acquire).dev_type = ((core::ptr::read_unaligned(((&raw mut (*((*(ctx)).icp_dev_acquire_info)).dev_type)) as *const u32)) as u8);
                    ((*(ctx_md)).acquire).num_out_res = ((core::ptr::read_unaligned(((&raw mut (*((*(ctx)).icp_dev_acquire_info)).num_out_res)) as *const u32)) as u16);
                    memcpy((((((&raw mut ((*(ctx_md)).acquire).in_res)) as *mut cam_icp_res_info_unified)) as *mut core::ffi::c_void), (((((&raw mut (*((*(ctx)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)) as *const core::ffi::c_void), (24u64));
                    memcpy((((((&raw mut ((*(ctx_md)).acquire).out_res)) as *mut cam_icp_res_info_unified)) as *mut core::ffi::c_void), (((((&raw mut (*((*(ctx)).icp_dev_acquire_info)).out_res_flex)) as *mut cam_icp_res_info_unified)) as *const core::ffi::c_void), (((24u64)).wrapping_mul(((core::ptr::read_unaligned(((&raw mut (*((*(ctx)).icp_dev_acquire_info)).num_out_res)) as *const u32)) as u64))));
                } else {
                    memset((((((&raw mut (*(ctx_md)).acquire)) as *mut cam_icp_mini_dump_acquire_info)) as *mut core::ffi::c_void), (0 as i32), (392u64));
                }
                memcpy((((((&raw mut ((*(ctx_md)).hfi_frame).request_id)) as *mut u64)) as *mut core::ffi::c_void), (((((&raw mut ((*(ctx)).hfi_frame_process).request_id)) as *mut u64)) as *const core::ffi::c_void), (320u64));
                memcpy((((((&raw mut ((*(ctx_md)).hfi_frame).in_resource)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(ctx)).hfi_frame_process).in_resource)) as *mut u32)) as *const core::ffi::c_void), (160u64));
                memcpy((((((&raw mut ((*(ctx_md)).hfi_frame).submit_timestamp)) as *mut i64)) as *mut core::ffi::c_void), (((((&raw mut ((*(ctx)).hfi_frame_process).submit_timestamp)) as *mut i64)) as *const core::ffi::c_void), (320u64));
                memcpy((((((&raw mut ((*(ctx_md)).hfi_frame).num_out_res)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(ctx)).hfi_frame_process).num_out_resources)) as *mut u32)) as *const core::ffi::c_void), (160u64));
                memcpy((((((&raw mut ((*(ctx_md)).hfi_frame).out_res)) as *mut [u32; 14])) as *mut core::ffi::c_void), (((((&raw mut ((*(ctx)).hfi_frame_process).out_resource)) as *mut [u32; 14])) as *const core::ffi::c_void), (2240u64));
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((((40 as i32)) as u32)))) { break '__kf_loop_2; }
                        (*((((&raw mut ((*(ctx_md)).hfi_frame).fw_process_flag)) as *mut u8)).wrapping_offset((j) as isize)) = (((*((((&raw mut ((*(ctx)).hfi_frame_process).fw_process_flag)) as *mut bool)).wrapping_offset((j) as isize))) as u8);
                    }
                }
                { let __old = dumped_len; let __nv = __old.wrapping_add((3776u64)); dumped_len = __nv; __nv };
                remain_len = ((len).wrapping_sub(dumped_len));
                (hw_dump_args).len = remain_len;
                (hw_dump_args).bytes_written = (0 as u64);
                (hw_dump_args).start_addr = (((((dst) as *mut u8)).wrapping_offset((dumped_len) as isize)) as *mut core::ffi::c_void);
                (((*(hw_mgr)).mini_dump_cb).unwrap_unchecked())((*(ctx)).context_priv, (((((&raw mut (hw_dump_args))) as *mut cam_hw_mini_dump_args)) as *mut core::ffi::c_void));
                if ((((dumped_len).wrapping_add((hw_dump_args).bytes_written))) >= (len)) {
                    break '__lbl_end;
                }
                (*(ctx_md)).hw_ctx = (hw_dump_args).start_addr;
                { let __old = dumped_len; let __nv = __old.wrapping_add((hw_dump_args).bytes_written); dumped_len = __nv; __nv };
                remain_len = ((len).wrapping_sub(dumped_len));
                { let __old = i; let __nv = __old.wrapping_add((((1 as i32)) as u32)); i = __nv; __nv };
            }
        }
        if (!((*(hw_mgr)).icp_use_pil)) {
            (icp_dump_args).cpu_addr = (((((dst) as *mut u8)).wrapping_offset((dumped_len) as isize)) as u64);
            (icp_dump_args).offset = (0 as u64);
            (icp_dump_args).buf_len = remain_len;
            icp_dev_intf = (*(hw_mgr)).icp_dev_intf;
            rc = ((((*(icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((14 as i32)) as u32), (((((&raw mut (icp_dump_args))) as *mut cam_icp_hw_dump_args)) as *mut core::ffi::c_void), (((24u64)) as u32));
            if (rc) != 0 {
                break '__lbl_end;
            }
            { let __old = dumped_len; let __nv = __old.wrapping_add((icp_dump_args).offset); dumped_len = __nv; __nv };
            (*(md)).fw_img = (((icp_dump_args).cpu_addr) as *mut core::ffi::c_void);
        }
    } // label: end
    return dumped_len;
    0 as u64
}

// source line 5293
unsafe extern "C" fn cam_icp_mgr_device_deinit(mut hw_mgr: *mut cam_icp_hw_mgr) {
    let mut dev_info: *mut cam_icp_hw_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut send_freq_info: bool = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_1; }
            dev_info = (((((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))) as *mut cam_icp_hw_device_info);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(dev_info)).hw_dev_cnt))) { break '__kf_loop_2; }
                    dev_intf = (*((*(dev_info)).dev_intf).wrapping_offset((j) as isize));
                    if (!(!(dev_intf).is_null())) {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_device_deinit\0".as_ptr()) as *const u8), (5306 as i32), ((b"[%s] Device intf for %s[%u] is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(dev_info)).dev_name, j);
 };
                        return;
                    }
                    ((((*(dev_intf)).hw_ops).deinit).unwrap_unchecked())((*(dev_intf)).hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                }
            }
        }
    }
    dev_intf = (*(hw_mgr)).icp_dev_intf;
    if (!(!(dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_device_deinit\0".as_ptr()) as *const u8), (5316 as i32), ((b"[%s] ICP device interface is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return;
    }
    ((((*(dev_intf)).hw_ops).deinit).unwrap_unchecked())((*(dev_intf)).hw_priv, (((((&raw mut (send_freq_info))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
}

// source line 5322
unsafe extern "C" fn cam_icp_mgr_hw_close(mut hw_priv: *mut core::ffi::c_void, mut hw_close_args: *mut core::ffi::c_void) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((hw_priv) as *mut cam_icp_hw_mgr);
    let mut close_args: *mut cam_icp_mgr_hw_args = ((hw_close_args) as *mut cam_icp_mgr_hw_args);
    let mut rc: i32 = (0 as i32);
    if (!(!(close_args).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_close\0".as_ptr()) as *const u8), (5329 as i32), ((b"close args can't be NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hw_close\0".as_ptr()) as *const u8), (5333 as i32), ((b"[%s] Enter\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    if (!((*(hw_mgr)).icp_booted)) {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hw_close\0".as_ptr()) as *const u8), (5335 as i32), ((b"[%s] hw mgr is already closed\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
        return (0 as i32);
    }
    if (!(!((*(hw_mgr)).icp_dev_intf).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hw_close\0".as_ptr()) as *const u8), (5340 as i32), ((b"[%s] ICP device interface is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if cam_presil_mode_enabled() {
        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_mgr_hw_close\0".as_ptr()) as *const u8), (5345 as i32), ((b"PRESIL-ICP-B2B-HFI-INIT No Shutdown No Deinit No HFIfreeMem\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    cam_icp_mgr_proc_shutdown(hw_mgr, (*(close_args)).use_proxy_boot_up, (*(close_args)).skip_icp_init);
    if (*(close_args)).hfi_setup {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hw_close\0".as_ptr()) as *const u8), (5354 as i32), ((b"[%s] hw mgr is freeing hfi mem\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
        cam_hfi_deinit((*(hw_mgr)).hfi_handle);
        cam_icp_free_hfi_mem(hw_mgr);
        (*(hw_mgr)).hfi_init_done = ((0 as i32)) != 0;
    }
    (*(hw_mgr)).icp_booted = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hw_close\0".as_ptr()) as *const u8), (5362 as i32), ((b"[%s] Exit\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    return rc;
}

// source line 5366
unsafe extern "C" fn cam_icp_mgr_device_init(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut dev_info: *mut cam_icp_hw_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    '__lbl_hw_dev_deinit: {
        rc = (0 as i32);
        dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_1; }
                dev_info = (((((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))) as *mut cam_icp_hw_device_info);
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(dev_info)).hw_dev_cnt))) { break '__kf_loop_2; }
                        dev_intf = (*((*(dev_info)).dev_intf).wrapping_offset((j) as isize));
                        if (!(!(dev_intf).is_null())) {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_device_init\0".as_ptr()) as *const u8), (5378 as i32), ((b"Device intf for %s[%u] is NULL\0".as_ptr()) as *const u8), (*(dev_info)).dev_name, j);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_hw_dev_deinit;
                        }
                        rc = ((((*(dev_intf)).hw_ops).init).unwrap_unchecked())((*(dev_intf)).hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_device_init\0".as_ptr()) as *const u8), (5386 as i32), ((b"[%s] Failed to init %s[%u]\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(dev_info)).dev_name, j);
 };
                            break '__lbl_hw_dev_deinit;
                        }
                    }
                }
            }
        }
        return rc;
    } // label: hw_dev_deinit
    {
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
            dev_info = (((((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))) as *mut cam_icp_hw_device_info);
            j = (((if ((j) == (((1 as i32)).wrapping_neg())) { (((*(dev_info)).hw_dev_cnt).wrapping_sub((((1 as i32)) as u32))) } else { ((((j).wrapping_sub((1 as i32)))) as u32) })) as i32);
            {
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
                    if !(((j) >= ((0 as i32)))) { break '__kf_loop_4; }
                    dev_intf = (*((*(dev_info)).dev_intf).wrapping_offset((j) as isize));
                    ((((*(dev_intf)).hw_ops).deinit).unwrap_unchecked())((*(dev_intf)).hw_priv, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
                }
            }
        }
    }
    return rc;
    0 as i32
}

// source line 5407
unsafe extern "C" fn cam_icp_mgr_init_all_cores(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut send_freq_info: bool = false;
    '__lbl_deinit_icp: {
        dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
        send_freq_info = ((0 as i32)) != 0;
        dev_intf = (*(hw_mgr)).icp_dev_intf;
        if (!(!(dev_intf).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_init_all_cores\0".as_ptr()) as *const u8), (5415 as i32), ((b"Invalid ICP device interface\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = ((((*(dev_intf)).hw_ops).init).unwrap_unchecked())((*(dev_intf)).hw_priv, (((((&raw mut (send_freq_info))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_init_all_cores\0".as_ptr()) as *const u8), (5420 as i32), ((b"Failed in ICP init rc=%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        rc = cam_icp_mgr_device_init(hw_mgr);
        if (rc) != 0 {
            break '__lbl_deinit_icp;
        }
        return rc;
    } // label: deinit_icp
    ((((*(dev_intf)).hw_ops).deinit).unwrap_unchecked())((*(dev_intf)).hw_priv, (((((&raw mut (send_freq_info))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
    return rc;
    0 as i32
}

// source line 5436
unsafe extern "C" fn cam_icp_mgr_hfi_init(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut icp_dev_intf: *mut cam_hw_intf = (*(hw_mgr)).icp_dev_intf;
    let mut hfi_mem: hfi_mem_info = { let mut __init: hfi_mem_info = core::mem::zeroed();
__init };
    let mut hfi_ops: *const hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const hfi_ops);
    let mut rc: i32 = 0 as i32;
    if (!(!(icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hfi_init\0".as_ptr()) as *const u8), (5444 as i32), ((b"[%s] ICP device interface is invalid\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_icp_mgr_populate_hfi_mem_info(hw_mgr, (((&raw mut (hfi_mem))) as *mut hfi_mem_info));
    rc = cam_icp_get_hfi_device_ops((*(icp_dev_intf)).hw_type, (((&raw mut (hfi_ops))) as *mut *const hfi_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hfi_init\0".as_ptr()) as *const u8), (5452 as i32), ((b"[%s] Fail to get HFI device ops rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        return rc;
    }
    if (*(hw_mgr)).synx_signaling_en {
        if (((((*(hw_mgr)).hfi_mem).fw_uncached_global_sync).iova) >= ((((*(hw_mgr)).hfi_mem).fw_uncached_generic).iova)) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hfi_init\0".as_ptr()) as *const u8), (5463 as i32), ((b"global sync memory [start: 0x%x] expected to be at the start of FW uncached [uncached_generic start: 0x%x]\0".as_ptr()) as *const u8), (((*(hw_mgr)).hfi_mem).fw_uncached_global_sync).iova, (((*(hw_mgr)).hfi_mem).fw_uncached_generic).iova);
 };
            return ((22 as i32)).wrapping_neg();
        }
        { let __lp = ((&raw mut ((hfi_mem).fw_uncached).iova)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((((*(hw_mgr)).hfi_mem).fw_uncached_global_sync).len) as u32)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((hfi_mem).fw_uncached).len)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub((((*(hw_mgr)).hfi_mem).fw_uncached_global_sync).len); *__lp = __nv; __nv };
    }
    rc = cam_hfi_init((*(hw_mgr)).hfi_handle, (((&raw mut (hfi_mem))) as *mut hfi_mem_info), hfi_ops, (*(icp_dev_intf)).hw_priv, (0 as u8));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hfi_init\0".as_ptr()) as *const u8), (5481 as i32), ((b"[%s] Failed to init HFI rc=%d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hfi_init\0".as_ptr()) as *const u8), (5486 as i32), ((b"[%s] hw mgr succeed hfi init with hfi handle: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(hw_mgr)).hfi_handle);
 };
}
 };
    return rc;
}

// source line 5491
unsafe extern "C" fn cam_icp_mgr_send_fw_init(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut icp_dev_intf: *mut cam_hw_intf = (*(hw_mgr)).icp_dev_intf;
    let mut rem_jiffies: u64 = 0 as u64;
    let mut timeout: i32 = (5000 as i32);
    if (!(!(icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_fw_init\0".as_ptr()) as *const u8), (5499 as i32), ((b"%s: ICP device interface is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    reinit_completion((((&raw mut (*(hw_mgr)).icp_complete)) as *mut completion));
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_send_fw_init\0".as_ptr()) as *const u8), (5505 as i32), ((b"[%s] Sending HFI init command\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    rc = ((((*(icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_fw_init\0".as_ptr()) as *const u8), (5510 as i32), ((b"[%s] Failed in sending HFI init command rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        return rc;
    }
    rem_jiffies = { let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut rem_jiffies: u64 = 0 as u64;
start_time = ns_to_timespec64(ktime_get());
rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(hw_mgr)).icp_complete)) as *mut completion), msecs_to_jiffies(((timeout) as u32)));
if (!((rem_jiffies) != 0)) {
    end_time = ns_to_timespec64(ktime_get());
    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_fw_init\0".as_ptr()) as *const u8), (5518 as i32), ((b"[%s] FW response timeout for FW init handle command (timeout: %ums start: timestamp:[%lld:%06lld] end: timestamp:[%lld:%06lld])\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), jiffies_to_msecs(msecs_to_jiffies(((timeout) as u32))), (start_time).tv_sec, { let __a: i64 = (start_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (end_time).tv_sec, { let __a: i64 = (end_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
rem_jiffies };
    if (!((rem_jiffies) != 0)) {
        rc = ((110 as i32)).wrapping_neg();
        cam_icp_dump_debug_info(hw_mgr, ((0 as i32)) != 0);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_send_fw_init\0".as_ptr()) as *const u8), (5524 as i32), ((b"[%s] Done Waiting for INIT DONE Message\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    return rc;
}

// source line 5529
unsafe extern "C" fn cam_icp_mgr_send_memory_region_info(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut set_prop: *mut hfi_cmd_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_prop);
    let mut region_info: *mut hfi_cmd_config_mem_regions = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_config_mem_regions);
    let mut num_regions: u32 = (0 as u32);
    let mut payload_size: u64 = 0 as u64;
    if (*(hw_mgr)).synx_signaling_en {
        { let __old = num_regions; let __nv = __old.wrapping_add((((4 as i32)) as u32)); num_regions = __nv; __nv };
    }
    if (*(hw_mgr)).fw_based_sys_caching {
        { let __old = num_regions; let __nv = __old.wrapping_add((((1 as i32)) as u32)); num_regions = __nv; __nv };
    }
    if (!((num_regions) != 0)) {
        return (0 as i32);
    }
    payload_size = (((40 as u64)).wrapping_add((((20u64)).wrapping_mul(((((num_regions).wrapping_sub((((1 as i32)) as u32)))) as u64)))));
    set_prop = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(payload_size, (3264 as u32), ((b"cam_icp_mgr_send_memory_region_info\0".as_ptr()) as *const u8), (5550 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(payload_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(payload_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut hfi_cmd_prop);
    if (!(!(set_prop).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut (*(set_prop)).size)) as *mut u32, ((payload_size) as u32));
    core::ptr::write_unaligned(((&raw mut (*(set_prop)).pkt_type)) as *mut u32, (((65539 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(set_prop)).num_prop)) as *mut u32, (((1 as i32)) as u32));
    (*((((&raw mut (*(set_prop)).prop_data_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((14 as i32)) as u32);
    region_info = (((((((((&raw mut (*(set_prop)).prop_data_flex)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut hfi_cmd_config_mem_regions);
    if (*(hw_mgr)).synx_signaling_en {
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).region_id)) as *mut u32, (0 as u32));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).region_type)) as *mut u32, (((1 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).start_addr)) as *mut u64, (((((*(hw_mgr)).hfi_mem).fw_uncached_global_sync).iova) as u64));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).size)) as *mut u32, (((((*(hw_mgr)).hfi_mem).fw_uncached_global_sync).len) as u32));
        { let __up = ((&raw mut (*(region_info)).num_valid_regions)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).region_id)) as *mut u32, (((1 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).region_type)) as *mut u32, (((2 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).start_addr)) as *mut u64, (((((*(hw_mgr)).hfi_mem).synx_hwmutex).iova) as u64));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).size)) as *mut u32, (((((*(hw_mgr)).hfi_mem).synx_hwmutex).len) as u32));
        { let __up = ((&raw mut (*(region_info)).num_valid_regions)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).region_id)) as *mut u32, (((2 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).region_type)) as *mut u32, (((2 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).start_addr)) as *mut u64, (((((*(hw_mgr)).hfi_mem).ipc_hwmutex).iova) as u64));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).size)) as *mut u32, (((((*(hw_mgr)).hfi_mem).ipc_hwmutex).len) as u32));
        { let __up = ((&raw mut (*(region_info)).num_valid_regions)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).region_id)) as *mut u32, (((3 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).region_type)) as *mut u32, (((2 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).start_addr)) as *mut u64, (((((*(hw_mgr)).hfi_mem).global_cntr).iova) as u64));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).size)) as *mut u32, (((((*(hw_mgr)).hfi_mem).global_cntr).len) as u32));
        { let __up = ((&raw mut (*(region_info)).num_valid_regions)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_send_memory_region_info\0".as_ptr()) as *const u8), (5614 as i32), ((b"Synx mem regions global_sync[0x%x:0x%x] synx_hw_mutex[0x%x:0x%x] ipc_hw_mutex[0x%x:0x%x] global_cntr[0x%x:0x%x]\0".as_ptr()) as *const u8), (((*(hw_mgr)).hfi_mem).fw_uncached_global_sync).iova, (((*(hw_mgr)).hfi_mem).fw_uncached_global_sync).len, (((*(hw_mgr)).hfi_mem).synx_hwmutex).iova, (((*(hw_mgr)).hfi_mem).synx_hwmutex).len, (((*(hw_mgr)).hfi_mem).ipc_hwmutex).iova, (((*(hw_mgr)).hfi_mem).ipc_hwmutex).len, (((*(hw_mgr)).hfi_mem).global_cntr).iova, (((*(hw_mgr)).hfi_mem).global_cntr).len);
 };
}
 };
    }
    if (*(hw_mgr)).fw_based_sys_caching {
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).region_id)) as *mut u32, (((4 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).region_type)) as *mut u32, (((2 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).start_addr)) as *mut u64, (((((*(hw_mgr)).hfi_mem).llcc_reg).iova) as u64));
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(region_info)).region_info_flex)) as *mut hfi_cmd_mem_region_info)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32)) as isize))).size)) as *mut u32, (((((*(hw_mgr)).hfi_mem).llcc_reg).len) as u32));
        { let __up = ((&raw mut (*(region_info)).num_valid_regions)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_send_memory_region_info\0".as_ptr()) as *const u8), (5632 as i32), ((b"LLCC mem regions llcc_reg[0x%x:0x%x]\0".as_ptr()) as *const u8), (((*(hw_mgr)).hfi_mem).llcc_reg).iova, (((*(hw_mgr)).hfi_mem).llcc_reg).len);
 };
}
 };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_send_memory_region_info\0".as_ptr()) as *const u8), (5637 as i32), ((b"Mem region property payload size: %zu num_regions: %u\0".as_ptr()) as *const u8), payload_size, core::ptr::read_unaligned(((&raw mut (*(region_info)).num_valid_regions)) as *const u32));
 };
}
 };
    hfi_write_cmd((*(hw_mgr)).hfi_handle, ((set_prop) as *mut core::ffi::c_void));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((set_prop) as *const core::ffi::c_void)); } } else { { kvfree(((set_prop) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 5645
unsafe extern "C" fn cam_icp_mgr_hw_open_u(mut hw_mgr_priv: *mut core::ffi::c_void, mut download_fw_args: *mut core::ffi::c_void) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((hw_mgr_priv) as *mut cam_icp_hw_mgr);
    let mut rc: i32 = (0 as i32);
    let mut open_args: cam_icp_mgr_hw_args = { let mut __init: cam_icp_mgr_hw_args = core::mem::zeroed();
__init.icp_pc = ((0 as i32)) != 0;
__init };
    if (!(!(hw_mgr).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open_u\0".as_ptr()) as *const u8), (5652 as i32), ((b"Null hw mgr\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    (open_args).hfi_setup = ((1 as i32)) != 0;
    (open_args).use_proxy_boot_up = ((0 as i32)) != 0;
    (open_args).icp_pc = (*(hw_mgr)).icp_pc_flag;
    if !(download_fw_args).is_null() {
        (open_args).icp_pc = (!((*(((download_fw_args) as *mut bool)))));
    }
    if cam_presil_mode_enabled() {
        { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_icp_mgr_hw_open_u\0".as_ptr()) as *const u8), (5666 as i32), ((b"[%s] hw_open from umd skipped for presil\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    rc = cam_icp_mgr_hw_open(((hw_mgr) as *mut core::ffi::c_void), (((((&raw mut (open_args))) as *mut cam_icp_mgr_hw_args)) as *mut core::ffi::c_void));
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
}

// source line 5677
unsafe extern "C" fn cam_icp_mgr_icp_resume(mut hw_mgr: *mut cam_icp_hw_mgr, mut resume_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut icp_dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut send_freq_info: bool = false;
    let mut res_args: *mut cam_icp_mgr_hw_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_mgr_hw_args);
    '__lbl_hw_deinit: {
        '__lbl_power_collapse: {
            rc = (0 as i32);
            icp_dev_intf = (*(hw_mgr)).icp_dev_intf;
            res_args = ((resume_args) as *mut cam_icp_mgr_hw_args);
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_icp_resume\0".as_ptr()) as *const u8), (5686 as i32), ((b"[%s] Enter\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
            if (!(!(resume_args).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_icp_resume\0".as_ptr()) as *const u8), (5689 as i32), ((b"resume_args can't be NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!(icp_dev_intf).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_icp_resume\0".as_ptr()) as *const u8), (5694 as i32), ((b"[%s] ICP device interface is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (!((*(hw_mgr)).icp_booted)) {
                (*(res_args)).icp_pc = ((0 as i32)) != 0;
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_icp_resume\0".as_ptr()) as *const u8), (5700 as i32), ((b"[%s] booting ICP processor\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
                rc = cam_icp_mgr_hw_open(((hw_mgr) as *mut core::ffi::c_void), ((res_args) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_icp_resume\0".as_ptr()) as *const u8), (5703 as i32), ((b"[%s] hw_open from kmd %s %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (if (rc) != 0 { ((b"failed\0".as_ptr()) as *mut u8) } else { ((b"success\0".as_ptr()) as *mut u8) }), rc);
 };
}
 };
                return rc;
            }
            send_freq_info = ((1 as i32)) != 0;
            if (!((*(res_args)).skip_icp_init)) {
                rc = ((((*(icp_dev_intf)).hw_ops).init).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((((&raw mut (send_freq_info))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_icp_resume\0".as_ptr()) as *const u8), (5714 as i32), ((b"[%s] Failed to init ICP hw rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                    return rc;
                }
            }
            rc = cam_icp_mgr_proc_resume(hw_mgr, (*(res_args)).use_proxy_boot_up);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_icp_resume\0".as_ptr()) as *const u8), (5721 as i32), ((b"[%s] Failed to resume proc rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                break '__lbl_hw_deinit;
            }
            if (*(res_args)).hfi_setup {
                rc = cam_icp_mgr_hfi_resume(hw_mgr);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_icp_resume\0".as_ptr()) as *const u8), (5729 as i32), ((b"[%s] Failed to resume HFI rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                    break '__lbl_power_collapse;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_icp_resume\0".as_ptr()) as *const u8), (5734 as i32), ((b"[%s] Exit\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
            return rc;
        } // label: power_collapse
        __power_collapse(hw_mgr, res_args);
    } // label: hw_deinit
    send_freq_info = ((0 as i32)) != 0;
    ((((*(icp_dev_intf)).hw_ops).deinit).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((((&raw mut (send_freq_info))) as *mut bool)) as *mut core::ffi::c_void), (((1u64)) as u32));
    return rc;
    0 as i32
}

// source line 5747
unsafe extern "C" fn cam_icp_mgr_hw_open(mut hw_mgr_priv: *mut core::ffi::c_void, mut hw_args: *mut core::ffi::c_void) -> i32 {
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut dump_type: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut open_args: *mut cam_icp_mgr_hw_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_mgr_hw_args);
    '__lbl_alloc_hfi_mem_failed: {
        '__lbl_dev_init_fail: {
            '__lbl_boot_failed: {
                '__lbl_hfi_init_failed: {
                    '__lbl_fw_init_failed: {
                        hw_mgr = ((hw_mgr_priv) as *mut cam_icp_hw_mgr);
                        rc = (0 as i32);
                        open_args = ((hw_args) as *mut cam_icp_mgr_hw_args);
                        if (!(!(hw_mgr).is_null())) {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5758 as i32), ((b"hw_mgr is NULL\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        if ((((((*(hw_mgr)).icp_booted) as i32)) != 0) && (((((*(hw_mgr)).hfi_init_done) as i32)) != 0)) {
                            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5763 as i32), ((b"[%s] ICP already booted\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
                            return rc;
                        }
                        if (!(!((*(hw_mgr)).icp_dev_intf).is_null())) {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5769 as i32), ((b"[%s] ICP device interface is invalid\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        if (!(!(open_args).is_null())) {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5774 as i32), ((b"open args can't be NULL\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        if (atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5779 as i32), ((b"[%s] recovery in progress\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                            return ((11 as i32)).wrapping_neg();
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5783 as i32), ((b"[%s] Start icp hw open\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
                        atomic_set((((&raw mut (*(hw_mgr)).load_in_process)) as *mut atomic_t), (1 as i32));
                        if (*(open_args)).hfi_setup {
                            rc = cam_icp_allocate_hfi_mem(hw_mgr);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5790 as i32), ((b"[%s] Failed in alloc hfi mem, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                break '__lbl_alloc_hfi_mem_failed;
                            }
                        }
                        if (!((*(open_args)).skip_icp_init)) {
                            rc = cam_icp_mgr_init_all_cores(hw_mgr);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5799 as i32), ((b"[%s] Failed in device init, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                break '__lbl_dev_init_fail;
                            }
                        }
                        if (!((*(hw_mgr)).icp_booted)) {
                            rc = cam_icp_mgr_proc_boot(hw_mgr, (*(open_args)).use_proxy_boot_up);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5808 as i32), ((b"[%s] Failed in proc boot, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                break '__lbl_boot_failed;
                            }
                        } else {
                            if (!((*(hw_mgr)).icp_resumed)) {
                                rc = cam_icp_mgr_proc_resume(hw_mgr, (*(open_args)).use_proxy_boot_up);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5815 as i32), ((b"[%s] Failed in proc resume, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                    break '__lbl_boot_failed;
                                }
                            }
                        }
                        if (*(open_args)).hfi_setup {
                            rc = cam_icp_mgr_hfi_init(hw_mgr);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5824 as i32), ((b"[%s] Failed in hfi init, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                dump_type = (((3 as u64)) as u32);
                                ((((*((*(hw_mgr)).icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(hw_mgr)).icp_dev_intf)).hw_priv, (((15 as i32)) as u32), (((((&raw mut (dump_type))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
                                break '__lbl_hfi_init_failed;
                            }
                            rc = cam_icp_mgr_send_fw_init(hw_mgr);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5834 as i32), ((b"[%s] Failed in sending fw init, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                break '__lbl_fw_init_failed;
                            }
                            rc = cam_icp_mgr_send_memory_region_info(hw_mgr);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5841 as i32), ((b"[%s] Failed in sending mem region info, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                break '__lbl_fw_init_failed;
                            }
                            (*(hw_mgr)).hfi_init_done = ((1 as i32)) != 0;
                        }
                        (*(hw_mgr)).ctxt_cnt = (0 as u32);
                        (*(hw_mgr)).icp_booted = ((1 as i32)) != 0;
                        atomic_set((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t), (0 as i32));
                        atomic_set((((&raw mut (*(hw_mgr)).load_in_process)) as *mut atomic_t), (0 as i32));
                        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5853 as i32), ((b"[%s] FW download done successfully\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                        if (!((*(open_args)).skip_icp_init)) {
                            rc = cam_icp_device_deint(hw_mgr);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5859 as i32), ((b"[%s] Failed in device deinit rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                            }
                        }
                        if (!((*(open_args)).icp_pc)) {
                            return rc;
                        }
                        rc = cam_icp_mgr_icp_power_collapse(hw_mgr, ((open_args) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5868 as i32), ((b"[%s] Failed in icp power collapse rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hw_open\0".as_ptr()) as *const u8), (5870 as i32), ((b"[%s] deinit all clocks at boot up\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
                        return rc;
                    } // label: fw_init_failed
                    cam_hfi_deinit((*(hw_mgr)).hfi_handle);
                    (*(hw_mgr)).hfi_init_done = ((0 as i32)) != 0;
                } // label: hfi_init_failed
                cam_icp_mgr_proc_shutdown(hw_mgr, (*(open_args)).use_proxy_boot_up, (*(open_args)).skip_icp_init);
            } // label: boot_failed
            cam_icp_mgr_device_deinit(hw_mgr);
        } // label: dev_init_fail
        cam_icp_free_hfi_mem(hw_mgr);
    } // label: alloc_hfi_mem_failed
    atomic_set((((&raw mut (*(hw_mgr)).load_in_process)) as *mut atomic_t), (0 as i32));
    return rc;
    0 as i32
}

// source line 5887
unsafe extern "C" fn cam_icp_mgr_hfi_init_util(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dump_type: u32 = 0 as u32;
    '__lbl_end: {
        rc = cam_icp_mgr_hfi_init(hw_mgr);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hfi_init_util\0".as_ptr()) as *const u8), (5895 as i32), ((b"[%s] Failed in hfi init, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
            dump_type = (((3 as u64)) as u32);
            ((((*((*(hw_mgr)).icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*((*(hw_mgr)).icp_dev_intf)).hw_priv, (((15 as i32)) as u32), (((((&raw mut (dump_type))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
            break '__lbl_end;
        }
        rc = cam_icp_mgr_send_memory_region_info(hw_mgr);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hfi_init_util\0".as_ptr()) as *const u8), (5905 as i32), ((b"[%s] Failed in sending mem region info, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
            break '__lbl_end;
        }
        (*(hw_mgr)).hfi_init_done = ((1 as i32)) != 0;
    } // label: end
    return rc;
    0 as i32
}

// source line 5915
unsafe extern "C" fn cam_icp_mgr_restart_icp(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut use_proxy_boot_up: bool = false;
    '__lbl_end: {
        use_proxy_boot_up = ((0 as i32)) != 0;
        if (*(hw_mgr)).icp_booted {
            cam_icp_mgr_proc_shutdown(hw_mgr, use_proxy_boot_up, (!((*(hw_mgr)).hfi_init_done)));
        }
        rc = cam_icp_mgr_init_all_cores(hw_mgr);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_restart_icp\0".as_ptr()) as *const u8), (5928 as i32), ((b"[%s] Failed in device init, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
            return rc;
        }
        rc = cam_icp_mgr_proc_boot(hw_mgr, use_proxy_boot_up);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_restart_icp\0".as_ptr()) as *const u8), (5936 as i32), ((b"[%s] Failed in proc boot, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
            break '__lbl_end;
        }
        if (*(hw_mgr)).hfi_init_done {
            cam_hfi_deinit((*(hw_mgr)).hfi_handle);
            rc = cam_icp_mgr_hfi_init_util(hw_mgr);
            if (rc) != 0 {
                break '__lbl_end;
            }
        } else {
            rc = cam_icp_allocate_hfi_mem(hw_mgr);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_restart_icp\0".as_ptr()) as *const u8), (5951 as i32), ((b"[%s] Failed in alloc hfi mem, rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                break '__lbl_end;
            }
            rc = cam_icp_mgr_hfi_init_util(hw_mgr);
            if (rc) != 0 {
                cam_icp_free_hfi_mem(hw_mgr);
                break '__lbl_end;
            }
        }
        (*(hw_mgr)).icp_booted = ((1 as i32)) != 0;
        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_mgr_restart_icp\0".as_ptr()) as *const u8), (5964 as i32), ((b"[%s] FW download done successfully\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
    } // label: end
    cam_icp_mgr_device_deinit(hw_mgr);
    return rc;
    0 as i32
}

// source line 5971
unsafe extern "C" fn cam_icp_mgr_handle_config_err(mut config_args: *mut cam_hw_config_args, mut ctx_data: *mut cam_icp_hw_ctx_data, mut idx: i32) -> i32 {
    let mut icp_evt_data: cam_icp_hw_buf_done_evt_data = core::mem::zeroed::<cam_icp_hw_buf_done_evt_data>();
    let mut buf_data: cam_hw_done_event_data = { let mut __init: cam_hw_done_event_data = core::mem::zeroed();
__init.num_handles = (0 as u32);
__init };
    (buf_data).request_id = (*((((*(config_args)).r#priv) as *mut u64)));
    (buf_data).evt_param = (((104 as i32)) as u32);
    (icp_evt_data).evt_id = (((1 as i32)) as u32);
    (icp_evt_data).buf_done_data = (((((&raw mut (buf_data))) as *mut cam_hw_done_event_data)) as *mut core::ffi::c_void);
    (((*(ctx_data)).ctxt_event_cb).unwrap_unchecked())((*(ctx_data)).context_priv, (0 as u32), (((((&raw mut (icp_evt_data))) as *mut cam_icp_hw_buf_done_evt_data)) as *mut core::ffi::c_void));
    (*((((&raw mut ((*(ctx_data)).hfi_frame_process).request_id)) as *mut u64)).wrapping_offset((idx) as isize)) = (0 as u64);
    (*((((&raw mut ((*(ctx_data)).hfi_frame_process).fw_process_flag)) as *mut bool)).wrapping_offset((idx) as isize)) = ((0 as i32)) != 0;
    clear_bit(((idx) as i64), ((((*(ctx_data)).hfi_frame_process).bitmap) as *mut u64));
    return (0 as i32);
}

// source line 5993
unsafe extern "C" fn cam_icp_mgr_enqueue_config(mut hw_mgr: *mut cam_icp_hw_mgr, mut config_args: *mut cam_hw_config_args) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut request_id: u64 = (0 as u64);
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut task_data: *mut hfi_cmd_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_work_data);
    let mut hw_update_entries: *mut cam_hw_update_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_update_entry);
    let mut frame_info: *mut icp_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icp_frame_info);
    if (atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    frame_info = (((*(config_args)).r#priv) as *mut icp_frame_info);
    request_id = (*(frame_info)).request_id;
    hw_update_entries = (*(config_args)).hw_update_entries;
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_enqueue_config\0".as_ptr()) as *const u8), (6011 as i32), ((b"[%s] req_id = %lld %pK\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), request_id, (*(config_args)).r#priv);
 };
}
 };
    task = cam_req_mgr_workq_get_task((*(hw_mgr)).cmd_work);
    if (!(!(task).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_enqueue_config\0".as_ptr()) as *const u8), (6015 as i32), ((b"[%s] no empty task\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    task_data = (((*(task)).payload) as *mut hfi_cmd_work_data);
    (*(task_data)).data = (((*(hw_update_entries)).addr) as *mut core::ffi::c_void);
    (*(task_data)).request_id = ((request_id) as i32);
    (*(task_data)).r#type = (((1 as i32)) as u32);
    (*(task)).process_cb = Some(cam_icp_mgr_process_cmd);
    rc = cam_req_mgr_workq_enqueue_task(task, ((hw_mgr) as *mut core::ffi::c_void), (0 as i32));
    return rc;
}

// source line 6030
unsafe extern "C" fn cam_icp_mgr_send_config_io(mut ctx_data: *mut cam_icp_hw_ctx_data, mut io_buf_addr: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (((*(ctx_data)).hw_mgr_priv) as *mut cam_icp_hw_mgr);
    let mut task_data: *mut hfi_cmd_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_work_data);
    let mut ioconfig_cmd: hfi_cmd_dev_async = core::mem::zeroed::<hfi_cmd_dev_async>();
    let mut rem_jiffies: u64 = 0 as u64;
    let mut timeout: i32 = (5000 as i32);
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut size_in_words: u32 = 0 as u32;
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    task = cam_req_mgr_workq_get_task((*(hw_mgr)).cmd_work);
    if (!(!(task).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_icp_mgr_send_config_io\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_config_io\0".as_ptr()) as *const u8), (6045 as i32), ((b"%s: No free cmd task\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
 };
        return ((12 as i32)).wrapping_neg();
    }
    match (((*((*(ctx_data)).device_info)).hw_dev_type) as i128) {
        3 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (ioconfig_cmd).opcode)) as *mut u32, (((1 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (ioconfig_cmd).pkt_type)) as *mut u32, (((16842766 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (ioconfig_cmd).opcode)) as *mut u32, (((5 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (ioconfig_cmd).pkt_type)) as *mut u32, (((16842766 as i32)) as u32));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (ioconfig_cmd).opcode)) as *mut u32, (((1 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (ioconfig_cmd).pkt_type)) as *mut u32, (((67174414 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_config_io\0".as_ptr()) as *const u8), (6064 as i32), ((b"%s Invalid hw dev type not supported: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((*(ctx_data)).device_info)).hw_dev_type);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    reinit_completion((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
    ctx_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (2080 as u32), ((b"cam_icp_mgr_send_config_io\0".as_ptr()) as *const u8), (6070 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_hw_ctx_info);
    if (!(!(ctx_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_config_io\0".as_ptr()) as *const u8), (6072 as i32), ((b"Failed in allocating memory for ICP ctx info\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(ctx_info)).ctx_id = (*(ctx_data)).ctx_id;
    (*(ctx_info)).ctx_data = ctx_data;
    (*(ctx_info)).need_lock = ((0 as i32)) != 0;
    core::ptr::write_unaligned(((&raw mut (ioconfig_cmd).size)) as *mut u32, (((40u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (ioconfig_cmd).num_fw_handles)) as *mut u32, (((1 as i32)) as u32));
    (*((((&raw mut (ioconfig_cmd).fw_handles_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(ctx_data)).fw_handle;
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ioconfig_cmd).payload)) as *mut __anon_rec_2443cd608ed2)).indirect)) as *mut u32, io_buf_addr);
    core::ptr::write_unaligned(((&raw mut (ioconfig_cmd).user_data1)) as *mut u64, ((ctx_info) as u64));
    core::ptr::write_unaligned(((&raw mut (ioconfig_cmd).user_data2)) as *mut u64, (0 as u64));
    task_data = (((*(task)).payload) as *mut hfi_cmd_work_data);
    (*(task_data)).data = (((((&raw mut (ioconfig_cmd))) as *mut hfi_cmd_dev_async)) as *mut core::ffi::c_void);
    (*(task_data)).request_id = (0 as i32);
    (*(task_data)).r#type = (((2 as i32)) as u32);
    (*(task)).process_cb = Some(cam_icp_mgr_process_cmd);
    size_in_words = (((*((((*(task_data)).data) as *mut u32)))) >> (((2 as i32)) as u32));
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_send_config_io\0".as_ptr()) as *const u8), (6093 as i32), ((b"%s: size_in_words %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), size_in_words);
 };
}
 };
    rc = cam_req_mgr_workq_enqueue_task(task, ((hw_mgr) as *mut core::ffi::c_void), (0 as i32));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_icp_mgr_send_config_io\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_config_io\0".as_ptr()) as *const u8), (6098 as i32), ((b"%s: Failed to enqueue io config task\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
        return rc;
    }
    rem_jiffies = { let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut rem_jiffies: u64 = 0 as u64;
start_time = ns_to_timespec64(ktime_get());
rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion), msecs_to_jiffies(((timeout) as u32)));
if (!((rem_jiffies) != 0)) {
    end_time = ns_to_timespec64(ktime_get());
    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_config_io\0".as_ptr()) as *const u8), (6107 as i32), ((b"%s: FW response timeout for send IO cfg handle command on (timeout: %ums start: timestamp:[%lld:%06lld] end: timestamp:[%lld:%06lld])\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), jiffies_to_msecs(msecs_to_jiffies(((timeout) as u32))), (start_time).tv_sec, { let __a: i64 = (start_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (end_time).tv_sec, { let __a: i64 = (end_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
rem_jiffies };
    if (!((rem_jiffies) != 0)) {
        rc = ((121 as i32)).wrapping_neg();
        cam_icp_dump_debug_info(hw_mgr, ((0 as i32)) != 0);
    }
    return rc;
}

// source line 6117
unsafe extern "C" fn cam_icp_mgr_send_recfg_io(mut ctx_data: *mut cam_icp_hw_ctx_data, mut ioconfig_cmd: *mut hfi_cmd_dev_async, mut req_id: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (((*(ctx_data)).hw_mgr_priv) as *mut cam_icp_hw_mgr);
    let mut task_data: *mut hfi_cmd_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_work_data);
    let mut task: *mut crm_workq_task = cam_req_mgr_workq_get_task((*(hw_mgr)).cmd_work);
    if (!(!(task).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    task_data = (((*(task)).payload) as *mut hfi_cmd_work_data);
    (*(task_data)).data = ((ioconfig_cmd) as *mut core::ffi::c_void);
    (*(task_data)).request_id = ((req_id) as i32);
    (*(task_data)).r#type = (((1 as i32)) as u32);
    (*(task)).process_cb = Some(cam_icp_mgr_process_cmd);
    rc = cam_req_mgr_workq_enqueue_task(task, ((hw_mgr) as *mut core::ffi::c_void), (0 as i32));
    return rc;
}

// source line 6139
unsafe extern "C" fn cam_icp_mgr_config_hw(mut hw_mgr_priv: *mut core::ffi::c_void, mut config_hw_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut req_id: u64 = 0 as u64;
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut config_args: *mut cam_hw_config_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_config_args);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut frame_info: *mut icp_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icp_frame_info);
    '__lbl_config_err: {
        rc = (0 as i32);
        hw_mgr = ((hw_mgr_priv) as *mut cam_icp_hw_mgr);
        config_args = ((config_hw_args) as *mut cam_hw_config_args);
        ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
        frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icp_frame_info);
        if (((!(!(hw_mgr).is_null()))) || ((!(!(config_args).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_config_hw\0".as_ptr()) as *const u8), (6151 as i32), ((b"Invalid arguments %pK %pK\0".as_ptr()) as *const u8), hw_mgr, config_args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        ctx_data = (((*(config_args)).ctxt_to_hw_map) as *mut cam_icp_hw_ctx_data);
        if (!(((*(config_args)).num_hw_update_entries) != 0)) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_config_hw\0".as_ptr()) as *const u8), (6159 as i32), ((b"%s: No hw update enteries are available\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if cam_presil_mode_enabled() {
            { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_icp_mgr_config_hw\0".as_ptr()) as *const u8), (6166 as i32), ((b"%s: presil: locking frame_in_process %d req id %llu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), atomic_read((((((&raw mut (*(hw_mgr)).frame_in_process)) as *mut atomic_t)) as *const atomic_t)), (*(config_args)).request_id);
 };
}
 };
            down_write((((&raw mut (frame_in_process_sem))) as *mut rw_semaphore));
            atomic_set((((&raw mut (*(hw_mgr)).frame_in_process)) as *mut atomic_t), (1 as i32));
            (*(hw_mgr)).frame_in_process_ctx_id = (((*(ctx_data)).ctx_id) as i32);
            { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_icp_mgr_config_hw\0".as_ptr()) as *const u8), (6172 as i32), ((b"%s: presil: locked frame_in_process req id %llu ctx_id %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(config_args)).request_id, (*(hw_mgr)).frame_in_process_ctx_id);
 };
}
 };
            msleep((((100 as i32)) as u32));
        }
        mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
        if (((*(ctx_data)).state) != ((((2 as i32)) as u32))) {
            mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
            mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_config_hw\0".as_ptr()) as *const u8), (6181 as i32), ((b"%s: is not in use\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        frame_info = (((*(config_args)).r#priv) as *mut icp_frame_info);
        req_id = (*(frame_info)).request_id;
        idx = cam_icp_get_frame_process_idx_from_req_id(ctx_data, req_id);
        if ((idx) >= ((40 as i32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_config_hw\0".as_ptr()) as *const u8), (6190 as i32), ((b"%s: frame process index not found for req_id: %llu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), req_id);
 };
            mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
            mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        if cam_presil_mode_enabled() {
            { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_mgr_config_hw\0".as_ptr()) as *const u8), (6198 as i32), ((b"%s: Sending relevant buffers for request: %llu to presil\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(config_args)).request_id);
 };
            cam_presil_send_buffers_from_packet((*(frame_info)).pkt, (*(hw_mgr)).iommu_hdl, (*(hw_mgr)).iommu_hdl);
        }
        cam_icp_mgr_dev_clk_update(hw_mgr, ctx_data, idx);
        (*((((&raw mut ((*(ctx_data)).hfi_frame_process).fw_process_flag)) as *mut bool)).wrapping_offset((idx) as isize)) = ((1 as i32)) != 0;
        (*((((&raw mut ((*(ctx_data)).hfi_frame_process).submit_timestamp)) as *mut i64)).wrapping_offset((idx) as isize)) = ktime_get();
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_config_hw\0".as_ptr()) as *const u8), (6208 as i32), ((b"%s: req_id %llu, io config %llu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), req_id, (*(frame_info)).io_config);
 };
}
 };
        if (((*(frame_info)).io_config) != ((0 as u64))) {
            { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_mgr_config_hw\0".as_ptr()) as *const u8), (6211 as i32), ((b"%s: Send recfg io\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
            rc = cam_icp_mgr_send_recfg_io(ctx_data, (((&raw mut (*(frame_info)).hfi_cfg_io_cmd)) as *mut hfi_cmd_dev_async), req_id);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_config_hw\0".as_ptr()) as *const u8), (6216 as i32), ((b"%s: Fail to send reconfig io cmd\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
            }
        }
        if ((req_id) <= ((*(ctx_data)).last_flush_req)) {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_config_hw\0".as_ptr()) as *const u8), (6222 as i32), ((b"%s: Anomaly submitting flushed req %llu [last_flush %llu]\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), req_id, (*(ctx_data)).last_flush_req);
 };
        }
        cam_cpas_notify_event((((((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8)) as *const u8), ((req_id) as i32));
        rc = cam_icp_mgr_enqueue_config(hw_mgr, config_args);
        if (rc) != 0 {
            break '__lbl_config_err;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_icp_mgr_config_hw\0".as_ptr()) as *const u8), (6231 as i32), ((b"%s: req_id = %lld queued to FW\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), req_id);
 };
}
 };
        mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        return (0 as i32);
    } // label: config_err
    cam_icp_mgr_handle_config_err(config_args, ctx_data, idx);
    mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 6243
unsafe extern "C" fn cam_icp_mgr_prepare_frame_process_cmd(mut ctx_data: *mut cam_icp_hw_ctx_data, mut hfi_cmd: *mut hfi_cmd_dev_async, mut request_id: u64, mut fw_cmd_buf_iova_addr: u32) -> i32 {
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    ctx_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (2080 as u32), ((b"cam_icp_mgr_prepare_frame_process_cmd\0".as_ptr()) as *const u8), (6251 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_hw_ctx_info);
    if (!(!(ctx_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_prepare_frame_process_cmd\0".as_ptr()) as *const u8), (6253 as i32), ((b"Failed in allocating memory for ICP ctx info\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(ctx_info)).ctx_id = (*(ctx_data)).ctx_id;
    (*(ctx_info)).ctx_data = ctx_data;
    match (((*((*(ctx_data)).device_info)).hw_dev_type) as i128) {
        3 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (*(hfi_cmd)).opcode)) as *mut u32, (((2 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(hfi_cmd)).pkt_type)) as *mut u32, (((16842766 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (*(hfi_cmd)).opcode)) as *mut u32, (((6 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(hfi_cmd)).pkt_type)) as *mut u32, (((16842766 as i32)) as u32));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (*(hfi_cmd)).opcode)) as *mut u32, (((2 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(hfi_cmd)).pkt_type)) as *mut u32, (((67174414 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_prepare_frame_process_cmd\0".as_ptr()) as *const u8), (6275 as i32), ((b"%s: Invalid hw dev type not supported: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((*(ctx_data)).device_info)).hw_dev_type);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    core::ptr::write_unaligned(((&raw mut (*(hfi_cmd)).size)) as *mut u32, (((40u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(hfi_cmd)).num_fw_handles)) as *mut u32, (((1 as i32)) as u32));
    (*((((&raw mut (*(hfi_cmd)).fw_handles_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(ctx_data)).fw_handle;
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hfi_cmd)).payload)) as *mut __anon_rec_2443cd608ed2)).indirect)) as *mut u32, fw_cmd_buf_iova_addr);
    core::ptr::write_unaligned(((&raw mut (*(hfi_cmd)).user_data1)) as *mut u64, ((ctx_info) as u64));
    core::ptr::write_unaligned(((&raw mut (*(hfi_cmd)).user_data2)) as *mut u64, request_id);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_prepare_frame_process_cmd\0".as_ptr()) as *const u8), (6288 as i32), ((b"%s: ctx_data : %pK, request_id :%lld cmd_buf %x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).context_priv, request_id, fw_cmd_buf_iova_addr);
 };
}
 };
    return (0 as i32);
}

// source line 6293
unsafe extern "C" fn cam_icp_mgr_is_valid_inconfig(mut packet: *mut cam_packet) -> bool {
    let mut i: i32 = 0 as i32;
    let mut num_in_map_entries: i32 = (0 as i32);
    let mut in_config_valid: bool = ((0 as i32)) != 0;
    let mut io_cfg_ptr: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    io_cfg_ptr = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).io_configs_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_buf_io_cfg);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(packet)).num_io_configs))) { break '__kf_loop_1; }
            if ((((*(io_cfg_ptr).wrapping_offset((i) as isize))).direction) == ((((1 as i32)) as u32))) {
                { let __old = num_in_map_entries; let __nv = (__old).wrapping_add(1); num_in_map_entries = __nv; __old };
            }
        }
    }
    if ((num_in_map_entries) <= ((16 as i32))) {
        in_config_valid = ((1 as i32)) != 0;
    } else {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_is_valid_inconfig\0".as_ptr()) as *const u8), (6310 as i32), ((b"In config entries(%u) more than allowed(%u)\0".as_ptr()) as *const u8), num_in_map_entries, (16 as i32));
 };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_is_valid_inconfig\0".as_ptr()) as *const u8), (6315 as i32), ((b"number of io config: %u in config: %u max in res: %u\0".as_ptr()) as *const u8), (*(packet)).num_io_configs, num_in_map_entries, (16 as i32));
 };
}
 };
    return in_config_valid;
}

// source line 6320
unsafe extern "C" fn cam_icp_mgr_is_valid_outconfig(mut packet: *mut cam_packet) -> bool {
    let mut i: i32 = 0 as i32;
    let mut num_out_map_entries: i32 = (0 as i32);
    let mut out_config_valid: bool = ((0 as i32)) != 0;
    let mut io_cfg_ptr: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    io_cfg_ptr = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).io_configs_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_buf_io_cfg);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(packet)).num_io_configs))) { break '__kf_loop_1; }
            if ((((((*(io_cfg_ptr).wrapping_offset((i) as isize))).direction) == ((((2 as i32)) as u32)))) || (((((*(io_cfg_ptr).wrapping_offset((i) as isize))).direction) == ((((3 as i32)) as u32))))) {
                { let __old = num_out_map_entries; let __nv = (__old).wrapping_add(1); num_out_map_entries = __nv; __old };
            }
        }
    }
    if ((num_out_map_entries) <= ((14 as i32))) {
        out_config_valid = ((1 as i32)) != 0;
    } else {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_is_valid_outconfig\0".as_ptr()) as *const u8), (6338 as i32), ((b"Out config entries(%u) more than allowed(%u)\0".as_ptr()) as *const u8), num_out_map_entries, (14 as i32));
 };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_is_valid_outconfig\0".as_ptr()) as *const u8), (6344 as i32), ((b"number of io config: %u out config: %u max out res: %u\0".as_ptr()) as *const u8), (*(packet)).num_io_configs, num_out_map_entries, (14 as i32));
 };
}
 };
    return out_config_valid;
}

// source line 6349
unsafe extern "C" fn cam_icp_mgr_pkt_validation(mut ctx_data: *mut cam_icp_hw_ctx_data, mut packet: *mut cam_packet) -> i32 {
    let mut op_code: u32 = 0 as u32;
    let mut hw_dev_type: u32 = 0 as u32;
    op_code = ((((*(packet)).header).op_code) & ((((255 as i32)) as u32)));
    hw_dev_type = (*((*(ctx_data)).device_info)).hw_dev_type;
    if ((((((((op_code) != ((0 as u32)))) && (((hw_dev_type) == ((((2 as i32)) as u32)))))) || (((((op_code) != ((((1 as i32)) as u32)))) && (((hw_dev_type) == ((((3 as i32)) as u32)))))))) || (((((op_code) != ((((4 as i32)) as u32)))) && (((hw_dev_type) == ((((4 as i32)) as u32))))))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_pkt_validation\0".as_ptr()) as *const u8), (6365 as i32), ((b"%s: Invalid Opcode in pkt: %d device: %s\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), op_code, (*((*(ctx_data)).device_info)).dev_name);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(packet)).num_io_configs) != 0)) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_pkt_validation\0".as_ptr()) as *const u8), (6371 as i32), ((b"%s: Invalid number of io configs: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(packet)).num_io_configs);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((*(packet)).num_cmd_buf) != 0))) || ((((*(packet)).num_cmd_buf) > ((((2 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_pkt_validation\0".as_ptr()) as *const u8), (6378 as i32), ((b"%s: Invalid number of cmd buffers: %d max cmd buf: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(packet)).num_cmd_buf, (2 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(cam_icp_mgr_is_valid_inconfig(packet)))) || ((!(cam_icp_mgr_is_valid_outconfig(packet))))) {
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_pkt_validation\0".as_ptr()) as *const u8), (6389 as i32), ((b"%s: number of cmd/patch info: %u %u %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(packet)).num_cmd_buf, (*(packet)).num_io_configs, (*(packet)).num_patches);
 };
}
 };
    return (0 as i32);
}

// source line 6394
unsafe extern "C" fn cam_icp_mgr_process_cmd_desc(mut hw_mgr: *mut cam_icp_hw_mgr, mut packet: *mut cam_packet, mut ctx_data: *mut cam_icp_hw_ctx_data, mut fw_cmd_buf_iova_addr: *mut u32, mut buf_tracker: *mut list_head) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut addr: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut cpu_addr: u64 = (0 as u64);
    cmd_desc = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).cmd_buf_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_cmd_buf_desc);
    rc = cam_packet_util_validate_cmd_desc(cmd_desc);
    if (rc) != 0 {
        return rc;
    }
    (*(fw_cmd_buf_iova_addr)) = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(packet)).num_cmd_buf))) { break '__kf_loop_1; }
            if ((((*(cmd_desc).wrapping_offset((i) as isize))).r#type) == ((((8 as i32)) as u32))) {
                rc = cam_mem_get_io_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, (*(hw_mgr)).iommu_hdl, (((&raw mut (addr))) as *mut u64), (((&raw mut (len))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), buf_tracker);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_cmd_desc\0".as_ptr()) as *const u8), (6418 as i32), ((b"%s: get cmd buf failed %x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(hw_mgr)).iommu_hdl);
 };
                    return rc;
                }
                (*(fw_cmd_buf_iova_addr)) = ((addr) as u32);
                if ((((((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)) >= (len))) || (((((len).wrapping_sub(((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)))) < (((((*(cmd_desc).wrapping_offset((i) as isize))).size) as u64))))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_cmd_desc\0".as_ptr()) as *const u8), (6431 as i32), ((b"%s: Invalid offset, i: %d offset: %u len: %zu size: %zu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), i, ((*(cmd_desc).wrapping_offset((i) as isize))).offset, len, ((*(cmd_desc).wrapping_offset((i) as isize))).size);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                (*(fw_cmd_buf_iova_addr)) = (((*(fw_cmd_buf_iova_addr))).wrapping_add(((*(cmd_desc).wrapping_offset((i) as isize))).offset));
                rc = cam_mem_get_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, (((&raw mut (cpu_addr))) as *mut u64), (((&raw mut (len))) as *mut u64));
                if (((rc) != 0) || ((!((cpu_addr) != 0)))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_cmd_desc\0".as_ptr()) as *const u8), (6441 as i32), ((b"%s: get cmd buf failed %x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(hw_mgr)).iommu_hdl);
 };
                    (*(fw_cmd_buf_iova_addr)) = (0 as u32);
                    return rc;
                }
                if ((((((len) <= (((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)))) || (((((*(cmd_desc).wrapping_offset((i) as isize))).size) < (((*(cmd_desc).wrapping_offset((i) as isize))).length))))) || (((((len).wrapping_sub(((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)))) < (((((*(cmd_desc).wrapping_offset((i) as isize))).length) as u64))))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_cmd_desc\0".as_ptr()) as *const u8), (6450 as i32), ((b"%s: Invalid offset or length\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
                    cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                    return ((22 as i32)).wrapping_neg();
                }
                cpu_addr = ((cpu_addr).wrapping_add(((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)));
                cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
            }
        }
    }
    if (!((cpu_addr) != 0)) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_cmd_desc\0".as_ptr()) as *const u8), (6461 as i32), ((b"%s: invalid number of cmd buf\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 6468
unsafe extern "C" fn cam_icp_mgr_process_io_cfg(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data, mut packet: *mut cam_packet, mut prepare_args: *mut cam_hw_prepare_update_args, mut index: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut io_cfg_ptr: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut sync_in_obj: [i32; 16] = core::mem::zeroed::<[i32; 16]>();
    let mut merged_sync_in_obj: i32 = 0 as i32;
    io_cfg_ptr = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).io_configs_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_buf_io_cfg);
    (*(prepare_args)).num_out_map_entries = (0 as u32);
    (*(prepare_args)).num_in_map_entries = (0 as u32);
    {
        { { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } }; { let __v: i32 = (0 as i32); k = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(packet)).num_io_configs))) { break '__kf_loop_1; }
            if ((((*(io_cfg_ptr).wrapping_offset((i) as isize))).direction) == ((((1 as i32)) as u32))) {
                (*((((&raw mut (sync_in_obj))) as *mut i32)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = ((*(io_cfg_ptr).wrapping_offset((i) as isize))).fence;
                { let __lp = ((&raw mut (*(prepare_args)).num_in_map_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                if ((((((*(io_cfg_ptr).wrapping_offset((i) as isize))).direction) == ((((2 as i32)) as u32)))) || (((((*(io_cfg_ptr).wrapping_offset((i) as isize))).direction) == ((((3 as i32)) as u32))))) {
                    ((*((*(prepare_args)).out_map_entries).wrapping_offset((k) as isize))).sync_id = ((*(io_cfg_ptr).wrapping_offset((i) as isize))).fence;
                    ((*((*(prepare_args)).out_map_entries).wrapping_offset((k) as isize))).resource_handle = ((*(io_cfg_ptr).wrapping_offset((i) as isize))).resource_type;
                    { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old };
                    { let __lp = ((&raw mut (*(prepare_args)).num_out_map_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                } else {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_io_cfg\0".as_ptr()) as *const u8), (6500 as i32), ((b"dir: %d, max_out:%u, out %u\0".as_ptr()) as *const u8), ((*(io_cfg_ptr).wrapping_offset((i) as isize))).direction, (*(prepare_args)).max_out_map_entries, (*(prepare_args)).num_out_map_entries);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_icp_mgr_process_io_cfg\0".as_ptr()) as *const u8), (6509 as i32), ((b"%s: req_id: %llu dir[%d]: %u, fence: %u resource_type = %u memh %x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(packet)).header).request_id, i, ((*(io_cfg_ptr).wrapping_offset((i) as isize))).direction, ((*(io_cfg_ptr).wrapping_offset((i) as isize))).fence, ((*(io_cfg_ptr).wrapping_offset((i) as isize))).resource_type, (*((((&raw mut ((*(io_cfg_ptr).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
        }
    }
    if (((*(prepare_args)).num_in_map_entries) > ((((1 as i32)) as u32))) {
        (*(prepare_args)).num_in_map_entries = cam_common_util_remove_duplicate_arr((((&raw mut (sync_in_obj))) as *mut i32), (*(prepare_args)).num_in_map_entries);
    }
    if (((*(prepare_args)).num_in_map_entries) > ((((1 as i32)) as u32))) {
        rc = cam_sync_merge((((((((&raw mut (sync_in_obj))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32), (*(prepare_args)).num_in_map_entries, (((&raw mut (merged_sync_in_obj))) as *mut i32));
        if (rc) != 0 {
            (*(prepare_args)).num_out_map_entries = (0 as u32);
            (*(prepare_args)).num_in_map_entries = (0 as u32);
            return rc;
        }
        (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((index) as isize)) = ((merged_sync_in_obj) as u32);
        ((*((*(prepare_args)).in_map_entries).wrapping_offset(((0 as i32)) as isize))).sync_id = merged_sync_in_obj;
        (*(prepare_args)).num_in_map_entries = (((1 as i32)) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_icp_mgr_process_io_cfg\0".as_ptr()) as *const u8), (6532 as i32), ((b"%s: req_id: %llu Merged Sync obj: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(packet)).header).request_id, merged_sync_in_obj);
 };
}
 };
    } else {
        if (((*(prepare_args)).num_in_map_entries) == ((((1 as i32)) as u32))) {
            ((*((*(prepare_args)).in_map_entries).wrapping_offset(((0 as i32)) as isize))).sync_id = (*((((&raw mut (sync_in_obj))) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
            (*(prepare_args)).num_in_map_entries = (((1 as i32)) as u32);
            (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((index) as isize)) = (0 as u32);
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_process_io_cfg\0".as_ptr()) as *const u8), (6539 as i32), ((b"%s: No input fences for req id: %llu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(packet)).header).request_id);
 };
}
 };
            (*(prepare_args)).num_in_map_entries = (0 as u32);
            (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((index) as isize)) = (0 as u32);
        }
    }
    return rc;
}

// source line 6547
unsafe extern "C" fn cam_icp_process_stream_settings(mut ctx_data: *mut cam_icp_hw_ctx_data, mut cmd_mem_regions: *mut cam_cmd_mem_regions, mut map_unmap: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut packet_size: u64 = 0 as u64;
    let mut map_cmd_size: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    let mut rem_jiffies: u64 = 0 as u64;
    let mut timeout: i32 = 0 as i32;
    let mut map_cmd: *mut hfi_cmd_ipe_bps_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_ipe_bps_map);
    let mut async_direct: *mut hfi_cmd_dev_async = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_dev_async);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
    let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
    let mut rem_jiffies__3: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        i = (0 as i32);
        timeout = (5000 as i32);
        hw_mgr = (((*(ctx_data)).hw_mgr_priv) as *mut cam_icp_hw_mgr);
        if (((*((*(ctx_data)).device_info)).hw_dev_type) == ((((4 as i32)) as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_stream_settings\0".as_ptr()) as *const u8), (6563 as i32), ((b"%s OFE FW does not support map/unmap operations\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
            return (0 as i32);
        }
        map_cmd_size = (((20u64)).wrapping_add((((((((*(cmd_mem_regions)).num_regions).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul((8u64)))));
        map_cmd = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(map_cmd_size, (3264 as u32), ((b"cam_icp_process_stream_settings\0".as_ptr()) as *const u8), (6572 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(map_cmd_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(map_cmd_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut hfi_cmd_ipe_bps_map);
        if (!(!(map_cmd).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cmd_mem_regions)).num_regions))) { break '__kf_loop_1; }
                rc = cam_mem_get_io_buf(((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).mem_handle, (*(hw_mgr)).iommu_hdl, (((&raw mut (iova))) as *mut u64), (((&raw mut (len))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_process_stream_settings\0".as_ptr()) as *const u8), (6584 as i32), ((b"%s: Failed to get cmd region iova for handle %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).mem_handle);
 };
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((map_cmd) as *const core::ffi::c_void)); } } else { { kvfree(((map_cmd) as *const core::ffi::c_void)); } });
                    return ((22 as i32)).wrapping_neg();
                }
                if ((((((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).offset) as u64)) >= (len)) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_process_stream_settings\0".as_ptr()) as *const u8), (6595 as i32), ((b"%s: Mem region offset exceeds length of the buffer, mem handle: 0x%x, iova: %pK, len: %u, offset: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).mem_handle, ((iova) as u32), ((len) as u32), ((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).offset);
 };
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((map_cmd) as *const core::ffi::c_void)); } } else { { kvfree(((map_cmd) as *const core::ffi::c_void)); } });
                    return ((22 as i32)).wrapping_neg();
                }
                ((*((((&raw mut (*(map_cmd)).mem_map_region_sets_flex)) as *mut mem_map_region_data)).wrapping_offset((i) as isize))).start_addr = ((((iova) as u32)).wrapping_add(((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).offset));
                ((*((((&raw mut (*(map_cmd)).mem_map_region_sets_flex)) as *mut mem_map_region_data)).wrapping_offset((i) as isize))).len = ((len) as u32);
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_stream_settings\0".as_ptr()) as *const u8), (6608 as i32), ((b"%s: Region %u mem_handle %d iova %pK len %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((i).wrapping_add((1 as i32))), ((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).mem_handle, ((iova) as u32), ((len) as u32));
 };
}
 };
            }
        }
        core::ptr::write_unaligned(((&raw mut (*(map_cmd)).mem_map_request_num)) as *mut u32, (*(cmd_mem_regions)).num_regions);
        core::ptr::write_unaligned(((&raw mut (*(map_cmd)).user_data)) as *mut u64, (0 as u64));
        packet_size = (((((40u64)).wrapping_add((((20u64)).wrapping_add((((((((*(cmd_mem_regions)).num_regions).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul((8u64)))))))).wrapping_sub((4u64)));
        async_direct = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(packet_size, (3264 as u32), ((b"cam_icp_process_stream_settings\0".as_ptr()) as *const u8), (6621 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof(packet_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof(packet_size, (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut hfi_cmd_dev_async);
        if (!(!(async_direct).is_null())) {
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((map_cmd) as *const core::ffi::c_void)); } } else { { kvfree(((map_cmd) as *const core::ffi::c_void)); } });
            return ((12 as i32)).wrapping_neg();
        }
        core::ptr::write_unaligned(((&raw mut (*(async_direct)).size)) as *mut u32, ((packet_size) as u32));
        core::ptr::write_unaligned(((&raw mut (*(async_direct)).pkt_type)) as *mut u32, (((16842762 as i32)) as u32));
        if map_unmap {
            core::ptr::write_unaligned(((&raw mut (*(async_direct)).opcode)) as *mut u32, (((14 as i32)) as u32));
        } else {
            core::ptr::write_unaligned(((&raw mut (*(async_direct)).opcode)) as *mut u32, (((15 as i32)) as u32));
        }
        core::ptr::write_unaligned(((&raw mut (*(async_direct)).num_fw_handles)) as *mut u32, (((1 as i32)) as u32));
        (*((((&raw mut (*(async_direct)).fw_handles_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(ctx_data)).fw_handle;
        core::ptr::write_unaligned(((&raw mut (*(async_direct)).user_data1)) as *mut u64, ((ctx_data) as u64));
        core::ptr::write_unaligned(((&raw mut (*(async_direct)).user_data2)) as *mut u64, (0 as u64));
        memcpy((((((&raw mut (*(((&raw mut (*(async_direct)).payload)) as *mut __anon_rec_2443cd608ed2)).direct_flex)) as *mut u32)) as *mut core::ffi::c_void), ((map_cmd) as *const core::ffi::c_void), map_cmd_size);
        reinit_completion((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
        rc = hfi_write_cmd((*(hw_mgr)).hfi_handle, ((async_direct) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_process_stream_settings\0".as_ptr()) as *const u8), (6644 as i32), ((b"%s: hfi write failed  rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), rc);
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_process_stream_settings\0".as_ptr()) as *const u8), (6649 as i32), ((b"%s: Sent FW %s cmd\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (if (((map_unmap) as i32)) != 0 { ((b"Map\0".as_ptr()) as *mut u8) } else { ((b"Unmap\0".as_ptr()) as *mut u8) }));
 };
}
 };
        rem_jiffies = { let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut rem_jiffies__3: u64 = 0 as u64;
start_time = ns_to_timespec64(ktime_get());
rem_jiffies__3 = cam_common_wait_for_completion_timeout((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion), msecs_to_jiffies(((timeout) as u32)));
if (!((rem_jiffies__3) != 0)) {
    end_time = ns_to_timespec64(ktime_get());
    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_process_stream_settings\0".as_ptr()) as *const u8), (6655 as i32), ((b"%s: FW response timeout for process stream setting handle command (timeout: %ums start: timestamp:[%lld:%06lld] end: timestamp:[%lld:%06lld])\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), jiffies_to_msecs(msecs_to_jiffies(((timeout) as u32))), (start_time).tv_sec, { let __a: i64 = (start_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (end_time).tv_sec, { let __a: i64 = (end_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
rem_jiffies__3 };
        if (!((rem_jiffies) != 0)) {
            rc = ((110 as i32)).wrapping_neg();
            cam_icp_dump_debug_info((((*(ctx_data)).hw_mgr_priv) as *mut cam_icp_hw_mgr), ((0 as i32)) != 0);
        }
    } // label: end
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((map_cmd) as *const core::ffi::c_void)); } } else { { kvfree(((map_cmd) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((async_direct) as *const core::ffi::c_void)); } } else { { kvfree(((async_direct) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 6667
unsafe extern "C" fn cam_icp_process_presil_hangdump_info(mut ctx_data: *mut cam_icp_hw_ctx_data, mut cmd_mem_regions: *mut cam_cmd_mem_regions, mut index: u32) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut mem_regions: *mut cam_hangdump_mem_regions = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hangdump_mem_regions);
    if (((!(!(ctx_data).is_null()))) || ((!(!(cmd_mem_regions).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_process_presil_hangdump_info\0".as_ptr()) as *const u8), (6677 as i32), ((b"Invalid hangdump info blob ctx %pK mem_region %pK\0".as_ptr()) as *const u8), ctx_data, cmd_mem_regions);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(cmd_mem_regions)).num_regions) == ((0 as u32)))) || ((((*(cmd_mem_regions)).num_regions) > ((((10 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_process_presil_hangdump_info\0".as_ptr()) as *const u8), (6684 as i32), ((b"%s Invalid num hangdump mem regions %d \0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(cmd_mem_regions)).num_regions);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_regions = ((((((*(ctx_data)).hfi_frame_process).hangdump_mem_regions).wrapping_offset((index) as isize))) as *mut cam_hangdump_mem_regions);
    { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_process_presil_hangdump_info\0".as_ptr()) as *const u8), (6690 as i32), ((b"%s Hangdump Mem Num Regions %d index %d  mem_regions 0x%pK\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(cmd_mem_regions)).num_regions, index, mem_regions);
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cmd_mem_regions)).num_regions))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(mem_regions)).mem_info_array)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).mem_handle = ((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).mem_handle;
            ((*((((&raw mut (*(mem_regions)).mem_info_array)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).offset = ((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).offset;
            ((*((((&raw mut (*(mem_regions)).mem_info_array)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).size = ((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).size;
            { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_process_presil_hangdump_info\0".as_ptr()) as *const u8), (6703 as i32), ((b"%s Hangdump Mem Region %u mem_handle 0x%08x iova 0x%08x len %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), i, ((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).mem_handle, ((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).offset, ((*((((&raw mut (*(cmd_mem_regions)).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset((i) as isize))).size);
 };
        }
    }
    (*(mem_regions)).num_mem_regions = (*(cmd_mem_regions)).num_regions;
    return (0 as i32);
}

// source line 6710
unsafe extern "C" fn cam_icp_sys_cache_scid_params_changed(mut current_info: *mut cam_icp_scid_cfg, mut blob_info: *mut cam_sys_cache_config) -> bool {
    if (((((((*(current_info)).staling_distance) != ((*(blob_info)).staling_distance))) || ((((*(current_info)).llcc_staling_op_type) != ((((*(blob_info)).llcc_staling_op_type) as u32)))))) || ((((*(current_info)).llcc_staling_mode) != ((((*(blob_info)).llcc_staling_mode) as u32))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 6722
unsafe extern "C" fn cam_icp_llcc_sys_cache_config_util(mut ctx_data: *mut cam_icp_hw_ctx_data, mut current_info: *mut cam_icp_scid_cfg, mut blob_info: *mut cam_sys_cache_config, mut scid_match: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if ((((scid_match) as i32)) == ((0 as i32))) {
            (*(current_info)).scid_id = (*(blob_info)).scid_id;
            (*(current_info)).staling_distance = (*(blob_info)).staling_distance;
            (*(current_info)).llcc_staling_mode = (((*(blob_info)).llcc_staling_mode) as u32);
            (*(current_info)).llcc_staling_op_type = (((*(blob_info)).llcc_staling_op_type) as u32);
            (*(current_info)).activated = ((0 as i32)) != 0;
            { let __lp = ((&raw mut ((*(ctx_data)).sys_cache_cfg).num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_llcc_sys_cache_config_util\0".as_ptr()) as *const u8), (6742 as i32), ((b"scid_match = %d, current_info details scid_id = %d staling_distance = %d  staling_mode = %d op_type = %d activated = %d\0".as_ptr()) as *const u8), ((scid_match) as i32), (*(current_info)).scid_id, (*(current_info)).staling_distance, (*(current_info)).llcc_staling_mode, (*(current_info)).llcc_staling_op_type, (((*(current_info)).activated) as i32));
 };
}
 };
        if ((*(blob_info)).deactivate) != 0 {
            if (*(current_info)).activated {
                rc = cam_cpas_deactivate_llcc((*(current_info)).scid_id);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_llcc_sys_cache_config_util\0".as_ptr()) as *const u8), (6750 as i32), ((b"llcc activation is failing cache: %d rc = %d\0".as_ptr()) as *const u8), (*(current_info)).scid_id, rc);
 };
                    break '__lbl_end;
                }
                (*(current_info)).activated = ((0 as i32)) != 0;
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_llcc_sys_cache_config_util\0".as_ptr()) as *const u8), (6755 as i32), ((b"llcc deactivate is success activated = %d\0".as_ptr()) as *const u8), (((*(current_info)).activated) as i32));
 };
}
 };
            } else {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_llcc_sys_cache_config_util\0".as_ptr()) as *const u8), (6758 as i32), ((b"scid = %d already in deactivated state\0".as_ptr()) as *const u8), (*(current_info)).scid_id);
 };
            }
        }
        if ((*(blob_info)).change_params) != 0 {
            if (((((*(current_info)).activated) as i32)) == ((0 as i32))) {
                (*(current_info)).scid_id = (*(blob_info)).scid_id;
                (*(current_info)).staling_distance = (*(blob_info)).staling_distance;
                (*(current_info)).llcc_staling_mode = (((*(blob_info)).llcc_staling_mode) as u32);
                (*(current_info)).llcc_staling_op_type = (((*(blob_info)).llcc_staling_op_type) as u32);
                rc = cam_cpas_configure_staling_llcc((*(current_info)).scid_id, (*(current_info)).llcc_staling_mode, (*(current_info)).llcc_staling_op_type, (*(current_info)).staling_distance);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_llcc_sys_cache_config_util\0".as_ptr()) as *const u8), (6778 as i32), ((b"llcc staling configuration is failing cache: %d mode %d op_type %d staling_distance %d\0".as_ptr()) as *const u8), (*(current_info)).scid_id, (*(current_info)).llcc_staling_mode, (*(current_info)).llcc_staling_op_type, (*(current_info)).staling_distance);
 };
                    break '__lbl_end;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_llcc_sys_cache_config_util\0".as_ptr()) as *const u8), (6782 as i32), ((b"llcc configuration is success rc = %d change_params = %d\0".as_ptr()) as *const u8), rc, (*(blob_info)).change_params);
 };
}
 };
            } else {
                if cam_icp_sys_cache_scid_params_changed(current_info, blob_info) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_llcc_sys_cache_config_util\0".as_ptr()) as *const u8), (6785 as i32), ((b"configuration of llcc cache is failed scid = %d\0".as_ptr()) as *const u8), (*(current_info)).scid_id);
 };
                }
            }
        }
        if ((((*(blob_info)).activate) != 0) && ((((((*(current_info)).activated) as i32)) == ((0 as i32))))) {
            rc = cam_cpas_activate_llcc((*(current_info)).scid_id);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_llcc_sys_cache_config_util\0".as_ptr()) as *const u8), (6794 as i32), ((b"llcc staling activation is failing cache: %d\0".as_ptr()) as *const u8), (*(current_info)).scid_id);
 };
                break '__lbl_end;
            }
            (*(current_info)).activated = ((1 as i32)) != 0;
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_llcc_sys_cache_config_util\0".as_ptr()) as *const u8), (6799 as i32), ((b"llcc activation is success rc = %d activated = %d\0".as_ptr()) as *const u8), rc, (((*(current_info)).activated) as i32));
 };
}
 };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 6807
unsafe extern "C" fn cam_icp_packet_generic_blob_handler(mut user_data: *mut core::ffi::c_void, mut blob_type: u32, mut blob_size: u32, mut blob_data: *mut u8) -> i32 {
    let mut soc_req: *mut cam_icp_clk_bw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_bw_request);
    let mut clk_info: *mut cam_icp_clk_bw_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_bw_request);
    let mut soc_req_v2: *mut cam_icp_clk_bw_request_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_bw_request_v2);
    let mut clk_info_v2: *mut cam_icp_clk_bw_req_internal_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_bw_req_internal_v2);
    let mut cmd_mem_regions: *mut cam_cmd_mem_regions = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_mem_regions);
    let mut blob: *mut icp_cmd_generic_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icp_cmd_generic_blob);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut dev_io_info: cam_icp_acquire_dev_info = core::mem::zeroed::<cam_icp_acquire_dev_info>();
    let mut sys_cache_blob_info: *mut cam_sys_cache_config_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sys_cache_config_request);
    let mut sys_cache_cfg: *mut cam_icp_sys_cache_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_sys_cache_cfg);
    let mut index: u32 = 0 as u32;
    let mut io_buf_size: u64 = 0 as u64;
    let mut clk_update_size: u64 = 0 as u64;
    let mut rc: i32 = (0 as i32);
    let mut pResource: u64 = 0 as u64;
    let mut i: u32 = (0 as u32);
    let mut j: u32 = 0 as u32;
    let mut scid_match: bool = false;
    let mut scid_blob_size: u64 = 0 as u64;
    if (((!(!(blob_data).is_null()))) || (((blob_size) == ((0 as u32))))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6831 as i32), ((b"Invalid blob info %pK %d\0".as_ptr()) as *const u8), blob_data, blob_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    blob = ((user_data) as *mut icp_cmd_generic_blob);
    ctx_data = (*(blob)).ctx;
    hw_mgr = (((*(ctx_data)).hw_mgr_priv) as *mut cam_icp_hw_mgr);
    index = (*(blob)).frame_info_idx;
    match ((blob_type) as i128) {
        1 => '__kf_sw_1: {
            if ((index) < ((0 as u32))) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6843 as i32), ((b"Invalid index %d\0".as_ptr()) as *const u8), index);
 };
                return ((22 as i32)).wrapping_neg();
            }
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (300 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (25 as i32), (2 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6848 as i32), ((b"Using deprecated blob type GENERIC_BLOB_CLK\0".as_ptr()) as *const u8));
 };
 };
            if ((((blob_size) as u64)) != ((32u64))) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6852 as i32), ((b"%s: Mismatch blob size %d expected %lu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), blob_size, (32u64));
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(ctx_data)).bw_config_version) == ((0 as u32))) {
                (*(ctx_data)).bw_config_version = (((1 as i32)) as u32);
            } else {
                if (((*(ctx_data)).bw_config_version) != ((((1 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6863 as i32), ((b"%s: Mismatch blob versions %d expected v1 %d, blob_type=%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).bw_config_version, (1 as i32), blob_type);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            clk_info = (((((((&raw mut ((*(ctx_data)).hfi_frame_process).clk_info)) as *mut cam_icp_clk_bw_request)).wrapping_offset((index) as isize))) as *mut cam_icp_clk_bw_request);
            soc_req = ((blob_data) as *mut cam_icp_clk_bw_request);
            (*(clk_info)) = (*(soc_req));
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6874 as i32), ((b"%s: budget:%llu fc: %llu %d BW %lld %lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(clk_info)).budget_ns, (*(clk_info)).frame_cycles, (*(clk_info)).rt_flag, (*(clk_info)).uncompressed_bw, (*(clk_info)).compressed_bw);
 };
}
 };
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((index) < ((0 as u32))) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6879 as i32), ((b"Invalid index %d\0".as_ptr()) as *const u8), index);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if ((((blob_size) as u64)) < ((80u64))) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6887 as i32), ((b"%s: Mismatch blob size %d expected %lu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), blob_size, (80u64));
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(ctx_data)).bw_config_version) == ((0 as u32))) {
                (*(ctx_data)).bw_config_version = (((2 as i32)) as u32);
            } else {
                if (((*(ctx_data)).bw_config_version) != ((((2 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6898 as i32), ((b"%s: Mismatch blob versions %d expected v2 %d, blob_type=%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(ctx_data)).bw_config_version, (2 as i32), blob_type);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            soc_req_v2 = ((blob_data) as *mut cam_icp_clk_bw_request_v2);
            if (((*(soc_req_v2)).num_paths) > ((((12 as i32)) as u32))) {
                { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6905 as i32), ((b"%s: Invalid num paths: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(soc_req_v2)).num_paths);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(soc_req_v2)).num_paths) != ((((1 as i32)) as u32))) {
                if (((56u64)) > ({ let __a: u64 = (4294967215 as u64); let __b: u64 = (((((*(soc_req_v2)).num_paths).wrapping_sub((((1 as i32)) as u32)))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6918 as i32), ((b"%s: Size exceeds limit paths:%u size per path:%lu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (((*(soc_req_v2)).num_paths).wrapping_sub((((1 as i32)) as u32))), (56u64));
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            clk_update_size = (((80u64)).wrapping_add((((((((*(soc_req_v2)).num_paths).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul((56u64)))));
            if ((((blob_size) as u64)) < (clk_update_size)) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6927 as i32), ((b"%s: Invalid blob size: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), blob_size);
 };
                return ((22 as i32)).wrapping_neg();
            }
            clk_info = (((((((&raw mut ((*(ctx_data)).hfi_frame_process).clk_info)) as *mut cam_icp_clk_bw_request)).wrapping_offset((index) as isize))) as *mut cam_icp_clk_bw_request);
            clk_info_v2 = (((((((&raw mut ((*(ctx_data)).hfi_frame_process).clk_info_v2)) as *mut cam_icp_clk_bw_req_internal_v2)).wrapping_offset((index) as isize))) as *mut cam_icp_clk_bw_req_internal_v2);
            (*(clk_info_v2)).budget_ns = (*(soc_req_v2)).budget_ns;
            (*(clk_info_v2)).frame_cycles = (*(soc_req_v2)).frame_cycles;
            (*(clk_info_v2)).rt_flag = (*(soc_req_v2)).rt_flag;
            (*(clk_info_v2)).num_paths = (*(soc_req_v2)).num_paths;
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(soc_req_v2)).num_paths))) { break '__kf_loop_2; }
                    ((*((((&raw mut (*(clk_info_v2)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).usage_data = ((*((((&raw mut (*(soc_req_v2)).axi_path_flex)) as *mut cam_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).usage_data;
                    ((*((((&raw mut (*(clk_info_v2)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type = ((*((((&raw mut (*(soc_req_v2)).axi_path_flex)) as *mut cam_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type;
                    ((*((((&raw mut (*(clk_info_v2)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type = ((*((((&raw mut (*(soc_req_v2)).axi_path_flex)) as *mut cam_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type;
                    ((*((((&raw mut (*(clk_info_v2)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).vote_level = (0 as u32);
                    ((*((((&raw mut (*(clk_info_v2)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw = ((*((((&raw mut (*(soc_req_v2)).axi_path_flex)) as *mut cam_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw;
                    ((*((((&raw mut (*(clk_info_v2)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw = ((*((((&raw mut (*(soc_req_v2)).axi_path_flex)) as *mut cam_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw;
                    ((*((((&raw mut (*(clk_info_v2)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw = ((*((((&raw mut (*(soc_req_v2)).axi_path_flex)) as *mut cam_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw;
                }
            }
            (*(clk_info)).budget_ns = (*(clk_info_v2)).budget_ns;
            (*(clk_info)).frame_cycles = (*(clk_info_v2)).frame_cycles;
            (*(clk_info)).rt_flag = (*(clk_info_v2)).rt_flag;
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6962 as i32), ((b"%s: budget=%llu, frame_cycle=%llu, rt_flag=%d, num_paths=%d, index=%d, ctx_data=%pK\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(clk_info_v2)).budget_ns, (*(clk_info_v2)).frame_cycles, (*(clk_info_v2)).rt_flag, (*(clk_info_v2)).num_paths, index, ctx_data);
 };
}
 };
            {
                i = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(clk_info_v2)).num_paths))) { break '__kf_loop_3; }
                    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6973 as i32), ((b"%s: [%d] : path_type=%d, trans_type=%d, camnoc=%lld, mnoc_ab=%lld, mnoc_ib=%lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), i, ((*((((&raw mut (*(clk_info_v2)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type, ((*((((&raw mut (*(clk_info_v2)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type, ((*((((&raw mut (*(clk_info_v2)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw, ((*((((&raw mut (*(clk_info_v2)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw, ((*((((&raw mut (*(clk_info_v2)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw);
 };
}
 };
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6979 as i32), ((b"%s: CAM_ICP_CMD_GENERIC_BLOB_CFG_IO\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
            pResource = (((*(((blob_data) as *mut u32)))) as u64);
            if (copy_from_user((((((&raw mut (dev_io_info))) as *mut cam_icp_acquire_dev_info)) as *mut core::ffi::c_void), ((((pResource) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (60u64))) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6984 as i32), ((b"%s: Failed in copy from user\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
                return ((14 as i32)).wrapping_neg();
            }
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6988 as i32), ((b"%s: buf handle %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core::ptr::read_unaligned(((&raw mut (dev_io_info).io_config_cmd_handle)) as *const i32));
 };
}
 };
            rc = cam_mem_get_io_buf(core::ptr::read_unaligned(((&raw mut (dev_io_info).io_config_cmd_handle)) as *const i32), (*(hw_mgr)).iommu_hdl, (*(blob)).io_buf_addr, (((&raw mut (io_buf_size))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6992 as i32), ((b"%s: Failed in blob update\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (6995 as i32), ((b"%s: io buf addr %llu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((*(blob)).io_buf_addr)));
 };
}
 };
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            cmd_mem_regions = ((blob_data) as *mut cam_cmd_mem_regions);
            if (((*(cmd_mem_regions)).num_regions) <= ((0 as u32))) {
                rc = ((22 as i32)).wrapping_neg();
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7005 as i32), ((b"%s: Invalid number of regions for FW map %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(cmd_mem_regions)).num_regions);
 };
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7009 as i32), ((b"%s: Processing blob for mapping %u regions\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(cmd_mem_regions)).num_regions);
 };
}
 };
                rc = cam_icp_process_stream_settings(ctx_data, cmd_mem_regions, ((1 as i32)) != 0);
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            cmd_mem_regions = ((blob_data) as *mut cam_cmd_mem_regions);
            if (((*(cmd_mem_regions)).num_regions) <= ((0 as u32))) {
                rc = ((22 as i32)).wrapping_neg();
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7022 as i32), ((b"%s: Invalid number of regions for FW unmap %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(cmd_mem_regions)).num_regions);
 };
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7026 as i32), ((b"%s: Processing blob for unmapping %u regions\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(cmd_mem_regions)).num_regions);
 };
}
 };
                rc = cam_icp_process_stream_settings(ctx_data, cmd_mem_regions, ((0 as i32)) != 0);
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if ((index) < ((0 as u32))) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7034 as i32), ((b"Invalid index %d\0".as_ptr()) as *const u8), index);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if cam_presil_mode_enabled() {
                cmd_mem_regions = ((blob_data) as *mut cam_cmd_mem_regions);
                if (((*(cmd_mem_regions)).num_regions) <= ((0 as u32))) {
                    { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7042 as i32), ((b"%s: Pre-sil Hangdump disabled %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(cmd_mem_regions)).num_regions);
 };
                } else {
                    { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7047 as i32), ((b"%s: Pre-sil Hangdump enabled %u entries index %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(cmd_mem_regions)).num_regions, index);
 };
                    rc = cam_icp_process_presil_hangdump_info(ctx_data, cmd_mem_regions, index);
                }
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if ((((blob_size) as u64)) < ((72u64))) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7058 as i32), ((b"%s: Mismatch blob size %d expected %lu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), blob_size, (72u64));
 };
                return ((22 as i32)).wrapping_neg();
            }
            sys_cache_blob_info = ((blob_data) as *mut cam_sys_cache_config_request);
            scid_blob_size = (((72u64)).wrapping_add((((((((*(sys_cache_blob_info)).num).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul((64u64)))));
            if ((((blob_size) as u64)) < (scid_blob_size)) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7069 as i32), ((b"%s: Invalid blob size: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), blob_size);
 };
                return ((22 as i32)).wrapping_neg();
            }
            sys_cache_cfg = (((&raw mut (*(ctx_data)).sys_cache_cfg)) as *mut cam_icp_sys_cache_cfg);
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7076 as i32), ((b"num of blob cache config = %d sys cache config = %d\0".as_ptr()) as *const u8), (*(sys_cache_blob_info)).num, (*(sys_cache_cfg)).num);
 };
}
 };
            {
                j = (0 as u32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(sys_cache_blob_info)).num))) { break '__kf_loop_4; }
                    scid_match = ((0 as i32)) != 0;
                    {
                        i = (0 as u32);
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((*(sys_cache_cfg)).num))) { break '__kf_loop_5; }
                            if ((((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).scid_id) == (((*((((&raw mut (*(sys_cache_blob_info)).sys_cache_config_flex)) as *mut cam_sys_cache_config)).wrapping_offset((j) as isize))).scid_id)) {
                                scid_match = ((1 as i32)) != 0;
                                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7088 as i32), ((b"matched scid = %d, old param: i = %d, op_type: %d mode: %d staling distance = %d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).scid_id, i, ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).llcc_staling_op_type, ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).llcc_staling_mode, ((*((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))).staling_distance);
 };
}
 };
                                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7095 as i32), ((b"new param: j = %d, op_type: %d mode: %d staling distance = %d\0".as_ptr()) as *const u8), j, ((*((((&raw mut (*(sys_cache_blob_info)).sys_cache_config_flex)) as *mut cam_sys_cache_config)).wrapping_offset((j) as isize))).llcc_staling_op_type, ((*((((&raw mut (*(sys_cache_blob_info)).sys_cache_config_flex)) as *mut cam_sys_cache_config)).wrapping_offset((j) as isize))).llcc_staling_mode, ((*((((&raw mut (*(sys_cache_blob_info)).sys_cache_config_flex)) as *mut cam_sys_cache_config)).wrapping_offset((j) as isize))).staling_distance);
 };
}
 };
                                break '__kf_loop_5;
                            }
                        }
                    }
                    if (((!(scid_match))) && ((((*(sys_cache_cfg)).num) >= ((((5 as i32)) as u32))))) {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7105 as i32), ((b"%s: scid table full (%u), dropping new scid %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(sys_cache_cfg)).num, ((*((((&raw mut (*(sys_cache_blob_info)).sys_cache_config_flex)) as *mut cam_sys_cache_config)).wrapping_offset((j) as isize))).scid_id);
 };
                        continue '__kf_loop_4;
                    }
                    rc = cam_icp_llcc_sys_cache_config_util(ctx_data, (((((((&raw mut (*(sys_cache_cfg)).scid_cfg)) as *mut cam_icp_scid_cfg)).wrapping_offset((i) as isize))) as *mut cam_icp_scid_cfg), (((((((&raw mut (*(sys_cache_blob_info)).sys_cache_config_flex)) as *mut cam_sys_cache_config)).wrapping_offset((j) as isize))) as *mut cam_sys_cache_config), scid_match);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7114 as i32), ((b"%d: llcc cache configuration failed %d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(sys_cache_blob_info)).sys_cache_config_flex)) as *mut cam_sys_cache_config)).wrapping_offset((j) as isize))).scid_id, rc);
 };
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_packet_generic_blob_handler\0".as_ptr()) as *const u8), (7121 as i32), ((b"%s: Invalid blob type %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), blob_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 7128
unsafe extern "C" fn cam_icp_process_generic_cmd_buffer(mut packet: *mut cam_packet, mut ctx_data: *mut cam_icp_hw_ctx_data, mut index: i32, mut io_buf_addr: *mut u64) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut cmd_generic_blob: icp_cmd_generic_blob = core::mem::zeroed::<icp_cmd_generic_blob>();
    (cmd_generic_blob).ctx = ctx_data;
    (cmd_generic_blob).frame_info_idx = ((index) as u32);
    (cmd_generic_blob).io_buf_addr = io_buf_addr;
    cmd_desc = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).cmd_buf_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_cmd_buf_desc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(packet)).num_cmd_buf))) { break '__kf_loop_1; }
            rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
            if (rc) != 0 {
                return rc;
            }
            if (!((((*(cmd_desc).wrapping_offset((i) as isize))).length) != 0)) {
                continue '__kf_loop_1;
            }
            if ((((*(cmd_desc).wrapping_offset((i) as isize))).meta_data) != ((((1 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), Some(cam_icp_packet_generic_blob_handler), (((((&raw mut (cmd_generic_blob))) as *mut icp_cmd_generic_blob)) as *mut core::ffi::c_void));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_process_generic_cmd_buffer\0".as_ptr()) as *const u8), (7158 as i32), ((b"Failed in processing blobs %d\0".as_ptr()) as *const u8), rc);
 };
            }
        }
    }
    return rc;
}

// source line 7164
unsafe extern "C" fn cam_icp_mgr_process_cfg_io_cmd(mut ctx_data: *mut cam_icp_hw_ctx_data, mut ioconfig_cmd: *mut hfi_cmd_dev_async, mut request_id: u64, mut io_config: u64) -> i32 {
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    ctx_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (2080 as u32), ((b"cam_icp_mgr_process_cfg_io_cmd\0".as_ptr()) as *const u8), (7172 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_hw_ctx_info);
    if (!(!(ctx_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_cfg_io_cmd\0".as_ptr()) as *const u8), (7174 as i32), ((b"Failed in allocating memory for ICP ctx info\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(ctx_info)).ctx_id = (*(ctx_data)).ctx_id;
    (*(ctx_info)).ctx_data = ctx_data;
    match (((*((*(ctx_data)).device_info)).hw_dev_type) as i128) {
        3 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (*(ioconfig_cmd)).opcode)) as *mut u32, (((1 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(ioconfig_cmd)).pkt_type)) as *mut u32, (((16842766 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (*(ioconfig_cmd)).opcode)) as *mut u32, (((5 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(ioconfig_cmd)).pkt_type)) as *mut u32, (((16842766 as i32)) as u32));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (*(ioconfig_cmd)).opcode)) as *mut u32, (((1 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(ioconfig_cmd)).pkt_type)) as *mut u32, (((67174414 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_process_cfg_io_cmd\0".as_ptr()) as *const u8), (7196 as i32), ((b"%s: Invalid device type %u not supported\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((*(ctx_data)).device_info)).hw_dev_type);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    core::ptr::write_unaligned(((&raw mut (*(ioconfig_cmd)).size)) as *mut u32, (((40u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(ioconfig_cmd)).num_fw_handles)) as *mut u32, (((1 as i32)) as u32));
    (*((((&raw mut (*(ioconfig_cmd)).fw_handles_flex)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(ctx_data)).fw_handle;
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(ioconfig_cmd)).payload)) as *mut __anon_rec_2443cd608ed2)).indirect)) as *mut u32, ((io_config) as u32));
    core::ptr::write_unaligned(((&raw mut (*(ioconfig_cmd)).user_data1)) as *mut u64, ((ctx_info) as u64));
    core::ptr::write_unaligned(((&raw mut (*(ioconfig_cmd)).user_data2)) as *mut u64, request_id);
    return (0 as i32);
}

// source line 7210
unsafe extern "C" fn cam_icp_mgr_update_hfi_frame_process(mut ctx_data: *mut cam_icp_hw_ctx_data, mut packet: *mut cam_packet, mut prepare_args: *mut cam_hw_prepare_update_args, mut idx: *mut i32) -> i32 {
    let mut index: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut hfi_cmd: *mut hfi_cmd_dev_async = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_dev_async);
    index = ((find_first_zero_bit(((((*(ctx_data)).hfi_frame_process).bitmap) as *const u64), ((*(ctx_data)).hfi_frame_process).bits)) as i32);
    if ((((index) < ((0 as i32)))) || (((index) >= ((40 as i32))))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_update_hfi_frame_process\0".as_ptr()) as *const u8), (7223 as i32), ((b"%s request idx is wrong: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), index);
 };
        return ((22 as i32)).wrapping_neg();
    }
    set_bit(((index) as i64), ((((*(ctx_data)).hfi_frame_process).bitmap) as *mut u64));
    (*((((&raw mut ((*(ctx_data)).hfi_frame_process).request_id)) as *mut u64)).wrapping_offset((index) as isize)) = ((*(packet)).header).request_id;
    ((*((((&raw mut ((*(ctx_data)).hfi_frame_process).frame_info)) as *mut icp_frame_info)).wrapping_offset((index) as isize))).request_id = ((*(packet)).header).request_id;
    ((*((((&raw mut ((*(ctx_data)).hfi_frame_process).frame_info)) as *mut icp_frame_info)).wrapping_offset((index) as isize))).io_config = (0 as u64);
    ((*((((&raw mut ((*(ctx_data)).hfi_frame_process).frame_info)) as *mut icp_frame_info)).wrapping_offset((index) as isize))).pkt = packet;
    rc = cam_icp_process_generic_cmd_buffer(packet, ctx_data, index, (((&raw mut ((*((((&raw mut ((*(ctx_data)).hfi_frame_process).frame_info)) as *mut icp_frame_info)).wrapping_offset((index) as isize))).io_config)) as *mut u64));
    if (rc) != 0 {
        clear_bit(((index) as i64), ((((*(ctx_data)).hfi_frame_process).bitmap) as *mut u64));
        (*((((&raw mut ((*(ctx_data)).hfi_frame_process).request_id)) as *mut u64)).wrapping_offset((index) as isize)) = ((((1 as i32)).wrapping_neg()) as u64);
        return rc;
    }
    if (((*((((&raw mut ((*(ctx_data)).hfi_frame_process).frame_info)) as *mut icp_frame_info)).wrapping_offset((index) as isize))).io_config) != 0 {
        hfi_cmd = (((&raw mut ((*((((&raw mut ((*(ctx_data)).hfi_frame_process).frame_info)) as *mut icp_frame_info)).wrapping_offset((index) as isize))).hfi_cfg_io_cmd)) as *mut hfi_cmd_dev_async);
        rc = cam_icp_mgr_process_cfg_io_cmd(ctx_data, hfi_cmd, ((*(packet)).header).request_id, ((*((((&raw mut ((*(ctx_data)).hfi_frame_process).frame_info)) as *mut icp_frame_info)).wrapping_offset((index) as isize))).io_config);
    }
    (*(idx)) = index;
    return rc;
}

// source line 7254
unsafe extern "C" fn cam_icp_mgr_config_stream_settings(mut hw_mgr_priv: *mut core::ffi::c_void, mut hw_stream_settings: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut cmd_generic_blob: icp_cmd_generic_blob = core::mem::zeroed::<icp_cmd_generic_blob>();
    let mut config_args: *mut cam_hw_stream_setttings = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_stream_setttings);
    '__lbl_end: {
        rc = (0 as i32);
        ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
        packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
        hw_mgr = ((hw_mgr_priv) as *mut cam_icp_hw_mgr);
        cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
        config_args = ((hw_stream_settings) as *mut cam_hw_stream_setttings);
        if (((((!(!(hw_stream_settings).is_null()))) || ((!(!(hw_mgr).is_null()))))) || ((!(!((*(config_args)).packet).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_config_stream_settings\0".as_ptr()) as *const u8), (7268 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ctx_data = (((*(config_args)).ctxt_to_hw_map) as *mut cam_icp_hw_ctx_data);
        mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
        packet = (*(config_args)).packet;
        (cmd_generic_blob).ctx = ctx_data;
        (cmd_generic_blob).frame_info_idx = ((((1 as i32)).wrapping_neg()) as u32);
        (cmd_generic_blob).io_buf_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
        cmd_desc = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).cmd_buf_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_cmd_buf_desc);
        rc = cam_packet_util_validate_cmd_desc(cmd_desc);
        if (rc) != 0 {
            break '__lbl_end;
        }
        if (((!((((*(cmd_desc).wrapping_offset(((0 as i32)) as isize))).length) != 0))) || (((((*(cmd_desc).wrapping_offset(((0 as i32)) as isize))).meta_data) != ((((1 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_config_stream_settings\0".as_ptr()) as *const u8), (7290 as i32), ((b"%s: Invalid cmd buffer length/metadata\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cmd_buf_desc), Some(cam_icp_packet_generic_blob_handler), (((((&raw mut (cmd_generic_blob))) as *mut icp_cmd_generic_blob)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_config_stream_settings\0".as_ptr()) as *const u8), (7299 as i32), ((b"%s: Failed in processing cmd mem blob %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), rc);
 };
        }
    } // label: end
    mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
    return rc;
    0 as i32
}

// source line 7306
unsafe extern "C" fn cam_icp_mgr_prepare_hw_update(mut hw_mgr_priv: *mut core::ffi::c_void, mut prepare_hw_update_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut fw_cmd_buf_iova_addr: u32 = 0 as u32;
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut hfi_cmd: *mut hfi_cmd_dev_async = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_dev_async);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut prepare_args: *mut cam_hw_prepare_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_prepare_update_args);
    '__lbl_end: {
        rc = (0 as i32);
        ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
        packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
        hfi_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_dev_async);
        hw_mgr = ((hw_mgr_priv) as *mut cam_icp_hw_mgr);
        prepare_args = ((prepare_hw_update_args) as *mut cam_hw_prepare_update_args);
        if (((((!(!(prepare_args).is_null()))) || ((!(!(hw_mgr).is_null()))))) || ((!(!((*(prepare_args)).packet).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (7320 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ctx_data = (((*(prepare_args)).ctxt_to_hw_map) as *mut cam_icp_hw_ctx_data);
        mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
        if (((*(ctx_data)).state) != ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (7327 as i32), ((b"%s: is not in use\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        packet = (*(prepare_args)).packet;
        if (cam_packet_util_validate_packet(packet, (*(prepare_args)).remain_len)) != 0 {
            mutex_unlock((((&raw mut (*(ctx_data)).ctx_mutex)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        rc = cam_icp_mgr_pkt_validation(ctx_data, packet);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = cam_icp_mgr_process_cmd_desc(hw_mgr, packet, ctx_data, (((&raw mut (fw_cmd_buf_iova_addr))) as *mut u32), (*(prepare_args)).buf_tracker);
        if (rc) != 0 {
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_icp_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (7349 as i32), ((b"%s: req id = %lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(packet)).header).request_id);
 };
}
 };
        rc = cam_packet_util_process_patches(packet, (*(prepare_args)).buf_tracker, (*(hw_mgr)).iommu_hdl, (*(hw_mgr)).iommu_sec_hdl, ((1 as i32)) != 0);
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = cam_icp_mgr_update_hfi_frame_process(ctx_data, packet, prepare_args, (((&raw mut (idx))) as *mut i32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = cam_icp_mgr_process_io_cfg(hw_mgr, ctx_data, packet, prepare_args, idx);
        if (rc) != 0 {
            if (((*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize))) > ((0 as u32))) {
                cam_sync_destroy((((*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize))) as i32));
            }
            clear_bit(((idx) as i64), ((((*(ctx_data)).hfi_frame_process).bitmap) as *mut u64));
            (*((((&raw mut ((*(ctx_data)).hfi_frame_process).request_id)) as *mut u64)).wrapping_offset((idx) as isize)) = ((((1 as i32)).wrapping_neg()) as u64);
            break '__lbl_end;
        }
        hfi_cmd = (((((((&raw mut ((*(ctx_data)).hfi_frame_process).hfi_frame_cmd)) as *mut hfi_cmd_dev_async)).wrapping_offset((idx) as isize))) as *mut hfi_cmd_dev_async);
        cam_icp_mgr_prepare_frame_process_cmd(ctx_data, hfi_cmd, ((*(packet)).header).request_id, fw_cmd_buf_iova_addr);
        (*(prepare_args)).num_hw_update_entries = (((1 as i32)) as u32);
        ((*((*(prepare_args)).hw_update_entries).wrapping_offset(((0 as i32)) as isize))).addr = ((hfi_cmd) as u64);
        (*(prepare_args)).r#priv = (((((((((&raw mut ((*(ctx_data)).hfi_frame_process).frame_info)) as *mut icp_frame_info)).wrapping_offset((idx) as isize))) as *mut icp_frame_info)) as *mut core::ffi::c_void);
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_prepare_hw_update\0".as_ptr()) as *const u8), (7383 as i32), ((b"%s: X: req id = %lld\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(packet)).header).request_id);
 };
}
 };
    } // label: end
    mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
    return rc;
    0 as i32
}

// source line 7390
unsafe extern "C" fn cam_icp_mgr_send_abort_status(mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut hfi_frame_process: *mut hfi_frame_process_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_frame_process_info);
    let mut icp_evt_data: cam_icp_hw_buf_done_evt_data = core::mem::zeroed::<cam_icp_hw_buf_done_evt_data>();
    let mut buf_data: cam_hw_done_event_data = { let mut __init: cam_hw_done_event_data = core::mem::zeroed();
__init.num_handles = (0 as u32);
__init };
    let mut hw_mgr: *mut cam_icp_hw_mgr = (((*(ctx_data)).hw_mgr_priv) as *mut cam_icp_hw_mgr);
    let mut idx: i32 = 0 as i32;
    mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
    hfi_frame_process = (((&raw mut (*(ctx_data)).hfi_frame_process)) as *mut hfi_frame_process_info);
    (buf_data).evt_param = (((113 as i32)) as u32);
    (icp_evt_data).evt_id = (((2 as i32)) as u32);
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((40 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((idx) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            (buf_data).request_id = (*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((idx) as isize));
            (icp_evt_data).buf_done_data = (((((&raw mut (buf_data))) as *mut cam_hw_done_event_data)) as *mut core::ffi::c_void);
            (((*(ctx_data)).ctxt_event_cb).unwrap_unchecked())((*(ctx_data)).context_priv, (0 as u32), (((((&raw mut (icp_evt_data))) as *mut cam_icp_hw_buf_done_evt_data)) as *mut core::ffi::c_void));
            (*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((idx) as isize)) = (0 as u64);
            if (((*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize))) > ((0 as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_send_abort_status\0".as_ptr()) as *const u8), (7417 as i32), ((b"%s: Delete merged sync in object: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize)));
 };
}
 };
                cam_sync_destroy((((*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize))) as i32));
                (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize)) = (0 as u32);
            }
            clear_bit(((idx) as i64), ((((*(ctx_data)).hfi_frame_process).bitmap) as *mut u64));
        }
    }
    mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
    return (0 as i32);
}

// source line 7428
unsafe extern "C" fn cam_icp_mgr_delete_sync(mut r#priv: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    let mut task_data: *mut hfi_cmd_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_work_data);
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut hfi_frame_process: *mut hfi_frame_process_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_frame_process_info);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut idx: i32 = 0 as i32;
    let mut ctx_id: i32 = 0 as i32;
    '__lbl_end: {
        task_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_work_data);
        hw_mgr = ((r#priv) as *mut cam_icp_hw_mgr);
        if (((!(!(data).is_null()))) || ((!(!(r#priv).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_delete_sync\0".as_ptr()) as *const u8), (7438 as i32), ((b"Invalid params%pK %pK\0".as_ptr()) as *const u8), data, r#priv);
 };
            return ((22 as i32)).wrapping_neg();
        }
        task_data = ((data) as *mut hfi_cmd_work_data);
        ctx_info = (((*(task_data)).data) as *mut cam_icp_hw_ctx_info);
        if (!(!(ctx_info).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_delete_sync\0".as_ptr()) as *const u8), (7445 as i32), ((b"Null ICP ctx info\0".as_ptr()) as *const u8));
 };
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(task_data)).data) as *const core::ffi::c_void)); } } else { { kvfree((((*(task_data)).data) as *const core::ffi::c_void)); } });
            (*(task_data)).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            return ((22 as i32)).wrapping_neg();
        }
        ctx_id = (((*(ctx_info)).ctx_id) as i32);
        ctx_data = (*(ctx_info)).ctx_data;
        if (!(!(ctx_data).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_delete_sync\0".as_ptr()) as *const u8), (7454 as i32), ((b"Null Context\0".as_ptr()) as *const u8));
 };
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(task_data)).data) as *const core::ffi::c_void)); } } else { { kvfree((((*(task_data)).data) as *const core::ffi::c_void)); } });
            (*(task_data)).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
        if (!((((generic_test_bit(((ctx_id) as u64), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_bitmap)) as *mut u64)) as *const u64))) as i32)) != 0)) {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_delete_sync\0".as_ptr()) as *const u8), (7463 as i32), ((b"ctx data is already released before accessing, ctx_id: %u\0".as_ptr()) as *const u8), ctx_id);
 };
}
 };
            break '__lbl_end;
        }
        hfi_frame_process = (((&raw mut (*(ctx_data)).hfi_frame_process)) as *mut hfi_frame_process_info);
        {
            idx = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < ((40 as i32)))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut (*(hfi_frame_process)).in_free_resource)) as *mut u32)).wrapping_offset((idx) as isize))) != 0)) {
                    continue '__kf_loop_1;
                }
                (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize)) = (0 as u32);
            }
        }
    } // label: end
    mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(task_data)).data) as *const core::ffi::c_void)); } } else { { kvfree((((*(task_data)).data) as *const core::ffi::c_void)); } });
    (*(task_data)).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
    0 as i32
}

// source line 7483
unsafe extern "C" fn cam_icp_mgr_delete_sync_obj(mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut task_data: *mut hfi_cmd_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_work_data);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (((*(ctx_data)).hw_mgr_priv) as *mut cam_icp_hw_mgr);
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    task = cam_req_mgr_workq_get_task((*(hw_mgr)).cmd_work);
    if (!(!(task).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_delete_sync_obj\0".as_ptr()) as *const u8), (7493 as i32), ((b"%s: no empty task\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    ctx_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (2080 as u32), ((b"cam_icp_mgr_delete_sync_obj\0".as_ptr()) as *const u8), (7497 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_hw_ctx_info);
    if (!(!(ctx_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_delete_sync_obj\0".as_ptr()) as *const u8), (7499 as i32), ((b"Failed in allocating ICP ctx info\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(ctx_info)).ctx_data = ctx_data;
    (*(ctx_info)).ctx_id = (*(ctx_data)).ctx_id;
    task_data = (((*(task)).payload) as *mut hfi_cmd_work_data);
    (*(task_data)).data = ((ctx_info) as *mut core::ffi::c_void);
    (*(task_data)).request_id = (0 as i32);
    (*(task_data)).r#type = (((1 as i32)) as u32);
    (*(task)).process_cb = Some(cam_icp_mgr_delete_sync);
    rc = cam_req_mgr_workq_enqueue_task(task, ((hw_mgr) as *mut core::ffi::c_void), (0 as i32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_delete_sync_obj\0".as_ptr()) as *const u8), (7514 as i32), ((b"Failed at enqueuing task to workq, ctx_id: %d\0".as_ptr()) as *const u8), (*(ctx_info)).ctx_id);
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
    }
    return rc;
}

// source line 7521
unsafe extern "C" fn cam_icp_mgr_flush_all(mut ctx_data: *mut cam_icp_hw_ctx_data, mut flush_args: *mut cam_hw_flush_args) -> i32 {
    let mut hfi_frame_process: *mut hfi_frame_process_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_frame_process_info);
    let mut idx: i32 = 0 as i32;
    let mut clear_in_resource: bool = ((0 as i32)) != 0;
    hfi_frame_process = (((&raw mut (*(ctx_data)).hfi_frame_process)) as *mut hfi_frame_process_info);
    cam_icp_cpas_deactivate_llcc(ctx_data);
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((40 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((idx) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((idx) as isize)) = (0 as u64);
            if (((*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize))) > ((0 as u32))) {
                (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_free_resource)) as *mut u32)).wrapping_offset((idx) as isize)) = (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize));
                (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize)) = (0 as u32);
            }
            clear_bit(((idx) as i64), ((((*(ctx_data)).hfi_frame_process).bitmap) as *mut u64));
            clear_in_resource = ((1 as i32)) != 0;
        }
    }
    if clear_in_resource {
        cam_icp_mgr_delete_sync_obj(ctx_data);
    }
    return (0 as i32);
}

// source line 7551
unsafe extern "C" fn cam_icp_mgr_flush_req(mut ctx_data: *mut cam_icp_hw_ctx_data, mut flush_args: *mut cam_hw_flush_args) -> i32 {
    let mut request_id: i64 = 0 as i64;
    let mut hfi_frame_process: *mut hfi_frame_process_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_frame_process_info);
    let mut idx: i32 = 0 as i32;
    let mut clear_in_resource: bool = ((0 as i32)) != 0;
    hfi_frame_process = (((&raw mut (*(ctx_data)).hfi_frame_process)) as *mut hfi_frame_process_info);
    request_id = (*((((*((*(flush_args)).flush_req_pending).wrapping_offset(((0 as i32)) as isize))) as *mut i64)));
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((40 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((idx) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            if (((*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((idx) as isize))) != (((request_id) as u64))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(hfi_frame_process)).request_id)) as *mut u64)).wrapping_offset((idx) as isize)) = (0 as u64);
            if (((*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize))) > ((0 as u32))) {
                (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_free_resource)) as *mut u32)).wrapping_offset((idx) as isize)) = (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize));
                (*((((&raw mut ((*(ctx_data)).hfi_frame_process).in_resource)) as *mut u32)).wrapping_offset((idx) as isize)) = (0 as u32);
            }
            clear_bit(((idx) as i64), ((((*(ctx_data)).hfi_frame_process).bitmap) as *mut u64));
            clear_in_resource = ((1 as i32)) != 0;
        }
    }
    if clear_in_resource {
        cam_icp_mgr_delete_sync_obj(ctx_data);
    }
    return (0 as i32);
}

// source line 7584
unsafe extern "C" fn cam_icp_mgr_flush_info_dump(mut flush_args: *mut cam_hw_flush_args, mut ctx_id: u32) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(flush_args)).num_req_active))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_flush_info_dump\0".as_ptr()) as *const u8), (7592 as i32), ((b"Flushing active request %lld in ctx %u\0".as_ptr()) as *const u8), (*((((*((*(flush_args)).flush_req_active).wrapping_offset((i) as isize))) as *mut i64))), ctx_id);
 };
}
 };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(flush_args)).num_req_pending))) { break '__kf_loop_2; }
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_flush_info_dump\0".as_ptr()) as *const u8), (7598 as i32), ((b"Flushing pending request %lld in ctx %u\0".as_ptr()) as *const u8), (*((((*((*(flush_args)).flush_req_pending).wrapping_offset((i) as isize))) as *mut i64))), ctx_id);
 };
}
 };
        }
    }
}

// source line 7602
unsafe extern "C" fn cam_icp_mgr_enqueue_abort(mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut timeout: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut rem_jiffies: u64 = 0 as u64;
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut task_data: *mut hfi_cmd_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_work_data);
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    let mut dev_clk_info: *mut cam_icp_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
    let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
    let mut rem_jiffies__1: u64 = 0 as u64;
    '__lbl_end: {
        timeout = (2000 as i32);
        rem_jiffies = (0 as u64);
        hw_mgr = (((*(ctx_data)).hw_mgr_priv) as *mut cam_icp_hw_mgr);
        dev_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_clk_info);
        task = cam_req_mgr_workq_get_task((*(hw_mgr)).cmd_work);
        if (!(!(task).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_enqueue_abort\0".as_ptr()) as *const u8), (7615 as i32), ((b"%s: no empty task\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        ctx_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (3264 as u32), ((b"cam_icp_mgr_enqueue_abort\0".as_ptr()) as *const u8), (7619 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_hw_ctx_info);
        if (!(!(ctx_info).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_enqueue_abort\0".as_ptr()) as *const u8), (7621 as i32), ((b"Failed in allocating memory for ICP ctx info\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        (*(ctx_info)).ctx_id = (*(ctx_data)).ctx_id;
        (*(ctx_info)).ctx_data = ctx_data;
        (*(ctx_info)).hw_mgr = hw_mgr;
        reinit_completion((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
        task_data = (((*(task)).payload) as *mut hfi_cmd_work_data);
        (*(task_data)).data = ((ctx_info) as *mut core::ffi::c_void);
        (*(task_data)).r#type = (((1 as i32)) as u32);
        (*(task)).process_cb = Some(cam_icp_mgr_abort_handle_wq);
        atomic_inc((((&raw mut (*(hw_mgr)).abort_in_process)) as *mut atomic_t));
        cam_icp_update_clk_util((((*((((&raw mut ((*(ctx_data)).clk_info).clk_rate)) as *mut i32)).wrapping_offset(((8 as i32)) as isize))) as u32), hw_mgr, ctx_data);
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_enqueue_abort\0".as_ptr()) as *const u8), (7639 as i32), ((b"[%s] voting device to %u rate\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*((((&raw mut ((*(ctx_data)).clk_info).clk_rate)) as *mut i32)).wrapping_offset(((8 as i32)) as isize)));
 };
}
 };
        rc = cam_req_mgr_workq_enqueue_task(task, ((hw_mgr) as *mut core::ffi::c_void), (0 as i32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_enqueue_abort\0".as_ptr()) as *const u8), (7644 as i32), ((b"Failed at enqueuing task to workq, ctx_id: %d\0".as_ptr()) as *const u8), (*(ctx_info)).ctx_id);
 };
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
            break '__lbl_end;
        }
        rem_jiffies = { let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut rem_jiffies__1: u64 = 0 as u64;
start_time = ns_to_timespec64(ktime_get());
rem_jiffies__1 = cam_common_wait_for_completion_timeout((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion), msecs_to_jiffies(((timeout) as u32)));
if (!((rem_jiffies__1) != 0)) {
    end_time = ns_to_timespec64(ktime_get());
    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_enqueue_abort\0".as_ptr()) as *const u8), (7653 as i32), ((b"%s FW response timeout for Abort handle command (timeout: %ums start: timestamp:[%lld:%06lld] end: timestamp:[%lld:%06lld])\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), jiffies_to_msecs(msecs_to_jiffies(((timeout) as u32))), (start_time).tv_sec, { let __a: i64 = (start_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (end_time).tv_sec, { let __a: i64 = (end_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
rem_jiffies__1 };
        if (!((rem_jiffies) != 0)) {
            rc = ((110 as i32)).wrapping_neg();
            cam_icp_dump_debug_info(hw_mgr, ((0 as i32)) != 0);
            (*(ctx_data)).abort_timed_out = ((1 as i32)) != 0;
            break '__lbl_end;
        }
        rc = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_enqueue_abort\0".as_ptr()) as *const u8), (7662 as i32), ((b"%s: Abort after flush is success\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
    } // label: end
    atomic_dec((((&raw mut (*(hw_mgr)).abort_in_process)) as *mut atomic_t));
    if (!((atomic_read((((((&raw mut (*(hw_mgr)).abort_in_process)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        dev_clk_info = (((&raw mut (*((*(ctx_data)).device_info)).clk_info)) as *mut cam_icp_clk_info);
        cam_icp_update_clk_util((*(dev_clk_info)).curr_clk, hw_mgr, ctx_data);
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_enqueue_abort\0".as_ptr()) as *const u8), (7671 as i32), ((b"[%s] voting device back to %u rate\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(dev_clk_info)).curr_clk);
 };
}
 };
    }
    return rc;
    0 as i32
}

// source line 7676
unsafe extern "C" fn cam_icp_mgr_hw_dump(mut hw_priv: *mut core::ffi::c_void, mut hw_dump_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut remain_len: u64 = 0 as u64;
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut min_len: u32 = 0 as u32;
    let mut addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut start: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut clk_addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut clk_start: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut mgr_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut mgr_start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cur_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut req_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut cur_time: i64 = 0 as i64;
    let mut icp_dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut dump_args: *mut cam_hw_dump_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_dump_args);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut hdr: *mut cam_icp_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_dump_header);
    let mut inner_hdr: *mut cam_icp_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_dump_header);
    let mut icp_dump_args: cam_icp_hw_dump_args = core::mem::zeroed::<cam_icp_hw_dump_args>();
    let mut frm_process: *mut hfi_frame_process_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_frame_process_info);
    let mut frm_idx: i32 = 0 as i32;
    '__lbl_put_cpu_buf: {
        frm_idx = ((1 as i32)).wrapping_neg();
        if (((!(!(hw_priv).is_null()))) || ((!(!(hw_dump_args).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_dump\0".as_ptr()) as *const u8), (7700 as i32), ((b"Invalid params %pK %pK\0".as_ptr()) as *const u8), hw_priv, hw_dump_args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        memset((((((&raw mut (req_ts))) as *mut timespec64)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        dump_args = ((hw_dump_args) as *mut cam_hw_dump_args);
        hw_mgr = ((hw_priv) as *mut cam_icp_hw_mgr);
        ctx_data = (((*(dump_args)).ctxt_to_hw_map) as *mut cam_icp_hw_ctx_data);
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hw_dump\0".as_ptr()) as *const u8), (7711 as i32), ((b"[%s] Req %lld\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(dump_args)).request_id);
 };
}
 };
        frm_process = (((&raw mut (*(ctx_data)).hfi_frame_process)) as *mut hfi_frame_process_info);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((40 as i32)))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (*(frm_process)).request_id)) as *mut u64)).wrapping_offset((i) as isize))) == ((*(dump_args)).request_id))) && (((((*((((&raw mut (*(frm_process)).fw_process_flag)) as *mut bool)).wrapping_offset((i) as isize))) as i32)) != 0)) {
                    frm_idx = i;
                    break '__kf_loop_1;
                }
            }
        }
        cur_time = ktime_get();
        cur_ts = ns_to_timespec64(cur_time);
        if ((frm_idx) >= ((0 as i32))) {
            req_ts = ns_to_timespec64((*((((&raw mut (*(frm_process)).submit_timestamp)) as *mut i64)).wrapping_offset((frm_idx) as isize)));
        }
        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_mgr_hw_dump\0".as_ptr()) as *const u8), (7734 as i32), ((b"[%s] Error req %lld req timestamp:[%lld.%06lld] curr timestamp:[%lld.%06lld]\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(dump_args)).request_id, (req_ts).tv_sec, { let __a: i64 = (req_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (cur_ts).tv_sec, { let __a: i64 = (cur_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
        rc = cam_mem_get_cpu_buf((((*(dump_args)).buf_handle) as i32), (((&raw mut (icp_dump_args).cpu_addr)) as *mut u64), (((&raw mut (icp_dump_args).buf_len)) as *mut u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_dump\0".as_ptr()) as *const u8), (7739 as i32), ((b"[%s] Invalid addr %u rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(dump_args)).buf_handle, rc);
 };
            return rc;
        }
        if (((icp_dump_args).buf_len) <= ((*(dump_args)).offset)) {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_hw_dump\0".as_ptr()) as *const u8), (7744 as i32), ((b"[%s] dump buffer overshoot len %zu offset %zu\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (icp_dump_args).buf_len, (*(dump_args)).offset);
 };
            rc = ((28 as i32)).wrapping_neg();
            break '__lbl_put_cpu_buf;
        }
        remain_len = (((icp_dump_args).buf_len).wrapping_sub((*(dump_args)).offset));
        min_len = (((((160 as u64)).wrapping_add((((144u64)).wrapping_mul((((((*(hw_mgr)).num_dev_info).wrapping_add(((*(ctx_data)).clk_info).num_paths))) as u64)))))) as u32);
        if ((remain_len) < (((min_len) as u64))) {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_hw_dump\0".as_ptr()) as *const u8), (7756 as i32), ((b"[%s] dump buffer exhaust remain %zu min %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), remain_len, min_len);
 };
            rc = ((28 as i32)).wrapping_neg();
            break '__lbl_put_cpu_buf;
        }
        dst = ((((icp_dump_args).cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
        hdr = ((dst) as *mut cam_icp_dump_header);
        scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"ICP_HW_CLK:\0".as_ptr()) as *const u8));
        (*(hdr)).word_size = (((8u64)) as i32);
        clk_addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
        clk_start = clk_addr;
        (*({ let __old = clk_addr; let __nv = (__old).wrapping_offset(1); clk_addr = __nv; __old })) = (((*(hw_mgr)).num_dev_info) as u64);
        (*({ let __old = clk_addr; let __nv = (__old).wrapping_offset(1); clk_addr = __nv; __old })) = ((((*(ctx_data)).clk_info).num_paths) as u64);
        dst = ((clk_addr) as *mut u8);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_2; }
                inner_hdr = ((dst) as *mut cam_icp_dump_header);
                scnprintf((((&raw mut (*(inner_hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"dev[%s] prev_clk = 0x%x  curr_clk = 0x%x:\0".as_ptr()) as *const u8), ((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).dev_name, (((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).clk_info).prev_clk, (((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).clk_info).curr_clk);
                { let __old = dst; let __nv = __old.wrapping_offset(((144u64)) as isize); dst = __nv; __nv };
            }
        }
        {
            j = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u32)) < (((*(ctx_data)).clk_info).num_paths))) { break '__kf_loop_3; }
                inner_hdr = ((dst) as *mut cam_icp_dump_header);
                scnprintf((((&raw mut (*(inner_hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"camnoc_bw %lld  ab_bw = %lld  ib_bw = %lld:\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).camnoc_bw, ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).mnoc_ab_bw, ((*((((&raw mut ((*(ctx_data)).clk_info).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((j) as isize))).mnoc_ib_bw);
                { let __old = dst; let __nv = __old.wrapping_offset(((144u64)) as isize); dst = __nv; __nv };
            }
        }
        (*(hdr)).size = ((((((((dst) as usize as isize).wrapping_sub((((clk_start) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64);
        { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
        remain_len = (((icp_dump_args).buf_len).wrapping_sub((*(dump_args)).offset));
        min_len = (((172 as u64)) as u32);
        if ((remain_len) < (((min_len) as u64))) {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_hw_dump\0".as_ptr()) as *const u8), (7797 as i32), ((b"[%s] dump buffer exhaust remain %zu min %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), remain_len, min_len);
 };
            rc = ((28 as i32)).wrapping_neg();
            break '__lbl_put_cpu_buf;
        }
        dst = ((((icp_dump_args).cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
        hdr = ((dst) as *mut cam_icp_dump_header);
        scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"ICP_HW_MGR.%s:\0".as_ptr()) as *const u8), cam_icp_dev_type_to_name(core::ptr::read_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).dev_type)) as *const u32)));
        (*(hdr)).word_size = (((4u64)) as i32);
        mgr_addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u32);
        mgr_start = mgr_addr;
        (*({ let __old = mgr_addr; let __nv = (__old).wrapping_offset(1); mgr_addr = __nv; __old })) = ((atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) as u32);
        (*({ let __old = mgr_addr; let __nv = (__old).wrapping_offset(1); mgr_addr = __nv; __old })) = (((*(hw_mgr)).icp_booted) as u32);
        (*({ let __old = mgr_addr; let __nv = (__old).wrapping_offset(1); mgr_addr = __nv; __old })) = (((*(hw_mgr)).icp_resumed) as u32);
        (*({ let __old = mgr_addr; let __nv = (__old).wrapping_offset(1); mgr_addr = __nv; __old })) = (((*(hw_mgr)).disable_ubwc_comp) as u32);
        (*({ let __old = mgr_addr; let __nv = (__old).wrapping_offset(1); mgr_addr = __nv; __old })) = (((*(hw_mgr)).icp_pc_flag) as u32);
        (*({ let __old = mgr_addr; let __nv = (__old).wrapping_offset(1); mgr_addr = __nv; __old })) = (((*(hw_mgr)).dev_pc_flag) as u32);
        (*({ let __old = mgr_addr; let __nv = (__old).wrapping_offset(1); mgr_addr = __nv; __old })) = (((*(hw_mgr)).icp_use_pil) as u32);
        (*(hdr)).size = (((((((*(hdr)).word_size) as i64)).wrapping_mul(((((((mgr_addr) as usize as isize).wrapping_sub((mgr_start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)))) as u64);
        { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
        remain_len = (((icp_dump_args).buf_len).wrapping_sub((*(dump_args)).offset));
        min_len = (((184 as u64)) as u32);
        if ((remain_len) < (((min_len) as u64))) {
            { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_mgr_hw_dump\0".as_ptr()) as *const u8), (7825 as i32), ((b"[%s] dump buffer exhaust remain %zu min %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), remain_len, min_len);
 };
            rc = ((28 as i32)).wrapping_neg();
            break '__lbl_put_cpu_buf;
        }
        dst = ((((icp_dump_args).cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
        hdr = ((dst) as *mut cam_icp_dump_header);
        scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"ICP_REQ:\0".as_ptr()) as *const u8));
        (*(hdr)).word_size = (((8u64)) as i32);
        addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
        start = addr;
        (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(dump_args)).request_id;
        (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((req_ts).tv_sec) as u64);
        (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (({ let __a: i64 = (req_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
        (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((cur_ts).tv_sec) as u64);
        (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (({ let __a: i64 = (cur_ts).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
        (*(hdr)).size = (((((((*(hdr)).word_size) as i64)).wrapping_mul(((((((addr) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u64>().max(1) as isize))) as i64)))) as u64);
        { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
        (icp_dump_args).offset = (*(dump_args)).offset;
        icp_dev_intf = (*(hw_mgr)).icp_dev_intf;
        if (!(!(icp_dev_intf).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_dump\0".as_ptr()) as *const u8), (7850 as i32), ((b"[%s] ICP device interface is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_put_cpu_buf;
        }
        rc = ((((*(icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((13 as i32)) as u32), (((((&raw mut (icp_dump_args))) as *mut cam_icp_hw_dump_args)) as *mut core::ffi::c_void), (((24u64)) as u32));
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_hw_dump\0".as_ptr()) as *const u8), (7859 as i32), ((b"[%s] Offset before %zu after %zu\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(dump_args)).offset, (icp_dump_args).offset);
 };
}
 };
        (*(dump_args)).offset = (icp_dump_args).offset;
    } // label: put_cpu_buf
    cam_mem_put_cpu_buf((((*(dump_args)).buf_handle) as i32));
    return rc;
    0 as i32
}

// source line 7867
unsafe extern "C" fn cam_icp_mgr_synx_core_control(mut hw_mgr: *mut cam_icp_hw_mgr, mut synx_core_ctrl: *mut cam_synx_core_control) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pc_args: cam_icp_mgr_hw_args = { let mut __init: cam_icp_mgr_hw_args = core::mem::zeroed();
__init.icp_pc = ((0 as i32)) != 0;
__init };
    (pc_args).hfi_setup = ((1 as i32)) != 0;
    (pc_args).use_proxy_boot_up = ((0 as i32)) != 0;
    if ((*(synx_core_ctrl)).core_control) != 0 {
        rc = cam_icp_mgr_icp_resume(hw_mgr, (((((&raw mut (pc_args))) as *mut cam_icp_mgr_hw_args)) as *mut core::ffi::c_void));
        if (!((rc) != 0)) {
            if ((*(hw_mgr)).icp_debug_type) != 0 {
                hfi_set_debug_level((*(hw_mgr)).hfi_handle, (*(hw_mgr)).icp_debug_type, (((*(hw_mgr)).icp_dbg_lvl) as u32));
            }
        }
    } else {
        rc = cam_icp_mgr_icp_power_collapse(hw_mgr, (((((&raw mut (pc_args))) as *mut cam_icp_mgr_hw_args)) as *mut core::ffi::c_void));
    }
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_synx_core_control\0".as_ptr()) as *const u8), (7890 as i32), ((b"[%s] Failed to process core control resume: %s\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (if ((*(synx_core_ctrl)).core_control) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
    }
    { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_mgr_synx_core_control\0".as_ptr()) as *const u8), (7893 as i32), ((b"Synx test core control: %s done rc: %d\0".as_ptr()) as *const u8), (if ((*(synx_core_ctrl)).core_control) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), rc);
 };
    return rc;
}

// source line 7897
unsafe extern "C" fn cam_icp_mgr_synx_send_test_cmd(mut hw_mgr: *mut cam_icp_hw_mgr, mut synx_test_params: *mut cam_synx_test_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut size: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    let mut synx_test_cmd: hfi_cmd_synx_test_payload = core::mem::zeroed::<hfi_cmd_synx_test_payload>();
    let mut rem_jiffies: u64 = 0 as u64;
    let mut timeout: i32 = 0 as i32;
    let mut resume_args: cam_icp_mgr_hw_args = core::mem::zeroed::<cam_icp_mgr_hw_args>();
    let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
    let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
    let mut rem_jiffies__1: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        timeout = (5000 as i32);
        resume_args = { let mut __init: cam_icp_mgr_hw_args = core::mem::zeroed();
__init.icp_pc = ((0 as i32)) != 0;
__init };
        (resume_args).hfi_setup = ((1 as i32)) != 0;
        (resume_args).use_proxy_boot_up = ((0 as i32)) != 0;
        if (!((*(hw_mgr)).icp_resumed)) {
            rc = cam_icp_mgr_icp_resume(hw_mgr, (((((&raw mut (resume_args))) as *mut cam_icp_mgr_hw_args)) as *mut core::ffi::c_void));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_synx_send_test_cmd\0".as_ptr()) as *const u8), (7915 as i32), ((b"Failed to resume ICP rc: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_end;
            }
            if ((*(hw_mgr)).icp_debug_type) != 0 {
                hfi_set_debug_level((*(hw_mgr)).hfi_handle, (*(hw_mgr)).icp_debug_type, (((*(hw_mgr)).icp_dbg_lvl) as u32));
            }
        }
        core::ptr::write_unaligned(((&raw mut (synx_test_cmd).pkt_type)) as *mut u32, (((50399233 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut (synx_test_cmd).size)) as *mut u32, (((24u64)) as u32));
        rc = cam_mem_get_io_buf((*(synx_test_params)).ip_mem_hdl, (*(hw_mgr)).iommu_hdl, (((&raw mut (iova))) as *mut u64), (((&raw mut (size))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_synx_send_test_cmd\0".as_ptr()) as *const u8), (7932 as i32), ((b"Failed to get buf for hdl: %d rc: %d\0".as_ptr()) as *const u8), (*(synx_test_params)).ip_mem_hdl, rc);
 };
            break '__lbl_end;
        }
        core::ptr::write_unaligned(((&raw mut (synx_test_cmd).input_iova)) as *mut u32, ((iova) as u32));
        core::ptr::write_unaligned(((&raw mut (synx_test_cmd).input_size)) as *mut u32, ((size) as u32));
        rc = cam_mem_get_io_buf((*(synx_test_params)).op_mem_hdl, (*(hw_mgr)).iommu_hdl, (((&raw mut (iova))) as *mut u64), (((&raw mut (size))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_synx_send_test_cmd\0".as_ptr()) as *const u8), (7943 as i32), ((b"Failed to get buf for hdl: %d rc: %d\0".as_ptr()) as *const u8), (*(synx_test_params)).ip_mem_hdl, rc);
 };
            break '__lbl_end;
        }
        core::ptr::write_unaligned(((&raw mut (synx_test_cmd).output_iova)) as *mut u32, ((iova) as u32));
        core::ptr::write_unaligned(((&raw mut (synx_test_cmd).output_size)) as *mut u32, ((size) as u32));
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_synx_send_test_cmd\0".as_ptr()) as *const u8), (7953 as i32), ((b"Input (hdl: 0x%x iova: 0x%x size: 0x%x) output (hdl: 0x%x iova: 0x%x size: 0x%x)\0".as_ptr()) as *const u8), (*(synx_test_params)).ip_mem_hdl, core::ptr::read_unaligned(((&raw mut (synx_test_cmd).input_iova)) as *const u32), core::ptr::read_unaligned(((&raw mut (synx_test_cmd).input_size)) as *const u32), (*(synx_test_params)).op_mem_hdl, core::ptr::read_unaligned(((&raw mut (synx_test_cmd).output_iova)) as *const u32), core::ptr::read_unaligned(((&raw mut (synx_test_cmd).output_size)) as *const u32));
 };
}
 };
        reinit_completion((((&raw mut (*(hw_mgr)).icp_complete)) as *mut completion));
        rc = hfi_write_cmd((*(hw_mgr)).hfi_handle, (((((&raw mut (synx_test_cmd))) as *mut hfi_cmd_synx_test_payload)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rem_jiffies = { let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut rem_jiffies__1: u64 = 0 as u64;
start_time = ns_to_timespec64(ktime_get());
rem_jiffies__1 = cam_common_wait_for_completion_timeout((((&raw mut (*(hw_mgr)).icp_complete)) as *mut completion), msecs_to_jiffies(((timeout) as u32)));
if (!((rem_jiffies__1) != 0)) {
    end_time = ns_to_timespec64(ktime_get());
    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_synx_send_test_cmd\0".as_ptr()) as *const u8), (7962 as i32), ((b"FW response timeout for synx test cmd (timeout: %ums start: timestamp:[%lld:%06lld] end: timestamp:[%lld:%06lld])\0".as_ptr()) as *const u8), jiffies_to_msecs(msecs_to_jiffies(((timeout) as u32))), (start_time).tv_sec, { let __a: i64 = (start_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (end_time).tv_sec, { let __a: i64 = (end_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
rem_jiffies__1 };
        if (!((rem_jiffies) != 0)) {
            rc = ((110 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_mgr_synx_send_test_cmd\0".as_ptr()) as *const u8), (7968 as i32), ((b"Synx test cmd done rc: %d\0".as_ptr()) as *const u8), rc);
 };
    } // label: end
    return rc;
    0 as i32
}

// source line 7974
unsafe extern "C" fn cam_icp_mgr_service_synx_test_cmds(mut hw_priv: *mut core::ffi::c_void, mut synx_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut synx_params: *mut cam_synx_test_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_test_params);
    '__lbl_end: {
        hw_mgr = ((hw_priv) as *mut cam_icp_hw_mgr);
        if (((!(!(hw_priv).is_null()))) || ((!(!(synx_args).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_service_synx_test_cmds\0".as_ptr()) as *const u8), (7981 as i32), ((b"Input params are Null:\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        synx_params = ((synx_args) as *mut cam_synx_test_params);
        mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        match ((core::ptr::read_unaligned(((&raw mut (*(synx_params)).cmd_type)) as *const u32)) as i128) {
            1 => '__kf_sw_1: {
                {
                    rc = cam_icp_mgr_synx_core_control(hw_mgr, (((&raw mut (*(((&raw mut (*(synx_params)).u)) as *mut __anon_rec_81c5f1ed0086)).core_ctrl)) as *mut cam_synx_core_control));
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                {
                    rc = cam_icp_mgr_synx_send_test_cmd(hw_mgr, (((&raw mut (*(((&raw mut (*(synx_params)).u)) as *mut __anon_rec_81c5f1ed0086)).test_cmd)) as *mut cam_synx_test_cmd));
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            },
        }
    } // label: end
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 8006
unsafe extern "C" fn cam_icp_mgr_hw_flush(mut hw_priv: *mut core::ffi::c_void, mut hw_flush_args: *mut core::ffi::c_void) -> i32 {
    let mut flush_args: *mut cam_hw_flush_args = ((hw_flush_args) as *mut cam_hw_flush_args);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((hw_priv) as *mut cam_icp_hw_mgr);
    if (((!(!(hw_priv).is_null()))) || ((!(!(hw_flush_args).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_flush\0".as_ptr()) as *const u8), (8013 as i32), ((b"Input params are Null:\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ctx_data = (((*(flush_args)).ctxt_to_hw_map) as *mut cam_icp_hw_ctx_data);
    if (!(!(ctx_data).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_flush\0".as_ptr()) as *const u8), (8019 as i32), ((b"[%s] ctx data is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(flush_args)).flush_type) >= ((((2 as i32)) as u32)))) || ((((*(flush_args)).flush_type) < ((0 as u32))))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_flush\0".as_ptr()) as *const u8), (8026 as i32), ((b"%s: Invalid lush type: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(flush_args)).flush_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(ctx_data)).last_flush_req = (((*(flush_args)).last_flush_req) as u64);
    { if core::hint::unlikely((((((debug_mdl) & ((16777216 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (24 as i32), (4 as i32), ((b"cam_icp_mgr_hw_flush\0".as_ptr()) as *const u8), (8033 as i32), ((b"%s: Flush type %d last_flush_req %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(flush_args)).flush_type, (*(ctx_data)).last_flush_req);
 };
}
 };
    match (((*(flush_args)).flush_type) as i128) {
        1 => '__kf_sw_1: {
            mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
            if (((!((atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0))) && (((*(flush_args)).num_req_active) != 0)) {
                mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                cam_icp_mgr_flush_info_dump(flush_args, (*(ctx_data)).ctx_id);
                cam_icp_mgr_enqueue_abort(ctx_data);
            } else {
                mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
            }
            mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
            cam_icp_mgr_flush_all(ctx_data, flush_args);
            mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
            if ((*(flush_args)).num_req_active) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_flush\0".as_ptr()) as *const u8), (8056 as i32), ((b"%s: Flush a specific active request id: %lld is not supported\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((((*((*(flush_args)).flush_req_active).wrapping_offset(((0 as i32)) as isize))) as *mut i64))));
 };
                mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            if ((*(flush_args)).num_req_pending) != 0 {
                cam_icp_mgr_flush_req(ctx_data, flush_args);
            }
            mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_hw_flush\0".as_ptr()) as *const u8), (8066 as i32), ((b"%s: Invalid flush type: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*(flush_args)).flush_type);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 8073
unsafe extern "C" fn cam_icp_mgr_release_hw(mut hw_mgr_priv: *mut core::ffi::c_void, mut release_hw_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut release_hw: *mut cam_hw_release_args = ((release_hw_args) as *mut cam_hw_release_args);
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((hw_mgr_priv) as *mut cam_icp_hw_mgr);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut hw_args: cam_icp_mgr_hw_args = { let mut __init: cam_icp_mgr_hw_args = core::mem::zeroed();
__init.icp_pc = ((0 as i32)) != 0;
__init };
    if (((!(!(release_hw).is_null()))) || ((!(!(hw_mgr).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_release_hw\0".as_ptr()) as *const u8), (8082 as i32), ((b"Invalid args: %pK %pK\0".as_ptr()) as *const u8), release_hw, hw_mgr);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (hw_args).hfi_setup = ((1 as i32)) != 0;
    (hw_args).use_proxy_boot_up = ((0 as i32)) != 0;
    ctx_data = (((*(release_hw)).ctxt_to_hw_map) as *mut cam_icp_hw_ctx_data);
    if (!(!(ctx_data).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_release_hw\0".as_ptr()) as *const u8), (8092 as i32), ((b"NULL ctx data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_release_hw\0".as_ptr()) as *const u8), (8097 as i32), ((b"%s: Enter recovery set %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t)));
 };
}
 };
    mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
    if (((*(ctx_data)).state) != ((((2 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_release_hw\0".as_ptr()) as *const u8), (8102 as i32), ((b"%s: is not acquired\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
        mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset(((*(ctx_data)).ctx_id) as isize))) as *mut mutex));
    mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    if (((!((atomic_read((((((&raw mut (*(hw_mgr)).recovery)) as *mut atomic_t)) as *const atomic_t))) != 0))) && (((((*(release_hw)).active_req) as i32)) != 0)) {
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        cam_icp_mgr_abort_handle(ctx_data);
        cam_icp_mgr_send_abort_status(ctx_data);
    } else {
        mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    }
    mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    rc = cam_icp_mgr_release_ctx(hw_mgr, ctx_data);
    if (!(((*(hw_mgr)).ctxt_cnt) != 0)) {
        atomic_set((((&raw mut (*(hw_mgr)).abort_in_process)) as *mut atomic_t), (0 as i32));
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_release_hw\0".as_ptr()) as *const u8), (8122 as i32), ((b"[%s] Last Release\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
        cam_icp_mgr_icp_power_collapse(hw_mgr, (((((&raw mut (hw_args))) as *mut cam_icp_mgr_hw_args)) as *mut core::ffi::c_void));
        cam_icp_hw_mgr_reset_clk_info(hw_mgr);
        rc = cam_icp_device_deint(hw_mgr);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_1; }
            if ((((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).dev_ctx_info).dev_ctxt_cnt) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u32)) == ((*(hw_mgr)).num_dev_info)) {
        cam_icp_device_timer_stop(hw_mgr);
    }
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_release_hw\0".as_ptr()) as *const u8), (8137 as i32), ((b"[%s] Release done.\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    return rc;
}

// source line 8141
unsafe extern "C" fn cam_icp_mgr_create_handle(mut hw_mgr: *mut cam_icp_hw_mgr, mut dev_type: u32, mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut create_handle: hfi_cmd_create_handle = core::mem::zeroed::<hfi_cmd_create_handle>();
    let mut task_data: *mut hfi_cmd_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_work_data);
    let mut rem_jiffies: u64 = 0 as u64;
    let mut timeout: i32 = (5000 as i32);
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut rc: i32 = (0 as i32);
    let mut handle_type: u32 = 0 as u32;
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    if (((*((*(ctx_data)).device_info)).hw_dev_type) == ((((4 as i32)) as u32))) {
        core::ptr::write_unaligned(((&raw mut (create_handle).pkt_type)) as *mut u32, (((67174408 as i32)) as u32));
        match ((dev_type) as i128) {
            7 => '__kf_sw_1: {
                handle_type = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                handle_type = (((2 as i32)) as u32);
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                handle_type = (((3 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_create_handle\0".as_ptr()) as *const u8), (8166 as i32), ((b"Invalid OFE stream type: %u\0".as_ptr()) as *const u8), dev_type);
 };
                return ((22 as i32)).wrapping_neg();
            },
        }
    } else {
        core::ptr::write_unaligned(((&raw mut (create_handle).pkt_type)) as *mut u32, (((16842760 as i32)) as u32));
        match ((dev_type) as i128) {
            1 => '__kf_sw_2: {
                handle_type = (((1 as i32)) as u32);
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                handle_type = (((2 as i32)) as u32);
                break '__kf_sw_2;
            },
            3 => '__kf_sw_2: {
                handle_type = (((3 as i32)) as u32);
                break '__kf_sw_2;
            },
            4 => '__kf_sw_2: {
                handle_type = (((4 as i32)) as u32);
                break '__kf_sw_2;
            },
            5 => '__kf_sw_2: {
                handle_type = (((5 as i32)) as u32);
                break '__kf_sw_2;
            },
            6 => '__kf_sw_2: {
                handle_type = (((6 as i32)) as u32);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_create_handle\0".as_ptr()) as *const u8), (8191 as i32), ((b"Invalid IPE/BPS stream type: %u\0".as_ptr()) as *const u8), dev_type);
 };
                return ((22 as i32)).wrapping_neg();
            },
        }
    }
    task = cam_req_mgr_workq_get_task((*(hw_mgr)).cmd_work);
    if (!(!(task).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    ctx_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (3264 as u32), ((b"cam_icp_mgr_create_handle\0".as_ptr()) as *const u8), (8199 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_hw_ctx_info);
    if (!(!(ctx_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_create_handle\0".as_ptr()) as *const u8), (8201 as i32), ((b"Failed in allocating memory for ICP ctx info\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(ctx_info)).ctx_id = (*(ctx_data)).ctx_id;
    (*(ctx_info)).ctx_data = ctx_data;
    core::ptr::write_unaligned(((&raw mut (create_handle).size)) as *mut u32, (((28u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (create_handle).handle_type)) as *mut u32, handle_type);
    core::ptr::write_unaligned(((&raw mut (create_handle).user_data1)) as *mut u64, ((ctx_info) as u64));
    reinit_completion((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
    task_data = (((*(task)).payload) as *mut hfi_cmd_work_data);
    (*(task_data)).data = (((((&raw mut (create_handle))) as *mut hfi_cmd_create_handle)) as *mut core::ffi::c_void);
    (*(task_data)).request_id = (0 as i32);
    (*(task_data)).r#type = (((1 as i32)) as u32);
    (*(task)).process_cb = Some(cam_icp_mgr_process_cmd);
    rc = cam_req_mgr_workq_enqueue_task(task, ((hw_mgr) as *mut core::ffi::c_void), (0 as i32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_create_handle\0".as_ptr()) as *const u8), (8220 as i32), ((b"Failed at enqueuing task to workq, ctx_id: %d\0".as_ptr()) as *const u8), (*(ctx_info)).ctx_id);
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
        return rc;
    }
    rem_jiffies = { let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut rem_jiffies: u64 = 0 as u64;
start_time = ns_to_timespec64(ktime_get());
rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion), msecs_to_jiffies(((timeout) as u32)));
if (!((rem_jiffies) != 0)) {
    end_time = ns_to_timespec64(ktime_get());
    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_create_handle\0".as_ptr()) as *const u8), (8229 as i32), ((b"%s: FW response timeout for create handle command (timeout: %ums start: timestamp:[%lld:%06lld] end: timestamp:[%lld:%06lld])\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), jiffies_to_msecs(msecs_to_jiffies(((timeout) as u32))), (start_time).tv_sec, { let __a: i64 = (start_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (end_time).tv_sec, { let __a: i64 = (end_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
rem_jiffies };
    if (!((rem_jiffies) != 0)) {
        rc = ((110 as i32)).wrapping_neg();
        cam_icp_dump_debug_info(hw_mgr, ((0 as i32)) != 0);
    }
    if (((*(ctx_data)).fw_handle) == ((0 as u32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_create_handle\0".as_ptr()) as *const u8), (8236 as i32), ((b"%s: Invalid handle created\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 8243
unsafe extern "C" fn cam_icp_mgr_send_ping(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut ping_pkt: hfi_cmd_ping_pkt = core::mem::zeroed::<hfi_cmd_ping_pkt>();
    let mut task_data: *mut hfi_cmd_work_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hfi_cmd_work_data);
    let mut rem_jiffies: u64 = 0 as u64;
    let mut timeout: i32 = (5000 as i32);
    let mut task: *mut crm_workq_task = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crm_workq_task);
    let mut rc: i32 = (0 as i32);
    let mut ctx_info: *mut cam_icp_hw_ctx_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_info);
    task = cam_req_mgr_workq_get_task((*(hw_mgr)).cmd_work);
    if (!(!(task).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_ping\0".as_ptr()) as *const u8), (8257 as i32), ((b"%s: No free task to send ping command\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    ctx_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (3264 as u32), ((b"cam_icp_mgr_send_ping\0".as_ptr()) as *const u8), (8261 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_hw_ctx_info);
    if (!(!(ctx_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_ping\0".as_ptr()) as *const u8), (8263 as i32), ((b"Failed in allocating memory for ICP ctx info\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(ctx_info)).ctx_id = (*(ctx_data)).ctx_id;
    (*(ctx_info)).ctx_data = ctx_data;
    core::ptr::write_unaligned(((&raw mut (ping_pkt).size)) as *mut u32, (((16u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (ping_pkt).pkt_type)) as *mut u32, (((65541 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (ping_pkt).user_data)) as *mut u64, ((ctx_info) as u64));
    init_completion((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion));
    task_data = (((*(task)).payload) as *mut hfi_cmd_work_data);
    (*(task_data)).data = (((((&raw mut (ping_pkt))) as *mut hfi_cmd_ping_pkt)) as *mut core::ffi::c_void);
    (*(task_data)).request_id = (0 as i32);
    (*(task_data)).r#type = (((1 as i32)) as u32);
    (*(task)).process_cb = Some(cam_icp_mgr_process_cmd);
    rc = cam_req_mgr_workq_enqueue_task(task, ((hw_mgr) as *mut core::ffi::c_void), (0 as i32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_ping\0".as_ptr()) as *const u8), (8283 as i32), ((b"Failed at enqueuing task to workq, ctx_id: %d\0".as_ptr()) as *const u8), (*(ctx_info)).ctx_id);
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_info) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_info) as *const core::ffi::c_void)); } });
        return rc;
    }
    rem_jiffies = { let mut start_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut end_time: timespec64 = core::mem::zeroed::<timespec64>();
let mut rem_jiffies: u64 = 0 as u64;
start_time = ns_to_timespec64(ktime_get());
rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*(ctx_data)).wait_complete)) as *mut completion), msecs_to_jiffies(((timeout) as u32)));
if (!((rem_jiffies) != 0)) {
    end_time = ns_to_timespec64(ktime_get());
    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_send_ping\0".as_ptr()) as *const u8), (8292 as i32), ((b"%s: FW response timeout for Ping handle command (timeout: %ums start: timestamp:[%lld:%06lld] end: timestamp:[%lld:%06lld])\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), jiffies_to_msecs(msecs_to_jiffies(((timeout) as u32))), (start_time).tv_sec, { let __a: i64 = (start_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, (end_time).tv_sec, { let __a: i64 = (end_time).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
rem_jiffies };
    if (!((rem_jiffies) != 0)) {
        rc = ((110 as i32)).wrapping_neg();
        cam_icp_dump_debug_info(hw_mgr, ((0 as i32)) != 0);
    }
    return rc;
}

// source line 8301
unsafe extern "C" fn cam_icp_get_acquire_info_v1(mut hw_mgr: *mut cam_icp_hw_mgr, mut args: *mut cam_hw_acquire_args, mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut acquire_size: i32 = 0 as i32;
    let mut acquire_size_unified: i32 = 0 as i32;
    let mut icp_dev_acquire_info: cam_icp_acquire_dev_info = core::mem::zeroed::<cam_icp_acquire_dev_info>();
    let mut acquire_info: *mut cam_icp_acquire_dev_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_acquire_dev_info);
    let mut p_ctx_icp_out: *mut cam_icp_res_info_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_res_info_unified);
    if (copy_from_user((((((&raw mut (icp_dev_acquire_info))) as *mut cam_icp_acquire_dev_info)) as *mut core::ffi::c_void), (((((*(args)).acquire_info) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (60u64))) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_acquire_info_v1\0".as_ptr()) as *const u8), (8314 as i32), ((b"%s: Failed in acquire\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).secure_mode)) as *const u32)) > ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_acquire_info_v1\0".as_ptr()) as *const u8), (8320 as i32), ((b"%s: Invalid mode: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).secure_mode)) as *const u32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).secure_mode)) as *const u32)) == ((((1 as i32)) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((65 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(ctx_data)).port_security_map)) as *mut bool)).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
            }
        }
    }
    if ((((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).num_out_res)) as *const u32)) > ((((15 as i32)) as u32)))) || (((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).num_out_res)) as *const u32)) <= ((0 as u32))))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_acquire_info_v1\0".as_ptr()) as *const u8), (8333 as i32), ((b"%s: Invalid num of out resources: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).num_out_res)) as *const u32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).dev_type)) as *const u32)) < ((((1 as i32)) as u32)))) || (((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).dev_type)) as *const u32)) > ((((9 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_acquire_info_v1\0".as_ptr()) as *const u8), (8340 as i32), ((b"%s Invalid device type\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    acquire_size = (((((60u64)).wrapping_add(((((((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).num_out_res)) as *const u32)).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul((16u64)))))) as i32);
    acquire_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((acquire_size) as u64), (3264 as u32), ((b"cam_icp_get_acquire_info_v1\0".as_ptr()) as *const u8), (8347 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((acquire_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((acquire_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_acquire_dev_info);
    if (!(!(acquire_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (copy_from_user(((acquire_info) as *mut core::ffi::c_void), (((((*(args)).acquire_info) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((acquire_size) as u64))) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_acquire_info_v1\0".as_ptr()) as *const u8), (8354 as i32), ((b"%s: Failed in acquire: size = %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), acquire_size);
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_info) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_info) as *const core::ffi::c_void)); } });
        return ((14 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut (*(acquire_info)).secure_mode)) as *mut u32, core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).secure_mode)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(acquire_info)).num_out_res)) as *mut u32, core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).num_out_res)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(acquire_info)).dev_type)) as *mut u32, core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).dev_type)) as *const u32));
    acquire_size_unified = (((((52u64)).wrapping_add(((((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).num_out_res)) as *const u32)) as u64)).wrapping_mul((24u64)))))) as i32);
    (*(ctx_data)).icp_dev_acquire_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((acquire_size_unified) as u64), (3264 as u32), ((b"cam_icp_get_acquire_info_v1\0".as_ptr()) as *const u8), (8367 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((acquire_size_unified) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((acquire_size_unified) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_acquire_dev_info_unified);
    if (!(!((*(ctx_data)).icp_dev_acquire_info).is_null())) {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_info) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_info) as *const core::ffi::c_void)); } });
        return ((12 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).scratch_mem_size)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).scratch_mem_size)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).dev_type)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).dev_type)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).io_config_cmd_size)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).io_config_cmd_size)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).io_config_cmd_handle)) as *mut i32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).io_config_cmd_handle)) as *const i32));
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).secure_mode)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).secure_mode)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).chain_info)) as *mut i32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).chain_info)) as *const i32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).format)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info)).in_res)) as *mut cam_icp_res_info)).format)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).width)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info)).in_res)) as *mut cam_icp_res_info)).width)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).height)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info)).in_res)) as *mut cam_icp_res_info)).height)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).fps)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info)).in_res)) as *mut cam_icp_res_info)).fps)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).port_id)) as *mut u32, (4294967295 as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).is_secure)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).num_out_res)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).num_out_res)) as *const u32));
    p_ctx_icp_out = (((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).out_res_flex)) as *mut cam_icp_res_info_unified);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).num_out_res)) as *const u32)))) { break '__kf_loop_2; }
            ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).format = ((*((((&raw mut (*(acquire_info)).out_res_flex)) as *mut cam_icp_res_info)).wrapping_offset((i) as isize))).format;
            ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).width = ((*((((&raw mut (*(acquire_info)).out_res_flex)) as *mut cam_icp_res_info)).wrapping_offset((i) as isize))).width;
            ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).height = ((*((((&raw mut (*(acquire_info)).out_res_flex)) as *mut cam_icp_res_info)).wrapping_offset((i) as isize))).height;
            ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).fps = ((*((((&raw mut (*(acquire_info)).out_res_flex)) as *mut cam_icp_res_info)).wrapping_offset((i) as isize))).fps;
            ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).port_id = (4294967295 as u32);
            ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).is_secure = (0 as u32);
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_get_acquire_info_v1\0".as_ptr()) as *const u8), (8421 as i32), ((b"%s: %x %x %x %x %x %x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).format)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).width)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).height)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).fps)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).num_out_res)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).scratch_mem_size)) as *const u32));
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info).num_out_res)) as *const u32)))) { break '__kf_loop_3; }
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_get_acquire_info_v1\0".as_ptr()) as *const u8), (8429 as i32), ((b"%s: out[i] %x %x %x %x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).format, ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).width, ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).height, ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).fps);
 };
}
 };
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_info) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_info) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 8435
unsafe extern "C" fn cam_icp_get_acquire_info_v2(mut hw_mgr: *mut cam_icp_hw_mgr, mut args: *mut cam_hw_acquire_args, mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut acquire_size: i32 = 0 as i32;
    let mut acquire_size_unified: i32 = 0 as i32;
    let mut icp_dev_acquire_info_v2: cam_icp_acquire_dev_info_v2 = core::mem::zeroed::<cam_icp_acquire_dev_info_v2>();
    let mut acquire_info: *mut cam_icp_acquire_dev_info_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_acquire_dev_info_v2);
    let mut p_ctx_icp_out: *mut cam_icp_res_info_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_res_info_unified);
    if (copy_from_user((((((&raw mut (icp_dev_acquire_info_v2))) as *mut cam_icp_acquire_dev_info_v2)) as *mut core::ffi::c_void), (((((*(args)).acquire_info) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (112u64))) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_acquire_info_v2\0".as_ptr()) as *const u8), (8448 as i32), ((b"%s: Failed in acquire\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).secure_mode)) as *const u32)) > ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_acquire_info_v2\0".as_ptr()) as *const u8), (8454 as i32), ((b"%s: Invalid mode: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).secure_mode)) as *const u32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).secure_mode)) as *const u32)) == ((((1 as i32)) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((65 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(ctx_data)).port_security_map)) as *mut bool)).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
            }
        }
    }
    if ((((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).num_out_res)) as *const u32)) > ((((15 as i32)) as u32)))) || (((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).num_out_res)) as *const u32)) <= ((0 as u32))))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_acquire_info_v2\0".as_ptr()) as *const u8), (8467 as i32), ((b"%s: Invalid num of out resources: %u\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).num_out_res)) as *const u32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).dev_type)) as *const u32)) < ((((1 as i32)) as u32)))) || (((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).dev_type)) as *const u32)) > ((((9 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_acquire_info_v2\0".as_ptr()) as *const u8), (8474 as i32), ((b"%s Invalid device type\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    acquire_size = (((((112u64)).wrapping_add(((((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).num_out_res)) as *const u32)) as u64)).wrapping_mul((56u64)))))) as i32);
    acquire_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((acquire_size) as u64), (3264 as u32), ((b"cam_icp_get_acquire_info_v2\0".as_ptr()) as *const u8), (8481 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((acquire_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((acquire_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_acquire_dev_info_v2);
    if (!(!(acquire_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (copy_from_user(((acquire_info) as *mut core::ffi::c_void), (((((*(args)).acquire_info) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((acquire_size) as u64))) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_acquire_info_v2\0".as_ptr()) as *const u8), (8488 as i32), ((b"%s: Failed in acquire: size = %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), acquire_size);
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_info) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_info) as *const core::ffi::c_void)); } });
        return ((14 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut (*(acquire_info)).secure_mode)) as *mut u32, core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).secure_mode)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(acquire_info)).num_out_res)) as *mut u32, core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).num_out_res)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(acquire_info)).dev_type)) as *mut u32, core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).dev_type)) as *const u32));
    acquire_size_unified = (((((52u64)).wrapping_add(((((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).num_out_res)) as *const u32)) as u64)).wrapping_mul((24u64)))))) as i32);
    (*(ctx_data)).icp_dev_acquire_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((acquire_size_unified) as u64), (3264 as u32), ((b"cam_icp_get_acquire_info_v2\0".as_ptr()) as *const u8), (8501 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((acquire_size_unified) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((acquire_size_unified) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_acquire_dev_info_unified);
    if (!(!((*(ctx_data)).icp_dev_acquire_info).is_null())) {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_info) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_info) as *const core::ffi::c_void)); } });
        return ((12 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).scratch_mem_size)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).scratch_mem_size)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).dev_type)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).dev_type)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).io_config_cmd_size)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).io_config_cmd_size)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).io_config_cmd_handle)) as *mut i32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).io_config_cmd_handle)) as *const i32));
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).secure_mode)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).secure_mode)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).chain_info)) as *mut i32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).chain_info)) as *const i32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).format)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info)).in_res)) as *mut cam_icp_res_info_v2)).format)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).width)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info)).in_res)) as *mut cam_icp_res_info_v2)).width)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).height)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info)).in_res)) as *mut cam_icp_res_info_v2)).height)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).fps)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info)).in_res)) as *mut cam_icp_res_info_v2)).fps)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).port_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info)).in_res)) as *mut cam_icp_res_info_v2)).port_id)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).is_secure)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info)).in_res)) as *mut cam_icp_res_info_v2)).is_secure)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).num_out_res)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info)).num_out_res)) as *const u32));
    p_ctx_icp_out = (((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).out_res_flex)) as *mut cam_icp_res_info_unified);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).num_out_res)) as *const u32)))) { break '__kf_loop_2; }
            ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).format = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(acquire_info)).out_res_flex)) as *mut cam_icp_res_info_v2)).wrapping_offset((i) as isize))).format)) as *const u32);
            ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).width = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(acquire_info)).out_res_flex)) as *mut cam_icp_res_info_v2)).wrapping_offset((i) as isize))).width)) as *const u32);
            ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).height = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(acquire_info)).out_res_flex)) as *mut cam_icp_res_info_v2)).wrapping_offset((i) as isize))).height)) as *const u32);
            ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).fps = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(acquire_info)).out_res_flex)) as *mut cam_icp_res_info_v2)).wrapping_offset((i) as isize))).fps)) as *const u32);
            ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).port_id = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(acquire_info)).out_res_flex)) as *mut cam_icp_res_info_v2)).wrapping_offset((i) as isize))).port_id)) as *const u32);
            ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).is_secure = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(acquire_info)).out_res_flex)) as *mut cam_icp_res_info_v2)).wrapping_offset((i) as isize))).is_secure)) as *const u32);
        }
    }
    if ((core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).secure_mode)) as *const u32)) == ((((1 as i32)) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).num_out_res)) as *const u32)))) { break '__kf_loop_3; }
                if ((((*(p_ctx_icp_out).wrapping_offset((i) as isize))).is_secure) != ((((1 as i32)) as u32))) {
                    if ((((*(p_ctx_icp_out).wrapping_offset((i) as isize))).port_id) >= ((((65 as i32)) as u32))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_get_acquire_info_v2\0".as_ptr()) as *const u8), (8555 as i32), ((b"%s: Invalid out port ID: %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).port_id);
 };
}
 };
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_info) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_info) as *const core::ffi::c_void)); } });
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx_data)).icp_dev_acquire_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx_data)).icp_dev_acquire_info) as *const core::ffi::c_void)); } });
                        return ((22 as i32)).wrapping_neg();
                    }
                    (*((((&raw mut (*(ctx_data)).port_security_map)) as *mut bool)).wrapping_offset((((*(p_ctx_icp_out).wrapping_offset((i) as isize))).port_id) as isize)) = ((0 as i32)) != 0;
                }
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_get_acquire_info_v2\0".as_ptr()) as *const u8), (8572 as i32), ((b"%s: %x %x %x %x %x %x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).format)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).width)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).height)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).fps)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).num_out_res)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).scratch_mem_size)) as *const u32));
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw mut (icp_dev_acquire_info_v2).num_out_res)) as *const u32)))) { break '__kf_loop_4; }
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_get_acquire_info_v2\0".as_ptr()) as *const u8), (8581 as i32), ((b"%s: out[i] %x %x %x %x %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).format, ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).width, ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).height, ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).fps, ((*(p_ctx_icp_out).wrapping_offset((i) as isize))).is_secure);
 };
}
 };
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((acquire_info) as *const core::ffi::c_void)); } } else { { kvfree(((acquire_info) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 8587
unsafe extern "C" fn cam_icp_put_acquire_info_v1(mut user_acquire_info: u64, mut acquire_info_unified: *mut cam_icp_acquire_dev_info_unified) -> i32 {
    let mut acquire_info: cam_icp_acquire_dev_info = core::mem::zeroed::<cam_icp_acquire_dev_info>();
    core::ptr::write_unaligned(((&raw mut (acquire_info).scratch_mem_size)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).scratch_mem_size)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (acquire_info).dev_type)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).dev_type)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (acquire_info).io_config_cmd_size)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).io_config_cmd_size)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (acquire_info).io_config_cmd_handle)) as *mut i32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).io_config_cmd_handle)) as *const i32));
    core::ptr::write_unaligned(((&raw mut (acquire_info).secure_mode)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).secure_mode)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (acquire_info).chain_info)) as *mut i32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).chain_info)) as *const i32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (acquire_info).in_res)) as *mut cam_icp_res_info)).format)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info_unified)).in_res)) as *mut cam_icp_res_info_unified)).format)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (acquire_info).in_res)) as *mut cam_icp_res_info)).width)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info_unified)).in_res)) as *mut cam_icp_res_info_unified)).width)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (acquire_info).in_res)) as *mut cam_icp_res_info)).height)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info_unified)).in_res)) as *mut cam_icp_res_info_unified)).height)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (acquire_info).in_res)) as *mut cam_icp_res_info)).fps)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info_unified)).in_res)) as *mut cam_icp_res_info_unified)).fps)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (acquire_info).num_out_res)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).num_out_res)) as *const u32));
    if (copy_to_user(((user_acquire_info) as *mut core::ffi::c_void), (((((&raw mut (acquire_info))) as *mut cam_icp_acquire_dev_info)) as *const core::ffi::c_void), (60u64))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 8613
unsafe extern "C" fn cam_icp_put_acquire_info_v2(mut user_acquire_info: u64, mut acquire_info_unified: *mut cam_icp_acquire_dev_info_unified) -> i32 {
    let mut acquire_info: cam_icp_acquire_dev_info_v2 = core::mem::zeroed::<cam_icp_acquire_dev_info_v2>();
    core::ptr::write_unaligned(((&raw mut (acquire_info).scratch_mem_size)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).scratch_mem_size)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (acquire_info).dev_type)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).dev_type)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (acquire_info).io_config_cmd_size)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).io_config_cmd_size)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (acquire_info).io_config_cmd_handle)) as *mut i32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).io_config_cmd_handle)) as *const i32));
    core::ptr::write_unaligned(((&raw mut (acquire_info).secure_mode)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).secure_mode)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (acquire_info).chain_info)) as *mut i32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).chain_info)) as *const i32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (acquire_info).in_res)) as *mut cam_icp_res_info_v2)).format)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info_unified)).in_res)) as *mut cam_icp_res_info_unified)).format)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (acquire_info).in_res)) as *mut cam_icp_res_info_v2)).width)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info_unified)).in_res)) as *mut cam_icp_res_info_unified)).width)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (acquire_info).in_res)) as *mut cam_icp_res_info_v2)).height)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info_unified)).in_res)) as *mut cam_icp_res_info_unified)).height)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (acquire_info).in_res)) as *mut cam_icp_res_info_v2)).fps)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info_unified)).in_res)) as *mut cam_icp_res_info_unified)).fps)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (acquire_info).in_res)) as *mut cam_icp_res_info_v2)).port_id)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info_unified)).in_res)) as *mut cam_icp_res_info_unified)).port_id)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (acquire_info).in_res)) as *mut cam_icp_res_info_v2)).is_secure)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(acquire_info_unified)).in_res)) as *mut cam_icp_res_info_unified)).is_secure)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (acquire_info).num_out_res)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(acquire_info_unified)).num_out_res)) as *const u32));
    if (copy_to_user(((user_acquire_info) as *mut core::ffi::c_void), (((((&raw mut (acquire_info))) as *mut cam_icp_acquire_dev_info_v2)) as *const core::ffi::c_void), (112u64))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 8641
#[inline(always)]
unsafe extern "C" fn cam_icp_get_hw_dev_type(mut dev_type: u32) -> u32 {
    match ((dev_type) as i128) {
        1 | 5 | 6 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        3 | 2 | 4 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        8 | 7 | 9 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_hw_dev_type\0".as_ptr()) as *const u8), (8657 as i32), ((b"Invalid resource type: %u\0".as_ptr()) as *const u8), dev_type);
 };
        },
    }
    return (((5 as i32)) as u32);
}

// source line 8663
unsafe extern "C" fn cam_icp_validate_secure_port_config(mut hw_mgr: *mut cam_icp_hw_mgr, mut ctx_data: *mut cam_icp_hw_ctx_data) -> i32 {
    let mut cur_ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut i: i32 = 0 as i32;
    {
        cur_ctx_data = { {
}
((((((((*((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_icp_hw_ctx_data = { {
}
(((((((((*(cur_ctx_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) }; cur_ctx_data = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cur_ctx_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((core::ptr::read_unaligned(((&raw mut (*((*(cur_ctx_data)).icp_dev_acquire_info)).secure_mode)) as *const u32)) == ((((1 as i32)) as u32))) {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((65 as i32)))) { break '__kf_loop_2; }
                        if (((((*((((&raw mut (*(cur_ctx_data)).port_security_map)) as *mut bool)).wrapping_offset((i) as isize))) as i32)) != ((((*((((&raw mut (*(ctx_data)).port_security_map)) as *mut bool)).wrapping_offset((i) as isize))) as i32))) {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_validate_secure_port_config\0".as_ptr()) as *const u8), (8680 as i32), ((b"%s: port security map mismatch %d prev: 0x%x, curr: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), i, (((*((((&raw mut (*(cur_ctx_data)).port_security_map)) as *mut bool)).wrapping_offset((i) as isize))) as i32), (((*((((&raw mut (*(ctx_data)).port_security_map)) as *mut bool)).wrapping_offset((i) as isize))) as i32));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    return (0 as i32);
}

// source line 8692
unsafe extern "C" fn cam_icp_mgr_acquire_hw(mut hw_mgr_priv: *mut core::ffi::c_void, mut acquire_hw_args: *mut core::ffi::c_void) -> i32 {
    let mut args: *mut cam_hw_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_acquire_args);
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut rc: i32 = 0 as i32;
    let mut bitmap_size: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctx_id: i32 = 0 as i32;
    let mut io_buf_addr: u64 = 0 as u64;
    let mut io_buf_size: u64 = 0 as u64;
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut icp_dev_acquire_info: *mut cam_icp_acquire_dev_info_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_acquire_dev_info_unified);
    let mut cmd_mem_region: cam_cmd_mem_regions = core::mem::zeroed::<cam_cmd_mem_regions>();
    let mut hw_dev_type: u32 = 0 as u32;
    let mut icp_ref_res_info: *mut cam_icp_res_info_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_res_info_unified);
    let mut hw_args: cam_icp_mgr_hw_args = core::mem::zeroed::<cam_icp_mgr_hw_args>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_acquire_info_failed: {
            '__lbl_get_io_buf_failed: {
                '__lbl_ubwc_cfg_failed: {
                    '__lbl_secure_check_failed: {
                        '__lbl_icp_dev_resume_failed: {
                            '__lbl_send_ping_failed: {
                                '__lbl_create_handle_failed: {
                                    '__lbl_send_map_info_failed: {
                                        '__lbl_ioconfig_failed: {
                                            '__lbl_copy_to_user_failed: {
                                                args = ((acquire_hw_args) as *mut cam_hw_acquire_args);
                                                hw_mgr = ((hw_mgr_priv) as *mut cam_icp_hw_mgr);
                                                rc = (0 as i32);
                                                bitmap_size = (0 as i32);
                                                ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
                                                hw_args = { let mut __init: cam_icp_mgr_hw_args = core::mem::zeroed();
__init.icp_pc = ((0 as i32)) != 0;
__init };
                                                if (((!(!(hw_mgr_priv).is_null()))) || ((!(!(acquire_hw_args).is_null())))) {
                                                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8708 as i32), ((b"Invalid params: %pK %pK\0".as_ptr()) as *const u8), hw_mgr_priv, acquire_hw_args);
 };
                                                    return ((22 as i32)).wrapping_neg();
                                                }
                                                if (((*(args)).num_acq) > ((((1 as i32)) as u32))) {
                                                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8714 as i32), ((b"[%s] number of resources are wrong: %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(args)).num_acq);
 };
                                                    return ((22 as i32)).wrapping_neg();
                                                }
                                                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8718 as i32), ((b"[%s] ENTER Api = %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(args)).api_version);
 };
}
 };
                                                (hw_args).hfi_setup = ((1 as i32)) != 0;
                                                (hw_args).use_proxy_boot_up = ((0 as i32)) != 0;
                                                mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                                                rc = cam_icp_mgr_allocate_ctx(hw_mgr, (((&raw mut (ctx_data))) as *mut *mut cam_icp_hw_ctx_data), (((((&raw mut (ctx_id))) as *mut i32)) as *mut u32));
                                                if (rc) != 0 {
                                                    break '__lbl_end;
                                                }
                                                (*(ctx_data)).hw_mgr_priv = hw_mgr_priv;
                                                (*(ctx_data)).acquire_dev_api_version = (*(args)).api_version;
                                                mutex_lock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
                                                if (((*(args)).api_version) == ((((1 as i32)) as u32))) {
                                                    rc = cam_icp_get_acquire_info_v1(hw_mgr, args, ctx_data);
                                                    if (rc) != 0 {
                                                        break '__lbl_acquire_info_failed;
                                                    }
                                                } else {
                                                    rc = cam_icp_get_acquire_info_v2(hw_mgr, args, ctx_data);
                                                    if (rc) != 0 {
                                                        break '__lbl_acquire_info_failed;
                                                    }
                                                }
                                                icp_dev_acquire_info = (*(ctx_data)).icp_dev_acquire_info;
                                                hw_dev_type = cam_icp_get_hw_dev_type(core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).dev_type)) as *const u32));
                                                if (!(({ ((((hw_dev_type) < ((((5 as i32)) as u32)))) as i32) }) != 0)) {
                                                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8746 as i32), ((b"[%s] Wrong hw device type in acquire: %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).dev_type)) as *const u32));
 };
                                                    rc = ((22 as i32)).wrapping_neg();
                                                    break '__lbl_get_io_buf_failed;
                                                }
                                                if (!(({ (((((*(hw_mgr)).hw_cap_mask) as u64)) & ((((1 as u64)) << ((hw_dev_type) as u32)))) }) != 0)) {
                                                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8755 as i32), ((b"Attempt to acquire device %s not supported by [%s]\0".as_ptr()) as *const u8), cam_icp_dev_type_to_name(core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).dev_type)) as *const u32)), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                                                    rc = ((22 as i32)).wrapping_neg();
                                                    break '__lbl_get_io_buf_failed;
                                                }
                                                (*(ctx_data)).device_info = (((((*(hw_mgr)).dev_info).wrapping_offset(((*((((&raw mut (*(hw_mgr)).dev_info_idx)) as *mut i8)).wrapping_offset((hw_dev_type) as isize))) as isize))) as *mut cam_icp_hw_device_info);
                                                scnprintf((((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (128u64), ((b"[%s]_%s_ctx[%d]_hwmgr_ctx[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), cam_icp_dev_type_to_name(core::ptr::read_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).dev_type)) as *const u32)), (*(args)).ctx_id, (*(ctx_data)).ctx_id);
                                                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8770 as i32), ((b"%s: acquire io buf handle %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).io_config_cmd_handle)) as *const i32));
 };
}
 };
                                                rc = cam_mem_get_io_buf(core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).io_config_cmd_handle)) as *const i32), (*(hw_mgr)).iommu_hdl, (((&raw mut (io_buf_addr))) as *mut u64), (((&raw mut (io_buf_size))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head));
                                                if (rc) != 0 {
                                                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8778 as i32), ((b"%s: unable to get src buf info from io desc\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
                                                    break '__lbl_get_io_buf_failed;
                                                }
                                                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8784 as i32), ((b"%s: hdl: %d, addr: %pK, size: %zu\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).io_config_cmd_handle)) as *const i32), ((io_buf_addr) as *mut core::ffi::c_void), io_buf_size);
 };
}
 };
                                                if (!(((*(hw_mgr)).ctxt_cnt) != 0)) {
                                                    rc = cam_icp_clk_info_init(hw_mgr);
                                                    if (rc) != 0 {
                                                        break '__lbl_get_io_buf_failed;
                                                    }
                                                    rc = cam_icp_mgr_icp_resume(hw_mgr, (((((&raw mut (hw_args))) as *mut cam_icp_mgr_hw_args)) as *mut core::ffi::c_void));
                                                    if (rc) != 0 {
                                                        break '__lbl_get_io_buf_failed;
                                                    }
                                                    if ((*(hw_mgr)).icp_debug_type) != 0 {
                                                        hfi_set_debug_level((*(hw_mgr)).hfi_handle, (*(hw_mgr)).icp_debug_type, (((*(hw_mgr)).icp_dbg_lvl) as u32));
                                                    }
                                                    hfi_set_fw_dump_levels((*(hw_mgr)).hfi_handle, (((*(hw_mgr)).icp_fw_dump_lvl) as u32), (*(hw_mgr)).icp_fw_ramdump_lvl);
                                                    rc = cam_icp_send_ubwc_cfg(hw_mgr);
                                                    if (rc) != 0 {
                                                        break '__lbl_ubwc_cfg_failed;
                                                    }
                                                }
                                                if ((core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).secure_mode)) as *const u32)) == ((((1 as i32)) as u32))) {
                                                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8813 as i32), ((b"%s: number of existing secure contexts = %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), (*((((&raw mut (*(hw_mgr)).num_secure_contexts)) as *mut u32)).wrapping_offset((hw_dev_type) as isize)));
 };
}
 };
                                                    if ((*((((&raw mut (*(hw_mgr)).num_secure_contexts)) as *mut u32)).wrapping_offset((hw_dev_type) as isize))) != 0 {
                                                        rc = cam_icp_validate_secure_port_config(hw_mgr, ctx_data);
                                                        if (rc) != 0 {
                                                            break '__lbl_secure_check_failed;
                                                        }
                                                    } else {
                                                        rc = cam_icp_handle_secure_port_config(ctx_data, ((0 as i32)) != 0);
                                                        if (rc) != 0 {
                                                            break '__lbl_secure_check_failed;
                                                        }
                                                    }
                                                    { let __lp = ((((((&raw mut (*(hw_mgr)).num_secure_contexts)) as *mut u32)).wrapping_offset((hw_dev_type) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                                }
                                                rc = cam_icp_mgr_device_resume(hw_mgr, ctx_data);
                                                if (rc) != 0 {
                                                    break '__lbl_icp_dev_resume_failed;
                                                }
                                                rc = cam_icp_mgr_send_ping(hw_mgr, ctx_data);
                                                if (rc) != 0 {
                                                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8837 as i32), ((b"%s: ping ack not received\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
                                                    break '__lbl_send_ping_failed;
                                                }
                                                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8840 as i32), ((b"%s: ping ack received\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
                                                rc = cam_icp_mgr_create_handle(hw_mgr, core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).dev_type)) as *const u32), ctx_data);
                                                if (rc) != 0 {
                                                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8845 as i32), ((b"%s: create handle failed\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
                                                    break '__lbl_create_handle_failed;
                                                }
                                                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8851 as i32), ((b"%s: created stream handle\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
                                                (cmd_mem_region).num_regions = (((1 as i32)) as u32);
                                                ((*((((&raw mut (cmd_mem_region).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset(((0 as i32)) as isize))).mem_handle = core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).io_config_cmd_handle)) as *const i32);
                                                ((*((((&raw mut (cmd_mem_region).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset(((0 as i32)) as isize))).offset = (0 as u32);
                                                ((*((((&raw mut (cmd_mem_region).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset(((0 as i32)) as isize))).size = core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).io_config_cmd_size)) as *const u32);
                                                ((*((((&raw mut (cmd_mem_region).map_info_array_flex)) as *mut cam_cmd_mem_region_info)).wrapping_offset(((0 as i32)) as isize))).flags = (0 as u32);
                                                rc = cam_icp_process_stream_settings(ctx_data, (((&raw mut (cmd_mem_region))) as *mut cam_cmd_mem_regions), ((1 as i32)) != 0);
                                                if (rc) != 0 {
                                                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8866 as i32), ((b"%s: sending config io mapping failed rc %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), rc);
 };
                                                    break '__lbl_send_map_info_failed;
                                                }
                                                if cam_presil_mode_enabled() {
                                                    { cam_print_log((3 as i32), (27 as i32), (3 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8873 as i32), ((b"%s: Sending IO Config buffers to presil: FD %d \0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).io_config_cmd_handle)) as *const i32)) >> (((16 as i32)) as u32)));
 };
                                                    cam_mem_mgr_send_buffer_to_presil((*(hw_mgr)).iommu_hdl, core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).io_config_cmd_handle)) as *const i32));
                                                }
                                                rc = cam_icp_mgr_send_config_io(ctx_data, ((io_buf_addr) as u32));
                                                if (rc) != 0 {
                                                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8882 as i32), ((b"%s: IO Config command failed %d size:%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), rc, core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).io_config_cmd_size)) as *const u32));
 };
 };
                                                    cam_icp_dump_io_cfg(ctx_data, core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).io_config_cmd_handle)) as *const i32), core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).io_config_cmd_size)) as *const u32));
                                                    break '__lbl_ioconfig_failed;
                                                }
                                                rc = cam_icp_process_stream_settings(ctx_data, (((&raw mut (cmd_mem_region))) as *mut cam_cmd_mem_regions), ((0 as i32)) != 0);
                                                if (rc) != 0 {
                                                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8894 as i32), ((b"%s: sending config io unmapping failed %d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), rc);
 };
                                                    break '__lbl_send_map_info_failed;
                                                }
                                                (*(ctx_data)).context_priv = (*(args)).context_data;
                                                (*(args)).ctxt_to_hw_map = ((ctx_data) as *mut core::ffi::c_void);
                                                (*(args)).hw_mgr_ctx_id = (*(ctx_data)).ctx_id;
                                                bitmap_size = (((8 as u64)) as i32);
                                                ((*(ctx_data)).hfi_frame_process).bitmap = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((bitmap_size) as u64), (3264 as u32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8904 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((bitmap_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((bitmap_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } });
                                                if (!(!(((*(ctx_data)).hfi_frame_process).bitmap).is_null())) {
                                                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8907 as i32), ((b"%s: failed to allocate hfi frame bitmap\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
 };
                                                    rc = ((12 as i32)).wrapping_neg();
                                                    break '__lbl_ioconfig_failed;
                                                }
                                                ((*(ctx_data)).perf_stats).total_resp_time = (0 as u64);
                                                ((*(ctx_data)).perf_stats).total_requests = (0 as u64);
                                                ((*(ctx_data)).hfi_frame_process).bits = ((((bitmap_size).wrapping_mul((8 as i32)))) as u64);
                                                (*(ctx_data)).ctxt_event_cb = (*(args)).event_cb;
                                                core::ptr::write_unaligned(((&raw mut (*(icp_dev_acquire_info)).scratch_mem_size)) as *mut u32, (*(ctx_data)).scratch_mem_size);
                                                if (((*(args)).api_version) == ((((1 as i32)) as u32))) {
                                                    rc = cam_icp_put_acquire_info_v1((*(args)).acquire_info, icp_dev_acquire_info);
                                                    if (rc) != 0 {
                                                        { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8923 as i32), ((b"%s: copy to user failed\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
 };
                                                        break '__lbl_copy_to_user_failed;
                                                    }
                                                } else {
                                                    rc = cam_icp_put_acquire_info_v2((*(args)).acquire_info, icp_dev_acquire_info);
                                                    if (rc) != 0 {
                                                        { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8930 as i32), ((b"%s: copy to user failed\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
 };
                                                        break '__lbl_copy_to_user_failed;
                                                    }
                                                }
                                                cam_icp_ctx_clk_info_init(ctx_data);
                                                (*(ctx_data)).state = (((2 as i32)) as u32);
                                                mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
                                                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8941 as i32), ((b"%s: scratch size = %x fw_handle = %x\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).scratch_mem_size)) as *const u32), (*(ctx_data)).fw_handle);
 };
}
 };
                                                {
                                                    i = (0 as i32);
                                                    let mut __kf_first_1: bool = true;
                                                    '__kf_loop_1: loop {
                                                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                                        if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_1; }
                                                        if (((((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).dev_ctx_info).dev_ctxt_cnt) == ((((1 as i32)) as u32))) {
                                                            break '__kf_loop_1;
                                                        }
                                                    }
                                                }
                                                if ((((i) as u32)) != ((*(hw_mgr)).num_dev_info)) {
                                                    cam_icp_device_timer_start(hw_mgr);
                                                }
                                                cam_icp_ctx_timer_start(ctx_data);
                                                { let __lp = ((&raw mut (*(hw_mgr)).ctxt_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                                mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
                                                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8958 as i32), ((b"%s: Acquire Done\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8));
 };
}
 };
                                                { cam_print_log((2 as i32), (8 as i32), (0 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8966 as i32), ((b"%s: Acquired, in_res : format=%d, widht=%d, height=%d, fps=%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).format)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).width)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).height)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).in_res)) as *mut cam_icp_res_info_unified)).fps)) as *const u32));
 };
                                                icp_ref_res_info = (((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).out_res_flex)) as *mut cam_icp_res_info_unified);
                                                if ((core::ptr::read_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).num_out_res)) as *const u32)) > ((0 as u32))) {
                                                    { cam_print_log((2 as i32), (8 as i32), (0 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8974 as i32), ((b"%s: Acquired, out_res[0] : format=%d, widht=%d, height=%d, fps=%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(icp_ref_res_info).wrapping_offset(((0 as i32)) as isize))).format, ((*(icp_ref_res_info).wrapping_offset(((0 as i32)) as isize))).width, ((*(icp_ref_res_info).wrapping_offset(((0 as i32)) as isize))).height, ((*(icp_ref_res_info).wrapping_offset(((0 as i32)) as isize))).fps);
 };
                                                }
                                                if ((core::ptr::read_unaligned(((&raw mut (*((*(ctx_data)).icp_dev_acquire_info)).num_out_res)) as *const u32)) > ((((1 as i32)) as u32))) {
                                                    { cam_print_log((2 as i32), (8 as i32), (0 as i32), ((b"cam_icp_mgr_acquire_hw\0".as_ptr()) as *const u8), (8982 as i32), ((b"%s: Acquired, out_res[1] : format=%d, widht=%d, height=%d, fps=%d\0".as_ptr()) as *const u8), (((&raw mut (*(ctx_data)).ctx_id_string)) as *mut u8), ((*(icp_ref_res_info).wrapping_offset(((1 as i32)) as isize))).format, ((*(icp_ref_res_info).wrapping_offset(((1 as i32)) as isize))).width, ((*(icp_ref_res_info).wrapping_offset(((1 as i32)) as isize))).height, ((*(icp_ref_res_info).wrapping_offset(((1 as i32)) as isize))).fps);
 };
                                                }
                                                return (0 as i32);
                                            } // label: copy_to_user_failed
                                            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(ctx_data)).hfi_frame_process).bitmap) as *const core::ffi::c_void)); } } else { { kvfree(((((*(ctx_data)).hfi_frame_process).bitmap) as *const core::ffi::c_void)); } });
                                            ((*(ctx_data)).hfi_frame_process).bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                        } // label: ioconfig_failed
                                        cam_icp_process_stream_settings(ctx_data, (((&raw mut (cmd_mem_region))) as *mut cam_cmd_mem_regions), ((0 as i32)) != 0);
                                    } // label: send_map_info_failed
                                    cam_icp_mgr_destroy_handle(ctx_data);
                                } // label: create_handle_failed
                            } // label: send_ping_failed
                            cam_icp_mgr_dev_power_collapse(hw_mgr, ctx_data, (0 as i32));
                        } // label: icp_dev_resume_failed
                        if ((core::ptr::read_unaligned(((&raw mut (*(icp_dev_acquire_info)).secure_mode)) as *const u32)) == ((((1 as i32)) as u32))) {
                            if (!(({ let __lp = ((((((&raw mut (*(hw_mgr)).num_secure_contexts)) as *mut u32)).wrapping_offset((hw_dev_type) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0)) {
                                cam_icp_handle_secure_port_config(ctx_data, ((1 as i32)) != 0);
                            }
                        }
                    } // label: secure_check_failed
                } // label: ubwc_cfg_failed
                if (!(((*(hw_mgr)).ctxt_cnt) != 0)) {
                    cam_icp_mgr_icp_power_collapse(hw_mgr, (((((&raw mut (hw_args))) as *mut cam_icp_mgr_hw_args)) as *mut core::ffi::c_void));
                }
            } // label: get_io_buf_failed
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ctx_data)).icp_dev_acquire_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(ctx_data)).icp_dev_acquire_info) as *const core::ffi::c_void)); } });
            (*(ctx_data)).icp_dev_acquire_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_acquire_dev_info_unified);
            (*(ctx_data)).device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
        } // label: acquire_info_failed
        cam_icp_mgr_process_dbg_buf(hw_mgr);
        cam_icp_mgr_put_ctx(hw_mgr, ctx_data);
        mutex_unlock((((((*(hw_mgr)).ctx_mutex).wrapping_offset((ctx_id) as isize))) as *mut mutex));
    } // label: end
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 9181
unsafe extern "C" fn cam_icp_vm_send_msg(mut hw_mgr: *mut cam_icp_hw_mgr, mut dest_vm: u32, mut vmrm_msg_type: u32, mut need_ack: bool) -> i32 {
    return ((22 as i32)).wrapping_neg();
}

// source line 9188
unsafe extern "C" fn cam_icp_mgr_get_hw_caps(mut hw_mgr_priv: *mut core::ffi::c_void, mut hw_caps_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut query_cap: *mut cam_query_cap_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_query_cap_cmd);
    let mut icp_caps: cam_icp_query_cap_cmd = core::mem::zeroed::<cam_icp_query_cap_cmd>();
    '__lbl_end: {
        rc = (0 as i32);
        hw_mgr = ((hw_mgr_priv) as *mut cam_icp_hw_mgr);
        query_cap = ((hw_caps_args) as *mut cam_query_cap_cmd);
        if (((!(!(hw_mgr_priv).is_null()))) || ((!(!(hw_caps_args).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps\0".as_ptr()) as *const u8), (9196 as i32), ((b"Invalid params: %pK %pK\0".as_ptr()) as *const u8), hw_mgr_priv, hw_caps_args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((176u64)) != ((((*(query_cap)).size) as u64))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps\0".as_ptr()) as *const u8), (9204 as i32), ((b"[%s] Input query cap size:%u does not match expected query cap size: %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(query_cap)).size, (176u64));
 };
            return ((14 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        if (copy_from_user((((((&raw mut (icp_caps))) as *mut cam_icp_query_cap_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(query_cap)).caps_handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (176u64))) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps\0".as_ptr()) as *const u8), (9212 as i32), ((b"[%s] copy from_user failed\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = hfi_get_hw_caps((((((&raw mut (icp_caps))) as *mut cam_icp_query_cap_cmd)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps\0".as_ptr()) as *const u8), (9219 as i32), ((b"[%s] Fail to get hfi caps\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            break '__lbl_end;
        }
        ((icp_caps).dev_iommu_handle).non_secure = (*(hw_mgr)).iommu_hdl;
        ((icp_caps).dev_iommu_handle).secure = (*(hw_mgr)).iommu_sec_hdl;
        if (copy_to_user({ (1 as i32);
(((*(query_cap)).caps_handle) as *mut core::ffi::c_void) }, (((((&raw mut (icp_caps))) as *mut cam_icp_query_cap_cmd)) as *const core::ffi::c_void), (176u64))) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps\0".as_ptr()) as *const u8), (9228 as i32), ((b"[%s] copy_to_user failed\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            rc = ((14 as i32)).wrapping_neg();
        }
    } // label: end
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 9236
unsafe extern "C" fn cam_icp_mgr_get_hw_caps_v2(mut hw_mgr_priv: *mut core::ffi::c_void, mut hw_caps_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut dev_info: *mut cam_icp_hw_device_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
    let mut query_cap: *mut cam_query_cap_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_query_cap_cmd);
    let mut query_cmd: cam_icp_query_cap_cmd_v2 = core::mem::zeroed::<cam_icp_query_cap_cmd_v2>();
    let mut supported_hw_dev: u32 = 0 as u32;
    let mut num_supported_device: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut is_ipe_supported: bool = false;
    '__lbl_end: {
        rc = (0 as i32);
        hw_mgr = ((hw_mgr_priv) as *mut cam_icp_hw_mgr);
        query_cap = ((hw_caps_args) as *mut cam_query_cap_cmd);
        num_supported_device = (0 as u32);
        is_ipe_supported = false;
        if (((!(!(hw_mgr_priv).is_null()))) || ((!(!(hw_caps_args).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps_v2\0".as_ptr()) as *const u8), (9249 as i32), ((b"Invalid params: %pK %pK\0".as_ptr()) as *const u8), hw_mgr_priv, hw_caps_args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((360u64)) != ((((*(query_cap)).size) as u64))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps_v2\0".as_ptr()) as *const u8), (9257 as i32), ((b"[%s] Input query cap size:%u does not match expected query cap size: %ud\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(query_cap)).size, (360u64));
 };
            return ((14 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
        if (copy_from_user((((((&raw mut (query_cmd))) as *mut cam_icp_query_cap_cmd_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(query_cap)).caps_handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (360u64))) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps_v2\0".as_ptr()) as *const u8), (9264 as i32), ((b"[%s] copy from user failed\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        core::ptr::write_unaligned(((&raw mut (query_cmd).num_valid_params)) as *mut u32, (0 as u32));
        memset((((((&raw mut (query_cmd).dev_info)) as *mut [cam_icp_device_info; 5])) as *mut core::ffi::c_void), (0 as i32), (280 as u64));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                if (!(({ (((((*(hw_mgr)).hw_cap_mask) as u64)) & ((((1 as u64)) << ((i) as u32)))) }) != 0)) {
                    continue '__kf_loop_1;
                }
                ((*((((&raw mut (query_cmd).dev_info)) as *mut cam_icp_device_info)).wrapping_offset((num_supported_device) as isize))).dev_type = (((6 as i32)) as u32);
                ((*((((&raw mut (query_cmd).dev_info)) as *mut cam_icp_device_info)).wrapping_offset((num_supported_device) as isize))).num_devices = (((1 as i32)) as u32);
                { let __old = num_supported_device; let __nv = (__old).wrapping_add(1); num_supported_device = __nv; __old };
                break '__kf_loop_1;
            }
        }
        if (!((num_supported_device) != 0)) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps_v2\0".as_ptr()) as *const u8), (9284 as i32), ((b"No ICP HW binded to %s\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_2; }
                dev_info = (((((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))) as *mut cam_icp_hw_device_info);
                match (((*(dev_info)).hw_dev_type) as i128) {
                    2 => '__kf_sw_3: {
                        supported_hw_dev = (((2 as i32)) as u32);
                        is_ipe_supported = true;
                        break '__kf_sw_3;
                    },
                    3 => '__kf_sw_3: {
                        supported_hw_dev = (((3 as i32)) as u32);
                        break '__kf_sw_3;
                    },
                    4 => '__kf_sw_3: {
                        supported_hw_dev = (((7 as i32)) as u32);
                        break '__kf_sw_3;
                    },
                    _ => '__kf_sw_3: {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps_v2\0".as_ptr()) as *const u8), (9305 as i32), ((b"[%s] Invalid icp hw type: %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), i);
 };
                        rc = ((57 as i32)).wrapping_neg();
                        break '__lbl_end;
                    },
                }
                if ((num_supported_device) >= ((((5 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps_v2\0".as_ptr()) as *const u8), (9314 as i32), ((b"[%s] number of supported hw devices:%u exceeds maximum number of devices supported by query cap struct: %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), num_supported_device, (5 as i32));
 };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                ((*((((&raw mut (query_cmd).dev_info)) as *mut cam_icp_device_info)).wrapping_offset((num_supported_device) as isize))).dev_type = supported_hw_dev;
                ((*((((&raw mut (query_cmd).dev_info)) as *mut cam_icp_device_info)).wrapping_offset((num_supported_device) as isize))).num_devices = (*(dev_info)).hw_dev_cnt;
                { let __old = num_supported_device; let __nv = (__old).wrapping_add(1); num_supported_device = __nv; __old };
            }
        }
        core::ptr::write_unaligned(((&raw mut (query_cmd).num_dev_info)) as *mut u32, num_supported_device);
        rc = hfi_get_hw_caps_v2((*(hw_mgr)).hfi_handle, (((((&raw mut (query_cmd))) as *mut cam_icp_query_cap_cmd_v2)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps_v2\0".as_ptr()) as *const u8), (9330 as i32), ((b"[%s] Fail to get hfi caps rc:%d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
            break '__lbl_end;
        }
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (query_cmd).dev_iommu_handle)) as *mut cam_iommu_handle)).non_secure)) as *mut i32, (*(hw_mgr)).iommu_hdl);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (query_cmd).dev_iommu_handle)) as *mut cam_iommu_handle)).secure)) as *mut i32, (*(hw_mgr)).iommu_sec_hdl);
        if is_ipe_supported {
            { let __up = ((&raw mut (query_cmd).num_valid_params)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
            { let __up = ((&raw mut (query_cmd).valid_param_mask)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
            (*((((&raw mut (query_cmd).params)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u32);
        }
        if (copy_to_user({ (1 as i32);
(((*(query_cap)).caps_handle) as *mut core::ffi::c_void) }, (((((&raw mut (query_cmd))) as *mut cam_icp_query_cap_cmd_v2)) as *const core::ffi::c_void), (360u64))) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_caps_v2\0".as_ptr()) as *const u8), (9344 as i32), ((b"[%s] copy_to_user failed\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
            rc = ((14 as i32)).wrapping_neg();
        }
    } // label: end
    mutex_unlock((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 9352
unsafe extern "C" fn cam_icp_mgr_free_hw_devs(mut hw_mgr: *mut cam_icp_hw_mgr) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_mgr)).num_dev_info))) { break '__kf_loop_1; }
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).dev_intf) as *const core::ffi::c_void)); } } else { { kvfree(((((*((*(hw_mgr)).dev_info).wrapping_offset((i) as isize))).dev_intf) as *const core::ffi::c_void)); } });
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(hw_mgr)).dev_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(hw_mgr)).dev_info) as *const core::ffi::c_void)); } });
    (*(hw_mgr)).dev_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_device_info);
    (*(hw_mgr)).icp_dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
}

// source line 9364
unsafe extern "C" fn cam_icp_mgr_verify_hw_caps(mut hw_mgr: *mut cam_icp_hw_mgr, mut icp_dev_mask: *mut u32, mut num_icp_dev_mask: u32) -> i32 {
    let mut query: cam_cpas_query_cap = core::mem::zeroed::<cam_cpas_query_cap>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cam_caps: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_cpas_cap_mask: u32 = 0 as u32;
    rc = cam_cpas_get_hw_info((((&raw mut (query).camera_family)) as *mut u32), (((&raw mut (query).camera_version)) as *mut cam_hw_version), (((&raw mut (query).cpas_version)) as *mut cam_hw_version), (((&raw mut (cam_caps))) as *mut *mut u32), (((&raw mut (num_cpas_cap_mask))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_fuse_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_domain_id_caps));
    if (rc) != 0 {
        return rc;
    }
    if ((num_icp_dev_mask) > (num_cpas_cap_mask)) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_verify_hw_caps\0".as_ptr()) as *const u8), (9380 as i32), ((b"[%s] Number of found icp device caps mask %u exceeds cpas cap mask %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), num_icp_dev_mask, num_cpas_cap_mask);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_icp_dev_mask))) { break '__kf_loop_1; }
            if (((((*(icp_dev_mask).wrapping_offset((i) as isize))) & ((*(cam_caps).wrapping_offset((i) as isize))))) != ((*(icp_dev_mask).wrapping_offset((i) as isize)))) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_verify_hw_caps\0".as_ptr()) as *const u8), (9388 as i32), ((b"[%s] Found unsupported HW, cpas caps mask: %u icp device mask: %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(cam_caps).wrapping_offset((i) as isize)), (*(icp_dev_mask).wrapping_offset((i) as isize)));
 };
                return ((19 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 9396
unsafe extern "C" fn cam_icp_mgr_alloc_devs(mut np: *mut device_node, mut hw_mgr: *mut cam_icp_hw_mgr, mut devices: *mut *mut *mut cam_hw_intf, mut hw_dev_cnt: *mut u32) -> i32 {
    let mut alloc_devices: *mut *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_hw_intf);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut icp_hw_type: u32 = 0 as u32;
    let mut num: u32 = 0 as u32;
    let mut num_cpas_mask: u32 = 0 as u32;
    let mut cpas_hw_mask: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut __UNIQUE_ID_x__974: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__975: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__977: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__978: u32 = 0 as u32;
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__980: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__981: u32 = 0 as u32;
    let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__983: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__984: u32 = 0 as u32;
    '__lbl_free_devs: {
        alloc_devices = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_hw_intf);
        num = (0 as u32);
        num_cpas_mask = (0 as u32);
        cpas_hw_mask = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        rc = cam_icp_alloc_processor_devs(np, (((&raw mut (icp_hw_type))) as *mut u32), (((&raw mut (alloc_devices))) as *mut *mut *mut cam_hw_intf), hw_dev_cnt);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_alloc_devs\0".as_ptr()) as *const u8), (9407 as i32), ((b"[%s] proc devices allocation failed rc=%d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
            return rc;
        }
        if (!(({ ((((icp_hw_type) < ((((5 as i32)) as u32)))) as i32) }) != 0)) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_alloc_devs\0".as_ptr()) as *const u8), (9413 as i32), ((b"[%s] Invalid hw dev type: %u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), icp_hw_type);
 };
            rc = ((22 as i32)).wrapping_neg();
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((devices) as *const core::ffi::c_void)); } } else { { kvfree(((devices) as *const core::ffi::c_void)); } });
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((alloc_devices) as *const core::ffi::c_void)); } } else { { kvfree(((alloc_devices) as *const core::ffi::c_void)); } });
            return rc;
        }
        if (((*(hw_dev_cnt).wrapping_offset((icp_hw_type) as isize))) > ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_alloc_devs\0".as_ptr()) as *const u8), (9423 as i32), ((b"Invalid number of ICP device: %u allocated exceeds ICP device supported per hw mgr: %u\0".as_ptr()) as *const u8), (*(hw_dev_cnt).wrapping_offset((icp_hw_type) as isize)), (1 as i32));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_free_devs;
        }
        (*(devices).wrapping_offset((icp_hw_type) as isize)) = alloc_devices;
        { let __lp = ((&raw mut (*(hw_mgr)).hw_cap_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((icp_hw_type) as u32))) as u32))); *__lp = __nv; __nv };
        num_cpas_mask = { let mut __UNIQUE_ID_x__974: u32 = num_cpas_mask;
let mut __UNIQUE_ID_y__975: u32 = (((1 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__974) > (__UNIQUE_ID_y__975)) { __UNIQUE_ID_x__974 } else { __UNIQUE_ID_y__975 }) };
        { let __lp = ((((((&raw mut (cpas_hw_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((*((((&raw mut (icp_cpas_mask))) as *mut u32)).wrapping_offset(((*(hw_mgr)).hw_mgr_id) as isize)))); *__lp = __nv; __nv };
        rc = of_property_read_u32(((np) as *const device_node), ((b"num-ipe\0".as_ptr()) as *const u8), (((&raw mut (num))) as *mut u32));
        if (!((rc) != 0)) {
            alloc_devices = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((num) as u64)).wrapping_mul((8u64))), (3264 as u32), ((b"cam_icp_mgr_alloc_devs\0".as_ptr()) as *const u8), (9435 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((num) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((num) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(((num) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(((num) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut *mut cam_hw_intf);
            if (!(!(alloc_devices).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_alloc_devs\0".as_ptr()) as *const u8), (9438 as i32), ((b"[%s] ipe device allocation failed\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                break '__lbl_free_devs;
            }
            (*(hw_dev_cnt).wrapping_offset(((2 as i32)) as isize)) = num;
            (*(devices).wrapping_offset(((2 as i32)) as isize)) = alloc_devices;
            { let __lp = ((&raw mut (*(hw_mgr)).hw_cap_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
            num_cpas_mask = { let mut __UNIQUE_ID_x__977: u32 = num_cpas_mask;
let mut __UNIQUE_ID_y__978: u32 = (((1 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__977) > (__UNIQUE_ID_y__978)) { __UNIQUE_ID_x__977 } else { __UNIQUE_ID_y__978 }) };
            { let __lp = ((((((&raw mut (cpas_hw_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2048 as i32)) as u32))); *__lp = __nv; __nv };
        }
        rc = of_property_read_u32(((np) as *const device_node), ((b"num-bps\0".as_ptr()) as *const u8), (((&raw mut (num))) as *mut u32));
        if (!((rc) != 0)) {
            alloc_devices = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((num) as u64)).wrapping_mul((8u64))), (3264 as u32), ((b"cam_icp_mgr_alloc_devs\0".as_ptr()) as *const u8), (9451 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof(((((num) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof(((((num) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } }) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kvmalloc_array_node_noprof(((num) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kvmalloc_array_node_noprof(((num) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } } })) as *mut *mut cam_hw_intf);
            if (!(!(alloc_devices).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_alloc_devs\0".as_ptr()) as *const u8), (9454 as i32), ((b"[%s] bps device allocation failed\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                break '__lbl_free_devs;
            }
            (*(hw_dev_cnt).wrapping_offset(((3 as i32)) as isize)) = num;
            (*(devices).wrapping_offset(((3 as i32)) as isize)) = alloc_devices;
            { let __lp = ((&raw mut (*(hw_mgr)).hw_cap_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u32))); *__lp = __nv; __nv };
            num_cpas_mask = { let mut __UNIQUE_ID_x__980: u32 = num_cpas_mask;
let mut __UNIQUE_ID_y__981: u32 = (((1 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__980) > (__UNIQUE_ID_y__981)) { __UNIQUE_ID_x__980 } else { __UNIQUE_ID_y__981 }) };
            { let __lp = ((((((&raw mut (cpas_hw_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u32))); *__lp = __nv; __nv };
        }
        rc = of_property_read_u32(((np) as *const device_node), ((b"num-ofe\0".as_ptr()) as *const u8), (((&raw mut (num))) as *mut u32));
        if (!((rc) != 0)) {
            alloc_devices = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((num) as u64)).wrapping_mul((8u64))), (3264 as u32), ((b"cam_icp_mgr_alloc_devs\0".as_ptr()) as *const u8), (9467 as i32)) } else { { { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = __kvmalloc_node_noprof(((((num) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__7 = __kvmalloc_node_noprof(((((num) as u64)).wrapping_mul((8u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__7 } } }) } else { { { let mut _res__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__10: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__9 = _kvmalloc_array_node_noprof(((num) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__9 = _kvmalloc_array_node_noprof(((num) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__9 } } })) as *mut *mut cam_hw_intf);
            if (!(!(alloc_devices).is_null())) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_alloc_devs\0".as_ptr()) as *const u8), (9470 as i32), ((b"[%s] OFE device allocation failed\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                break '__lbl_free_devs;
            }
            (*(hw_dev_cnt).wrapping_offset(((4 as i32)) as isize)) = num;
            (*(devices).wrapping_offset(((4 as i32)) as isize)) = alloc_devices;
            { let __lp = ((&raw mut (*(hw_mgr)).hw_cap_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as u64)) as u32))); *__lp = __nv; __nv };
            num_cpas_mask = { let mut __UNIQUE_ID_x__983: u32 = num_cpas_mask;
let mut __UNIQUE_ID_y__984: u32 = (((2 as i32)) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__983) > (__UNIQUE_ID_y__984)) { __UNIQUE_ID_x__983 } else { __UNIQUE_ID_y__984 }) };
            { let __lp = ((((((&raw mut (cpas_hw_mask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
        }
        rc = cam_icp_mgr_verify_hw_caps(hw_mgr, (((&raw mut (cpas_hw_mask))) as *mut u32), num_cpas_mask);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_alloc_devs\0".as_ptr()) as *const u8), (9483 as i32), ((b"CPAS ICP HW capability verification fails rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_free_devs;
        }
        (*(hw_mgr)).dev_pc_flag = of_property_read_bool(((np) as *const device_node), ((b"ipe_bps_pc_en\0".as_ptr()) as *const u8));
        (*(hw_mgr)).icp_pc_flag = of_property_read_bool(((np) as *const device_node), ((b"icp_pc_en\0".as_ptr()) as *const u8));
        (*(hw_mgr)).icp_use_pil = of_property_read_bool(((np) as *const device_node), ((b"icp_use_pil\0".as_ptr()) as *const u8));
        (*(hw_mgr)).synx_signaling_en = of_property_read_bool(((np) as *const device_node), ((b"synx_signaling_en\0".as_ptr()) as *const u8));
        (*(hw_mgr)).fw_based_sys_caching = cam_cpas_is_fw_based_sys_caching_supported();
        return (0 as i32);
    } // label: free_devs
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((alloc_devices) as *const core::ffi::c_void)); } } else { { kvfree(((alloc_devices) as *const core::ffi::c_void)); } });
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(devices).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*(devices).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
        }
    }
    return rc;
    0 as i32
}

// source line 9503
unsafe extern "C" fn cam_icp_hw_dev_type_to_name(mut hw_dev_type: u32) -> *mut u8 {
    match ((hw_dev_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"ICP_V1\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"ICP_V2\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"IPE\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"BPS\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"OFE\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid hw dev type\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 9521
unsafe extern "C" fn cam_icp_mgr_set_up_dev_info(mut hw_mgr: *mut cam_icp_hw_mgr, mut devices: *mut *mut *mut cam_hw_intf, mut hw_dev_cnt: *mut u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    (*(hw_mgr)).icp_dev_intf = (if !((*(devices).wrapping_offset(((0 as i32)) as isize))).is_null() { (*((*(devices).wrapping_offset(((0 as i32)) as isize))).wrapping_offset(((0 as i32)) as isize)) } else { (*((*(devices).wrapping_offset(((1 as i32)) as isize))).wrapping_offset(((0 as i32)) as isize)) });
    if (!(!((*(hw_mgr)).icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_set_up_dev_info\0".as_ptr()) as *const u8), (9529 as i32), ((b"[%s] Invalid ICP dev interface is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (2 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            if (((*(hw_dev_cnt).wrapping_offset((i) as isize))) > ((0 as u32))) {
                { let __lp = ((&raw mut (*(hw_mgr)).num_dev_info)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    (*(hw_mgr)).dev_info = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(hw_mgr)).num_dev_info) as u64)).wrapping_mul((584u64))), (3264 as u32), ((b"cam_icp_mgr_set_up_dev_info\0".as_ptr()) as *const u8), (9540 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((((*(hw_mgr)).num_dev_info) as u64)).wrapping_mul((584u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((((*(hw_mgr)).num_dev_info) as u64)).wrapping_mul((584u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof((((*(hw_mgr)).num_dev_info) as u64), (584u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof((((*(hw_mgr)).num_dev_info) as u64), (584u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut cam_icp_hw_device_info);
    if (!(!((*(hw_mgr)).dev_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        { { let __v: i32 = (2 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_2; }
            if (((*(hw_dev_cnt).wrapping_offset((i) as isize))) > ((0 as u32))) {
                (*((((&raw mut (*(hw_mgr)).dev_info_idx)) as *mut i8)).wrapping_offset((i) as isize)) = ((j) as i8);
                ((*((*(hw_mgr)).dev_info).wrapping_offset((j) as isize))).dev_intf = (*(devices).wrapping_offset((i) as isize));
                ((*((*(hw_mgr)).dev_info).wrapping_offset((j) as isize))).dev_name = cam_icp_hw_dev_type_to_name(((i) as u32));
                ((*((*(hw_mgr)).dev_info).wrapping_offset((j) as isize))).hw_dev_type = ((i) as u32);
                ((*((*(hw_mgr)).dev_info).wrapping_offset((j) as isize))).hw_dev_cnt = (*(hw_dev_cnt).wrapping_offset((i) as isize));
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            } else {
                (*((((&raw mut (*(hw_mgr)).dev_info_idx)) as *mut i8)).wrapping_offset((i) as isize)) = ((((1 as i32)).wrapping_neg()) as i8);
            }
        }
    }
    return (0 as i32);
}

// source line 9560
unsafe extern "C" fn cam_icp_mgr_init_devs(mut np: *mut device_node, mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut num_hw: i32 = 0 as i32;
    let mut devices: [*mut *mut cam_hw_intf; 5] = core::mem::zeroed::<[*mut *mut cam_hw_intf; 5]>();
    let mut hw_dev_cnt: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut iface: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut dev_intf_data: *mut cam_icp_hw_intf_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_intf_data);
    '__lbl_free_devices: {
        devices = { let mut __init: [*mut *mut cam_hw_intf; 5] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_hw_intf);
__init };
        hw_dev_cnt = { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        rc = cam_icp_mgr_alloc_devs(np, hw_mgr, (((&raw mut (devices))) as *mut *mut *mut cam_hw_intf), (((&raw mut (hw_dev_cnt))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_init_devs\0".as_ptr()) as *const u8), (9569 as i32), ((b"[%s] devices allocation failed rc=%d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
            return rc;
        }
        count = of_property_count_strings(((np) as *const device_node), ((b"compat-hw-name\0".as_ptr()) as *const u8));
        if ((count) < ((0 as i32))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_init_devs\0".as_ptr()) as *const u8), (9576 as i32), ((b"[%s] Invalid compat-hw-name count=%d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), count);
 };
            rc = count;
            break '__lbl_free_devices;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                rc = of_property_read_string_index(((np) as *const device_node), ((b"compat-hw-name\0".as_ptr()) as *const u8), i, (((&raw mut (name))) as *mut *const u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_init_devs\0".as_ptr()) as *const u8), (9593 as i32), ((b"[%s] unable to get property name: idx=%d rc=%d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), i, rc);
 };
                    break '__lbl_free_devices;
                }
                node = of_find_node_by_name((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), name);
                if (!(!(node).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_init_devs\0".as_ptr()) as *const u8), (9600 as i32), ((b"[%s] missing node %s\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), name);
 };
                    rc = ((19 as i32)).wrapping_neg();
                    break '__lbl_free_devices;
                }
                pdev = of_find_device_by_node(node);
                of_node_put(node);
                if (!(!(pdev).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_init_devs\0".as_ptr()) as *const u8), (9610 as i32), ((b"[%s] platform device not found for %s\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), name);
 };
                    rc = ((19 as i32)).wrapping_neg();
                    break '__lbl_free_devices;
                }
                dev_intf_data = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_icp_hw_intf_data);
                if (!(!(dev_intf_data).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_init_devs\0".as_ptr()) as *const u8), (9618 as i32), ((b"[%s] invalid drvdata in ICP related devices\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_devices;
                }
                iface = (*(dev_intf_data)).hw_intf;
                if (((!(!(iface).is_null()))) || ((!((((*(iface)).hw_ops).process_cmd).is_some())))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_init_devs\0".as_ptr()) as *const u8), (9628 as i32), ((b"[%s] invalid interface: iface=%pK process_cmd=%pK\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), iface, (if !(iface).is_null() { ((*(iface)).hw_ops).process_cmd } else { (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void, u32) -> i32>::None) }));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_devices;
                }
                if (!(({ (((((*(iface)).hw_type) < ((((5 as i32)) as u32)))) as i32) }) != 0)) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_init_devs\0".as_ptr()) as *const u8), (9636 as i32), ((b"[%s] Invalid HW type:%u\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(iface)).hw_type);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_devices;
                }
                num_hw = (((((*(iface)).hw_idx).wrapping_add((((1 as i32)) as u32)))) as i32);
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (num_hw))) { break '__kf_loop_2; }
                        if (!(!((*((*((((&raw mut (devices))) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((*(iface)).hw_type) as isize))).wrapping_offset((j) as isize))).is_null())) {
                            (*((*((((&raw mut (devices))) as *mut *mut *mut cam_hw_intf)).wrapping_offset(((*(iface)).hw_type) as isize))).wrapping_offset((j) as isize)) = iface;
                            break '__kf_loop_2;
                        }
                    }
                }
                if (((((*(hw_mgr)).num_pid).wrapping_add((*(dev_intf_data)).num_pid))) > ((((10 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_init_devs\0".as_ptr()) as *const u8), (9653 as i32), ((b"Num of PIDs may go beyond the threshold, current num_pid: %d, num_pid in the dev: %d, threshold: %d\0".as_ptr()) as *const u8), (*(hw_mgr)).num_pid, (*(dev_intf_data)).num_pid, (10 as i32));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_devices;
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(dev_intf_data)).num_pid))) { break '__kf_loop_3; }
                        (*((((&raw mut (*(hw_mgr)).pid)) as *mut u32)).wrapping_offset(((*(hw_mgr)).num_pid) as isize)) = (*((*(dev_intf_data)).pid).wrapping_offset((j) as isize));
                        { let __lp = ((&raw mut (*(hw_mgr)).num_pid)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
            }
        }
        rc = cam_icp_mgr_set_up_dev_info(hw_mgr, (((&raw mut (devices))) as *mut *mut *mut cam_hw_intf), (((&raw mut (hw_dev_cnt))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_init_devs\0".as_ptr()) as *const u8), (9666 as i32), ((b"Failed to set up hw device info rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_free_devices;
        }
        return (0 as i32);
    } // label: free_devices
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_4; }
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((((&raw mut (devices))) as *mut *mut *mut cam_hw_intf)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((((&raw mut (devices))) as *mut *mut *mut cam_hw_intf)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
        }
    }
    return rc;
    0 as i32
}

// source line 9679
unsafe extern "C" fn cam_req_mgr_process_workq_icp_command_queue(mut w: *mut work_struct) {
    cam_req_mgr_process_workq(w);
}

// source line 9684
unsafe extern "C" fn cam_req_mgr_process_workq_icp_message_queue(mut w: *mut work_struct) {
    cam_req_mgr_process_workq(w);
}

// source line 9689
unsafe extern "C" fn cam_req_mgr_process_workq_icp_timer_queue(mut w: *mut work_struct) {
    cam_req_mgr_process_workq(w);
}

// source line 9694
unsafe extern "C" fn cam_icp_mgr_create_wq(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut q_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_cmd_work_failed: {
        '__lbl_msg_work_failed: {
            '__lbl_timer_work_failed: {
                '__lbl_cmd_work_data_failed: {
                    '__lbl_msg_work_data_failed: {
                        '__lbl_timer_work_data_failed: {
                            scnprintf((((&raw mut (q_name))) as *mut u8), (32u64), ((b"%s_command_queue\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
                            rc = cam_req_mgr_workq_create(((b"icp_command_queue\0".as_ptr()) as *mut u8), (100 as i32), (((&raw mut (*(hw_mgr)).cmd_work)) as *mut *mut cam_req_mgr_core_workq), (0 as u32), (0 as i32), Some(cam_req_mgr_process_workq_icp_command_queue));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_create_wq\0".as_ptr()) as *const u8), (9705 as i32), ((b"[%s] unable to create a command worker for %s\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (((&raw mut (q_name))) as *mut u8));
 };
                                break '__lbl_cmd_work_failed;
                            }
                            scnprintf((((&raw mut (q_name))) as *mut u8), (32u64), ((b"%s_message_queue\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
                            rc = cam_req_mgr_workq_create((((&raw mut (q_name))) as *mut u8), (100 as i32), (((&raw mut (*(hw_mgr)).msg_work)) as *mut *mut cam_req_mgr_core_workq), (((1 as i32)) as u32), (0 as i32), Some(cam_req_mgr_process_workq_icp_message_queue));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_create_wq\0".as_ptr()) as *const u8), (9715 as i32), ((b"[%s] unable to create a message worker for %s\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (((&raw mut (q_name))) as *mut u8));
 };
                                break '__lbl_msg_work_failed;
                            }
                            scnprintf((((&raw mut (q_name))) as *mut u8), (32u64), ((b"%s_timer_queue\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
                            rc = cam_req_mgr_workq_create((((&raw mut (q_name))) as *mut u8), (100 as i32), (((&raw mut (*(hw_mgr)).timer_work)) as *mut *mut cam_req_mgr_core_workq), (((1 as i32)) as u32), (0 as i32), Some(cam_req_mgr_process_workq_icp_timer_queue));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_create_wq\0".as_ptr()) as *const u8), (9725 as i32), ((b"[%s] unable to create a timer worker for %s\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (((&raw mut (q_name))) as *mut u8));
 };
                                break '__lbl_timer_work_failed;
                            }
                            (*(hw_mgr)).cmd_work_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((2400 as u64), (3264 as u32), ((b"cam_icp_mgr_create_wq\0".as_ptr()) as *const u8), (9730 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((2400 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((2400 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut hfi_cmd_work_data);
                            if (!(!((*(hw_mgr)).cmd_work_data).is_null())) {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_create_wq\0".as_ptr()) as *const u8), (9733 as i32), ((b"[%s] Mem reservation fail for cmd_work_data\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                                break '__lbl_cmd_work_data_failed;
                            }
                            (*(hw_mgr)).msg_work_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((2400 as u64), (3264 as u32), ((b"cam_icp_mgr_create_wq\0".as_ptr()) as *const u8), (9737 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((2400 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((2400 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut hfi_msg_work_data);
                            if (!(!((*(hw_mgr)).msg_work_data).is_null())) {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_create_wq\0".as_ptr()) as *const u8), (9740 as i32), ((b"[%s] Mem reservation fail for msg_work_data\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                                break '__lbl_msg_work_data_failed;
                            }
                            (*(hw_mgr)).timer_work_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((2400 as u64), (3264 as u32), ((b"cam_icp_mgr_create_wq\0".as_ptr()) as *const u8), (9745 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((2400 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((2400 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut hfi_msg_work_data);
                            if (!(!((*(hw_mgr)).timer_work_data).is_null())) {
                                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_create_wq\0".as_ptr()) as *const u8), (9748 as i32), ((b"[%s] Mem reservation fail for timer_work_data\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                                break '__lbl_timer_work_data_failed;
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((100 as i32)))) { break '__kf_loop_1; }
                                    ((*(((*((*(hw_mgr)).msg_work)).task).pool).wrapping_offset((i) as isize))).payload = (((((((*(hw_mgr)).msg_work_data).wrapping_offset((i) as isize))) as *mut hfi_msg_work_data)) as *mut core::ffi::c_void);
                                }
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((100 as i32)))) { break '__kf_loop_2; }
                                    ((*(((*((*(hw_mgr)).cmd_work)).task).pool).wrapping_offset((i) as isize))).payload = (((((((*(hw_mgr)).cmd_work_data).wrapping_offset((i) as isize))) as *mut hfi_cmd_work_data)) as *mut core::ffi::c_void);
                                }
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((100 as i32)))) { break '__kf_loop_3; }
                                    ((*(((*((*(hw_mgr)).timer_work)).task).pool).wrapping_offset((i) as isize))).payload = (((((((*(hw_mgr)).timer_work_data).wrapping_offset((i) as isize))) as *mut hfi_msg_work_data)) as *mut core::ffi::c_void);
                                }
                            }
                            return (0 as i32);
                        } // label: timer_work_data_failed
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(hw_mgr)).msg_work_data) as *const core::ffi::c_void)); } } else { { kvfree((((*(hw_mgr)).msg_work_data) as *const core::ffi::c_void)); } });
                    } // label: msg_work_data_failed
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(hw_mgr)).cmd_work_data) as *const core::ffi::c_void)); } } else { { kvfree((((*(hw_mgr)).cmd_work_data) as *const core::ffi::c_void)); } });
                } // label: cmd_work_data_failed
                cam_req_mgr_workq_destroy((((&raw mut (*(hw_mgr)).timer_work)) as *mut *mut cam_req_mgr_core_workq));
            } // label: timer_work_failed
            cam_req_mgr_workq_destroy((((&raw mut (*(hw_mgr)).msg_work)) as *mut *mut cam_req_mgr_core_workq));
        } // label: msg_work_failed
        cam_req_mgr_workq_destroy((((&raw mut (*(hw_mgr)).cmd_work)) as *mut *mut cam_req_mgr_core_workq));
    } // label: cmd_work_failed
    return rc;
    0 as i32
}

// source line 9779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_mgr_destroy_wq(mut hw_mgr: *mut cam_icp_hw_mgr) {
    cam_req_mgr_workq_destroy((((&raw mut (*(hw_mgr)).timer_work)) as *mut *mut cam_req_mgr_core_workq));
    cam_req_mgr_workq_destroy((((&raw mut (*(hw_mgr)).msg_work)) as *mut *mut cam_req_mgr_core_workq));
    cam_req_mgr_workq_destroy((((&raw mut (*(hw_mgr)).cmd_work)) as *mut *mut cam_req_mgr_core_workq));
}

// source line 9786
unsafe extern "C" fn cam_icp_mgr_dump_pf_data(mut hw_mgr: *mut cam_icp_hw_mgr, mut pf_cmd_args: *mut cam_hw_cmd_pf_args) {
    let mut packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut pf_args: *mut cam_hw_dump_pf_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_dump_pf_args);
    let mut req_pf: *mut cam_ctx_request = (((*((*(pf_cmd_args)).pf_req_info)).req) as *mut cam_ctx_request);
    packet = (((*(req_pf)).packet) as *mut cam_packet);
    pf_args = (*(pf_cmd_args)).pf_args;
    cam_packet_util_dump_io_bufs(packet, (*(hw_mgr)).iommu_hdl, (*(hw_mgr)).iommu_sec_hdl, pf_args, ((0 as i32)) != 0);
    cam_packet_util_dump_patch_info(packet, (*(hw_mgr)).iommu_hdl, (*(hw_mgr)).iommu_sec_hdl, pf_args);
}

// source line 9810
unsafe extern "C" fn cam_icp_mgr_cmd(mut hw_mgr_priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw_cmd_args: *mut cam_hw_cmd_args = ((cmd_args) as *mut cam_hw_cmd_args);
    let mut hw_mgr: *mut cam_icp_hw_mgr = ((hw_mgr_priv) as *mut cam_icp_hw_mgr);
    if (((!(!(hw_mgr_priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_cmd\0".as_ptr()) as *const u8), (9817 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(hw_cmd_args)).cmd_type) as i128) {
        1 => '__kf_sw_1: {
            {
                let mut pf_cmd_args: *mut cam_hw_cmd_pf_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_cmd_pf_args);
                let mut i: i32 = 0 as i32;
                pf_cmd_args = ((*(hw_cmd_args)).u).pf_cmd_args;
                (*((*(pf_cmd_args)).pf_args)).pf_pid_found_status = (((1 as i32)) as u32);
                if (*((*(pf_cmd_args)).pf_args)).check_pid {
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(hw_mgr)).num_pid))) { break '__kf_loop_2; }
                            if (((*((*((*(pf_cmd_args)).pf_args)).pf_smmu_info)).pid) == ((*((((&raw mut (*(hw_mgr)).pid)) as *mut u32)).wrapping_offset((i) as isize)))) {
                                (*((*(pf_cmd_args)).pf_args)).pf_pid_found_status = (((2 as i32)) as u32);
                                break '__kf_loop_2;
                            }
                        }
                    }
                    break '__kf_sw_1;
                }
                cam_icp_mgr_dump_pf_data(hw_mgr, pf_cmd_args);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_cmd\0".as_ptr()) as *const u8), (9848 as i32), ((b"[%s] Invalid cmd\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        },
    }
    return rc;
}

// source line 9854
unsafe extern "C" fn cam_icp_mgr_inject_evt(mut hw_mgr_priv: *mut core::ffi::c_void, mut evt_args: *mut core::ffi::c_void) {
    let mut ctx_data: *mut cam_icp_hw_ctx_data = ((hw_mgr_priv) as *mut cam_icp_hw_ctx_data);
    let mut evt_params: *mut cam_hw_inject_evt_param = ((evt_args) as *mut cam_hw_inject_evt_param);
    if (((!(!(ctx_data).is_null()))) || ((!(!(evt_params).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_inject_evt\0".as_ptr()) as *const u8), (9861 as i32), ((b"Invalid params ctx data %s event params %s\0".as_ptr()) as *const u8), (if !(ctx_data).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(evt_params).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return;
    }
    memcpy((((((&raw mut (*(ctx_data)).evt_inject_params)) as *mut cam_hw_inject_evt_param)) as *mut core::ffi::c_void), ((evt_params) as *const core::ffi::c_void), (32u64));
    ((*(ctx_data)).evt_inject_params).is_valid = ((1 as i32)) != 0;
}

// source line 9870
unsafe extern "C" fn cam_icp_mgr_register_hfi_client(mut hw_mgr: *mut cam_icp_hw_mgr) -> i32 {
    let mut icp_dev_intf: *mut cam_hw_intf = (*(hw_mgr)).icp_dev_intf;
    let mut hfi_handle: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    if (!(!(icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_register_hfi_client\0".as_ptr()) as *const u8), (9879 as i32), ((b"[%s] ICP device interface is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(hw_mgr)).hfi_handle = (2 as i32);
    rc = cam_hfi_register((((&raw mut (*(hw_mgr)).hfi_handle)) as *mut i32), (((((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8)) as *const u8));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_register_hfi_client\0".as_ptr()) as *const u8), (9887 as i32), ((b"[%s] Fail to register hw mgr as hfi client rc=%d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
        return rc;
    }
    hfi_handle = (*(hw_mgr)).hfi_handle;
    rc = ((((*(icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((16 as i32)) as u32), (((((&raw mut (hfi_handle))) as *mut i32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_register_hfi_client\0".as_ptr()) as *const u8), (9896 as i32), ((b"[%s] Fail to share hfi handle to ICP core rc=%d hfi hdl: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc, hfi_handle);
 };
        cam_hfi_unregister((((&raw mut (*(hw_mgr)).hfi_handle)) as *mut i32));
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_mgr_register_hfi_client\0".as_ptr()) as *const u8), (9902 as i32), ((b"[%s] successfully registered as hfi client with handle: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), hfi_handle);
 };
}
 };
    return (0 as i32);
}

// source line 9907
unsafe extern "C" fn cam_icp_mgr_unregister_hfi_client(mut hw_mgr: *mut cam_icp_hw_mgr) {
    let mut icp_dev_intf: *mut cam_hw_intf = (*(hw_mgr)).icp_dev_intf;
    let mut rc: i32 = cam_hfi_unregister((((&raw mut (*(hw_mgr)).hfi_handle)) as *mut i32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_unregister_hfi_client\0".as_ptr()) as *const u8), (9915 as i32), ((b"[%s] Failed to unregister hfi client hdl: %d rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (*(hw_mgr)).hfi_handle, rc);
 };
        return;
    }
    if (!(!(icp_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_unregister_hfi_client\0".as_ptr()) as *const u8), (9920 as i32), ((b"[%s] ICP dev intf is NULL\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
        return;
    }
    ((((*(icp_dev_intf)).hw_ops).process_cmd).unwrap_unchecked())((*(icp_dev_intf)).hw_priv, (((16 as i32)) as u32), (((((&raw mut (*(hw_mgr)).hfi_handle)) as *mut i32)) as *mut core::ffi::c_void), (((4u64)) as u32));
}

// source line 9928
unsafe extern "C" fn cam_icp_mgr_get_hw_mgr_name(mut device_idx: u32, mut hw_mgr_name: *mut u8) -> i32 {
    if (!(!(hw_mgr_name).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_mgr_get_hw_mgr_name\0".as_ptr()) as *const u8), (9931 as i32), ((b"Invalid output parameter hw mgr id NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (device_idx) != 0 {
        scnprintf(hw_mgr_name, (((32 as i32)) as u64), ((b"icp%u\0".as_ptr()) as *const u8), device_idx);
    } else {
        sized_strscpy(hw_mgr_name, ((b"icp\0".as_ptr()) as *const u8), (((32 as i32)) as u64));
    }
    return (0 as i32);
}

// source line 9943
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_hw_mgr_init(mut of_node: *mut device_node, mut hw_mgr_hdl: *mut u64, mut iommu_hdl: *mut i32, mut mini_dump_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)>, mut device_idx: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut hw_mgr_intf: *mut cam_hw_mgr_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_mgr_intf);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_free_hw_mgr: {
        '__lbl_destroy_mutex: {
            '__lbl_icp_get_hdl_failed: {
                '__lbl_secure_hdl_failed: {
                    '__lbl_icp_wq_create_failed: {
                        '__lbl_icp_debugfs_create_failed: {
                            '__lbl_icp_hfi_register_failed: {
                                '__lbl_icp_get_svs_clk_failed: {
                                    rc = (0 as i32);
                                    hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
                                    hw_mgr_intf = ((hw_mgr_hdl) as *mut cam_hw_mgr_intf);
                                    if (((!(!(of_node).is_null()))) || ((!(!(hw_mgr_intf).is_null())))) {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (9956 as i32), ((b"Invalid args of_node %pK hw_mgr %pK\0".as_ptr()) as *const u8), of_node, hw_mgr_intf);
 };
                                        return ((22 as i32)).wrapping_neg();
                                    }
                                    if !((*((((&raw mut (g_icp_hw_mgr))) as *mut *mut cam_icp_hw_mgr)).wrapping_offset((device_idx) as isize))).is_null() {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (9961 as i32), ((b"HW mgr for device idx: %u already initialized\0".as_ptr()) as *const u8), device_idx);
 };
                                        return ((1 as i32)).wrapping_neg();
                                    }
                                    memset(((hw_mgr_intf) as *mut core::ffi::c_void), (0 as i32), (168u64));
                                    hw_mgr = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3728u64), (3264 as u32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (9967 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((3728u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((3728u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_hw_mgr);
                                    if (!(!(hw_mgr).is_null())) {
                                        return ((12 as i32)).wrapping_neg();
                                    }
                                    INIT_LIST_HEAD((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head));
                                    (*(hw_mgr)).ctx_mutex = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((1296 as u64), (3264 as u32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (9974 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((1296 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((1296 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut mutex);
                                    if (!(!((*(hw_mgr)).ctx_mutex).is_null())) {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (9976 as i32), ((b"Failed at allocating memory for mutex of each ctx\0".as_ptr()) as *const u8));
 };
                                        return ((12 as i32)).wrapping_neg();
                                    }
                                    {
                                        i = (0 as i32);
                                        let mut __kf_first_1: bool = true;
                                        '__kf_loop_1: loop {
                                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                            if !(((i) < ((54 as i32)))) { break '__kf_loop_1; }
                                            __mutex_init((((((*(hw_mgr)).ctx_mutex).wrapping_offset((i) as isize))) as *mut mutex), ((b"&hw_mgr->ctx_mutex[i]\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                        }
                                    }
                                    (*(hw_mgr)).hw_mgr_id = ((device_idx) as u32);
                                    rc = cam_icp_mgr_get_hw_mgr_name(((device_idx) as u32), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (9988 as i32), ((b"Fail to get hw mgr name rc: %d for icp dev[%u]\0".as_ptr()) as *const u8), rc, device_idx);
 };
                                        break '__lbl_free_hw_mgr;
                                    }
                                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (9993 as i32), ((b"Initailize hw mgr[%u] with name: %s\0".as_ptr()) as *const u8), device_idx, (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
                                    (*(hw_mgr_intf)).hw_mgr_priv = ((hw_mgr) as *mut core::ffi::c_void);
                                    (*(hw_mgr_intf)).hw_get_caps = Some(cam_icp_mgr_get_hw_caps);
                                    (*(hw_mgr_intf)).hw_get_caps_v2 = Some(cam_icp_mgr_get_hw_caps_v2);
                                    (*(hw_mgr_intf)).hw_acquire = Some(cam_icp_mgr_acquire_hw);
                                    (*(hw_mgr_intf)).hw_release = Some(cam_icp_mgr_release_hw);
                                    (*(hw_mgr_intf)).hw_prepare_update = Some(cam_icp_mgr_prepare_hw_update);
                                    (*(hw_mgr_intf)).hw_config_stream_settings = Some(cam_icp_mgr_config_stream_settings);
                                    (*(hw_mgr_intf)).hw_config = Some(cam_icp_mgr_config_hw);
                                    (*(hw_mgr_intf)).hw_open = Some(cam_icp_mgr_hw_open_u);
                                    (*(hw_mgr_intf)).hw_close = Some(cam_icp_mgr_hw_close_u);
                                    (*(hw_mgr_intf)).hw_flush = Some(cam_icp_mgr_hw_flush);
                                    (*(hw_mgr_intf)).hw_cmd = Some(cam_icp_mgr_cmd);
                                    (*(hw_mgr_intf)).hw_dump = Some(cam_icp_mgr_hw_dump);
                                    (*(hw_mgr_intf)).hw_inject_evt = Some(cam_icp_mgr_inject_evt);
                                    (*(hw_mgr)).secure_mode = (0 as u32);
                                    (*(hw_mgr)).mini_dump_cb = mini_dump_cb;
                                    (*(hw_mgr_intf)).synx_trigger = Some(cam_icp_mgr_service_synx_test_cmds);
                                    (*(hw_mgr)).hfi_init_done = ((0 as i32)) != 0;
                                    {
                                        __mutex_init((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex), ((b"&hw_mgr->hw_mgr_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
                                    }
                                    {
                                        spinlock_check((((&raw mut (*(hw_mgr)).hw_mgr_lock)) as *mut spinlock));
                                        (*((((&raw mut (*(hw_mgr)).hw_mgr_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                                    }
                                    atomic_set((((&raw mut (*(hw_mgr)).frame_in_process)) as *mut atomic_t), (0 as i32));
                                    (*(hw_mgr)).frame_in_process_ctx_id = ((1 as i32)).wrapping_neg();
                                    rc = cam_icp_mgr_init_devs(of_node, hw_mgr);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (10037 as i32), ((b"[%s] cam_icp_mgr_init_devs fail: rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                        break '__lbl_destroy_mutex;
                                    }
                                    rc = cam_smmu_get_handle((((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (((&raw mut (*(hw_mgr)).iommu_hdl)) as *mut i32));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (10044 as i32), ((b"[%s] get mmu handle failed: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                        break '__lbl_icp_get_hdl_failed;
                                    }
                                    rc = cam_smmu_get_handle(((b"cam-secure\0".as_ptr()) as *mut u8), (((&raw mut (*(hw_mgr)).iommu_sec_hdl)) as *mut i32));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (10051 as i32), ((b"[%s] get secure mmu handle failed: %d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                        break '__lbl_secure_hdl_failed;
                                    }
                                    rc = cam_icp_mgr_create_wq(hw_mgr);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (10058 as i32), ((b"[%s] cam_icp_mgr_create_wq fail: rc=%d\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), rc);
 };
                                        break '__lbl_icp_wq_create_failed;
                                    }
                                    rc = cam_icp_hw_mgr_create_debugfs_entry(hw_mgr);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (10065 as i32), ((b"[%s] Fail to create debugfs entry\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                                        break '__lbl_icp_debugfs_create_failed;
                                    }
                                    if !(iommu_hdl).is_null() {
                                        (*(iommu_hdl)) = (*(hw_mgr)).iommu_hdl;
                                    }
                                    rc = cam_icp_mgr_register_hfi_client(hw_mgr);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (10075 as i32), ((b"[%s] Fail to register hw mgr as hfi handle\0".as_ptr()) as *const u8), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
                                        break '__lbl_icp_hfi_register_failed;
                                    }
                                    init_completion((((&raw mut (*(hw_mgr)).icp_complete)) as *mut completion));
                                    cam_common_register_mini_dump_cb(Some(cam_icp_hw_mgr_mini_dump_cb), (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8), (((((&raw mut (*(hw_mgr)).hw_mgr_id)) as *mut u32)) as *mut core::ffi::c_void));
                                    cam_icp_test_irq_line_at_probe(hw_mgr);
                                    rc = cam_icp_get_svs_clk_info(hw_mgr);
                                    if (rc) != 0 {
                                        break '__lbl_icp_get_svs_clk_failed;
                                    }
                                    if (*(hw_mgr)).synx_signaling_en {
                                        match (((*(hw_mgr)).hw_mgr_id) as i128) {
                                            0 => '__kf_sw_2: {
                                                (*(hw_mgr)).synx_core_id = (((1 as i32)) as u32);
                                                break '__kf_sw_2;
                                            },
                                            1 => '__kf_sw_2: {
                                                (*(hw_mgr)).synx_core_id = (((2 as i32)) as u32);
                                                break '__kf_sw_2;
                                            },
                                            _ => '__kf_sw_2: {
                                                (*(hw_mgr)).synx_core_id = (((3 as i32)) as u32);
                                                break '__kf_sw_2;
                                            },
                                        }
                                    }
                                    (*((((&raw mut (g_icp_hw_mgr))) as *mut *mut cam_icp_hw_mgr)).wrapping_offset((device_idx) as isize)) = hw_mgr;
                                    atomic_set((((&raw mut (*(hw_mgr)).abort_in_process)) as *mut atomic_t), (0 as i32));
                                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_hw_mgr_init\0".as_ptr()) as *const u8), (10106 as i32), ((b"Done hw mgr[%u] init: icp name:%s\0".as_ptr()) as *const u8), device_idx, (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
                                    return rc;
                                } // label: icp_get_svs_clk_failed
                                cam_hfi_unregister((((&raw mut (*(hw_mgr)).hfi_handle)) as *mut i32));
                            } // label: icp_hfi_register_failed
                            debugfs_remove((*(hw_mgr)).dentry);
                            (*(hw_mgr)).dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
                        } // label: icp_debugfs_create_failed
                        cam_icp_mgr_destroy_wq(hw_mgr);
                    } // label: icp_wq_create_failed
                    cam_smmu_destroy_handle((*(hw_mgr)).iommu_sec_hdl);
                    (*(hw_mgr)).iommu_sec_hdl = ((1 as i32)).wrapping_neg();
                } // label: secure_hdl_failed
                cam_smmu_destroy_handle((*(hw_mgr)).iommu_hdl);
                (*(hw_mgr)).iommu_hdl = ((1 as i32)).wrapping_neg();
            } // label: icp_get_hdl_failed
            cam_icp_mgr_free_hw_devs(hw_mgr);
        } // label: destroy_mutex
        mutex_destroy((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    } // label: free_hw_mgr
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((54 as i32)))) { break '__kf_loop_3; }
            mutex_destroy((((((*(hw_mgr)).ctx_mutex).wrapping_offset((i) as isize))) as *mut mutex));
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(hw_mgr)).ctx_mutex) as *const core::ffi::c_void)); } } else { { kvfree((((*(hw_mgr)).ctx_mutex) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((hw_mgr) as *const core::ffi::c_void)); } } else { { kvfree(((hw_mgr) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 10135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_hw_mgr_deinit(mut device_idx: i32) {
    let mut hw_mgr: *mut cam_icp_hw_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
    let mut ctx_data: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut temp: *mut cam_icp_hw_ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
    let mut i: i32 = 0 as i32;
    hw_mgr = (*((((&raw mut (g_icp_hw_mgr))) as *mut *mut cam_icp_hw_mgr)).wrapping_offset((device_idx) as isize));
    if (!(!(hw_mgr).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_hw_mgr_deinit\0".as_ptr()) as *const u8), (10143 as i32), ((b"Uninitialized hw mgr for subdev: %u\0".as_ptr()) as *const u8), device_idx);
 };
        return;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_hw_mgr_deinit\0".as_ptr()) as *const u8), (10147 as i32), ((b"hw mgr deinit: %u icp name: %s\0".as_ptr()) as *const u8), device_idx, (((&raw mut (*(hw_mgr)).hw_mgr_name)) as *mut u8));
 };
}
 };
    (*(hw_mgr)).dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    cam_icp_mgr_unregister_hfi_client(hw_mgr);
    cam_icp_mgr_destroy_wq(hw_mgr);
    cam_smmu_destroy_handle((*(hw_mgr)).iommu_hdl);
    cam_icp_mgr_free_hw_devs(hw_mgr);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((54 as i32)))) { break '__kf_loop_1; }
            mutex_destroy((((((*(hw_mgr)).ctx_mutex).wrapping_offset((i) as isize))) as *mut mutex));
        }
    }
    mutex_destroy((((&raw mut (*(hw_mgr)).hw_mgr_mutex)) as *mut mutex));
    if core::hint::unlikely((!((list_empty((((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head)) as *const list_head))) != 0))) {
        {
            { { let __v: *mut cam_icp_hw_ctx_data = { {
}
((((((((*((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) }; ctx_data = __v; __v }; { let __v: *mut cam_icp_hw_ctx_data = { {
}
(((((((((*(ctx_data)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) }; temp = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut cam_icp_hw_ctx_data = temp; ctx_data = __v; __v }; { let __v: *mut cam_icp_hw_ctx_data = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_icp_hw_ctx_data) }; temp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(ctx_data)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(hw_mgr)).active_ctx_info).active_ctx_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                cam_icp_cpas_deactivate_llcc(ctx_data);
                if cam_presil_mode_enabled() {
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(ctx_data)).hfi_frame_process).hangdump_mem_regions) as *const core::ffi::c_void)); } } else { { kvfree(((((*(ctx_data)).hfi_frame_process).hangdump_mem_regions) as *const core::ffi::c_void)); } });
                }
                list_del((((&raw mut (*(ctx_data)).list)) as *mut list_head));
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ctx_data) as *const core::ffi::c_void)); } } else { { kvfree(((ctx_data) as *const core::ffi::c_void)); } });
                ctx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_ctx_data);
            }
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(hw_mgr)).ctx_mutex) as *const core::ffi::c_void)); } } else { { kvfree((((*(hw_mgr)).ctx_mutex) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((hw_mgr) as *const core::ffi::c_void)); } } else { { kvfree(((hw_mgr) as *const core::ffi::c_void)); } });
    (*((((&raw mut (g_icp_hw_mgr))) as *mut *mut cam_icp_hw_mgr)).wrapping_offset((device_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_mgr);
}

