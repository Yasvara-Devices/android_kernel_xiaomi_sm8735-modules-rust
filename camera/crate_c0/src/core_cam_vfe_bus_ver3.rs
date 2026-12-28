// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_bus_ver3
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_bus/cam_vfe_bus_ver3.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t61_trace_cam_log_event"]
    fn trace_cam_log_event(string1: *const u8, string2: *const u8, val1: u64, val2: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static drv_name: [u8; 8] = [118u8, 102u8, 101u8, 95u8, 98u8, 117u8, 115u8, 0u8];
    pub static mut bus_error_irq_mask: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (3489660928 as u32);
__init[1] = (0 as u32);
__init } };
}
use __globals::drv_name;
use __globals::bus_error_irq_mask;

// source line 278
unsafe extern "C" fn cam_vfe_bus_ver3_wm_mode_to_string(mut wm_mode: u32) -> *const u8 {
    match ((wm_mode) as i128) {
        0 => '__kf_sw_1: {
            return ((b"LINE_BASED\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"FRAME_BASED\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"INDEX_BASED\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"INVALID_WM_MODE\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 292
unsafe extern "C" fn cam_vfe_bus_ver3_get_evt_payload(mut common_data: *mut cam_vfe_bus_ver3_common_data, mut evt_payload: *mut *mut cam_vfe_bus_irq_evt_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        spin_lock((((&raw mut (*(common_data)).spin_lock)) as *mut spinlock));
        if (!((*(common_data)).hw_init)) {
            (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_irq_evt_payload);
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_ver3_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_get_evt_payload\0".as_ptr()) as *const u8), (303 as i32), ((b"VFE:%u Bus uninitialized\0".as_ptr()) as *const u8), (*(common_data)).core_index);
 };
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        if (list_empty((((((&raw mut (*(common_data)).free_payload_list)) as *mut list_head)) as *const list_head))) != 0 {
            (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_irq_evt_payload);
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"cam_vfe_bus_ver3_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_get_evt_payload\0".as_ptr()) as *const u8), (311 as i32), ((b"VFE:%u No free BUS event payload\0".as_ptr()) as *const u8), (*(common_data)).core_index);
 };
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (*(evt_payload)) = { {
}
((((((((*((((&raw mut (*(common_data)).free_payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_vfe_bus_irq_evt_payload) };
        list_del_init((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head));
        rc = (0 as i32);
    } // label: done
    spin_unlock((((&raw mut (*(common_data)).spin_lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 325
unsafe extern "C" fn cam_vfe_bus_ver3_put_evt_payload(mut common_data: *mut cam_vfe_bus_ver3_common_data, mut evt_payload: *mut *mut cam_vfe_bus_irq_evt_payload) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (!(!(common_data).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_put_evt_payload\0".as_ptr()) as *const u8), (332 as i32), ((b"Invalid param common_data NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_irq_evt_payload))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_put_evt_payload\0".as_ptr()) as *const u8), (337 as i32), ((b"VFE:%u No payload to put\0".as_ptr()) as *const u8), (*(common_data)).core_index);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { memset((((*(evt_payload))) as *mut core::ffi::c_void), (0 as i32), (128u64)) };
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
    if (*(common_data)).hw_init {
        list_add_tail((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head), (((&raw mut (*(common_data)).free_payload_list)) as *mut list_head));
    }
    spin_unlock_irqrestore((((&raw mut (*(common_data)).spin_lock)) as *mut spinlock), flags);
    (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_irq_evt_payload);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_put_evt_payload\0".as_ptr()) as *const u8), (349 as i32), ((b"VFE:%u Done\0".as_ptr()) as *const u8), (*(common_data)).core_index);
 };
}
 };
    return (0 as i32);
}

// source line 353
unsafe extern "C" fn cam_vfe_bus_ver3_can_be_secure(mut out_type: u32) -> bool {
    match ((out_type) as i128) {
        5 | 37 | 6 | 7 | 8 | 0 | 1 | 2 | 3 | 4 | 20 | 21 | 22 | 23 | 24 | 10 | 25 | 27 | 35 | 32 | 38 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        9 => '__kf_sw_1: {
            return cam_secure_get_vfe_fd_port_config();
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 408
unsafe extern "C" fn cam_vfe_bus_ver3_get_out_res_id_and_index(mut bus_priv: *mut cam_vfe_bus_ver3_priv, mut res_type: u32, mut index: *mut u32) -> u32 {
    let mut vfe_out_type: u32 = 0 as u32;
    match ((res_type) as i128) {
        12288 => '__kf_sw_1: {
            vfe_out_type = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        12289 => '__kf_sw_1: {
            vfe_out_type = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        12290 => '__kf_sw_1: {
            vfe_out_type = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        12292 => '__kf_sw_1: {
            vfe_out_type = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        12291 => '__kf_sw_1: {
            vfe_out_type = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        12310 => '__kf_sw_1: {
            vfe_out_type = (((23 as i32)) as u32);
            break '__kf_sw_1;
        },
        12294 => '__kf_sw_1: {
            vfe_out_type = (0 as u32);
            break '__kf_sw_1;
        },
        12295 => '__kf_sw_1: {
            vfe_out_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        12296 => '__kf_sw_1: {
            vfe_out_type = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        12297 => '__kf_sw_1: {
            vfe_out_type = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        12298 => '__kf_sw_1: {
            vfe_out_type = (((11 as i32)) as u32);
            break '__kf_sw_1;
        },
        12299 => '__kf_sw_1: {
            vfe_out_type = (((12 as i32)) as u32);
            break '__kf_sw_1;
        },
        12300 => '__kf_sw_1: {
            vfe_out_type = (((13 as i32)) as u32);
            break '__kf_sw_1;
        },
        12301 => '__kf_sw_1: {
            vfe_out_type = (((14 as i32)) as u32);
            break '__kf_sw_1;
        },
        12302 => '__kf_sw_1: {
            vfe_out_type = (((15 as i32)) as u32);
            break '__kf_sw_1;
        },
        12303 => '__kf_sw_1: {
            vfe_out_type = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
        12304 => '__kf_sw_1: {
            vfe_out_type = (((17 as i32)) as u32);
            break '__kf_sw_1;
        },
        12305 => '__kf_sw_1: {
            vfe_out_type = (((18 as i32)) as u32);
            break '__kf_sw_1;
        },
        12306 => '__kf_sw_1: {
            vfe_out_type = (((19 as i32)) as u32);
            break '__kf_sw_1;
        },
        12307 => '__kf_sw_1: {
            vfe_out_type = (((20 as i32)) as u32);
            break '__kf_sw_1;
        },
        12308 => '__kf_sw_1: {
            vfe_out_type = (((21 as i32)) as u32);
            break '__kf_sw_1;
        },
        12309 => '__kf_sw_1: {
            vfe_out_type = (((22 as i32)) as u32);
            break '__kf_sw_1;
        },
        12312 => '__kf_sw_1: {
            vfe_out_type = (((24 as i32)) as u32);
            break '__kf_sw_1;
        },
        12315 => '__kf_sw_1: {
            vfe_out_type = (((26 as i32)) as u32);
            break '__kf_sw_1;
        },
        12313 => '__kf_sw_1: {
            vfe_out_type = (((25 as i32)) as u32);
            break '__kf_sw_1;
        },
        12314 => '__kf_sw_1: {
            vfe_out_type = (((27 as i32)) as u32);
            break '__kf_sw_1;
        },
        12316 => '__kf_sw_1: {
            vfe_out_type = (((28 as i32)) as u32);
            break '__kf_sw_1;
        },
        12317 => '__kf_sw_1: {
            vfe_out_type = (((29 as i32)) as u32);
            break '__kf_sw_1;
        },
        12318 => '__kf_sw_1: {
            vfe_out_type = (((30 as i32)) as u32);
            break '__kf_sw_1;
        },
        12319 => '__kf_sw_1: {
            vfe_out_type = (((31 as i32)) as u32);
            break '__kf_sw_1;
        },
        12320 => '__kf_sw_1: {
            vfe_out_type = (((32 as i32)) as u32);
            break '__kf_sw_1;
        },
        12321 => '__kf_sw_1: {
            vfe_out_type = (((33 as i32)) as u32);
            break '__kf_sw_1;
        },
        12322 => '__kf_sw_1: {
            vfe_out_type = (((34 as i32)) as u32);
            break '__kf_sw_1;
        },
        12323 => '__kf_sw_1: {
            vfe_out_type = (((35 as i32)) as u32);
            break '__kf_sw_1;
        },
        12324 => '__kf_sw_1: {
            vfe_out_type = (((36 as i32)) as u32);
            break '__kf_sw_1;
        },
        12325 => '__kf_sw_1: {
            vfe_out_type = (((37 as i32)) as u32);
            break '__kf_sw_1;
        },
        12326 => '__kf_sw_1: {
            vfe_out_type = (((38 as i32)) as u32);
            break '__kf_sw_1;
        },
        12327 => '__kf_sw_1: {
            vfe_out_type = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        12328 => '__kf_sw_1: {
            vfe_out_type = (((40 as i32)) as u32);
            break '__kf_sw_1;
        },
        12329 => '__kf_sw_1: {
            vfe_out_type = (((39 as i32)) as u32);
            break '__kf_sw_1;
        },
        12330 => '__kf_sw_1: {
            vfe_out_type = (((41 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_get_out_res_id_and_index\0".as_ptr()) as *const u8), (540 as i32), ((b"VFE:%u Invalid isp res id: %d , assigning max\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, res_type);
 };
            vfe_out_type = (((42 as i32)) as u32);
            (*(index)) = (((42 as i32)) as u32);
            return vfe_out_type;
        },
    }
    (*(index)) = (*((((&raw mut (*(bus_priv)).vfe_out_map_outtype)) as *mut u32)).wrapping_offset((vfe_out_type) as isize));
    return vfe_out_type;
}

