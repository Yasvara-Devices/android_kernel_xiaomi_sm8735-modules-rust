// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_bus_rd_ver1
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_bus/cam_vfe_bus_rd_ver1.c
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
    pub static drv_name: [u8; 11] = [118u8, 102u8, 101u8, 95u8, 98u8, 117u8, 115u8, 95u8, 114u8, 100u8, 0u8];
}
use __globals::drv_name;

// source line 157
unsafe extern "C" fn cam_vfe_bus_rd_pxls_to_bytes(mut pxls: u32, mut fmt: u32, mut bytes: *mut u32) {
    match ((fmt) as i128) {
        0 => '__kf_sw_1: {
            (*(bytes)) = ((pxls).wrapping_mul((((16 as i32)) as u32)));
            break '__kf_sw_1;
        },
        1 | 18 | 2 | 3 | 4 | 16 | 6 | 7 | 8 => '__kf_sw_1: {
            (*(bytes)) = ((pxls).wrapping_mul((((2 as i32)) as u32)));
            break '__kf_sw_1;
        },
        5 | 9 => '__kf_sw_1: {
            (*(bytes)) = ((pxls).wrapping_mul((((4 as i32)) as u32)));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            (*(bytes)) = ((pxls).wrapping_mul((((8 as i32)) as u32)));
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            (*(bytes)) = { let __a: u32 = (((({ let __a: u32 = ((((pxls).wrapping_add((((3 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            (*(bytes)) = pxls;
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            (*(bytes)) = { let __a: u32 = (({ let __a: u32 = ((((((pxls).wrapping_mul((((5 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            (*(bytes)) = { let __a: u32 = (({ let __a: u32 = ((((((pxls).wrapping_mul((((3 as i32)) as u32)))).wrapping_add((((2 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((2 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            (*(bytes)) = { let __a: u32 = (({ let __a: u32 = ((((((pxls).wrapping_mul((((7 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_pxls_to_bytes\0".as_ptr()) as *const u8), (198 as i32), ((b"Invalid unpacker_fmt:%d\0".as_ptr()) as *const u8), fmt);
 };
            break '__kf_sw_1;
        },
    }
}

// source line 204
unsafe extern "C" fn cam_vfe_bus_get_unpacker_fmt(mut unpack_fmt: u32) -> u32 {
    match ((unpack_fmt) as i128) {
        20 => '__kf_sw_1: {
            return (0 as u32);
        },
        12 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        15 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        16 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        18 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        22 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        23 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        24 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        47 | 21 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        19 | 48 | 36 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        33 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        17 => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
        41 => '__kf_sw_1: {
            return (((18 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((19 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 252
unsafe extern "C" fn cam_vfe_bus_get_bus_rd_res_id(mut res_type: u32) -> u32 {
    match ((res_type) as i128) {
        5 => '__kf_sw_1: {
            return (0 as u32);
        },
        _ => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 262
unsafe extern "C" fn cam_vfe_bus_get_num_rm(mut res_type: u32) -> i32 {
    match ((res_type) as i128) {
        0 => '__kf_sw_1: {
            return (1 as i32);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_get_num_rm\0".as_ptr()) as *const u8), (269 as i32), ((b"Unsupported resource_type %u\0".as_ptr()) as *const u8), res_type);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 274
unsafe extern "C" fn cam_vfe_bus_rd_handle_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut bus_rd: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    bus_rd = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    if (!(!(bus_rd).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_rd_handle_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_handle_irq_top_half\0".as_ptr()) as *const u8), (282 as i32), ((b"No resource\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(bus_rd)).res_priv) as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    (*(rsrc_data)).status = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_handle_irq_top_half\0".as_ptr()) as *const u8), (290 as i32), ((b"VFE:%d Bus RD IRQ status_0: 0x%X\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    return (0 as i32);
}

// source line 295
unsafe extern "C" fn cam_vfe_bus_rd_handle_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut bus_rd: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    bus_rd = ((handler_priv) as *mut cam_isp_resource_node);
    if (!(!(bus_rd).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_rd_handle_irq_bottom_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_handle_irq_bottom_half\0".as_ptr()) as *const u8), (303 as i32), ((b"No resource\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(bus_rd)).res_priv) as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    if ((((*(rsrc_data)).status) & ((((2 as i32)) as u32)))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_handle_irq_bottom_half\0".as_ptr()) as *const u8), (310 as i32), ((b"Received VFE:%d BUS RD RUP\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index);
 };
}
 };
    } else {
        if ((((*(rsrc_data)).status) & ((((4 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_handle_irq_bottom_half\0".as_ptr()) as *const u8), (313 as i32), ((b"Received VFE:%d BUS RD BUF DONE\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index);
 };
}
 };
        } else {
            if ((((*(rsrc_data)).status) & ((((65536 as i32)) as u32)))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_handle_irq_bottom_half\0".as_ptr()) as *const u8), (316 as i32), ((b"Received VFE:%d BUS RD CCIF Violation\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index);
 };
                return (3 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 323
unsafe extern "C" fn cam_vfe_bus_get_rm_idx(mut vfe_bus_rd_res_id: u32, mut plane: u32) -> i32 {
    let mut rm_idx: i32 = ((1 as i32)).wrapping_neg();
    match ((vfe_bus_rd_res_id) as i128) {
        0 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_2: {
                    rm_idx = (0 as i32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return rm_idx;
}

// source line 346
unsafe extern "C" fn cam_vfe_bus_acquire_rm(mut ver1_bus_rd_priv: *mut cam_vfe_bus_rd_ver1_priv, mut tasklet: *mut core::ffi::c_void, mut ctx: *mut core::ffi::c_void, mut vfe_bus_rd_res_id: u32, mut plane: u32, mut rm_res: *mut *mut cam_isp_resource_node, mut client_done_mask: *mut u32, mut is_dual: u32, mut unpacker_fmt: u32) -> i32 {
    let mut rm_idx: u32 = (0 as u32);
    let mut rm_res_local: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    let mut rc: i32 = (0 as i32);
    (*(rm_res)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    (*(client_done_mask)) = (0 as u32);
    rm_idx = ((cam_vfe_bus_get_rm_idx(vfe_bus_rd_res_id, plane)) as u32);
    if ((rm_idx) >= ((*(ver1_bus_rd_priv)).num_client)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_rm\0".as_ptr()) as *const u8), (369 as i32), ((b"Unsupported VFE RM:%d plane:%d\0".as_ptr()) as *const u8), vfe_bus_rd_res_id, plane);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rm_res_local = (((((((&raw mut (*(ver1_bus_rd_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((rm_idx) as isize))) as *mut cam_isp_resource_node);
    if (((*(rm_res_local)).res_state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_rm\0".as_ptr()) as *const u8), (377 as i32), ((b"VFE:%d RM:%d res not available state:%d\0".as_ptr()) as *const u8), ((*(ver1_bus_rd_priv)).common_data).core_index, rm_idx, (*(rm_res_local)).res_state);
 };
        return ((114 as i32)).wrapping_neg();
    }
    rc = cam_vmrm_soc_acquire_resources((((((13824 as i32)) as u32)).wrapping_add(((*(ver1_bus_rd_priv)).common_data).core_index)));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_rm\0".as_ptr()) as *const u8), (386 as i32), ((b"VFE[%u] acquire ownership failed\0".as_ptr()) as *const u8), ((*(ver1_bus_rd_priv)).common_data).core_index);
 };
        return rc;
    }
    (*(rm_res_local)).res_state = (((2 as i32)) as u32);
    (*(rm_res_local)).tasklet_info = tasklet;
    rsrc_data = (((*(rm_res_local)).res_priv) as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    (*(rsrc_data)).ctx = ctx;
    (*(rsrc_data)).is_dual = is_dual;
    (*(rsrc_data)).unpacker_cfg = cam_vfe_bus_get_unpacker_fmt(unpacker_fmt);
    (*(rsrc_data)).latency_buf_allocation = (((512 as i32)) as u32);
    (*(rsrc_data)).offset = (0 as u32);
    (*(client_done_mask)) = (((((1 as i32)) << ((((rm_idx).wrapping_add((((2 as i32)) as u32)))) as u32))) as u32);
    (*(rm_res)) = rm_res_local;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_acquire_rm\0".as_ptr()) as *const u8), (406 as i32), ((b"VFE:%d RM:%d Acquired\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index);
 };
}
 };
    return (0 as i32);
}

// source line 410
unsafe extern "C" fn cam_vfe_bus_release_rm(mut bus_priv: *mut core::ffi::c_void, mut rm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_rm_resource_data = (((*(rm_res)).res_priv) as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    (*(rsrc_data)).offset = (0 as u32);
    (*(rsrc_data)).width = (0 as u32);
    (*(rsrc_data)).height = (0 as u32);
    (*(rsrc_data)).stride = (0 as u32);
    (*(rsrc_data)).format = (0 as u32);
    (*(rsrc_data)).unpacker_cfg = (0 as u32);
    (*(rsrc_data)).burst_len = (0 as u32);
    (*(rsrc_data)).init_cfg_done = ((0 as i32)) != 0;
    (*(rsrc_data)).en_cfg = (0 as u32);
    (*(rsrc_data)).is_dual = (0 as u32);
    (*(rm_res)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(rm_res)).res_state = (((1 as i32)) as u32);
    rc = cam_vmrm_soc_release_resources((((((13824 as i32)) as u32)).wrapping_add((*((*(rsrc_data)).common_data)).core_index)));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_release_rm\0".as_ptr()) as *const u8), (435 as i32), ((b"VFE[%u] vmrm soc release resources failed\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index);
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_release_rm\0".as_ptr()) as *const u8), (440 as i32), ((b"VFE:%d RM:%d released\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index);
 };
}
 };
    return rc;
}

// source line 444
unsafe extern "C" fn cam_vfe_bus_start_rm(mut rm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rm_data: *mut cam_vfe_bus_rd_ver1_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    let mut common_data: *mut cam_vfe_bus_rd_ver1_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_common_data);
    let mut buf_size: u32 = 0 as u32;
    rm_data = (((*(rm_res)).res_priv) as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    common_data = (*(rm_data)).common_data;
    buf_size = (((((*(rm_data)).width) & ((((65535 as i32)) as u32)))) | ((((((*(rm_data)).height) << (((16 as i32)) as u32))) & ((4294901760 as u32)))));
    cam_io_w_mb(buf_size, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).buf_size) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*(rm_data)).width, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).stride) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*(rm_data)).unpacker_cfg, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).unpacker_cfg) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*(rm_data)).latency_buf_allocation, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).latency_buf_allocation) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).cfg) as isize) as *mut core::ffi::c_void));
    (*(rm_res)).res_state = (((4 as i32)) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_rm\0".as_ptr()) as *const u8), (471 as i32), ((b"Start VFE:%d RM:%d offset:0x%X en_cfg:0x%X width:%d height:%d\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (*((*(rm_data)).hw_regs)).cfg, (*(rm_data)).en_cfg, (*(rm_data)).width, (*(rm_data)).height);
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_rm\0".as_ptr()) as *const u8), (473 as i32), ((b"RM:%d pk_fmt:%d stride:%d\0".as_ptr()) as *const u8), (*(rm_data)).index, (*(rm_data)).unpacker_cfg, (*(rm_data)).stride);
 };
}
 };
    return (0 as i32);
}

// source line 478
unsafe extern "C" fn cam_vfe_bus_stop_rm(mut rm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_rm_resource_data = (((*(rm_res)).res_priv) as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    let mut common_data: *mut cam_vfe_bus_rd_ver1_common_data = (*(rsrc_data)).common_data;
    cam_io_w_mb((0 as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).cfg) as isize) as *mut core::ffi::c_void));
    (*(rm_res)).res_state = (((2 as i32)) as u32);
    (*(rsrc_data)).init_cfg_done = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_stop_rm\0".as_ptr()) as *const u8), (493 as i32), ((b"VFE:%d RM:%d stopped\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index);
 };
}
 };
    return rc;
}

// source line 498
unsafe extern "C" fn cam_vfe_bus_init_rm_resource(mut index: u32, mut ver1_bus_rd_priv: *mut cam_vfe_bus_rd_ver1_priv, mut bus_rd_hw_info: *mut cam_vfe_bus_rd_ver1_hw_info, mut rm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_vfe_bus_init_rm_resource\0".as_ptr()) as *const u8), (506 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    if (!(!(rsrc_data).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_init_rm_resource\0".as_ptr()) as *const u8), (509 as i32), ((b"Failed to alloc VFE:%d RM res priv\0".as_ptr()) as *const u8), ((*(ver1_bus_rd_priv)).common_data).core_index);
 };
}
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(rm_res)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(rsrc_data)).index = index;
    (*(rsrc_data)).hw_regs = (((((((&raw mut (*(bus_rd_hw_info)).bus_client_reg)) as *mut cam_vfe_bus_rd_ver1_reg_offset_bus_client)).wrapping_offset((index) as isize))) as *mut cam_vfe_bus_rd_ver1_reg_offset_bus_client);
    (*(rsrc_data)).common_data = (((&raw mut (*(ver1_bus_rd_priv)).common_data)) as *mut cam_vfe_bus_rd_ver1_common_data);
    (*(rm_res)).res_state = (((1 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(rm_res)).list)) as *mut list_head));
    (*(rm_res)).start = Some(cam_vfe_bus_start_rm);
    (*(rm_res)).stop = Some(cam_vfe_bus_stop_rm);
    (*(rm_res)).hw_intf = ((*(ver1_bus_rd_priv)).common_data).hw_intf;
    return (0 as i32);
}

// source line 528
unsafe extern "C" fn cam_vfe_bus_deinit_rm_resource(mut rm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    (*(rm_res)).res_state = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(rm_res)).list)) as *mut list_head));
    (*(rm_res)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(rm_res)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(rm_res)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(rm_res)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(rm_res)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    rsrc_data = (((*(rm_res)).res_priv) as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    (*(rm_res)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(rsrc_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 551
unsafe extern "C" fn cam_vfe_bus_rd_get_secure_mode(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return (0 as i32);
}

// source line 557
unsafe extern "C" fn cam_vfe_bus_acquire_vfe_bus_rd(mut bus_priv: *mut core::ffi::c_void, mut acquire_args: *mut core::ffi::c_void, mut args_size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut bus_rd_res_id: u32 = 0 as u32;
    let mut num_rm: i32 = 0 as i32;
    let mut client_done_mask: u32 = 0 as u32;
    let mut ver1_bus_rd_priv: *mut cam_vfe_bus_rd_ver1_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_priv);
    let mut acq_args: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    let mut bus_rd_acquire_args: *mut cam_vfe_hw_vfe_bus_rd_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_vfe_bus_rd_acquire_args);
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    '__lbl_release_rm: {
        rc = ((19 as i32)).wrapping_neg();
        ver1_bus_rd_priv = ((bus_priv) as *mut cam_vfe_bus_rd_ver1_priv);
        acq_args = ((acquire_args) as *mut cam_vfe_acquire_args);
        rsrc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
        rsrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
        if (((!(!(bus_priv).is_null()))) || ((!(!(acquire_args).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_vfe_bus_rd\0".as_ptr()) as *const u8), (573 as i32), ((b"Invalid Param\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        bus_rd_acquire_args = ((cam_vfe_acquire_args::__fld_ptr_vfe_bus_rd(((acq_args) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_bus_rd_acquire_args);
        bus_rd_res_id = cam_vfe_bus_get_bus_rd_res_id((*(acq_args)).rsrc_type);
        if ((bus_rd_res_id) == ((((1 as i32)) as u32))) {
            return ((19 as i32)).wrapping_neg();
        }
        num_rm = cam_vfe_bus_get_num_rm(bus_rd_res_id);
        if ((num_rm) < ((1 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
        rsrc_node = (((((((&raw mut (*(ver1_bus_rd_priv)).vfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((bus_rd_res_id) as isize))) as *mut cam_isp_resource_node);
        if (((*(rsrc_node)).res_state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_vfe_bus_rd\0".as_ptr()) as *const u8), (592 as i32), ((b"VFE:%d RM:0x%x not available state:%d\0".as_ptr()) as *const u8), ((*(ver1_bus_rd_priv)).common_data).core_index, (*(acq_args)).rsrc_type, (*(rsrc_node)).res_state);
 };
            return ((16 as i32)).wrapping_neg();
        }
        (*(rsrc_node)).res_id = (*(acq_args)).rsrc_type;
        rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_acquire_vfe_bus_rd\0".as_ptr()) as *const u8), (600 as i32), ((b"VFE:%d acquire RD type:0x%x\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(acq_args)).rsrc_type);
 };
}
 };
        (*(rsrc_data)).num_rm = ((num_rm) as u32);
        (*(rsrc_node)).tasklet_info = (*(acq_args)).tasklet;
        (*(ver1_bus_rd_priv)).tasklet_info = (*(acq_args)).tasklet;
        (*(rsrc_node)).cdm_ops = (((*(bus_rd_acquire_args)).cdm_ops) as *mut core::ffi::c_void);
        (*(rsrc_data)).cdm_util_ops = (*(bus_rd_acquire_args)).cdm_ops;
        (*((*(rsrc_data)).common_data)).event_cb = (*(acq_args)).event_cb;
        (*(rsrc_data)).r#priv = (*(acq_args)).r#priv;
        (*(rsrc_data)).is_offline = (*(bus_rd_acquire_args)).is_offline;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_rm))) { break '__kf_loop_1; }
                rc = cam_vfe_bus_acquire_rm(ver1_bus_rd_priv, (*(acq_args)).tasklet, (*(acq_args)).r#priv, bus_rd_res_id, ((i) as u32), (((((((&raw mut (*(rsrc_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut *mut cam_isp_resource_node), (((&raw mut (client_done_mask))) as *mut u32), (*(bus_rd_acquire_args)).is_dual, (*(bus_rd_acquire_args)).unpacker_fmt);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_vfe_bus_rd\0".as_ptr()) as *const u8), (625 as i32), ((b"VFE:%d RM:%d acquire failed rc:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, bus_rd_res_id, rc);
 };
                    break '__lbl_release_rm;
                }
            }
        }
        (*(rsrc_node)).res_state = (((2 as i32)) as u32);
        (*(bus_rd_acquire_args)).rsrc_node = rsrc_node;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_acquire_vfe_bus_rd\0".as_ptr()) as *const u8), (634 as i32), ((b"VFE:%d acquire RD 0x%x successful\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(acq_args)).rsrc_type);
 };
}
 };
        return rc;
    } // label: release_rm
    {
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            cam_vfe_bus_release_rm(((ver1_bus_rd_priv) as *mut core::ffi::c_void), (*((((&raw mut (*(rsrc_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)));
        }
    }
    return rc;
    0 as i32
}

// source line 643
unsafe extern "C" fn cam_vfe_bus_release_vfe_bus_rd(mut bus_priv: *mut core::ffi::c_void, mut release_args: *mut core::ffi::c_void, mut args_size: u32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut vfe_bus_rd: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    if (((!(!(bus_priv).is_null()))) || ((!(!(release_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_release_vfe_bus_rd\0".as_ptr()) as *const u8), (652 as i32), ((b"Invalid input bus_priv %pK release_args %pK\0".as_ptr()) as *const u8), bus_priv, release_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    vfe_bus_rd = ((release_args) as *mut cam_isp_resource_node);
    rsrc_data = (((*(vfe_bus_rd)).res_priv) as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    if (((*(vfe_bus_rd)).res_state) != ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_release_vfe_bus_rd\0".as_ptr()) as *const u8), (663 as i32), ((b"VFE:%d RD type:0x%x invalid resource state:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(vfe_bus_rd)).res_id, (*(vfe_bus_rd)).res_state);
 };
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rsrc_data)).num_rm))) { break '__kf_loop_1; }
            cam_vfe_bus_release_rm(bus_priv, (*((((&raw mut (*(rsrc_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)));
        }
    }
    (*(rsrc_data)).num_rm = (0 as u32);
    (*(vfe_bus_rd)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(vfe_bus_rd)).cdm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(rsrc_data)).cdm_util_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    if (((*(vfe_bus_rd)).res_state) == ((((2 as i32)) as u32))) {
        (*(vfe_bus_rd)).res_state = (((1 as i32)) as u32);
    }
    return (0 as i32);
}

// source line 680
unsafe extern "C" fn cam_vfe_bus_start_vfe_bus_rd(mut vfe_bus_rd: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    let mut common_data: *mut cam_vfe_bus_rd_ver1_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_common_data);
    let mut irq_reg_mask: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((6 as i32)) as u32);
__init };
    let mut val: u32 = (0 as u32);
    if (!(!(vfe_bus_rd).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_start_vfe_bus_rd\0".as_ptr()) as *const u8), (689 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(vfe_bus_rd)).res_priv) as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    common_data = (*(rsrc_data)).common_data;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_vfe_bus_rd\0".as_ptr()) as *const u8), (696 as i32), ((b"VFE:%d start RD type:0x%x\0".as_ptr()) as *const u8), (*(vfe_bus_rd)).res_id);
 };
}
 };
    if (((*(vfe_bus_rd)).res_state) != ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_start_vfe_bus_rd\0".as_ptr()) as *const u8), (700 as i32), ((b"Invalid resource state:%d\0".as_ptr()) as *const u8), (*(vfe_bus_rd)).res_state);
 };
        return ((13 as i32)).wrapping_neg();
    }
    if (!((*(rsrc_data)).is_offline)) {
        val = (((((*(common_data)).fs_sync_enable) << (((5 as i32)) as u32))) | ((((*(common_data)).go_cmd_sel) << (((4 as i32)) as u32))));
        cam_io_w_mb(val, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).input_if_cmd) as isize) as *mut core::ffi::c_void));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_rm))) { break '__kf_loop_1; }
            rc = cam_vfe_bus_start_rm((*((((&raw mut (*(rsrc_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)));
        }
    }
    (*(rsrc_data)).irq_handle = cam_irq_controller_subscribe_irq((*(common_data)).bus_irq_controller, (((1 as i32)) as u32), (((&raw mut (irq_reg_mask))) as *mut u32), ((vfe_bus_rd) as *mut core::ffi::c_void), Some(cam_vfe_bus_rd_handle_irq_top_half), Some(cam_vfe_bus_rd_handle_irq_bottom_half), (*(vfe_bus_rd)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
    if (((*(rsrc_data)).irq_handle) < ((1 as i32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_start_vfe_bus_rd\0".as_ptr()) as *const u8), (726 as i32), ((b"Failed to subscribe BUS RD IRQ\0".as_ptr()) as *const u8));
 };
        (*(rsrc_data)).irq_handle = (0 as i32);
        return ((14 as i32)).wrapping_neg();
    }
    (*(vfe_bus_rd)).res_state = (((4 as i32)) as u32);
    return rc;
}

// source line 735
unsafe extern "C" fn cam_vfe_bus_stop_vfe_bus_rd(mut vfe_bus_rd: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    if (!(!(vfe_bus_rd).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_stop_vfe_bus_rd\0".as_ptr()) as *const u8), (742 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(vfe_bus_rd)).res_priv) as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    if (((((*(vfe_bus_rd)).res_state) == ((((1 as i32)) as u32)))) || ((((*(vfe_bus_rd)).res_state) == ((((2 as i32)) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_stop_vfe_bus_rd\0".as_ptr()) as *const u8), (752 as i32), ((b"VFE:%d Bus RD 0x%x state: %d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(vfe_bus_rd)).res_id, (*(vfe_bus_rd)).res_state);
 };
}
 };
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_rm))) { break '__kf_loop_1; }
            rc = cam_vfe_bus_stop_rm((*((((&raw mut (*(rsrc_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)));
        }
    }
    if ((*(rsrc_data)).irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*((*(rsrc_data)).common_data)).bus_irq_controller, (((*(rsrc_data)).irq_handle) as u32));
        (*(rsrc_data)).irq_handle = (0 as i32);
    }
    (*(vfe_bus_rd)).res_state = (((2 as i32)) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_stop_vfe_bus_rd\0".as_ptr()) as *const u8), (769 as i32), ((b"VFE:%d stopped Bus RD:0x%x\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(vfe_bus_rd)).res_id);
 };
}
 };
    return rc;
}

// source line 773
unsafe extern "C" fn cam_vfe_bus_init_vfe_bus_read_resource(mut index: u32, mut bus_rd_priv: *mut cam_vfe_bus_rd_ver1_priv, mut bus_rd_hw_info: *mut cam_vfe_bus_rd_ver1_hw_info) -> i32 {
    let mut vfe_bus_rd: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    let mut rc: i32 = (0 as i32);
    let mut vfe_bus_rd_resc_type: i32 = ((((*((((&raw mut (*(bus_rd_hw_info)).vfe_bus_rd_hw_info)) as *mut cam_vfe_bus_rd_ver1_vfe_bus_hw_info)).wrapping_offset((index) as isize))).vfe_bus_rd_type) as i32);
    if ((((vfe_bus_rd_resc_type) < ((0 as i32)))) || (((vfe_bus_rd_resc_type) >= ((1 as i32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_init_vfe_bus_read_resource\0".as_ptr()) as *const u8), (786 as i32), ((b"Init VFE Out failed, Invalid type=%d\0".as_ptr()) as *const u8), vfe_bus_rd_resc_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    vfe_bus_rd = (((((((&raw mut (*(bus_rd_priv)).vfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((vfe_bus_rd_resc_type) as isize))) as *mut cam_isp_resource_node);
    if (((((*(vfe_bus_rd)).res_state) != ((0 as u32)))) || (!((*(vfe_bus_rd)).res_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_init_vfe_bus_read_resource\0".as_ptr()) as *const u8), (794 as i32), ((b"Error. Looks like same resource is init again\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"cam_vfe_bus_init_vfe_bus_read_resource\0".as_ptr()) as *const u8), (799 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    if (!(!(rsrc_data).is_null())) {
        rc = ((12 as i32)).wrapping_neg();
        return rc;
    }
    (*(vfe_bus_rd)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(vfe_bus_rd)).res_type = (((5 as i32)) as u32);
    (*(vfe_bus_rd)).res_state = (((1 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(vfe_bus_rd)).list)) as *mut list_head));
    (*(rsrc_data)).bus_rd_type = ((*((((&raw mut (*(bus_rd_hw_info)).vfe_bus_rd_hw_info)) as *mut cam_vfe_bus_rd_ver1_vfe_bus_hw_info)).wrapping_offset((index) as isize))).vfe_bus_rd_type;
    (*(rsrc_data)).common_data = (((&raw mut (*(bus_rd_priv)).common_data)) as *mut cam_vfe_bus_rd_ver1_common_data);
    (*(rsrc_data)).max_width = ((*((((&raw mut (*(bus_rd_hw_info)).vfe_bus_rd_hw_info)) as *mut cam_vfe_bus_rd_ver1_vfe_bus_hw_info)).wrapping_offset((index) as isize))).max_width;
    (*(rsrc_data)).max_height = ((*((((&raw mut (*(bus_rd_hw_info)).vfe_bus_rd_hw_info)) as *mut cam_vfe_bus_rd_ver1_vfe_bus_hw_info)).wrapping_offset((index) as isize))).max_height;
    (*(rsrc_data)).secure_mode = (0 as u32);
    (*(vfe_bus_rd)).start = Some(cam_vfe_bus_start_vfe_bus_rd);
    (*(vfe_bus_rd)).stop = Some(cam_vfe_bus_stop_vfe_bus_rd);
    (*(vfe_bus_rd)).process_cmd = Some(cam_vfe_bus_rd_process_cmd);
    (*(vfe_bus_rd)).hw_intf = ((*(bus_rd_priv)).common_data).hw_intf;
    return (0 as i32);
}

// source line 828
unsafe extern "C" fn cam_vfe_bus_deinit_vfe_bus_rd_resource(mut vfe_bus_rd_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver2_vfe_out_data = (((*(vfe_bus_rd_res)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
    if (((*(vfe_bus_rd_res)).res_state) == ((0 as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_deinit_vfe_bus_rd_resource\0".as_ptr()) as *const u8), (839 as i32), ((b"HW%d Res %d already deinitialized\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    (*(vfe_bus_rd_res)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(vfe_bus_rd_res)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(vfe_bus_rd_res)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(vfe_bus_rd_res)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(vfe_bus_rd_res)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    (*(vfe_bus_rd_res)).res_state = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(vfe_bus_rd_res)).list)) as *mut list_head));
    (*(vfe_bus_rd_res)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(rsrc_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 860
unsafe extern "C" fn cam_vfe_bus_rd_ver1_handle_irq(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_rd_ver1_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_priv);
    let mut rc: i32 = (0 as i32);
    bus_priv = (((*(th_payload)).handler_priv) as *mut cam_vfe_bus_rd_ver1_priv);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_ver1_handle_irq\0".as_ptr()) as *const u8), (867 as i32), ((b"Top Bus RD IRQ Received\0".as_ptr()) as *const u8));
 };
}
 };
    rc = ((cam_irq_controller_handle_irq(((evt_id) as i32), ((*(bus_priv)).common_data).bus_irq_controller, (0 as i32))) as i32);
    return (if ((rc) == ((1 as i32))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 875
unsafe extern "C" fn cam_vfe_bus_rd_update_rm(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut update_buf: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut vfe_bus_rd_data: *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    let mut rm_data: *mut cam_vfe_bus_rd_ver1_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut reg_val_pair: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_regval_pairs: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut size: u32 = (0 as u32);
    let mut buf_size: u32 = (0 as u32);
    update_buf = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    vfe_bus_rd_data = (((*((*(update_buf)).res)).res_priv) as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    if (((!(!(vfe_bus_rd_data).is_null()))) || ((!(!((*(vfe_bus_rd_data)).cdm_util_ops).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (894 as i32), ((b"Failed! Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (*(vfe_bus_rd_data)).cdm_util_ops;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (900 as i32), ((b"#of RM: %d\0".as_ptr()) as *const u8), (*(vfe_bus_rd_data)).num_rm);
 };
}
 };
    if (((*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf) != ((*(vfe_bus_rd_data)).num_rm)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (905 as i32), ((b"Failed! Invalid number buffers:%d required:%d\0".as_ptr()) as *const u8), (*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf, (*(vfe_bus_rd_data)).num_rm);
 };
        return ((22 as i32)).wrapping_neg();
    }
    reg_val_pair = (((((((&raw mut (*((*(vfe_bus_rd_data)).common_data)).io_buf_update)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    io_cfg = (*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).io_cfg;
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(vfe_bus_rd_data)).num_rm))) { break '__kf_loop_1; }
            if ((((j) as u64)) >= ((28 as u64))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (916 as i32), ((b"reg_val_pair %d exceeds the array limit %lu\0".as_ptr()) as *const u8), j, (42 as u64));
 };
                return ((12 as i32)).wrapping_neg();
            }
            rm_data = (((*((*((((&raw mut (*(vfe_bus_rd_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
            cam_vfe_bus_rd_pxls_to_bytes(((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).width, (*(rm_data)).unpacker_cfg, (((&raw mut (*(rm_data)).width)) as *mut u32));
            (*(rm_data)).height = ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).height;
            buf_size = (((((*(rm_data)).width) & ((((65535 as i32)) as u32)))) | ((((((*(rm_data)).height) << (((16 as i32)) as u32))) & ((4294901760 as u32)))));
            {
                if core::hint::unlikely(((((j) as u64)) >= ((41 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (932 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (42 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(rm_data)).hw_regs)).buf_size;
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = buf_size;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (935 as i32), ((b"VFE:%d RM:%d image_size:0x%X\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            (*(rm_data)).stride = ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).plane_stride;
            {
                if core::hint::unlikely(((((j) as u64)) >= ((41 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (940 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (42 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(rm_data)).hw_regs)).stride;
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(rm_data)).stride;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (943 as i32), ((b"VFE:%d RM:%d image_stride:0x%X\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            {
                if core::hint::unlikely(((((j) as u64)) >= ((41 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (949 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (42 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(rm_data)).hw_regs)).image_addr;
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((((*((*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize))).wrapping_add((((*(rm_data)).offset) as u64)))) as u32);
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (952 as i32), ((b"VFE:%d RM:%d image_address:0x%X\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            (*(rm_data)).img_addr = (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize));
        }
    }
    num_regval_pairs = { let __a: u32 = j; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (num_regval_pairs) != 0 {
        size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_regval_pairs);
        if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(update_buf)).cmd).size)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (967 as i32), ((b"Failed! Buf size:%d insufficient, expected size:%d\0".as_ptr()) as *const u8), ((*(update_buf)).cmd).size, size);
 };
            return ((12 as i32)).wrapping_neg();
        }
        (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(update_buf)).cmd).cmd_buf_addr, num_regval_pairs, reg_val_pair);
        ((*(update_buf)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    } else {
        ((*(update_buf)).cmd).used_bytes = (0 as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (981 as i32), ((b"No reg val pairs. num_rms: %u\0".as_ptr()) as *const u8), (*(vfe_bus_rd_data)).num_rm);
 };
}
 };
    }
    return (0 as i32);
}

// source line 987
unsafe extern "C" fn cam_vfe_bus_rd_update_hfr(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return (0 as i32);
}

// source line 993
unsafe extern "C" fn cam_vfe_bus_rd_update_fs_cfg(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_rd_ver1_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_priv);
    let mut vfe_bus_rd_data: *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    let mut rm_data: *mut cam_vfe_bus_rd_ver1_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    let mut fe_upd_args: *mut cam_vfe_fe_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_fe_update_args);
    let mut fe_cfg: *mut cam_fe_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_fe_config);
    let mut i: i32 = (0 as i32);
    bus_priv = ((r#priv) as *mut cam_vfe_bus_rd_ver1_priv);
    fe_upd_args = ((cmd_args) as *mut cam_vfe_fe_update_args);
    vfe_bus_rd_data = (((*((*(fe_upd_args)).node_res)).res_priv) as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    if (((!(!(vfe_bus_rd_data).is_null()))) || ((!(!((*(vfe_bus_rd_data)).cdm_util_ops).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_update_fs_cfg\0".as_ptr()) as *const u8), (1010 as i32), ((b"Failed! Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    fe_cfg = (((&raw mut (*(fe_upd_args)).fe_config)) as *mut cam_fe_config);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(vfe_bus_rd_data)).num_rm))) { break '__kf_loop_1; }
            rm_data = (((*((*((((&raw mut (*(vfe_bus_rd_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
            (*(rm_data)).format = core::ptr::read_unaligned(((&raw mut (*(fe_cfg)).format)) as *const u32);
            (*(rm_data)).unpacker_cfg = core::ptr::read_unaligned(((&raw mut (*(fe_cfg)).unpacker_cfg)) as *const u32);
            (*(rm_data)).latency_buf_allocation = core::ptr::read_unaligned(((&raw mut (*(fe_cfg)).latency_buf_size)) as *const u32);
            (*(rm_data)).stride = core::ptr::read_unaligned(((&raw mut (*(fe_cfg)).stride)) as *const u32);
            (*(rm_data)).go_cmd_sel = core::ptr::read_unaligned(((&raw mut (*(fe_cfg)).go_cmd_sel)) as *const u32);
            (*(rm_data)).fs_sync_enable = core::ptr::read_unaligned(((&raw mut (*(fe_cfg)).fs_sync_enable)) as *const u32);
            (*(rm_data)).hbi_count = core::ptr::read_unaligned(((&raw mut (*(fe_cfg)).hbi_count)) as *const u32);
            (*(rm_data)).fs_line_sync_en = core::ptr::read_unaligned(((&raw mut (*(fe_cfg)).fs_line_sync_en)) as *const u32);
            (*(rm_data)).fs_mode = core::ptr::read_unaligned(((&raw mut (*(fe_cfg)).fs_mode)) as *const u32);
            (*(rm_data)).min_vbi = core::ptr::read_unaligned(((&raw mut (*(fe_cfg)).min_vbi)) as *const u32);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_update_fs_cfg\0".as_ptr()) as *const u8), (1033 as i32), ((b"VFE:%d RM:%d format:0x%x unpacker_cfg:0x%x\0".as_ptr()) as *const u8), (*(rm_data)).format, (*(rm_data)).unpacker_cfg);
 };
}
 };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_update_fs_cfg\0".as_ptr()) as *const u8), (1037 as i32), ((b"latency_buf_alloc:0x%x stride:0x%x go_cmd_sel:0x%x\0".as_ptr()) as *const u8), (*(rm_data)).latency_buf_allocation, (*(rm_data)).stride, (*(rm_data)).go_cmd_sel);
 };
}
 };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_update_fs_cfg\0".as_ptr()) as *const u8), (1041 as i32), ((b"fs_sync_en:%d hbi_cnt:0x%x fs_mode:0x%x min_vbi:0x%x\0".as_ptr()) as *const u8), (*(rm_data)).fs_sync_enable, (*(rm_data)).hbi_count, (*(rm_data)).fs_mode, (*(rm_data)).min_vbi);
 };
}
 };
        }
    }
    ((*(bus_priv)).common_data).fs_sync_enable = core::ptr::read_unaligned(((&raw mut (*(fe_cfg)).fs_sync_enable)) as *const u32);
    ((*(bus_priv)).common_data).go_cmd_sel = core::ptr::read_unaligned(((&raw mut (*(fe_cfg)).go_cmd_sel)) as *const u32);
    return (0 as i32);
}

// source line 1048
unsafe extern "C" fn cam_vfe_bus_rd_add_go_cmd(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rd_data: *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut reg_val_pair: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut rsrc_data: *mut cam_vfe_bus_rd_ver1_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
    let mut i: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    let mut size: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_add_go_cmd\0".as_ptr()) as *const u8), (1060 as i32), ((b"invalid ars size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_add_go_cmd\0".as_ptr()) as *const u8), (1065 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rd_data = ((r#priv) as *mut cam_vfe_bus_rd_ver1_vfe_bus_rd_data);
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_add_go_cmd\0".as_ptr()) as *const u8), (1074 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rd_data)).num_rm))) { break '__kf_loop_1; }
            size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())((((1 as i32)) as u32));
            if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cdm_args)).cmd).size)) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_add_go_cmd\0".as_ptr()) as *const u8), (1084 as i32), ((b"buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(cdm_args)).cmd).size, size);
 };
                return ((22 as i32)).wrapping_neg();
            }
            rsrc_data = (((*((*((((&raw mut (*(rd_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_vfe_bus_rd_ver1_rm_resource_data);
            offset = (*((*((*(rsrc_data)).common_data)).common_reg)).input_if_cmd;
            val = cam_io_r_mb(((((*((*(rsrc_data)).common_data)).mem_base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void));
            { let __old = val; let __nv = (__old | ((((1 as i32)) as u32))); val = __nv; __nv };
            (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize)) = offset;
            (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset((((((i).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize)) = val;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_add_go_cmd\0".as_ptr()) as *const u8), (1096 as i32), ((b"VFE:%d Bus RD go_cmd: 0x%x offset 0x%x\0".as_ptr()) as *const u8), (*((*(rd_data)).common_data)).core_index, (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset((((((i).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize)), (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize)));
 };
}
 };
        }
    }
    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, (((1 as i32)) as u32), (((&raw mut (reg_val_pair))) as *mut u32));
    ((*(cdm_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 1108
unsafe extern "C" fn cam_vfe_bus_start_hw(mut hw_priv: *mut core::ffi::c_void, mut start_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return cam_vfe_bus_start_vfe_bus_rd(((hw_priv) as *mut cam_isp_resource_node));
}

// source line 1114
unsafe extern "C" fn cam_vfe_bus_stop_hw(mut hw_priv: *mut core::ffi::c_void, mut stop_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return cam_vfe_bus_stop_vfe_bus_rd(((hw_priv) as *mut cam_isp_resource_node));
}

// source line 1120
unsafe extern "C" fn cam_vfe_bus_init_hw(mut hw_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_rd_ver1_priv = ((hw_priv) as *mut cam_vfe_bus_rd_ver1_priv);
    let mut top_irq_reg_mask: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut offset: u32 = (0 as u32);
    let mut common_reg: *mut cam_vfe_bus_rd_ver1_reg_offset_common = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_reg_offset_common);
    if (!(!(bus_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_init_hw\0".as_ptr()) as *const u8), (1129 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    common_reg = ((*(bus_priv)).common_data).common_reg;
    (*((((&raw mut (top_irq_reg_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1 as i32)) << (((*(bus_priv)).top_irq_shift) as u32))) as u32);
    (*(bus_priv)).irq_handle = cam_irq_controller_subscribe_irq(((*(bus_priv)).common_data).vfe_irq_controller, (((2 as i32)) as u32), (((&raw mut (top_irq_reg_mask))) as *mut u32), ((bus_priv) as *mut core::ffi::c_void), Some(cam_vfe_bus_rd_ver1_handle_irq), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32));
    if (((*(bus_priv)).irq_handle) < ((1 as i32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_init_hw\0".as_ptr()) as *const u8), (1147 as i32), ((b"Failed to subscribe BUS IRQ\0".as_ptr()) as *const u8));
 };
        (*(bus_priv)).irq_handle = (0 as i32);
        return ((14 as i32)).wrapping_neg();
    }
    offset = (*(common_reg)).cgc_ovd;
    cam_io_w_mb((((1 as i32)) as u32), (((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void));
    offset = (*(common_reg)).test_bus_ctrl;
    cam_io_w_mb((0 as u32), (((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 1163
unsafe extern "C" fn cam_vfe_bus_deinit_hw(mut hw_priv: *mut core::ffi::c_void, mut deinit_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_rd_ver1_priv = ((hw_priv) as *mut cam_vfe_bus_rd_ver1_priv);
    let mut rc: i32 = (0 as i32);
    if (!(!(bus_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_deinit_hw\0".as_ptr()) as *const u8), (1170 as i32), ((b"Error: Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(bus_priv)).irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq(((*(bus_priv)).common_data).vfe_irq_controller, (((*(bus_priv)).irq_handle) as u32));
        (*(bus_priv)).irq_handle = (0 as i32);
    }
    return rc;
}

// source line 1184
unsafe extern "C" fn __cam_vfe_bus_rd_process_cmd(mut r#priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return cam_vfe_bus_rd_process_cmd(((r#priv) as *mut cam_isp_resource_node), cmd_type, cmd_args, arg_size);
}

// source line 1190
unsafe extern "C" fn cam_vfe_bus_rd_process_cmd(mut r#priv: *mut cam_isp_resource_node, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(r#priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_rd_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_process_cmd\0".as_ptr()) as *const u8), (1197 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        2 => '__kf_sw_1: {
            rc = cam_vfe_bus_rd_update_rm(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            rc = cam_vfe_bus_rd_update_hfr(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            rc = cam_vfe_bus_rd_get_secure_mode(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            rc = cam_vfe_bus_rd_update_fs_cfg(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            rc = cam_vfe_bus_rd_add_go_cmd(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_rd_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_process_cmd\0".as_ptr()) as *const u8), (1219 as i32), ((b"Invalid camif process command:%d\0".as_ptr()) as *const u8), cmd_type);
 };
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_bus_rd_ver1_init(mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut bus_hw_info: *mut core::ffi::c_void, mut vfe_irq_controller: *mut core::ffi::c_void, mut vfe_bus: *mut *mut cam_vfe_bus) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut bus_priv: *mut cam_vfe_bus_rd_ver1_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_priv);
    let mut vfe_bus_local: *mut cam_vfe_bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus);
    let mut bus_rd_hw_info: *mut cam_vfe_bus_rd_ver1_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_hw_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_end: {
        '__lbl_free_bus_local: {
            '__lbl_free_bus_priv: {
                '__lbl_deinit_rm: {
                    '__lbl_deinit_vfe_bus_rd: {
                        rc = (0 as i32);
                        bus_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_priv);
                        bus_rd_hw_info = ((bus_hw_info) as *mut cam_vfe_bus_rd_ver1_hw_info);
                        if (((((((!(!(soc_info).is_null()))) || ((!(!(hw_intf).is_null()))))) || ((!(!(bus_hw_info).is_null()))))) || ((!(!(vfe_irq_controller).is_null())))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_ver1_init\0".as_ptr()) as *const u8), (1241 as i32), ((b"Inval_prms soc_info:%pK hw_intf:%pK hw_info%pK\0".as_ptr()) as *const u8), soc_info, hw_intf, bus_rd_hw_info);
 };
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_ver1_init\0".as_ptr()) as *const u8), (1242 as i32), ((b"controller: %pK\0".as_ptr()) as *const u8), vfe_irq_controller);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        vfe_bus_local = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((128u64), (3264 as u32), ((b"cam_vfe_bus_rd_ver1_init\0".as_ptr()) as *const u8), (1247 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_bus);
                        if (!(!(vfe_bus_local).is_null())) {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_ver1_init\0".as_ptr()) as *const u8), (1249 as i32), ((b"Failed to alloc for vfe_bus\0".as_ptr()) as *const u8));
 };
}
 };
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        bus_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((624u64), (3264 as u32), ((b"cam_vfe_bus_rd_ver1_init\0".as_ptr()) as *const u8), (1255 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((624u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((624u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_vfe_bus_rd_ver1_priv);
                        if (!(!(bus_priv).is_null())) {
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_rd_ver1_init\0".as_ptr()) as *const u8), (1257 as i32), ((b"Failed to alloc for vfe_bus_priv\0".as_ptr()) as *const u8));
 };
}
 };
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_free_bus_local;
                        }
                        (*(vfe_bus_local)).bus_priv = ((bus_priv) as *mut core::ffi::c_void);
                        (*(bus_priv)).num_client = (*(bus_rd_hw_info)).num_client;
                        (*(bus_priv)).num_bus_rd_resc = (*(bus_rd_hw_info)).num_bus_rd_resc;
                        ((*(bus_priv)).common_data).num_sec_out = (0 as u32);
                        ((*(bus_priv)).common_data).secure_mode = (0 as u32);
                        ((*(bus_priv)).common_data).core_index = (*(soc_info)).index;
                        ((*(bus_priv)).common_data).mem_base = (if (((!(!(soc_info).is_null()))) || ((((0 as u32)) >= ((*(soc_info)).num_reg_map)))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base });
                        ((*(bus_priv)).common_data).hw_intf = hw_intf;
                        ((*(bus_priv)).common_data).vfe_irq_controller = vfe_irq_controller;
                        ((*(bus_priv)).common_data).common_reg = (((&raw mut (*(bus_rd_hw_info)).common_reg)) as *mut cam_vfe_bus_rd_ver1_reg_offset_common);
                        (*(bus_priv)).top_irq_shift = (*(bus_rd_hw_info)).top_irq_shift;
                        {
                            __mutex_init((((&raw mut ((*(bus_priv)).common_data).bus_mutex)) as *mut mutex), ((b"&bus_priv->common_data.bus_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        rc = cam_irq_controller_init((((&raw const (drv_name))) as *const u8), ((*(bus_priv)).common_data).mem_base, (((&raw mut ((*(bus_rd_hw_info)).common_reg).irq_reg_info)) as *mut cam_irq_controller_reg_info), (((&raw mut ((*(bus_priv)).common_data).bus_irq_controller)) as *mut *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_ver1_init\0".as_ptr()) as *const u8), (1283 as i32), ((b"cam_irq_controller_init failed\0".as_ptr()) as *const u8));
 };
                            break '__lbl_free_bus_priv;
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < ((*(bus_priv)).num_client))) { break '__kf_loop_1; }
                                rc = cam_vfe_bus_init_rm_resource(((i) as u32), bus_priv, ((bus_hw_info) as *mut cam_vfe_bus_rd_ver1_hw_info), (((((((&raw mut (*(bus_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_ver1_init\0".as_ptr()) as *const u8), (1292 as i32), ((b"Init RM failed for client:%d, rc=%d\0".as_ptr()) as *const u8), i, rc);
 };
                                    break '__lbl_deinit_rm;
                                }
                            }
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < ((*(bus_priv)).num_bus_rd_resc))) { break '__kf_loop_2; }
                                rc = cam_vfe_bus_init_vfe_bus_read_resource(((i) as u32), bus_priv, bus_rd_hw_info);
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_ver1_init\0".as_ptr()) as *const u8), (1302 as i32), ((b"Init VFE Out failed for client:%d, rc=%d\0".as_ptr()) as *const u8), i, rc);
 };
                                    break '__lbl_deinit_vfe_bus_rd;
                                }
                            }
                        }
                        {
                            spinlock_check((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock));
                            (*((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                        }
                        ((*(vfe_bus_local)).hw_ops).reserve = Some(cam_vfe_bus_acquire_vfe_bus_rd);
                        ((*(vfe_bus_local)).hw_ops).release = Some(cam_vfe_bus_release_vfe_bus_rd);
                        ((*(vfe_bus_local)).hw_ops).start = Some(cam_vfe_bus_start_hw);
                        ((*(vfe_bus_local)).hw_ops).stop = Some(cam_vfe_bus_stop_hw);
                        ((*(vfe_bus_local)).hw_ops).init = Some(cam_vfe_bus_init_hw);
                        ((*(vfe_bus_local)).hw_ops).deinit = Some(cam_vfe_bus_deinit_hw);
                        (*(vfe_bus_local)).top_half_handler = Some(cam_vfe_bus_rd_ver1_handle_irq);
                        (*(vfe_bus_local)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
                        ((*(vfe_bus_local)).hw_ops).process_cmd = Some(__cam_vfe_bus_rd_process_cmd);
                        (*(vfe_bus)) = vfe_bus_local;
                        return rc;
                    } // label: deinit_vfe_bus_rd
                    {
                        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                            if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
                            cam_vfe_bus_deinit_vfe_bus_rd_resource((((((((&raw mut (*(bus_priv)).vfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                        }
                    }
                } // label: deinit_rm
                if ((i) < ((0 as i32))) {
                    i = (((*(bus_priv)).num_client) as i32);
                }
                {
                    { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_4; }
                        cam_vfe_bus_deinit_rm_resource((((((((&raw mut (*(bus_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                    }
                }
            } // label: free_bus_priv
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(vfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(vfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } });
        } // label: free_bus_local
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_bus_local) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_bus_local) as *const core::ffi::c_void)); } });
    } // label: end
    return rc;
    0 as i32
}

// source line 1343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_bus_rd_bus_ver1_deinit(mut vfe_bus: *mut *mut cam_vfe_bus) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut bus_priv: *mut cam_vfe_bus_rd_ver1_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_priv);
    let mut vfe_bus_local: *mut cam_vfe_bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus);
    '__lbl_free_bus_local: {
        rc = (0 as i32);
        bus_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_rd_ver1_priv);
        if (((!(!(vfe_bus).is_null()))) || ((!(!((*(vfe_bus))).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_bus_ver1_deinit\0".as_ptr()) as *const u8), (1351 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        vfe_bus_local = (*(vfe_bus));
        bus_priv = (((*(vfe_bus_local)).bus_priv) as *mut cam_vfe_bus_rd_ver1_priv);
        if (!(!(bus_priv).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_bus_ver1_deinit\0".as_ptr()) as *const u8), (1358 as i32), ((b"bus_priv is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_free_bus_local;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_priv)).num_client))) { break '__kf_loop_1; }
                rc = cam_vfe_bus_deinit_rm_resource((((((((&raw mut (*(bus_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_bus_ver1_deinit\0".as_ptr()) as *const u8), (1367 as i32), ((b"Deinit RM failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((1 as i32)))) { break '__kf_loop_2; }
                rc = cam_vfe_bus_deinit_vfe_bus_rd_resource((((((((&raw mut (*(bus_priv)).vfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_bus_ver1_deinit\0".as_ptr()) as *const u8), (1374 as i32), ((b"Deinit VFE Out failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                }
            }
        }
        rc = cam_irq_controller_deinit((((&raw mut ((*(bus_priv)).common_data).bus_irq_controller)) as *mut *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_rd_bus_ver1_deinit\0".as_ptr()) as *const u8), (1381 as i32), ((b"Deinit IRQ Controller failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
        mutex_destroy((((&raw mut ((*(bus_priv)).common_data).bus_mutex)) as *mut mutex));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(vfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(vfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } });
    } // label: free_bus_local
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_bus_local) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_bus_local) as *const core::ffi::c_void)); } });
    (*(vfe_bus)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus);
    return rc;
    0 as i32
}

