// ===========================================================================
// LAYER 1: Module Core Logic — cam_sfe_bus_rd
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/sfe_hw/sfe_bus/cam_sfe_bus_rd.c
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
    pub static drv_name: [u8; 11] = [115u8, 102u8, 101u8, 95u8, 98u8, 117u8, 115u8, 95u8, 114u8, 100u8, 0u8];
}
use __globals::drv_name;

// source line 142
unsafe extern "C" fn cam_sfe_bus_rd_pxls_to_bytes(mut pxls: u32, mut fmt: u32, mut bytes: *mut u32) {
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
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_pxls_to_bytes\0".as_ptr()) as *const u8), (183 as i32), ((b"Invalid unpacker_fmt:%d\0".as_ptr()) as *const u8), fmt);
 };
            break '__kf_sw_1;
        },
    }
}

// source line 189
unsafe extern "C" fn cam_sfe_bus_get_unpacker_fmt(mut unpack_fmt: u32) -> u32 {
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

// source line 237
unsafe extern "C" fn cam_sfe_bus_get_bus_rd_res_id(mut res_type: u32) -> u32 {
    match ((res_type) as i128) {
        20481 => '__kf_sw_1: {
            return (0 as u32);
        },
        20482 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        20483 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 251
unsafe extern "C" fn cam_sfe_bus_get_num_rm(mut res_type: u32) -> i32 {
    match ((res_type) as i128) {
        0 | 1 | 2 => '__kf_sw_1: {
            return (1 as i32);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_get_num_rm\0".as_ptr()) as *const u8), (260 as i32), ((b"Unsupported resource_type %u\0".as_ptr()) as *const u8), res_type);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 265
unsafe extern "C" fn cam_sfe_bus_get_rm_idx(mut sfe_bus_rd_res_id: u32, mut plane: u32) -> i32 {
    let mut rm_idx: i32 = ((1 as i32)).wrapping_neg();
    match ((sfe_bus_rd_res_id) as i128) {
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
        1 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_3: {
                    rm_idx = (1 as i32);
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    break '__kf_sw_3;
                },
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_4: {
                    rm_idx = (2 as i32);
                    break '__kf_sw_4;
                },
                _ => '__kf_sw_4: {
                    break '__kf_sw_4;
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

// source line 306
unsafe extern "C" fn cam_sfe_bus_rd_get_evt_payload(mut common_data: *mut cam_sfe_bus_rd_common_data, mut evt_payload: *mut *mut cam_sfe_bus_rd_irq_evt_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        rc = (0 as i32);
        spin_lock((((&raw mut (*(common_data)).spin_lock)) as *mut spinlock));
        if (list_empty((((((&raw mut (*(common_data)).free_payload_list)) as *mut list_head)) as *const list_head))) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_rd_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_get_evt_payload\0".as_ptr()) as *const u8), (316 as i32), ((b"No free BUS RD event payload\0".as_ptr()) as *const u8));
 };
 };
            (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_irq_evt_payload);
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (*(evt_payload)) = { {
}
((((((((*((((&raw mut (*(common_data)).free_payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_sfe_bus_rd_irq_evt_payload) };
        list_del_init((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head));
    } // label: done
    spin_unlock((((&raw mut (*(common_data)).spin_lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 331
unsafe extern "C" fn cam_sfe_bus_rd_put_evt_payload(mut common_data: *mut cam_sfe_bus_rd_common_data, mut evt_payload: *mut *mut cam_sfe_bus_rd_irq_evt_payload) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (!(!(common_data).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_put_evt_payload\0".as_ptr()) as *const u8), (338 as i32), ((b"Invalid param common_data NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_irq_evt_payload))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_put_evt_payload\0".as_ptr()) as *const u8), (343 as i32), ((b"No payload to put\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { memset((((*(evt_payload))) as *mut core::ffi::c_void), (0 as i32), (88u64)) };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(common_data)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head), (((&raw mut (*(common_data)).free_payload_list)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(common_data)).spin_lock)) as *mut spinlock), flags);
    (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_irq_evt_payload);
    return (0 as i32);
}

// source line 357
unsafe extern "C" fn cam_sfe_bus_rd_handle_irq(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    let mut rc: i32 = (0 as i32);
    bus_priv = (((*(th_payload)).handler_priv) as *mut cam_sfe_bus_rd_priv);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_handle_irq\0".as_ptr()) as *const u8), (365 as i32), ((b"Top Bus RD IRQ Received\0".as_ptr()) as *const u8));
 };
}
 };
    rc = ((cam_irq_controller_handle_irq(((evt_id) as i32), ((*(bus_priv)).common_data).bus_irq_controller, (0 as i32))) as i32);
    return (if ((rc) == ((1 as i32))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 373
unsafe extern "C" fn cam_sfe_bus_rd_print_dimensions(mut bus_rd_res_id: u32, mut bus_rd_priv: *mut cam_sfe_bus_rd_priv) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut rm_data: *mut cam_sfe_bus_rd_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
    let mut common_data: *mut cam_sfe_bus_rd_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_common_data);
    rsrc_node = (((((((&raw mut (*(bus_rd_priv)).sfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((bus_rd_res_id) as isize))) as *mut cam_isp_resource_node);
    rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_sfe_bus_rd_data);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_rm))) { break '__kf_loop_1; }
            rm_data = (((*((*((((&raw mut (*(rsrc_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
            if (!(!(rm_data).is_null())) {
                { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_rd_print_dimensions\0".as_ptr()) as *const u8), (390 as i32), ((b"Unsupported SFE RD %d\0".as_ptr()) as *const u8), bus_rd_res_id);
 };
                continue '__kf_loop_1;
            }
            common_data = (*(rm_data)).common_data;
            { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_rd_print_dimensions\0".as_ptr()) as *const u8), (399 as i32), ((b"SFE: %u RD: %u res_id: 0x%x width: %d height: %d stride: %d unpacker: 0x%x addr: 0x%x\0".as_ptr()) as *const u8), ((*(bus_rd_priv)).common_data).core_index, i, (*(rsrc_node)).res_id, (*(rm_data)).width, (*(rm_data)).height, (*(rm_data)).stride, (*(rm_data)).unpacker_cfg, cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).image_addr) as isize) as *mut core::ffi::c_void)));
 };
        }
    }
    return (0 as i32);
}

// source line 405
unsafe extern "C" fn cam_sfe_bus_rd_print_constraint_error(mut bus_priv: *mut cam_sfe_bus_rd_priv, mut cons_err: u32, mut rm_name: *mut u8, mut bus_rd_resc_type: u32) {
    let mut cons_err_info: *mut cam_sfe_bus_rd_constraint_error_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_constraint_error_info);
    let mut i: i32 = 0 as i32;
    cons_err_info = (*((*(bus_priv)).bus_rd_hw_info)).constraint_error_info;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cons_err_info)).num_cons_err))) { break '__kf_loop_1; }
            if (((((*((*(cons_err_info)).constraint_error_list).wrapping_offset((i) as isize))).bitmask) & (cons_err))) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_print_constraint_error\0".as_ptr()) as *const u8), (416 as i32), ((b"RD resource type: RDI%u, Read master: %s, Error_desc: %s\0".as_ptr()) as *const u8), bus_rd_resc_type, rm_name, ((*((*(cons_err_info)).constraint_error_list).wrapping_offset((i) as isize))).error_desc);
 };
            }
        }
    }
}

// source line 420
unsafe extern "C" fn cam_sfe_bus_rd_get_constraint_error(mut bus_priv: *mut cam_sfe_bus_rd_priv, mut constraint_err_status: u32) {
    let mut sfe_bus_rd: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut sfe_bus_rd_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut rm_rsrc_data: *mut cam_sfe_bus_rd_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
    let mut bus_rd_resc_type: u32 = 0 as u32;
    let mut cons_err: u32 = 0 as u32;
    let mut rm_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(bus_priv)).num_bus_rd_resc))) { break '__kf_loop_1; }
            bus_rd_resc_type = ((*((((&raw mut (*((*(bus_priv)).bus_rd_hw_info)).sfe_bus_rd_info)) as *mut cam_sfe_bus_rd_info)).wrapping_offset((i) as isize))).sfe_bus_rd_type;
            if ((((bus_rd_resc_type) < ((0 as u32)))) || (((bus_rd_resc_type) >= ((((3 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_get_constraint_error\0".as_ptr()) as *const u8), (436 as i32), ((b"Invalid SFE RD resource type:%d\0".as_ptr()) as *const u8), bus_rd_resc_type);
 };
                return;
            }
            sfe_bus_rd = (((((((&raw mut (*(bus_priv)).sfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((bus_rd_resc_type) as isize))) as *mut cam_isp_resource_node);
            if (((!(!(sfe_bus_rd).is_null()))) || ((!(!((*(sfe_bus_rd)).res_priv).is_null())))) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_sfe_bus_rd_get_constraint_error\0".as_ptr()) as *const u8), (442 as i32), ((b"SFE bus rd:%d in resc node or data is NULL\0".as_ptr()) as *const u8), i);
 };
}
 };
                continue '__kf_loop_1;
            }
            sfe_bus_rd_data = (((*(sfe_bus_rd)).res_priv) as *mut cam_sfe_bus_rd_data);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(sfe_bus_rd_data)).num_rm))) { break '__kf_loop_2; }
                    rm_rsrc_data = (((*((*((((&raw mut (*(sfe_bus_rd_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((j) as isize)))).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
                    if (!(!(rm_rsrc_data).is_null())) {
                        continue '__kf_loop_2;
                    }
                    if (!((((((constraint_err_status) as u64)) & ((((1 as u64)) << (((*(rm_rsrc_data)).index) as u32))))) != 0)) {
                        continue '__kf_loop_2;
                    }
                    rm_name = (((&raw mut (*((*((((&raw mut (*(sfe_bus_rd_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((j) as isize)))).res_name)) as *mut u8);
                    cons_err = cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*((*(rm_rsrc_data)).hw_regs)).debug_status_0) as isize) as *mut core::ffi::c_void));
                    if (!((cons_err) != 0)) {
                        continue '__kf_loop_2;
                    }
                    cam_sfe_bus_rd_print_constraint_error(bus_priv, cons_err, rm_name, bus_rd_resc_type);
                }
            }
        }
    }
}

// source line 468
unsafe extern "C" fn cam_sfe_bus_acquire_rm(mut bus_rd_priv: *mut cam_sfe_bus_rd_priv, mut tasklet: *mut core::ffi::c_void, mut ctx: *mut core::ffi::c_void, mut sfe_bus_rd_res_id: u32, mut plane: u32, mut rm_res: *mut *mut cam_isp_resource_node, mut unpacker_fmt: u32) -> i32 {
    let mut rm_idx: u32 = (0 as u32);
    let mut rm_res_local: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_rd_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
    (*(rm_res)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    rm_idx = ((cam_sfe_bus_get_rm_idx(sfe_bus_rd_res_id, plane)) as u32);
    if ((((rm_idx) < ((0 as u32)))) || (((rm_idx) >= ((*(bus_rd_priv)).num_client)))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_rm\0".as_ptr()) as *const u8), (486 as i32), ((b"Unsupported SFE RM:%d plane:%d\0".as_ptr()) as *const u8), sfe_bus_rd_res_id, plane);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rm_res_local = (((((((&raw mut (*(bus_rd_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((rm_idx) as isize))) as *mut cam_isp_resource_node);
    if (((*(rm_res_local)).res_state) != ((((1 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_acquire_rm\0".as_ptr()) as *const u8), (494 as i32), ((b"SFE:%u RM:%u res not available state:%d\0".as_ptr()) as *const u8), ((*(bus_rd_priv)).common_data).core_index, rm_idx, (*(rm_res_local)).res_state);
 };
}
 };
        return ((114 as i32)).wrapping_neg();
    }
    (*(rm_res_local)).res_state = (((2 as i32)) as u32);
    (*(rm_res_local)).tasklet_info = tasklet;
    rsrc_data = (((*(rm_res_local)).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
    (*(rsrc_data)).ctx = ctx;
    (*(rsrc_data)).unpacker_cfg = cam_sfe_bus_get_unpacker_fmt(unpacker_fmt);
    if (((*(rsrc_data)).unpacker_cfg) == ((((19 as i32)) as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_rm\0".as_ptr()) as *const u8), (506 as i32), ((b"SFE:%u RM:%u Invalid unpacker fmt:%u\0".as_ptr()) as *const u8), ((*(bus_rd_priv)).common_data).core_index, rm_idx, unpacker_fmt);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(rsrc_data)).latency_buf_allocation = (*(bus_rd_priv)).latency_buf_allocation;
    (*(rsrc_data)).enable_caching = ((0 as i32)) != 0;
    (*(rsrc_data)).enable_disable_cfg_done = ((0 as i32)) != 0;
    (*(rsrc_data)).offset = (0 as u32);
    (*(rsrc_data)).cache_cfg = (((32 as i32)) as u32);
    (*(rm_res)) = rm_res_local;
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_acquire_rm\0".as_ptr()) as *const u8), (521 as i32), ((b"SFE:%d RM:%d Acquired\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index);
 };
}
 };
    return (0 as i32);
}

// source line 525
unsafe extern "C" fn cam_sfe_bus_release_rm(mut bus_priv: *mut core::ffi::c_void, mut rm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_sfe_bus_rd_rm_resource_data = (((*(rm_res)).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
    (*(rsrc_data)).width = (0 as u32);
    (*(rsrc_data)).height = (0 as u32);
    (*(rsrc_data)).stride = (0 as u32);
    (*(rsrc_data)).format = (0 as u32);
    (*(rsrc_data)).unpacker_cfg = (0 as u32);
    (*(rsrc_data)).burst_len = (0 as u32);
    (*(rsrc_data)).en_cfg = (0 as u32);
    (*(rsrc_data)).enable_caching = ((0 as i32)) != 0;
    (*(rsrc_data)).offset = (0 as u32);
    (*(rm_res)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(rm_res)).res_state = (((1 as i32)) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_release_rm\0".as_ptr()) as *const u8), (545 as i32), ((b"SFE:%d RM:%d released\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index);
 };
}
 };
    return (0 as i32);
}

// source line 549
unsafe extern "C" fn cam_sfe_bus_start_rm(mut rm_res: *mut cam_isp_resource_node) -> i32 {
    let mut width_in_bytes: u32 = (0 as u32);
    let mut rm_data: *mut cam_sfe_bus_rd_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
    let mut common_data: *mut cam_sfe_bus_rd_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_common_data);
    let mut core_cfg_mask: u32 = 0 as u32;
    rm_data = (((*(rm_res)).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
    common_data = (*(rm_data)).common_data;
    cam_sfe_bus_rd_pxls_to_bytes((*(rm_data)).width, (*(rm_data)).unpacker_cfg, (((&raw mut (width_in_bytes))) as *mut u32));
    cam_io_w_mb(width_in_bytes, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).buf_width) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*(rm_data)).height, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).buf_height) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*(rm_data)).stride, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).stride) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*(rm_data)).unpacker_cfg, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).unpacker_cfg) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*(rm_data)).latency_buf_allocation, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).latency_buf_allocation) as isize) as *mut core::ffi::c_void));
    if (!((*(rm_data)).enable_disable_cfg_done)) {
        core_cfg_mask = (((1 as u64)) as u32);
        if (*(common_data)).cons_chk_en_avail {
            { let __old = core_cfg_mask; let __nv = (__old | ((((4 as u64)) as u32))); core_cfg_mask = __nv; __nv };
        }
        cam_io_w_mb(core_cfg_mask, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).cfg) as isize) as *mut core::ffi::c_void));
    }
    cam_io_w_mb((*(common_data)).cons_chk_en_val, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).debug_status_cfg) as isize) as *mut core::ffi::c_void));
    (*(rm_res)).res_state = (((4 as i32)) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_start_rm\0".as_ptr()) as *const u8), (593 as i32), ((b"Start SFE:%d RM:%d offset:0x%X width:%d [in bytes: %u] height:%d unpack_fmt:%d stride:%d latency_buf_alloc:%u\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (*(rm_data)).offset, (*(rm_data)).width, width_in_bytes, (*(rm_data)).height, (*(rm_data)).unpacker_cfg, (*(rm_data)).stride, (*(rm_data)).latency_buf_allocation);
 };
}
 };
    return (0 as i32);
}