// source line 551
unsafe extern "C" fn cam_vfe_bus_ver3_get_packer_fmt(mut out_fmt: u32, mut wm_index: i32) -> u32 {
    let __kf_sw_s_1: usize = match ((out_fmt) as i128) {
        1 => 0,
        6 => 1,
        13 => 2,
        20 => 3,
        35 => 4,
        2 => 5,
        12 => 6,
        3 => 7,
        4 => 8,
        5 => 9,
        7 => 10,
        31 => 11,
        32 => 12,
        37 => 13,
        38 => 14,
        45 => 15,
        14 => 16,
        49 => 17,
        15 => 18,
        16 => 19,
        17 => 20,
        47 => 21,
        21 => 22,
        18 => 23,
        19 => 24,
        48 => 25,
        36 => 26,
        39 => 27,
        51 => 28,
        54 => 29,
        33 => 30,
        52 => 31,
        _ => 32,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 4 {
            return (0 as u32);
        }
        if __kf_sw_s_1 <= 6 {
            return (((1 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 7 {
            return (((12 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 8 {
            return (((13 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 9 {
            return (((14 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 10 {
            return (((15 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 11 {
            if ((((((wm_index) == ((1 as i32)))) || (((wm_index) == ((3 as i32)))))) || (((wm_index) == ((5 as i32))))) {
                return (((4 as i32)) as u32);
            }
        }
        if __kf_sw_s_1 <= 15 {
            return (((3 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 17 {
            return (((5 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 18 {
            return (((6 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 19 {
            return (((7 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 20 {
            return (((8 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 22 {
            return (((9 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 23 {
            return (((16 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 26 {
            return (((10 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 31 {
            return (((11 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 32 {
            return (((17 as i32)) as u32);
        }
    }
    return (((17 as i32)) as u32);
}

// source line 610
unsafe extern "C" fn cam_vfe_bus_ver3_handle_rup_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut evt_payload: *mut cam_vfe_bus_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_irq_evt_payload);
    let mut irq_status: u32 = 0 as u32;
    vfe_out = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    if (!(!(vfe_out).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_ver3_handle_rup_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_rup_top_half\0".as_ptr()) as *const u8), (622 as i32), ((b"No resource\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_top_half\0".as_ptr()) as *const u8), (630 as i32), ((b"VFE:%u Bus IRQ status_0: 0x%X\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    rc = cam_vfe_bus_ver3_get_evt_payload((*(rsrc_data)).common_data, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_bus_irq_evt_payload));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_ver3_handle_rup_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_vfe_bus_ver3_handle_rup_top_half\0".as_ptr()) as *const u8), (639 as i32), ((b"VFE:%u Bus IRQ status_0: 0x%X\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
 };
        return rc;
    }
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
    irq_status = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    trace_cam_log_event(((b"RUP\0".as_ptr()) as *const u8), ((b"RUP_IRQ\0".as_ptr()) as *const u8), ((irq_status) as u64), (0 as u64));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 658
unsafe extern "C" fn cam_vfe_bus_ver3_print_constraint_errors(mut bus_priv: *mut cam_vfe_bus_ver3_priv, mut wm_name: *mut u8, mut constraint_errors: u32) {
    let mut i: u32 = 0 as u32;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_print_constraint_errors\0".as_ptr()) as *const u8), (666 as i32), ((b"VFE[%u] Constraint violation bitflags: 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, constraint_errors);
 };
}
 };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(bus_priv)).num_cons_err))) { break '__kf_loop_1; }
            if (((((*((*(bus_priv)).constraint_error_list).wrapping_offset((i) as isize))).bitmask) & (constraint_errors))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_print_constraint_errors\0".as_ptr()) as *const u8), (670 as i32), ((b"SW: Constraint Violation\0".as_ptr()) as *const u8));
 };
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_print_constraint_errors\0".as_ptr()) as *const u8), (673 as i32), ((b"Write master name: %s, violated constraint description: %s\0".as_ptr()) as *const u8), wm_name, ((*((*(bus_priv)).constraint_error_list).wrapping_offset((i) as isize))).error_description);
 };
            }
        }
    }
}

// source line 678
unsafe extern "C" fn cam_vfe_bus_ver3_get_constraint_errors(mut bus_priv: *mut cam_vfe_bus_ver3_priv) {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut constraint_errors: u32 = 0 as u32;
    let mut wm_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut out_rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut out_rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(bus_priv)).num_out))) { break '__kf_loop_1; }
            out_rsrc_node = (((((*(bus_priv)).vfe_out).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
            if (((!(!(out_rsrc_node).is_null()))) || ((!(!((*(out_rsrc_node)).res_priv).is_null())))) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_get_constraint_errors\0".as_ptr()) as *const u8), (692 as i32), ((b"VFE:%u out:%d out rsrc node or data is NULL\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i);
 };
}
 };
                continue '__kf_loop_1;
            }
            out_rsrc_data = (((*(out_rsrc_node)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(out_rsrc_data)).num_wm))) { break '__kf_loop_2; }
                    wm_data = ((((*((*(out_rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
                    wm_name = (((&raw mut ((*((*(out_rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_name)) as *mut u8);
                    if !(wm_data).is_null() {
                        constraint_errors = cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).debug_status_1) as isize) as *mut core::ffi::c_void));
                        if (!((constraint_errors) != 0)) {
                            continue '__kf_loop_2;
                        }
                        cam_vfe_bus_ver3_print_constraint_errors(bus_priv, wm_name, constraint_errors);
                    }
                }
            }
        }
    }
}

// source line 713
unsafe extern "C" fn cam_vfe_bus_ver3_handle_rup_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = ((-1i128) as i32);
    let mut payload: *mut cam_vfe_bus_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_irq_evt_payload);
    let mut vfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut irq_status: u32 = 0 as u32;
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (724 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    payload = ((evt_payload_priv) as *mut cam_vfe_bus_irq_evt_payload);
    vfe_out = ((handler_priv) as *mut cam_isp_resource_node);
    rsrc_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    if (!(((*((*(rsrc_data)).common_data)).event_cb).is_some())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (733 as i32), ((b"VFE:%u Callback to HW MGR not found\0".as_ptr()) as *const u8), (*((*(vfe_out)).hw_intf)).hw_idx);
 };
        return ret;
    }
    irq_status = (*((((&raw mut (*(payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (evt_info).hw_type = (((2 as i32)) as u32);
    (evt_info).hw_idx = (*((*(rsrc_data)).common_data)).core_index;
    (evt_info).res_type = (((4 as i32)) as u32);
    if (!((*((*(rsrc_data)).common_data)).is_lite)) {
        if (((irq_status) & ((((1 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (746 as i32), ((b"VFE:%u Received CAMIF RUP\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
            (evt_info).res_id = (0 as u32);
            (((*((*(rsrc_data)).common_data)).event_cb).unwrap_unchecked())((*(rsrc_data)).r#priv, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        if (((irq_status) & ((((2 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (755 as i32), ((b"VFE:%u Received PDLIB RUP\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
            (evt_info).res_id = (((8 as i32)) as u32);
            (((*((*(rsrc_data)).common_data)).event_cb).unwrap_unchecked())((*(rsrc_data)).r#priv, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        if (((irq_status) & ((((4 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (764 as i32), ((b"VFE:%u Received LCR RUP\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
        }
        if (((irq_status) & ((((8 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (768 as i32), ((b"VFE:%u Received RDI0 RUP\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
            (evt_info).res_id = (((3 as i32)) as u32);
            (((*((*(rsrc_data)).common_data)).event_cb).unwrap_unchecked())((*(rsrc_data)).r#priv, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        if (((irq_status) & ((((16 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (777 as i32), ((b"VFE:%u Received RDI1 RUP\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
            (evt_info).res_id = (((4 as i32)) as u32);
            (((*((*(rsrc_data)).common_data)).event_cb).unwrap_unchecked())((*(rsrc_data)).r#priv, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        if (((irq_status) & ((((32 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (786 as i32), ((b"VFE:%u Received RDI2 RUP\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
            (evt_info).res_id = (((5 as i32)) as u32);
            (((*((*(rsrc_data)).common_data)).event_cb).unwrap_unchecked())((*(rsrc_data)).r#priv, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
    } else {
        if (((irq_status) & ((((1 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (795 as i32), ((b"VFE:%u Received RDI0 RUP\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
            (evt_info).res_id = (((3 as i32)) as u32);
            (((*((*(rsrc_data)).common_data)).event_cb).unwrap_unchecked())((*(rsrc_data)).r#priv, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        if (((irq_status) & ((((2 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (804 as i32), ((b"VFE:%u Received RDI1 RUP\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
            (evt_info).res_id = (((4 as i32)) as u32);
            (((*((*(rsrc_data)).common_data)).event_cb).unwrap_unchecked())((*(rsrc_data)).r#priv, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        if (((irq_status) & ((((4 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (813 as i32), ((b"VFE:%u Received RDI2 RUP\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
            (evt_info).res_id = (((5 as i32)) as u32);
            (((*((*(rsrc_data)).common_data)).event_cb).unwrap_unchecked())((*(rsrc_data)).r#priv, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        if (((irq_status) & ((((8 as i32)) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (822 as i32), ((b"VFE:%u Received RDI3 RUP\0".as_ptr()) as *const u8), (evt_info).hw_idx);
 };
}
 };
            (evt_info).res_id = (((6 as i32)) as u32);
            (((*((*(rsrc_data)).common_data)).event_cb).unwrap_unchecked())((*(rsrc_data)).r#priv, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
    }
    ret = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_bottom_half\0".as_ptr()) as *const u8), (834 as i32), ((b"VFE:%u Bus RUP IRQ status_0:0x%X rc:%d\0".as_ptr()) as *const u8), (evt_info).hw_idx, (2 as i32), irq_status, ret);
 };
}
 };
    cam_vfe_bus_ver3_put_evt_payload((*(rsrc_data)).common_data, (((&raw mut (payload))) as *mut *mut cam_vfe_bus_irq_evt_payload));
    return ret;
}

// source line 842
#[inline(always)]
unsafe extern "C" fn cam_vfe_bus_ver3_needs_lsb_alignment(mut format: u32) -> bool {
    match ((format) as i128) {
        13 | 14 | 15 | 16 | 18 | 49 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => {}
    }
    return ((0 as i32)) != 0;
}

// source line 857
#[inline(always)]
unsafe extern "C" fn cam_vfe_bus_ver3_config_frame_based_rdi_wm(mut rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data) {
    ((*(rsrc_data)).cfg).width = (((65535 as i32)) as u32);
    ((*(rsrc_data)).cfg).height = (0 as u32);
    ((*(rsrc_data)).cfg).stride = (((65535 as i32)) as u32);
    ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*((*((*(rsrc_data)).common_data)).common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((*((*((*(rsrc_data)).common_data)).common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*((*((*(rsrc_data)).common_data)).common_reg)).wm_en_shift) as u32))) as u32)));
}

// source line 869
unsafe extern "C" fn cam_vfe_bus_ver3_config_rdi_wm(mut rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data) -> i32 {
    let mut common_reg: *mut cam_vfe_bus_ver3_reg_offset_common = (*((*(rsrc_data)).common_data)).common_reg;
    ((*(rsrc_data)).cfg).pack_fmt = (0 as u32);
    if (((*(rsrc_data)).wm_mode) == ((((1 as i32)) as u32))) {
        cam_vfe_bus_ver3_config_frame_based_rdi_wm(rsrc_data);
    } else {
        if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
        } else {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_config_rdi_wm\0".as_ptr()) as *const u8), (885 as i32), ((b"No index mode %d is supported for VFE: %u  WM: %u\0".as_ptr()) as *const u8), (*(rsrc_data)).wm_mode, (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index);
 };
            return (0 as i32);
        }
    }
    match ((((*(rsrc_data)).cfg).format) as i128) {
        3 => '__kf_sw_1: {
            if (*(rsrc_data)).use_wm_pack {
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    ((*(rsrc_data)).cfg).width = (({ let __a: u32 = ((((((*(rsrc_data)).cfg).width).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)));
                }
                ((*(rsrc_data)).cfg).pack_fmt = (((12 as i32)) as u32);
            } else {
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = (((({ let __a: u32 = ((((*(rsrc_data)).cfg).width).wrapping_mul((((5 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = (((({ let __a: u32 = ((((*(rsrc_data)).cfg).width).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
            break '__kf_sw_1;
        },
        2 | 34 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = ((((((*(rsrc_data)).cfg).width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (*(rsrc_data)).use_wm_pack {
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    ((*(rsrc_data)).cfg).width = (({ let __a: u32 = ((((((*(rsrc_data)).cfg).width).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)));
                }
                ((*(rsrc_data)).cfg).pack_fmt = (((13 as i32)) as u32);
            } else {
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = (((({ let __a: u32 = ((((*(rsrc_data)).cfg).width).wrapping_mul((((3 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                }
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (*(rsrc_data)).use_wm_pack {
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    ((*(rsrc_data)).cfg).width = (({ let __a: u32 = ((((((*(rsrc_data)).cfg).width).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)));
                }
                ((*(rsrc_data)).cfg).pack_fmt = (((14 as i32)) as u32);
            } else {
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = (((({ let __a: u32 = ((((*(rsrc_data)).cfg).width).wrapping_mul((((7 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                }
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = ((((((((*(rsrc_data)).cfg).width).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if (*(rsrc_data)).use_wm_pack {
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    ((*(rsrc_data)).cfg).width = (({ let __a: u32 = ((((((*(rsrc_data)).cfg).width).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)));
                }
                ((*(rsrc_data)).cfg).pack_fmt = (((15 as i32)) as u32);
            } else {
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = (((({ let __a: u32 = ((((*(rsrc_data)).cfg).width).wrapping_mul((((5 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                }
            }
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = ((((((((*(rsrc_data)).cfg).width).wrapping_mul((((16 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = ((((((((*(rsrc_data)).cfg).width).wrapping_mul((((4 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((*(rsrc_data)).wm_mode) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            ((*(rsrc_data)).cfg).stride = ((*(rsrc_data)).cfg).width;
            ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = ((((((*(rsrc_data)).cfg).width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        14 | 15 | 16 | 17 | 49 => '__kf_sw_1: {
            if (*(rsrc_data)).use_wm_pack {
                ((*(rsrc_data)).cfg).pack_fmt = cam_vfe_bus_ver3_get_packer_fmt(((*(rsrc_data)).cfg).format, (((*(rsrc_data)).index) as i32));
                { let __lp = ((&raw mut ((*(rsrc_data)).cfg).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).common_data)).pack_align_shift) as u32))) as u32))); *__lp = __nv; __nv };
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    ((*(rsrc_data)).cfg).width = (({ let __a: u32 = ((((((*(rsrc_data)).cfg).width).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)));
                }
            } else {
                if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                    ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = ((((((((*(rsrc_data)).cfg).width).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                }
            }
            if ((((*(rsrc_data)).cfg).format) == ((((49 as i32)) as u32))) {
                { let __lp = ((&raw mut ((*(rsrc_data)).cfg).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).common_data)).pack_align_shift) as u32))) as u32))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = ((((((((*(rsrc_data)).cfg).width).wrapping_mul((((8 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            break '__kf_sw_1;
        },
        50 => '__kf_sw_1: {
            if (((*(rsrc_data)).wm_mode) == ((0 as u32))) {
                ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
                ((*(rsrc_data)).cfg).width = { let __a: u32 = (({ let __a: u32 = (((({ let __a: u32 = ((((*(rsrc_data)).cfg).width).wrapping_mul((((5 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_config_rdi_wm\0".as_ptr()) as *const u8), (996 as i32), ((b"VFE:%u Unsupported RDI format %d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, ((*(rsrc_data)).cfg).format);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 1003
unsafe extern "C" fn cam_vfe_bus_ver3_config_ports_with_ubwc(mut rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data, mut vfe_out_res_id: u32, mut plane: u32) -> i32 {
    let mut common_reg: *mut cam_vfe_bus_ver3_reg_offset_common = (*((*(rsrc_data)).common_data)).common_reg;
    let __kf_sw_s_1: usize = match ((((*(rsrc_data)).cfg).format) as i128) {
        38 => 0,
        37 => 1,
        39 => 2,
        53 => 3,
        51 => 4,
        54 => 5,
        14 => 6,
        15 => 7,
        16 => 8,
        17 => 9,
        3 => 10,
        4 => 11,
        5 => 12,
        12 => 13,
        31 => 14,
        32 => 15,
        45 => 16,
        33 => 17,
        52 => 18,
        49 => 19,
        36 => 20,
        _ => 21,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 5 {
            (*(rsrc_data)).en_ubwc = (((1 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 18 {
            match ((plane) as i128) {
                1 => '__kf_sw_2: {
                    { let __lp = ((&raw mut ((*(rsrc_data)).cfg).height)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                0 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_config_ports_with_ubwc\0".as_ptr()) as *const u8), (1040 as i32), ((b"Invalid plane %d\0".as_ptr()) as *const u8), plane);
 };
                    return ((22 as i32)).wrapping_neg();
                },
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 19 {
            { let __lp = ((&raw mut ((*(rsrc_data)).cfg).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((*((*(rsrc_data)).common_data)).pack_align_shift) as u32))) as u32))); *__lp = __nv; __nv };
            match ((plane) as i128) {
                1 => '__kf_sw_3: {
                    { let __lp = ((&raw mut ((*(rsrc_data)).cfg).height)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
                    break '__kf_sw_3;
                },
                0 => '__kf_sw_3: {
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_config_ports_with_ubwc\0".as_ptr()) as *const u8), (1053 as i32), ((b"Invalid plane %d\0".as_ptr()) as *const u8), plane);
 };
                    return ((22 as i32)).wrapping_neg();
                },
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 20 {
            { let __lp = ((&raw mut ((*(rsrc_data)).cfg).width)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
            { let __lp = ((&raw mut ((*(rsrc_data)).cfg).height)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 21 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_config_ports_with_ubwc\0".as_ptr()) as *const u8), (1067 as i32), ((b"Invalid format %d out_type:%d\0".as_ptr()) as *const u8), ((*(rsrc_data)).cfg).format, vfe_out_res_id);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_ports_with_ubwc\0".as_ptr()) as *const u8), (1073 as i32), ((b"pack_fmt: %d\0".as_ptr()) as *const u8), ((*(rsrc_data)).cfg).pack_fmt);
 };
}
 };
    return (0 as i32);
}

// source line 1078
unsafe extern "C" fn cam_vfe_bus_ver3_config_port(mut ver3_bus_priv: *mut cam_vfe_bus_ver3_priv, mut rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data, mut vfe_out_res_id: u32, mut plane: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut common_reg: *mut cam_vfe_bus_ver3_reg_offset_common = (*((*(rsrc_data)).common_data)).common_reg;
    if ((*(rsrc_data)).default_line_based) != 0 {
        (*(rsrc_data)).wm_mode = (0 as u32);
    } else {
        (*(rsrc_data)).wm_mode = (((1 as i32)) as u32);
    }
    match ((vfe_out_res_id) as i128) {
        0 | 1 | 2 | 3 | 4 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_config_rdi_wm(rsrc_data);
            if (rc) != 0 {
                return rc;
            }
            break '__kf_sw_1;
        },
        5 | 37 | 6 | 7 | 9 | 20 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_config_ports_with_ubwc(rsrc_data, vfe_out_res_id, plane);
            if (rc) != 0 {
                return rc;
            }
            break '__kf_sw_1;
        },
        21 | 22 => '__kf_sw_1: {
            ((*(rsrc_data)).cfg).height = { let __a: u32 = ((*(rsrc_data)).cfg).height; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            ((*(rsrc_data)).cfg).width = { let __a: u32 = ((*(rsrc_data)).cfg).width; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            break '__kf_sw_1;
        },
        11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 36 | 31 | 39 | 40 | 41 | 28 | 34 | 23 | 30 | 32 => '__kf_sw_1: {
            ((*(rsrc_data)).cfg).width = (0 as u32);
            ((*(rsrc_data)).cfg).height = (0 as u32);
            ((*(rsrc_data)).cfg).stride = (((1 as i32)) as u32);
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            ((*(rsrc_data)).cfg).width = (0 as u32);
            ((*(rsrc_data)).cfg).height = (0 as u32);
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            break '__kf_sw_1;
        },
        24 | 35 => '__kf_sw_1: {
            ((*(rsrc_data)).cfg).stride = (({ let __a: u32 = ((((((((*(rsrc_data)).cfg).width).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)));
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            { let __lp = ((&raw mut ((*(rsrc_data)).cfg).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((*(ver3_bus_priv)).common_data).pack_align_shift) as u32))) as u32))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if cam_vfe_bus_ver3_needs_lsb_alignment(((*(rsrc_data)).cfg).pack_fmt) {
                { let __lp = ((&raw mut ((*(rsrc_data)).cfg).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((*(ver3_bus_priv)).common_data).pack_align_shift) as u32))) as u32))); *__lp = __nv; __nv };
            }
            ((*(rsrc_data)).cfg).stride = ((*(rsrc_data)).cfg).width;
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            ((*(rsrc_data)).cfg).stride = (({ let __a: u32 = ((((((((*(rsrc_data)).cfg).width).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)));
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            if ((((*(rsrc_data)).cfg).format) != ((((12 as i32)) as u32))) {
                { let __lp = ((&raw mut ((*(rsrc_data)).cfg).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((*(ver3_bus_priv)).common_data).pack_align_shift) as u32))) as u32))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            ((*(rsrc_data)).cfg).stride = (({ let __a: u32 = ((((((((*(rsrc_data)).cfg).width).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((8 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((8 as i32)) as u32)));
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            ((*(rsrc_data)).cfg).stride = (({ let __a: u32 = ((((((((*(rsrc_data)).cfg).width).wrapping_mul((((4 as i32)) as u32)))).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)));
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            break '__kf_sw_1;
        },
        38 => '__kf_sw_1: {
            ((*(rsrc_data)).cfg).stride = ((*(rsrc_data)).cfg).width;
            ((*(rsrc_data)).cfg).en_cfg = (((((*((((&raw mut (*(common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            { let __lp = ((&raw mut ((*(rsrc_data)).cfg).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((*(ver3_bus_priv)).common_data).pack_align_shift) as u32))) as u32))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_config_port\0".as_ptr()) as *const u8), (1202 as i32), ((b"Invalid out_type:%d requested\0".as_ptr()) as *const u8), vfe_out_res_id);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 1209
unsafe extern "C" fn cam_vfe_bus_ver3_acquire_wm(mut ver3_bus_priv: *mut cam_vfe_bus_ver3_priv, mut out_acq_args: *mut cam_vfe_hw_vfe_out_acquire_args, mut tasklet: *mut core::ffi::c_void, mut vfe_out_res_id: u32, mut plane: u32, mut wm_res: *mut cam_isp_resource_node, mut comp_grp_id: *mut u32) -> i32 {
    let mut wm_idx: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    if (((*(wm_res)).res_state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_acquire_wm\0".as_ptr()) as *const u8), (1223 as i32), ((b"VFE:%u WM:%d not available state:%d\0".as_ptr()) as *const u8), (*((*(wm_res)).hw_intf)).hw_idx, wm_idx, (*(wm_res)).res_state);
 };
        return ((114 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(wm_res)).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
    wm_idx = (((*(rsrc_data)).index) as i32);
    ((*(rsrc_data)).cfg).format = (*((*(out_acq_args)).out_port_info)).format;
    (*(rsrc_data)).use_wm_pack = ((((((*(out_acq_args)).use_wm_pack) as i32)) != 0) || (((((*((*(out_acq_args)).out_port_info)).use_wm_pack) as i32)) != 0));
    ((*(rsrc_data)).cfg).pack_fmt = cam_vfe_bus_ver3_get_packer_fmt(((*(rsrc_data)).cfg).format, wm_idx);
    ((*(rsrc_data)).cfg).width = (*((*(out_acq_args)).out_port_info)).width;
    ((*(rsrc_data)).cfg).height = (*((*(out_acq_args)).out_port_info)).height;
    (*(rsrc_data)).acquired_width = (*((*(out_acq_args)).out_port_info)).width;
    (*(rsrc_data)).acquired_height = (*((*(out_acq_args)).out_port_info)).height;
    (*(rsrc_data)).is_dual = (*(out_acq_args)).is_dual;
    ((*(rsrc_data)).cfg).offset = (0 as u32);
    ((*(rsrc_data)).cfg).meta_offset = (0 as u32);
    ((*(rsrc_data)).cfg).image_offset = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_acquire_wm\0".as_ptr()) as *const u8), (1248 as i32), ((b"VFE:%u WM:%d width %d height %d, supported_format: 0x%llx, pack_fmt: %d use_wm_pack:%s\0".as_ptr()) as *const u8), (*((*(wm_res)).hw_intf)).hw_idx, (*(rsrc_data)).index, ((*(rsrc_data)).cfg).width, ((*(rsrc_data)).cfg).height, (*((*(rsrc_data)).hw_regs)).supported_formats, ((*(rsrc_data)).cfg).pack_fmt, (if ((((*(rsrc_data)).use_wm_pack) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    if (!(((((*((*(rsrc_data)).hw_regs)).supported_formats) & ((((1 as u64)) << ((((*(rsrc_data)).cfg).format) as u32))))) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_acquire_wm\0".as_ptr()) as *const u8), (1252 as i32), ((b"Invalid format %d out_type:%d\0".as_ptr()) as *const u8), ((*(rsrc_data)).cfg).format, vfe_out_res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_vfe_bus_ver3_config_port(ver3_bus_priv, rsrc_data, vfe_out_res_id, plane);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_acquire_wm\0".as_ptr()) as *const u8), (1259 as i32), ((b"VFE:%u WM:%d %s Failed to configure port\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index, (((&raw mut (*(wm_res)).res_name)) as *mut u8));
 };
        return rc;
    }
    if ((((((*(rsrc_data)).cfg).en_cfg) >> (((*((*((*(rsrc_data)).common_data)).common_reg)).wm_mode_shift) as u32))) != ((*((((&raw mut (*((*((*(rsrc_data)).common_data)).common_reg)).wm_mode_val)) as *mut u32)).wrapping_offset(((*(rsrc_data)).wm_mode) as isize)))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_acquire_wm\0".as_ptr()) as *const u8), (1269 as i32), ((b"VFE:%u WM:%d %s en_cfg: 0x%x does not have the required wm mode: %s value\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index, (((&raw mut (*(wm_res)).res_name)) as *mut u8), ((*(rsrc_data)).cfg).en_cfg, cam_vfe_bus_ver3_wm_mode_to_string((*(rsrc_data)).wm_mode));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(comp_grp_id)) = (*((*(rsrc_data)).hw_regs)).comp_group;
    if (*((*(out_acq_args)).out_port_info)).rcs_en {
        { let __lp = ((&raw mut ((*(rsrc_data)).cfg).en_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*((*(rsrc_data)).hw_regs)).rcs_en_mask)); *__lp = __nv; __nv };
        ((*(rsrc_data)).cfg).rcs_en = ((1 as i32)) != 0;
    }
    rc = cam_vmrm_soc_acquire_resources((((((13824 as i32)) as u32)).wrapping_add((*((*(rsrc_data)).common_data)).core_index)));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_acquire_wm\0".as_ptr()) as *const u8), (1284 as i32), ((b"VFE[%u] acquire ownership failed\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index);
 };
        return rc;
    }
    (*(wm_res)).res_state = (((2 as i32)) as u32);
    (*(wm_res)).tasklet_info = tasklet;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_acquire_wm\0".as_ptr()) as *const u8), (1296 as i32), ((b"VFE:%u WM:%d %s processed width:%d height:%d stride:%d format:0x%X pack_fmt:%d en_ubwc:%d %s\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index, (((&raw mut (*(wm_res)).res_name)) as *mut u8), ((*(rsrc_data)).cfg).width, ((*(rsrc_data)).cfg).height, ((*(rsrc_data)).cfg).stride, ((*(rsrc_data)).cfg).format, ((*(rsrc_data)).cfg).pack_fmt, (*(rsrc_data)).en_ubwc, cam_vfe_bus_ver3_wm_mode_to_string((*(rsrc_data)).wm_mode));
 };
}
 };
    return (0 as i32);
}

// source line 1300
unsafe extern "C" fn cam_vfe_bus_ver3_release_wm(mut bus_priv: *mut core::ffi::c_void, mut wm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data = (((*(wm_res)).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
    ((*(rsrc_data)).cfg).offset = (0 as u32);
    ((*(rsrc_data)).cfg).meta_offset = (0 as u32);
    ((*(rsrc_data)).cfg).image_offset = (0 as u32);
    ((*(rsrc_data)).cfg).width = (0 as u32);
    ((*(rsrc_data)).cfg).height = (0 as u32);
    ((*(rsrc_data)).cfg).stride = (0 as u32);
    ((*(rsrc_data)).cfg).format = (0 as u32);
    ((*(rsrc_data)).cfg).pack_fmt = (0 as u32);
    ((*(rsrc_data)).cfg).rcs_en = ((0 as i32)) != 0;
    (*(rsrc_data)).burst_len = (0 as u32);
    (*(rsrc_data)).irq_subsample_period = (0 as u32);
    (*(rsrc_data)).irq_subsample_pattern = (0 as u32);
    (*(rsrc_data)).framedrop_period = (0 as u32);
    (*(rsrc_data)).framedrop_pattern = (0 as u32);
    (*(rsrc_data)).packer_cfg = (0 as u32);
    (*(rsrc_data)).en_ubwc = (0 as u32);
    ((*(rsrc_data)).cfg).h_init = (0 as u32);
    (*(rsrc_data)).init_cfg_done = ((0 as i32)) != 0;
    (*(rsrc_data)).hfr_cfg_done = ((0 as i32)) != 0;
    ((*(rsrc_data)).cfg).en_cfg = (0 as u32);
    (*(rsrc_data)).is_dual = (0 as u32);
    memset((((((&raw mut (*(rsrc_data)).ubwc_cfg_data)) as *mut cam_vfe_bus_ver3_wm_ubwc_cfg_data)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    if ((((((*((*(rsrc_data)).out_rsrc_data)).mc_based) as i32)) != 0) || (((((*((*(rsrc_data)).out_rsrc_data)).cntxt_cfg_except) as i32)) != 0)) {
        memset((((*(rsrc_data)).mc_data) as *mut core::ffi::c_void), (0 as i32), (264 as u64));
    }
    (*(wm_res)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(wm_res)).res_state = (((1 as i32)) as u32);
    rc = cam_vmrm_soc_release_resources((((((13824 as i32)) as u32)).wrapping_add((*((*(rsrc_data)).common_data)).core_index)));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_release_wm\0".as_ptr()) as *const u8), (1340 as i32), ((b"VFE[%u] vmrm soc release resources failed\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index);
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_release_wm\0".as_ptr()) as *const u8), (1346 as i32), ((b"VFE:%u Release WM:%d %s\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index, (((&raw mut (*(wm_res)).res_name)) as *mut u8));
 };
}
 };
    return rc;
}

// source line 1351
unsafe extern "C" fn cam_vfe_bus_ver3_start_wm_util(mut rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data, mut hw_ctxt_id: i32) -> i32 {
    let mut common_data: *mut cam_vfe_bus_ver3_common_data = (*(rsrc_data)).common_data;
    cam_io_w(((*(rsrc_data)).cfg).pack_fmt, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).packer_cfg) as isize) as *mut core::ffi::c_void));
    if (((!((*(common_data)).disable_mmu_prefetch))) && (((*((*(rsrc_data)).hw_regs)).mmu_prefetch_cfg) != 0)) {
        cam_io_w_mb((((1 as i32)) as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).mmu_prefetch_cfg) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((4294967295 as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).mmu_prefetch_max_offset) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_start_wm_util\0".as_ptr()) as *const u8), (1367 as i32), ((b"VFE: %u WM: %d MMU prefetch enabled\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index);
 };
}
 };
    }
    if ((((((*((*(rsrc_data)).out_rsrc_data)).mc_based) as i32)) != 0) || (((((*((*(rsrc_data)).out_rsrc_data)).cntxt_cfg_except) as i32)) != 0)) {
        cam_io_w_mb((*((*(rsrc_data)).out_rsrc_data)).dst_hw_ctxt_id_mask, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).ctxt_cfg) as isize) as *mut core::ffi::c_void));
    }
    cam_io_w_mb(((*(rsrc_data)).cfg).en_cfg, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).cfg) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 1380
unsafe extern "C" fn cam_vfe_bus_ver3_start_wm(mut wm_res: *mut cam_isp_resource_node) -> i32 {
    let mut enable_debug_status_1: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut restore_ctxt_sel_val: u32 = 0 as u32;
    let mut rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut common_data: *mut cam_vfe_bus_ver3_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_common_data);
    '__lbl_end: {
        enable_debug_status_1 = (((2816 as i32)) as u32);
        rc = (0 as i32);
        restore_ctxt_sel_val = (0 as u32);
        rsrc_data = (((*(wm_res)).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
        common_data = (*(rsrc_data)).common_data;
        if (*(common_data)).support_burst_limit {
            cam_io_w((((15 as i32)) as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).burst_limit) as isize) as *mut core::ffi::c_void));
        }
        if ((((((*((*(rsrc_data)).out_rsrc_data)).mc_based) as i32)) != 0) || (((((*((*(rsrc_data)).out_rsrc_data)).cntxt_cfg_except) as i32)) != 0)) {
            restore_ctxt_sel_val = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).ctxt_sel) as isize) as *mut core::ffi::c_void));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                    if (!(((((((*((*(rsrc_data)).out_rsrc_data)).dst_hw_ctxt_id_mask) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0)) {
                        continue '__kf_loop_1;
                    }
                    cam_io_w_mb(((((((i) << (((*((*(common_data)).common_reg)).mc_write_sel_shift) as u32))) | (((i) << (((*((*(common_data)).common_reg)).mc_read_sel_shift) as u32))))) as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).ctxt_sel) as isize) as *mut core::ffi::c_void));
                    rc = cam_vfe_bus_ver3_start_wm_util(rsrc_data, i);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_start_wm\0".as_ptr()) as *const u8), (1406 as i32), ((b"VFE:%u Failed in configuring WM:%s hw_ctxt:%d for start\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (((&raw mut (*(wm_res)).res_name)) as *mut u8), i);
 };
                        break '__lbl_end;
                    }
                }
            }
            cam_io_w_mb(restore_ctxt_sel_val, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).ctxt_sel) as isize) as *mut core::ffi::c_void));
        } else {
            rc = cam_vfe_bus_ver3_start_wm_util(rsrc_data, ((1 as i32)).wrapping_neg());
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_start_wm\0".as_ptr()) as *const u8), (1417 as i32), ((b"VFE:%u Failed in configuring WM:%s for start\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (((&raw mut (*(wm_res)).res_name)) as *mut u8));
 };
                break '__lbl_end;
            }
        }
        cam_io_w_mb(enable_debug_status_1, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).debug_status_cfg) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_start_wm\0".as_ptr()) as *const u8), (1431 as i32), ((b"Start VFE:%u WM:%d %s offset:0x%X en_cfg:0x%X width:%d height:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index, (((&raw mut (*(wm_res)).res_name)) as *mut u8), (*((*(rsrc_data)).hw_regs)).cfg, ((*(rsrc_data)).cfg).en_cfg, ((*(rsrc_data)).cfg).width, ((*(rsrc_data)).cfg).height);
 };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_start_wm\0".as_ptr()) as *const u8), (1434 as i32), ((b"VFE:%u WM:%d pk_fmt:%d stride:%d burst len:%d hw_ctxt_mask:0x%x\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index, ((*(rsrc_data)).cfg).pack_fmt, ((*(rsrc_data)).cfg).stride, (15 as i32), (*((*(rsrc_data)).out_rsrc_data)).dst_hw_ctxt_id_mask);
 };
}
 };
        (*(wm_res)).res_state = (((4 as i32)) as u32);
        (*(common_data)).cntr = (0 as u32);
        if (!((*(common_data)).perf_cnt_en)) {
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((8 as i32)))) { break '__kf_loop_2; }
                    if (!(((*((((&raw mut (*(common_data)).perf_cnt_cfg)) as *mut u32)).wrapping_offset((j) as isize))) != 0)) {
                        continue '__kf_loop_2;
                    }
                    cam_io_w_mb((*((((&raw mut (*(common_data)).perf_cnt_cfg)) as *mut u32)).wrapping_offset((j) as isize)), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*((*(common_data)).common_reg)).perf_cnt_reg)) as *mut cam_vfe_bus_perf_cnt_hw_info)).wrapping_offset((j) as isize))).perf_cnt_cfg) as isize) as *mut core::ffi::c_void));
                    (*(common_data)).perf_cnt_en = ((1 as i32)) != 0;
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_start_wm\0".as_ptr()) as *const u8), (1451 as i32), ((b"VFE:%u perf_cnt_%d:0x%x offset: 0x%x\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, j, (*((((&raw mut (*(common_data)).perf_cnt_cfg)) as *mut u32)).wrapping_offset((j) as isize)), ((*((((&raw mut (*((*(common_data)).common_reg)).perf_cnt_reg)) as *mut cam_vfe_bus_perf_cnt_hw_info)).wrapping_offset((j) as isize))).perf_cnt_cfg);
 };
}
 };
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1459
#[inline(always)]
unsafe extern "C" fn cam_vfe_bus_ver3_stop_wm_util(mut rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data) {
    cam_io_w_mb((0 as u32), ((((*((*(rsrc_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).cfg) as isize) as *mut core::ffi::c_void));
}

// source line 1466
unsafe extern "C" fn cam_vfe_bus_ver3_stop_wm(mut wm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data = (((*(wm_res)).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut common_data: *mut cam_vfe_bus_ver3_common_data = (*(rsrc_data)).common_data;
    let mut i: i32 = 0 as i32;
    if ((((((*((*(rsrc_data)).out_rsrc_data)).mc_based) as i32)) != 0) || (((((*((*(rsrc_data)).out_rsrc_data)).cntxt_cfg_except) as i32)) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                if (!(((((((*((*(rsrc_data)).out_rsrc_data)).dst_hw_ctxt_id_mask) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0)) {
                    continue '__kf_loop_1;
                }
                cam_io_w_mb(((((i) << (((*((*((*(rsrc_data)).common_data)).common_reg)).mc_write_sel_shift) as u32))) as u32), ((((*((*(rsrc_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*((*(rsrc_data)).common_data)).common_reg)).ctxt_sel) as isize) as *mut core::ffi::c_void));
                cam_vfe_bus_ver3_stop_wm_util(rsrc_data);
            }
        }
    } else {
        cam_vfe_bus_ver3_stop_wm_util(rsrc_data);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_stop_wm\0".as_ptr()) as *const u8), (1488 as i32), ((b"Stop VFE:%u WM:%d %s hw_ctxt_mask:0x%x\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).index, (((&raw mut (*(wm_res)).res_name)) as *mut u8), (*((*(rsrc_data)).out_rsrc_data)).dst_hw_ctxt_id_mask);
 };
}
 };
    (*(wm_res)).res_state = (((2 as i32)) as u32);
    (*(rsrc_data)).init_cfg_done = ((0 as i32)) != 0;
    (*(rsrc_data)).hfr_cfg_done = ((0 as i32)) != 0;
    ((*(rsrc_data)).ubwc_cfg_data).ubwc_updated = ((0 as i32)) != 0;
    (*(rsrc_data)).update_wm_format = ((0 as i32)) != 0;
    (*(rsrc_data)).update_wm_stride = ((0 as i32)) != 0;
    if ((((((*((*(rsrc_data)).out_rsrc_data)).mc_based) as i32)) != 0) || (((((*((*(rsrc_data)).out_rsrc_data)).cntxt_cfg_except) as i32)) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
                ((*((*(rsrc_data)).mc_data).wrapping_offset((i) as isize))).init_cfg_done = ((0 as i32)) != 0;
                (((*((*(rsrc_data)).mc_data).wrapping_offset((i) as isize))).ubwc_cfg_data).ubwc_updated = ((0 as i32)) != 0;
                (((*((*(rsrc_data)).mc_data).wrapping_offset((i) as isize))).cfg).updated = ((0 as i32)) != 0;
            }
        }
    }
    (*(common_data)).perf_cnt_en = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 1509
unsafe extern "C" fn cam_vfe_bus_ver3_handle_wm_done_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 1515
unsafe extern "C" fn cam_vfe_bus_ver3_handle_wm_done_bottom_half(mut wm_node: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 1521
unsafe extern "C" fn cam_vfe_bus_ver3_init_wm_resource(mut index: u32, mut ver3_bus_priv: *mut cam_vfe_bus_ver3_priv, mut ver3_hw_info: *mut cam_vfe_bus_ver3_hw_info, mut wm_res: *mut cam_isp_resource_node, mut comp_grp: *mut *mut cam_isp_resource_node, mut wm_name: *mut u8, mut line_based_config: u32, mut out_rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((184u64), (3264 as u32), ((b"cam_vfe_bus_ver3_init_wm_resource\0".as_ptr()) as *const u8), (1533 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((184u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((184u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_bus_ver3_wm_resource_data);
    if (!(!(rsrc_data).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_init_wm_resource\0".as_ptr()) as *const u8), (1536 as i32), ((b"VFE:%u Failed to alloc for WM res priv\0".as_ptr()) as *const u8), (*(((*(ver3_bus_priv)).common_data).hw_intf)).hw_idx);
 };
}
 };
        return ((12 as i32)).wrapping_neg();
    }
    if ((((((*(out_rsrc_data)).mc_based) as i32)) != 0) || (((((*(out_rsrc_data)).cntxt_cfg_except) as i32)) != 0)) {
        (*(rsrc_data)).mc_data = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((264 as u64), (3264 as u32), ((b"cam_vfe_bus_ver3_init_wm_resource\0".as_ptr()) as *const u8), (1542 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((264 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((264 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof((((3 as i32)) as u64), (88u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof((((3 as i32)) as u64), (88u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut cam_vfe_bus_ver3_wm_mc_data);
        if (!(!((*(rsrc_data)).mc_data).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init_wm_resource\0".as_ptr()) as *const u8), (1545 as i32), ((b"VFE:%u Failed to alloc for WM res mc data\0".as_ptr()) as *const u8), (*(((*(ver3_bus_priv)).common_data).hw_intf)).hw_idx);
 };
            return ((12 as i32)).wrapping_neg();
        }
    }
    (*(wm_res)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(rsrc_data)).index = index;
    (*(rsrc_data)).default_line_based = line_based_config;
    (*(rsrc_data)).hw_regs = (((((((&raw mut (*(ver3_hw_info)).bus_client_reg)) as *mut cam_vfe_bus_ver3_reg_offset_bus_client)).wrapping_offset((index) as isize))) as *mut cam_vfe_bus_ver3_reg_offset_bus_client);
    (*(rsrc_data)).common_data = (((&raw mut (*(ver3_bus_priv)).common_data)) as *mut cam_vfe_bus_ver3_common_data);
    (*(rsrc_data)).out_rsrc_data = out_rsrc_data;
    (*(comp_grp)) = (((((*(ver3_bus_priv)).comp_grp).wrapping_offset(((*((((((((&raw mut (*(ver3_hw_info)).bus_client_reg)) as *mut cam_vfe_bus_ver3_reg_offset_bus_client)).wrapping_offset((index) as isize))) as *mut cam_vfe_bus_ver3_reg_offset_bus_client))).comp_group) as isize))) as *mut cam_isp_resource_node);
    (*(wm_res)).res_state = (((1 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(wm_res)).list)) as *mut list_head));
    (*(wm_res)).start = Some(cam_vfe_bus_ver3_start_wm);
    (*(wm_res)).stop = Some(cam_vfe_bus_ver3_stop_wm);
    (*(wm_res)).top_half_handler = Some(cam_vfe_bus_ver3_handle_wm_done_top_half);
    (*(wm_res)).bottom_half_handler = Some(cam_vfe_bus_ver3_handle_wm_done_bottom_half);
    (*(wm_res)).hw_intf = ((*(ver3_bus_priv)).common_data).hw_intf;
    if !(wm_name).is_null() {
        scnprintf((((&raw mut (*(wm_res)).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), wm_name);
    }
    return (0 as i32);
}

// source line 1575
unsafe extern "C" fn cam_vfe_bus_ver3_deinit_wm_resource(mut wm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    (*(wm_res)).res_state = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(wm_res)).list)) as *mut list_head));
    (*(wm_res)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(wm_res)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(wm_res)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(wm_res)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(wm_res)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    rsrc_data = (((*(wm_res)).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
    (*(wm_res)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(rsrc_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if ((((((*((*(rsrc_data)).out_rsrc_data)).mc_based) as i32)) != 0) || (((((*((*(rsrc_data)).out_rsrc_data)).cntxt_cfg_except) as i32)) != 0)) {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(rsrc_data)).mc_data) as *const core::ffi::c_void)); } } else { { kvfree((((*(rsrc_data)).mc_data) as *const core::ffi::c_void)); } });
        (*(rsrc_data)).mc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_mc_data);
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 1604
unsafe extern "C" fn cam_vfe_bus_ver3_acquire_comp_grp(mut ver3_bus_priv: *mut cam_vfe_bus_ver3_priv, mut tasklet: *mut core::ffi::c_void, mut is_dual: u32, mut is_master: u32, mut comp_grp: *mut cam_isp_resource_node, mut comp_acq_args: *mut cam_vfe_bus_ver3_comp_grp_acquire_args) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_comp_grp_data = (((*(comp_grp)).res_priv) as *mut cam_vfe_bus_ver3_comp_grp_data);
    if (((*(comp_grp)).res_state) == ((((1 as i32)) as u32))) {
        (*(rsrc_data)).intra_client_mask = (((1 as i32)) as u32);
        (*(comp_grp)).tasklet_info = tasklet;
        (*(comp_grp)).res_state = (((2 as i32)) as u32);
        (*(rsrc_data)).is_master = is_master;
        (*(rsrc_data)).is_dual = is_dual;
        if (is_master) != 0 {
            (*(rsrc_data)).addr_sync_mode = (0 as u32);
        } else {
            (*(rsrc_data)).addr_sync_mode = (((1 as i32)) as u32);
        }
    } else {
        rsrc_data = (((*(comp_grp)).res_priv) as *mut cam_vfe_bus_ver3_comp_grp_data);
        if (((*(comp_grp)).res_state) == ((((4 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_acquire_comp_grp\0".as_ptr()) as *const u8), (1635 as i32), ((b"VFE:%u Invalid State %d comp_grp:%u\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(comp_grp)).res_state, (*(rsrc_data)).comp_grp_type);
 };
            return ((16 as i32)).wrapping_neg();
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_acquire_comp_grp\0".as_ptr()) as *const u8), (1641 as i32), ((b"Acquire VFE:%u comp_grp:%u\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).comp_grp_type);
 };
}
 };
    { let __lp = ((&raw mut (*(rsrc_data)).acquire_dev_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut (*(rsrc_data)).composite_mask)) as *mut u64; let __old = *__lp; let __nv = (__old | ((*(comp_acq_args)).composite_mask)); *__lp = __nv; __nv };
    return rc;
}

// source line 1649
unsafe extern "C" fn cam_vfe_bus_ver3_release_comp_grp(mut ver3_bus_priv: *mut cam_vfe_bus_ver3_priv, mut in_comp_grp: *mut cam_isp_resource_node) -> i32 {
    let mut in_rsrc_data: *mut cam_vfe_bus_ver3_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_comp_grp_data);
    if (!(!(in_comp_grp).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_release_comp_grp\0".as_ptr()) as *const u8), (1656 as i32), ((b"Invalid Params comp_grp %pK\0".as_ptr()) as *const u8), in_comp_grp);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(in_comp_grp)).res_state) == ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_release_comp_grp\0".as_ptr()) as *const u8), (1662 as i32), ((b"VFE:%u Already released comp_grp\0".as_ptr()) as *const u8), ((*(ver3_bus_priv)).common_data).core_index);
 };
        return (0 as i32);
    }
    if (((*(in_comp_grp)).res_state) == ((((4 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_release_comp_grp\0".as_ptr()) as *const u8), (1668 as i32), ((b"VFE:%u Invalid State %d\0".as_ptr()) as *const u8), ((*(ver3_bus_priv)).common_data).core_index, (*(in_comp_grp)).res_state);
 };
        return ((16 as i32)).wrapping_neg();
    }
    in_rsrc_data = (((*(in_comp_grp)).res_priv) as *mut cam_vfe_bus_ver3_comp_grp_data);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_release_comp_grp\0".as_ptr()) as *const u8), (1675 as i32), ((b"Release VFE:%u comp_grp:%u\0".as_ptr()) as *const u8), ((*(ver3_bus_priv)).common_data).core_index, (*(in_rsrc_data)).comp_grp_type);
 };
}
 };
    { let __lp = ((&raw mut (*(in_rsrc_data)).acquire_dev_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (((*(in_rsrc_data)).acquire_dev_cnt) == ((0 as u32))) {
        (*(in_rsrc_data)).dual_slave_core = (((2 as i32)) as u32);
        (*(in_rsrc_data)).addr_sync_mode = (0 as u32);
        (*(in_rsrc_data)).composite_mask = (0 as u64);
        (*(in_comp_grp)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(in_comp_grp)).res_state = (((1 as i32)) as u32);
    }
    return (0 as i32);
}

// source line 1692
unsafe extern "C" fn cam_vfe_bus_ver3_start_comp_grp(mut vfe_out_data: *mut cam_vfe_bus_ver3_vfe_out_data, mut bus_irq_reg_mask: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut comp_grp: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut comp_grp_rsrc_data: *mut cam_vfe_bus_ver3_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_comp_grp_data);
    let mut common_data: *mut cam_vfe_bus_ver3_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_common_data);
    '__lbl_skip_comp_cfg: {
        rc = (0 as i32);
        comp_grp = (*(vfe_out_data)).comp_grp;
        comp_grp_rsrc_data = (((*((*(vfe_out_data)).comp_grp)).res_priv) as *mut cam_vfe_bus_ver3_comp_grp_data);
        common_data = (*(comp_grp_rsrc_data)).common_data;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_start_comp_grp\0".as_ptr()) as *const u8), (1706 as i32), ((b"Start VFE:%u comp_grp:%d streaming state:%d comp_mask:0x%lX\0".as_ptr()) as *const u8), (*((*(comp_grp_rsrc_data)).common_data)).core_index, (*(comp_grp_rsrc_data)).comp_grp_type, (*(comp_grp)).res_state, (*(comp_grp_rsrc_data)).composite_mask);
 };
}
 };
        if (((*(comp_grp)).res_state) == ((((4 as i32)) as u32))) {
            return (0 as i32);
        }
        if (!((*(common_data)).comp_config_needed)) {
            break '__lbl_skip_comp_cfg;
        }
        if ((*(comp_grp_rsrc_data)).is_dual) != 0 {
            if ((*(comp_grp_rsrc_data)).is_master) != 0 {
                val = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).comp_cfg_0) as isize) as *mut core::ffi::c_void));
                { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((((*(comp_grp_rsrc_data)).comp_grp_type).wrapping_add((((14 as i32)) as u32)))) as u32))) as u32))); val = __nv; __nv };
                cam_io_w_mb(val, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).comp_cfg_0) as isize) as *mut core::ffi::c_void));
                val = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).comp_cfg_1) as isize) as *mut core::ffi::c_void));
                { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(comp_grp_rsrc_data)).comp_grp_type) as u32))) as u32))); val = __nv; __nv };
                cam_io_w_mb(val, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).comp_cfg_1) as isize) as *mut core::ffi::c_void));
            } else {
                val = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).comp_cfg_0) as isize) as *mut core::ffi::c_void));
                { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(comp_grp_rsrc_data)).comp_grp_type) as u32))) as u32))); val = __nv; __nv };
                { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((((*(comp_grp_rsrc_data)).comp_grp_type).wrapping_add((((14 as i32)) as u32)))) as u32))) as u32))); val = __nv; __nv };
                cam_io_w_mb(val, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).comp_cfg_0) as isize) as *mut core::ffi::c_void));
                val = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).comp_cfg_1) as isize) as *mut core::ffi::c_void));
                { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(comp_grp_rsrc_data)).comp_grp_type) as u32))) as u32))); val = __nv; __nv };
                cam_io_w_mb(val, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).comp_cfg_1) as isize) as *mut core::ffi::c_void));
            }
        }
    } // label: skip_comp_cfg
    if ((*(comp_grp_rsrc_data)).ubwc_static_ctrl) != 0 {
        val = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).ubwc_static_ctrl) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old | ((*(comp_grp_rsrc_data)).ubwc_static_ctrl)); val = __nv; __nv };
        cam_io_w_mb(val, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).ubwc_static_ctrl) as isize) as *mut core::ffi::c_void));
    }
    if ((*(comp_grp_rsrc_data)).mc_comp_done_mask) != 0 {
        (*(bus_irq_reg_mask).wrapping_offset(((0 as i32)) as isize)) = (*(comp_grp_rsrc_data)).mc_comp_done_mask;
    } else {
        (*(bus_irq_reg_mask).wrapping_offset(((0 as i32)) as isize)) = (*(comp_grp_rsrc_data)).comp_done_mask;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_start_comp_grp\0".as_ptr()) as *const u8), (1771 as i32), ((b"Start Done VFE:%u comp_grp:%d mc_based:%s bus_irq_mask_0: 0x%x comp_done_mask:0x%x mc_comp_done_mask:0x%x\0".as_ptr()) as *const u8), (*((*(comp_grp_rsrc_data)).common_data)).core_index, (*(comp_grp_rsrc_data)).comp_grp_type, (if ((((*(vfe_out_data)).mc_based) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (*(bus_irq_reg_mask).wrapping_offset(((0 as i32)) as isize)), (*(comp_grp_rsrc_data)).comp_done_mask, (*(comp_grp_rsrc_data)).mc_comp_done_mask);
 };
}
 };
    (*(comp_grp)).res_state = (((4 as i32)) as u32);
    return rc;
    0 as i32
}

// source line 1778
unsafe extern "C" fn cam_vfe_bus_ver3_stop_comp_grp(mut comp_grp: *mut cam_isp_resource_node) -> i32 {
    (*(comp_grp)).res_state = (((2 as i32)) as u32);
    return (0 as i32);
}

// source line 1786
unsafe extern "C" fn cam_vfe_bus_ver3_handle_comp_done_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 1792
unsafe extern "C" fn cam_vfe_bus_ver3_handle_comp_done_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload: *mut cam_vfe_bus_irq_evt_payload, mut comp_grp_id: *mut u32) -> i32 {
    let mut rc: i32 = ((-1i128) as i32);
    let mut vfe_out: *mut cam_vfe_bus_ver3_vfe_out_data = ((handler_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut comp_grp: *mut cam_isp_resource_node = (*(vfe_out)).comp_grp;
    let mut comp_grp_rsrc_data: *mut cam_vfe_bus_ver3_comp_grp_data = (((*(comp_grp)).res_priv) as *mut cam_vfe_bus_ver3_comp_grp_data);
    let mut cam_ife_irq_regs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut status_0: u32 = 0 as u32;
    if (!(!(evt_payload).is_null())) {
        return rc;
    }
    if ((((*(comp_grp_rsrc_data)).is_dual) != 0) && ((!(((*(comp_grp_rsrc_data)).is_master) != 0)))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_comp_done_bottom_half\0".as_ptr()) as *const u8), (1811 as i32), ((b"VFE:%u Invalid comp_grp:%u is_master:%u\0".as_ptr()) as *const u8), (*((*(comp_grp_rsrc_data)).common_data)).core_index, (*(comp_grp_rsrc_data)).comp_grp_type, (*(comp_grp_rsrc_data)).is_master);
 };
        return rc;
    }
    cam_ife_irq_regs = (((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32);
    status_0 = (*(cam_ife_irq_regs).wrapping_offset(((0 as i32)) as isize));
    if (((((((status_0) & ((*(comp_grp_rsrc_data)).comp_done_mask))) != 0) || (((((((*(evt_payload)).is_hw_ctxt_comp_done) as i32)) != 0) && ((((status_0) & ((*(comp_grp_rsrc_data)).mc_comp_done_mask))) != 0))))) || (((((*(evt_payload)).is_early_done) as i32)) != 0)) {
        (*(evt_payload)).evt_id = (((5 as i32)) as u32);
        rc = (0 as i32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_comp_done_bottom_half\0".as_ptr()) as *const u8), (1830 as i32), ((b"VFE:%u comp_grp:%d is_hw_ctxt_comp_irq:%s comp_done_mask:0x%x mc_comp_done_mask:0x%x Bus IRQ status_0:0x%x rc:%d\0".as_ptr()) as *const u8), (*((*(comp_grp_rsrc_data)).common_data)).core_index, (*(comp_grp_rsrc_data)).comp_grp_type, (if ((((*(evt_payload)).is_hw_ctxt_comp_done) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (*(comp_grp_rsrc_data)).comp_done_mask, (*(comp_grp_rsrc_data)).mc_comp_done_mask, status_0, rc);
 };
}
 };
    (*(comp_grp_id)) = (*(comp_grp_rsrc_data)).comp_grp_type;
    return rc;
}

// source line 1837
unsafe extern "C" fn cam_vfe_bus_ver3_init_comp_grp(mut index: u32, mut soc_info: *mut cam_hw_soc_info, mut ver3_bus_priv: *mut cam_vfe_bus_ver3_priv, mut ver3_hw_info: *mut cam_vfe_bus_ver3_hw_info, mut comp_grp: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver3_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_comp_grp_data);
    let mut vfe_soc_private: *mut cam_vfe_soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    let mut ddr_type: i32 = (0 as i32);
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((64u64), (3264 as u32), ((b"cam_vfe_bus_ver3_init_comp_grp\0".as_ptr()) as *const u8), (1848 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_bus_ver3_comp_grp_data);
    if (!(!(rsrc_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(comp_grp)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(comp_grp)).res_state = (((1 as i32)) as u32);
    (*(rsrc_data)).comp_grp_type = index;
    (*(rsrc_data)).common_data = (((&raw mut (*(ver3_bus_priv)).common_data)) as *mut cam_vfe_bus_ver3_common_data);
    (*(rsrc_data)).dual_slave_core = (((2 as i32)) as u32);
    (*(rsrc_data)).comp_done_mask = (*((((&raw mut (*(ver3_hw_info)).comp_done_mask)) as *mut u32)).wrapping_offset((index) as isize));
    (*(rsrc_data)).mc_comp_done_mask = (*((((&raw mut (*(ver3_hw_info)).mc_comp_done_mask)) as *mut u32)).wrapping_offset((index) as isize));
    if (((((*(rsrc_data)).comp_grp_type) != ((0 as u32)))) && ((((*(rsrc_data)).comp_grp_type) != ((((1 as i32)) as u32))))) {
        (*(rsrc_data)).ubwc_static_ctrl = (0 as u32);
    } else {
        ddr_type = cam_get_ddr_type();
        if ((((ddr_type) == ((8 as i32)))) || (((ddr_type) == ((9 as i32))))) {
            (*(rsrc_data)).ubwc_static_ctrl = (*((((&raw mut (*(vfe_soc_private)).ubwc_static_ctrl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        } else {
            (*(rsrc_data)).ubwc_static_ctrl = (*((((&raw mut (*(vfe_soc_private)).ubwc_static_ctrl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        }
    }
    (*(comp_grp)).top_half_handler = Some(cam_vfe_bus_ver3_handle_comp_done_top_half);
    (*(comp_grp)).hw_intf = ((*(ver3_bus_priv)).common_data).hw_intf;
    return (0 as i32);
}

// source line 1883
unsafe extern "C" fn cam_vfe_bus_ver3_deinit_comp_grp(mut comp_grp: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver3_comp_grp_data = (((*(comp_grp)).res_priv) as *mut cam_vfe_bus_ver3_comp_grp_data);
    (*(comp_grp)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(comp_grp)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(comp_grp)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(comp_grp)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(comp_grp)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    (*(comp_grp)).res_state = (0 as u32);
    (*(comp_grp)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(rsrc_data).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_deinit_comp_grp\0".as_ptr()) as *const u8), (1900 as i32), ((b"comp_grp_priv is NULL\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 1908
unsafe extern "C" fn cam_vfe_bus_ver3_get_secure_mode(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut secure_mode: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut mode: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    rsrc_data = (((*((*(secure_mode)).res)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    mode = (((*(secure_mode)).data) as *mut u32);
    (*(mode)) = (((if (((*(rsrc_data)).secure_mode) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32);
    return (0 as i32);
}

// source line 1924
unsafe extern "C" fn cam_vfe_bus_ver3_acquire_vfe_out(mut bus_priv: *mut core::ffi::c_void, mut acquire_args: *mut core::ffi::c_void, mut args_size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vfe_out_res_id: u32 = 0 as u32;
    let mut ver3_bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut acq_args: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    let mut out_acquire_args: *mut cam_vfe_hw_vfe_out_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_vfe_out_acquire_args);
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut secure_caps: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    let mut comp_acq_args: cam_vfe_bus_ver3_comp_grp_acquire_args = core::mem::zeroed::<cam_vfe_bus_ver3_comp_grp_acquire_args>();
    let mut outmap_index: u32 = 0 as u32;
    let mut comp_grp_rsrc_data: *mut cam_vfe_bus_ver3_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_comp_grp_data);
    '__lbl_end: {
        '__lbl_release_wm: {
            rc = ((19 as i32)).wrapping_neg();
            ver3_bus_priv = ((bus_priv) as *mut cam_vfe_bus_ver3_priv);
            acq_args = ((acquire_args) as *mut cam_vfe_acquire_args);
            rsrc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
            rsrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
            secure_caps = (0 as u32);
            comp_acq_args = { let mut __init: cam_vfe_bus_ver3_comp_grp_acquire_args = core::mem::zeroed();
__init.comp_grp_id = (0 as u32);
__init };
            outmap_index = (((42 as i32)) as u32);
            comp_grp_rsrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_comp_grp_data);
            if (((!(!(bus_priv).is_null()))) || ((!(!(acquire_args).is_null())))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_acquire_vfe_out\0".as_ptr()) as *const u8), (1942 as i32), ((b"Invalid Param\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            out_acquire_args = (((&raw mut (*(acq_args)).vfe_out)) as *mut cam_vfe_hw_vfe_out_acquire_args);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_acquire_vfe_out\0".as_ptr()) as *const u8), (1952 as i32), ((b"VFE:%u Acquire out_type:0x%X use_hw_ctxt:%s hw_ctx_id:0x%x\0".as_ptr()) as *const u8), ((*(ver3_bus_priv)).common_data).core_index, (*((*(out_acquire_args)).out_port_info)).res_type, (if ((((*(out_acquire_args)).use_hw_ctxt) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (*((*(out_acquire_args)).out_port_info)).hw_context_id);
 };
}
 };
            vfe_out_res_id = cam_vfe_bus_ver3_get_out_res_id_and_index(ver3_bus_priv, (*((*(out_acquire_args)).out_port_info)).res_type, (((&raw mut (outmap_index))) as *mut u32));
            if ((((vfe_out_res_id) == ((((42 as i32)) as u32)))) || (((outmap_index) >= ((*(ver3_bus_priv)).num_out)))) {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_acquire_vfe_out\0".as_ptr()) as *const u8), (1964 as i32), ((b"VFE:%u target does not support req res id :0x%x outtype:%d index:%d\0".as_ptr()) as *const u8), ((*(ver3_bus_priv)).common_data).core_index, (*((*(out_acquire_args)).out_port_info)).res_type, vfe_out_res_id, outmap_index);
 };
                return ((19 as i32)).wrapping_neg();
            }
            rsrc_node = (((((*(ver3_bus_priv)).vfe_out).wrapping_offset((outmap_index) as isize))) as *mut cam_isp_resource_node);
            rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
            comp_grp_rsrc_data = (((*((*(rsrc_data)).comp_grp)).res_priv) as *mut cam_vfe_bus_ver3_comp_grp_data);
            if (((*(rsrc_node)).res_state) != ((((1 as i32)) as u32))) {
                if ((((((((((*(rsrc_data)).mc_based) as i32)) != 0) || (((((*(rsrc_data)).cntxt_cfg_except) as i32)) != 0))) && (((((*(out_acquire_args)).use_hw_ctxt) as i32)) != 0))) && ((!(((((*(rsrc_data)).dst_hw_ctxt_id_mask) & ((*((*(out_acquire_args)).out_port_info)).hw_context_id))) != 0)))) {
                    { let __lp = ((&raw mut (*(rsrc_data)).dst_hw_ctxt_id_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*((*(out_acquire_args)).out_port_info)).hw_context_id)); *__lp = __nv; __nv };
                    (*(out_acquire_args)).rsrc_node = rsrc_node;
                    rc = (0 as i32);
                    break '__lbl_end;
                } else {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_acquire_vfe_out\0".as_ptr()) as *const u8), (1988 as i32), ((b"VFE:%u out_type:0x%X mc_cap:%s cntxt_except:%s resource not available state:%d dst_hw_ctxt_id_mask:0x%x req_ctxt_id:0x%x\0".as_ptr()) as *const u8), ((*(ver3_bus_priv)).common_data).core_index, vfe_out_res_id, (if ((((*(rsrc_data)).mc_based) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if ((((*(rsrc_data)).cntxt_cfg_except) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (*(rsrc_node)).res_state, (*(rsrc_data)).dst_hw_ctxt_id_mask, (*((*(out_acquire_args)).out_port_info)).hw_context_id);
 };
                    rc = ((16 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            }
            (*((*(rsrc_data)).common_data)).event_cb = (*(acq_args)).event_cb;
            (*((*(rsrc_data)).common_data)).r#priv = (*(acq_args)).r#priv;
            (*((*(rsrc_data)).common_data)).disable_ubwc_comp = (*(out_acquire_args)).disable_ubwc_comp;
            (*(rsrc_data)).r#priv = (*(acq_args)).r#priv;
            (*(rsrc_data)).bus_priv = ver3_bus_priv;
            (*(rsrc_data)).limiter_enabled = ((0 as i32)) != 0;
            (comp_acq_args).composite_mask = (((1 as u64)) << ((vfe_out_res_id) as u32));
            if (*(out_acquire_args)).use_hw_ctxt {
                { let __lp = ((&raw mut (*(rsrc_data)).dst_hw_ctxt_id_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*((*(out_acquire_args)).out_port_info)).hw_context_id)); *__lp = __nv; __nv };
            }
            if (!((((((((*(ver3_bus_priv)).common_data).supported_irq) as u64)) & ((16 as u64)))) != 0)) {
                (*((*(rsrc_data)).common_data)).buf_done_controller = (*(acq_args)).buf_done_controller;
                if ((*(comp_grp_rsrc_data)).mc_comp_done_mask) != 0 {
                    (*((*(rsrc_data)).common_data)).mc_comp_buf_done_controller = (*(acq_args)).mc_comp_buf_done_controller;
                }
            }
            secure_caps = ((cam_vfe_bus_ver3_can_be_secure((*(rsrc_data)).out_type)) as u32);
            mode = (*((*(out_acquire_args)).out_port_info)).secure_mode;
            mutex_lock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
            if (secure_caps) != 0 {
                if (!(((*((*(rsrc_data)).common_data)).num_sec_out) != 0)) {
                    (*(rsrc_data)).secure_mode = mode;
                    (*((*(rsrc_data)).common_data)).secure_mode = mode;
                } else {
                    if ((mode) == ((*((*(rsrc_data)).common_data)).secure_mode)) {
                        (*(rsrc_data)).secure_mode = (*((*(rsrc_data)).common_data)).secure_mode;
                    } else {
                        rc = ((22 as i32)).wrapping_neg();
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_ver3_acquire_vfe_out\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_acquire_vfe_out\0".as_ptr()) as *const u8), (2037 as i32), ((b"VFE:%u Mismatch: Acquire mode[%d], drvr mode[%d]\0".as_ptr()) as *const u8), ((*(ver3_bus_priv)).common_data).core_index, (*((*(rsrc_data)).common_data)).secure_mode, mode);
 };
 };
                        mutex_unlock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
                        return rc;
                    }
                }
                { let __lp = ((&raw mut (*((*(rsrc_data)).common_data)).num_sec_out)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            mutex_unlock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
            (*(ver3_bus_priv)).tasklet_info = (*(acq_args)).tasklet;
            (*(rsrc_node)).is_rdi_primary_res = ((0 as i32)) != 0;
            (*(rsrc_node)).res_id = (*((*(out_acquire_args)).out_port_info)).res_type;
            (*(rsrc_node)).tasklet_info = (*(acq_args)).tasklet;
            (*(rsrc_node)).cdm_ops = (((*(out_acquire_args)).cdm_ops) as *mut core::ffi::c_void);
            (*((*(rsrc_data)).common_data)).cdm_util_ops = (*(out_acquire_args)).cdm_ops;
            (*(rsrc_data)).format = (*((*(out_acquire_args)).out_port_info)).format;
            if (((((*(rsrc_data)).out_type) == ((((9 as i32)) as u32)))) && ((((*(rsrc_data)).format) == ((((45 as i32)) as u32))))) {
                (*(rsrc_data)).num_wm = (((1 as i32)) as u32);
            }
            if (((*(rsrc_data)).out_type) == ((((37 as i32)) as u32))) {
                match (((*(rsrc_data)).format) as i128) {
                    3 | 14 | 15 | 16 | 17 | 54 | 49 => '__kf_sw_1: {
                        (*(rsrc_data)).num_wm = (((1 as i32)) as u32);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        break '__kf_sw_1;
                    },
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_2; }
                    rc = cam_vfe_bus_ver3_acquire_wm(ver3_bus_priv, out_acquire_args, (*(acq_args)).tasklet, vfe_out_res_id, ((i) as u32), (((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node), (((&raw mut (comp_acq_args).comp_grp_id)) as *mut u32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_acquire_vfe_out\0".as_ptr()) as *const u8), (2088 as i32), ((b"Failed to acquire WM VFE:%u out_type:%d rc:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, vfe_out_res_id, rc);
 };
                        break '__lbl_release_wm;
                    }
                }
            }
            rc = cam_vfe_bus_ver3_acquire_comp_grp(ver3_bus_priv, (*(acq_args)).tasklet, (*(out_acquire_args)).is_dual, (*(out_acquire_args)).is_master, (*(rsrc_data)).comp_grp, (((&raw mut (comp_acq_args))) as *mut cam_vfe_bus_ver3_comp_grp_acquire_args));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_acquire_vfe_out\0".as_ptr()) as *const u8), (2105 as i32), ((b"Failed to acquire comp_grp VFE:%u out_typp:%d rc:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, vfe_out_res_id, rc);
 };
                break '__lbl_release_wm;
            }
            (*(rsrc_data)).is_dual = (*(out_acquire_args)).is_dual;
            (*(rsrc_data)).is_master = (*(out_acquire_args)).is_master;
            (*(rsrc_node)).res_state = (((2 as i32)) as u32);
            (*(out_acquire_args)).rsrc_node = rsrc_node;
            (*(out_acquire_args)).comp_grp_id = (comp_acq_args).comp_grp_id;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_acquire_vfe_out\0".as_ptr()) as *const u8), (2116 as i32), ((b"VFE:%u Acquire successful\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index);
 };
}
 };
            return rc;
        } // label: release_wm
        {
            { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
                cam_vfe_bus_ver3_release_wm(((ver3_bus_priv) as *mut core::ffi::c_void), (((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 2128
unsafe extern "C" fn cam_vfe_bus_ver3_release_vfe_out(mut bus_priv: *mut core::ffi::c_void, mut release_args: *mut core::ffi::c_void, mut args_size: u32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut vfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut secure_caps: u32 = (0 as u32);
    if (((!(!(bus_priv).is_null()))) || ((!(!(release_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_release_vfe_out\0".as_ptr()) as *const u8), (2138 as i32), ((b"Invalid input bus_priv %pK release_args %pK\0".as_ptr()) as *const u8), bus_priv, release_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    vfe_out = ((release_args) as *mut cam_isp_resource_node);
    rsrc_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    if (((*(vfe_out)).res_state) != ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_release_vfe_out\0".as_ptr()) as *const u8), (2149 as i32), ((b"Invalid resource state:%d VFE:%u out_type:0x%X\0".as_ptr()) as *const u8), (*(vfe_out)).res_state, (*((*(rsrc_data)).common_data)).core_index, (*(vfe_out)).res_id);
 };
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            cam_vfe_bus_ver3_release_wm(bus_priv, (((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
        }
    }
    if (((((*(rsrc_data)).out_type) == ((((9 as i32)) as u32)))) && ((((*(rsrc_data)).format) == ((((45 as i32)) as u32))))) {
        (*(rsrc_data)).num_wm = (((2 as i32)) as u32);
    }
    if (((*(rsrc_data)).out_type) == ((((37 as i32)) as u32))) {
        match (((*(rsrc_data)).format) as i128) {
            3 | 14 | 15 | 16 | 17 | 54 | 49 => '__kf_sw_2: {
                (*(rsrc_data)).num_wm = (((2 as i32)) as u32);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                break '__kf_sw_2;
            },
        }
    }
    if !((*(rsrc_data)).comp_grp).is_null() {
        cam_vfe_bus_ver3_release_comp_grp(((bus_priv) as *mut cam_vfe_bus_ver3_priv), (*(rsrc_data)).comp_grp);
    }
    (*(vfe_out)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(vfe_out)).cdm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(rsrc_data)).dst_hw_ctxt_id_mask = (0 as u32);
    secure_caps = ((cam_vfe_bus_ver3_can_be_secure((*(rsrc_data)).out_type)) as u32);
    mutex_lock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
    if (secure_caps) != 0 {
        if (((*(rsrc_data)).secure_mode) == ((*((*(rsrc_data)).common_data)).secure_mode)) {
            { let __lp = ((&raw mut (*((*(rsrc_data)).common_data)).num_sec_out)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            (*(rsrc_data)).secure_mode = (0 as u32);
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_release_vfe_out\0".as_ptr()) as *const u8), (2202 as i32), ((b"VFE:%u driver[%d],resource[%d] mismatch\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*((*(rsrc_data)).common_data)).secure_mode, (*(rsrc_data)).secure_mode);
 };
        }
        if (!(((*((*(rsrc_data)).common_data)).num_sec_out) != 0)) {
            (*((*(rsrc_data)).common_data)).secure_mode = (0 as u32);
        }
    }
    mutex_unlock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
    if (((*(vfe_out)).res_state) == ((((2 as i32)) as u32))) {
        (*(vfe_out)).res_state = (((1 as i32)) as u32);
    }
    return (0 as i32);
}

// source line 2217
unsafe extern "C" fn cam_vfe_bus_ver3_start_vfe_out(mut vfe_out: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut common_data: *mut cam_vfe_bus_ver3_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_common_data);
    let mut bus_irq_reg_mask: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut rup_irq_reg_mask: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut source_group: u32 = 0 as u32;
    let mut comp_grp_rsrc_data: *mut cam_vfe_bus_ver3_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_comp_grp_data);
    '__lbl_end: {
        rc = (0 as i32);
        rsrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
        common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_common_data);
        source_group = (0 as u32);
        comp_grp_rsrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_comp_grp_data);
        if (!(!(vfe_out).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_start_vfe_out\0".as_ptr()) as *const u8), (2229 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        rsrc_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
        comp_grp_rsrc_data = (((*((*(rsrc_data)).comp_grp)).res_priv) as *mut cam_vfe_bus_ver3_comp_grp_data);
        common_data = (*(rsrc_data)).common_data;
        source_group = (*(rsrc_data)).source_group;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_start_vfe_out\0".as_ptr()) as *const u8), (2239 as i32), ((b"Start VFE:%u out_type:0x%X\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).out_type);
 };
}
 };
        if (((*(vfe_out)).res_state) != ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_start_vfe_out\0".as_ptr()) as *const u8), (2245 as i32), ((b"Invalid resource state:%d VFE:%u out_type:0x%X\0".as_ptr()) as *const u8), (*(vfe_out)).res_state, (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).out_type);
 };
            return ((13 as i32)).wrapping_neg();
        }
        if (!((*((*(rsrc_data)).common_data)).init_irq_subscribed)) {
            rc = cam_vfe_bus_ver3_subscribe_init_irq((*(rsrc_data)).bus_priv);
            if (rc) != 0 {
                return rc;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
                rc = cam_vfe_bus_ver3_start_wm((((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if (rc) != 0 {
                    return rc;
                }
            }
        }
        memset((((((&raw mut (bus_irq_reg_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (8u64));
        rc = cam_vfe_bus_ver3_start_comp_grp(rsrc_data, (((&raw mut (bus_irq_reg_mask))) as *mut u32));
        if ((((*(rsrc_data)).is_dual) != 0) && ((!(((*(rsrc_data)).is_master) != 0)))) {
            break '__lbl_end;
        }
        if ((*(comp_grp_rsrc_data)).mc_comp_done_mask) != 0 {
            if (!(!((*(common_data)).mc_comp_buf_done_controller).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_start_vfe_out\0".as_ptr()) as *const u8), (2270 as i32), ((b"MC comp buf done ctrler is NULL\0".as_ptr()) as *const u8));
 };
                return ((1 as i32)).wrapping_neg();
            }
            (*(rsrc_data)).mc_comp_irq_handle = cam_irq_controller_subscribe_irq((*(common_data)).mc_comp_buf_done_controller, (((1 as i32)) as u32), (((&raw mut (bus_irq_reg_mask))) as *mut u32), ((vfe_out) as *mut core::ffi::c_void), Some(cam_vfe_bus_ver3_handle_mc_comp_done_top_half), (*(vfe_out)).bottom_half_handler, (*(vfe_out)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
            if (((*(rsrc_data)).mc_comp_irq_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_start_vfe_out\0".as_ptr()) as *const u8), (2287 as i32), ((b"Subscribe  MC comp IRQ failed for VFE out_res %d, VFE:%u\0".as_ptr()) as *const u8), (*(vfe_out)).res_id, (*((*(rsrc_data)).common_data)).core_index);
 };
                (*(rsrc_data)).mc_comp_irq_handle = (0 as i32);
                return ((14 as i32)).wrapping_neg();
            }
        } else {
            (*(vfe_out)).irq_handle = cam_irq_controller_subscribe_irq((*(common_data)).buf_done_controller, (((1 as i32)) as u32), (((&raw mut (bus_irq_reg_mask))) as *mut u32), ((vfe_out) as *mut core::ffi::c_void), (*(vfe_out)).top_half_handler, (*(vfe_out)).bottom_half_handler, (*(vfe_out)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
            if (((*(vfe_out)).irq_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_start_vfe_out\0".as_ptr()) as *const u8), (2304 as i32), ((b"Subscribe IRQ failed for VFE out_res %d, VFE:%u\0".as_ptr()) as *const u8), (*(vfe_out)).res_id, (*((*(rsrc_data)).common_data)).core_index);
 };
                (*(vfe_out)).irq_handle = (0 as i32);
                return ((14 as i32)).wrapping_neg();
            }
        }
        if ((*(rsrc_data)).early_done_mask) != 0 {
            memset((((((&raw mut (bus_irq_reg_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (8u64));
            (*((((&raw mut (bus_irq_reg_mask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(rsrc_data)).early_done_mask;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_start_vfe_out\0".as_ptr()) as *const u8), (2318 as i32), ((b"VFE:%u out_type:0x%X %s bus_irq_mask_0:0x%X for Early done\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).out_type, (((&raw mut ((*((*(rsrc_data)).wm_res).wrapping_offset(((0 as i32)) as isize))).res_name)) as *mut u8), (*((((&raw mut (bus_irq_reg_mask))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
            (*(rsrc_data)).early_done_irq_handle = cam_irq_controller_subscribe_irq(((*((*(rsrc_data)).bus_priv)).common_data).bus_irq_controller, (((1 as i32)) as u32), (((&raw mut (bus_irq_reg_mask))) as *mut u32), ((vfe_out) as *mut core::ffi::c_void), (*(vfe_out)).top_half_handler, (*(vfe_out)).bottom_half_handler, (*((*(rsrc_data)).bus_priv)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
            if (((*(rsrc_data)).early_done_irq_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_start_vfe_out\0".as_ptr()) as *const u8), (2333 as i32), ((b"VFE:%u Failed to subscribe Early done IRQ\0".as_ptr()) as *const u8), ((*((*(rsrc_data)).bus_priv)).common_data).core_index);
 };
                (*(rsrc_data)).early_done_irq_handle = (0 as i32);
                return ((14 as i32)).wrapping_neg();
            }
        }
        if ((((((((*(common_data)).is_lite) as i32)) != 0) || (((source_group) > ((0 as u32)))))) && ((!((*(vfe_out)).is_rdi_primary_res)))) {
            break '__lbl_end;
        }
        if ((((((((*(common_data)).supported_irq) as u64)) & ((8 as u64)))) != 0) && ((!(((*((((&raw mut (*(common_data)).rup_irq_handle)) as *mut i32)).wrapping_offset((source_group) as isize))) != 0)))) {
            memset((((((&raw mut (rup_irq_reg_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (8u64));
            { let __lp = ((((((&raw mut (rup_irq_reg_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((source_group) as u32))) as u32))); *__lp = __nv; __nv };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_start_vfe_out\0".as_ptr()) as *const u8), (2353 as i32), ((b"VFE:%u out_type:0x%X bus_irq_mask_0:0x%X for RUP\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).out_type, (*((((&raw mut (rup_irq_reg_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
            (*((((&raw mut (*(common_data)).rup_irq_handle)) as *mut i32)).wrapping_offset((source_group) as isize)) = cam_irq_controller_subscribe_irq((*(common_data)).bus_irq_controller, (0 as u32), (((&raw mut (rup_irq_reg_mask))) as *mut u32), ((vfe_out) as *mut core::ffi::c_void), Some(cam_vfe_bus_ver3_handle_rup_top_half), Some(cam_vfe_bus_ver3_handle_rup_bottom_half), (*(vfe_out)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (((1 as i32)) as u32));
            if (((*((((&raw mut (*(common_data)).rup_irq_handle)) as *mut i32)).wrapping_offset((source_group) as isize))) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_start_vfe_out\0".as_ptr()) as *const u8), (2369 as i32), ((b"VFE:%u Failed to subscribe RUP IRQ\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index);
 };
                (*((((&raw mut (*(common_data)).rup_irq_handle)) as *mut i32)).wrapping_offset((source_group) as isize)) = (0 as i32);
                return ((14 as i32)).wrapping_neg();
            }
        }
    } // label: end
    (*(vfe_out)).res_state = (((4 as i32)) as u32);
    return rc;
    0 as i32
}

// source line 2380
unsafe extern "C" fn cam_vfe_bus_ver3_stop_vfe_out(mut vfe_out: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut common_data: *mut cam_vfe_bus_ver3_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_common_data);
    if (!(!(vfe_out).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_stop_vfe_out\0".as_ptr()) as *const u8), (2388 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    common_data = (*(rsrc_data)).common_data;
    if (((((*(vfe_out)).res_state) == ((((1 as i32)) as u32)))) || ((((*(vfe_out)).res_state) == ((((2 as i32)) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_stop_vfe_out\0".as_ptr()) as *const u8), (2399 as i32), ((b"Stop VFE:%u out_type:0x%X state:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).out_type, (*(vfe_out)).res_state);
 };
}
 };
        return rc;
    }
    rc = cam_vfe_bus_ver3_stop_comp_grp((*(rsrc_data)).comp_grp);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            rc = cam_vfe_bus_ver3_stop_wm((((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
        }
    }
    if ((*((((&raw mut (*(common_data)).rup_irq_handle)) as *mut i32)).wrapping_offset(((*(rsrc_data)).source_group) as isize))) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*(common_data)).bus_irq_controller, (((*((((&raw mut (*(common_data)).rup_irq_handle)) as *mut i32)).wrapping_offset(((*(rsrc_data)).source_group) as isize))) as u32));
        (*((((&raw mut (*(common_data)).rup_irq_handle)) as *mut i32)).wrapping_offset(((*(rsrc_data)).source_group) as isize)) = (0 as i32);
    }
    if ((*(vfe_out)).irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*(common_data)).buf_done_controller, (((*(vfe_out)).irq_handle) as u32));
        (*(vfe_out)).irq_handle = (0 as i32);
    }
    if ((*(rsrc_data)).mc_comp_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*(common_data)).mc_comp_buf_done_controller, (((*(rsrc_data)).mc_comp_irq_handle) as u32));
        (*(rsrc_data)).mc_comp_irq_handle = (0 as i32);
    }
    if ((*(rsrc_data)).early_done_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*(common_data)).bus_irq_controller, (((*(rsrc_data)).early_done_irq_handle) as u32));
        (*(rsrc_data)).early_done_irq_handle = (0 as i32);
    }
    if (*((*(rsrc_data)).common_data)).init_irq_subscribed {
        cam_vfe_bus_ver3_unsubscribe_init_irq((*(rsrc_data)).bus_priv);
    }
    (*(vfe_out)).res_state = (((2 as i32)) as u32);
    return rc;
}

// source line 2440
unsafe extern "C" fn cam_vfe_bus_ver3_out_done_top_half_util(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload, mut evt_payload: *mut cam_vfe_bus_irq_evt_payload, mut out_rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data) -> i32 {
    let mut status_0: u32 = 0 as u32;
    let mut status_1: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut wm_rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut comp_rsrc_data: *mut cam_vfe_bus_ver3_comp_grp_data = (((*((*(out_rsrc_data)).comp_grp)).res_priv) as *mut cam_vfe_bus_ver3_comp_grp_data);
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    (*(evt_payload)).core_index = (*((*(out_rsrc_data)).common_data)).core_index;
    (*(evt_payload)).evt_id = evt_id;
    wm_rsrc_data = ((((*((*(out_rsrc_data)).wm_res).wrapping_offset(((0 as i32)) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
    if (((*(th_payload)).num_registers) <= ((((7 as i32)) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_1; }
                (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_out_done_top_half_util\0".as_ptr()) as *const u8), (2462 as i32), ((b"VFE:%u Bus IRQ status_%d: 0x%X\0".as_ptr()) as *const u8), (*((*(out_rsrc_data)).common_data)).core_index, i, (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize)));
 };
}
 };
            }
        }
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_out_done_top_half_util\0".as_ptr()) as *const u8), (2466 as i32), ((b"Index out of bounds for num of registers %d, max allowed is %d\0".as_ptr()) as *const u8), (*(th_payload)).num_registers, (7 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    status_0 = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    if ((((((*(evt_payload)).is_hw_ctxt_comp_done) as i32)) != 0) && ((!(((*(comp_rsrc_data)).mc_comp_done_mask) != 0)))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_out_done_top_half_util\0".as_ptr()) as *const u8), (2475 as i32), ((b"Invalid configuration for hw ctxt comp buf done\0".as_ptr()) as *const u8));
 };
        return ((1 as i32)).wrapping_neg();
    }
    if (((((status_0) & ((*(comp_rsrc_data)).comp_done_mask))) != 0) || (((((((*(evt_payload)).is_hw_ctxt_comp_done) as i32)) != 0) && ((((status_0) & ((*(comp_rsrc_data)).mc_comp_done_mask))) != 0)))) {
        (*(evt_payload)).last_consumed_addr = cam_io_r_mb(((((*((*(wm_rsrc_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_rsrc_data)).hw_regs)).addr_status_0) as isize) as *mut core::ffi::c_void));
        trace_cam_log_event(((b"bufdone\0".as_ptr()) as *const u8), ((b"bufdone_IRQ\0".as_ptr()) as *const u8), ((status_0) as u64), (((*(comp_rsrc_data)).comp_grp_type) as u64));
    }
    if (((*(th_payload)).num_registers) >= ((((2 as i32)) as u32))) {
        status_1 = (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize));
        if (((status_1) & ((*(out_rsrc_data)).early_done_mask))) != 0 {
            (*(evt_payload)).is_early_done = ((1 as i32)) != 0;
            trace_cam_log_event(((b"earlydone\0".as_ptr()) as *const u8), ((b"earlydone_IRQ\0".as_ptr()) as *const u8), ((status_1) as u64), ((((*((*(out_rsrc_data)).wm_res).wrapping_offset(((0 as i32)) as isize))).res_id) as u64));
        }
    }
    if (((status_0) & ((((1 as i32)) as u32)))) != 0 {
        trace_cam_log_event(((b"UnexpectedRUP\0".as_ptr()) as *const u8), ((b"RUP_IRQ\0".as_ptr()) as *const u8), ((status_0) as u64), (((40 as i32)) as u64));
    }
    return (0 as i32);
}

// source line 2502
unsafe extern "C" fn cam_vfe_bus_ver3_handle_vfe_out_done_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut out_rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut evt_payload: *mut cam_vfe_bus_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_irq_evt_payload);
    vfe_out = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    if (!(!(vfe_out).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_ver3_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8), (2513 as i32), ((b"No resource\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    out_rsrc_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    rc = cam_vfe_bus_ver3_get_evt_payload((*(out_rsrc_data)).common_data, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_bus_irq_evt_payload));
    if (rc) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_1; }
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_ver3_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_vfe_bus_ver3_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8), (2524 as i32), ((b"VFE:%u Bus IRQ status_%d: 0x%X\0".as_ptr()) as *const u8), (*((*(out_rsrc_data)).common_data)).core_index, i, (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize)));
 };
 };
            }
        }
        return rc;
    }
    (*(evt_payload)).is_hw_ctxt_comp_done = ((0 as i32)) != 0;
    rc = cam_vfe_bus_ver3_out_done_top_half_util(evt_id, th_payload, evt_payload, out_rsrc_data);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8), (2532 as i32), ((b"Failed to process out done top half rc:%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8), (2537 as i32), ((b"VFE:%u Exit\0".as_ptr()) as *const u8), (*((*(out_rsrc_data)).common_data)).core_index);
 };
}
 };
    return rc;
}

// source line 2541
unsafe extern "C" fn cam_vfe_bus_ver3_handle_mc_comp_done_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut out_rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut evt_payload: *mut cam_vfe_bus_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_irq_evt_payload);
    vfe_out = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    if (!(!(vfe_out).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_ver3_handle_mc_comp_done_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_mc_comp_done_top_half\0".as_ptr()) as *const u8), (2552 as i32), ((b"No resource\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    out_rsrc_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_mc_comp_done_top_half\0".as_ptr()) as *const u8), (2559 as i32), ((b"VFE:%u MC comp done res: %s\0".as_ptr()) as *const u8), (*((*(out_rsrc_data)).common_data)).core_index, (((&raw mut ((*((*(out_rsrc_data)).wm_res).wrapping_offset(((0 as i32)) as isize))).res_name)) as *mut u8));
 };
}
 };
    rc = cam_vfe_bus_ver3_get_evt_payload((*(out_rsrc_data)).common_data, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_bus_irq_evt_payload));
    if (rc) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_1; }
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_ver3_handle_mc_comp_done_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_vfe_bus_ver3_handle_mc_comp_done_top_half\0".as_ptr()) as *const u8), (2565 as i32), ((b"VFE:%u Bus IRQ status_%d: 0x%X\0".as_ptr()) as *const u8), (*((*(out_rsrc_data)).common_data)).core_index, i, (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize)));
 };
 };
            }
        }
        return rc;
    }
    (*(evt_payload)).is_hw_ctxt_comp_done = ((1 as i32)) != 0;
    rc = cam_vfe_bus_ver3_out_done_top_half_util(evt_id, th_payload, evt_payload, out_rsrc_data);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_mc_comp_done_top_half\0".as_ptr()) as *const u8), (2573 as i32), ((b"Failed to process out done top half rc:%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    return rc;
}

// source line 2580
unsafe extern "C" fn cam_vfe_bus_ver3_handle_vfe_out_done_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut vfe_out: *mut cam_isp_resource_node = ((handler_priv) as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut evt_payload: *mut cam_vfe_bus_irq_evt_payload = ((evt_payload_priv) as *mut cam_vfe_bus_irq_evt_payload);
    let mut evt_info: cam_isp_hw_event_info = { let mut __init: cam_isp_hw_event_info = core::mem::zeroed();
__init.res_type = (0 as u32);
__init };
    let mut bufdone_evt_info: cam_isp_hw_bufdone_event_info = { let mut __init: cam_isp_hw_bufdone_event_info = core::mem::zeroed();
__init.res_id = (0 as u32);
__init };
    let mut ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut evt_id: u32 = (0 as u32);
    let mut comp_grp_id: u32 = (0 as u32);
    rc = cam_vfe_bus_ver3_handle_comp_done_bottom_half(((rsrc_data) as *mut core::ffi::c_void), evt_payload, (((&raw mut (comp_grp_id))) as *mut u32));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_vfe_out_done_bottom_half\0".as_ptr()) as *const u8), (2599 as i32), ((b"VFE:%u out_type:0x%x mc_based:%s cntxt_cfg_except:%s is_early_done:%s comp_grp_id:%d rc:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, (*(rsrc_data)).out_type, (if ((((*(rsrc_data)).mc_based) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if ((((*(rsrc_data)).cntxt_cfg_except) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if ((((*(evt_payload)).is_early_done) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), comp_grp_id, rc);
 };
}
 };
    ctx = (*(rsrc_data)).r#priv;
    match ((rc) as i128) {
        0 => '__kf_sw_1: {
            evt_id = (*(evt_payload)).evt_id;
            (evt_info).res_type = (*(vfe_out)).res_type;
            (evt_info).hw_idx = (*((*(vfe_out)).hw_intf)).hw_idx;
            (evt_info).hw_type = (((2 as i32)) as u32);
            (evt_info).res_id = (*(vfe_out)).res_id;
            (bufdone_evt_info).res_id = (*(vfe_out)).res_id;
            (bufdone_evt_info).comp_grp_id = comp_grp_id;
            (bufdone_evt_info).last_consumed_addr = (*(evt_payload)).last_consumed_addr;
            (bufdone_evt_info).is_hw_ctxt_comp = (*(evt_payload)).is_hw_ctxt_comp_done;
            (bufdone_evt_info).is_early_done = (*(evt_payload)).is_early_done;
            (evt_info).event_data = (((((&raw mut (bufdone_evt_info))) as *mut cam_isp_hw_bufdone_event_info)) as *mut core::ffi::c_void);
            if ((*((*(rsrc_data)).common_data)).event_cb).is_some() {
                (((*((*(rsrc_data)).common_data)).event_cb).unwrap_unchecked())(ctx, evt_id, (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    cam_vfe_bus_ver3_put_evt_payload((*(rsrc_data)).common_data, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_bus_irq_evt_payload));
    return rc;
}

// source line 2630
unsafe extern "C" fn cam_vfe_bus_ver3_init_vfe_out_resource(mut index: u32, mut ver3_bus_priv: *mut cam_vfe_bus_ver3_priv, mut ver3_hw_info: *mut cam_vfe_bus_ver3_hw_info) -> i32 {
    let mut vfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut vfe_out_type: i32 = ((((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).vfe_out_type) as i32);
    if ((((vfe_out_type) < ((0 as i32)))) || (((vfe_out_type) >= ((42 as i32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init_vfe_out_resource\0".as_ptr()) as *const u8), (2643 as i32), ((b"Init VFE Out failed, Invalid type=%d\0".as_ptr()) as *const u8), vfe_out_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(ver3_bus_priv)).vfe_out_map_outtype)) as *mut u32)).wrapping_offset((vfe_out_type) as isize)) = index;
    vfe_out = (((((*(ver3_bus_priv)).vfe_out).wrapping_offset((index) as isize))) as *mut cam_isp_resource_node);
    if (((((*(vfe_out)).res_state) != ((0 as u32)))) || (!((*(vfe_out)).res_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init_vfe_out_resource\0".as_ptr()) as *const u8), (2652 as i32), ((b"vfe_out_type %d has already been initialized\0".as_ptr()) as *const u8), vfe_out_type);
 };
        return ((14 as i32)).wrapping_neg();
    }
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((144u64), (3264 as u32), ((b"cam_vfe_bus_ver3_init_vfe_out_resource\0".as_ptr()) as *const u8), (2657 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((144u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((144u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_bus_ver3_vfe_out_data);
    if (!(!(rsrc_data).is_null())) {
        rc = ((12 as i32)).wrapping_neg();
        return rc;
    }
    (*(vfe_out)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(vfe_out)).res_type = (((6 as i32)) as u32);
    (*(vfe_out)).res_state = (((1 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(vfe_out)).list)) as *mut list_head));
    (*(rsrc_data)).source_group = ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).source_group;
    (*(rsrc_data)).out_type = ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).vfe_out_type;
    (*(rsrc_data)).common_data = (((&raw mut (*(ver3_bus_priv)).common_data)) as *mut cam_vfe_bus_ver3_common_data);
    (*(rsrc_data)).max_width = ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).max_width;
    (*(rsrc_data)).max_height = ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).max_height;
    (*(rsrc_data)).secure_mode = (0 as u32);
    (*(rsrc_data)).num_wm = ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).num_wm;
    (*(rsrc_data)).mc_based = ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).mc_based;
    (*(rsrc_data)).early_done_mask = ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).early_done_mask;
    (*(rsrc_data)).cntxt_cfg_except = ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).cntxt_cfg_except;
    (*(rsrc_data)).wm_res = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((152u64)).wrapping_mul((((*(rsrc_data)).num_wm) as u64))), (3264 as u32), ((b"cam_vfe_bus_ver3_init_vfe_out_resource\0".as_ptr()) as *const u8), (2685 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((152u64)).wrapping_mul((((*(rsrc_data)).num_wm) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((152u64)).wrapping_mul((((*(rsrc_data)).num_wm) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_isp_resource_node);
    if (!(!((*(rsrc_data)).wm_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init_vfe_out_resource\0".as_ptr()) as *const u8), (2687 as i32), ((b"Failed to alloc for wm_res\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            rc = cam_vfe_bus_ver3_init_wm_resource((*((((&raw mut ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).wm_idx)) as *mut u32)).wrapping_offset((i) as isize)), ver3_bus_priv, ver3_hw_info, (((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node), (((&raw mut (*(rsrc_data)).comp_grp)) as *mut *mut cam_isp_resource_node), (*((((&raw mut ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).name)) as *mut *mut u8)).wrapping_offset((i) as isize)), ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).line_based, rsrc_data);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init_vfe_out_resource\0".as_ptr()) as *const u8), (2702 as i32), ((b"VFE:%u init WM:%d failed rc:%d\0".as_ptr()) as *const u8), ((*(ver3_bus_priv)).common_data).core_index, i, rc);
 };
                return rc;
            }
        }
    }
    (*(rsrc_data)).pid_mask = ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).pid_mask;
    (*(vfe_out)).start = Some(cam_vfe_bus_ver3_start_vfe_out);
    (*(vfe_out)).stop = Some(cam_vfe_bus_ver3_stop_vfe_out);
    (*(vfe_out)).top_half_handler = Some(cam_vfe_bus_ver3_handle_vfe_out_done_top_half);
    (*(vfe_out)).bottom_half_handler = Some(cam_vfe_bus_ver3_handle_vfe_out_done_bottom_half);
    (*(vfe_out)).process_cmd = Some(cam_vfe_bus_ver3_process_cmd);
    (*(vfe_out)).hw_intf = ((*(ver3_bus_priv)).common_data).hw_intf;
    (*(vfe_out)).irq_handle = (0 as i32);
    (*(rsrc_data)).mc_comp_irq_handle = (0 as i32);
    (*(rsrc_data)).num_mid = (*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info))).num_mid;
    (*(rsrc_data)).mid = ((*((((&raw mut (*(ver3_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver3_vfe_out_hw_info)).wrapping_offset((index) as isize))).mid;
    return (0 as i32);
}

// source line 2726
unsafe extern "C" fn cam_vfe_bus_ver3_deinit_vfe_out_resource(mut vfe_out: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    if (((*(vfe_out)).res_state) == ((0 as u32))) {
        return (0 as i32);
    }
    (*(vfe_out)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(vfe_out)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(vfe_out)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(vfe_out)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(vfe_out)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    (*(vfe_out)).irq_handle = (0 as i32);
    (*(vfe_out)).res_state = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(vfe_out)).list)) as *mut list_head));
    (*(vfe_out)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(rsrc_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            rc = cam_vfe_bus_ver3_deinit_wm_resource((((((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_deinit_vfe_out_resource\0".as_ptr()) as *const u8), (2759 as i32), ((b"VFE:%u deinit WM:%d failed rc:%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, i, rc);
 };
            }
        }
    }
    (*(rsrc_data)).wm_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    (*(rsrc_data)).comp_grp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    (*(rsrc_data)).mc_comp_irq_handle = (0 as i32);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 2770
unsafe extern "C" fn cam_vfe_bus_ver3_print_wm_info(mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data, mut common_data: *mut cam_vfe_bus_ver3_common_data, mut wm_name: *mut u8) {
    let mut addr_status0: u32 = 0 as u32;
    let mut addr_status1: u32 = 0 as u32;
    let mut addr_status2: u32 = 0 as u32;
    let mut addr_status3: u32 = 0 as u32;
    let mut limiter: u32 = 0 as u32;
    addr_status0 = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).addr_status_0) as isize) as *mut core::ffi::c_void));
    addr_status1 = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).addr_status_1) as isize) as *mut core::ffi::c_void));
    addr_status2 = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).addr_status_2) as isize) as *mut core::ffi::c_void));
    addr_status3 = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).addr_status_3) as isize) as *mut core::ffi::c_void));
    limiter = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).bw_limiter_addr) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_ver3_print_wm_info\0".as_ptr()) as *const u8), (2796 as i32), ((b"VFE:%u WM:%d wm_name:%s width:%u height:%u stride:%u x_init:%u en_cfg:%u acquired width:%u height:%u\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, wm_name, ((*(wm_data)).cfg).width, ((*(wm_data)).cfg).height, ((*(wm_data)).cfg).stride, ((*(wm_data)).cfg).h_init, ((*(wm_data)).cfg).en_cfg, (*(wm_data)).acquired_width, (*(wm_data)).acquired_height);
 };
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_ver3_print_wm_info\0".as_ptr()) as *const u8), (2800 as i32), ((b"VFE:%u WM:%u last consumed address:0x%x last frame addr:0x%x fifo cnt:0x%x current client address:0x%x limiter: 0x%x\0".as_ptr()) as *const u8), (*((*(common_data)).hw_intf)).hw_idx, (*(wm_data)).index, addr_status0, addr_status1, addr_status2, addr_status3, limiter);
 };
}

// source line 2803
unsafe extern "C" fn cam_vfe_bus_ver3_print_dimensions(mut res_id: u32, mut bus_priv: *mut cam_vfe_bus_ver3_priv) -> i32 {
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut common_data: *mut cam_vfe_bus_ver3_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_common_data);
    let mut i: i32 = 0 as i32;
    let mut wm_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vfe_out_res_id: u32 = (((42 as i32)) as u32);
    let mut outmap_index: u32 = (((42 as i32)) as u32);
    if (!(!(bus_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_print_dimensions\0".as_ptr()) as *const u8), (2819 as i32), ((b"Invalid bus private data, res_id: %d\0".as_ptr()) as *const u8), res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    vfe_out_res_id = cam_vfe_bus_ver3_get_out_res_id_and_index(bus_priv, res_id, (((&raw mut (outmap_index))) as *mut u32));
    if ((((vfe_out_res_id) == ((((42 as i32)) as u32)))) || (((outmap_index) >= ((*(bus_priv)).num_out)))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_ver3_print_dimensions\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_print_dimensions\0".as_ptr()) as *const u8), (2831 as i32), ((b"target does not support req res id :0x%x outtype:%d index:%d\0".as_ptr()) as *const u8), res_id, vfe_out_res_id, outmap_index);
 };
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_node = (((((*(bus_priv)).vfe_out).wrapping_offset((outmap_index) as isize))) as *mut cam_isp_resource_node);
    rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    if (!(!(rsrc_data).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_print_dimensions\0".as_ptr()) as *const u8), (2839 as i32), ((b"VFE out data is null, res_id: %d\0".as_ptr()) as *const u8), vfe_out_res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            wm_data = ((((*((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
            wm_name = (((&raw mut ((*((*(rsrc_data)).wm_res).wrapping_offset((i) as isize))).res_name)) as *mut u8);
            common_data = (*(rsrc_data)).common_data;
            cam_vfe_bus_ver3_print_wm_info(wm_data, common_data, wm_name);
        }
    }
    return (0 as i32);
}

// source line 2852
unsafe extern "C" fn cam_vfe_bus_ver3_mini_dump(mut bus_priv: *mut cam_vfe_bus_ver3_priv, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut md: *mut cam_vfe_bus_ver3_mini_dump_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_mini_dump_data);
    let mut md_wm: *mut cam_vfe_bus_ver3_wm_mini_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_mini_dump);
    let mut md_args: *mut cam_hw_mini_dump_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_mini_dump_args);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut bytes_written: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    '__lbl_end: {
        rsrc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
        rsrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
        wm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
        hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
        bytes_written = (0 as u32);
        k = (0 as u32);
        if (((!(!(bus_priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_mini_dump\0".as_ptr()) as *const u8), (2867 as i32), ((b"Invalid bus private data\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = (((*(((*(bus_priv)).common_data).hw_intf)).hw_priv) as *mut cam_hw_info);
        md_args = ((cmd_args) as *mut cam_hw_mini_dump_args);
        if (((24u64)) > ((*(md_args)).len)) {
            (*(md_args)).bytes_written = (0 as u64);
            return (0 as i32);
        }
        md = (((*(md_args)).start_addr) as *mut cam_vfe_bus_ver3_mini_dump_data);
        (*(md)).clk_rate = cam_soc_util_get_applied_src_clk((((&raw mut (*(hw_info)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)) != 0);
        (*(md)).hw_idx = (((*(((*(bus_priv)).common_data).hw_intf)).hw_idx) as u8);
        (*(md)).hw_state = (((*(hw_info)).hw_state) as u8);
        { let __old = bytes_written; let __nv = __old.wrapping_add((((24u64)) as u32)); bytes_written = __nv; __nv };
        (*(md)).wm = ((((((*(md_args)).start_addr) as *mut u8)).wrapping_offset((bytes_written) as isize)) as *mut cam_vfe_bus_ver3_wm_mini_dump);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(bus_priv)).num_out))) { break '__kf_loop_1; }
                rsrc_node = (((((*(bus_priv)).vfe_out).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
                rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
                if (!(!(rsrc_data).is_null())) {
                    continue '__kf_loop_1;
                }
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_2; }
                        if ((((((bytes_written) as u64)).wrapping_add((56u64)))) > ((*(md_args)).len)) {
                            break '__lbl_end;
                        }
                        md_wm = (((((*(md)).wm).wrapping_offset((k) as isize))) as *mut cam_vfe_bus_ver3_wm_mini_dump);
                        wm = ((((*((*(rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
                        (*(md_wm)).width = ((*(wm)).cfg).width;
                        (*(md_wm)).index = (*(wm)).index;
                        (*(md_wm)).height = ((*(wm)).cfg).height;
                        (*(md_wm)).stride = ((*(wm)).cfg).stride;
                        (*(md_wm)).en_cfg = ((*(wm)).cfg).en_cfg;
                        (*(md_wm)).h_init = ((*(wm)).cfg).h_init;
                        (*(md_wm)).format = ((*(wm)).cfg).format;
                        (*(md_wm)).acquired_width = (*(wm)).acquired_width;
                        (*(md_wm)).acquired_height = (*(wm)).acquired_height;
                        (*(md_wm)).state = (*(rsrc_node)).res_state;
                        scnprintf((((&raw mut (*(md_wm)).name)) as *mut u8), (((16 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut ((*((*(rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_name)) as *mut u8));
                        { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old };
                        { let __old = bytes_written; let __nv = __old.wrapping_add((((56u64)) as u32)); bytes_written = __nv; __nv };
                    }
                }
            }
        }
    } // label: end
    (*(md)).num_client = k;
    (*(md_args)).bytes_written = ((bytes_written) as u64);
    return (0 as i32);
    0 as i32
}

// source line 2921
unsafe extern "C" fn cam_vfe_bus_ver3_user_dump_info(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut wm: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut addr_status0: u32 = 0 as u32;
    let mut addr_status1: u32 = 0 as u32;
    let mut addr_status2: u32 = 0 as u32;
    let mut addr_status3: u32 = 0 as u32;
    wm = ((dump_struct) as *mut cam_vfe_bus_ver3_wm_resource_data);
    addr_status0 = cam_io_r_mb(((((*((*(wm)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm)).hw_regs)).addr_status_0) as isize) as *mut core::ffi::c_void));
    addr_status1 = cam_io_r_mb(((((*((*(wm)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm)).hw_regs)).addr_status_1) as isize) as *mut core::ffi::c_void));
    addr_status2 = cam_io_r_mb(((((*((*(wm)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm)).hw_regs)).addr_status_2) as isize) as *mut core::ffi::c_void));
    addr_status3 = cam_io_r_mb(((((*((*(wm)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm)).hw_regs)).addr_status_3) as isize) as *mut core::ffi::c_void));
    addr = ((addr_ptr) as *mut u32);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*((*((*(wm)).common_data)).hw_intf)).hw_idx;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (*(wm)).index;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = addr_status0;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = addr_status1;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = addr_status2;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = addr_status3;
    return ((addr) as *mut core::ffi::c_void);
}

// source line 2954
unsafe extern "C" fn cam_vfe_bus_ver3_user_dump(mut bus_priv: *mut cam_vfe_bus_ver3_priv, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut dump_args: *mut cam_isp_hw_dump_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_dump_args);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (((!(!(bus_priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_user_dump\0".as_ptr()) as *const u8), (2968 as i32), ((b"Bus private data NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = (((*(((*(bus_priv)).common_data).hw_intf)).hw_priv) as *mut cam_hw_info);
    dump_args = ((cmd_args) as *mut cam_isp_hw_dump_args);
    if (((*(hw_info)).hw_state) == ((0 as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_user_dump\0".as_ptr()) as *const u8), (2977 as i32), ((b"VFE:%u  BUS powered down\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_common_user_dump_helper(((dump_args) as *mut core::ffi::c_void), Some(cam_common_user_dump_clock), ((hw_info) as *mut core::ffi::c_void), (8u64), ((b"CLK_RATE_PRINT:\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_user_dump\0".as_ptr()) as *const u8), (2986 as i32), ((b"VFE:%u BUS VER3: Clock dump failed, rc: %d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, rc);
 };
        return rc;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(bus_priv)).num_out))) { break '__kf_loop_1; }
            rsrc_node = (((((*(bus_priv)).vfe_out).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
            if (((*(rsrc_node)).res_state) < ((((2 as i32)) as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_user_dump\0".as_ptr()) as *const u8), (2995 as i32), ((b"VFE:%u BUS VER3: path inactive res ID: %d, continuing\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(rsrc_node)).res_id);
 };
}
 };
                continue '__kf_loop_1;
            }
            rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
            if (!(!(rsrc_data).is_null())) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_2; }
                    wm = ((((*((*(rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
                    if (!(!(wm).is_null())) {
                        continue '__kf_loop_2;
                    }
                    rc = cam_common_user_dump_helper(((dump_args) as *mut core::ffi::c_void), Some(cam_vfe_bus_ver3_user_dump_info), ((wm) as *mut core::ffi::c_void), (4u64), ((b"VFE_BUS_CLIENT.%s.%d:\0".as_ptr()) as *const u8), (((&raw mut ((*((*(rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_name)) as *mut u8), (*((*(rsrc_data)).common_data)).core_index);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_user_dump\0".as_ptr()) as *const u8), (3015 as i32), ((b"VFE:%u BUS VER3: Info dump failed, rc: %d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, rc);
 };
                        return rc;
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 3023
unsafe extern "C" fn cam_vfe_bus_ver3_handle_bus_irq(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut rc: i32 = (0 as i32);
    bus_priv = (((*(th_payload)).handler_priv) as *mut cam_vfe_bus_ver3_priv);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_bus_irq\0".as_ptr()) as *const u8), (3030 as i32), ((b"Enter VFE:%u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
}
 };
    rc = ((cam_irq_controller_handle_irq(((evt_id) as i32), ((*(bus_priv)).common_data).bus_irq_controller, (0 as i32))) as i32);
    return (if ((rc) == ((1 as i32))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 3036
unsafe extern "C" fn cam_vfe_bus_ver3_handle_rup_irq(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut rc: i32 = (0 as i32);
    bus_priv = (((*(th_payload)).handler_priv) as *mut cam_vfe_bus_ver3_priv);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_rup_irq\0".as_ptr()) as *const u8), (3043 as i32), ((b"Enter, VFE:%u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
}
 };
    rc = ((cam_irq_controller_handle_irq(((evt_id) as i32), ((*(bus_priv)).common_data).bus_irq_controller, (1 as i32))) as i32);
    return (if ((rc) == ((1 as i32))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 3049
unsafe extern "C" fn cam_vfe_bus_ver3_handle_err_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (((*(th_payload)).handler_priv) as *mut cam_vfe_bus_ver3_priv);
    let mut evt_payload: *mut cam_vfe_bus_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_irq_evt_payload);
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_err_irq_top_half\0".as_ptr()) as *const u8), (3058 as i32), ((b"VFE:%u BUS Err IRQ\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_1; }
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_err_irq_top_half\0".as_ptr()) as *const u8), (3062 as i32), ((b"VFE:%u BUS IRQ status_%d: 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize)));
 };
        }
    }
    cam_irq_controller_disable_irq(((*(bus_priv)).common_data).bus_irq_controller, (((*(bus_priv)).error_irq_handle) as u32));
    rc = cam_vfe_bus_ver3_get_evt_payload((((&raw mut (*(bus_priv)).common_data)) as *mut cam_vfe_bus_ver3_common_data), (((&raw mut (evt_payload))) as *mut *mut cam_vfe_bus_irq_evt_payload));
    if (rc) != 0 {
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(th_payload)).num_registers))) { break '__kf_loop_2; }
            (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize));
        }
    }
    (*(evt_payload)).core_index = ((*(bus_priv)).common_data).core_index;
    (*(evt_payload)).ccif_violation_status = cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).ccif_violation_status) as isize) as *mut core::ffi::c_void));
    (*(evt_payload)).image_size_violation_status = cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).image_size_violation_status) as isize) as *mut core::ffi::c_void));
    cam_isp_hw_get_timestamp((((&raw mut (*(evt_payload)).ts)) as *mut cam_isp_timestamp));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 3091
unsafe extern "C" fn cam_vfe_check_violations(mut error_type: *mut u8, mut status: u32, mut bus_priv: *mut cam_vfe_bus_ver3_priv, mut out_port: *mut u64, mut violation_type: *mut cam_vfe_bus_irq_violation_type) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut common_data: *mut cam_vfe_bus_ver3_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_common_data);
    let mut wm_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(bus_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_check_violations\0".as_ptr()) as *const u8), (3106 as i32), ((b"Invalid bus private data\0".as_ptr()) as *const u8));
 };
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(bus_priv)).num_out))) { break '__kf_loop_1; }
            rsrc_node = (((((*(bus_priv)).vfe_out).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
            rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
            if (!(!(rsrc_data).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_check_violations\0".as_ptr()) as *const u8), (3115 as i32), ((b"VFE:%u out data is null, res_id: %d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i);
 };
                return;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_2; }
                    wm_data = ((((*((*(rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
                    common_data = (*(rsrc_data)).common_data;
                    wm_name = (((&raw mut ((*((*(rsrc_data)).wm_res).wrapping_offset((j) as isize))).res_name)) as *mut u8);
                    if (((((status) as u64)) & ((((1 as u64)) << (((*(wm_data)).index) as u32))))) != 0 {
                        cam_vfe_bus_ver3_print_wm_info(wm_data, common_data, wm_name);
                        { let __lp = (out_port) as *mut u64; let __old = *__lp; let __nv = (__old | ((((1 as u64)) << (((((*(rsrc_node)).res_id) & ((((255 as i32)) as u32)))) as u32)))); *__lp = __nv; __nv };
                        match (((*(rsrc_data)).out_type) as i128) {
                            27 | 35 => '__kf_sw_3: {
                                if (!((strcmp(((error_type) as *const u8), ((b"Image Size\0".as_ptr()) as *const u8))) != 0)) {
                                    (*(violation_type)).hwpd_violation = ((1 as i32)) != 0;
                                }
                                break '__kf_sw_3;
                            },
                            _ => '__kf_sw_3: {
                                break '__kf_sw_3;
                            },
                        }
                    }
                }
            }
        }
    }
}

// source line 3144
unsafe extern "C" fn cam_vfe_bus_ver3_handle_err_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut evt_payload: *mut cam_vfe_bus_irq_evt_payload = ((evt_payload_priv) as *mut cam_vfe_bus_irq_evt_payload);
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = ((handler_priv) as *mut cam_vfe_bus_ver3_priv);
    let mut common_data: *mut cam_vfe_bus_ver3_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_common_data);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
    let mut violation_type: cam_vfe_bus_irq_violation_type = core::mem::zeroed::<cam_vfe_bus_irq_violation_type>();
    let mut status: u32 = (0 as u32);
    let mut image_size_violation: u32 = (0 as u32);
    let mut ccif_violation: u32 = (0 as u32);
    let mut constraint_violation: u32 = (0 as u32);
    let mut out_port_mask: u64 = (0 as u64);
    let mut idx: i32 = ((1 as i32)).wrapping_neg();
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    common_data = (((&raw mut (*(bus_priv)).common_data)) as *mut cam_vfe_bus_ver3_common_data);
    status = (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    image_size_violation = ((((status) >> (((31 as i32)) as u32))) & ((((1 as i32)) as u32)));
    ccif_violation = ((((status) >> (((30 as i32)) as u32))) & ((((1 as i32)) as u32)));
    constraint_violation = ((((status) >> (((28 as i32)) as u32))) & ((((1 as i32)) as u32)));
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (3170 as i32), ((b"VFE[%u] BUS error image size violation: %s, CCIF violation: %s, Constraint violation: %s\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (if (image_size_violation) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if (ccif_violation) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if (constraint_violation) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
    memset((((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    memset((((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memset((((((&raw mut (violation_type))) as *mut cam_vfe_bus_irq_violation_type)) as *mut core::ffi::c_void), (0 as i32), (1u64));
    if (((image_size_violation) != 0) || ((constraint_violation) != 0)) {
        status = (*(evt_payload)).image_size_violation_status;
        if (!((status) != 0)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (3183 as i32), ((b"VFE[%u] CONSTRAINT_VIOLATION occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (((*(evt_payload)).ts).mono_time).tv_sec, (((*(evt_payload)).ts).mono_time).tv_nsec);
 };
            cam_vfe_bus_ver3_get_constraint_errors(bus_priv);
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (3190 as i32), ((b"VFE[%u] IMAGE_SIZE_VIOLATION occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (((*(evt_payload)).ts).mono_time).tv_sec, (((*(evt_payload)).ts).mono_time).tv_nsec);
 };
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (3192 as i32), ((b"Sensor: Programmed image size is different as actual image size from input\0".as_ptr()) as *const u8));
 };
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (3193 as i32), ((b"Debug: Check SW programming/sensor config\0".as_ptr()) as *const u8));
 };
            cam_vfe_check_violations(((b"Image Size\0".as_ptr()) as *mut u8), status, bus_priv, (((&raw mut (out_port_mask))) as *mut u64), (((&raw mut (violation_type))) as *mut cam_vfe_bus_irq_violation_type));
        }
    }
    if (ccif_violation) != 0 {
        status = (*(evt_payload)).ccif_violation_status;
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (3204 as i32), ((b"VFE[%u] CCIF protocol violation occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (((*(evt_payload)).ts).mono_time).tv_sec, (((*(evt_payload)).ts).mono_time).tv_nsec);
 };
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (3205 as i32), ((b"Violation status: 0x%x\0".as_ptr()) as *const u8), status);
 };
        cam_vfe_check_violations(((b"CCIF\0".as_ptr()) as *mut u8), status, bus_priv, (((&raw mut (out_port_mask))) as *mut u64), (((&raw mut (violation_type))) as *mut cam_vfe_bus_irq_violation_type));
    }
    if (((image_size_violation) != 0) && (((((violation_type).hwpd_violation) as i32)) != 0)) {
        { let __lp = ((&raw mut (err_evt_info).err_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_handle_err_irq_bottom_half\0".as_ptr()) as *const u8), (3212 as i32), ((b"HWPD image size violation\0".as_ptr()) as *const u8));
 };
}
 };
    }
    cam_vfe_bus_ver3_put_evt_payload(common_data, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_bus_irq_evt_payload));
    (evt_info).hw_idx = (*(common_data)).core_index;
    (evt_info).res_type = (((6 as i32)) as u32);
    (evt_info).hw_type = (((2 as i32)) as u32);
    (err_evt_info).err_type = (((3 as i32)) as u32);
    (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
    if (!(((*(common_data)).event_cb).is_some())) {
        return (0 as i32);
    }
    if (!((out_port_mask) != 0)) {
        (evt_info).res_id = (((42 as i32)) as u32);
        (((*(common_data)).event_cb).unwrap_unchecked())((*(common_data)).r#priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        return (0 as i32);
    }
    '__kf_loop_1: while (out_port_mask) != 0 {
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        if (!((((out_port_mask) & ((((1 as i32)) as u64)))) != 0)) {
            { let __old = out_port_mask; let __nv = (__old >> (((1 as i32)) as u32)); out_port_mask = __nv; __nv };
            continue '__kf_loop_1;
        }
        (evt_info).res_id = (((((12288 as i32)).wrapping_add(idx))) as u32);
        (((*(common_data)).event_cb).unwrap_unchecked())((*(common_data)).r#priv, (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        { let __old = out_port_mask; let __nv = (__old >> (((1 as i32)) as u32)); out_port_mask = __nv; __nv };
    }
    return (0 as i32);
}

// source line 3249
unsafe extern "C" fn cam_vfe_bus_ver3_unsubscribe_init_irq(mut bus_priv: *mut cam_vfe_bus_ver3_priv) {
    let mut rc: i32 = (0 as i32);
    if ((*(bus_priv)).error_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq(((*(bus_priv)).common_data).bus_irq_controller, (((*(bus_priv)).error_irq_handle) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_unsubscribe_init_irq\0".as_ptr()) as *const u8), (3260 as i32), ((b"VFE:%u failed to unsubscribe error irqs\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
        }
        (*(bus_priv)).error_irq_handle = (0 as i32);
    }
    if ((*(bus_priv)).bus_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq(((*(bus_priv)).common_data).vfe_irq_controller, (((*(bus_priv)).bus_irq_handle) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_unsubscribe_init_irq\0".as_ptr()) as *const u8), (3271 as i32), ((b"VFE:%u failed to unsubscribe top irq\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
        }
        (*(bus_priv)).bus_irq_handle = (0 as i32);
        cam_irq_controller_unregister_dependent(((*(bus_priv)).common_data).vfe_irq_controller, ((*(bus_priv)).common_data).bus_irq_controller);
    }
    if ((*(bus_priv)).rup_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq(((*(bus_priv)).common_data).vfe_irq_controller, (((*(bus_priv)).rup_irq_handle) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_unsubscribe_init_irq\0".as_ptr()) as *const u8), (3284 as i32), ((b"VFE:%u failed to unsubscribe rup done irq\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
        }
        (*(bus_priv)).rup_irq_handle = (0 as i32);
    }
    ((*(bus_priv)).common_data).init_irq_subscribed = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_unsubscribe_init_irq\0".as_ptr()) as *const u8), (3290 as i32), ((b"BUS init irq unsubscribed, VFE:%u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
}
 };
}

// source line 3293
unsafe extern "C" fn cam_vfe_bus_ver3_subscribe_init_irq(mut bus_priv: *mut cam_vfe_bus_ver3_priv) -> i32 {
    let mut top_irq_reg_mask: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    (*((((&raw mut (top_irq_reg_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1 as i32)) << (((*(bus_priv)).top_irq_shift) as u32))) as u32);
    (*(bus_priv)).bus_irq_handle = cam_irq_controller_subscribe_irq(((*(bus_priv)).common_data).vfe_irq_controller, (((4 as i32)) as u32), (((&raw mut (top_irq_reg_mask))) as *mut u32), ((bus_priv) as *mut core::ffi::c_void), Some(cam_vfe_bus_ver3_handle_bus_irq), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32));
    if (((*(bus_priv)).bus_irq_handle) < ((1 as i32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_subscribe_init_irq\0".as_ptr()) as *const u8), (3314 as i32), ((b"VFE:%u Failed to subscribe BUS (buf_done) IRQ\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
        (*(bus_priv)).bus_irq_handle = (0 as i32);
        return ((14 as i32)).wrapping_neg();
    }
    cam_irq_controller_register_dependent(((*(bus_priv)).common_data).vfe_irq_controller, ((*(bus_priv)).common_data).bus_irq_controller, (((&raw mut (top_irq_reg_mask))) as *mut u32));
    if (((*(bus_priv)).tasklet_info) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        (*(bus_priv)).error_irq_handle = cam_irq_controller_subscribe_irq(((*(bus_priv)).common_data).bus_irq_controller, (0 as u32), (((&raw mut (bus_error_irq_mask))) as *mut u32), ((bus_priv) as *mut core::ffi::c_void), Some(cam_vfe_bus_ver3_handle_err_irq_top_half), Some(cam_vfe_bus_ver3_handle_err_irq_bottom_half), (*(bus_priv)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(bus_priv)).error_irq_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_subscribe_init_irq\0".as_ptr()) as *const u8), (3338 as i32), ((b"VFE:%u Failed to subscribe BUS Error IRQ\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
            (*(bus_priv)).error_irq_handle = (0 as i32);
            return ((14 as i32)).wrapping_neg();
        }
    }
    if (((((((*(bus_priv)).common_data).supported_irq) as u64)) & ((8 as u64)))) != 0 {
        (*(bus_priv)).rup_irq_handle = cam_irq_controller_subscribe_irq(((*(bus_priv)).common_data).vfe_irq_controller, (((2 as i32)) as u32), (((&raw mut (top_irq_reg_mask))) as *mut u32), ((bus_priv) as *mut core::ffi::c_void), Some(cam_vfe_bus_ver3_handle_rup_irq), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32));
        if (((*(bus_priv)).rup_irq_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_subscribe_init_irq\0".as_ptr()) as *const u8), (3358 as i32), ((b"VFE:%u Failed to subscribe BUS (rup) IRQ\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
            (*(bus_priv)).rup_irq_handle = (0 as i32);
            return ((14 as i32)).wrapping_neg();
        }
    }
    ((*(bus_priv)).common_data).init_irq_subscribed = ((1 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_subscribe_init_irq\0".as_ptr()) as *const u8), (3365 as i32), ((b"VFE:%u BUS irq subscribed\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
}
 };
    return (0 as i32);
}

// source line 3369
unsafe extern "C" fn cam_vfe_bus_ver3_update_ubwc_meta_addr(mut reg_val_pair: *mut u32, mut j: *mut u32, mut regs: *mut core::ffi::c_void, mut image_buf: u64) {
    let mut ubwc_regs: *mut cam_vfe_bus_ver3_reg_offset_ubwc_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_reg_offset_ubwc_client);
    let mut temp: u32 = 0 as u32;
    '__lbl_end: {
        temp = (((if (((cam_smmu_is_expanded_memory()) as i32)) != 0 { ((image_buf) >> (((8 as i32)) as u32)) } else { image_buf })) as u32);
        if (((((cam_smmu_is_expanded_memory()) as i32)) != 0) && ((((image_buf) & ((((255 as i32)) as u64)))) != 0)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_meta_addr\0".as_ptr()) as *const u8), (3382 as i32), ((b"Error, address not aligned! offset:0x%x\0".as_ptr()) as *const u8), ((image_buf) & ((((255 as i32)) as u64))));
 };
        }
        if (((((!(!(regs).is_null()))) || ((!(!(reg_val_pair).is_null()))))) || ((!(!(j).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_meta_addr\0".as_ptr()) as *const u8), (3386 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            break '__lbl_end;
        }
        ubwc_regs = ((regs) as *mut cam_vfe_bus_ver3_reg_offset_ubwc_client);
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((299 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_meta_addr\0".as_ptr()) as *const u8), (3393 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).meta_addr;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = temp;
            }
        }
    } // label: end
    return;
}

// source line 3399
unsafe extern "C" fn cam_vfe_bus_ver3_update_ubwc_regs(mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data, mut ubwc_cfg_data: *mut cam_vfe_bus_ver3_wm_ubwc_cfg_data, mut reg_val_pair: *mut u32, mut i: u32, mut j: *mut u32) -> i32 {
    let mut ubwc_regs: *mut cam_vfe_bus_ver3_reg_offset_ubwc_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_reg_offset_ubwc_client);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if (((((((!(!(wm_data).is_null()))) || ((!(!(ubwc_cfg_data).is_null()))))) || ((!(!(reg_val_pair).is_null()))))) || ((!(!(j).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3408 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ubwc_regs = (((*((*(wm_data)).hw_regs)).ubwc_regs) as *mut cam_vfe_bus_ver3_reg_offset_ubwc_client);
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((299 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3418 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).packer_cfg;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).packer_cfg;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3420 as i32), ((b"VFE:%u WM:%d packer cfg 0x%X\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((299 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3424 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).meta_cfg;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_cfg_data)).ubwc_meta_cfg;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3426 as i32), ((b"VFE:%u WM:%d meta stride 0x%X\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        if (*((*(wm_data)).common_data)).disable_ubwc_comp {
            { let __lp = ((&raw mut (*(ubwc_cfg_data)).ubwc_mode_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(ubwc_regs)).ubwc_comp_en_bit)))); *__lp = __nv; __nv };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3432 as i32), ((b"Force disable UBWC compression on VFE:%u WM:%d\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index);
 };
}
 };
        }
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((299 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3437 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).mode_cfg;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_cfg_data)).ubwc_mode_cfg;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3439 as i32), ((b"VFE:%u WM:%d ubwc_mode_cfg 0x%X\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((299 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3443 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).ctrl_2;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_cfg_data)).ubwc_ctrl_2;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3445 as i32), ((b"VFE:%u WM:%d ubwc_ctrl_2 0x%X\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((299 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3449 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).lossy_thresh0;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_cfg_data)).ubwc_lossy_threshold_0;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3451 as i32), ((b"VFE:%u WM:%d lossy_thresh0 0x%X\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((299 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3455 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).lossy_thresh1;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_cfg_data)).ubwc_lossy_threshold_1;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3457 as i32), ((b"VFE:%u WM:%d lossy_thresh1 0x%X\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((299 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3461 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).off_lossy_var;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_cfg_data)).ubwc_offset_lossy_variance;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3463 as i32), ((b"VFE:%u WM:%d off_lossy_var 0x%X\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        if (((*(ubwc_cfg_data)).ubwc_bandwidth_limit) < ((((65535 as i32)) as u32))) {
            {
                if core::hint::unlikely((((((*(j))) as u64)) >= ((299 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3472 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).bw_limit;
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_cfg_data)).ubwc_bandwidth_limit;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_regs\0".as_ptr()) as *const u8), (3475 as i32), ((b"VFE:%u WM:%d ubwc bw limit 0x%X\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(ubwc_cfg_data)).ubwc_bandwidth_limit);
 };
}
 };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 3482
unsafe extern "C" fn cam_vfe_bus_ver3_config_ubwc_regs(mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data, mut ubwc_cfg_data: *mut cam_vfe_bus_ver3_wm_ubwc_cfg_data) -> i32 {
    let mut ubwc_regs: *mut cam_vfe_bus_ver3_reg_offset_ubwc_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_reg_offset_ubwc_client);
    if (((!(!(wm_data).is_null()))) || ((!(!(ubwc_cfg_data).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_config_ubwc_regs\0".as_ptr()) as *const u8), (3490 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ubwc_regs = (((*((*(wm_data)).hw_regs)).ubwc_regs) as *mut cam_vfe_bus_ver3_reg_offset_ubwc_client);
    cam_io_w_mb((*(wm_data)).packer_cfg, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).packer_cfg) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_ubwc_regs\0".as_ptr()) as *const u8), (3499 as i32), ((b"VFE:%u WM:%d packer cfg:0x%x\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(wm_data)).packer_cfg);
 };
}
 };
    cam_io_w_mb((*(ubwc_cfg_data)).ubwc_meta_cfg, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*(ubwc_regs)).meta_cfg) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_ubwc_regs\0".as_ptr()) as *const u8), (3505 as i32), ((b"VFE:%u WM:%d meta stride:0x%x\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(ubwc_cfg_data)).ubwc_meta_cfg);
 };
}
 };
    if (*((*(wm_data)).common_data)).disable_ubwc_comp {
        { let __lp = ((&raw mut (*(ubwc_cfg_data)).ubwc_mode_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(ubwc_regs)).ubwc_comp_en_bit)))); *__lp = __nv; __nv };
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_ubwc_regs\0".as_ptr()) as *const u8), (3511 as i32), ((b"Force disable UBWC compression on VFE:%u WM:%d\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index);
 };
}
 };
    }
    cam_io_w_mb((*(ubwc_cfg_data)).ubwc_mode_cfg, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*(ubwc_regs)).mode_cfg) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_ubwc_regs\0".as_ptr()) as *const u8), (3518 as i32), ((b"VFE:%u WM:%d ubwc_mode_cfg:0x%x\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(ubwc_cfg_data)).ubwc_mode_cfg);
 };
}
 };
    cam_io_w_mb((*(ubwc_cfg_data)).ubwc_ctrl_2, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*(ubwc_regs)).ctrl_2) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_ubwc_regs\0".as_ptr()) as *const u8), (3524 as i32), ((b"VFE:%u WM:%d ubwc_ctrl_2:0x%x\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(ubwc_cfg_data)).ubwc_ctrl_2);
 };
}
 };
    cam_io_w_mb((*(ubwc_cfg_data)).ubwc_lossy_threshold_0, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*(ubwc_regs)).lossy_thresh0) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_ubwc_regs\0".as_ptr()) as *const u8), (3530 as i32), ((b"VFE:%u WM:%d lossy_thresh0: 0x%x\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(ubwc_cfg_data)).ubwc_lossy_threshold_0);
 };
}
 };
    cam_io_w_mb((*(ubwc_cfg_data)).ubwc_lossy_threshold_1, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*(ubwc_regs)).lossy_thresh1) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_ubwc_regs\0".as_ptr()) as *const u8), (3536 as i32), ((b"VFE:%u WM:%d lossy_thresh0:0x%x\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(ubwc_cfg_data)).ubwc_lossy_threshold_1);
 };
}
 };
    cam_io_w_mb((*(ubwc_cfg_data)).ubwc_offset_lossy_variance, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*(ubwc_regs)).off_lossy_var) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_ubwc_regs\0".as_ptr()) as *const u8), (3542 as i32), ((b"VFE:%u WM:%d off_lossy_var:0x%x\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(ubwc_cfg_data)).ubwc_offset_lossy_variance);
 };
}
 };
    if (((*(ubwc_cfg_data)).ubwc_bandwidth_limit) < ((((65535 as i32)) as u32))) {
        cam_io_w_mb((*(ubwc_cfg_data)).ubwc_bandwidth_limit, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*(ubwc_regs)).bw_limit) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_ubwc_regs\0".as_ptr()) as *const u8), (3553 as i32), ((b"VFE:%u WM:%d ubwc bw limit:0x%x\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index, (*(ubwc_cfg_data)).ubwc_bandwidth_limit);
 };
}
 };
    }
    return (0 as i32);
}

// source line 3559
unsafe extern "C" fn cam_vfe_bus_ver3_config_wm(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut update_buf: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut vfe_out_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut ubwc_regs: *mut cam_vfe_bus_ver3_reg_offset_ubwc_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_reg_offset_ubwc_client);
    let mut i: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut iova_addr: u32 = 0 as u32;
    let mut iova_offset: u32 = 0 as u32;
    let mut stride: u32 = 0 as u32;
    let mut iova: u64 = 0 as u64;
    update_buf = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
    vfe_out_data = (((*((*(update_buf)).res)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    if (!(!(vfe_out_data).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_config_wm\0".as_ptr()) as *const u8), (3576 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(vfe_out_data)).limiter_enabled)) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_config_wm\0".as_ptr()) as *const u8), (3583 as i32), ((b"Configuring scratch for VFE:%u out_type: %u, with no BW limiter enabled\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(vfe_out_data)).out_type);
 };
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(vfe_out_data)).num_wm))) { break '__kf_loop_1; }
            wm_data = ((((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
            ubwc_regs = (((*((*(wm_data)).hw_regs)).ubwc_regs) as *mut cam_vfe_bus_ver3_reg_offset_ubwc_client);
            stride = (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).stride;
            val = stride;
            val = (({ let __a: u32 = ((((val).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)));
            if ((((val) != (stride))) && (((val) != (((*(wm_data)).cfg).stride)))) {
                { cam_print_log((3 as i32), (30 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_config_wm\0".as_ptr()) as *const u8), (3596 as i32), ((b"VFE:%u Warning stride %u expected %u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, stride, val);
 };
            }
            if ((((((*(wm_data)).cfg).stride) != (val))) || ((!((*(wm_data)).init_cfg_done)))) {
                cam_io_w_mb(stride, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).image_cfg_2) as isize) as *mut core::ffi::c_void));
                ((*(wm_data)).cfg).stride = val;
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_wm\0".as_ptr()) as *const u8), (3603 as i32), ((b"VFE:%u WM:%d image stride 0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, stride);
 };
}
 };
            }
            iova = (*((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize));
            if cam_smmu_is_expanded_memory() {
                iova_addr = ((((iova) >> (((8 as i32)) as u32))) as u32);
                iova_offset = ((((iova) & ((((255 as i32)) as u64)))) as u32);
                cam_io_w_mb(iova_addr, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).image_addr) as isize) as *mut core::ffi::c_void));
                cam_io_w_mb(iova_offset, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).addr_cfg) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_wm\0".as_ptr()) as *const u8), (3619 as i32), ((b"VFE:%u WM:%d image address 0x%x 0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, iova_addr, iova_offset);
 };
}
 };
            } else {
                iova_addr = ((iova) as u32);
                cam_io_w_mb(iova_addr, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).image_addr) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_wm\0".as_ptr()) as *const u8), (3625 as i32), ((b"VFE:%u WM:%d image address 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, iova_addr);
 };
}
 };
            }
            if ((*(wm_data)).en_ubwc) != 0 {
                if (!(!((*((*(wm_data)).hw_regs)).ubwc_regs).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_config_wm\0".as_ptr()) as *const u8), (3632 as i32), ((b"VFE:%u No UBWC register to configure for WM: %u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if ((*(wm_data)).ubwc_cfg_data).ubwc_updated {
                    ((*(wm_data)).ubwc_cfg_data).ubwc_updated = ((0 as i32)) != 0;
                    cam_vfe_bus_ver3_config_ubwc_regs(wm_data, (((&raw mut (*(wm_data)).ubwc_cfg_data)) as *mut cam_vfe_bus_ver3_wm_ubwc_cfg_data));
                }
                cam_io_w_mb(iova_addr, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*(ubwc_regs)).meta_addr) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_wm\0".as_ptr()) as *const u8), (3644 as i32), ((b"VFE:%u WM:%d meta address 0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, iova_addr);
 };
}
 };
            }
            cam_io_w_mb(((*(wm_data)).cfg).en_cfg, ((((*((*(wm_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_data)).hw_regs)).cfg) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_config_wm\0".as_ptr()) as *const u8), (3651 as i32), ((b"VFE:%u WM:%d en_cfg 0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, ((*(wm_data)).cfg).en_cfg);
 };
}
 };
        }
    }
    return (0 as i32);
}

// source line 3657
unsafe extern "C" fn cam_vfe_bus_ver3_update_wm(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut update_buf: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut vfe_out_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut cfg: *mut cam_vfe_bus_ver3_wm_cfg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_cfg_data);
    let mut reg_val_pair: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_regval_pairs: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut size: u32 = (0 as u32);
    let mut hw_cntxt_id: i32 = ((1 as i32)).wrapping_neg();
    let mut frame_inc: u32 = (0 as u32);
    let mut val: u32 = 0 as u32;
    let mut iova_addr: u32 = 0 as u32;
    let mut iova_offset: u32 = 0 as u32;
    let mut image_buf_offset: u32 = (0 as u32);
    let mut stride: u32 = 0 as u32;
    let mut slice_h: u32 = 0 as u32;
    let mut iova: u64 = 0 as u64;
    update_buf = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
    vfe_out_data = (((*((*(update_buf)).res)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    if (((!(!(vfe_out_data).is_null()))) || ((!(!((*((*(vfe_out_data)).common_data)).cdm_util_ops).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3680 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (*((*(vfe_out_data)).common_data)).cdm_util_ops;
    if (((((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf) != ((*(vfe_out_data)).num_wm))) && ((!((*(update_buf)).use_scratch_cfg)))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3690 as i32), ((b"VFE:%u Failed! Invalid number buffers:%d required:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf, (*(vfe_out_data)).num_wm);
 };
        return ((22 as i32)).wrapping_neg();
    }
    reg_val_pair = (((((((&raw mut (*((*(vfe_out_data)).common_data)).io_buf_update)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    if (*(update_buf)).use_scratch_cfg {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3697 as i32), ((b"VFE:%u Using scratch for IFE out_type: %u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(vfe_out_data)).out_type);
 };
}
 };
        if (!((*(vfe_out_data)).limiter_enabled)) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3702 as i32), ((b"Configuring scratch for VFE:%u out_type: %u, with no BW limiter enabled\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(vfe_out_data)).out_type);
 };
        }
    } else {
        io_cfg = (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).io_cfg;
        if (!(!(io_cfg).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3706 as i32), ((b"Invalid io cfg for wm update\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_cntxt_id = (if ((*(io_cfg)).flag) != 0 { (({ let __v = ((((*(io_cfg)).flag) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }).wrapping_sub((1 as i32))) } else { ((1 as i32)).wrapping_neg() });
    }
    if ((((((((*(vfe_out_data)).mc_based) as i32)) != 0) || (((((*(vfe_out_data)).cntxt_cfg_except) as i32)) != 0))) && (((((hw_cntxt_id) < ((0 as i32)))) || (((hw_cntxt_id) >= ((3 as i32))))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3716 as i32), ((b"Invalid hw context id : %d for wm update\0".as_ptr()) as *const u8), hw_cntxt_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(vfe_out_data)).num_wm))) { break '__kf_loop_1; }
            if ((((j) as u64)) >= ((200 as u64))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3724 as i32), ((b"VFE:%u reg_val_pair %d exceeds the array limit %zu\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, j, (300 as u64));
 };
                return ((12 as i32)).wrapping_neg();
            }
            wm_data = ((((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
            if ((((((((*(vfe_out_data)).mc_based) as i32)) != 0) || (((((*((*(wm_data)).out_rsrc_data)).cntxt_cfg_except) as i32)) != 0))) && (((((((*((*(wm_data)).mc_data).wrapping_offset((hw_cntxt_id) as isize))).cfg).updated) as i32)) != 0)) {
                cfg = (((&raw mut ((*((*(wm_data)).mc_data).wrapping_offset((hw_cntxt_id) as isize))).cfg)) as *mut cam_vfe_bus_ver3_wm_cfg_data);
            } else {
                cfg = (((&raw mut (*(wm_data)).cfg)) as *mut cam_vfe_bus_ver3_wm_cfg_data);
            }
            if ((((*(cfg)).en_cfg) & ((((((1 as i32)) << (((*((*((*(wm_data)).common_data)).common_reg)).frmheader_en_shift) as u32))) as u32)))) != 0 {
                { let __lp = ((&raw mut (*(cfg)).en_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << (((*((*((*(wm_data)).common_data)).common_reg)).frmheader_en_shift) as u32))))) as u32))); *__lp = __nv; __nv };
            }
            if ((((((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).frame_header) != 0) && ((!((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).fh_enabled))))) && (((*((*(wm_data)).hw_regs)).frame_header_addr) != 0)) {
                { let __lp = ((&raw mut (*(cfg)).en_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((*((*((*(wm_data)).common_data)).common_reg)).frmheader_en_shift) as u32))) as u32))); *__lp = __nv; __nv };
                (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).fh_enabled = ((1 as i32)) != 0;
                if cam_smmu_is_expanded_memory() {
                    iova_addr = (((((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).frame_header) >> (((8 as i32)) as u32))) as u32);
                    iova_offset = (((((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).frame_header) & ((((255 as i32)) as u64)))) as u32);
                } else {
                    iova_addr = (((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).frame_header) as u32);
                    iova_offset = (0 as u32);
                }
                if (iova_offset) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3758 as i32), ((b"VFE:%u Error, address not aligned! offset:0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, iova_offset);
 };
                }
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3761 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).frame_header_addr;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = iova_addr;
                    }
                }
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3764 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).frame_header_cfg;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).local_id;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3769 as i32), ((b"VFE:%u WM: %d en_cfg 0x%x frame_header %pK local_id %u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (*(cfg)).en_cfg, (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).frame_header, (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).local_id);
 };
}
 };
            }
            val = (((((*(cfg)).height) << (((16 as i32)) as u32))) | ((*(cfg)).width));
            {
                if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3775 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).image_cfg_0;
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = val;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3778 as i32), ((b"VFE:%u WM:%d image height and width 0x%X wid:%d ht:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)), (*(cfg)).width, (*(cfg)).height);
 };
}
 };
            if (*(update_buf)).use_scratch_cfg {
                stride = (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).stride;
                slice_h = (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).slice_height;
            } else {
                stride = ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).plane_stride;
                slice_h = ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).slice_height;
            }
            val = stride;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3791 as i32), ((b"VFE:%u io config stride val %u wm config stride: %u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, val, (*(cfg)).stride);
 };
}
 };
            val = (({ let __a: u32 = ((((val).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)));
            if ((val) != (stride)) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3795 as i32), ((b"VFE:%u Warning unaligned stride %u expected %u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, stride, val);
 };
}
 };
            }
            if (((((((((*(cfg)).stride) != (val))) || ((!((*(wm_data)).init_cfg_done))))) || (((((((((*((*(wm_data)).out_rsrc_data)).mc_based) as i32)) != 0) || (((((*((*(wm_data)).out_rsrc_data)).cntxt_cfg_except) as i32)) != 0))) && ((!(((*((*(wm_data)).mc_data).wrapping_offset((hw_cntxt_id) as isize))).init_cfg_done))))))) || (((((*(wm_data)).update_wm_stride) as i32)) != 0)) {
                val = (if ((*(cfg)).stride) != 0 { (*(cfg)).stride } else { { let __lp = ((&raw mut (*(cfg)).stride)) as *mut u32; let __v: u32 = val; *__lp = __v; __v } });
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3805 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).image_cfg_2;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = val;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3808 as i32), ((b"VFE:%u WM:%d image stride 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            }
            if (*(wm_data)).update_wm_format {
                if (((!((*(update_buf)).use_scratch_cfg))) && ((((*(io_cfg)).format) != ((*(cfg)).format)))) {
                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3824 as i32), ((b"VFE:%u format mismatch, wm_data format:%u io_cfg format:%u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(cfg)).format, (*(io_cfg)).format);
 };
                }
                val = (*(cfg)).pack_fmt;
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3828 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).packer_cfg;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = val;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3832 as i32), ((b"VFE:%u WM:%d image pack_fmt %d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            }
            if ((*(wm_data)).en_ubwc) != 0 {
                if (!(!((*((*(wm_data)).hw_regs)).ubwc_regs).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3839 as i32), ((b"VFE:%u No UBWC register to configure.\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if ((((((((*((*(wm_data)).out_rsrc_data)).mc_based) as i32)) != 0) || (((((*((*(wm_data)).out_rsrc_data)).cntxt_cfg_except) as i32)) != 0))) && (((((((*((*(wm_data)).mc_data).wrapping_offset((hw_cntxt_id) as isize))).ubwc_cfg_data).ubwc_updated) as i32)) != 0)) {
                    (((*((*(wm_data)).mc_data).wrapping_offset((hw_cntxt_id) as isize))).ubwc_cfg_data).ubwc_updated = ((0 as i32)) != 0;
                    cam_vfe_bus_ver3_update_ubwc_regs(wm_data, (((&raw mut ((*((*(wm_data)).mc_data).wrapping_offset((hw_cntxt_id) as isize))).ubwc_cfg_data)) as *mut cam_vfe_bus_ver3_wm_ubwc_cfg_data), reg_val_pair, i, (((&raw mut (j))) as *mut u32));
                } else {
                    if ((*(wm_data)).ubwc_cfg_data).ubwc_updated {
                        ((*(wm_data)).ubwc_cfg_data).ubwc_updated = ((0 as i32)) != 0;
                        cam_vfe_bus_ver3_update_ubwc_regs(wm_data, (((&raw mut (*(wm_data)).ubwc_cfg_data)) as *mut cam_vfe_bus_ver3_wm_ubwc_cfg_data), reg_val_pair, i, (((&raw mut (j))) as *mut u32));
                    }
                }
                cam_vfe_bus_ver3_update_ubwc_meta_addr(reg_val_pair, (((&raw mut (j))) as *mut u32), (*((*(wm_data)).hw_regs)).ubwc_regs, (((*((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize))).wrapping_add((((*(cfg)).meta_offset) as u64))));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3866 as i32), ((b"VFE:%u WM:%d ubwc meta_addr:0x%llx meta_off:0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (((*((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize))).wrapping_add((((*(cfg)).meta_offset) as u64))), (*(cfg)).meta_offset);
 };
}
 };
            }
            frame_inc = ((stride).wrapping_mul(slice_h));
            if ((*(wm_data)).en_ubwc) != 0 {
                frame_inc = (({ let __a: u32 = ((((((stride).wrapping_mul(slice_h))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((4096 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((4096 as i32)) as u32)));
                if (!((*(update_buf)).use_scratch_cfg)) {
                    { let __old = frame_inc; let __nv = __old.wrapping_add(((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).meta_size); frame_inc = __nv; __nv };
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3881 as i32), ((b"VFE:%u WM:%d frm %d: slice_ht: %d stride %d meta: %d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, frame_inc, ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).slice_height, ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).plane_stride, ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).meta_size);
 };
}
 };
                }
            }
            if (((*(wm_data)).wm_mode) == ((0 as u32))) {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3887 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).image_cfg_1;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(cfg)).h_init;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3890 as i32), ((b"VFE:%u WM:%d h_init 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            }
            if ((((*(wm_data)).en_ubwc) != 0) && ((!((*(update_buf)).use_scratch_cfg)))) {
                image_buf_offset = ((((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).meta_size).wrapping_add((*(cfg)).image_offset));
            } else {
                if (((((*(wm_data)).wm_mode) == ((((1 as i32)) as u32)))) || ((((*(wm_data)).wm_mode) == ((((2 as i32)) as u32))))) {
                    image_buf_offset = ((*(wm_data)).cfg).offset;
                } else {
                    image_buf_offset = (*(cfg)).image_offset;
                }
            }
            iova = (((*((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize))).wrapping_add(((image_buf_offset) as u64)));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3906 as i32), ((b"VFE:%u WM:%d img_addr:0x%lx img_off:0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, iova, image_buf_offset);
 };
}
 };
            if cam_smmu_is_expanded_memory() {
                iova_addr = ((((iova) >> (((8 as i32)) as u32))) as u32);
                iova_offset = ((((iova) & ((((255 as i32)) as u64)))) as u32);
                frame_inc = ((frame_inc) >> (((8 as i32)) as u32));
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3915 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).image_addr;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = iova_addr;
                    }
                }
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3918 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).addr_cfg;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = iova_offset;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3922 as i32), ((b"VFE:%u WM:%d image address:0x%X image offset: 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((3 as i32)) as u32)))) as isize)), (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            } else {
                iova_addr = ((iova) as u32);
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3927 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).image_addr;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = iova_addr;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3931 as i32), ((b"VFE:%u WM:%d image address 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            }
            (*((((&raw mut (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf_offset)) as *mut u32)).wrapping_offset((i) as isize)) = image_buf_offset;
            {
                if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3937 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).frame_incr;
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = frame_inc;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3940 as i32), ((b"VFE:%u WM:%d frame_inc: %d expanded_mem: %s\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)), (if true { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
            { let __lp = ((&raw mut (*(cfg)).en_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old | ((if ((((*(cfg)).rcs_en) as i32)) != 0 { (*((*(wm_data)).hw_regs)).rcs_en_mask } else { (0 as u32) }))); *__lp = __nv; __nv };
            {
                if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3946 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).cfg;
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(cfg)).en_cfg;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3950 as i32), ((b"VFE:%u WM:%d %s out_res_id:0x%x en_cfg 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (((&raw mut ((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_name)) as *mut u8), (*((*(update_buf)).res)).res_id, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            if (!((*(wm_data)).init_cfg_done)) {
                (*(wm_data)).init_cfg_done = ((1 as i32)) != 0;
            }
            if ((((((((*((*(wm_data)).out_rsrc_data)).mc_based) as i32)) != 0) || (((((*((*(wm_data)).out_rsrc_data)).cntxt_cfg_except) as i32)) != 0))) && ((!(((*((*(wm_data)).mc_data).wrapping_offset((hw_cntxt_id) as isize))).init_cfg_done)))) {
                ((*((*(wm_data)).mc_data).wrapping_offset((hw_cntxt_id) as isize))).init_cfg_done = ((1 as i32)) != 0;
            }
        }
    }
    num_regval_pairs = { let __a: u32 = j; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (num_regval_pairs) != 0 {
        size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_regval_pairs);
        if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(update_buf)).cmd).size)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3970 as i32), ((b"VFE:%u Failed! Buf size:%d insufficient, expected size:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, ((*(update_buf)).cmd).size, size);
 };
            return ((12 as i32)).wrapping_neg();
        }
        (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(update_buf)).cmd).cmd_buf_addr, num_regval_pairs, reg_val_pair);
        ((*(update_buf)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm\0".as_ptr()) as *const u8), (3981 as i32), ((b"No reg val pairs. num_wms: %u VFE:%u\0".as_ptr()) as *const u8), (*(vfe_out_data)).num_wm, ((*(bus_priv)).common_data).core_index);
 };
}
 };
        ((*(update_buf)).cmd).used_bytes = (0 as u32);
    }
    return (0 as i32);
}