// source line 598
unsafe extern "C" fn cam_sfe_bus_stop_rm(mut rm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_sfe_bus_rd_rm_resource_data = (((*(rm_res)).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
    let mut common_data: *mut cam_sfe_bus_rd_common_data = (*(rsrc_data)).common_data;
    cam_io_w_mb((0 as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).cfg) as isize) as *mut core::ffi::c_void));
    (*(rm_res)).res_state = (((2 as i32)) as u32);
    (*(rsrc_data)).enable_disable_cfg_done = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_stop_rm\0".as_ptr()) as *const u8), (612 as i32), ((b"SFE:%d RM:%d stopped\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index);
 };
}
 };
    return (0 as i32);
}

// source line 617
unsafe extern "C" fn cam_sfe_bus_init_rm_resource(mut index: u32, mut bus_rd_priv: *mut cam_sfe_bus_rd_priv, mut bus_rd_hw_info: *mut cam_sfe_bus_rd_hw_info, mut rm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_sfe_bus_rd_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
    let mut name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((96u64), (3264 as u32), ((b"cam_sfe_bus_init_rm_resource\0".as_ptr()) as *const u8), (626 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((96u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((96u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sfe_bus_rd_rm_resource_data);
    if (!(!(rsrc_data).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_init_rm_resource\0".as_ptr()) as *const u8), (629 as i32), ((b"Failed to alloc SFE:%d RM res priv\0".as_ptr()) as *const u8), ((*(bus_rd_priv)).common_data).core_index);
 };
}
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(rm_res)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(rsrc_data)).index = index;
    (*(rsrc_data)).hw_regs = (((((((&raw mut (*(bus_rd_hw_info)).bus_client_reg)) as *mut cam_sfe_bus_rd_reg_offset_bus_client)).wrapping_offset((index) as isize))) as *mut cam_sfe_bus_rd_reg_offset_bus_client);
    (*(rsrc_data)).common_data = (((&raw mut (*(bus_rd_priv)).common_data)) as *mut cam_sfe_bus_rd_common_data);
    (*(rm_res)).res_state = (((1 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(rm_res)).list)) as *mut list_head));
    (*(rm_res)).start = Some(cam_sfe_bus_start_rm);
    (*(rm_res)).stop = Some(cam_sfe_bus_stop_rm);
    (*(rm_res)).hw_intf = ((*(bus_rd_priv)).common_data).hw_intf;
    name = ((*((((&raw mut (*((*(bus_rd_priv)).bus_rd_hw_info)).bus_client_reg)) as *mut cam_sfe_bus_rd_reg_offset_bus_client)).wrapping_offset((index) as isize))).name;
    if !(name).is_null() {
        scnprintf((((&raw mut (*(rm_res)).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), name);
    }
    return (0 as i32);
}

// source line 652
unsafe extern "C" fn cam_sfe_bus_deinit_rm_resource(mut rm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_sfe_bus_rd_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
    (*(rm_res)).res_state = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(rm_res)).list)) as *mut list_head));
    (*(rm_res)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(rm_res)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(rm_res)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(rm_res)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(rm_res)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    rsrc_data = (((*(rm_res)).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
    (*(rm_res)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(rsrc_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 675
unsafe extern "C" fn cam_sfe_bus_rd_out_done_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut sfe_rd: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut evt_payload: *mut cam_sfe_bus_rd_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_irq_evt_payload);
    sfe_rd = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    if (!(!(sfe_rd).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_rd_out_done_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_out_done_top_half\0".as_ptr()) as *const u8), (686 as i32), ((b"No SFE RD resource\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(sfe_rd)).res_priv) as *mut cam_sfe_bus_rd_data);
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_out_done_top_half\0".as_ptr()) as *const u8), (694 as i32), ((b"SFE:%d Bus IRQ status_0: 0x%X\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    rc = cam_sfe_bus_rd_get_evt_payload((*(rsrc_data)).common_data, (((&raw mut (evt_payload))) as *mut *mut cam_sfe_bus_rd_irq_evt_payload));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_rd_out_done_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (3 as i32), ((b"cam_sfe_bus_rd_out_done_top_half\0".as_ptr()) as *const u8), (702 as i32), ((b"Failed to get payload for SFE:%d Bus IRQ status_0: 0x%X status_1: 0x%X\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
 };
        return rc;
    }
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    (*(evt_payload)).core_index = (*((*(rsrc_data)).common_data)).core_index;
    (*(evt_payload)).evt_id = evt_id;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_1; }
            (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize));
        }
    }
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 718
unsafe extern "C" fn cam_sfe_bus_rd_out_done_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut status: u32 = (0 as u32);
    let mut sfe_rd: *mut cam_isp_resource_node = ((handler_priv) as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_rd_data = (((*(sfe_rd)).res_priv) as *mut cam_sfe_bus_rd_data);
    let mut evt_payload: *mut cam_sfe_bus_rd_irq_evt_payload = ((evt_payload_priv) as *mut cam_sfe_bus_rd_irq_evt_payload);
    status = (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    cam_sfe_bus_rd_put_evt_payload((*(rsrc_data)).common_data, (((&raw mut (evt_payload))) as *mut *mut cam_sfe_bus_rd_irq_evt_payload));
    if (((((status) as u64)) & ((2 as u64)))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_out_done_bottom_half\0".as_ptr()) as *const u8), (733 as i32), ((b"Received SFE:%d BUS RD RUP\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index);
 };
}
 };
    }
    if (((((status) as u64)) & ((4 as u64)))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_out_done_bottom_half\0".as_ptr()) as *const u8), (737 as i32), ((b"Received SFE:%d BUS RD0 BUF DONE\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index);
 };
}
 };
    }
    if (((((status) as u64)) & ((8 as u64)))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_out_done_bottom_half\0".as_ptr()) as *const u8), (741 as i32), ((b"Received SFE:%d BUS RD1 BUF DONE\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index);
 };
}
 };
    }
    if (((((status) as u64)) & ((16 as u64)))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_out_done_bottom_half\0".as_ptr()) as *const u8), (745 as i32), ((b"Received SFE:%d BUS RD2 BUF DONE\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index);
 };
}
 };
    }
    return rc;
}