// source line 3988
unsafe extern "C" fn cam_vfe_bus_ver3_update_hfr(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut update_hfr: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut vfe_out_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut hfr_cfg: *mut cam_isp_port_hfr_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_port_hfr_config);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut reg_val_pair: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_regval_pairs: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut size: u32 = (0 as u32);
    update_hfr = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
    vfe_out_data = (((*((*(update_hfr)).res)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    if (((!(!(vfe_out_data).is_null()))) || ((!(!((*((*(vfe_out_data)).common_data)).cdm_util_ops).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_hfr\0".as_ptr()) as *const u8), (4008 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (*((*(vfe_out_data)).common_data)).cdm_util_ops;
    reg_val_pair = (((((((&raw mut (*((*(vfe_out_data)).common_data)).io_buf_update)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    hfr_cfg = (((*(update_hfr)).data) as *mut cam_isp_port_hfr_config);
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(vfe_out_data)).num_wm))) { break '__kf_loop_1; }
            if ((((j) as u64)) >= ((200 as u64))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_hfr\0".as_ptr()) as *const u8), (4020 as i32), ((b"VFE:%u reg_val_pair %d exceeds the array limit %zu\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, j, (300 as u64));
 };
                return ((12 as i32)).wrapping_neg();
            }
            wm_data = ((((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
            if (!(((*(bus_priv)).common_data).is_lite)) {
                if (((((*(wm_data)).framedrop_pattern) != (core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_pattern)) as *const u32)))) || ((!((*(wm_data)).hfr_cfg_done)))) {
                    {
                        if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_hfr\0".as_ptr()) as *const u8), (4034 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                        } else {
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).framedrop_pattern;
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_pattern)) as *const u32);
                        }
                    }
                    (*(wm_data)).framedrop_pattern = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_pattern)) as *const u32);
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_hfr\0".as_ptr()) as *const u8), (4038 as i32), ((b"VFE:%u WM:%d framedrop pattern 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (*(wm_data)).framedrop_pattern);
 };
}
 };
                }
                if (((((*(wm_data)).framedrop_period) != (core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_period)) as *const u32)))) || ((!((*(wm_data)).hfr_cfg_done)))) {
                    {
                        if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_hfr\0".as_ptr()) as *const u8), (4046 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                        } else {
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).framedrop_period;
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_period)) as *const u32);
                        }
                    }
                    (*(wm_data)).framedrop_period = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_period)) as *const u32);
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_hfr\0".as_ptr()) as *const u8), (4050 as i32), ((b"VFE:%u WM:%d framedrop period 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (*(wm_data)).framedrop_period);
 };
}
 };
                }
            }
            if (((((*(wm_data)).irq_subsample_period) != (core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_period)) as *const u32)))) || ((!((*(wm_data)).hfr_cfg_done)))) {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_hfr\0".as_ptr()) as *const u8), (4059 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).irq_subsample_period;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_period)) as *const u32);
                    }
                }
                (*(wm_data)).irq_subsample_period = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_period)) as *const u32);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_hfr\0".as_ptr()) as *const u8), (4064 as i32), ((b"VFE:%u WM:%d irq subsample period 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (*(wm_data)).irq_subsample_period);
 };
}
 };
            }
            if (((((*(wm_data)).irq_subsample_pattern) != (core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_pattern)) as *const u32)))) || ((!((*(wm_data)).hfr_cfg_done)))) {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_hfr\0".as_ptr()) as *const u8), (4072 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).irq_subsample_pattern;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_pattern)) as *const u32);
                    }
                }
                (*(wm_data)).irq_subsample_pattern = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_pattern)) as *const u32);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_hfr\0".as_ptr()) as *const u8), (4077 as i32), ((b"VFE:%u WM:%d irq subsample pattern 0x%X\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(wm_data)).index, (*(wm_data)).irq_subsample_pattern);
 };
}
 };
            }
            if (!((*(wm_data)).hfr_cfg_done)) {
                (*(wm_data)).hfr_cfg_done = ((1 as i32)) != 0;
            }
        }
    }
    num_regval_pairs = { let __a: u32 = j; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (num_regval_pairs) != 0 {
        size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_regval_pairs);
        if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(update_hfr)).cmd).size)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_hfr\0".as_ptr()) as *const u8), (4095 as i32), ((b"VFE:%u Failed! Buf size:%d insufficient, expected size:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, ((*(update_hfr)).cmd).size, size);
 };
            return ((12 as i32)).wrapping_neg();
        }
        (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(update_hfr)).cmd).cmd_buf_addr, num_regval_pairs, reg_val_pair);
        ((*(update_hfr)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    } else {
        ((*(update_hfr)).cmd).used_bytes = (0 as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_hfr\0".as_ptr()) as *const u8), (4109 as i32), ((b"VFE:%u No reg val pairs. num_wms: %u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(vfe_out_data)).num_wm);
 };
}
 };
    }
    return (0 as i32);
}

// source line 4115
unsafe extern "C" fn cam_vfe_bus_ver3_update_wm_ubwc_data(mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data, mut ubwc_cfg_data: *mut cam_vfe_bus_ver3_wm_ubwc_cfg_data, mut ubwc_generic_plane_cfg: *mut cam_vfe_generic_ubwc_plane_config, mut init_cfg_done: bool) {
    if (((((*(wm_data)).packer_cfg) != ((*(ubwc_generic_plane_cfg)).packer_config))) || ((!(init_cfg_done)))) {
        (*(wm_data)).packer_cfg = (*(ubwc_generic_plane_cfg)).packer_config;
        (*(ubwc_cfg_data)).ubwc_updated = ((1 as i32)) != 0;
    }
    if (((!(((*(wm_data)).is_dual) != 0))) && (((((((*(wm_data)).cfg).h_init) != ((*(ubwc_generic_plane_cfg)).h_init))) || ((!(init_cfg_done)))))) {
        ((*(wm_data)).cfg).h_init = (*(ubwc_generic_plane_cfg)).h_init;
        (*(ubwc_cfg_data)).ubwc_updated = ((1 as i32)) != 0;
    }
    if (((((*(ubwc_cfg_data)).ubwc_meta_cfg) != ((*(ubwc_generic_plane_cfg)).meta_stride))) || ((!(init_cfg_done)))) {
        (*(ubwc_cfg_data)).ubwc_meta_cfg = (*(ubwc_generic_plane_cfg)).meta_stride;
        (*(ubwc_cfg_data)).ubwc_updated = ((1 as i32)) != 0;
    }
    if (((((*(ubwc_cfg_data)).ubwc_mode_cfg) != ((*(ubwc_generic_plane_cfg)).mode_config_0))) || ((!(init_cfg_done)))) {
        (*(ubwc_cfg_data)).ubwc_mode_cfg = (*(ubwc_generic_plane_cfg)).mode_config_0;
        (*(ubwc_cfg_data)).ubwc_updated = ((1 as i32)) != 0;
    }
    if (((((*(ubwc_cfg_data)).ubwc_ctrl_2) != ((*(ubwc_generic_plane_cfg)).ctrl_2))) || ((!(init_cfg_done)))) {
        (*(ubwc_cfg_data)).ubwc_ctrl_2 = (*(ubwc_generic_plane_cfg)).ctrl_2;
        (*(ubwc_cfg_data)).ubwc_updated = ((1 as i32)) != 0;
    }
    if (((((*(ubwc_cfg_data)).ubwc_lossy_threshold_0) != ((*(ubwc_generic_plane_cfg)).lossy_threshold_0))) || ((!(init_cfg_done)))) {
        (*(ubwc_cfg_data)).ubwc_lossy_threshold_0 = (*(ubwc_generic_plane_cfg)).lossy_threshold_0;
        (*(ubwc_cfg_data)).ubwc_updated = ((1 as i32)) != 0;
    }
    if (((((*(ubwc_cfg_data)).ubwc_lossy_threshold_1) != ((*(ubwc_generic_plane_cfg)).lossy_threshold_1))) || ((!(init_cfg_done)))) {
        (*(ubwc_cfg_data)).ubwc_lossy_threshold_1 = (*(ubwc_generic_plane_cfg)).lossy_threshold_1;
        (*(ubwc_cfg_data)).ubwc_updated = ((1 as i32)) != 0;
    }
    if (((((*(ubwc_cfg_data)).ubwc_offset_lossy_variance) != ((*(ubwc_generic_plane_cfg)).lossy_var_offset))) || ((!(init_cfg_done)))) {
        (*(ubwc_cfg_data)).ubwc_offset_lossy_variance = (*(ubwc_generic_plane_cfg)).lossy_var_offset;
        (*(ubwc_cfg_data)).ubwc_updated = ((1 as i32)) != 0;
    }
    if (((((*(ubwc_cfg_data)).ubwc_bandwidth_limit) != ((*(ubwc_generic_plane_cfg)).bandwidth_limit))) || ((!(init_cfg_done)))) {
        (*(ubwc_cfg_data)).ubwc_bandwidth_limit = (*(ubwc_generic_plane_cfg)).bandwidth_limit;
        (*(ubwc_cfg_data)).ubwc_updated = ((1 as i32)) != 0;
    }
}