// source line 750
unsafe extern "C" fn cam_sfe_bus_rd_handle_err_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    let mut evt_payload: *mut cam_sfe_bus_rd_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_irq_evt_payload);
    bus_priv = (((*(th_payload)).handler_priv) as *mut cam_sfe_bus_rd_priv);
    rc = cam_sfe_bus_rd_get_evt_payload((((&raw mut (*(bus_priv)).common_data)) as *mut cam_sfe_bus_rd_common_data), (((&raw mut (evt_payload))) as *mut *mut cam_sfe_bus_rd_irq_evt_payload));
    if (rc) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_1; }
            (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize));
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_handle_err_irq_top_half\0".as_ptr()) as *const u8), (768 as i32), ((b"SFE:%d Bus RD IRQ status_%d: 0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize)));
 };
}
 };
        }
    }
    (*(evt_payload)).constraint_violation = cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).cons_violation_status) as isize) as *mut core::ffi::c_void));
    if (((((((*(bus_priv)).common_data).irq_err_mask) as u64)) & ((2147483648 as u64)))) != 0 {
        (*(evt_payload)).ccif_violation = cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).ccif_violation_status) as isize) as *mut core::ffi::c_void));
    }
    cam_irq_controller_disable_all(((*(bus_priv)).common_data).bus_irq_controller);
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 788
unsafe extern "C" fn cam_sfe_bus_rd_get_err_port_info(mut bus_priv: *mut cam_sfe_bus_rd_priv, mut err_status: u32, mut rsrc_data_priv: *mut *mut core::ffi::c_void, mut err_res_id: *mut u32) -> i32 {
    let mut rm_rsrc_data: *mut cam_sfe_bus_rd_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
    let mut sfe_bus_rd: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut sfe_bus_rd_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut bus_rd_resc_type: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(bus_priv)).num_bus_rd_resc))) { break '__kf_loop_1; }
            bus_rd_resc_type = ((*((((&raw mut (*((*(bus_priv)).bus_rd_hw_info)).sfe_bus_rd_info)) as *mut cam_sfe_bus_rd_info)).wrapping_offset((i) as isize))).sfe_bus_rd_type;
            if ((((bus_rd_resc_type) < ((0 as u32)))) || (((bus_rd_resc_type) >= ((((3 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_get_err_port_info\0".as_ptr()) as *const u8), (803 as i32), ((b"Invalid SFE RD resource type:%d\0".as_ptr()) as *const u8), bus_rd_resc_type);
 };
                return ((22 as i32)).wrapping_neg();
            }
            sfe_bus_rd = (((((((&raw mut (*(bus_priv)).sfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((bus_rd_resc_type) as isize))) as *mut cam_isp_resource_node);
            if (((!(!(sfe_bus_rd).is_null()))) || ((!(!((*(sfe_bus_rd)).res_priv).is_null())))) {
                continue '__kf_loop_1;
            }
            if (((*(sfe_bus_rd)).res_state) != ((((4 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            sfe_bus_rd_data = (((*(sfe_bus_rd)).res_priv) as *mut cam_sfe_bus_rd_data);
            (*(rsrc_data_priv)) = (*(sfe_bus_rd_data)).r#priv;
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(sfe_bus_rd_data)).num_rm))) { break '__kf_loop_2; }
                    rm_rsrc_data = (((*((*((((&raw mut (*(sfe_bus_rd_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((j) as isize)))).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
                    if (!(!(rm_rsrc_data).is_null())) {
                        continue '__kf_loop_2;
                    }
                    if (((((err_status) as u64)) & ((((1 as u64)) << (((*(rm_rsrc_data)).index) as u32))))) != 0 {
                        (*(err_res_id)) = (*(sfe_bus_rd)).res_id;
                        return (0 as i32);
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 830
unsafe extern "C" fn cam_sfe_bus_rd_handle_err_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut evt_payload: *mut cam_sfe_bus_rd_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_irq_evt_payload);
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    let mut common_data: *mut cam_sfe_bus_rd_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_common_data);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
    let mut status: u32 = (0 as u32);
    let mut violation_status: u32 = (0 as u32);
    let mut rsrc_data_priv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut bus_rd_res_id: u32 = (((3 as i32)) as u32);
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    bus_priv = ((handler_priv) as *mut cam_sfe_bus_rd_priv);
    evt_payload = ((evt_payload_priv) as *mut cam_sfe_bus_rd_irq_evt_payload);
    common_data = (((&raw mut (*(bus_priv)).common_data)) as *mut cam_sfe_bus_rd_common_data);
    status = (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if (!((((status) & (((*(bus_priv)).common_data).irq_err_mask))) != 0)) {
        return (0 as i32);
    }
    if (((((status) as u64)) & ((1 as u64)))) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (859 as i32), ((b"SFE:[%u] Constraint Violation occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (((*(evt_payload)).ts).mono_time).tv_sec, (((*(evt_payload)).ts).mono_time).tv_nsec);
 };
        cam_sfe_bus_rd_get_constraint_error(bus_priv, (*(evt_payload)).constraint_violation);
    }
    if (((((status) as u64)) & ((2147483648 as u64)))) != 0 {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (867 as i32), ((b"SFE:[%d] CCIF Violation occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (((*(evt_payload)).ts).mono_time).tv_sec, (((*(evt_payload)).ts).mono_time).tv_nsec);
 };
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (868 as i32), ((b"Violation status 0x%x\0".as_ptr()) as *const u8), (*(evt_payload)).ccif_violation);
 };
    }
    violation_status = (((*(evt_payload)).constraint_violation) | ((*(evt_payload)).ccif_violation));
    cam_sfe_bus_rd_put_evt_payload(common_data, (((&raw mut (evt_payload))) as *mut *mut cam_sfe_bus_rd_irq_evt_payload));
    rc = cam_sfe_bus_rd_get_err_port_info(bus_priv, violation_status, (((&raw mut (rsrc_data_priv))) as *mut *mut core::ffi::c_void), (((&raw mut (bus_rd_res_id))) as *mut u32));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (879 as i32), ((b"Failed to get err port info, violation_status = 0x%x\0".as_ptr()) as *const u8), violation_status);
 };
    }
    if (!(((*(common_data)).event_cb).is_some())) {
        return (0 as i32);
    }
    (evt_info).hw_type = (((7 as i32)) as u32);
    (evt_info).hw_idx = ((*(bus_priv)).common_data).core_index;
    (evt_info).res_type = (((11 as i32)) as u32);
    (evt_info).res_id = bus_rd_res_id;
    (err_evt_info).err_type = (((3 as i32)) as u32);
    (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
    if (!(!(rsrc_data_priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_sfe_bus_rd_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (894 as i32), ((b"SFE:[%d] bus rd error notification failed, cb data is NULL\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (((*(common_data)).event_cb).unwrap_unchecked())(rsrc_data_priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 904
unsafe extern "C" fn cam_sfe_bus_subscribe_error_irq(mut bus_priv: *mut cam_sfe_bus_rd_priv) -> i32 {
    let mut sfe_top_irq_mask: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut bus_rd_err_irq_mask: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    (*((((&raw mut (sfe_top_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1 as i32)) << (((*(bus_priv)).top_irq_shift) as u32))) as u32);
    (*(bus_priv)).irq_handle = cam_irq_controller_subscribe_irq(((*(bus_priv)).common_data).sfe_irq_controller, (0 as u32), (((&raw mut (sfe_top_irq_mask))) as *mut u32), ((bus_priv) as *mut core::ffi::c_void), Some(cam_sfe_bus_rd_handle_irq), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32));
    if (((*(bus_priv)).irq_handle) < ((1 as i32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_subscribe_error_irq\0".as_ptr()) as *const u8), (926 as i32), ((b"Failed to subscribe TOP IRQ for BUS RD\0".as_ptr()) as *const u8));
 };
        (*(bus_priv)).irq_handle = (0 as i32);
        return ((14 as i32)).wrapping_neg();
    }
    cam_irq_controller_register_dependent(((*(bus_priv)).common_data).sfe_irq_controller, ((*(bus_priv)).common_data).bus_irq_controller, (((&raw mut (sfe_top_irq_mask))) as *mut u32));
    if (((*(bus_priv)).tasklet_info) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        (*((((&raw mut (bus_rd_err_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(bus_priv)).common_data).irq_err_mask;
        (*(bus_priv)).error_irq_handle = cam_irq_controller_subscribe_irq(((*(bus_priv)).common_data).bus_irq_controller, (0 as u32), (((&raw mut (bus_rd_err_irq_mask))) as *mut u32), ((bus_priv) as *mut core::ffi::c_void), Some(cam_sfe_bus_rd_handle_err_irq_top_half), Some(cam_sfe_bus_rd_handle_err_irq_bottom_half), (*(bus_priv)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(bus_priv)).error_irq_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_subscribe_error_irq\0".as_ptr()) as *const u8), (949 as i32), ((b"Failed to subscribe error IRQ\0".as_ptr()) as *const u8));
 };
            (*(bus_priv)).error_irq_handle = (0 as i32);
            return ((14 as i32)).wrapping_neg();
        }
    }
    ((*(bus_priv)).common_data).err_irq_subscribe = ((1 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_subscribe_error_irq\0".as_ptr()) as *const u8), (956 as i32), ((b"BUS RD error irq subscribed\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 960
unsafe extern "C" fn cam_sfe_bus_rd_get_secure_mode(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut secure_mode: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut rsrc_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut mode: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    rsrc_data = (((*((*(secure_mode)).res)).res_priv) as *mut cam_sfe_bus_rd_data);
    mode = (((*(secure_mode)).data) as *mut u32);
    (*(mode)) = (((if (((*(rsrc_data)).secure_mode) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32);
    return (0 as i32);
}

// source line 976
unsafe extern "C" fn cam_sfe_bus_acquire_bus_rd(mut bus_priv: *mut core::ffi::c_void, mut acquire_args: *mut core::ffi::c_void, mut args_size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut bus_rd_res_id: u32 = 0 as u32;
    let mut num_rm: i32 = 0 as i32;
    let mut bus_rd_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    let mut acq_args: *mut cam_sfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_acquire_args);
    let mut bus_rd_acquire_args: *mut cam_sfe_hw_sfe_bus_rd_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_hw_sfe_bus_rd_acquire_args);
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    '__lbl_release_rm: {
        rc = ((19 as i32)).wrapping_neg();
        bus_rd_priv = ((bus_priv) as *mut cam_sfe_bus_rd_priv);
        acq_args = ((acquire_args) as *mut cam_sfe_acquire_args);
        rsrc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
        rsrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
        if (((!(!(bus_priv).is_null()))) || ((!(!(acquire_args).is_null())))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_bus_rd\0".as_ptr()) as *const u8), (991 as i32), ((b"Invalid Param\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        bus_rd_acquire_args = ((cam_sfe_acquire_args::__fld_ptr_sfe_rd(((acq_args) as *mut cam_sfe_acquire_args))) as *mut cam_sfe_hw_sfe_bus_rd_acquire_args);
        bus_rd_res_id = cam_sfe_bus_get_bus_rd_res_id((*(bus_rd_acquire_args)).res_id);
        if ((bus_rd_res_id) == ((((3 as i32)) as u32))) {
            return ((19 as i32)).wrapping_neg();
        }
        num_rm = cam_sfe_bus_get_num_rm(bus_rd_res_id);
        if ((num_rm) < ((1 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
        rsrc_node = (((((((&raw mut (*(bus_rd_priv)).sfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((bus_rd_res_id) as isize))) as *mut cam_isp_resource_node);
        if (((*(rsrc_node)).res_state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_bus_rd\0".as_ptr()) as *const u8), (1010 as i32), ((b"SFE:%d RM:0x%x not available state:%d\0".as_ptr()) as *const u8), ((*(bus_rd_priv)).common_data).core_index, (*(acq_args)).rsrc_type, (*(rsrc_node)).res_state);
 };
            return ((16 as i32)).wrapping_neg();
        }
        (*(rsrc_node)).res_id = (*(bus_rd_acquire_args)).res_id;
        rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_sfe_bus_rd_data);
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_acquire_bus_rd\0".as_ptr()) as *const u8), (1018 as i32), ((b"SFE:%d acquire RD type:0x%x res_id 0x%x\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(acq_args)).rsrc_type, (*(rsrc_node)).res_id);
 };
}
 };
        (*(rsrc_data)).num_rm = ((num_rm) as u32);
        (*(rsrc_node)).tasklet_info = (*(acq_args)).tasklet;
        (*(bus_rd_priv)).tasklet_info = (*(acq_args)).tasklet;
        (*(rsrc_node)).cdm_ops = (((*(bus_rd_acquire_args)).cdm_ops) as *mut core::ffi::c_void);
        (*(rsrc_data)).cdm_util_ops = (*(bus_rd_acquire_args)).cdm_ops;
        (*((*(rsrc_data)).common_data)).event_cb = (*(acq_args)).event_cb;
        (*(rsrc_data)).r#priv = (*(acq_args)).r#priv;
        (*(rsrc_data)).is_offline = (*(bus_rd_acquire_args)).is_offline;
        (*(rsrc_data)).bus_priv = bus_rd_priv;
        if (!((*(rsrc_data)).is_offline)) {
            (*(rsrc_data)).fs_sync_enable = (((1 as i32)) as u32);
        }
        if (!(((*(rsrc_data)).secure_mode) != 0)) {
            (*(rsrc_data)).secure_mode = (((*(bus_rd_acquire_args)).secure_mode) as u32);
        } else {
            if (((*(rsrc_data)).secure_mode) != ((((*(bus_rd_acquire_args)).secure_mode) as u32))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_bus_rd\0".as_ptr()) as *const u8), (1042 as i32), ((b"Current Mode %u Requesting Mode %u\0".as_ptr()) as *const u8), (*(rsrc_data)).secure_mode, (((*(bus_rd_acquire_args)).secure_mode) as i32));
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_rm))) { break '__kf_loop_1; }
                rc = cam_sfe_bus_acquire_rm(bus_rd_priv, (*(acq_args)).tasklet, (*(acq_args)).r#priv, bus_rd_res_id, ((i) as u32), (((((((&raw mut (*(rsrc_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut *mut cam_isp_resource_node), (*(bus_rd_acquire_args)).unpacker_fmt);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_acquire_bus_rd\0".as_ptr()) as *const u8), (1058 as i32), ((b"SFE:%d RM:%d acquire failed rc:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, bus_rd_res_id, rc);
 };
                    break '__lbl_release_rm;
                }
            }
        }
        (*(rsrc_node)).res_state = (((2 as i32)) as u32);
        (*(bus_rd_acquire_args)).rsrc_node = rsrc_node;
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_acquire_bus_rd\0".as_ptr()) as *const u8), (1067 as i32), ((b"SFE:%d acquire RD 0x%x successful\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(acq_args)).rsrc_type);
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
            cam_sfe_bus_release_rm(((bus_rd_priv) as *mut core::ffi::c_void), (*((((&raw mut (*(rsrc_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)));
        }
    }
    return rc;
    0 as i32
}

// source line 1076
unsafe extern "C" fn cam_sfe_bus_release_bus_rd(mut bus_priv: *mut core::ffi::c_void, mut release_args: *mut core::ffi::c_void, mut args_size: u32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut sfe_bus_rd: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    if (((!(!(bus_priv).is_null()))) || ((!(!(release_args).is_null())))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_release_bus_rd\0".as_ptr()) as *const u8), (1085 as i32), ((b"Invalid input bus_priv %pK release_args %pK\0".as_ptr()) as *const u8), bus_priv, release_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    sfe_bus_rd = ((release_args) as *mut cam_isp_resource_node);
    rsrc_data = (((*(sfe_bus_rd)).res_priv) as *mut cam_sfe_bus_rd_data);
    if (((*(sfe_bus_rd)).res_state) != ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_release_bus_rd\0".as_ptr()) as *const u8), (1096 as i32), ((b"SFE:%d RD type:0x%x invalid resource state:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(sfe_bus_rd)).res_id, (*(sfe_bus_rd)).res_state);
 };
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rsrc_data)).num_rm))) { break '__kf_loop_1; }
            cam_sfe_bus_release_rm(bus_priv, (*((((&raw mut (*(rsrc_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)));
        }
    }
    (*(rsrc_data)).num_rm = (0 as u32);
    (*(sfe_bus_rd)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(sfe_bus_rd)).cdm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(rsrc_data)).cdm_util_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    (*(rsrc_data)).secure_mode = (0 as u32);
    if (((*(sfe_bus_rd)).res_state) == ((((2 as i32)) as u32))) {
        (*(sfe_bus_rd)).res_state = (((1 as i32)) as u32);
    }
    return (0 as i32);
}

// source line 1114
unsafe extern "C" fn cam_sfe_bus_start_bus_rd(mut hw_priv: *mut core::ffi::c_void, mut stop_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    let mut i: i32 = 0 as i32;
    let mut buf_done_shift: u32 = (((2 as i32)) as u32);
    let mut bus_rd_done_irq_mask: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut sfe_bus_rd: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    let mut common_data: *mut cam_sfe_bus_rd_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_common_data);
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_start_bus_rd\0".as_ptr()) as *const u8), (1126 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    sfe_bus_rd = ((hw_priv) as *mut cam_isp_resource_node);
    rsrc_data = (((*(sfe_bus_rd)).res_priv) as *mut cam_sfe_bus_rd_data);
    bus_priv = (*(rsrc_data)).bus_priv;
    common_data = (*(rsrc_data)).common_data;
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_start_bus_rd\0".as_ptr()) as *const u8), (1136 as i32), ((b"SFE:%d start RD type:0x%x\0".as_ptr()) as *const u8), (*((*(common_data)).hw_intf)).hw_idx, (*(sfe_bus_rd)).res_id);
 };
}
 };
    if (((*(sfe_bus_rd)).res_state) != ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_start_bus_rd\0".as_ptr()) as *const u8), (1140 as i32), ((b"Invalid resource state:%d\0".as_ptr()) as *const u8), (*(sfe_bus_rd)).res_state);
 };
        return ((13 as i32)).wrapping_neg();
    }
    if (!(((*(bus_priv)).common_data).err_irq_subscribe)) {
        rc = cam_sfe_bus_subscribe_error_irq(bus_priv);
        if (rc) != 0 {
            return rc;
        }
    }
    if (!((*(rsrc_data)).is_offline)) {
        let mut if_cmd_val: u32 = (((*(rsrc_data)).fs_sync_enable) << (((*((*(bus_priv)).bus_rd_hw_info)).fs_sync_shift) as u32));
        cam_io_w_mb(if_cmd_val, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).input_if_cmd) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_start_bus_rd\0".as_ptr()) as *const u8), (1158 as i32), ((b"SFE:%d fs_sync for RD:0x%x configured with val: 0x%x\0".as_ptr()) as *const u8), (*((*(common_data)).hw_intf)).hw_idx, (*(sfe_bus_rd)).res_id, if_cmd_val);
 };
}
 };
    }
    if (((*(rsrc_data)).secure_mode) == ((((1 as i32)) as u32))) {
        cam_io_w_mb((((1 as i32)) as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).security_cfg) as isize) as *mut core::ffi::c_void));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_rm))) { break '__kf_loop_1; }
            rc = cam_sfe_bus_start_rm((*((((&raw mut (*(rsrc_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)));
        }
    }
    { let __lp = ((&raw mut (*(common_data)).sfe_debug_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u32))); *__lp = __nv; __nv };
    if ((((((*(common_data)).sfe_debug_cfg) as u64)) & ((8 as u64)))) != 0 {
        { let __lp = ((((((&raw mut (bus_rd_done_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (bus_rd_done_irq_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*(rsrc_data)).bus_rd_type).wrapping_add(buf_done_shift))) as u32))) as u32))); *__lp = __nv; __nv };
        (*(sfe_bus_rd)).irq_handle = cam_irq_controller_subscribe_irq((*(common_data)).bus_irq_controller, (((2 as i32)) as u32), (((&raw mut (bus_rd_done_irq_mask))) as *mut u32), ((sfe_bus_rd) as *mut core::ffi::c_void), Some(cam_sfe_bus_rd_out_done_top_half), Some(cam_sfe_bus_rd_out_done_bottom_half), (*(sfe_bus_rd)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(sfe_bus_rd)).irq_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_start_bus_rd\0".as_ptr()) as *const u8), (1194 as i32), ((b"Failed to subscribe RUP/BUF done IRQ\0".as_ptr()) as *const u8));
 };
            (*(sfe_bus_rd)).irq_handle = (0 as i32);
            return ((14 as i32)).wrapping_neg();
        }
    }
    (*(sfe_bus_rd)).res_state = (((4 as i32)) as u32);
    return rc;
}

// source line 1204
unsafe extern "C" fn cam_sfe_bus_stop_bus_rd(mut hw_priv: *mut core::ffi::c_void, mut stop_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut sfe_bus_rd: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_stop_bus_rd\0".as_ptr()) as *const u8), (1213 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    sfe_bus_rd = ((hw_priv) as *mut cam_isp_resource_node);
    rsrc_data = (((*(sfe_bus_rd)).res_priv) as *mut cam_sfe_bus_rd_data);
    bus_priv = (*(rsrc_data)).bus_priv;
    if (((((*(sfe_bus_rd)).res_state) == ((((1 as i32)) as u32)))) || ((((*(sfe_bus_rd)).res_state) == ((((2 as i32)) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_stop_bus_rd\0".as_ptr()) as *const u8), (1225 as i32), ((b"SFE: %d res_id: 0x%x state: %d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(sfe_bus_rd)).res_id, (*(sfe_bus_rd)).res_state);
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
            rc = cam_sfe_bus_stop_rm((*((((&raw mut (*(rsrc_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)));
        }
    }
    (*(sfe_bus_rd)).res_state = (((2 as i32)) as u32);
    if ((*(sfe_bus_rd)).irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*((*(rsrc_data)).common_data)).bus_irq_controller, (((*(sfe_bus_rd)).irq_handle) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_stop_bus_rd\0".as_ptr()) as *const u8), (1239 as i32), ((b"Failed to unsubscribe rup/buf done irq\0".as_ptr()) as *const u8));
 };
        }
        (*(sfe_bus_rd)).irq_handle = (0 as i32);
    }
    if ((*(bus_priv)).common_data).err_irq_subscribe {
        if ((*(bus_priv)).irq_handle) != 0 {
            rc = cam_irq_controller_unsubscribe_irq(((*(bus_priv)).common_data).sfe_irq_controller, (((*(bus_priv)).irq_handle) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_stop_bus_rd\0".as_ptr()) as *const u8), (1250 as i32), ((b"Failed to unsubscribe top irq\0".as_ptr()) as *const u8));
 };
            }
            (*(bus_priv)).irq_handle = (0 as i32);
            cam_irq_controller_unregister_dependent(((*(bus_priv)).common_data).sfe_irq_controller, ((*(bus_priv)).common_data).bus_irq_controller);
        }
        if ((*(bus_priv)).error_irq_handle) != 0 {
            rc = cam_irq_controller_unsubscribe_irq(((*(bus_priv)).common_data).bus_irq_controller, (((*(bus_priv)).error_irq_handle) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_stop_bus_rd\0".as_ptr()) as *const u8), (1262 as i32), ((b"Failed to unsubscribe error irq\0".as_ptr()) as *const u8));
 };
            }
            (*(bus_priv)).error_irq_handle = (0 as i32);
        }
        ((*(bus_priv)).common_data).err_irq_subscribe = ((0 as i32)) != 0;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_stop_bus_rd\0".as_ptr()) as *const u8), (1270 as i32), ((b"SFE:%d stopped Bus RD:0x%x\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(sfe_bus_rd)).res_id);
 };
}
 };
    return rc;
}

// source line 1274
unsafe extern "C" fn cam_sfe_bus_init_sfe_bus_read_resource(mut index: u32, mut bus_rd_priv: *mut cam_sfe_bus_rd_priv, mut bus_rd_hw_info: *mut cam_sfe_bus_rd_hw_info) -> i32 {
    let mut sfe_bus_rd: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut rc: i32 = (0 as i32);
    let mut sfe_bus_rd_resc_type: i32 = ((((*((((&raw mut (*(bus_rd_hw_info)).sfe_bus_rd_info)) as *mut cam_sfe_bus_rd_info)).wrapping_offset((index) as isize))).sfe_bus_rd_type) as i32);
    if ((((sfe_bus_rd_resc_type) < ((0 as i32)))) || (((sfe_bus_rd_resc_type) >= ((3 as i32))))) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_init_sfe_bus_read_resource\0".as_ptr()) as *const u8), (1288 as i32), ((b"Init SFE RD failed, Invalid type=%d\0".as_ptr()) as *const u8), sfe_bus_rd_resc_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    sfe_bus_rd = (((((((&raw mut (*(bus_rd_priv)).sfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((sfe_bus_rd_resc_type) as isize))) as *mut cam_isp_resource_node);
    if (((((*(sfe_bus_rd)).res_state) != ((0 as u32)))) || (!((*(sfe_bus_rd)).res_priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_init_sfe_bus_read_resource\0".as_ptr()) as *const u8), (1296 as i32), ((b"Error. Looks like same resource is init again\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((96u64), (3264 as u32), ((b"cam_sfe_bus_init_sfe_bus_read_resource\0".as_ptr()) as *const u8), (1301 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((96u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((96u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sfe_bus_rd_data);
    if (!(!(rsrc_data).is_null())) {
        rc = ((12 as i32)).wrapping_neg();
        return rc;
    }
    (*(sfe_bus_rd)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(sfe_bus_rd)).res_type = (((11 as i32)) as u32);
    (*(sfe_bus_rd)).res_state = (((1 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(sfe_bus_rd)).list)) as *mut list_head));
    (*(rsrc_data)).bus_rd_type = ((*((((&raw mut (*(bus_rd_hw_info)).sfe_bus_rd_info)) as *mut cam_sfe_bus_rd_info)).wrapping_offset((index) as isize))).sfe_bus_rd_type;
    (*(rsrc_data)).common_data = (((&raw mut (*(bus_rd_priv)).common_data)) as *mut cam_sfe_bus_rd_common_data);
    (*(rsrc_data)).max_width = ((*((((&raw mut (*(bus_rd_hw_info)).sfe_bus_rd_info)) as *mut cam_sfe_bus_rd_info)).wrapping_offset((index) as isize))).max_width;
    (*(rsrc_data)).max_height = ((*((((&raw mut (*(bus_rd_hw_info)).sfe_bus_rd_info)) as *mut cam_sfe_bus_rd_info)).wrapping_offset((index) as isize))).max_height;
    (*(rsrc_data)).secure_mode = (0 as u32);
    (*(sfe_bus_rd)).hw_intf = ((*(bus_rd_priv)).common_data).hw_intf;
    return (0 as i32);
}

// source line 1326
unsafe extern "C" fn cam_sfe_bus_deinit_sfe_bus_rd_resource(mut sfe_bus_rd_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_sfe_bus_rd_data = (((*(sfe_bus_rd_res)).res_priv) as *mut cam_sfe_bus_rd_data);
    if (((*(sfe_bus_rd_res)).res_state) == ((0 as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_deinit_sfe_bus_rd_resource\0".as_ptr()) as *const u8), (1338 as i32), ((b"HW%d Res %d already deinitialized\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    (*(sfe_bus_rd_res)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(sfe_bus_rd_res)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(sfe_bus_rd_res)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(sfe_bus_rd_res)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(sfe_bus_rd_res)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    (*(sfe_bus_rd_res)).res_state = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(sfe_bus_rd_res)).list)) as *mut list_head));
    (*(sfe_bus_rd_res)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(rsrc_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 1363
unsafe extern "C" fn cam_sfe_bus_rd_config_rm(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    let mut update_buf: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut sfe_bus_rd_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut rm_data: *mut cam_sfe_bus_rd_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
    let mut cache_dbg_cfg: *mut cam_sfe_bus_cache_dbg_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_cache_dbg_cfg);
    let mut width: u32 = (0 as u32);
    let mut height: u32 = (0 as u32);
    let mut stride: u32 = (0 as u32);
    let mut width_in_bytes: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut img_addr: u32 = (0 as u32);
    let mut img_offset: u32 = (0 as u32);
    let mut curr_cache_cfg: u32 = (0 as u32);
    let mut iova: u64 = 0 as u64;
    bus_priv = ((r#priv) as *mut cam_sfe_bus_rd_priv);
    update_buf = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    cache_dbg_cfg = (((&raw mut ((*(bus_priv)).common_data).cache_dbg_cfg)) as *mut cam_sfe_bus_cache_dbg_cfg);
    sfe_bus_rd_data = (((*((*(update_buf)).res)).res_priv) as *mut cam_sfe_bus_rd_data);
    if (!(!(sfe_bus_rd_data).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_config_rm\0".as_ptr()) as *const u8), (1384 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_config_rm\0".as_ptr()) as *const u8), (1390 as i32), ((b"num of RM: %d scratch_buf_cfg: %s\0".as_ptr()) as *const u8), (*(sfe_bus_rd_data)).num_rm, (if ((((*(update_buf)).use_scratch_cfg) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }));
 };
}
 };
    if (((*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf) != ((*(sfe_bus_rd_data)).num_rm)) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_config_rm\0".as_ptr()) as *const u8), (1395 as i32), ((b"Failed! Invalid number buffers:%d required:%d\0".as_ptr()) as *const u8), (*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf, (*(sfe_bus_rd_data)).num_rm);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sfe_bus_rd_data)).num_rm))) { break '__kf_loop_1; }
            rm_data = (((*((*((((&raw mut (*(sfe_bus_rd_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
            stride = (*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).stride;
            iova = (((*((*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize))).wrapping_add((((*(rm_data)).offset) as u64)));
            if ((((*(rm_data)).width) != 0) && (((*(rm_data)).height) != 0)) {
                width = (*(rm_data)).width;
                height = (*(rm_data)).height;
            } else {
                width = (*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).width;
                height = (*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).height;
            }
            if cam_smmu_is_expanded_memory() {
                img_offset = ((((iova) & ((((255 as i32)) as u64)))) as u32);
                img_addr = ((((iova) >> (((8 as i32)) as u32))) as u32);
            } else {
                img_addr = ((iova) as u32);
            }
            cam_sfe_bus_rd_pxls_to_bytes(width, (*(rm_data)).unpacker_cfg, (((&raw mut (width_in_bytes))) as *mut u32));
            (*(rm_data)).height = height;
            (*(rm_data)).width = width;
            curr_cache_cfg = (*(rm_data)).cache_cfg;
            (*(rm_data)).cache_cfg = (*(bus_priv)).sys_cache_default_cfg;
            if (((!((*(cache_dbg_cfg)).disable_for_scratch))) && (((((*(rm_data)).enable_caching) as i32)) != 0)) {
                (*(rm_data)).cache_cfg = (((*(rm_data)).current_scid) << (((8 as i32)) as u32));
                { let __lp = ((&raw mut (*(rm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((48 as i32)) as u32))); *__lp = __nv; __nv };
                if (*(cache_dbg_cfg)).scratch_dbg_cfg {
                    { let __lp = ((&raw mut (*(rm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(cache_dbg_cfg)).scratch_alloc)); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((&raw mut (*(rm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((7 as i32)) as u32))); *__lp = __nv; __nv };
                }
                if ((((((*(cache_dbg_cfg)).print_cache_cfg) as i32)) != 0) && (((curr_cache_cfg) != ((*(rm_data)).cache_cfg)))) {
                    { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_rd_config_rm\0".as_ptr()) as *const u8), (1442 as i32), ((b"SFE:%d Scratch Buff RM:%d current_scid:%d cache_cfg:0x%x\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (*(rm_data)).current_scid, (*(rm_data)).cache_cfg);
 };
                }
            }
            cam_io_w_mb((*(rm_data)).cache_cfg, ((((*((*(rm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).system_cache_cfg) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_config_rm\0".as_ptr()) as *const u8), (1451 as i32), ((b"SFE:%d RM:%d cache_cfg:0x%x\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (*(rm_data)).cache_cfg);
 };
}
 };
            cam_io_w_mb(width_in_bytes, ((((*((*(rm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).buf_width) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb(height, ((((*((*(rm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).buf_height) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_config_rm\0".as_ptr()) as *const u8), (1462 as i32), ((b"SFE:%d RM:%d width:%d [in bytes: %d] height:%d\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, width, width_in_bytes, height);
 };
}
 };
            (*(rm_data)).stride = stride;
            cam_io_w_mb(stride, ((((*((*(rm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).stride) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_config_rm\0".as_ptr()) as *const u8), (1470 as i32), ((b"SFE:%d RM:%d image_stride:%d\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, stride);
 };
}
 };
            cam_io_w_mb(img_addr, ((((*((*(rm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).image_addr) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_config_rm\0".as_ptr()) as *const u8), (1479 as i32), ((b"SFE:%d RM:%d image_address:0x%x offset: 0x%x\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, img_addr, (*(rm_data)).offset);
 };
}
 };
            if cam_smmu_is_expanded_memory() {
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_config_rm\0".as_ptr()) as *const u8), (1484 as i32), ((b"SFE:%d RM:%d image address offset: 0x%x\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, img_offset);
 };
}
 };
            }
            cam_io_w_mb(img_offset, ((((*((*(rm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rm_data)).hw_regs)).addr_cfg) as isize) as *mut core::ffi::c_void));
        }
    }
    return (0 as i32);
}

// source line 1493
unsafe extern "C" fn cam_sfe_bus_rd_update_rm(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    let mut update_buf: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut sfe_bus_rd_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut rm_data: *mut cam_sfe_bus_rd_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut cache_dbg_cfg: *mut cam_sfe_bus_cache_dbg_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_cache_dbg_cfg);
    let mut reg_val_pair: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_regval_pairs: u32 = 0 as u32;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut stride: u32 = 0 as u32;
    let mut width_in_bytes: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut img_addr: u32 = 0 as u32;
    let mut img_offset: u32 = 0 as u32;
    let mut iova: u64 = 0 as u64;
    let mut curr_cache_cfg: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
                sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
                rm_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
                cache_dbg_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_cache_dbg_cfg);
                num_regval_pairs = (0 as u32);
                width = (0 as u32);
                height = (0 as u32);
                stride = (0 as u32);
                width_in_bytes = (0 as u32);
                size = (0 as u32);
                img_addr = (0 as u32);
                img_offset = (0 as u32);
                curr_cache_cfg = (0 as u32);
                bus_priv = ((r#priv) as *mut cam_sfe_bus_rd_priv);
                update_buf = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
                cache_dbg_cfg = (((&raw mut ((*(bus_priv)).common_data).cache_dbg_cfg)) as *mut cam_sfe_bus_cache_dbg_cfg);
                sfe_bus_rd_data = (((*((*(update_buf)).res)).res_priv) as *mut cam_sfe_bus_rd_data);
                if (((!(!(sfe_bus_rd_data).is_null()))) || ((!(!((*(sfe_bus_rd_data)).cdm_util_ops).is_null())))) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1517 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                cdm_util_ops = (*(sfe_bus_rd_data)).cdm_util_ops;
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1524 as i32), ((b"#of RM: %d scratch_buf_cfg: %s\0".as_ptr()) as *const u8), (*(sfe_bus_rd_data)).num_rm, (if ((((*(update_buf)).use_scratch_cfg) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }));
 };
}
 };
                if (((*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf) != ((*(sfe_bus_rd_data)).num_rm)) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1529 as i32), ((b"Failed! Invalid number buffers:%d required:%d\0".as_ptr()) as *const u8), (*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf, (*(sfe_bus_rd_data)).num_rm);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                reg_val_pair = (((((((&raw mut (*((*(sfe_bus_rd_data)).common_data)).io_buf_update)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                if (!((*(update_buf)).use_scratch_cfg)) {
                    io_cfg = (*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).io_cfg;
                }
                { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((i) < ((*(sfe_bus_rd_data)).num_rm)))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((((j) as u64)) >= ((56 as u64))) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1541 as i32), ((b"reg_val_pair %d exceeds the array limit %lu\0".as_ptr()) as *const u8), j, (84 as u64));
 };
                    return ((12 as i32)).wrapping_neg();
                }
                rm_data = (((*((*((((&raw mut (*(sfe_bus_rd_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
                if (*(update_buf)).use_scratch_cfg {
                    stride = (*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).stride;
                    width = (*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).width;
                    height = (*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).height;
                } else {
                    stride = ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).plane_stride;
                    width = ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).width;
                    height = ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).height;
                }
                if ((((*(rm_data)).width) != 0) && (((*(rm_data)).height) != 0)) {
                    width = (*(rm_data)).width;
                    height = (*(rm_data)).height;
                }
                iova = (((*((*(cam_isp_hw_get_cmd_update::__fld_get_rm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize))).wrapping_add((((*(rm_data)).offset) as u64)));
                if cam_smmu_is_expanded_memory() {
                    img_offset = ((((iova) & ((((255 as i32)) as u64)))) as u32);
                    img_addr = ((((iova) >> (((8 as i32)) as u32))) as u32);
                } else {
                    img_addr = ((iova) as u32);
                }
                cam_sfe_bus_rd_pxls_to_bytes(width, (*(rm_data)).unpacker_cfg, (((&raw mut (width_in_bytes))) as *mut u32));
                (*(rm_data)).height = height;
                (*(rm_data)).width = width;
                curr_cache_cfg = (*(rm_data)).cache_cfg;
                (*(rm_data)).cache_cfg = (*(bus_priv)).sys_cache_default_cfg;
                if (*(rm_data)).enable_caching {
                    if ((((((*(cache_dbg_cfg)).disable_for_scratch) as i32)) != 0) && (((((*(update_buf)).use_scratch_cfg) as i32)) != 0)) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    if ((((((*(cache_dbg_cfg)).disable_for_buf) as i32)) != 0) && ((!((*(update_buf)).use_scratch_cfg)))) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    (*(rm_data)).cache_cfg = (((*(rm_data)).current_scid) << (((8 as i32)) as u32));
                    { let __lp = ((&raw mut (*(rm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((48 as i32)) as u32))); *__lp = __nv; __nv };
                    if ((((((*(update_buf)).use_scratch_cfg) as i32)) != 0) && (((((*(cache_dbg_cfg)).scratch_dbg_cfg) as i32)) != 0)) {
                        { let __lp = ((&raw mut (*(rm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(cache_dbg_cfg)).scratch_alloc)); *__lp = __nv; __nv };
                    } else {
                        if (((!((*(update_buf)).use_scratch_cfg))) && (((((*(cache_dbg_cfg)).buf_dbg_cfg) as i32)) != 0)) {
                            { let __lp = ((&raw mut (*(rm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(cache_dbg_cfg)).buf_alloc)); *__lp = __nv; __nv };
                        } else {
                            if (*(update_buf)).use_scratch_cfg {
                                { let __lp = ((&raw mut (*(rm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((7 as i32)) as u32))); *__lp = __nv; __nv };
                            } else {
                                { let __lp = ((&raw mut (*(rm_data)).cache_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((6 as i32)) as u32))); *__lp = __nv; __nv };
                            }
                        }
                    }
                    if ((((((*(cache_dbg_cfg)).print_cache_cfg) as i32)) != 0) && (((curr_cache_cfg) != ((*(rm_data)).cache_cfg)))) {
                        { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1607 as i32), ((b"SFE:%d RM:%d current_scid:%d cache_cfg:0x%x\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (*(rm_data)).current_scid, (*(rm_data)).cache_cfg);
 };
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: skip_cache_cfg
            2 => {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((83 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1616 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (84 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(rm_data)).hw_regs)).system_cache_cfg;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(rm_data)).cache_cfg;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1619 as i32), ((b"SFE:%d RM:%d cache_cfg:0x%x\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((83 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1623 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (84 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(rm_data)).hw_regs)).buf_width;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = width_in_bytes;
                    }
                }
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((83 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1626 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (84 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(rm_data)).hw_regs)).buf_height;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = height;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1630 as i32), ((b"SFE:%d RM:%d width:%d [in bytes: %d] height:%d\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (*(rm_data)).width, width_in_bytes, (*(rm_data)).height);
 };
}
 };
                (*(rm_data)).stride = stride;
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((83 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1635 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (84 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(rm_data)).hw_regs)).stride;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(rm_data)).stride;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1638 as i32), ((b"SFE:%d RM:%d image_stride:%d\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((83 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1642 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (84 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(rm_data)).hw_regs)).image_addr;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = img_addr;
                    }
                }
                if cam_smmu_is_expanded_memory() {
                    if core::hint::unlikely(((((j) as u64)) >= ((83 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1646 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (84 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(rm_data)).hw_regs)).addr_cfg;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = img_offset;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1649 as i32), ((b"SFE:%d RM:%d image_address:0x%x image_offset:0x%x\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, img_addr, img_offset);
 };
}
 };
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
                num_regval_pairs = { let __a: u32 = j; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                if (num_regval_pairs) != 0 {
                    size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_regval_pairs);
                    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(update_buf)).cmd).size)) {
                        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1661 as i32), ((b"Failed! Buf size:%d insufficient, expected size:%d\0".as_ptr()) as *const u8), ((*(update_buf)).cmd).size, size);
 };
                        return ((12 as i32)).wrapping_neg();
                    }
                    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(update_buf)).cmd).cmd_buf_addr, num_regval_pairs, reg_val_pair);
                    ((*(update_buf)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
                } else {
                    ((*(update_buf)).cmd).used_bytes = (0 as u32);
                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_update_rm\0".as_ptr()) as *const u8), (1675 as i32), ((b"No reg val pairs. num_rms: %u\0".as_ptr()) as *const u8), (*(sfe_bus_rd_data)).num_rm);
 };
}
 };
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1681
unsafe extern "C" fn cam_sfe_bus_rd_update_rm_core_cfg(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cmd_update: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut sfe_bus_rd_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut rm_data: *mut cam_sfe_bus_rd_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut enable_disable: bool = false;
    let mut reg_val_pair: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_regval_pairs: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut size: u32 = (0 as u32);
    let mut hw_cfg: u32 = (0 as u32);
    cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    enable_disable = (*((((*(cmd_update)).data) as *mut bool)));
    sfe_bus_rd_data = (((*((*(cmd_update)).res)).res_priv) as *mut cam_sfe_bus_rd_data);
    if (!(!(sfe_bus_rd_data).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm_core_cfg\0".as_ptr()) as *const u8), (1701 as i32), ((b"Invalid SFE rd data: %pK\0".as_ptr()) as *const u8), sfe_bus_rd_data);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if enable_disable {
        hw_cfg = (((1 as u64)) as u32);
        if (*((*(sfe_bus_rd_data)).common_data)).cons_chk_en_avail {
            { let __old = hw_cfg; let __nv = (__old | ((((4 as u64)) as u32))); hw_cfg = __nv; __nv };
        }
    }
    cdm_util_ops = (*(sfe_bus_rd_data)).cdm_util_ops;
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm_core_cfg\0".as_ptr()) as *const u8), (1714 as i32), ((b"Invalid cdm ops: %pK\0".as_ptr()) as *const u8), cdm_util_ops);
 };
        return ((22 as i32)).wrapping_neg();
    }
    reg_val_pair = (((((((&raw mut (*((*(sfe_bus_rd_data)).common_data)).io_buf_update)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sfe_bus_rd_data)).num_rm))) { break '__kf_loop_1; }
            if ((((j) as u64)) >= ((56 as u64))) {
                { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm_core_cfg\0".as_ptr()) as *const u8), (1723 as i32), ((b"reg_val_pair %d exceeds the array limit %lu\0".as_ptr()) as *const u8), j, (84 as u64));
 };
                return ((12 as i32)).wrapping_neg();
            }
            rm_data = (((*((*((((&raw mut (*(sfe_bus_rd_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
            (*(rm_data)).enable_disable_cfg_done = ((1 as i32)) != 0;
            {
                if core::hint::unlikely(((((j) as u64)) >= ((83 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm_core_cfg\0".as_ptr()) as *const u8), (1733 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (84 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(rm_data)).hw_regs)).cfg;
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = hw_cfg;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_update_rm_core_cfg\0".as_ptr()) as *const u8), (1736 as i32), ((b"SFE:%d RM:%d cfg:0x%x\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        }
    }
    num_regval_pairs = { let __a: u32 = j; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (num_regval_pairs) != 0 {
        size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_regval_pairs);
        if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cmd_update)).cmd).size)) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_update_rm_core_cfg\0".as_ptr()) as *const u8), (1748 as i32), ((b"Failed! Buf size:%d insufficient, expected size:%d\0".as_ptr()) as *const u8), ((*(cmd_update)).cmd).size, size);
 };
            return ((12 as i32)).wrapping_neg();
        }
        (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(cmd_update)).cmd).cmd_buf_addr, num_regval_pairs, reg_val_pair);
        ((*(cmd_update)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    } else {
        ((*(cmd_update)).cmd).used_bytes = (0 as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_update_rm_core_cfg\0".as_ptr()) as *const u8), (1762 as i32), ((b"No reg val pairs. num_rms: %u\0".as_ptr()) as *const u8), (*(sfe_bus_rd_data)).num_rm);
 };
}
 };
    }
    return (0 as i32);
}

// source line 1768
unsafe extern "C" fn cam_sfe_bus_rd_get_res_for_mid(mut bus_priv: *mut cam_sfe_bus_rd_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut hw_info: *mut cam_sfe_bus_rd_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_hw_info);
    let mut cmd_update: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut get_res: *mut cam_isp_hw_get_res_for_mid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_res_for_mid);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    '__lbl_end: {
        cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
        get_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_res_for_mid);
        get_res = (((*(cmd_update)).data) as *mut cam_isp_hw_get_res_for_mid);
        if (!(!(get_res).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_get_res_for_mid\0".as_ptr()) as *const u8), (1780 as i32), ((b"invalid get resource for mid paramas\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = (*(bus_priv)).bus_rd_hw_info;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_priv)).num_bus_rd_resc))) { break '__kf_loop_1; }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((4 as i32)))) { break '__kf_loop_2; }
                        if (((*((((&raw mut ((*((((&raw mut (*(hw_info)).sfe_bus_rd_info)) as *mut cam_sfe_bus_rd_info)).wrapping_offset((i) as isize))).mid)) as *mut u32)).wrapping_offset((j) as isize))) == ((*(get_res)).mid)) {
                            break '__lbl_end;
                        }
                    }
                }
            }
        }
        if ((((i) as u32)) == ((*(bus_priv)).num_bus_rd_resc)) {
            { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_rd_get_res_for_mid\0".as_ptr()) as *const u8), (1797 as i32), ((b"mid:%d does not match with any read resource\0".as_ptr()) as *const u8), (*(get_res)).mid);
 };
            return (0 as i32);
        }
    } // label: end
    { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_rd_get_res_for_mid\0".as_ptr()) as *const u8), (1803 as i32), ((b"match mid :%d  read resource: 0x%x found\0".as_ptr()) as *const u8), (*(get_res)).mid, ((*((((&raw mut (*(bus_priv)).sfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id);
 };
    (*(get_res)).out_res_id = ((*((((&raw mut (*(bus_priv)).sfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id;
    return (0 as i32);
    0 as i32
}

// source line 1808
unsafe extern "C" fn cam_sfe_bus_rd_irq_inject(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut bus_rd_hw_info: *mut cam_sfe_bus_rd_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_hw_info);
    let mut irq_reg_info: *mut cam_irq_controller_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_controller_reg_info);
    let mut inject_reg: *mut cam_irq_register_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_register_set);
    let mut inject_params: *mut cam_isp_irq_inject_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_irq_inject_param);
    if (!(!(cmd_args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_rd_irq_inject\0".as_ptr()) as *const u8), (1819 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    bus_priv = ((r#priv) as *mut cam_sfe_bus_rd_priv);
    soc_info = ((*(bus_priv)).common_data).soc_info;
    bus_rd_hw_info = (*(bus_priv)).bus_rd_hw_info;
    irq_reg_info = (((&raw mut ((*(bus_rd_hw_info)).common_reg).irq_reg_info)) as *mut cam_irq_controller_reg_info);
    inject_reg = (*(irq_reg_info)).irq_reg_set;
    inject_params = ((cmd_args) as *mut cam_isp_irq_inject_param);
    if (!(!(inject_reg).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_rd_irq_inject\0".as_ptr()) as *const u8), (1831 as i32), ((b"Invalid inject_reg\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(inject_params)).reg_unit) == ((11 as i32))) {
        cam_io_w_mb((((*(inject_params)).irq_mask) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(inject_reg)).set_reg_offset) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((16 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(irq_reg_info)).global_irq_cmd_offset) as isize) as *mut core::ffi::c_void));
        { cam_print_log((3 as i32), (30 as i32), (3 as i32), ((b"cam_sfe_bus_rd_irq_inject\0".as_ptr()) as *const u8), (1843 as i32), ((b"Injected : irq_mask %#x set_reg_offset %#x\0".as_ptr()) as *const u8), (*(inject_params)).irq_mask, (*(inject_reg)).set_reg_offset);
 };
    }
    return (0 as i32);
}

// source line 1848
unsafe extern "C" fn cam_sfe_bus_rd_dump_irq_desc(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut offset: i32 = (0 as i32);
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    let mut bus_rd_hw_info: *mut cam_sfe_bus_rd_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_hw_info);
    let mut inject_params: *mut cam_isp_irq_inject_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_irq_inject_param);
    if (!(!(cmd_args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_sfe_bus_rd_dump_irq_desc\0".as_ptr()) as *const u8), (1857 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    bus_priv = ((r#priv) as *mut cam_sfe_bus_rd_priv);
    bus_rd_hw_info = (*(bus_priv)).bus_rd_hw_info;
    inject_params = ((cmd_args) as *mut cam_isp_irq_inject_param);
    if (((*(inject_params)).reg_unit) == ((11 as i32))) {
        { let __old = offset; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"Printing executable IRQ for hw_type: SFE reg_unit: %d\n\0".as_ptr()) as *const u8), (*(inject_params)).reg_unit)); offset = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_rd_hw_info)).num_bus_rd_errors))) { break '__kf_loop_1; }
                { let __old = offset; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"%#12x : %s - %s\n\0".as_ptr()) as *const u8), ((*((*(bus_rd_hw_info)).bus_rd_err_desc).wrapping_offset((i) as isize))).bitmask, ((*((*(bus_rd_hw_info)).bus_rd_err_desc).wrapping_offset((i) as isize))).err_name, ((*((*(bus_rd_hw_info)).bus_rd_err_desc).wrapping_offset((i) as isize))).desc)); offset = __nv; __nv };
            }
        }
    }
    return (0 as i32);
}

// source line 1882
unsafe extern "C" fn cam_sfe_bus_init_hw(mut hw_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = ((hw_priv) as *mut cam_sfe_bus_rd_priv);
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_init_hw\0".as_ptr()) as *const u8), (1888 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_init_hw\0".as_ptr()) as *const u8), (1895 as i32), ((b"SFE:%d bus-rd hw-version:0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).hw_version) as isize) as *mut core::ffi::c_void)));
 };
}
 };
    return (0 as i32);
}

// source line 1900
unsafe extern "C" fn cam_sfe_bus_deinit_hw(mut hw_priv: *mut core::ffi::c_void, mut deinit_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return (0 as i32);
}

// source line 1906
unsafe extern "C" fn cam_sfe_bus_rd_config_update(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rm_config_update: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut rm_config: *mut cam_isp_vfe_wm_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_vfe_wm_config);
    let mut sfe_bus_rd_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut rm_data: *mut cam_sfe_bus_rd_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
    rm_config_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    rm_config = (((*(rm_config_update)).data) as *mut cam_isp_vfe_wm_config);
    sfe_bus_rd_data = (((*((*(rm_config_update)).res)).res_priv) as *mut cam_sfe_bus_rd_data);
    if (!(!(sfe_bus_rd_data).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_config_update\0".as_ptr()) as *const u8), (1923 as i32), ((b"Failed! Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sfe_bus_rd_data)).num_rm))) { break '__kf_loop_1; }
            rm_data = (((*((*((((&raw mut (*(sfe_bus_rd_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
            (*(rm_data)).offset = (*(rm_config)).offset;
            (*(rm_data)).width = (*(rm_config)).width;
            (*(rm_data)).height = (*(rm_config)).height;
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_config_update\0".as_ptr()) as *const u8), (1936 as i32), ((b"SFE: %u RM: %d offset: %u width: %u height: %u\0".as_ptr()) as *const u8), (*(rm_data)).index, (*(rm_data)).index, (*(rm_data)).offset, (*(rm_data)).width, (*(rm_data)).height);
 };
}
 };
        }
    }
    return (0 as i32);
}

// source line 1942
unsafe extern "C" fn cam_sfe_bus_rd_cache_config(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    let mut cache_cfg: *mut cam_isp_sfe_bus_sys_cache_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_sfe_bus_sys_cache_config);
    let mut sfe_bus_rd_data: *mut cam_sfe_bus_rd_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_data);
    let mut rm_data: *mut cam_sfe_bus_rd_rm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_rm_resource_data);
    bus_priv = ((r#priv) as *mut cam_sfe_bus_rd_priv);
    cache_cfg = ((cmd_args) as *mut cam_isp_sfe_bus_sys_cache_config);
    sfe_bus_rd_data = (((*((*(cache_cfg)).res)).res_priv) as *mut cam_sfe_bus_rd_data);
    if (!(!(sfe_bus_rd_data).is_null())) {
        { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_cache_config\0".as_ptr()) as *const u8), (1958 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(bus_priv)).common_data).cache_dbg_cfg).disable_all {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sfe_bus_rd_data)).num_rm))) { break '__kf_loop_1; }
            rm_data = (((*((*((((&raw mut (*(sfe_bus_rd_data)).rm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_sfe_bus_rd_rm_resource_data);
            (*(rm_data)).enable_caching = (*(cache_cfg)).use_cache;
            (*(rm_data)).current_scid = (((*(cache_cfg)).scid) as u32);
            (*(cache_cfg)).rd_cfg_done = ((1 as i32)) != 0;
            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_cache_config\0".as_ptr()) as *const u8), (1976 as i32), ((b"SFE:%d RM:%d cache_enable:%s scid:%u\0".as_ptr()) as *const u8), (*((*(rm_data)).common_data)).core_index, (*(rm_data)).index, (if ((((*(rm_data)).enable_caching) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), (*(rm_data)).current_scid);
 };
}
 };
        }
    }
    return (0 as i32);
}

// source line 1982
unsafe extern "C" fn cam_sfe_bus_rd_set_debug_cfg(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = ((r#priv) as *mut cam_sfe_bus_rd_priv);
    let mut debug_cfg: *mut cam_sfe_debug_cfg_params = ((cmd_args) as *mut cam_sfe_debug_cfg_params);
    if (*(debug_cfg)).cache_config {
        cam_sfe_bus_parse_cache_cfg(((1 as i32)) != 0, (((*(debug_cfg)).u).cache_cfg).sfe_cache_dbg, (((&raw mut ((*(bus_priv)).common_data).cache_dbg_cfg)) as *mut cam_sfe_bus_cache_dbg_cfg));
    } else {
        ((*(bus_priv)).common_data).sfe_debug_cfg = (((*(debug_cfg)).u).dbg_cfg).sfe_debug_cfg;
    }
    return (0 as i32);
}

// source line 2002
unsafe extern "C" fn cam_sfe_bus_rd_process_cmd(mut r#priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(r#priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_rd_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_process_cmd\0".as_ptr()) as *const u8), (2010 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        2 => '__kf_sw_1: {
            rc = cam_sfe_bus_rd_update_rm(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        56 => '__kf_sw_1: {
            rc = cam_sfe_bus_rd_config_rm(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            rc = cam_sfe_bus_rd_get_secure_mode(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            rc = cam_sfe_bus_rd_config_update(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        43 => '__kf_sw_1: {
            rc = cam_sfe_bus_rd_set_debug_cfg(r#priv, cmd_args);
            break '__kf_sw_1;
        },
        62 => '__kf_sw_1: {
            rc = cam_sfe_bus_rd_cache_config(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            rc = cam_sfe_bus_rd_update_rm_core_cfg(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        38 => '__kf_sw_1: {
            rc = cam_sfe_bus_rd_get_res_for_mid(((r#priv) as *mut cam_sfe_bus_rd_priv), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            {
                let mut event_info: *mut cam_isp_hw_event_info = ((cmd_args) as *mut cam_isp_hw_event_info);
                let mut bus_rd_res_id: u32 = cam_sfe_bus_get_bus_rd_res_id((*(event_info)).res_id);
                if ((bus_rd_res_id) == ((((3 as i32)) as u32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_process_cmd\0".as_ptr()) as *const u8), (2051 as i32), ((b"Not a SFE read res: 0x%x - skip dump\0".as_ptr()) as *const u8), (*(event_info)).res_id);
 };
}
 };
                    rc = (0 as i32);
                    break '__kf_sw_1;
                }
                rc = cam_sfe_bus_rd_print_dimensions(bus_rd_res_id, ((r#priv) as *mut cam_sfe_bus_rd_priv));
                break '__kf_sw_1;
            }
        },
        76 => '__kf_sw_1: {
            rc = cam_sfe_bus_rd_irq_inject(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        77 => '__kf_sw_1: {
            rc = cam_sfe_bus_rd_dump_irq_desc(r#priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_sfe_bus_rd_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_process_cmd\0".as_ptr()) as *const u8), (2069 as i32), ((b"Invalid SFE BUS RD command type: %d\0".as_ptr()) as *const u8), cmd_type);
 };
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 2076
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_bus_rd_init(mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut bus_hw_info: *mut core::ffi::c_void, mut sfe_irq_controller: *mut core::ffi::c_void, mut sfe_bus: *mut *mut cam_sfe_bus) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    let mut sfe_bus_local: *mut cam_sfe_bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus);
    let mut bus_rd_hw_info: *mut cam_sfe_bus_rd_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_hw_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_free_bus_local: {
            '__lbl_free_bus_priv: {
                '__lbl_deinit_rm: {
                    '__lbl_deinit_sfe_bus_rd: {
                        rc = (0 as i32);
                        bus_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
                        bus_rd_hw_info = ((bus_hw_info) as *mut cam_sfe_bus_rd_hw_info);
                        if (((((!(!(soc_info).is_null()))) || ((!(!(hw_intf).is_null()))))) || ((!(!(bus_hw_info).is_null())))) {
                            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_init\0".as_ptr()) as *const u8), (2091 as i32), ((b"Invalid_params soc_info:%pK hw_intf:%pK hw_info:%pK data:%pK\0".as_ptr()) as *const u8), soc_info, hw_intf, bus_rd_hw_info);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        sfe_bus_local = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((128u64), (3264 as u32), ((b"cam_sfe_bus_rd_init\0".as_ptr()) as *const u8), (2096 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sfe_bus);
                        if (!(!(sfe_bus_local).is_null())) {
                            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_init\0".as_ptr()) as *const u8), (2098 as i32), ((b"Failed to alloc for sfe_bus\0".as_ptr()) as *const u8));
 };
}
 };
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        bus_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((2824u64), (3264 as u32), ((b"cam_sfe_bus_rd_init\0".as_ptr()) as *const u8), (2104 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((2824u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((2824u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_sfe_bus_rd_priv);
                        if (!(!(bus_priv).is_null())) {
                            { if core::hint::unlikely((((((debug_mdl) & ((1073741824 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (30 as i32), (4 as i32), ((b"cam_sfe_bus_rd_init\0".as_ptr()) as *const u8), (2106 as i32), ((b"Failed to alloc for sfe_bus_priv\0".as_ptr()) as *const u8));
 };
}
 };
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_free_bus_local;
                        }
                        (*(sfe_bus_local)).bus_priv = ((bus_priv) as *mut core::ffi::c_void);
                        (*(bus_priv)).num_client = (*(bus_rd_hw_info)).num_client;
                        (*(bus_priv)).num_bus_rd_resc = (*(bus_rd_hw_info)).num_bus_rd_resc;
                        ((*(bus_priv)).common_data).core_index = (*(soc_info)).index;
                        ((*(bus_priv)).common_data).mem_base = (if (((!(!(soc_info).is_null()))) || ((((0 as u32)) >= ((*(soc_info)).num_reg_map)))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base });
                        ((*(bus_priv)).common_data).hw_intf = hw_intf;
                        ((*(bus_priv)).common_data).sfe_irq_controller = sfe_irq_controller;
                        ((*(bus_priv)).common_data).common_reg = (((&raw mut (*(bus_rd_hw_info)).common_reg)) as *mut cam_sfe_bus_rd_reg_offset_common);
                        ((*(bus_priv)).common_data).irq_err_mask = (*(bus_rd_hw_info)).irq_err_mask;
                        ((*(bus_priv)).common_data).cons_chk_en_avail = (*((*(bus_rd_hw_info)).constraint_error_info)).cons_chk_en_avail;
                        ((*(bus_priv)).common_data).cons_chk_en_val = (*((*(bus_rd_hw_info)).constraint_error_info)).cons_chk_en_val;
                        ((*(bus_priv)).common_data).soc_info = soc_info;
                        (*(bus_priv)).top_irq_shift = (*(bus_rd_hw_info)).top_irq_shift;
                        (*(bus_priv)).latency_buf_allocation = (*(bus_rd_hw_info)).latency_buf_allocation;
                        (*(bus_priv)).sys_cache_default_cfg = (*(bus_rd_hw_info)).sys_cache_default_val;
                        (*(bus_priv)).bus_rd_hw_info = bus_rd_hw_info;
                        rc = cam_irq_controller_init((((&raw const (drv_name))) as *const u8), ((*(bus_priv)).common_data).mem_base, (((&raw mut ((*(bus_rd_hw_info)).common_reg).irq_reg_info)) as *mut cam_irq_controller_reg_info), (((&raw mut ((*(bus_priv)).common_data).bus_irq_controller)) as *mut *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_init\0".as_ptr()) as *const u8), (2137 as i32), ((b"IRQ controller init failed\0".as_ptr()) as *const u8));
 };
                            break '__lbl_free_bus_priv;
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < ((*(bus_priv)).num_client))) { break '__kf_loop_1; }
                                rc = cam_sfe_bus_init_rm_resource(((i) as u32), bus_priv, ((bus_hw_info) as *mut cam_sfe_bus_rd_hw_info), (((((((&raw mut (*(bus_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_init\0".as_ptr()) as *const u8), (2146 as i32), ((b"Init RM failed for client:%d, rc=%d\0".as_ptr()) as *const u8), i, rc);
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
                                rc = cam_sfe_bus_init_sfe_bus_read_resource(((i) as u32), bus_priv, bus_rd_hw_info);
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_init\0".as_ptr()) as *const u8), (2156 as i32), ((b"Init SFE RD failed for client:%d, rc=%d\0".as_ptr()) as *const u8), i, rc);
 };
                                    break '__lbl_deinit_sfe_bus_rd;
                                }
                            }
                        }
                        {
                            spinlock_check((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock));
                            (*((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                        }
                        INIT_LIST_HEAD((((&raw mut ((*(bus_priv)).common_data).free_payload_list)) as *mut list_head));
                        {
                            i = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < ((16 as i32)))) { break '__kf_loop_3; }
                                INIT_LIST_HEAD((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_sfe_bus_rd_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
                                list_add_tail((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_sfe_bus_rd_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut ((*(bus_priv)).common_data).free_payload_list)) as *mut list_head));
                            }
                        }
                        ((*(sfe_bus_local)).hw_ops).reserve = Some(cam_sfe_bus_acquire_bus_rd);
                        ((*(sfe_bus_local)).hw_ops).release = Some(cam_sfe_bus_release_bus_rd);
                        ((*(sfe_bus_local)).hw_ops).start = Some(cam_sfe_bus_start_bus_rd);
                        ((*(sfe_bus_local)).hw_ops).stop = Some(cam_sfe_bus_stop_bus_rd);
                        ((*(sfe_bus_local)).hw_ops).init = Some(cam_sfe_bus_init_hw);
                        ((*(sfe_bus_local)).hw_ops).deinit = Some(cam_sfe_bus_deinit_hw);
                        (*(sfe_bus_local)).top_half_handler = Some(cam_sfe_bus_rd_handle_irq);
                        (*(sfe_bus_local)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
                        ((*(sfe_bus_local)).hw_ops).process_cmd = Some(cam_sfe_bus_rd_process_cmd);
                        (*(sfe_bus)) = sfe_bus_local;
                        ((*(bus_priv)).common_data).sfe_debug_cfg = (0 as u32);
                        return rc;
                    } // label: deinit_sfe_bus_rd
                    {
                        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                            if !(((i) >= ((0 as i32)))) { break '__kf_loop_4; }
                            cam_sfe_bus_deinit_sfe_bus_rd_resource((((((((&raw mut (*(bus_priv)).sfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                        }
                    }
                } // label: deinit_rm
                if ((i) < ((0 as i32))) {
                    i = (((*(bus_priv)).num_client) as i32);
                }
                {
                    { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_5; }
                        cam_sfe_bus_deinit_rm_resource((((((((&raw mut (*(bus_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                    }
                }
            } // label: free_bus_priv
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(sfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(sfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } });
        } // label: free_bus_local
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sfe_bus_local) as *const core::ffi::c_void)); } } else { { kvfree(((sfe_bus_local) as *const core::ffi::c_void)); } });
    } // label: end
    return rc;
    0 as i32
}

// source line 2204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sfe_bus_rd_deinit(mut sfe_bus: *mut *mut cam_sfe_bus) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut bus_priv: *mut cam_sfe_bus_rd_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
    let mut sfe_bus_local: *mut cam_sfe_bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus);
    '__lbl_free_bus_local: {
        rc = (0 as i32);
        bus_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus_rd_priv);
        if (((!(!(sfe_bus).is_null()))) || ((!(!((*(sfe_bus))).is_null())))) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_deinit\0".as_ptr()) as *const u8), (2213 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        sfe_bus_local = (*(sfe_bus));
        bus_priv = (((*(sfe_bus_local)).bus_priv) as *mut cam_sfe_bus_rd_priv);
        if (!(!(bus_priv).is_null())) {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_deinit\0".as_ptr()) as *const u8), (2220 as i32), ((b"bus_priv is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_free_bus_local;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        INIT_LIST_HEAD((((&raw mut ((*(bus_priv)).common_data).free_payload_list)) as *mut list_head));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
                INIT_LIST_HEAD((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_sfe_bus_rd_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
            }
        }
        spin_unlock_irqrestore((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock), flags);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_priv)).num_client))) { break '__kf_loop_2; }
                rc = cam_sfe_bus_deinit_rm_resource((((((((&raw mut (*(bus_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_deinit\0".as_ptr()) as *const u8), (2235 as i32), ((b"Deinit RM failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_priv)).num_bus_rd_resc))) { break '__kf_loop_3; }
                rc = cam_sfe_bus_deinit_sfe_bus_rd_resource((((((((&raw mut (*(bus_priv)).sfe_bus_rd)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_deinit\0".as_ptr()) as *const u8), (2243 as i32), ((b"Deinit SFE RD failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                }
            }
        }
        rc = cam_irq_controller_deinit((((&raw mut ((*(bus_priv)).common_data).bus_irq_controller)) as *mut *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (30 as i32), (1 as i32), ((b"cam_sfe_bus_rd_deinit\0".as_ptr()) as *const u8), (2250 as i32), ((b"Deinit IRQ Controller failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(sfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(sfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } });
    } // label: free_bus_local
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sfe_bus_local) as *const core::ffi::c_void)); } } else { { kvfree(((sfe_bus_local) as *const core::ffi::c_void)); } });
    (*(sfe_bus)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sfe_bus);
    return rc;
    0 as i32
}