// source line 4193
unsafe extern "C" fn cam_vfe_bus_ver3_update_ubwc_config_v2(mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut update_ubwc: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut vfe_out_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut ubwc_generic_cfg: *mut cam_vfe_generic_ubwc_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_ubwc_config);
    let mut ubwc_generic_plane_cfg: *mut cam_vfe_generic_ubwc_plane_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_ubwc_plane_config);
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
        wm_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
        ubwc_generic_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_ubwc_config);
        ubwc_generic_plane_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_ubwc_plane_config);
        rc = (0 as i32);
        if (!(!(cmd_args).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_config_v2\0".as_ptr()) as *const u8), (4204 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        update_ubwc = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
        vfe_out_data = (((*((*(update_ubwc)).res)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
        if (((!(!(vfe_out_data).is_null()))) || ((!(!((*((*(vfe_out_data)).common_data)).cdm_util_ops).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_config_v2\0".as_ptr()) as *const u8), (4215 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ubwc_generic_cfg = (((*(update_ubwc)).data) as *mut cam_vfe_generic_ubwc_config);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(vfe_out_data)).num_wm))) { break '__kf_loop_1; }
                wm_data = ((((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
                ubwc_generic_plane_cfg = (((((((&raw mut (*(ubwc_generic_cfg)).ubwc_plane_cfg)) as *mut cam_vfe_generic_ubwc_plane_config)).wrapping_offset((i) as isize))) as *mut cam_vfe_generic_ubwc_plane_config);
                if (!(!((*((*(wm_data)).hw_regs)).ubwc_regs).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_config_v2\0".as_ptr()) as *const u8), (4231 as i32), ((b"VFE:%u No UBWC register to configure.\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (!(((*(wm_data)).en_ubwc) != 0)) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_config_v2\0".as_ptr()) as *const u8), (4238 as i32), ((b"VFE:%u UBWC Disabled\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                cam_vfe_bus_ver3_update_wm_ubwc_data(wm_data, (((&raw mut (*(wm_data)).ubwc_cfg_data)) as *mut cam_vfe_bus_ver3_wm_ubwc_cfg_data), ubwc_generic_plane_cfg, (*(wm_data)).init_cfg_done);
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4251
unsafe extern "C" fn cam_vfe_bus_ver3_update_ubwc_config_v3(mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut update_ubwc: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut vfe_out_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut ubwc_generic_cfg: *mut cam_vfe_generic_ubwc_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_ubwc_config);
    let mut ubwc_generic_plane_cfg: *mut cam_vfe_generic_ubwc_plane_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_ubwc_plane_config);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
        wm_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
        ubwc_generic_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_ubwc_config);
        ubwc_generic_plane_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_ubwc_plane_config);
        rc = (0 as i32);
        if (!(!(cmd_args).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_config_v3\0".as_ptr()) as *const u8), (4262 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        update_ubwc = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
        vfe_out_data = (((*((*(update_ubwc)).res)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
        if (((!(!(vfe_out_data).is_null()))) || ((!(!((*((*(vfe_out_data)).common_data)).cdm_util_ops).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_config_v3\0".as_ptr()) as *const u8), (4273 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ubwc_generic_cfg = (((*(update_ubwc)).data) as *mut cam_vfe_generic_ubwc_config);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(vfe_out_data)).num_wm))) { break '__kf_loop_1; }
                wm_data = ((((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
                ubwc_generic_plane_cfg = (((((((&raw mut (*(ubwc_generic_cfg)).ubwc_plane_cfg)) as *mut cam_vfe_generic_ubwc_plane_config)).wrapping_offset((i) as isize))) as *mut cam_vfe_generic_ubwc_plane_config);
                if (!(!((*((*(wm_data)).hw_regs)).ubwc_regs).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_config_v3\0".as_ptr()) as *const u8), (4289 as i32), ((b"VFE:%u No UBWC register to configure.\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (!(((*(wm_data)).en_ubwc) != 0)) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_ubwc_config_v3\0".as_ptr()) as *const u8), (4296 as i32), ((b"VFE:%u UBWC Disabled\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if ((((((((*(vfe_out_data)).mc_based) as i32)) != 0) || (((((*(vfe_out_data)).cntxt_cfg_except) as i32)) != 0))) && (!((*(wm_data)).mc_data).is_null())) {
                    {
                        j = (0 as u32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
                            if (!(((((((*(ubwc_generic_plane_cfg)).hw_ctx_id_mask) as u64)) & ((((1 as u64)) << ((j) as u32))))) != 0)) {
                                continue '__kf_loop_2;
                            }
                            cam_vfe_bus_ver3_update_wm_ubwc_data(wm_data, (((&raw mut ((*((*(wm_data)).mc_data).wrapping_offset((j) as isize))).ubwc_cfg_data)) as *mut cam_vfe_bus_ver3_wm_ubwc_cfg_data), ubwc_generic_plane_cfg, ((*((*(wm_data)).mc_data).wrapping_offset((j) as isize))).init_cfg_done);
                        }
                    }
                } else {
                    cam_vfe_bus_ver3_update_wm_ubwc_data(wm_data, (((&raw mut (*(wm_data)).ubwc_cfg_data)) as *mut cam_vfe_bus_ver3_wm_ubwc_cfg_data), ubwc_generic_plane_cfg, (*(wm_data)).init_cfg_done);
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4321
unsafe extern "C" fn cam_vfe_bus_ver3_update_stripe_cfg(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut stripe_args: *mut cam_isp_hw_dual_isp_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_dual_isp_update_args);
    let mut vfe_out_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut stripe_config: *mut cam_isp_dual_stripe_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_dual_stripe_config);
    let mut outport_id: u32 = 0 as u32;
    let mut ports_plane_idx: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
    stripe_args = ((cmd_args) as *mut cam_isp_hw_dual_isp_update_args);
    vfe_out_data = (((*((*(stripe_args)).res)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    if (!(!(vfe_out_data).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_stripe_cfg\0".as_ptr()) as *const u8), (4338 as i32), ((b"Failed! Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    outport_id = (((*((*(stripe_args)).res)).res_id) & ((((255 as i32)) as u32)));
    if (((((*((*(stripe_args)).res)).res_id) < ((((12288 as i32)) as u32)))) || ((((*((*(stripe_args)).res)).res_id) >= ((*(bus_priv)).max_out_res)))) {
        return (0 as i32);
    }
    ports_plane_idx = (((((*(stripe_args)).split_id).wrapping_mul(((core::ptr::read_unaligned(((&raw mut (*((*(stripe_args)).dual_cfg)).num_ports)) as *const u32)).wrapping_mul((((3 as i32)) as u32)))))).wrapping_add(((outport_id).wrapping_mul((((3 as i32)) as u32)))));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(vfe_out_data)).num_wm))) { break '__kf_loop_1; }
            wm_data = ((((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
            stripe_config = (((((((&raw mut (*((*(stripe_args)).dual_cfg)).stripes_flex)) as *mut cam_isp_dual_stripe_config)).wrapping_offset((((ports_plane_idx).wrapping_add(i))) as isize))) as *mut cam_isp_dual_stripe_config);
            ((*(wm_data)).cfg).width = (*(stripe_config)).width;
            if (((((*(wm_data)).wm_mode) == ((((1 as i32)) as u32)))) || ((((*(wm_data)).wm_mode) == ((((2 as i32)) as u32))))) {
                ((*(wm_data)).cfg).offset = (*(stripe_config)).offset;
            } else {
                ((*(wm_data)).cfg).h_init = (*(stripe_config)).offset;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_stripe_cfg\0".as_ptr()) as *const u8), (4373 as i32), ((b"VFE:%u out_type:0x%X WM:%d width:%d offset:0x%X h_init:%d\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*((*(stripe_args)).res)).res_id, (*(wm_data)).index, ((*(wm_data)).cfg).width, ((*(wm_data)).cfg).offset, ((*(wm_data)).cfg).h_init);
 };
}
 };
        }
    }
    return (0 as i32);
}

// source line 4379
unsafe extern "C" fn cam_vfe_bus_ver3_update_wm_config_v2(mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut wm_config_update: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut vfe_out_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut wm_config: *mut cam_isp_vfe_wm_config_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_vfe_wm_config_v2);
    let mut cfg: *mut cam_vfe_bus_ver3_wm_cfg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_cfg_data);
    let mut common_reg: *mut cam_vfe_bus_ver3_reg_offset_common = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_reg_offset_common);
    let mut hw_ctxt_id: i32 = (0 as i32);
    let mut context_id_mask: u64 = (0 as u64);
    let mut update_wm_mode: bool = false;
    if (!(!(cmd_args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm_config_v2\0".as_ptr()) as *const u8), (4394 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    wm_config_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    vfe_out_data = (((*((*(wm_config_update)).res)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    wm_config = (((*(wm_config_update)).data) as *mut cam_isp_vfe_wm_config_v2);
    if (((((!(!(vfe_out_data).is_null()))) || ((!(!((*((*(vfe_out_data)).common_data)).cdm_util_ops).is_null()))))) || ((!(!(wm_config).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm_config_v2\0".as_ptr()) as *const u8), (4404 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(vfe_out_data)).num_wm))) { break '__kf_loop_1; }
            context_id_mask = (((*(wm_config)).context_id_mask) as u64);
            cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_cfg_data);
            update_wm_mode = ((0 as i32)) != 0;
            wm_data = ((((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
            common_reg = (*((*(wm_data)).common_data)).common_reg;
            if (*(vfe_out_data)).mc_based {
                '__kf_loop_2: while (context_id_mask) != 0 {
                    hw_ctxt_id = (({ let __v = ((((*(wm_config)).context_id_mask) as i32)) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }).wrapping_sub((1 as i32)));
                    if ((((hw_ctxt_id) < ((0 as i32)))) || (((hw_ctxt_id) >= ((3 as i32))))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm_config_v2\0".as_ptr()) as *const u8), (4420 as i32), ((b"VFE[%u] Invalid context id received %d\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, hw_ctxt_id);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    clear_bit(((hw_ctxt_id) as i64), (((((&raw mut (context_id_mask))) as *mut u64)) as *mut u64));
                    cfg = (((&raw mut ((*((*(wm_data)).mc_data).wrapping_offset((hw_ctxt_id) as isize))).cfg)) as *mut cam_vfe_bus_ver3_wm_cfg_data);
                    (*(cfg)).updated = ((1 as i32)) != 0;
                }
            } else {
                cfg = (((&raw mut (*(wm_data)).cfg)) as *mut cam_vfe_bus_ver3_wm_cfg_data);
            }
            if (((*(wm_config)).wm_mode) >= ((((3 as i32)) as u32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm_config_v2\0".as_ptr()) as *const u8), (4435 as i32), ((b"VFE:%u Invalid wm_mode: 0x%X WM:%d\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*(wm_config)).wm_mode, (*(wm_data)).index);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!(cfg).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm_config_v2\0".as_ptr()) as *const u8), (4441 as i32), ((b"VFE:%u WM:%d config data is NULL\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*(wm_data)).index);
 };
                return ((22 as i32)).wrapping_neg();
            }
            (*(cfg)).h_init = (*(wm_config)).h_init;
            (*(cfg)).width = (*(wm_config)).width;
            if (((*(wm_config)).wm_mode) != ((*(wm_data)).wm_mode)) {
                (*(wm_data)).wm_mode = (*(wm_config)).wm_mode;
                update_wm_mode = ((1 as i32)) != 0;
            }
            if ((*(wm_config)).enable) != 0 {
                (*(cfg)).en_cfg = (((((((*(wm_config)).wm_mode) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((*(wm_config)).virtual_frame_en) << (((*(common_reg)).virtual_frm_en_shift) as u32))))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            } else {
                (*(cfg)).en_cfg = (((((*(wm_config)).wm_mode) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((*(wm_config)).virtual_frame_en) << (((*(common_reg)).virtual_frm_en_shift) as u32))));
            }
            (*(cfg)).meta_offset = (0 as u32);
            if ((i) == ((1 as i32))) {
                (*(cfg)).height = { let __a: u32 = (*(wm_config)).height; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                (*(cfg)).image_offset = { let __a: u32 = (*(wm_config)).offset_in_bytes; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                if ((((((*(wm_config)).param_mask) as u64)) & ((1 as u64)))) != 0 {
                    (*(cfg)).meta_offset = { let __a: u32 = (*(wm_config)).offset; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                }
            } else {
                (*(cfg)).height = (*(wm_config)).height;
                (*(cfg)).image_offset = (*(wm_config)).offset_in_bytes;
                if ((((((*(wm_config)).param_mask) as u64)) & ((1 as u64)))) != 0 {
                    (*(cfg)).meta_offset = (*(wm_config)).offset;
                }
            }
            (*(cfg)).rcs_en = ((((((*(wm_config)).param_mask) as u64)) & ((2 as u64)))) != 0;
            (*(wm_data)).update_wm_stride = ((0 as i32)) != 0;
            if (((*(cfg)).stride) != ((*(wm_config)).stride)) {
                (*(wm_data)).update_wm_stride = ((1 as i32)) != 0;
                (*(cfg)).stride = (*(wm_config)).stride;
            }
            (*(wm_data)).update_wm_format = ((0 as i32)) != 0;
            if ((((*(wm_config)).packer_format) != 0) && ((((*(cfg)).format) != ((*(wm_config)).packer_format)))) {
                (*(cfg)).format = (*(wm_config)).packer_format;
                (*(wm_data)).update_wm_format = ((1 as i32)) != 0;
            }
            if (((((((*(vfe_out_data)).out_type) >= ((0 as u32)))) && ((((*(vfe_out_data)).out_type) <= ((((4 as i32)) as u32)))))) && (((((((*(wm_data)).update_wm_format) as i32)) != 0) || ((((update_wm_mode) as i32)) != 0)))) {
                cam_vfe_bus_ver3_config_rdi_wm(wm_data);
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm_config_v2\0".as_ptr()) as *const u8), (4506 as i32), ((b"VFE:%u WM:%d %s up_mode:%s up_fmt:%s en_cfg:0x%X ht:%d width:%d stride:%d\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*(wm_data)).index, (((&raw mut ((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_name)) as *mut u8), (if (((update_wm_mode) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if ((((*(wm_data)).update_wm_format) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (*(cfg)).en_cfg, (*(cfg)).height, (*(cfg)).width, ((*(wm_data)).cfg).stride);
 };
}
 };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm_config_v2\0".as_ptr()) as *const u8), (4511 as i32), ((b"VFE:%u WM:%d pack_fmt:%d ctx_mask:%u meta_of:0x%X h_init:0x%x img_of:0x%x\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*(wm_data)).index, ((*(wm_data)).cfg).pack_fmt, (*(wm_config)).context_id_mask, (*(cfg)).meta_offset, (*(cfg)).h_init, (*(cfg)).image_offset);
 };
}
 };
        }
    }
    return (0 as i32);
}

// source line 4519
unsafe extern "C" fn cam_vfe_bus_ver3_update_wm_config(mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut wm_config_update: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut vfe_out_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut wm_config: *mut cam_isp_vfe_wm_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_vfe_wm_config);
    let mut common_reg: *mut cam_vfe_bus_ver3_reg_offset_common = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_reg_offset_common);
    let mut packer_fmt: u32 = (((17 as i32)) as u32);
    let mut update_wm_mode: bool = false;
    if (!(!(cmd_args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm_config\0".as_ptr()) as *const u8), (4532 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    wm_config_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    vfe_out_data = (((*((*(wm_config_update)).res)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    wm_config = (((*(wm_config_update)).data) as *mut cam_isp_vfe_wm_config);
    if (((((!(!(vfe_out_data).is_null()))) || ((!(!((*((*(vfe_out_data)).common_data)).cdm_util_ops).is_null()))))) || ((!(!(wm_config).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm_config\0".as_ptr()) as *const u8), (4542 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(vfe_out_data)).num_wm))) { break '__kf_loop_1; }
            wm_data = ((((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
            common_reg = (*((*(wm_data)).common_data)).common_reg;
            update_wm_mode = ((0 as i32)) != 0;
            if (((*(wm_config)).wm_mode) >= ((((3 as i32)) as u32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm_config\0".as_ptr()) as *const u8), (4554 as i32), ((b"VFE:%u Invalid wm_mode: 0x%X WM:%d\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*(wm_config)).wm_mode, (*(wm_data)).index);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(wm_config)).wm_mode) != ((*(wm_data)).wm_mode)) {
                (*(wm_data)).wm_mode = (*(wm_config)).wm_mode;
                update_wm_mode = ((1 as i32)) != 0;
            }
            ((*(wm_data)).cfg).en_cfg = (((((((*(wm_config)).wm_mode) << (((*(common_reg)).wm_mode_shift) as u32))) | ((((*(wm_config)).virtual_frame_en) << (((*(common_reg)).virtual_frm_en_shift) as u32))))) | ((((((1 as i32)) << (((*(common_reg)).wm_en_shift) as u32))) as u32)));
            ((*(wm_data)).cfg).width = (*(wm_config)).width;
            if ((i) == ((1 as i32))) {
                ((*(wm_data)).cfg).height = { let __a: u32 = (*(wm_config)).height; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                ((*(wm_data)).cfg).height = (*(wm_config)).height;
            }
            (*(wm_data)).update_wm_format = ((0 as i32)) != 0;
            if (((((*(wm_config)).packer_format) != ((0 as u32)))) && (((((*(wm_data)).cfg).format) != ((*(wm_config)).packer_format)))) {
                (*(wm_data)).update_wm_format = ((1 as i32)) != 0;
                ((*(wm_data)).cfg).format = (*(wm_config)).packer_format;
                packer_fmt = cam_vfe_bus_ver3_get_packer_fmt((*(wm_config)).packer_format, (((*(wm_data)).index) as i32));
                if ((packer_fmt) != ((((17 as i32)) as u32))) {
                    match (((*(wm_config)).packer_format) as i128) {
                        14 | 15 | 16 | 17 | 49 => '__kf_sw_2: {
                            { let __old = packer_fmt; let __nv = (__old | ((((((1 as i32)) << (((*((*(wm_data)).common_data)).pack_align_shift) as u32))) as u32))); packer_fmt = __nv; __nv };
                            ((*(wm_data)).cfg).pack_fmt = packer_fmt;
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            break '__kf_sw_2;
                        },
                    }
                } else {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_update_wm_config\0".as_ptr()) as *const u8), (4604 as i32), ((b"VFE:%u Invalid format:%d\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*(wm_config)).packer_format);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm_config\0".as_ptr()) as *const u8), (4611 as i32), ((b"VFE:%u WM:%d update format:%d pack_fmt:%d\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*(wm_data)).index, (*(wm_config)).packer_format, ((*(wm_data)).cfg).pack_fmt);
 };
}
 };
            }
            if (((((((*(vfe_out_data)).out_type) >= ((0 as u32)))) && ((((*(vfe_out_data)).out_type) <= ((((4 as i32)) as u32)))))) && (((((((*(wm_data)).update_wm_format) as i32)) != 0) || ((((update_wm_mode) as i32)) != 0)))) {
                cam_vfe_bus_ver3_config_rdi_wm(wm_data);
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_update_wm_config\0".as_ptr()) as *const u8), (4624 as i32), ((b"VFE:%u WM:%d %s update_mode:%s update_fmt:%s en_cfg:0x%X height:%d width:%d stride:%d\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*(wm_data)).index, (((&raw mut ((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_name)) as *mut u8), (if (((update_wm_mode) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if ((((*(wm_data)).update_wm_format) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), ((*(wm_data)).cfg).en_cfg, ((*(wm_data)).cfg).height, ((*(wm_data)).cfg).width, ((*(wm_data)).cfg).stride);
 };
}
 };
        }
    }
    return (0 as i32);
}

// source line 4630
unsafe extern "C" fn cam_vfe_bus_update_bw_limiter(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut wm_config_update: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut vfe_out_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut wm_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut wm_bw_limit_cfg: *mut cam_isp_wm_bw_limiter_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_wm_bw_limiter_config);
    let mut counter_limit: u32 = 0 as u32;
    let mut reg_val: u32 = 0 as u32;
    let mut reg_val_pair: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_regval_pairs: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut limiter_enabled: bool = false;
    '__lbl_add_reg_pair: {
        vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
        wm_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
        wm_bw_limit_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_wm_bw_limiter_config);
        counter_limit = (0 as u32);
        reg_val = (0 as u32);
        num_regval_pairs = (0 as u32);
        size = (0 as u32);
        limiter_enabled = ((0 as i32)) != 0;
        wm_config_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
        wm_bw_limit_cfg = (((*(wm_config_update)).data) as *mut cam_isp_wm_bw_limiter_config);
        vfe_out_data = (((*((*(wm_config_update)).res)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
        if (((!(!(vfe_out_data).is_null()))) || ((!(!((*((*(vfe_out_data)).common_data)).cdm_util_ops).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_bw_limiter\0".as_ptr()) as *const u8), (4650 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        cdm_util_ops = (*((*(vfe_out_data)).common_data)).cdm_util_ops;
        reg_val_pair = (((((((&raw mut (*((*(vfe_out_data)).common_data)).io_buf_update)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
        {
            { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(vfe_out_data)).num_wm))) { break '__kf_loop_1; }
                if ((((j) as u64)) >= ((200 as u64))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_bw_limiter\0".as_ptr()) as *const u8), (4661 as i32), ((b"VFE:%u reg_val_pair %d exceeds the array limit %zu for WM idx %d\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, j, (300 as u64), i);
 };
                    return ((12 as i32)).wrapping_neg();
                }
                if ((i) >= ((((3 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_update_bw_limiter\0".as_ptr()) as *const u8), (4669 as i32), ((b"VFE:%u Num of WMs: %d exceeded max planes\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, i);
 };
                    break '__lbl_add_reg_pair;
                }
                wm_data = ((((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
                if (!(((*((*(wm_data)).hw_regs)).bw_limiter_addr) != 0)) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_bw_limiter\0".as_ptr()) as *const u8), (4679 as i32), ((b"VFE:%u WM: %d %s has no support for bw limiter\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*(wm_data)).index, (((&raw mut ((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_name)) as *mut u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                counter_limit = (*((((&raw mut (*(wm_bw_limit_cfg)).counter_limit)) as *mut u32)).wrapping_offset((i) as isize));
                if ((counter_limit) > ((*((*(wm_data)).common_data)).max_bw_counter_limit)) {
                    { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_update_bw_limiter\0".as_ptr()) as *const u8), (4692 as i32), ((b"VFE:%u Invalid counter limit: 0x%x capping to max: 0x%x\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*((((&raw mut (*(wm_bw_limit_cfg)).counter_limit)) as *mut u32)).wrapping_offset((i) as isize)), (*((*(wm_data)).common_data)).max_bw_counter_limit);
 };
                    counter_limit = (*((*(wm_data)).common_data)).max_bw_counter_limit;
                }
                if ((((*(wm_bw_limit_cfg)).enable_limiter) != 0) && ((counter_limit) != 0)) {
                    reg_val = (((1 as i32)) as u32);
                    { let __old = reg_val; let __nv = (__old | (((counter_limit) << (((1 as i32)) as u32)))); reg_val = __nv; __nv };
                    limiter_enabled = ((1 as i32)) != 0;
                } else {
                    reg_val = (0 as u32);
                }
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((299 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_bw_limiter\0".as_ptr()) as *const u8), (4707 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (300 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).bw_limiter_addr;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = reg_val;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_bw_limiter\0".as_ptr()) as *const u8), (4711 as i32), ((b"VFE:%u WM: %d for %s bw_limter: 0x%x\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*(wm_data)).index, (((&raw mut ((*((*(vfe_out_data)).wm_res).wrapping_offset((i) as isize))).res_name)) as *mut u8), (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            }
        }
    } // label: add_reg_pair
    num_regval_pairs = { let __a: u32 = j; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (num_regval_pairs) != 0 {
        size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_regval_pairs);
        if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(wm_config_update)).cmd).size)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_bw_limiter\0".as_ptr()) as *const u8), (4727 as i32), ((b"VFE:%u Failed! Buf size:%d insufficient, expected size:%d\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, ((*(wm_config_update)).cmd).size, size);
 };
            return ((12 as i32)).wrapping_neg();
        }
        (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(wm_config_update)).cmd).cmd_buf_addr, num_regval_pairs, reg_val_pair);
        ((*(wm_config_update)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_bw_limiter\0".as_ptr()) as *const u8), (4740 as i32), ((b"VFE:%u No reg val pairs. num_wms: %u\0".as_ptr()) as *const u8), (*((*(vfe_out_data)).common_data)).core_index, (*(vfe_out_data)).num_wm);
 };
}
 };
        ((*(wm_config_update)).cmd).used_bytes = (0 as u32);
    }
    (*(vfe_out_data)).limiter_enabled = limiter_enabled;
    return (0 as i32);
    0 as i32
}

// source line 4748
unsafe extern "C" fn cam_vfe_bus_ver3_mc_ctxt_sel(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut mc_config: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut common_reg: *mut cam_vfe_bus_ver3_reg_offset_common = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_reg_offset_common);
    let mut reg_val: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut ctxt_id: u32 = (0 as u32);
    let mut size: u32 = (0 as u32);
    if (((!(!(r#priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_mc_ctxt_sel\0".as_ptr()) as *const u8), (4761 as i32), ((b"Invalid args priv %x cmd_args %x\0".as_ptr()) as *const u8), r#priv, cmd_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
    mc_config = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    ctxt_id = (*((((*(mc_config)).data) as *mut u32)));
    common_reg = ((*(bus_priv)).common_data).common_reg;
    (*((((&raw mut (reg_val))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(common_reg)).ctxt_sel;
    (*((((&raw mut (reg_val))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((ctxt_id) << (((*(common_reg)).mc_write_sel_shift) as u32));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_mc_ctxt_sel\0".as_ptr()) as *const u8), (4774 as i32), ((b"CTXT_SEL updated with ctxt_id: %u, val: 0x%x\0".as_ptr()) as *const u8), ctxt_id, (*((((&raw mut (reg_val))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    cdm_util_ops = ((*(bus_priv)).common_data).cdm_util_ops;
    size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())((((1 as i32)) as u32));
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(mc_config)).cmd).size)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_mc_ctxt_sel\0".as_ptr()) as *const u8), (4783 as i32), ((b"Failed! Buf size:%d insufficient, expected size:%d\0".as_ptr()) as *const u8), ((*(mc_config)).cmd).size, size);
 };
        return ((12 as i32)).wrapping_neg();
    }
    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(mc_config)).cmd).cmd_buf_addr, (((1 as i32)) as u32), (((&raw mut (reg_val))) as *mut u32));
    ((*(mc_config)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 4796
unsafe extern "C" fn cam_vfe_bus_ver3_irq_inject(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut bus_hw_info: *mut cam_vfe_bus_ver3_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_hw_info);
    let mut inject_params: *mut cam_isp_irq_inject_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_irq_inject_param);
    let mut inject_reg: *mut cam_irq_register_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_register_set);
    if (!(!(cmd_args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_irq_inject\0".as_ptr()) as *const u8), (4806 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
    soc_info = ((*(bus_priv)).common_data).soc_info;
    bus_hw_info = (*(bus_priv)).bus_hw_info;
    inject_params = ((cmd_args) as *mut cam_isp_irq_inject_param);
    if (((*(inject_params)).reg_unit) == ((9 as i32))) {
        inject_reg = (((((((*(bus_hw_info)).common_reg).irq_reg_info).irq_reg_set).wrapping_offset(((0 as i32)) as isize))) as *mut cam_irq_register_set);
    } else {
        if (((*(inject_params)).reg_unit) == ((10 as i32))) {
            inject_reg = (((((((*(bus_hw_info)).common_reg).irq_reg_info).irq_reg_set).wrapping_offset(((1 as i32)) as isize))) as *mut cam_irq_register_set);
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (!(!(inject_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_ver3_irq_inject\0".as_ptr()) as *const u8), (4825 as i32), ((b"Invalid inject_reg\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_io_w_mb((((*(inject_params)).irq_mask) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(inject_reg)).set_reg_offset) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((16 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((((*(bus_hw_info)).common_reg).irq_reg_info).global_irq_cmd_offset) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_ver3_irq_inject\0".as_ptr()) as *const u8), (4835 as i32), ((b"Injected : irq_mask %#x set_reg_offset %#x\0".as_ptr()) as *const u8), (*(inject_params)).irq_mask, (*(inject_reg)).set_reg_offset);
 };
    return (0 as i32);
}

// source line 4840
unsafe extern "C" fn cam_vfe_bus_ver3_dump_irq_desc(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut offset: i32 = (0 as i32);
    let mut num_irq_desc: i32 = (0 as i32);
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut bus_hw_info: *mut cam_vfe_bus_ver3_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_hw_info);
    let mut inject_params: *mut cam_isp_irq_inject_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_irq_inject_param);
    let mut err_irq_desc: *mut cam_vfe_bus_ver3_err_irq_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_err_irq_desc);
    if (!(!(cmd_args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_dump_irq_desc\0".as_ptr()) as *const u8), (4851 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
    bus_hw_info = (*(bus_priv)).bus_hw_info;
    inject_params = ((cmd_args) as *mut cam_isp_irq_inject_param);
    if (((*(inject_params)).reg_unit) == ((9 as i32))) {
        err_irq_desc = (*(bus_hw_info)).bus_err_desc_0;
        num_irq_desc = (((*(bus_hw_info)).num_bus_errors_0) as i32);
    } else {
        if (((*(inject_params)).reg_unit) == ((10 as i32))) {
            err_irq_desc = (*(bus_hw_info)).bus_err_desc_1;
            num_irq_desc = (((*(bus_hw_info)).num_bus_errors_1) as i32);
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    { let __old = offset; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"Printing executable IRQ for hw_type: VFE reg_unit: %d\n\0".as_ptr()) as *const u8), (*(inject_params)).reg_unit)); offset = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_irq_desc))) { break '__kf_loop_1; }
            { let __old = offset; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"%#12x : %s - %s\n\0".as_ptr()) as *const u8), ((*(err_irq_desc).wrapping_offset((i) as isize))).bitmask, ((*(err_irq_desc).wrapping_offset((i) as isize))).err_name, ((*(err_irq_desc).wrapping_offset((i) as isize))).desc)); offset = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 4885
unsafe extern "C" fn cam_vfe_bus_ver3_start_hw(mut hw_priv: *mut core::ffi::c_void, mut start_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return cam_vfe_bus_ver3_start_vfe_out(((hw_priv) as *mut cam_isp_resource_node));
}

// source line 4891
unsafe extern "C" fn cam_vfe_bus_ver3_stop_hw(mut hw_priv: *mut core::ffi::c_void, mut stop_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return cam_vfe_bus_ver3_stop_vfe_out(((hw_priv) as *mut cam_isp_resource_node));
}

// source line 4897
unsafe extern "C" fn cam_vfe_bus_ver3_init_hw(mut hw_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = ((hw_priv) as *mut cam_vfe_bus_ver3_priv);
    if (!(!(bus_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init_hw\0".as_ptr()) as *const u8), (4903 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(bus_priv)).common_data).hw_init {
        return (0 as i32);
    }
    if (((((((*(bus_priv)).common_data).supported_irq) as u64)) & ((16 as u64)))) != 0 {
        ((*(bus_priv)).common_data).buf_done_controller = ((*(bus_priv)).common_data).bus_irq_controller;
    }
    ((*(bus_priv)).common_data).hw_init = ((1 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_init_hw\0".as_ptr()) as *const u8), (4922 as i32), ((b"VFE:%u bus-wr hw-version:0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).hw_version) as isize) as *mut core::ffi::c_void)));
 };
}
 };
    return (0 as i32);
}

// source line 4927
unsafe extern "C" fn cam_vfe_bus_ver3_deinit_hw(mut hw_priv: *mut core::ffi::c_void, mut deinit_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = ((hw_priv) as *mut cam_vfe_bus_ver3_priv);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    if (!(!(bus_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_deinit_hw\0".as_ptr()) as *const u8), (4935 as i32), ((b"Error: Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(bus_priv)).common_data).hw_init)) {
        return (0 as i32);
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
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_vfe_bus_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
            list_add_tail((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_vfe_bus_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut ((*(bus_priv)).common_data).free_payload_list)) as *mut list_head));
        }
    }
    ((*(bus_priv)).common_data).hw_init = ((0 as i32)) != 0;
    spin_unlock_irqrestore((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock), flags);
    return rc;
}

// source line 4955
unsafe extern "C" fn cam_vfe_bus_get_res_for_mid(mut bus_priv: *mut cam_vfe_bus_ver3_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut out_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut cmd_update: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut get_res: *mut cam_isp_hw_get_res_for_mid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_res_for_mid);
    let mut num_mid: u32 = (0 as u32);
    let mut port_mid: [u32; 42] = { let mut __init: [u32; 42] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut pid_found: bool = ((0 as i32)) != 0;
    get_res = (((*(cmd_update)).data) as *mut cam_isp_hw_get_res_for_mid);
    if (!(!(get_res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_get_res_for_mid\0".as_ptr()) as *const u8), (4969 as i32), ((b"invalid get resource for mid paramas\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(bus_priv)).num_out))) { break '__kf_loop_1; }
            out_data = ((((*((*(bus_priv)).vfe_out).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
            if (!(!(out_data).is_null())) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(out_data)).num_mid))) { break '__kf_loop_2; }
                    if (((*((*(out_data)).mid).wrapping_offset((j) as isize))) == ((*(get_res)).mid)) {
                        (*((((&raw mut (port_mid))) as *mut u32)).wrapping_offset(({ let __old = num_mid; let __nv = (__old).wrapping_add(1); num_mid = __nv; __old }) as isize)) = ((i) as u32);
                    }
                }
            }
        }
    }
    if (!((num_mid) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_get_res_for_mid\0".as_ptr()) as *const u8), (4989 as i32), ((b"VFE:%u mid:%d does not match with any out resource\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(get_res)).mid);
 };
        (*(get_res)).out_res_id = (0 as u32);
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_mid))) { break '__kf_loop_3; }
            out_data = ((((*((*(bus_priv)).vfe_out).wrapping_offset(((*((((&raw mut (port_mid))) as *mut u32)).wrapping_offset((i) as isize))) as isize))).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
            (*(get_res)).out_res_id = ((*((*(bus_priv)).vfe_out).wrapping_offset(((*((((&raw mut (port_mid))) as *mut u32)).wrapping_offset((i) as isize))) as isize))).res_id;
            if ((((*(out_data)).pid_mask) & ((((1 as u64)) << (((*(get_res)).pid) as u32))))) != 0 {
                (*(get_res)).out_res_id = ((*((*(bus_priv)).vfe_out).wrapping_offset(((*((((&raw mut (port_mid))) as *mut u32)).wrapping_offset((i) as isize))) as isize))).res_id;
                pid_found = ((1 as i32)) != 0;
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_get_res_for_mid\0".as_ptr()) as *const u8), (5003 as i32), ((b"VFE:%u match mid:%d out_res:0x%x found, is pid found:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(get_res)).mid, ((*((*(bus_priv)).vfe_out).wrapping_offset(((*((((&raw mut (port_mid))) as *mut u32)).wrapping_offset((i) as isize))) as isize))).res_id, ((pid_found) as i32));
 };
                break '__kf_loop_3;
            }
        }
    }
    if (!(pid_found)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_get_res_for_mid\0".as_ptr()) as *const u8), (5010 as i32), ((b"VFE:%u pid:%d not found pid_found:%d mid:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(get_res)).pid, ((pid_found) as i32), (*(get_res)).mid);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5017
unsafe extern "C" fn __cam_vfe_bus_ver3_process_cmd(mut r#priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return cam_vfe_bus_ver3_process_cmd(((r#priv) as *mut cam_isp_resource_node), cmd_type, cmd_args, arg_size);
}

// source line 5023
unsafe extern "C" fn cam_vfe_bus_ver3_get_last_consumed_addr(mut bus_priv: *mut cam_vfe_bus_ver3_priv, mut res_type: u32) -> u32 {
    let mut last_consumed_addr: u32 = (0 as u32);
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver3_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_vfe_out_data);
    let mut wm_rsrc_data: *mut cam_vfe_bus_ver3_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_wm_resource_data);
    let mut res_id: u32 = 0 as u32;
    let mut outmap_index: u32 = (((42 as i32)) as u32);
    res_id = cam_vfe_bus_ver3_get_out_res_id_and_index(bus_priv, res_type, (((&raw mut (outmap_index))) as *mut u32));
    if ((((res_id) >= ((((42 as i32)) as u32)))) || (((outmap_index) >= ((*(bus_priv)).num_out)))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_ver3_get_last_consumed_addr\0".as_ptr()) as *const u8), (5041 as i32), ((b"target does not support req res id :0x%x outtype:%d index:%d\0".as_ptr()) as *const u8), res_type, res_id, outmap_index);
 };
        return (0 as u32);
    }
    rsrc_node = (((((*(bus_priv)).vfe_out).wrapping_offset((outmap_index) as isize))) as *mut cam_isp_resource_node);
    rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_bus_ver3_vfe_out_data);
    wm_rsrc_data = ((((*((*(rsrc_data)).wm_res).wrapping_offset(((0 as i32)) as isize))).res_priv) as *mut cam_vfe_bus_ver3_wm_resource_data);
    last_consumed_addr = cam_io_r_mb(((((*((*(wm_rsrc_data)).common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(wm_rsrc_data)).hw_regs)).addr_status_0) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_get_last_consumed_addr\0".as_ptr()) as *const u8), (5053 as i32), ((b"VFE:%u res_type:0x%x res_id:0x%x last_consumed_addr:0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, res_type, res_id, last_consumed_addr);
 };
}
 };
    return last_consumed_addr;
}

// source line 5058
unsafe extern "C" fn cam_vfe_bus_ver3_read_rst_perf_cntrs(mut bus_priv: *mut cam_vfe_bus_ver3_priv) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut print: bool = ((0 as i32)) != 0;
    let mut val: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut len: u64 = (0 as u64);
    let mut log_buf: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut common_data: *mut cam_vfe_bus_ver3_common_data = (((&raw mut (*(bus_priv)).common_data)) as *mut cam_vfe_bus_ver3_common_data);
    if (!((*(common_data)).perf_cnt_en)) {
        return (0 as i32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_read_rst_perf_cntrs\0".as_ptr()) as *const u8), (5071 as i32), ((b"IFE%u Checking perf count status\0".as_ptr()) as *const u8), (*(common_data)).core_index);
 };
}
 };
    { let __lp = ((&raw mut (*(common_data)).cntr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            status = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).perf_cnt_status) as isize) as *mut core::ffi::c_void));
            if (!((((((status) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0)) {
                continue '__kf_loop_1;
            }
            val = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*((*(common_data)).common_reg)).perf_cnt_reg)) as *mut cam_vfe_bus_perf_cnt_hw_info)).wrapping_offset((i) as isize))).perf_cnt_val) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((*((((&raw mut (*(common_data)).perf_cnt_cfg)) as *mut u32)).wrapping_offset((i) as isize)), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset((((*((((&raw mut (*((*(common_data)).common_reg)).perf_cnt_reg)) as *mut cam_vfe_bus_perf_cnt_hw_info)).wrapping_offset((i) as isize))).perf_cnt_cfg) as isize) as *mut core::ffi::c_void));
            cam_print_to_buffer((((&raw mut (log_buf))) as *mut u8), (((256 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((3 as i32)) as u64), ((b"cnt%d: 0x%x \0".as_ptr()) as *const u8), i, val);
            print = ((1 as i32)) != 0;
        }
    }
    if print {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_ver3_read_rst_perf_cntrs\0".as_ptr()) as *const u8), (5093 as i32), ((b"IFE%u Frame: %u Perf counters %s\0".as_ptr()) as *const u8), (*(common_data)).core_index, (*(common_data)).cntr, (((&raw mut (log_buf))) as *mut u8));
 };
    }
    return (0 as i32);
}

// source line 5098
unsafe extern "C" fn cam_vfe_bus_ver3_process_cmd(mut r#priv: *mut cam_isp_resource_node, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut top_mask_0: u32 = (0 as u32);
    let mut vfe_bus_cap: *mut cam_isp_hw_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_cap);
    let mut done: *mut cam_isp_hw_done_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_done_event_data);
    if (((!(!(r#priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_ver3_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_process_cmd\0".as_ptr()) as *const u8), (5109 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        1 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_update_wm(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_update_hfr(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_get_secure_mode(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_update_stripe_cfg(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
            if ((*(bus_priv)).error_irq_handle) != 0 {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_process_cmd\0".as_ptr()) as *const u8), (5131 as i32), ((b"VFE:%u Mask off bus error irq handler\0".as_ptr()) as *const u8), (*((*(r#priv)).hw_intf)).hw_idx);
 };
}
 };
                rc = cam_irq_controller_unsubscribe_irq(((*(bus_priv)).common_data).bus_irq_controller, (((*(bus_priv)).error_irq_handle) as u32));
                (*(bus_priv)).error_irq_handle = (0 as i32);
            }
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            {
                let mut event_info: *mut cam_isp_hw_event_info = ((cmd_args) as *mut cam_isp_hw_event_info);
                bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
                rc = cam_vfe_bus_ver3_print_dimensions((*(event_info)).res_id, bus_priv);
                break '__kf_sw_1;
            }
        },
        68 => '__kf_sw_1: {
            {
                bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
                rc = cam_vfe_bus_ver3_mini_dump(bus_priv, cmd_args);
                break '__kf_sw_1;
            }
        },
        70 => '__kf_sw_1: {
            {
                bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
                rc = cam_vfe_bus_ver3_user_dump(bus_priv, cmd_args);
                break '__kf_sw_1;
            }
        },
        24 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_update_ubwc_config_v2(cmd_args);
            break '__kf_sw_1;
        },
        79 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_update_ubwc_config_v3(cmd_args);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_update_wm_config(cmd_args);
            break '__kf_sw_1;
        },
        80 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_update_wm_config_v2(cmd_args);
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
            top_mask_0 = cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).top_irq_mask_0) as isize) as *mut core::ffi::c_void));
            { let __old = top_mask_0; let __nv = (__old | ((((((1 as i32)) << (((*(bus_priv)).top_irq_shift) as u32))) as u32))); top_mask_0 = __nv; __nv };
            cam_io_w_mb(top_mask_0, (((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).top_irq_mask_0) as isize) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        38 => '__kf_sw_1: {
            bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
            rc = cam_vfe_bus_get_res_for_mid(bus_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        44 => '__kf_sw_1: {
            bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
            vfe_bus_cap = ((cmd_args) as *mut cam_isp_hw_cap);
            (*(vfe_bus_cap)).max_out_res_type = (*(bus_priv)).max_out_res;
            (*(vfe_bus_cap)).support_consumed_addr = ((*(bus_priv)).common_data).support_consumed_addr;
            ((*(vfe_bus_cap)).skip_regdump_data).skip_regdump = (*((*(bus_priv)).bus_hw_info)).skip_regdump;
            ((*(vfe_bus_cap)).skip_regdump_data).skip_regdump_start_offset = (*((*(bus_priv)).bus_hw_info)).skip_regdump_start_offset;
            ((*(vfe_bus_cap)).skip_regdump_data).skip_regdump_stop_offset = (*((*(bus_priv)).bus_hw_info)).skip_regdump_stop_offset;
            (*(vfe_bus_cap)).num_wr_perf_counters = ((*((*(bus_priv)).bus_hw_info)).common_reg).num_perf_counters;
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        37 => '__kf_sw_1: {
            bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
            done = ((cmd_args) as *mut cam_isp_hw_done_event_data);
            (*(done)).last_consumed_addr = cam_vfe_bus_ver3_get_last_consumed_addr(bus_priv, (*(done)).resource_handle);
            if ((*(done)).last_consumed_addr) != 0 {
                rc = (0 as i32);
            }
            break '__kf_sw_1;
        },
        60 => '__kf_sw_1: {
            {
                let mut i: i32 = 0 as i32;
                let mut debug_cfg: *mut cam_vfe_generic_debug_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_debug_config);
                bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
                debug_cfg = ((cmd_args) as *mut cam_vfe_generic_debug_config);
                ((*(bus_priv)).common_data).disable_mmu_prefetch = (*(debug_cfg)).disable_ife_mmu_prefetch;
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                        (*((((&raw mut ((*(bus_priv)).common_data).perf_cnt_cfg)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(debug_cfg)).vfe_bus_wr_perf_counter_val)) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_process_cmd\0".as_ptr()) as *const u8), (5227 as i32), ((b"IFE: %u bus WR prefetch %s\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (if (((((*(bus_priv)).common_data).disable_mmu_prefetch) as i32)) != 0 { ((b"disabled\0".as_ptr()) as *mut u8) } else { ((b"enabled\0".as_ptr()) as *mut u8) }));
 };
}
 };
                rc = (0 as i32);
            }
            break '__kf_sw_1;
        },
        55 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_config_wm(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        63 => '__kf_sw_1: {
            rc = cam_vfe_bus_update_bw_limiter(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        74 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_mc_ctxt_sel(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        76 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_irq_inject(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        77 => '__kf_sw_1: {
            rc = cam_vfe_bus_ver3_dump_irq_desc(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        83 => '__kf_sw_1: {
            {
                bus_priv = ((r#priv) as *mut cam_vfe_bus_ver3_priv);
                rc = cam_vfe_bus_ver3_read_rst_perf_cntrs(bus_priv);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_ver3_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_process_cmd\0".as_ptr()) as *const u8), (5254 as i32), ((b"VFE:%u Invalid camif process command:%d\0".as_ptr()) as *const u8), (*((*(r#priv)).hw_intf)).hw_idx, cmd_type);
 };
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 5261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_bus_ver3_init(mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut bus_hw_info: *mut core::ffi::c_void, mut vfe_irq_controller: *mut core::ffi::c_void, mut vfe_bus: *mut *mut cam_vfe_bus) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut vfe_bus_local: *mut cam_vfe_bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus);
    let mut ver3_hw_info: *mut cam_vfe_bus_ver3_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_hw_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_end: {
        '__lbl_free_bus_local: {
            '__lbl_free_bus_priv: {
                '__lbl_free_comp_grp: {
                    '__lbl_free_vfe_out: {
                        '__lbl_deinit_comp_grp: {
                            '__lbl_deinit_vfe_out: {
                                rc = (0 as i32);
                                bus_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
                                ver3_hw_info = ((bus_hw_info) as *mut cam_vfe_bus_ver3_hw_info);
                                soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
                                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5274 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
                                if (((((((!(!(soc_info).is_null()))) || ((!(!(hw_intf).is_null()))))) || ((!(!(bus_hw_info).is_null()))))) || ((!(!(vfe_irq_controller).is_null())))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5279 as i32), ((b"Inval_prms soc_info:%pK hw_intf:%pK hw_info%pK\0".as_ptr()) as *const u8), soc_info, hw_intf, bus_hw_info);
 };
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5280 as i32), ((b"controller: %pK\0".as_ptr()) as *const u8), vfe_irq_controller);
 };
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_end;
                                }
                                soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
                                if (!(!(soc_private).is_null())) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5287 as i32), ((b"Invalid soc_private\0".as_ptr()) as *const u8));
 };
                                    rc = ((19 as i32)).wrapping_neg();
                                    break '__lbl_end;
                                }
                                vfe_bus_local = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((128u64), (3264 as u32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5292 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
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
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5294 as i32), ((b"Failed to alloc for vfe_bus\0".as_ptr()) as *const u8));
 };
}
 };
                                    rc = ((12 as i32)).wrapping_neg();
                                    break '__lbl_end;
                                }
                                bus_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((34472u64), (3264 as u32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5300 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((34472u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((34472u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_vfe_bus_ver3_priv);
                                if (!(!(bus_priv).is_null())) {
                                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5302 as i32), ((b"Failed to alloc for vfe_bus_priv\0".as_ptr()) as *const u8));
 };
}
 };
                                    rc = ((12 as i32)).wrapping_neg();
                                    break '__lbl_free_bus_local;
                                }
                                (*(vfe_bus_local)).bus_priv = ((bus_priv) as *mut core::ffi::c_void);
                                (*(bus_priv)).num_client = (*(ver3_hw_info)).num_client;
                                (*(bus_priv)).num_out = (*(ver3_hw_info)).num_out;
                                (*(bus_priv)).num_comp_grp = (*(ver3_hw_info)).num_comp_grp;
                                (*(bus_priv)).top_irq_shift = (*(ver3_hw_info)).top_irq_shift;
                                (*(bus_priv)).max_out_res = (*(ver3_hw_info)).max_out_res;
                                ((*(bus_priv)).common_data).num_sec_out = (0 as u32);
                                ((*(bus_priv)).common_data).secure_mode = (0 as u32);
                                ((*(bus_priv)).common_data).core_index = (*(soc_info)).index;
                                ((*(bus_priv)).common_data).mem_base = (if (((!(!(soc_info).is_null()))) || ((((0 as u32)) >= ((*(soc_info)).num_reg_map)))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base });
                                ((*(bus_priv)).common_data).hw_intf = hw_intf;
                                ((*(bus_priv)).common_data).vfe_irq_controller = vfe_irq_controller;
                                ((*(bus_priv)).common_data).common_reg = (((&raw mut (*(ver3_hw_info)).common_reg)) as *mut cam_vfe_bus_ver3_reg_offset_common);
                                ((*(bus_priv)).common_data).hw_init = ((0 as i32)) != 0;
                                ((*(bus_priv)).common_data).is_lite = (*(soc_private)).is_ife_lite;
                                ((*(bus_priv)).common_data).support_consumed_addr = (*(ver3_hw_info)).support_consumed_addr;
                                ((*(bus_priv)).common_data).support_burst_limit = (*(ver3_hw_info)).support_burst_limit;
                                ((*(bus_priv)).common_data).disable_ubwc_comp = ((0 as i32)) != 0;
                                ((*(bus_priv)).common_data).supported_irq = (*(ver3_hw_info)).supported_irq;
                                ((*(bus_priv)).common_data).comp_config_needed = (*(ver3_hw_info)).comp_cfg_needed;
                                ((*(bus_priv)).common_data).init_irq_subscribed = ((0 as i32)) != 0;
                                ((*(bus_priv)).common_data).disable_mmu_prefetch = ((0 as i32)) != 0;
                                ((*(bus_priv)).common_data).pack_align_shift = (*(ver3_hw_info)).pack_align_shift;
                                ((*(bus_priv)).common_data).max_bw_counter_limit = (*(ver3_hw_info)).max_bw_counter_limit;
                                (*(bus_priv)).num_cons_err = (*(ver3_hw_info)).num_cons_err;
                                (*(bus_priv)).constraint_error_list = (((&raw mut (*(ver3_hw_info)).constraint_error_list)) as *mut cam_vfe_constraint_error_info);
                                ((*(bus_priv)).common_data).soc_info = soc_info;
                                (*(bus_priv)).bus_hw_info = ver3_hw_info;
                                if (((*(bus_priv)).num_out) >= ((((42 as i32)) as u32))) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5346 as i32), ((b"VFE:%u number of vfe out:%d more than max value:%d \0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, (*(bus_priv)).num_out, (42 as i32));
 };
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_free_bus_priv;
                                }
                                (*(bus_priv)).comp_grp = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((152u64)).wrapping_mul((((*(bus_priv)).num_comp_grp) as u64))), (3264 as u32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5352 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((((152u64)).wrapping_mul((((*(bus_priv)).num_comp_grp) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((((152u64)).wrapping_mul((((*(bus_priv)).num_comp_grp) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut cam_isp_resource_node);
                                if (!(!((*(bus_priv)).comp_grp).is_null())) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5355 as i32), ((b"VFE:%u Failed to alloc for bus comp groups\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
                                    rc = ((12 as i32)).wrapping_neg();
                                    break '__lbl_free_bus_priv;
                                }
                                (*(bus_priv)).vfe_out = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((152u64)).wrapping_mul((((*(bus_priv)).num_out) as u64))), (3264 as u32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5361 as i32)) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = __kvmalloc_node_noprof((((152u64)).wrapping_mul((((*(bus_priv)).num_out) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__5 = __kvmalloc_node_noprof((((152u64)).wrapping_mul((((*(bus_priv)).num_out) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__5 } } })) as *mut cam_isp_resource_node);
                                if (!(!((*(bus_priv)).vfe_out).is_null())) {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5364 as i32), ((b"VFE:%u Failed to alloc for bus out res\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
                                    rc = ((12 as i32)).wrapping_neg();
                                    break '__lbl_free_comp_grp;
                                }
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_1: bool = true;
                                    '__kf_loop_1: loop {
                                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((i) < ((7 as i32)))) { break '__kf_loop_1; }
                                        (*((((&raw mut ((*(bus_priv)).common_data).rup_irq_handle)) as *mut i32)).wrapping_offset((i) as isize)) = (0 as i32);
                                    }
                                }
                                {
                                    __mutex_init((((&raw mut ((*(bus_priv)).common_data).bus_mutex)) as *mut mutex), ((b"&bus_priv->common_data.bus_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                }
                                rc = cam_irq_controller_init((((&raw const (drv_name))) as *const u8), ((*(bus_priv)).common_data).mem_base, (((&raw mut ((*(ver3_hw_info)).common_reg).irq_reg_info)) as *mut cam_irq_controller_reg_info), (((&raw mut ((*(bus_priv)).common_data).bus_irq_controller)) as *mut *mut core::ffi::c_void));
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5379 as i32), ((b"VFE:%u Init bus_irq_controller failed\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
                                    break '__lbl_free_vfe_out;
                                }
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_2: bool = true;
                                    '__kf_loop_2: loop {
                                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((((i) as u32)) < ((*(bus_priv)).num_comp_grp))) { break '__kf_loop_2; }
                                        rc = cam_vfe_bus_ver3_init_comp_grp(((i) as u32), soc_info, bus_priv, ((bus_hw_info) as *mut cam_vfe_bus_ver3_hw_info), (((((*(bus_priv)).comp_grp).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                                        if ((rc) < ((0 as i32))) {
                                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5389 as i32), ((b"VFE:%u init comp_grp:%d failed rc:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, rc);
 };
                                            break '__lbl_deinit_comp_grp;
                                        }
                                    }
                                }
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_3: bool = true;
                                    '__kf_loop_3: loop {
                                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((i) < ((42 as i32)))) { break '__kf_loop_3; }
                                        (*((((&raw mut (*(bus_priv)).vfe_out_map_outtype)) as *mut u32)).wrapping_offset((i) as isize)) = (((42 as i32)) as u32);
                                    }
                                }
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_4: bool = true;
                                    '__kf_loop_4: loop {
                                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((((i) as u32)) < ((*(bus_priv)).num_out))) { break '__kf_loop_4; }
                                        rc = cam_vfe_bus_ver3_init_vfe_out_resource(((i) as u32), bus_priv, ((bus_hw_info) as *mut cam_vfe_bus_ver3_hw_info));
                                        if ((rc) < ((0 as i32))) {
                                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5404 as i32), ((b"VFE:%u init out_type:0x%X failed rc:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, rc);
 };
                                            break '__lbl_deinit_vfe_out;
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
                                    let mut __kf_first_5: bool = true;
                                    '__kf_loop_5: loop {
                                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((i) < ((256 as i32)))) { break '__kf_loop_5; }
                                        INIT_LIST_HEAD((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_vfe_bus_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
                                        list_add_tail((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_vfe_bus_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut ((*(bus_priv)).common_data).free_payload_list)) as *mut list_head));
                                    }
                                }
                                ((*(vfe_bus_local)).hw_ops).reserve = Some(cam_vfe_bus_ver3_acquire_vfe_out);
                                ((*(vfe_bus_local)).hw_ops).release = Some(cam_vfe_bus_ver3_release_vfe_out);
                                ((*(vfe_bus_local)).hw_ops).start = Some(cam_vfe_bus_ver3_start_hw);
                                ((*(vfe_bus_local)).hw_ops).stop = Some(cam_vfe_bus_ver3_stop_hw);
                                ((*(vfe_bus_local)).hw_ops).init = Some(cam_vfe_bus_ver3_init_hw);
                                ((*(vfe_bus_local)).hw_ops).deinit = Some(cam_vfe_bus_ver3_deinit_hw);
                                (*(vfe_bus_local)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
                                (*(vfe_bus_local)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
                                ((*(vfe_bus_local)).hw_ops).process_cmd = Some(__cam_vfe_bus_ver3_process_cmd);
                                (*(vfe_bus)) = vfe_bus_local;
                                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver3_init\0".as_ptr()) as *const u8), (5429 as i32), ((b"Exit, VFE:%u\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index);
 };
}
 };
                                return rc;
                            } // label: deinit_vfe_out
                            {
                                { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                                let mut __kf_first_6: bool = true;
                                '__kf_loop_6: loop {
                                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_6; }
                                    cam_vfe_bus_ver3_deinit_vfe_out_resource((((((*(bus_priv)).vfe_out).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                                }
                            }
                        } // label: deinit_comp_grp
                        if ((i) < ((0 as i32))) {
                            i = (((*(bus_priv)).num_comp_grp) as i32);
                        }
                        {
                            { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                            let mut __kf_first_7: bool = true;
                            '__kf_loop_7: loop {
                                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                                if !(((i) >= ((0 as i32)))) { break '__kf_loop_7; }
                                cam_vfe_bus_ver3_deinit_comp_grp((((((*(bus_priv)).comp_grp).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                            }
                        }
                    } // label: free_vfe_out
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(bus_priv)).vfe_out) as *const core::ffi::c_void)); } } else { { kvfree((((*(bus_priv)).vfe_out) as *const core::ffi::c_void)); } });
                } // label: free_comp_grp
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(bus_priv)).comp_grp) as *const core::ffi::c_void)); } } else { { kvfree((((*(bus_priv)).comp_grp) as *const core::ffi::c_void)); } });
            } // label: free_bus_priv
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(vfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(vfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } });
        } // label: free_bus_local
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_bus_local) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_bus_local) as *const core::ffi::c_void)); } });
    } // label: end
    return rc;
    0 as i32
}

// source line 5458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_bus_ver3_deinit(mut vfe_bus: *mut *mut cam_vfe_bus) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut bus_priv: *mut cam_vfe_bus_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
    let mut vfe_bus_local: *mut cam_vfe_bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus);
    let mut flags: u64 = 0 as u64;
    '__lbl_free_bus_local: {
        rc = (0 as i32);
        bus_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver3_priv);
        if (((!(!(vfe_bus).is_null()))) || ((!(!((*(vfe_bus))).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_deinit\0".as_ptr()) as *const u8), (5467 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        vfe_bus_local = (*(vfe_bus));
        bus_priv = (((*(vfe_bus_local)).bus_priv) as *mut cam_vfe_bus_ver3_priv);
        if (!(!(bus_priv).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_deinit\0".as_ptr()) as *const u8), (5474 as i32), ((b"bus_priv is NULL\0".as_ptr()) as *const u8));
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
                if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
                INIT_LIST_HEAD((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_vfe_bus_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
            }
        }
        ((*(bus_priv)).common_data).hw_init = ((0 as i32)) != 0;
        ((*(bus_priv)).common_data).init_irq_subscribed = ((0 as i32)) != 0;
        spin_unlock_irqrestore((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock), flags);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_priv)).num_comp_grp))) { break '__kf_loop_2; }
                rc = cam_vfe_bus_ver3_deinit_comp_grp((((((*(bus_priv)).comp_grp).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_deinit\0".as_ptr()) as *const u8), (5492 as i32), ((b"VFE:%u deinit comp_grp:%d failed rc:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, rc);
 };
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_priv)).num_out))) { break '__kf_loop_3; }
                rc = cam_vfe_bus_ver3_deinit_vfe_out_resource((((((*(bus_priv)).vfe_out).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_deinit\0".as_ptr()) as *const u8), (5501 as i32), ((b"VFE:%u deinit out_type:0x%X failed rc:%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, rc);
 };
                }
            }
        }
        rc = cam_irq_controller_deinit((((&raw mut ((*(bus_priv)).common_data).bus_irq_controller)) as *mut *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver3_deinit\0".as_ptr()) as *const u8), (5510 as i32), ((b"VFE:%u Deinit BUS IRQ Controller failed rc=%d\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, rc);
 };
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(bus_priv)).comp_grp) as *const core::ffi::c_void)); } } else { { kvfree((((*(bus_priv)).comp_grp) as *const core::ffi::c_void)); } });
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(bus_priv)).vfe_out) as *const core::ffi::c_void)); } } else { { kvfree((((*(bus_priv)).vfe_out) as *const core::ffi::c_void)); } });
        mutex_destroy((((&raw mut ((*(bus_priv)).common_data).bus_mutex)) as *mut mutex));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(vfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(vfe_bus_local)).bus_priv) as *const core::ffi::c_void)); } });
    } // label: free_bus_local
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_bus_local) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_bus_local) as *const core::ffi::c_void)); } });
    (*(vfe_bus)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus);
    return rc;
    0 as i32
}

