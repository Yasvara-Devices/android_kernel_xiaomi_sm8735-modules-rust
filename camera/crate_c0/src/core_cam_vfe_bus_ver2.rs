// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_bus_ver2
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_bus/cam_vfe_bus_ver2.c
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
    pub static drv_name: [u8; 8] = [118u8, 102u8, 101u8, 95u8, 98u8, 117u8, 115u8, 0u8];
    pub static mut bus_error_irq_mask: [u32; 3] = unsafe { { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (((30720 as i32)) as u32);
__init[1] = (0 as u32);
__init[2] = (((64 as i32)) as u32);
__init } };
}
use __globals::drv_name;
use __globals::bus_error_irq_mask;

// source line 213
unsafe extern "C" fn cam_vfe_bus_get_evt_payload(mut common_data: *mut cam_vfe_bus_ver2_common_data, mut evt_payload: *mut *mut cam_vfe_bus_irq_evt_payload) -> i32 {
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
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_get_evt_payload\0".as_ptr()) as *const u8), (224 as i32), ((b"VFE:%d Bus uninitialized\0".as_ptr()) as *const u8), (*(common_data)).core_index);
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
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"cam_vfe_bus_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_get_evt_payload\0".as_ptr()) as *const u8), (231 as i32), ((b"No free payload\0".as_ptr()) as *const u8));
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

// source line 246
unsafe extern "C" fn cam_vfe_bus_comp_grp_id_convert(mut comp_grp: u32) -> i32 {
    match ((comp_grp) as i128) {
        1 => '__kf_sw_1: {
            return (0 as i32);
        },
        2 => '__kf_sw_1: {
            return (1 as i32);
        },
        3 => '__kf_sw_1: {
            return (2 as i32);
        },
        4 => '__kf_sw_1: {
            return (3 as i32);
        },
        5 => '__kf_sw_1: {
            return (4 as i32);
        },
        6 => '__kf_sw_1: {
            return (5 as i32);
        },
        _ => '__kf_sw_1: {
            return ((-22i128) as i32);
        },
    }
    0 as i32
}

// source line 268
unsafe extern "C" fn cam_vfe_bus_dual_comp_grp_id_convert(mut comp_grp: u32) -> u32 {
    match ((comp_grp) as i128) {
        0 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 289
unsafe extern "C" fn cam_vfe_bus_put_evt_payload(mut common_data: *mut cam_vfe_bus_ver2_common_data, mut evt_payload: *mut *mut cam_vfe_bus_irq_evt_payload) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (!(!(common_data).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_put_evt_payload\0".as_ptr()) as *const u8), (296 as i32), ((b"Invalid param core_info NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_irq_evt_payload))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_put_evt_payload\0".as_ptr()) as *const u8), (301 as i32), ((b"No payload to put\0".as_ptr()) as *const u8));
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
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_put_evt_payload\0".as_ptr()) as *const u8), (314 as i32), ((b"Done\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 318
unsafe extern "C" fn cam_vfe_bus_ver2_get_intra_client_mask(mut dual_slave_core: u32, mut current_core: u32, mut intra_client_mask: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut camera_hw_version: u32 = (0 as u32);
    let mut version_based_intra_client_mask: u32 = (((1 as i32)) as u32);
    (*(intra_client_mask)) = (0 as u32);
    if ((dual_slave_core) == (current_core)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_get_intra_client_mask\0".as_ptr()) as *const u8), (332 as i32), ((b"Invalid params. Same core as Master and Slave\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_cpas_get_cpas_hw_version((((&raw mut (camera_hw_version))) as *mut u32));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver2_get_intra_client_mask\0".as_ptr()) as *const u8), (338 as i32), ((b"CPAS VERSION %d\0".as_ptr()) as *const u8), camera_hw_version);
 };
}
 };
    match ((camera_hw_version) as i128) {
        1507584 => '__kf_sw_1: {
            version_based_intra_client_mask = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            version_based_intra_client_mask = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    match ((current_core) as i128) {
        0 => '__kf_sw_2: {
            match ((dual_slave_core) as i128) {
                1 | 2 => '__kf_sw_3: {
                    (*(intra_client_mask)) = version_based_intra_client_mask;
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_get_intra_client_mask\0".as_ptr()) as *const u8), (359 as i32), ((b"Invalid value for slave core %u\0".as_ptr()) as *const u8), dual_slave_core);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_3;
                },
            }
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            match ((dual_slave_core) as i128) {
                0 | 2 => '__kf_sw_4: {
                    (*(intra_client_mask)) = version_based_intra_client_mask;
                    break '__kf_sw_4;
                },
                _ => '__kf_sw_4: {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_get_intra_client_mask\0".as_ptr()) as *const u8), (372 as i32), ((b"Invalid value for slave core %u\0".as_ptr()) as *const u8), dual_slave_core);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_4;
                },
            }
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            match ((dual_slave_core) as i128) {
                0 | 1 => '__kf_sw_5: {
                    (*(intra_client_mask)) = version_based_intra_client_mask;
                    break '__kf_sw_5;
                },
                _ => '__kf_sw_5: {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_get_intra_client_mask\0".as_ptr()) as *const u8), (385 as i32), ((b"Invalid value for slave core %u\0".as_ptr()) as *const u8), dual_slave_core);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_5;
                },
            }
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_get_intra_client_mask\0".as_ptr()) as *const u8), (392 as i32), ((b"Invalid value for master core %u\0".as_ptr()) as *const u8), current_core);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_2;
        },
    }
    return rc;
}

// source line 400
unsafe extern "C" fn cam_vfe_bus_can_be_secure(mut out_type: u32) -> bool {
    match ((out_type) as i128) {
        4 | 5 | 6 | 8 | 7 | 0 | 1 | 2 | 19 | 20 | 21 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 433
unsafe extern "C" fn cam_vfe_bus_get_out_res_id(mut res_type: u32) -> u32 {
    match ((res_type) as i128) {
        12288 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        12289 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        12290 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        12292 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        12291 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        12293 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        12310 => '__kf_sw_1: {
            return (((22 as i32)) as u32);
        },
        12294 => '__kf_sw_1: {
            return (0 as u32);
        },
        12295 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        12296 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        12297 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        12298 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        12299 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        12300 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        12301 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        12302 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        12303 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        12304 => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
        12305 => '__kf_sw_1: {
            return (((17 as i32)) as u32);
        },
        12306 => '__kf_sw_1: {
            return (((18 as i32)) as u32);
        },
        12307 => '__kf_sw_1: {
            return (((19 as i32)) as u32);
        },
        12308 => '__kf_sw_1: {
            return (((20 as i32)) as u32);
        },
        12309 => '__kf_sw_1: {
            return (((21 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((23 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 487
unsafe extern "C" fn cam_vfe_bus_get_num_wm(mut res_type: u32, mut format: u32) -> i32 {
    match ((res_type) as i128) {
        0 | 1 | 2 | 3 => '__kf_sw_1: {
            match ((format) as i128) {
                2 | 3 | 4 | 5 | 6 | 7 | 25 | 26 | 27 | 28 | 29 | 30 | 12 | 14 | 49 | 15 | 16 | 17 | 18 | 20 => '__kf_sw_2: {
                    return (1 as i32);
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        4 | 19 => '__kf_sw_1: {
            match ((format) as i128) {
                31 | 32 | 2 | 12 | 33 | 37 | 38 | 39 | 40 | 14 | 49 => '__kf_sw_3: {
                    return (2 as i32);
                },
                _ => '__kf_sw_3: {
                    break '__kf_sw_3;
                },
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            match ((format) as i128) {
                31 | 32 | 12 | 33 | 14 | 49 => '__kf_sw_4: {
                    return (2 as i32);
                },
                45 => '__kf_sw_4: {
                    return (1 as i32);
                },
                _ => '__kf_sw_4: {
                    break '__kf_sw_4;
                },
            }
            break '__kf_sw_1;
        },
        5 | 20 | 6 | 21 => '__kf_sw_1: {
            match ((format) as i128) {
                35 | 36 => '__kf_sw_5: {
                    return (1 as i32);
                },
                _ => '__kf_sw_5: {
                    break '__kf_sw_5;
                },
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            match ((format) as i128) {
                24 | 12 | 14 | 49 | 15 | 16 => '__kf_sw_6: {
                    return (1 as i32);
                },
                _ => '__kf_sw_6: {
                    break '__kf_sw_6;
                },
            }
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            match ((format) as i128) {
                12 | 14 | 49 | 15 | 16 => '__kf_sw_7: {
                    return (1 as i32);
                },
                _ => '__kf_sw_7: {
                    break '__kf_sw_7;
                },
            }
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            match ((format) as i128) {
                13 | 14 | 49 | 15 | 16 | 17 | 19 => '__kf_sw_8: {
                    return (1 as i32);
                },
                _ => '__kf_sw_8: {
                    break '__kf_sw_8;
                },
            }
            break '__kf_sw_1;
        },
        10 | 11 | 12 | 13 | 14 | 15 | 17 => '__kf_sw_1: {
            match ((format) as i128) {
                19 => '__kf_sw_9: {
                    return (1 as i32);
                },
                _ => '__kf_sw_9: {
                    break '__kf_sw_9;
                },
            }
            break '__kf_sw_1;
        },
        16 | 18 => '__kf_sw_1: {
            match ((format) as i128) {
                17 => '__kf_sw_10: {
                    return (1 as i32);
                },
                _ => '__kf_sw_10: {
                    break '__kf_sw_10;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_get_num_wm\0".as_ptr()) as *const u8), (635 as i32), ((b"Unsupported format %u for resource_type %u\0".as_ptr()) as *const u8), format, res_type);
 };
    return ((22 as i32)).wrapping_neg();
}

// source line 640
unsafe extern "C" fn cam_vfe_bus_get_wm_idx(mut vfe_out_res_id: u32, mut plane: u32) -> i32 {
    let mut wm_idx: i32 = ((1 as i32)).wrapping_neg();
    match ((vfe_out_res_id) as i128) {
        0 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_2: {
                    wm_idx = (0 as i32);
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
                    wm_idx = (1 as i32);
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
                    wm_idx = (2 as i32);
                    break '__kf_sw_4;
                },
                _ => '__kf_sw_4: {
                    break '__kf_sw_4;
                },
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_5: {
                    wm_idx = (3 as i32);
                    break '__kf_sw_5;
                },
                _ => '__kf_sw_5: {
                    break '__kf_sw_5;
                },
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_6: {
                    wm_idx = (3 as i32);
                    break '__kf_sw_6;
                },
                1 => '__kf_sw_6: {
                    wm_idx = (4 as i32);
                    break '__kf_sw_6;
                },
                _ => '__kf_sw_6: {
                    break '__kf_sw_6;
                },
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_7: {
                    wm_idx = (5 as i32);
                    break '__kf_sw_7;
                },
                _ => '__kf_sw_7: {
                    break '__kf_sw_7;
                },
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_8: {
                    wm_idx = (6 as i32);
                    break '__kf_sw_8;
                },
                _ => '__kf_sw_8: {
                    break '__kf_sw_8;
                },
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_9: {
                    wm_idx = (7 as i32);
                    break '__kf_sw_9;
                },
                1 => '__kf_sw_9: {
                    wm_idx = (8 as i32);
                    break '__kf_sw_9;
                },
                _ => '__kf_sw_9: {
                    break '__kf_sw_9;
                },
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_10: {
                    wm_idx = (9 as i32);
                    break '__kf_sw_10;
                },
                _ => '__kf_sw_10: {
                    break '__kf_sw_10;
                },
            }
            break '__kf_sw_1;
        },
        9 | 22 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_11: {
                    wm_idx = (10 as i32);
                    break '__kf_sw_11;
                },
                _ => '__kf_sw_11: {
                    break '__kf_sw_11;
                },
            }
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_12: {
                    wm_idx = (11 as i32);
                    break '__kf_sw_12;
                },
                _ => '__kf_sw_12: {
                    break '__kf_sw_12;
                },
            }
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_13: {
                    wm_idx = (12 as i32);
                    break '__kf_sw_13;
                },
                _ => '__kf_sw_13: {
                    break '__kf_sw_13;
                },
            }
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_14: {
                    wm_idx = (13 as i32);
                    break '__kf_sw_14;
                },
                _ => '__kf_sw_14: {
                    break '__kf_sw_14;
                },
            }
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_15: {
                    wm_idx = (14 as i32);
                    break '__kf_sw_15;
                },
                _ => '__kf_sw_15: {
                    break '__kf_sw_15;
                },
            }
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_16: {
                    wm_idx = (15 as i32);
                    break '__kf_sw_16;
                },
                _ => '__kf_sw_16: {
                    break '__kf_sw_16;
                },
            }
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_17: {
                    wm_idx = (16 as i32);
                    break '__kf_sw_17;
                },
                _ => '__kf_sw_17: {
                    break '__kf_sw_17;
                },
            }
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_18: {
                    wm_idx = (17 as i32);
                    break '__kf_sw_18;
                },
                _ => '__kf_sw_18: {
                    break '__kf_sw_18;
                },
            }
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_19: {
                    wm_idx = (18 as i32);
                    break '__kf_sw_19;
                },
                _ => '__kf_sw_19: {
                    break '__kf_sw_19;
                },
            }
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_20: {
                    wm_idx = (19 as i32);
                    break '__kf_sw_20;
                },
                _ => '__kf_sw_20: {
                    break '__kf_sw_20;
                },
            }
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_21: {
                    wm_idx = (20 as i32);
                    break '__kf_sw_21;
                },
                1 => '__kf_sw_21: {
                    wm_idx = (21 as i32);
                    break '__kf_sw_21;
                },
                _ => '__kf_sw_21: {
                    break '__kf_sw_21;
                },
            }
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_22: {
                    wm_idx = (22 as i32);
                    break '__kf_sw_22;
                },
                _ => '__kf_sw_22: {
                    break '__kf_sw_22;
                },
            }
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            match ((plane) as i128) {
                0 => '__kf_sw_23: {
                    wm_idx = (23 as i32);
                    break '__kf_sw_23;
                },
                _ => '__kf_sw_23: {
                    break '__kf_sw_23;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return wm_idx;
}

// source line 864
unsafe extern "C" fn cam_vfe_bus_get_packer_fmt(mut out_fmt: u32, mut wm_index: i32) -> u32 {
    let __kf_sw_s_1: usize = match ((out_fmt) as i128) {
        31 => 0,
        32 => 1,
        37 => 2,
        38 => 3,
        45 => 4,
        17 => 5,
        19 => 6,
        12 => 7,
        14 => 8,
        49 => 9,
        15 => 10,
        16 => 11,
        18 => 12,
        1 => 13,
        2 => 14,
        3 => 15,
        4 => 16,
        5 => 17,
        6 => 18,
        7 => 19,
        13 => 20,
        20 => 21,
        35 => 22,
        36 => 23,
        39 => 24,
        33 => 25,
        24 => 26,
        _ => 27,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            if ((((((wm_index) == ((4 as i32)))) || (((wm_index) == ((6 as i32)))))) || (((wm_index) == ((21 as i32))))) {
                return (((15 as i32)) as u32);
            }
        }
        if __kf_sw_s_1 <= 4 {
            return (((14 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 5 {
            return (((5 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 6 {
            return (((10 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 7 {
            return (((1 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 9 {
            return (((2 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 10 {
            return (((3 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 11 {
            return (((4 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 12 {
            return (((9 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 23 {
            return (0 as u32);
        }
        if __kf_sw_s_1 <= 25 {
            return (((11 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 26 {
            return (((8 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 27 {
            return (((15 as i32)) as u32);
        }
    }
    return (((15 as i32)) as u32);
}

// source line 914
unsafe extern "C" fn cam_vfe_bus_acquire_wm(mut ver2_bus_priv: *mut cam_vfe_bus_ver2_priv, mut out_port_info: *mut cam_isp_out_port_generic_info, mut tasklet: *mut core::ffi::c_void, mut vfe_out_res_id: u32, mut plane: u32, mut wm_res: *mut *mut cam_isp_resource_node, mut client_done_mask: *mut u32, mut is_dual: u32) -> i32 {
    let mut wm_idx: u32 = (0 as u32);
    let mut wm_res_local: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_wm_resource_data);
    (*(wm_res)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    (*(client_done_mask)) = (0 as u32);
    wm_idx = ((cam_vfe_bus_get_wm_idx(vfe_out_res_id, plane)) as u32);
    if ((((wm_idx) < ((0 as u32)))) || (((wm_idx) >= ((*(ver2_bus_priv)).num_client)))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (935 as i32), ((b"Unsupported VFE out %d plane %d\0".as_ptr()) as *const u8), vfe_out_res_id, plane);
 };
        return ((22 as i32)).wrapping_neg();
    }
    wm_res_local = (((((((&raw mut (*(ver2_bus_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((wm_idx) as isize))) as *mut cam_isp_resource_node);
    if (((*(wm_res_local)).res_state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (942 as i32), ((b"WM res not available state:%d\0".as_ptr()) as *const u8), (*(wm_res_local)).res_state);
 };
        return ((114 as i32)).wrapping_neg();
    }
    (*(wm_res_local)).res_state = (((2 as i32)) as u32);
    (*(wm_res_local)).tasklet_info = tasklet;
    rsrc_data = (((*(wm_res_local)).res_priv) as *mut cam_vfe_bus_ver2_wm_resource_data);
    (*(rsrc_data)).format = (*(out_port_info)).format;
    (*(rsrc_data)).pack_fmt = cam_vfe_bus_get_packer_fmt((*(rsrc_data)).format, ((wm_idx) as i32));
    (*(rsrc_data)).width = (*(out_port_info)).width;
    (*(rsrc_data)).height = (*(out_port_info)).height;
    (*(rsrc_data)).acquired_width = (*(out_port_info)).width;
    (*(rsrc_data)).acquired_height = (*(out_port_info)).height;
    (*(rsrc_data)).is_dual = is_dual;
    (*(rsrc_data)).offset = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (961 as i32), ((b"WM %d width %d height %d\0".as_ptr()) as *const u8), (*(rsrc_data)).index, (*(rsrc_data)).width, (*(rsrc_data)).height);
 };
}
 };
    if (((*(rsrc_data)).index) < ((((3 as i32)) as u32))) {
        match (((*(rsrc_data)).format) as i128) {
            1 | 2 | 3 | 4 | 5 | 6 | 7 | 20 => '__kf_sw_1: {
                (*(rsrc_data)).width = (((65281 as i32)) as u32);
                (*(rsrc_data)).height = (0 as u32);
                (*(rsrc_data)).stride = (((65281 as i32)) as u32);
                (*(rsrc_data)).pack_fmt = (0 as u32);
                (*(rsrc_data)).en_cfg = (((3 as i32)) as u32);
                break '__kf_sw_1;
            },
            12 => '__kf_sw_1: {
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                (*(rsrc_data)).pack_fmt = (((1 as i32)) as u32);
                (*(rsrc_data)).width = (((*(rsrc_data)).width).wrapping_mul((((2 as i32)) as u32)));
                (*(rsrc_data)).stride = (*(rsrc_data)).width;
                break '__kf_sw_1;
            },
            14 | 49 | 15 | 16 | 17 | 18 => '__kf_sw_1: {
                (*(rsrc_data)).width = (((65281 as i32)) as u32);
                (*(rsrc_data)).height = (0 as u32);
                (*(rsrc_data)).stride = (((65281 as i32)) as u32);
                (*(rsrc_data)).pack_fmt = (0 as u32);
                (*(rsrc_data)).en_cfg = (((3 as i32)) as u32);
                break '__kf_sw_1;
            },
            19 => '__kf_sw_1: {
                (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                (*(rsrc_data)).pack_fmt = (((10 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (1004 as i32), ((b"Unsupported RDI format %d\0".as_ptr()) as *const u8), (*(rsrc_data)).format);
 };
                return ((22 as i32)).wrapping_neg();
            },
        }
    } else {
        if (((((((((((*(rsrc_data)).index) < ((((5 as i32)) as u32)))) || ((((*(rsrc_data)).index) == ((((7 as i32)) as u32)))))) || ((((*(rsrc_data)).index) == ((((8 as i32)) as u32)))))) || ((((*(rsrc_data)).index) == ((((20 as i32)) as u32)))))) || ((((*(rsrc_data)).index) == ((((21 as i32)) as u32))))) {
            let __kf_sw_s_2: usize = match (((*(rsrc_data)).format) as i128) {
                38 => 0,
                37 => 1,
                31 => 2,
                32 => 3,
                45 => 4,
                39 => 5,
                33 => 6,
                49 => 7,
                14 => 8,
                _ => 9,
            };
            '__kf_sw_2: {
                if __kf_sw_s_2 <= 0 {
                    (*(rsrc_data)).en_ubwc = (((1 as i32)) as u32);
                    (*(rsrc_data)).width = (({ let __a: u32 = (((((*(rsrc_data)).width).wrapping_add((((64 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((64 as i32)) as u32)));
                    match ((plane) as i128) {
                        1 => '__kf_sw_3: {
                            { let __lp = ((&raw mut (*(rsrc_data)).height)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
                            break '__kf_sw_3;
                        },
                        0 => '__kf_sw_3: {
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (1025 as i32), ((b"Invalid plane %d\0".as_ptr()) as *const u8), plane);
 };
                            return ((22 as i32)).wrapping_neg();
                        },
                    }
                    break '__kf_sw_2;
                }
                if __kf_sw_s_2 <= 1 {
                    (*(rsrc_data)).en_ubwc = (((1 as i32)) as u32);
                }
                if __kf_sw_s_2 <= 4 {
                    match ((plane) as i128) {
                        1 => '__kf_sw_4: {
                            { let __lp = ((&raw mut (*(rsrc_data)).height)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
                            break '__kf_sw_4;
                        },
                        0 => '__kf_sw_4: {
                            break '__kf_sw_4;
                        },
                        _ => '__kf_sw_4: {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (1043 as i32), ((b"Invalid plane %d\0".as_ptr()) as *const u8), plane);
 };
                            return ((22 as i32)).wrapping_neg();
                        },
                    }
                    break '__kf_sw_2;
                }
                if __kf_sw_s_2 <= 5 {
                    (*(rsrc_data)).en_ubwc = (((1 as i32)) as u32);
                    (*(rsrc_data)).width = { let __a: u32 = (((({ let __a: u32 = (((((*(rsrc_data)).width).wrapping_add((((48 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((48 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((48 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    match ((plane) as i128) {
                        1 => '__kf_sw_5: {
                            { let __lp = ((&raw mut (*(rsrc_data)).height)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
                            break '__kf_sw_5;
                        },
                        0 => '__kf_sw_5: {
                            break '__kf_sw_5;
                        },
                        _ => '__kf_sw_5: {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (1058 as i32), ((b"Invalid plane %d\0".as_ptr()) as *const u8), plane);
 };
                            return ((22 as i32)).wrapping_neg();
                        },
                    }
                    break '__kf_sw_2;
                }
                if __kf_sw_s_2 <= 6 {
                    (*(rsrc_data)).width = { let __a: u32 = (((({ let __a: u32 = (((((*(rsrc_data)).width).wrapping_add((((3 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    match ((plane) as i128) {
                        1 => '__kf_sw_6: {
                            { let __lp = ((&raw mut (*(rsrc_data)).height)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
                            break '__kf_sw_6;
                        },
                        0 => '__kf_sw_6: {
                            break '__kf_sw_6;
                        },
                        _ => '__kf_sw_6: {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (1072 as i32), ((b"Invalid plane %d\0".as_ptr()) as *const u8), plane);
 };
                            return ((22 as i32)).wrapping_neg();
                        },
                    }
                    break '__kf_sw_2;
                }
                if __kf_sw_s_2 <= 7 {
                    { let __lp = ((&raw mut (*(rsrc_data)).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
                    match ((plane) as i128) {
                        1 => '__kf_sw_7: {
                            { let __lp = ((&raw mut (*(rsrc_data)).height)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
                            break '__kf_sw_7;
                        },
                        0 => '__kf_sw_7: {
                            break '__kf_sw_7;
                        },
                        _ => '__kf_sw_7: {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (1085 as i32), ((b"Invalid plane %d\0".as_ptr()) as *const u8), plane);
 };
                            return ((22 as i32)).wrapping_neg();
                        },
                    }
                    { let __lp = ((&raw mut (*(rsrc_data)).width)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((2 as i32)) as u32)); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                }
                if __kf_sw_s_2 <= 8 {
                    match ((plane) as i128) {
                        1 => '__kf_sw_8: {
                            { let __lp = ((&raw mut (*(rsrc_data)).height)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
                            break '__kf_sw_8;
                        },
                        0 => '__kf_sw_8: {
                            break '__kf_sw_8;
                        },
                        _ => '__kf_sw_8: {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (1098 as i32), ((b"Invalid plane %d\0".as_ptr()) as *const u8), plane);
 };
                            return ((22 as i32)).wrapping_neg();
                        },
                    }
                    { let __lp = ((&raw mut (*(rsrc_data)).width)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((2 as i32)) as u32)); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                }
                if __kf_sw_s_2 <= 9 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (1105 as i32), ((b"Invalid format %d\0".as_ptr()) as *const u8), (*(rsrc_data)).format);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
        } else {
            if (((((*(rsrc_data)).index) >= ((((11 as i32)) as u32)))) && ((((*(rsrc_data)).index) < ((((20 as i32)) as u32))))) {
                (*(rsrc_data)).width = (0 as u32);
                (*(rsrc_data)).height = (0 as u32);
                (*(rsrc_data)).stride = (((1 as i32)) as u32);
                (*(rsrc_data)).en_cfg = (((3 as i32)) as u32);
            } else {
                if (((*(rsrc_data)).index) == ((((10 as i32)) as u32))) {
                    (*(rsrc_data)).width = (0 as u32);
                    (*(rsrc_data)).height = (0 as u32);
                    (*(rsrc_data)).stride = (((1 as i32)) as u32);
                    (*(rsrc_data)).en_cfg = (((3 as i32)) as u32);
                    if ((vfe_out_res_id) == ((((9 as i32)) as u32))) {
                        { let __lp = ((&raw mut (*(rsrc_data)).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
                    }
                } else {
                    if (((*(rsrc_data)).index) == ((((9 as i32)) as u32))) {
                        (*(rsrc_data)).width = (((*(rsrc_data)).width).wrapping_mul((((2 as i32)) as u32)));
                        (*(rsrc_data)).stride = (*(rsrc_data)).width;
                        (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                        { let __lp = ((&raw mut (*(rsrc_data)).pack_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
                    } else {
                        let mut align_width: u32 = 0 as u32;
                        (*(rsrc_data)).width = (((*(rsrc_data)).width).wrapping_mul((((4 as i32)) as u32)));
                        (*(rsrc_data)).height = { let __a: u32 = (*(rsrc_data)).height; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                        (*(rsrc_data)).en_cfg = (((1 as i32)) as u32);
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (1138 as i32), ((b"before width %d\0".as_ptr()) as *const u8), (*(rsrc_data)).width);
 };
}
 };
                        align_width = (({ let __a: u32 = (((((*(rsrc_data)).width).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)));
                        if ((align_width) != ((*(rsrc_data)).width)) {
                            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (1143 as i32), ((b"Override width %u with expected %u\0".as_ptr()) as *const u8), (*(rsrc_data)).width, align_width);
 };
                            (*(rsrc_data)).width = align_width;
                        }
                    }
                }
            }
        }
    }
    (*(client_done_mask)) = (((((1 as i32)) << ((wm_idx) as u32))) as u32);
    (*(wm_res)) = wm_res_local;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_acquire_wm\0".as_ptr()) as *const u8), (1152 as i32), ((b"WM %d: processed width %d, processed  height %d\0".as_ptr()) as *const u8), (*(rsrc_data)).index, (*(rsrc_data)).width, (*(rsrc_data)).height);
 };
}
 };
    return (0 as i32);
}

// source line 1156
unsafe extern "C" fn cam_vfe_bus_release_wm(mut bus_priv: *mut core::ffi::c_void, mut wm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver2_wm_resource_data = (((*(wm_res)).res_priv) as *mut cam_vfe_bus_ver2_wm_resource_data);
    (*(rsrc_data)).offset = (0 as u32);
    (*(rsrc_data)).width = (0 as u32);
    (*(rsrc_data)).height = (0 as u32);
    (*(rsrc_data)).stride = (0 as u32);
    (*(rsrc_data)).format = (0 as u32);
    (*(rsrc_data)).pack_fmt = (0 as u32);
    (*(rsrc_data)).burst_len = (0 as u32);
    (*(rsrc_data)).irq_subsample_period = (0 as u32);
    (*(rsrc_data)).irq_subsample_pattern = (0 as u32);
    (*(rsrc_data)).framedrop_period = (0 as u32);
    (*(rsrc_data)).framedrop_pattern = (0 as u32);
    (*(rsrc_data)).packer_cfg = (0 as u32);
    (*(rsrc_data)).en_ubwc = (0 as u32);
    (*(rsrc_data)).tile_cfg = (0 as u32);
    (*(rsrc_data)).h_init = (0 as u32);
    (*(rsrc_data)).v_init = (0 as u32);
    (*(rsrc_data)).ubwc_meta_stride = (0 as u32);
    (*(rsrc_data)).ubwc_mode_cfg_0 = (0 as u32);
    (*(rsrc_data)).ubwc_mode_cfg_1 = (0 as u32);
    (*(rsrc_data)).ubwc_meta_offset = (0 as u32);
    (*(rsrc_data)).init_cfg_done = ((0 as i32)) != 0;
    (*(rsrc_data)).hfr_cfg_done = ((0 as i32)) != 0;
    (*(rsrc_data)).en_cfg = (0 as u32);
    (*(rsrc_data)).is_dual = (0 as u32);
    (*(rsrc_data)).ubwc_lossy_threshold_0 = (0 as u32);
    (*(rsrc_data)).ubwc_lossy_threshold_1 = (0 as u32);
    (*(rsrc_data)).ubwc_bandwidth_limit = (0 as u32);
    (*(wm_res)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(wm_res)).res_state = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 1196
unsafe extern "C" fn cam_vfe_bus_start_wm(mut wm_res: *mut cam_isp_resource_node, mut bus_irq_reg_mask: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut val: i32 = (0 as i32);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_wm_resource_data = (((*(wm_res)).res_priv) as *mut cam_vfe_bus_ver2_wm_resource_data);
    let mut common_data: *mut cam_vfe_bus_ver2_common_data = (*(rsrc_data)).common_data;
    let mut camera_hw_version: u32 = 0 as u32;
    let mut disable_ubwc_comp: u32 = (((*((*(rsrc_data)).common_data)).disable_ubwc_comp) as u32);
    cam_io_w((((15 as i32)) as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).burst_limit) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*(rsrc_data)).width, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).buffer_width_cfg) as isize) as *mut core::ffi::c_void));
    cam_io_w((*(rsrc_data)).height, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).buffer_height_cfg) as isize) as *mut core::ffi::c_void));
    cam_io_w((*(rsrc_data)).pack_fmt, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).packer_cfg) as isize) as *mut core::ffi::c_void));
    if (((*(rsrc_data)).index) < ((((3 as i32)) as u32))) {
        cam_io_w_mb((*(rsrc_data)).stride, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).stride) as isize) as *mut core::ffi::c_void));
    }
    (*(bus_irq_reg_mask).wrapping_offset(((1 as i32)) as isize)) = (((((1 as i32)) << (((*(rsrc_data)).index) as u32))) as u32);
    if ((*(rsrc_data)).en_ubwc) != 0 {
        rc = cam_cpas_get_cpas_hw_version((((&raw mut (camera_hw_version))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_start_wm\0".as_ptr()) as *const u8), (1228 as i32), ((b"failed to get HW version rc=%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        if ((((((camera_hw_version) > ((0 as u32)))) && (((camera_hw_version) < ((((1528064 as i32)) as u32)))))) && (((camera_hw_version) != ((((1462528 as i32)) as u32))))) {
            let mut ubwc_regs: *mut cam_vfe_bus_ver2_reg_offset_ubwc_client = (((*((*(rsrc_data)).hw_regs)).ubwc_regs) as *mut cam_vfe_bus_ver2_reg_offset_ubwc_client);
            if (!(!(ubwc_regs).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_start_wm\0".as_ptr()) as *const u8), (1242 as i32), ((b"ubwc_regs is NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            val = ((cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*(ubwc_regs)).mode_cfg_0) as isize) as *mut core::ffi::c_void))) as i32);
            { let __old = val; let __nv = (__old | ((1 as i32))); val = __nv; __nv };
            if (disable_ubwc_comp) != 0 {
                { let __old = val; let __nv = (__old & ((((!((*(ubwc_regs)).ubwc_comp_en_bit))) as i32))); val = __nv; __nv };
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_wm\0".as_ptr()) as *const u8), (1252 as i32), ((b"Force disable UBWC compression, ubwc_mode_cfg: 0x%x\0".as_ptr()) as *const u8), val);
 };
}
 };
            }
            cam_io_w_mb(((val) as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*(ubwc_regs)).mode_cfg_0) as isize) as *mut core::ffi::c_void));
        } else {
            if ((((((((((camera_hw_version) == ((((1528064 as i32)) as u32)))) || (((camera_hw_version) == ((((1528065 as i32)) as u32)))))) || (((camera_hw_version) == ((((1528096 as i32)) as u32)))))) || (((camera_hw_version) == ((((1528112 as i32)) as u32)))))) || (((camera_hw_version) == ((((1462528 as i32)) as u32))))) {
                let mut ubwc_regs: *mut cam_vfe_bus_ver2_reg_offset_ubwc_3_client = (((*((*(rsrc_data)).hw_regs)).ubwc_regs) as *mut cam_vfe_bus_ver2_reg_offset_ubwc_3_client);
                if (!(!(ubwc_regs).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_start_wm\0".as_ptr()) as *const u8), (1269 as i32), ((b"ubwc_regs is NULL\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                val = ((cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*(ubwc_regs)).mode_cfg_0) as isize) as *mut core::ffi::c_void))) as i32);
                { let __old = val; let __nv = (__old | ((1 as i32))); val = __nv; __nv };
                if (disable_ubwc_comp) != 0 {
                    { let __old = val; let __nv = (__old & ((((!((*(ubwc_regs)).ubwc_comp_en_bit))) as i32))); val = __nv; __nv };
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_wm\0".as_ptr()) as *const u8), (1279 as i32), ((b"Force disable UBWC compression, ubwc_mode_cfg: 0x%x\0".as_ptr()) as *const u8), val);
 };
}
 };
                }
                cam_io_w_mb(((val) as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*(ubwc_regs)).mode_cfg_0) as isize) as *mut core::ffi::c_void));
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_start_wm\0".as_ptr()) as *const u8), (1285 as i32), ((b"Invalid HW version: %d\0".as_ptr()) as *const u8), camera_hw_version);
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_wm\0".as_ptr()) as *const u8), (1294 as i32), ((b"WM res %d width = %d, height = %d\0".as_ptr()) as *const u8), (*(rsrc_data)).index, (*(rsrc_data)).width, (*(rsrc_data)).height);
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_wm\0".as_ptr()) as *const u8), (1296 as i32), ((b"WM res %d pk_fmt = %d\0".as_ptr()) as *const u8), (*(rsrc_data)).index, (((*(rsrc_data)).pack_fmt) & ((((15 as i32)) as u32))));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_wm\0".as_ptr()) as *const u8), (1298 as i32), ((b"WM res %d stride = %d, burst len = %d\0".as_ptr()) as *const u8), (*(rsrc_data)).index, (*(rsrc_data)).stride, (15 as i32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_wm\0".as_ptr()) as *const u8), (1301 as i32), ((b"enable WM res %d offset 0x%x val 0x%x\0".as_ptr()) as *const u8), (*(rsrc_data)).index, (*((*(rsrc_data)).hw_regs)).cfg, (*(rsrc_data)).en_cfg);
 };
}
 };
    (*(wm_res)).res_state = (((4 as i32)) as u32);
    return rc;
}

// source line 1308
unsafe extern "C" fn cam_vfe_bus_stop_wm(mut wm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_wm_resource_data = (((*(wm_res)).res_priv) as *mut cam_vfe_bus_ver2_wm_resource_data);
    let mut common_data: *mut cam_vfe_bus_ver2_common_data = (*(rsrc_data)).common_data;
    cam_io_w_mb((0 as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).cfg) as isize) as *mut core::ffi::c_void));
    (*(wm_res)).res_state = (((2 as i32)) as u32);
    (*(rsrc_data)).init_cfg_done = ((0 as i32)) != 0;
    (*(rsrc_data)).hfr_cfg_done = ((0 as i32)) != 0;
    return rc;
}

// source line 1329
unsafe extern "C" fn cam_vfe_bus_handle_wm_done_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 1335
unsafe extern "C" fn cam_vfe_bus_handle_wm_done_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = ((-1i128) as i32);
    let mut wm_res: *mut cam_isp_resource_node = ((handler_priv) as *mut cam_isp_resource_node);
    let mut evt_payload: *mut cam_vfe_bus_irq_evt_payload = ((evt_payload_priv) as *mut cam_vfe_bus_irq_evt_payload);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_wm_resource_data = (((if ((wm_res) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { (*(wm_res)).res_priv })) as *mut cam_vfe_bus_ver2_wm_resource_data);
    let mut cam_ife_irq_regs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut status_reg: u32 = 0 as u32;
    if (((((!(!(evt_payload).is_null()))) || ((!(!(wm_res).is_null()))))) || ((!(!(rsrc_data).is_null())))) {
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_wm_done_bottom_half\0".as_ptr()) as *const u8), (1350 as i32), ((b"addr of evt_payload = %llx core index:0x%x\0".as_ptr()) as *const u8), ((evt_payload) as u64), (*(evt_payload)).core_index);
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_wm_done_bottom_half\0".as_ptr()) as *const u8), (1351 as i32), ((b"bus_irq_status_0: = %x\0".as_ptr()) as *const u8), (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_wm_done_bottom_half\0".as_ptr()) as *const u8), (1352 as i32), ((b"bus_irq_status_1: = %x\0".as_ptr()) as *const u8), (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_wm_done_bottom_half\0".as_ptr()) as *const u8), (1353 as i32), ((b"bus_irq_status_2: = %x\0".as_ptr()) as *const u8), (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_wm_done_bottom_half\0".as_ptr()) as *const u8), (1354 as i32), ((b"bus_irq_comp_err: = %x\0".as_ptr()) as *const u8), (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_wm_done_bottom_half\0".as_ptr()) as *const u8), (1356 as i32), ((b"bus_irq_comp_owrt: = %x\0".as_ptr()) as *const u8), (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_wm_done_bottom_half\0".as_ptr()) as *const u8), (1358 as i32), ((b"bus_irq_dual_comp_err: = %x\0".as_ptr()) as *const u8), (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_wm_done_bottom_half\0".as_ptr()) as *const u8), (1360 as i32), ((b"bus_irq_dual_comp_owrt: = %x\0".as_ptr()) as *const u8), (*((((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32)).wrapping_offset(((6 as i32)) as isize)));
 };
}
 };
    cam_ife_irq_regs = (((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32);
    status_reg = (*(cam_ife_irq_regs).wrapping_offset(((1 as i32)) as isize));
    if (((((status_reg) as u64)) & ((((1 as u64)) << (((*(rsrc_data)).index) as u32))))) != 0 {
        { let __lp = (((cam_ife_irq_regs).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << (((*(rsrc_data)).index) as u32))))) as u32))); *__lp = __nv; __nv };
        rc = (0 as i32);
        (*(evt_payload)).evt_id = (((5 as i32)) as u32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_wm_done_bottom_half\0".as_ptr()) as *const u8), (1372 as i32), ((b"status_reg %x rc %d wm_idx %d\0".as_ptr()) as *const u8), status_reg, rc, (*(rsrc_data)).index);
 };
}
 };
    return rc;
}

// source line 1378
unsafe extern "C" fn cam_vfe_bus_err_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut evt_payload: *mut cam_vfe_bus_irq_evt_payload = ((evt_payload_priv) as *mut cam_vfe_bus_irq_evt_payload);
    let mut bus_priv: *mut cam_vfe_bus_ver2_priv = ((handler_priv) as *mut cam_vfe_bus_ver2_priv);
    let mut common_data: *mut cam_vfe_bus_ver2_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_common_data);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
    let mut val: u32 = (0 as u32);
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    evt_payload = ((evt_payload_priv) as *mut cam_vfe_bus_irq_evt_payload);
    common_data = (((&raw mut (*(bus_priv)).common_data)) as *mut cam_vfe_bus_ver2_common_data);
    val = (*(evt_payload)).debug_status_0;
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1395 as i32), ((b"Bus Violation: debug_status_0 = 0x%x\0".as_ptr()) as *const u8), val);
 };
    if (((val) & ((((1 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1398 as i32), ((b"RDI 0 violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((2 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1401 as i32), ((b"RDI 1 violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1404 as i32), ((b"RDI 2 violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((8 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1407 as i32), ((b"VID Y 1:1 UBWC violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((16 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1410 as i32), ((b"VID C 1:1 UBWC violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((32 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1413 as i32), ((b"VID YC 4:1 violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((64 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1416 as i32), ((b"VID YC 16:1 violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((128 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1419 as i32), ((b"FD Y violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((256 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1422 as i32), ((b"FD C violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((512 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1425 as i32), ((b"RAW DUMP violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((1024 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1428 as i32), ((b"PDAF violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((2048 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1431 as i32), ((b"STATs HDR BE violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((4096 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1434 as i32), ((b"STATs HDR BHIST violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((8192 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1437 as i32), ((b"STATs TINTLESS BG violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((16384 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1440 as i32), ((b"STATs BF violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((32768 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1443 as i32), ((b"STATs AWB BG UBWC violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((65536 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1446 as i32), ((b"STATs BHIST violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((131072 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1449 as i32), ((b"STATs RS violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((262144 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1452 as i32), ((b"STATs CS violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((524288 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1455 as i32), ((b"STATs IHIST violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((1048576 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1458 as i32), ((b"DISP Y 1:1 UBWC violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((2097152 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1461 as i32), ((b"DISP C 1:1 UBWC violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((4194304 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1464 as i32), ((b"DISP YC 4:1 violation\0".as_ptr()) as *const u8));
 };
    }
    if (((val) & ((((8388608 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_err_bottom_half\0".as_ptr()) as *const u8), (1467 as i32), ((b"DISP YC 16:1 violation\0".as_ptr()) as *const u8));
 };
    }
    cam_vfe_bus_put_evt_payload(common_data, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_bus_irq_evt_payload));
    (evt_info).hw_type = (((2 as i32)) as u32);
    (evt_info).hw_idx = (*(common_data)).core_index;
    (evt_info).res_type = (((6 as i32)) as u32);
    (evt_info).res_id = (((23 as i32)) as u32);
    (err_evt_info).err_type = (((3 as i32)) as u32);
    (evt_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
    if ((*(common_data)).event_cb).is_some() {
        (((*(common_data)).event_cb).unwrap_unchecked())((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 1486
unsafe extern "C" fn cam_vfe_bus_init_wm_resource(mut index: u32, mut ver2_bus_priv: *mut cam_vfe_bus_ver2_priv, mut ver2_hw_info: *mut cam_vfe_bus_ver2_hw_info, mut wm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver2_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_wm_resource_data);
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((144u64), (3264 as u32), ((b"cam_vfe_bus_init_wm_resource\0".as_ptr()) as *const u8), (1494 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((144u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((144u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_bus_ver2_wm_resource_data);
    if (!(!(rsrc_data).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_init_wm_resource\0".as_ptr()) as *const u8), (1496 as i32), ((b"Failed to alloc for WM res priv\0".as_ptr()) as *const u8));
 };
}
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(wm_res)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(rsrc_data)).index = index;
    (*(rsrc_data)).hw_regs = (((((((&raw mut (*(ver2_hw_info)).bus_client_reg)) as *mut cam_vfe_bus_ver2_reg_offset_bus_client)).wrapping_offset((index) as isize))) as *mut cam_vfe_bus_ver2_reg_offset_bus_client);
    (*(rsrc_data)).common_data = (((&raw mut (*(ver2_bus_priv)).common_data)) as *mut cam_vfe_bus_ver2_common_data);
    (*(wm_res)).res_state = (((1 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(wm_res)).list)) as *mut list_head));
    (*(wm_res)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(wm_res)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(wm_res)).top_half_handler = Some(cam_vfe_bus_handle_wm_done_top_half);
    (*(wm_res)).bottom_half_handler = Some(cam_vfe_bus_handle_wm_done_bottom_half);
    (*(wm_res)).hw_intf = ((*(ver2_bus_priv)).common_data).hw_intf;
    return (0 as i32);
}

// source line 1517
unsafe extern "C" fn cam_vfe_bus_deinit_wm_resource(mut wm_res: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver2_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_wm_resource_data);
    (*(wm_res)).res_state = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(wm_res)).list)) as *mut list_head));
    (*(wm_res)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(wm_res)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(wm_res)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(wm_res)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(wm_res)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    rsrc_data = (((*(wm_res)).res_priv) as *mut cam_vfe_bus_ver2_wm_resource_data);
    (*(wm_res)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(rsrc_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 1540
unsafe extern "C" fn cam_vfe_bus_add_wm_to_comp_grp(mut comp_grp: *mut cam_isp_resource_node, mut composite_mask: u32) {
    let mut rsrc_data: *mut cam_vfe_bus_ver2_comp_grp_data = (((*(comp_grp)).res_priv) as *mut cam_vfe_bus_ver2_comp_grp_data);
    { let __lp = ((&raw mut (*(rsrc_data)).composite_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (composite_mask)); *__lp = __nv; __nv };
}

// source line 1549
unsafe extern "C" fn cam_vfe_bus_match_comp_grp(mut ver2_bus_priv: *mut cam_vfe_bus_ver2_priv, mut comp_grp: *mut *mut cam_isp_resource_node, mut comp_grp_local_idx: u32, mut unique_id: u32) {
    let mut rsrc_data: *mut cam_vfe_bus_ver2_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_comp_grp_data);
    let mut comp_grp_local: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    {
        comp_grp_local = { {
}
((((((((*((((&raw mut (*(ver2_bus_priv)).used_comp_grp)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_resource_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_isp_resource_node = { {
}
(((((((((*(comp_grp_local)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_resource_node) }; comp_grp_local = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(comp_grp_local)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ver2_bus_priv)).used_comp_grp)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            rsrc_data = (((*(comp_grp_local)).res_priv) as *mut cam_vfe_bus_ver2_comp_grp_data);
            if (((((*(rsrc_data)).comp_grp_local_idx) == (comp_grp_local_idx))) && ((((*(rsrc_data)).unique_id) == (unique_id)))) {
                (*(comp_grp)) = comp_grp_local;
                return;
            }
        }
    }
    (*(comp_grp)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
}

// source line 1572
unsafe extern "C" fn cam_vfe_bus_get_free_dual_comp_grp(mut ver2_bus_priv: *mut cam_vfe_bus_ver2_priv, mut comp_grp: *mut *mut cam_isp_resource_node, mut comp_grp_local_idx: u32) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver2_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_comp_grp_data);
    let mut dual_comp_grp_local: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut dual_comp_grp_local_temp: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut dual_comp_grp_idx: i32 = (0 as i32);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    dual_comp_grp_idx = ((cam_vfe_bus_dual_comp_grp_id_convert(comp_grp_local_idx)) as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_get_free_dual_comp_grp\0".as_ptr()) as *const u8), (1585 as i32), ((b"dual_comp_grp_idx :%d\0".as_ptr()) as *const u8), dual_comp_grp_idx);
 };
}
 };
    {
        { { let __v: *mut cam_isp_resource_node = { {
}
((((((((*((((&raw mut (*(ver2_bus_priv)).free_dual_comp_grp)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_resource_node) }; dual_comp_grp_local = __v; __v }; { let __v: *mut cam_isp_resource_node = { {
}
(((((((((*(dual_comp_grp_local)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_resource_node) }; dual_comp_grp_local_temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_isp_resource_node = dual_comp_grp_local_temp; dual_comp_grp_local = __v; __v }; { let __v: *mut cam_isp_resource_node = { {
}
(((((((((*(dual_comp_grp_local_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_resource_node) }; dual_comp_grp_local_temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(dual_comp_grp_local)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ver2_bus_priv)).free_dual_comp_grp)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            rsrc_data = (((*(dual_comp_grp_local)).res_priv) as *mut cam_vfe_bus_ver2_comp_grp_data);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_get_free_dual_comp_grp\0".as_ptr()) as *const u8), (1591 as i32), ((b"current grp type : %d expected :%d\0".as_ptr()) as *const u8), (*(rsrc_data)).comp_grp_type, dual_comp_grp_idx);
 };
}
 };
            if ((((dual_comp_grp_idx) as u32)) != ((*(rsrc_data)).comp_grp_type)) {
                continue '__kf_loop_1;
            } else {
                list_del_init((((&raw mut (*(dual_comp_grp_local)).list)) as *mut list_head));
                (*(comp_grp)) = dual_comp_grp_local;
                return (0 as i32);
            }
        }
    }
    return rc;
}

// source line 1604
unsafe extern "C" fn cam_vfe_bus_acquire_comp_grp(mut ver2_bus_priv: *mut cam_vfe_bus_ver2_priv, mut out_port_info: *mut cam_isp_out_port_generic_info, mut tasklet: *mut core::ffi::c_void, mut unique_id: u32, mut is_dual: u32, mut is_master: u32, mut dual_slave_core: u32, mut comp_grp: *mut *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut bus_comp_grp_id: u32 = 0 as u32;
    let mut comp_grp_local: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_comp_grp_data);
    bus_comp_grp_id = ((cam_vfe_bus_comp_grp_id_convert((*(out_port_info)).comp_grp_id)) as u32);
    if (((*(out_port_info)).comp_grp_id) != ((0 as u32))) {
        cam_vfe_bus_match_comp_grp(ver2_bus_priv, (((&raw mut (comp_grp_local))) as *mut *mut cam_isp_resource_node), bus_comp_grp_id, unique_id);
    }
    if (!(!(comp_grp_local).is_null())) {
        if (is_dual) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_acquire_comp_grp\0".as_ptr()) as *const u8), (1631 as i32), ((b"Acquire dual comp group\0".as_ptr()) as *const u8));
 };
}
 };
            if (list_empty((((((&raw mut (*(ver2_bus_priv)).free_dual_comp_grp)) as *mut list_head)) as *const list_head))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_comp_grp\0".as_ptr()) as *const u8), (1633 as i32), ((b"No Free Composite Group\0".as_ptr()) as *const u8));
 };
                return ((19 as i32)).wrapping_neg();
            }
            rc = cam_vfe_bus_get_free_dual_comp_grp(ver2_bus_priv, (((&raw mut (comp_grp_local))) as *mut *mut cam_isp_resource_node), bus_comp_grp_id);
            if (((rc) != 0) || ((!(!(comp_grp_local).is_null())))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_comp_grp\0".as_ptr()) as *const u8), (1641 as i32), ((b"failed to acquire dual comp grp for :%d rc :%d\0".as_ptr()) as *const u8), bus_comp_grp_id, rc);
 };
                return rc;
            }
            rsrc_data = (((*(comp_grp_local)).res_priv) as *mut cam_vfe_bus_ver2_comp_grp_data);
            rc = cam_vfe_bus_ver2_get_intra_client_mask(dual_slave_core, (*((*(comp_grp_local)).hw_intf)).hw_idx, (((&raw mut (*(rsrc_data)).intra_client_mask)) as *mut u32));
            if (rc) != 0 {
                return rc;
            }
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_acquire_comp_grp\0".as_ptr()) as *const u8), (1652 as i32), ((b"Acquire comp group\0".as_ptr()) as *const u8));
 };
}
 };
            if (list_empty((((((&raw mut (*(ver2_bus_priv)).free_comp_grp)) as *mut list_head)) as *const list_head))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_comp_grp\0".as_ptr()) as *const u8), (1654 as i32), ((b"No Free Composite Group\0".as_ptr()) as *const u8));
 };
                return ((19 as i32)).wrapping_neg();
            }
            comp_grp_local = { {
}
((((((((*((((&raw mut (*(ver2_bus_priv)).free_comp_grp)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_resource_node) };
            rsrc_data = (((*(comp_grp_local)).res_priv) as *mut cam_vfe_bus_ver2_comp_grp_data);
        }
        list_del((((&raw mut (*(comp_grp_local)).list)) as *mut list_head));
        (*(comp_grp_local)).tasklet_info = tasklet;
        (*(comp_grp_local)).res_state = (((2 as i32)) as u32);
        (*(rsrc_data)).is_master = is_master;
        (*(rsrc_data)).composite_mask = (0 as u32);
        (*(rsrc_data)).unique_id = unique_id;
        (*(rsrc_data)).comp_grp_local_idx = bus_comp_grp_id;
        if (is_master) != 0 {
            (*(rsrc_data)).addr_sync_mode = (0 as u32);
        } else {
            (*(rsrc_data)).addr_sync_mode = (((1 as i32)) as u32);
        }
        list_add_tail((((&raw mut (*(comp_grp_local)).list)) as *mut list_head), (((&raw mut (*(ver2_bus_priv)).used_comp_grp)) as *mut list_head));
    } else {
        rsrc_data = (((*(comp_grp_local)).res_priv) as *mut cam_vfe_bus_ver2_comp_grp_data);
        if (((*(comp_grp_local)).res_state) == ((((4 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_comp_grp\0".as_ptr()) as *const u8), (1687 as i32), ((b"Invalid State %d Comp Grp %u\0".as_ptr()) as *const u8), (*(comp_grp_local)).res_state, (*(rsrc_data)).comp_grp_type);
 };
            return ((16 as i32)).wrapping_neg();
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_acquire_comp_grp\0".as_ptr()) as *const u8), (1692 as i32), ((b"Comp Grp type %u\0".as_ptr()) as *const u8), (*(rsrc_data)).comp_grp_type);
 };
}
 };
    { let __lp = ((&raw mut (*(rsrc_data)).acquire_dev_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(comp_grp)) = comp_grp_local;
    return rc;
}

// source line 1700
unsafe extern "C" fn cam_vfe_bus_release_comp_grp(mut ver2_bus_priv: *mut cam_vfe_bus_ver2_priv, mut in_comp_grp: *mut cam_isp_resource_node) -> i32 {
    let mut comp_grp: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut in_rsrc_data: *mut cam_vfe_bus_ver2_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_comp_grp_data);
    let mut match_found: i32 = (0 as i32);
    if (!(!(in_comp_grp).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_release_comp_grp\0".as_ptr()) as *const u8), (1709 as i32), ((b"Invalid Params Comp Grp %pK\0".as_ptr()) as *const u8), in_comp_grp);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(in_comp_grp)).res_state) == ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_release_comp_grp\0".as_ptr()) as *const u8), (1714 as i32), ((b"Already released Comp Grp\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    if (((*(in_comp_grp)).res_state) == ((((4 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_release_comp_grp\0".as_ptr()) as *const u8), (1720 as i32), ((b"Invalid State %d\0".as_ptr()) as *const u8), (*(in_comp_grp)).res_state);
 };
        return ((16 as i32)).wrapping_neg();
    }
    in_rsrc_data = (((*(in_comp_grp)).res_priv) as *mut cam_vfe_bus_ver2_comp_grp_data);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_release_comp_grp\0".as_ptr()) as *const u8), (1725 as i32), ((b"Comp Grp type %u\0".as_ptr()) as *const u8), (*(in_rsrc_data)).comp_grp_type);
 };
}
 };
    {
        comp_grp = { {
}
((((((((*((((&raw mut (*(ver2_bus_priv)).used_comp_grp)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_resource_node) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_isp_resource_node = { {
}
(((((((((*(comp_grp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_isp_resource_node) }; comp_grp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(comp_grp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ver2_bus_priv)).used_comp_grp)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((comp_grp) == (in_comp_grp)) {
                match_found = (1 as i32);
                break '__kf_loop_1;
            }
        }
    }
    if (!((match_found) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_release_comp_grp\0".as_ptr()) as *const u8), (1736 as i32), ((b"Could not find matching Comp Grp type %u\0".as_ptr()) as *const u8), (*(in_rsrc_data)).comp_grp_type);
 };
        return ((19 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(in_rsrc_data)).acquire_dev_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (((*(in_rsrc_data)).acquire_dev_cnt) == ((0 as u32))) {
        list_del((((&raw mut (*(comp_grp)).list)) as *mut list_head));
        (*(in_rsrc_data)).unique_id = (0 as u32);
        (*(in_rsrc_data)).comp_grp_local_idx = ((((-22i128) as i32)) as u32);
        (*(in_rsrc_data)).composite_mask = (0 as u32);
        (*(in_rsrc_data)).dual_slave_core = (((3 as i32)) as u32);
        (*(in_rsrc_data)).addr_sync_mode = (0 as u32);
        (*(comp_grp)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(comp_grp)).res_state = (((1 as i32)) as u32);
        if (((((*(in_rsrc_data)).comp_grp_type) >= ((((6 as i32)) as u32)))) && ((((*(in_rsrc_data)).comp_grp_type) <= ((((11 as i32)) as u32))))) {
            list_add_tail((((&raw mut (*(comp_grp)).list)) as *mut list_head), (((&raw mut (*(ver2_bus_priv)).free_dual_comp_grp)) as *mut list_head));
        } else {
            if (((((*(in_rsrc_data)).comp_grp_type) >= ((0 as u32)))) && ((((*(in_rsrc_data)).comp_grp_type) <= ((((5 as i32)) as u32))))) {
                list_add_tail((((&raw mut (*(comp_grp)).list)) as *mut list_head), (((&raw mut (*(ver2_bus_priv)).free_comp_grp)) as *mut list_head));
            }
        }
    }
    return (0 as i32);
}

// source line 1770
unsafe extern "C" fn cam_vfe_bus_start_comp_grp(mut comp_grp: *mut cam_isp_resource_node, mut bus_irq_reg_mask: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut addr_sync_cfg: u32 = 0 as u32;
    let mut rsrc_data: *mut cam_vfe_bus_ver2_comp_grp_data = (((*(comp_grp)).res_priv) as *mut cam_vfe_bus_ver2_comp_grp_data);
    let mut common_data: *mut cam_vfe_bus_ver2_common_data = (*(rsrc_data)).common_data;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_comp_grp\0".as_ptr()) as *const u8), (1782 as i32), ((b"comp group id:%d streaming state:%d\0".as_ptr()) as *const u8), (*(rsrc_data)).comp_grp_type, (*(comp_grp)).res_state);
 };
}
 };
    cam_io_w_mb((*(rsrc_data)).composite_mask, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).comp_mask) as isize) as *mut core::ffi::c_void));
    if (((*(comp_grp)).res_state) == ((((4 as i32)) as u32))) {
        return (0 as i32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_comp_grp\0".as_ptr()) as *const u8), (1789 as i32), ((b"composite_mask is 0x%x\0".as_ptr()) as *const u8), (*(rsrc_data)).composite_mask);
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_comp_grp\0".as_ptr()) as *const u8), (1791 as i32), ((b"composite_mask addr 0x%x\0".as_ptr()) as *const u8), (*((*(rsrc_data)).hw_regs)).comp_mask);
 };
}
 };
    if (((((*(rsrc_data)).comp_grp_type) >= ((((6 as i32)) as u32)))) && ((((*(rsrc_data)).comp_grp_type) <= ((((11 as i32)) as u32))))) {
        let mut dual_comp_grp: i32 = (((((*(rsrc_data)).comp_grp_type).wrapping_sub((((6 as i32)) as u32)))) as i32);
        if ((*(rsrc_data)).is_master) != 0 {
            let mut intra_client_en: i32 = ((cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).dual_master_comp_cfg) as isize) as *mut core::ffi::c_void))) as i32);
            { let __old = intra_client_en; let __nv = (__old | ((((((*(rsrc_data)).intra_client_mask) << ((((dual_comp_grp).wrapping_mul((2 as i32)))) as u32))) as i32))); intra_client_en = __nv; __nv };
            cam_io_w_mb(((intra_client_en) as u32), ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).dual_master_comp_cfg) as isize) as *mut core::ffi::c_void));
            (*(bus_irq_reg_mask).wrapping_offset(((2 as i32)) as isize)) = (((((1 as i32)) << ((dual_comp_grp) as u32))) as u32);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_comp_grp\0".as_ptr()) as *const u8), (1819 as i32), ((b"addr_sync_mask addr 0x%x\0".as_ptr()) as *const u8), (*((*(rsrc_data)).hw_regs)).addr_sync_mask);
 };
}
 };
        cam_io_w_mb((*(rsrc_data)).composite_mask, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(rsrc_data)).hw_regs)).addr_sync_mask) as isize) as *mut core::ffi::c_void));
        addr_sync_cfg = cam_io_r_mb(((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).addr_sync_cfg) as isize) as *mut core::ffi::c_void));
        { let __old = addr_sync_cfg; let __nv = (__old | ((((*(rsrc_data)).addr_sync_mode) << ((dual_comp_grp) as u32)))); addr_sync_cfg = __nv; __nv };
        { let __old = addr_sync_cfg; let __nv = (__old | ((((*(rsrc_data)).intra_client_mask) << ((((((dual_comp_grp).wrapping_mul((2 as i32)))).wrapping_add((8 as i32)))) as u32)))); addr_sync_cfg = __nv; __nv };
        cam_io_w_mb(addr_sync_cfg, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).addr_sync_cfg) as isize) as *mut core::ffi::c_void));
        { let __lp = ((&raw mut (*(common_data)).addr_no_sync)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(rsrc_data)).composite_mask)))); *__lp = __nv; __nv };
        cam_io_w_mb((*(common_data)).addr_no_sync, ((((*(common_data)).mem_base) as *mut u8).wrapping_offset(((*((*(common_data)).common_reg)).addr_sync_no_sync) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_comp_grp\0".as_ptr()) as *const u8), (1842 as i32), ((b"addr_sync_cfg: 0x%x addr_no_sync_cfg: 0x%x\0".as_ptr()) as *const u8), addr_sync_cfg, (*(common_data)).addr_no_sync);
 };
}
 };
    } else {
        (*(bus_irq_reg_mask).wrapping_offset(((0 as i32)) as isize)) = (((((1 as i32)) << (((((*(rsrc_data)).comp_grp_type).wrapping_add((((5 as i32)) as u32)))) as u32))) as u32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_comp_grp\0".as_ptr()) as *const u8), (1849 as i32), ((b"VFE start COMP_GRP%d\0".as_ptr()) as *const u8), (*(rsrc_data)).comp_grp_type);
 };
}
 };
    (*(comp_grp)).res_state = (((4 as i32)) as u32);
    return rc;
}

// source line 1856
unsafe extern "C" fn cam_vfe_bus_stop_comp_grp(mut comp_grp: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    (*(comp_grp)).res_state = (((2 as i32)) as u32);
    return rc;
}

// source line 1865
unsafe extern "C" fn cam_vfe_bus_handle_comp_done_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 1871
unsafe extern "C" fn cam_vfe_bus_handle_comp_done_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void, mut grp_id: *mut u32) -> i32 {
    let mut rc: i32 = ((-1i128) as i32);
    let mut comp_grp: *mut cam_isp_resource_node = ((handler_priv) as *mut cam_isp_resource_node);
    let mut evt_payload: *mut cam_vfe_bus_irq_evt_payload = ((evt_payload_priv) as *mut cam_vfe_bus_irq_evt_payload);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_comp_grp_data = (((*(comp_grp)).res_priv) as *mut cam_vfe_bus_ver2_comp_grp_data);
    let mut cam_ife_irq_regs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut status_reg: u32 = 0 as u32;
    let mut comp_err_reg: u32 = 0 as u32;
    let mut comp_grp_id: u32 = 0 as u32;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_comp_done_bottom_half\0".as_ptr()) as *const u8), (1883 as i32), ((b"comp grp type %d\0".as_ptr()) as *const u8), (*(rsrc_data)).comp_grp_type);
 };
}
 };
    if (!(!(evt_payload).is_null())) {
        return rc;
    }
    cam_ife_irq_regs = (((&raw mut (*(evt_payload)).irq_reg_val)) as *mut u32);
    match (((*(rsrc_data)).comp_grp_type) as i128) {
        0 | 1 | 2 | 3 | 4 | 5 => '__kf_sw_1: {
            comp_grp_id = (*(rsrc_data)).comp_grp_type;
            status_reg = (*(cam_ife_irq_regs).wrapping_offset(((0 as i32)) as isize));
            comp_err_reg = (*(cam_ife_irq_regs).wrapping_offset(((3 as i32)) as isize));
            if (((((((status_reg) as u64)) & ((2048 as u64)))) != 0) && ((((comp_err_reg) & ((*(rsrc_data)).composite_mask))) != 0)) {
                (*(evt_payload)).evt_id = (0 as u32);
                rc = ((-3i128) as i32);
                break '__kf_sw_1;
            }
            comp_err_reg = (*(cam_ife_irq_regs).wrapping_offset(((4 as i32)) as isize));
            if (((((((status_reg) as u64)) & ((4096 as u64)))) != 0) && ((((comp_err_reg) & ((*(rsrc_data)).composite_mask))) != 0)) {
                (*(evt_payload)).evt_id = (0 as u32);
                rc = ((-2i128) as i32);
                break '__kf_sw_1;
            }
            if (((((status_reg) as u64)) & ((((1 as u64)) << ((((comp_grp_id).wrapping_add((((5 as i32)) as u32)))) as u32))))) != 0 {
                (*(evt_payload)).evt_id = (((5 as i32)) as u32);
                rc = (0 as i32);
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_comp_done_bottom_half\0".as_ptr()) as *const u8), (1928 as i32), ((b"status reg = 0x%x, bit index = %d rc %d\0".as_ptr()) as *const u8), status_reg, ((comp_grp_id).wrapping_add((((5 as i32)) as u32))), rc);
 };
}
 };
            break '__kf_sw_1;
        },
        6 | 7 | 8 | 9 | 10 | 11 => '__kf_sw_1: {
            comp_grp_id = (((*(rsrc_data)).comp_grp_type).wrapping_sub((((6 as i32)) as u32)));
            status_reg = (*(cam_ife_irq_regs).wrapping_offset(((2 as i32)) as isize));
            comp_err_reg = (*(cam_ife_irq_regs).wrapping_offset(((5 as i32)) as isize));
            if (((((((status_reg) as u64)) & ((64 as u64)))) != 0) && ((((comp_err_reg) & ((*(rsrc_data)).composite_mask))) != 0)) {
                (*(evt_payload)).evt_id = (0 as u32);
                rc = ((-3i128) as i32);
                break '__kf_sw_1;
            }
            comp_err_reg = (*(cam_ife_irq_regs).wrapping_offset(((6 as i32)) as isize));
            if (((((((status_reg) as u64)) & ((128 as u64)))) != 0) && ((((comp_err_reg) & ((*(rsrc_data)).composite_mask))) != 0)) {
                (*(evt_payload)).evt_id = (0 as u32);
                rc = ((-2i128) as i32);
                break '__kf_sw_1;
            }
            if (((((status_reg) as u64)) & ((((1 as u64)) << ((comp_grp_id) as u32))))) != 0 {
                (*(evt_payload)).evt_id = (((5 as i32)) as u32);
                rc = (0 as i32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((-1i128) as i32);
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_handle_comp_done_bottom_half\0".as_ptr()) as *const u8), (1971 as i32), ((b"Invalid comp_grp_type %u\0".as_ptr()) as *const u8), (*(rsrc_data)).comp_grp_type);
 };
            break '__kf_sw_1;
        },
    }
    (*(grp_id)) = (*(rsrc_data)).comp_grp_type;
    return rc;
}

// source line 1980
unsafe extern "C" fn cam_vfe_bus_init_comp_grp(mut index: u32, mut ver2_bus_priv: *mut cam_vfe_bus_ver2_priv, mut ver2_hw_info: *mut cam_vfe_bus_ver2_hw_info, mut comp_grp: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver2_comp_grp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_comp_grp_data);
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((56u64), (3264 as u32), ((b"cam_vfe_bus_init_comp_grp\0".as_ptr()) as *const u8), (1988 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((56u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_bus_ver2_comp_grp_data);
    if (!(!(rsrc_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(comp_grp)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(comp_grp)).res_state = (((1 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(comp_grp)).list)) as *mut list_head));
    (*(rsrc_data)).comp_grp_type = index;
    (*(rsrc_data)).common_data = (((&raw mut (*(ver2_bus_priv)).common_data)) as *mut cam_vfe_bus_ver2_common_data);
    (*(rsrc_data)).hw_regs = (((((((&raw mut (*(ver2_hw_info)).comp_grp_reg)) as *mut cam_vfe_bus_ver2_reg_offset_comp_grp)).wrapping_offset((index) as isize))) as *mut cam_vfe_bus_ver2_reg_offset_comp_grp);
    (*(rsrc_data)).dual_slave_core = (((3 as i32)) as u32);
    if (((((*(rsrc_data)).comp_grp_type) >= ((((6 as i32)) as u32)))) && ((((*(rsrc_data)).comp_grp_type) <= ((((11 as i32)) as u32))))) {
        list_add_tail((((&raw mut (*(comp_grp)).list)) as *mut list_head), (((&raw mut (*(ver2_bus_priv)).free_dual_comp_grp)) as *mut list_head));
    } else {
        if (((((*(rsrc_data)).comp_grp_type) >= ((0 as u32)))) && ((((*(rsrc_data)).comp_grp_type) <= ((((5 as i32)) as u32))))) {
            list_add_tail((((&raw mut (*(comp_grp)).list)) as *mut list_head), (((&raw mut (*(ver2_bus_priv)).free_comp_grp)) as *mut list_head));
        }
    }
    (*(comp_grp)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(comp_grp)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(comp_grp)).top_half_handler = Some(cam_vfe_bus_handle_comp_done_top_half);
    (*(comp_grp)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(comp_grp)).hw_intf = ((*(ver2_bus_priv)).common_data).hw_intf;
    return (0 as i32);
}

// source line 2019
unsafe extern "C" fn cam_vfe_bus_deinit_comp_grp(mut comp_grp: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver2_comp_grp_data = (((*(comp_grp)).res_priv) as *mut cam_vfe_bus_ver2_comp_grp_data);
    (*(comp_grp)).start = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(comp_grp)).stop = (Option::<unsafe extern "C" fn(*mut cam_isp_resource_node) -> i32>::None);
    (*(comp_grp)).top_half_handler = (Option::<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>::None);
    (*(comp_grp)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
    (*(comp_grp)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    list_del_init((((&raw mut (*(comp_grp)).list)) as *mut list_head));
    (*(comp_grp)).res_state = (0 as u32);
    (*(comp_grp)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(rsrc_data).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_deinit_comp_grp\0".as_ptr()) as *const u8), (2037 as i32), ((b"comp_grp_priv is NULL\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 2045
unsafe extern "C" fn cam_vfe_bus_get_secure_mode(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut secure_mode: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut mode: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    rsrc_data = (((*((*(secure_mode)).res)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
    mode = (((*(secure_mode)).data) as *mut u32);
    (*(mode)) = (((if (((*(rsrc_data)).secure_mode) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32);
    return (0 as i32);
}

// source line 2063
unsafe extern "C" fn cam_vfe_bus_acquire_vfe_out(mut bus_priv: *mut core::ffi::c_void, mut acquire_args: *mut core::ffi::c_void, mut args_size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vfe_out_res_id: u32 = 0 as u32;
    let mut format: u32 = 0 as u32;
    let mut num_wm: i32 = 0 as i32;
    let mut client_done_mask: u32 = 0 as u32;
    let mut ver2_bus_priv: *mut cam_vfe_bus_ver2_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_priv);
    let mut acq_args: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    let mut out_acquire_args: *mut cam_vfe_hw_vfe_out_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_vfe_out_acquire_args);
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut secure_caps: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    '__lbl_release_wm: {
        rc = ((19 as i32)).wrapping_neg();
        ver2_bus_priv = ((bus_priv) as *mut cam_vfe_bus_ver2_priv);
        acq_args = ((acquire_args) as *mut cam_vfe_acquire_args);
        rsrc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
        rsrc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
        secure_caps = (0 as u32);
        if (((!(!(bus_priv).is_null()))) || ((!(!(acquire_args).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_vfe_out\0".as_ptr()) as *const u8), (2080 as i32), ((b"Invalid Param\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        out_acquire_args = (((&raw mut (*(acq_args)).vfe_out)) as *mut cam_vfe_hw_vfe_out_acquire_args);
        format = (*((*(out_acquire_args)).out_port_info)).format;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_acquire_vfe_out\0".as_ptr()) as *const u8), (2088 as i32), ((b"Acquiring resource type 0x%x\0".as_ptr()) as *const u8), (*((*(out_acquire_args)).out_port_info)).res_type);
 };
}
 };
        vfe_out_res_id = cam_vfe_bus_get_out_res_id((*((*(out_acquire_args)).out_port_info)).res_type);
        if ((vfe_out_res_id) == ((((23 as i32)) as u32))) {
            return ((19 as i32)).wrapping_neg();
        }
        num_wm = cam_vfe_bus_get_num_wm(vfe_out_res_id, format);
        if ((num_wm) < ((1 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
        rsrc_node = (((((((&raw mut (*(ver2_bus_priv)).vfe_out)) as *mut cam_isp_resource_node)).wrapping_offset((vfe_out_res_id) as isize))) as *mut cam_isp_resource_node);
        if (((*(rsrc_node)).res_state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_vfe_out\0".as_ptr()) as *const u8), (2102 as i32), ((b"Resource not available: Res_id %d state:%d\0".as_ptr()) as *const u8), vfe_out_res_id, (*(rsrc_node)).res_state);
 };
            return ((16 as i32)).wrapping_neg();
        }
        rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
        (*((*(rsrc_data)).common_data)).event_cb = (*(acq_args)).event_cb;
        (*((*(rsrc_data)).common_data)).disable_ubwc_comp = (*(out_acquire_args)).disable_ubwc_comp;
        (*(rsrc_data)).r#priv = (*(acq_args)).r#priv;
        secure_caps = ((cam_vfe_bus_can_be_secure((*(rsrc_data)).out_type)) as u32);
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
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_acquire_vfe_out\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_vfe_out\0".as_ptr()) as *const u8), (2128 as i32), ((b"Mismatch: Acquire mode[%d], drvr mode[%d]\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).secure_mode, mode);
 };
 };
                    mutex_unlock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
                    return rc;
                }
            }
            { let __lp = ((&raw mut (*((*(rsrc_data)).common_data)).num_sec_out)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        mutex_unlock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
        (*(ver2_bus_priv)).tasklet_info = (*(acq_args)).tasklet;
        (*(rsrc_data)).num_wm = ((num_wm) as u32);
        (*(rsrc_node)).res_id = (*((*(out_acquire_args)).out_port_info)).res_type;
        (*(rsrc_node)).tasklet_info = (*(acq_args)).tasklet;
        (*(rsrc_node)).cdm_ops = (((*(out_acquire_args)).cdm_ops) as *mut core::ffi::c_void);
        (*(rsrc_data)).cdm_util_ops = (*(out_acquire_args)).cdm_ops;
        if ((((((num_wm) > ((1 as i32)))) || (((*(out_acquire_args)).is_dual) != 0))) || ((((((*((*(out_acquire_args)).out_port_info)).comp_grp_id) > ((0 as u32)))) && ((((*((*(out_acquire_args)).out_port_info)).comp_grp_id) < ((((6 as i32)) as u32))))))) {
            rc = cam_vfe_bus_acquire_comp_grp(ver2_bus_priv, (*(out_acquire_args)).out_port_info, (*(acq_args)).tasklet, (*(out_acquire_args)).unique_id, (*(out_acquire_args)).is_dual, (*(out_acquire_args)).is_master, (*(out_acquire_args)).dual_slave_core, (((&raw mut (*(rsrc_data)).comp_grp)) as *mut *mut cam_isp_resource_node));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_vfe_out\0".as_ptr()) as *const u8), (2164 as i32), ((b"VFE%d Comp_Grp acquire fail for Out %d rc=%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, vfe_out_res_id, rc);
 };
                return rc;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_wm))) { break '__kf_loop_1; }
                rc = cam_vfe_bus_acquire_wm(ver2_bus_priv, (*(out_acquire_args)).out_port_info, (*(acq_args)).tasklet, vfe_out_res_id, ((i) as u32), (((((((&raw mut (*(rsrc_data)).wm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut *mut cam_isp_resource_node), (((&raw mut (client_done_mask))) as *mut u32), (*(out_acquire_args)).is_dual);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_acquire_vfe_out\0".as_ptr()) as *const u8), (2183 as i32), ((b"VFE%d WM acquire failed for Out %d rc=%d\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).core_index, vfe_out_res_id, rc);
 };
                    break '__lbl_release_wm;
                }
                if !((*(rsrc_data)).comp_grp).is_null() {
                    cam_vfe_bus_add_wm_to_comp_grp((*(rsrc_data)).comp_grp, client_done_mask);
                }
            }
        }
        (*(rsrc_node)).res_state = (((2 as i32)) as u32);
        (*(out_acquire_args)).rsrc_node = rsrc_node;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_acquire_vfe_out\0".as_ptr()) as *const u8), (2195 as i32), ((b"Acquire successful\0".as_ptr()) as *const u8));
 };
}
 };
        return rc;
    } // label: release_wm
    {
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            cam_vfe_bus_release_wm(((ver2_bus_priv) as *mut core::ffi::c_void), (*((((&raw mut (*(rsrc_data)).wm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)));
        }
    }
    cam_vfe_bus_release_comp_grp(ver2_bus_priv, (*(rsrc_data)).comp_grp);
    return rc;
    0 as i32
}

// source line 2208
unsafe extern "C" fn cam_vfe_bus_release_vfe_out(mut bus_priv: *mut core::ffi::c_void, mut release_args: *mut core::ffi::c_void, mut args_size: u32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut vfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut secure_caps: u32 = (0 as u32);
    if (((!(!(bus_priv).is_null()))) || ((!(!(release_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_release_vfe_out\0".as_ptr()) as *const u8), (2218 as i32), ((b"Invalid input bus_priv %pK release_args %pK\0".as_ptr()) as *const u8), bus_priv, release_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    vfe_out = ((release_args) as *mut cam_isp_resource_node);
    rsrc_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
    if (((*(vfe_out)).res_state) != ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_release_vfe_out\0".as_ptr()) as *const u8), (2227 as i32), ((b"Invalid resource state:%d\0".as_ptr()) as *const u8), (*(vfe_out)).res_state);
 };
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            cam_vfe_bus_release_wm(bus_priv, (*((((&raw mut (*(rsrc_data)).wm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)));
        }
    }
    (*(rsrc_data)).num_wm = (0 as u32);
    if !((*(rsrc_data)).comp_grp).is_null() {
        cam_vfe_bus_release_comp_grp(((bus_priv) as *mut cam_vfe_bus_ver2_priv), (*(rsrc_data)).comp_grp);
    }
    (*(rsrc_data)).comp_grp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    (*(vfe_out)).tasklet_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(vfe_out)).cdm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(rsrc_data)).cdm_util_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    secure_caps = ((cam_vfe_bus_can_be_secure((*(rsrc_data)).out_type)) as u32);
    mutex_lock((((&raw mut (*((*(rsrc_data)).common_data)).bus_mutex)) as *mut mutex));
    if (secure_caps) != 0 {
        if (((*(rsrc_data)).secure_mode) == ((*((*(rsrc_data)).common_data)).secure_mode)) {
            { let __lp = ((&raw mut (*((*(rsrc_data)).common_data)).num_sec_out)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            (*(rsrc_data)).secure_mode = (0 as u32);
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_release_vfe_out\0".as_ptr()) as *const u8), (2259 as i32), ((b"driver[%d],resource[%d] mismatch\0".as_ptr()) as *const u8), (*((*(rsrc_data)).common_data)).secure_mode, (*(rsrc_data)).secure_mode);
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

// source line 2274
unsafe extern "C" fn cam_vfe_bus_start_vfe_out(mut vfe_out: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut rsrc_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut common_data: *mut cam_vfe_bus_ver2_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_common_data);
    let mut bus_irq_reg_mask: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    if (!(!(vfe_out).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_start_vfe_out\0".as_ptr()) as *const u8), (2283 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
    common_data = (*(rsrc_data)).common_data;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_start_vfe_out\0".as_ptr()) as *const u8), (2290 as i32), ((b"Start resource index %d\0".as_ptr()) as *const u8), (*(rsrc_data)).out_type);
 };
}
 };
    if (((*(vfe_out)).res_state) != ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_start_vfe_out\0".as_ptr()) as *const u8), (2294 as i32), ((b"Invalid resource state:%d\0".as_ptr()) as *const u8), (*(vfe_out)).res_state);
 };
        return ((13 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (bus_irq_reg_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (12u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            rc = cam_vfe_bus_start_wm((*((((&raw mut (*(rsrc_data)).wm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)), (((&raw mut (bus_irq_reg_mask))) as *mut u32));
        }
    }
    if !((*(rsrc_data)).comp_grp).is_null() {
        memset((((((&raw mut (bus_irq_reg_mask))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (12u64));
        rc = cam_vfe_bus_start_comp_grp((*(rsrc_data)).comp_grp, (((&raw mut (bus_irq_reg_mask))) as *mut u32));
    }
    (*(vfe_out)).irq_handle = cam_irq_controller_subscribe_irq((*(common_data)).bus_irq_controller, (((1 as i32)) as u32), (((&raw mut (bus_irq_reg_mask))) as *mut u32), ((vfe_out) as *mut core::ffi::c_void), (*(vfe_out)).top_half_handler, (*(vfe_out)).bottom_half_handler, (*(vfe_out)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
    if (((*(vfe_out)).irq_handle) < ((1 as i32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_start_vfe_out\0".as_ptr()) as *const u8), (2317 as i32), ((b"Subscribe IRQ failed for res_id %d\0".as_ptr()) as *const u8), (*(vfe_out)).res_id);
 };
        (*(vfe_out)).irq_handle = (0 as i32);
        return ((14 as i32)).wrapping_neg();
    }
    (*(vfe_out)).res_state = (((4 as i32)) as u32);
    return rc;
}

// source line 2326
unsafe extern "C" fn cam_vfe_bus_stop_vfe_out(mut vfe_out: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut rsrc_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut common_data: *mut cam_vfe_bus_ver2_common_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_common_data);
    if (!(!(vfe_out).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_stop_vfe_out\0".as_ptr()) as *const u8), (2334 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
    common_data = (*(rsrc_data)).common_data;
    if (((((*(vfe_out)).res_state) == ((((1 as i32)) as u32)))) || ((((*(vfe_out)).res_state) == ((((2 as i32)) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_stop_vfe_out\0".as_ptr()) as *const u8), (2343 as i32), ((b"vfe_out res_state is %d\0".as_ptr()) as *const u8), (*(vfe_out)).res_state);
 };
}
 };
        return rc;
    }
    if !((*(rsrc_data)).comp_grp).is_null() {
        rc = cam_vfe_bus_stop_comp_grp((*(rsrc_data)).comp_grp);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            rc = cam_vfe_bus_stop_wm((*((((&raw mut (*(rsrc_data)).wm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)));
        }
    }
    if ((*(vfe_out)).irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*(common_data)).bus_irq_controller, (((*(vfe_out)).irq_handle) as u32));
        (*(vfe_out)).irq_handle = (0 as i32);
    }
    (*(vfe_out)).res_state = (((2 as i32)) as u32);
    return rc;
}

// source line 2364
unsafe extern "C" fn cam_vfe_bus_handle_vfe_out_done_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut evt_payload: *mut cam_vfe_bus_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_irq_evt_payload);
    vfe_out = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    if (!(!(vfe_out).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8), (2375 as i32), ((b"No resource\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    rsrc_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8), (2381 as i32), ((b"IRQ status_0 = 0x%x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8), (2382 as i32), ((b"IRQ status_1 = 0x%x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8), (2383 as i32), ((b"IRQ status_2 = 0x%x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((2 as i32)) as isize)));
 };
}
 };
    rc = cam_vfe_bus_get_evt_payload((*(rsrc_data)).common_data, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_bus_irq_evt_payload));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8), (2388 as i32), ((b"No tasklet_cmd is free in queue\0".as_ptr()) as *const u8));
 };
 };
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8), (2393 as i32), ((b"IRQ status_0 = 0x%x status_1 = 0x%x status_2 = 0x%x\0".as_ptr()) as *const u8), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((1 as i32)) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((2 as i32)) as isize)));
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
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_vfe_out_done_top_half\0".as_ptr()) as *const u8), (2408 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
    return rc;
}

// source line 2412
unsafe extern "C" fn cam_vfe_bus_handle_vfe_out_done_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut vfe_out: *mut cam_isp_resource_node = ((handler_priv) as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_vfe_out_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut bufdone_evt_info: cam_isp_hw_bufdone_event_info = { let mut __init: cam_isp_hw_bufdone_event_info = core::mem::zeroed();
__init.res_id = (0 as u32);
__init };
    let mut ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut evt_id: u32 = (0 as u32);
    let mut comp_grp_id: u32 = (0 as u32);
    let mut evt_payload: *mut cam_vfe_bus_irq_evt_payload = ((evt_payload_priv) as *mut cam_vfe_bus_irq_evt_payload);
    if !((*(rsrc_data)).comp_grp).is_null() {
        rc = cam_vfe_bus_handle_comp_done_bottom_half((((*(rsrc_data)).comp_grp) as *mut core::ffi::c_void), evt_payload_priv, (((&raw mut (comp_grp_id))) as *mut u32));
    } else {
        rc = (((*((*((((&raw mut (*(rsrc_data)).wm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((0 as i32)) as isize)))).bottom_half_handler).unwrap_unchecked())((((*((((&raw mut (*(rsrc_data)).wm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((0 as i32)) as isize))) as *mut core::ffi::c_void), evt_payload_priv);
    }
    ctx = (*(rsrc_data)).r#priv;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_handle_vfe_out_done_bottom_half\0".as_ptr()) as *const u8), (2442 as i32), ((b"vfe_out %d rc %d\0".as_ptr()) as *const u8), (*(rsrc_data)).out_type, rc);
 };
}
 };
    match ((rc) as i128) {
        0 => '__kf_sw_1: {
            evt_id = (*(evt_payload)).evt_id;
            (evt_info).hw_type = (((2 as i32)) as u32);
            (evt_info).res_type = (*(vfe_out)).res_type;
            (evt_info).hw_idx = (*((*(vfe_out)).hw_intf)).hw_idx;
            if !((*(rsrc_data)).comp_grp).is_null() {
                (bufdone_evt_info).res_id = (*(vfe_out)).res_id;
                (bufdone_evt_info).comp_grp_id = comp_grp_id;
            } else {
                (bufdone_evt_info).res_id = (*(vfe_out)).res_id;
            }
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
    cam_vfe_bus_put_evt_payload((*(rsrc_data)).common_data, (((&raw mut (evt_payload))) as *mut *mut cam_vfe_bus_irq_evt_payload));
    return rc;
}

// source line 2471
unsafe extern "C" fn cam_vfe_bus_init_vfe_out_resource(mut index: u32, mut ver2_bus_priv: *mut cam_vfe_bus_ver2_priv, mut ver2_hw_info: *mut cam_vfe_bus_ver2_hw_info) -> i32 {
    let mut vfe_out: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut vfe_out_type: i32 = ((((*((((&raw mut (*(ver2_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver2_vfe_out_hw_info)).wrapping_offset((index) as isize))).vfe_out_type) as i32);
    if ((((vfe_out_type) < ((0 as i32)))) || (((vfe_out_type) >= ((23 as i32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_init_vfe_out_resource\0".as_ptr()) as *const u8), (2484 as i32), ((b"Init VFE Out failed, Invalid type=%d\0".as_ptr()) as *const u8), vfe_out_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    vfe_out = (((((((&raw mut (*(ver2_bus_priv)).vfe_out)) as *mut cam_isp_resource_node)).wrapping_offset((vfe_out_type) as isize))) as *mut cam_isp_resource_node);
    if (((((*(vfe_out)).res_state) != ((0 as u32)))) || (!((*(vfe_out)).res_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_init_vfe_out_resource\0".as_ptr()) as *const u8), (2492 as i32), ((b"Error. Looks like same resource is init again\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    rsrc_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((128u64), (3264 as u32), ((b"cam_vfe_bus_init_vfe_out_resource\0".as_ptr()) as *const u8), (2497 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((128u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_bus_ver2_vfe_out_data);
    if (!(!(rsrc_data).is_null())) {
        rc = ((12 as i32)).wrapping_neg();
        return rc;
    }
    (*(vfe_out)).res_priv = ((rsrc_data) as *mut core::ffi::c_void);
    (*(vfe_out)).res_type = (((6 as i32)) as u32);
    (*(vfe_out)).res_state = (((1 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(vfe_out)).list)) as *mut list_head));
    (*(rsrc_data)).out_type = ((*((((&raw mut (*(ver2_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver2_vfe_out_hw_info)).wrapping_offset((index) as isize))).vfe_out_type;
    (*(rsrc_data)).common_data = (((&raw mut (*(ver2_bus_priv)).common_data)) as *mut cam_vfe_bus_ver2_common_data);
    (*(rsrc_data)).max_width = ((*((((&raw mut (*(ver2_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver2_vfe_out_hw_info)).wrapping_offset((index) as isize))).max_width;
    (*(rsrc_data)).max_height = ((*((((&raw mut (*(ver2_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver2_vfe_out_hw_info)).wrapping_offset((index) as isize))).max_height;
    (*(rsrc_data)).secure_mode = (0 as u32);
    (*(vfe_out)).start = Some(cam_vfe_bus_start_vfe_out);
    (*(vfe_out)).stop = Some(cam_vfe_bus_stop_vfe_out);
    (*(vfe_out)).top_half_handler = Some(cam_vfe_bus_handle_vfe_out_done_top_half);
    (*(vfe_out)).bottom_half_handler = Some(cam_vfe_bus_handle_vfe_out_done_bottom_half);
    (*(vfe_out)).process_cmd = Some(cam_vfe_bus_process_cmd);
    (*(vfe_out)).hw_intf = ((*(ver2_bus_priv)).common_data).hw_intf;
    (*(vfe_out)).irq_handle = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(rsrc_data)).mid)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*((((&raw mut (*(ver2_hw_info)).vfe_out_hw_info)) as *mut cam_vfe_bus_ver2_vfe_out_hw_info)).wrapping_offset((index) as isize))).mid)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    return (0 as i32);
}

// source line 2533
unsafe extern "C" fn cam_vfe_bus_deinit_vfe_out_resource(mut vfe_out: *mut cam_isp_resource_node) -> i32 {
    let mut rsrc_data: *mut cam_vfe_bus_ver2_vfe_out_data = (((*(vfe_out)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
    if (((*(vfe_out)).res_state) == ((0 as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_deinit_vfe_out_resource\0".as_ptr()) as *const u8), (2543 as i32), ((b"HW%d Res %d already deinitialized\0".as_ptr()) as *const u8));
 };
}
 };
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
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((rsrc_data) as *const core::ffi::c_void)); } } else { { kvfree(((rsrc_data) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 2565
unsafe extern "C" fn cam_vfe_bus_ver2_handle_irq(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_ver2_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_priv);
    let mut rc: i32 = (0 as i32);
    bus_priv = (((*(th_payload)).handler_priv) as *mut cam_vfe_bus_ver2_priv);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver2_handle_irq\0".as_ptr()) as *const u8), (2572 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
    rc = ((cam_irq_controller_handle_irq(((evt_id) as i32), ((*(bus_priv)).common_data).bus_irq_controller, (0 as i32))) as i32);
    return (if ((rc) == ((1 as i32))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 2578
unsafe extern "C" fn cam_vfe_bus_error_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut bus_priv: *mut cam_vfe_bus_ver2_priv = (((*(th_payload)).handler_priv) as *mut cam_vfe_bus_ver2_priv);
    let mut evt_payload: *mut cam_vfe_bus_irq_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_irq_evt_payload);
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_error_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_error_irq_top_half\0".as_ptr()) as *const u8), (2586 as i32), ((b"Bus Err IRQ\0".as_ptr()) as *const u8));
 };
 };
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
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_error_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_error_irq_top_half\0".as_ptr()) as *const u8), (2590 as i32), ((b"vfe:%d: IRQ_Status%d: 0x%x\0".as_ptr()) as *const u8), ((*(bus_priv)).common_data).core_index, i, (*((*(th_payload)).evt_status_arr).wrapping_offset((i) as isize)));
 };
 };
        }
    }
    cam_irq_controller_disable_irq(((*(bus_priv)).common_data).bus_irq_controller, (((*(bus_priv)).error_irq_handle) as u32));
    rc = cam_vfe_bus_get_evt_payload((((&raw mut (*(bus_priv)).common_data)) as *mut cam_vfe_bus_ver2_common_data), (((&raw mut (evt_payload))) as *mut *mut cam_vfe_bus_irq_evt_payload));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_error_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_error_irq_top_half\0".as_ptr()) as *const u8), (2597 as i32), ((b"Cannot get payload\0".as_ptr()) as *const u8));
 };
 };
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
    (*(evt_payload)).evt_id = evt_id;
    (*(evt_payload)).debug_status_0 = cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).debug_status_0) as isize) as *mut core::ffi::c_void));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return rc;
}

// source line 2615
unsafe extern "C" fn cam_vfe_bus_update_ubwc_meta_addr(mut reg_val_pair: *mut u32, mut j: *mut u32, mut regs: *mut core::ffi::c_void, mut image_buf: u64) {
    let mut camera_hw_version: u32 = 0 as u32;
    let mut ubwc_regs: *mut cam_vfe_bus_ver2_reg_offset_ubwc_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_reg_offset_ubwc_client);
    let mut ubwc_3_regs: *mut cam_vfe_bus_ver2_reg_offset_ubwc_3_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_reg_offset_ubwc_3_client);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if (((((!(!(regs).is_null()))) || ((!(!(reg_val_pair).is_null()))))) || ((!(!(j).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_meta_addr\0".as_ptr()) as *const u8), (2627 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            break '__lbl_end;
        }
        rc = cam_cpas_get_cpas_hw_version((((&raw mut (camera_hw_version))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_meta_addr\0".as_ptr()) as *const u8), (2633 as i32), ((b"Failed to get HW version rc: %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        } else {
            if ((((camera_hw_version) < ((((1507584 as i32)) as u32)))) || (((camera_hw_version) > ((((1528112 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_meta_addr\0".as_ptr()) as *const u8), (2638 as i32), ((b"Invalid HW version: %d\0".as_ptr()) as *const u8), camera_hw_version);
 };
                break '__lbl_end;
            }
        }
        match ((camera_hw_version) as i128) {
            1507584 | 1507600 | 1507616 | 1507840 => '__kf_sw_1: {
                ubwc_regs = ((regs) as *mut cam_vfe_bus_ver2_reg_offset_ubwc_client);
                {
                    if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_meta_addr\0".as_ptr()) as *const u8), (2652 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).meta_addr;
                        (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((image_buf) as u32);
                    }
                }
                break '__kf_sw_1;
            },
            1528064 | 1528065 | 1528096 | 1528112 | 1462528 => '__kf_sw_1: {
                ubwc_3_regs = ((regs) as *mut cam_vfe_bus_ver2_reg_offset_ubwc_3_client);
                {
                    if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_meta_addr\0".as_ptr()) as *const u8), (2665 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_3_regs)).meta_addr;
                        (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((image_buf) as u32);
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: end
    return;
}

// source line 2674
unsafe extern "C" fn cam_vfe_bus_update_ubwc_3_regs(mut wm_data: *mut cam_vfe_bus_ver2_wm_resource_data, mut reg_val_pair: *mut u32, mut i: u32, mut j: *mut u32) -> i32 {
    let mut ubwc_regs: *mut cam_vfe_bus_ver2_reg_offset_ubwc_3_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_reg_offset_ubwc_3_client);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if (((((!(!(wm_data).is_null()))) || ((!(!(reg_val_pair).is_null()))))) || ((!(!(j).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2682 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ubwc_regs = (((*((*(wm_data)).hw_regs)).ubwc_regs) as *mut cam_vfe_bus_ver2_reg_offset_ubwc_3_client);
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2692 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).packer_cfg;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).packer_cfg;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2694 as i32), ((b"WM %d packer cfg 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        if ((*(wm_data)).is_dual) != 0 {
            {
                if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2699 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).tile_cfg;
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).tile_cfg;
                }
            }
        } else {
            {
                if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2703 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).tile_cfg;
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).tile_cfg;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2705 as i32), ((b"WM %d tile cfg 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        }
        if ((*(wm_data)).is_dual) != 0 {
            {
                if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2711 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).h_init;
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).offset;
                }
            }
        } else {
            {
                if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2715 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).h_init;
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).h_init;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2717 as i32), ((b"WM %d h_init 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        }
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2722 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).v_init;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).v_init;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2724 as i32), ((b"WM %d v_init 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2728 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).meta_stride;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).ubwc_meta_stride;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2730 as i32), ((b"WM %d meta stride 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        if (*((*(wm_data)).common_data)).disable_ubwc_comp {
            { let __lp = ((&raw mut (*(wm_data)).ubwc_mode_cfg_0)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(ubwc_regs)).ubwc_comp_en_bit)))); *__lp = __nv; __nv };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2736 as i32), ((b"Force disable UBWC compression on VFE:%d WM:%d\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index);
 };
}
 };
        }
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2741 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).mode_cfg_0;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).ubwc_mode_cfg_0;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2743 as i32), ((b"WM %d ubwc_mode_cfg_0 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2747 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).mode_cfg_1;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).ubwc_mode_cfg_1;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2749 as i32), ((b"WM %d ubwc_mode_cfg_1 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2753 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).meta_offset;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).ubwc_meta_offset;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2755 as i32), ((b"WM %d ubwc meta offset 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        if ((*(wm_data)).ubwc_bandwidth_limit) != 0 {
            {
                if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2760 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).bw_limit;
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).ubwc_bandwidth_limit;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_3_regs\0".as_ptr()) as *const u8), (2762 as i32), ((b"WM %d ubwc bw limit 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).ubwc_bandwidth_limit);
 };
}
 };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 2769
unsafe extern "C" fn cam_vfe_bus_update_ubwc_legacy_regs(mut wm_data: *mut cam_vfe_bus_ver2_wm_resource_data, mut camera_hw_version: u32, mut reg_val_pair: *mut u32, mut i: u32, mut j: *mut u32) -> i32 {
    let mut ubwc_regs: *mut cam_vfe_bus_ver2_reg_offset_ubwc_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_reg_offset_ubwc_client);
    let mut ubwc_bw_limit: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        ubwc_bw_limit = (0 as u32);
        rc = (0 as i32);
        if (((((!(!(wm_data).is_null()))) || ((!(!(reg_val_pair).is_null()))))) || ((!(!(j).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2779 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ubwc_regs = (((*((*(wm_data)).hw_regs)).ubwc_regs) as *mut cam_vfe_bus_ver2_reg_offset_ubwc_client);
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2789 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).packer_cfg;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).packer_cfg;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2791 as i32), ((b"WM %d packer cfg 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        if ((*(wm_data)).is_dual) != 0 {
            {
                if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2796 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).tile_cfg;
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).tile_cfg;
                }
            }
        } else {
            {
                if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2800 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).tile_cfg;
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).tile_cfg;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2802 as i32), ((b"WM %d tile cfg 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        }
        if ((*(wm_data)).is_dual) != 0 {
            {
                if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2808 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).h_init;
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).offset;
                }
            }
        } else {
            {
                if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2812 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).h_init;
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).h_init;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2814 as i32), ((b"WM %d h_init 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        }
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2819 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).v_init;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).v_init;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2821 as i32), ((b"WM %d v_init 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2825 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).meta_stride;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).ubwc_meta_stride;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2827 as i32), ((b"WM %d meta stride 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        if (*((*(wm_data)).common_data)).disable_ubwc_comp {
            { let __lp = ((&raw mut (*(wm_data)).ubwc_mode_cfg_0)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(ubwc_regs)).ubwc_comp_en_bit)))); *__lp = __nv; __nv };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2833 as i32), ((b"Force disable UBWC compression on VFE:%d WM:%d\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, (*(wm_data)).index);
 };
}
 };
        }
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2837 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).mode_cfg_0;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).ubwc_mode_cfg_0;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2839 as i32), ((b"WM %d ubwc_mode_cfg_0 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        {
            if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2843 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
            } else {
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).meta_offset;
                (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(wm_data)).ubwc_meta_offset;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2845 as i32), ((b"WM %d ubwc meta offset 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset(((((*(j))).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
        if ((camera_hw_version) == ((((1507600 as i32)) as u32))) {
            match (((*(wm_data)).format) as i128) {
                39 => '__kf_sw_1: {
                    ubwc_bw_limit = (((9 as u64)) as u32);
                    break '__kf_sw_1;
                },
                38 => '__kf_sw_1: {
                    ubwc_bw_limit = (((11 as u64)) as u32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    ubwc_bw_limit = (0 as u32);
                    break '__kf_sw_1;
                },
            }
        }
        if (ubwc_bw_limit) != 0 {
            {
                if core::hint::unlikely((((((*(j))) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2864 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), (*(j)), (((*(j))).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(ubwc_regs)).bw_limit;
                    (*(reg_val_pair).wrapping_offset(({ let __lp = (j) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ubwc_bw_limit;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_ubwc_legacy_regs\0".as_ptr()) as *const u8), (2866 as i32), ((b"WM %d ubwc bw limit 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, ubwc_bw_limit);
 };
}
 };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 2873
unsafe extern "C" fn cam_vfe_bus_update_ubwc_regs(mut wm_data: *mut cam_vfe_bus_ver2_wm_resource_data, mut reg_val_pair: *mut u32, mut i: u32, mut j: *mut u32) -> i32 {
    let mut camera_hw_version: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if (((((!(!(wm_data).is_null()))) || ((!(!(reg_val_pair).is_null()))))) || ((!(!(j).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_regs\0".as_ptr()) as *const u8), (2881 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = cam_cpas_get_cpas_hw_version((((&raw mut (camera_hw_version))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_regs\0".as_ptr()) as *const u8), (2888 as i32), ((b"Failed to get HW version rc: %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        } else {
            if ((((camera_hw_version) <= ((0 as u32)))) || (((camera_hw_version) >= ((((17301761 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_regs\0".as_ptr()) as *const u8), (2893 as i32), ((b"Invalid HW version: %d\0".as_ptr()) as *const u8), camera_hw_version);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        match ((camera_hw_version) as i128) {
            1507584 | 1507600 | 1507616 | 1507840 => '__kf_sw_1: {
                rc = cam_vfe_bus_update_ubwc_legacy_regs(wm_data, camera_hw_version, reg_val_pair, i, j);
                break '__kf_sw_1;
            },
            1528064 | 1528065 | 1528096 | 1528112 | 1462528 => '__kf_sw_1: {
                rc = cam_vfe_bus_update_ubwc_3_regs(wm_data, reg_val_pair, i, j);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_regs\0".as_ptr()) as *const u8), (2918 as i32), ((b"Failed to update ubwc regs rc:%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 2924
unsafe extern "C" fn cam_vfe_bus_update_wm(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut update_buf: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut vfe_out_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver2_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_wm_resource_data);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut reg_val_pair: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_regval_pairs: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut size: u32 = (0 as u32);
    let mut frame_inc: u32 = (0 as u32);
    let mut val: u32 = 0 as u32;
    let mut loop_size: u32 = (0 as u32);
    update_buf = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    vfe_out_data = (((*((*(update_buf)).res)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
    if (((!(!(vfe_out_data).is_null()))) || ((!(!((*(vfe_out_data)).cdm_util_ops).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (2944 as i32), ((b"Failed! Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (*(vfe_out_data)).cdm_util_ops;
    if (((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf) != ((*(vfe_out_data)).num_wm)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (2953 as i32), ((b"Failed! Invalid number buffers:%d required:%d\0".as_ptr()) as *const u8), (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).num_buf, (*(vfe_out_data)).num_wm);
 };
        return ((22 as i32)).wrapping_neg();
    }
    reg_val_pair = (((((((&raw mut (*((*(vfe_out_data)).common_data)).io_buf_update)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    io_cfg = (*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).io_cfg;
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(vfe_out_data)).num_wm))) { break '__kf_loop_1; }
            if ((((j) as u64)) >= ((116 as u64))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (2964 as i32), ((b"reg_val_pair %d exceeds the array limit %zu\0".as_ptr()) as *const u8), j, (174 as u64));
 };
                return ((12 as i32)).wrapping_neg();
            }
            wm_data = (((*((*((((&raw mut (*(vfe_out_data)).wm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_vfe_bus_ver2_wm_resource_data);
            {
                if core::hint::unlikely(((((j) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (2973 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).buffer_width_cfg;
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(wm_data)).width;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (2975 as i32), ((b"WM %d image width 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            val = ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).plane_stride;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (2979 as i32), ((b"before stride %d\0".as_ptr()) as *const u8), val);
 };
}
 };
            val = (({ let __a: u32 = ((((val).wrapping_add((((16 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((16 as i32)) as u32)));
            if ((((val) != (((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).plane_stride))) && (((val) != ((*(wm_data)).stride)))) {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (2986 as i32), ((b"Warning stride %u expected %u\0".as_ptr()) as *const u8), ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).plane_stride, val);
 };
            }
            if (((((((*(wm_data)).stride) != (val))) || ((!((*(wm_data)).init_cfg_done))))) && ((((*(wm_data)).index) >= ((((3 as i32)) as u32))))) {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((173 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (2993 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).stride;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).plane_stride;
                    }
                }
                (*(wm_data)).stride = val;
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (2996 as i32), ((b"WM %d image stride 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            }
            if ((*(wm_data)).en_ubwc) != 0 {
                if (!(!((*((*(wm_data)).hw_regs)).ubwc_regs).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (3002 as i32), ((b"No UBWC register to configure.\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (*(wm_data)).ubwc_updated {
                    (*(wm_data)).ubwc_updated = ((0 as i32)) != 0;
                    cam_vfe_bus_update_ubwc_regs(wm_data, reg_val_pair, i, (((&raw mut (j))) as *mut u32));
                }
                cam_vfe_bus_update_ubwc_meta_addr(reg_val_pair, (((&raw mut (j))) as *mut u32), (*((*(wm_data)).hw_regs)).ubwc_regs, (*((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize)));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (3018 as i32), ((b"WM %d ubwc meta addr 0x%llx\0".as_ptr()) as *const u8), (*(wm_data)).index, (*((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize)));
 };
}
 };
            }
            if ((*(wm_data)).en_ubwc) != 0 {
                frame_inc = (({ let __a: u32 = ((((((((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).plane_stride).wrapping_mul(((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).slice_height))).wrapping_add((((4096 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((4096 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((4096 as i32)) as u32)));
                { let __old = frame_inc; let __nv = __old.wrapping_add(((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).meta_size); frame_inc = __nv; __nv };
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (3030 as i32), ((b"WM %d frm %d: ht: %d stride %d meta: %d\0".as_ptr()) as *const u8), (*(wm_data)).index, frame_inc, ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).slice_height, ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).plane_stride, ((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).meta_size);
 };
}
 };
            } else {
                frame_inc = ((((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).plane_stride).wrapping_mul(((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).slice_height));
            }
            if (((*(wm_data)).index) < ((((3 as i32)) as u32))) {
                loop_size = (((*(wm_data)).irq_subsample_period).wrapping_add((((1 as i32)) as u32)));
            } else {
                loop_size = (((1 as i32)) as u32);
            }
            {
                k = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((k) < (loop_size))) { break '__kf_loop_2; }
                    if ((*(wm_data)).en_ubwc) != 0 {
                        if core::hint::unlikely(((((j) as u64)) >= ((173 as u64)))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (3049 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                        } else {
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).image_addr;
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((((((*((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize))).wrapping_add(((((*((((&raw mut (*(io_cfg)).planes)) as *mut cam_plane_cfg)).wrapping_offset((i) as isize))).meta_size) as u64)))).wrapping_add(((((k).wrapping_mul(frame_inc))) as u64)))) as u32);
                        }
                    } else {
                        if core::hint::unlikely(((((j) as u64)) >= ((173 as u64)))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (3055 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                        } else {
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).image_addr;
                            (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (((((((*((*(cam_isp_hw_get_cmd_update::__fld_get_wm_update(((update_buf) as *const cam_isp_hw_get_cmd_update)))).image_buf).wrapping_offset((i) as isize))).wrapping_add((((*(wm_data)).offset) as u64)))).wrapping_add(((((k).wrapping_mul(frame_inc))) as u64)))) as u32);
                        }
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (3057 as i32), ((b"WM %d image address 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
                }
            }
            {
                if core::hint::unlikely(((((j) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (3062 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).frame_inc;
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = frame_inc;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (3064 as i32), ((b"WM %d frame_inc %d\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(reg_val_pair).wrapping_offset((((j).wrapping_sub((((1 as i32)) as u32)))) as isize)));
 };
}
 };
            {
                if core::hint::unlikely(((((j) as u64)) >= ((173 as u64)))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (3071 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                } else {
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).cfg;
                    (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*(wm_data)).en_cfg;
                }
            }
            if (!((*(wm_data)).init_cfg_done)) {
                (*(wm_data)).init_cfg_done = ((1 as i32)) != 0;
            }
        }
    }
    num_regval_pairs = { let __a: u32 = j; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (num_regval_pairs) != 0 {
        size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_regval_pairs);
        if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(update_buf)).cmd).size)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (3088 as i32), ((b"Failed! Buf size:%d insufficient, expected size:%d\0".as_ptr()) as *const u8), ((*(update_buf)).cmd).size, size);
 };
            return ((12 as i32)).wrapping_neg();
        }
        (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(update_buf)).cmd).cmd_buf_addr, num_regval_pairs, reg_val_pair);
        ((*(update_buf)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    } else {
        ((*(update_buf)).cmd).used_bytes = (0 as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_wm\0".as_ptr()) as *const u8), (3102 as i32), ((b"No reg val pairs. num_wms: %u\0".as_ptr()) as *const u8), (*(vfe_out_data)).num_wm);
 };
}
 };
    }
    return (0 as i32);
}

// source line 3108
unsafe extern "C" fn cam_vfe_bus_update_hfr(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut update_hfr: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut vfe_out_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver2_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_wm_resource_data);
    let mut hfr_cfg: *mut cam_isp_port_hfr_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_port_hfr_config);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut reg_val_pair: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_regval_pairs: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut size: u32 = (0 as u32);
    update_hfr = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    vfe_out_data = (((*((*(update_hfr)).res)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
    if (((!(!(vfe_out_data).is_null()))) || ((!(!((*(vfe_out_data)).cdm_util_ops).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3126 as i32), ((b"Failed! Invalid data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (*(vfe_out_data)).cdm_util_ops;
    reg_val_pair = (((((((&raw mut (*((*(vfe_out_data)).common_data)).io_buf_update)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    hfr_cfg = (((*(update_hfr)).data) as *mut cam_isp_port_hfr_config);
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(vfe_out_data)).num_wm))) { break '__kf_loop_1; }
            if ((((j) as u64)) >= ((116 as u64))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3139 as i32), ((b"reg_val_pair %d exceeds the array limit %zu\0".as_ptr()) as *const u8), j, (174 as u64));
 };
                return ((12 as i32)).wrapping_neg();
            }
            wm_data = (((*((*((((&raw mut (*(vfe_out_data)).wm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_vfe_bus_ver2_wm_resource_data);
            if (((((*(wm_data)).index) <= ((((2 as i32)) as u32)))) && (((core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_period)) as *const u32)) > ((((3 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3148 as i32), ((b"RDI doesn't support irq subsample period %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_period)) as *const u32));
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (((((*(wm_data)).framedrop_pattern) != (core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_pattern)) as *const u32)))) || ((!((*(wm_data)).hfr_cfg_done)))) {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((173 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3158 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).framedrop_pattern;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_pattern)) as *const u32);
                    }
                }
                (*(wm_data)).framedrop_pattern = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_pattern)) as *const u32);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3161 as i32), ((b"WM %d framedrop pattern 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).framedrop_pattern);
 };
}
 };
            }
            if (((((*(wm_data)).framedrop_period) != (core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_period)) as *const u32)))) || ((!((*(wm_data)).hfr_cfg_done)))) {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((173 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3169 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).framedrop_period;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_period)) as *const u32);
                    }
                }
                (*(wm_data)).framedrop_period = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).framedrop_period)) as *const u32);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3172 as i32), ((b"WM %d framedrop period 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).framedrop_period);
 };
}
 };
            }
            if (((((*(wm_data)).irq_subsample_period) != (core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_period)) as *const u32)))) || ((!((*(wm_data)).hfr_cfg_done)))) {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((173 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3180 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).irq_subsample_period;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_period)) as *const u32);
                    }
                }
                (*(wm_data)).irq_subsample_period = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_period)) as *const u32);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3184 as i32), ((b"WM %d irq subsample period 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).irq_subsample_period);
 };
}
 };
            }
            if (((((*(wm_data)).irq_subsample_pattern) != (core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_pattern)) as *const u32)))) || ((!((*(wm_data)).hfr_cfg_done)))) {
                {
                    if core::hint::unlikely(((((j) as u64)) >= ((173 as u64)))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3192 as i32), ((b"Exceed buf size %u when adding reg/val at index %u and %u\0".as_ptr()) as *const u8), (174 as u64), j, ((j).wrapping_add((((1 as i32)) as u32))));
 };
                    } else {
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((*(wm_data)).hw_regs)).irq_subsample_pattern;
                        (*(reg_val_pair).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_pattern)) as *const u32);
                    }
                }
                (*(wm_data)).irq_subsample_pattern = core::ptr::read_unaligned(((&raw mut (*(hfr_cfg)).subsample_pattern)) as *const u32);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3196 as i32), ((b"WM %d irq subsample pattern 0x%x\0".as_ptr()) as *const u8), (*(wm_data)).index, (*(wm_data)).irq_subsample_pattern);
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
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3214 as i32), ((b"Failed! Buf size:%d insufficient, expected size:%d\0".as_ptr()) as *const u8), ((*(update_hfr)).cmd).size, size);
 };
            return ((12 as i32)).wrapping_neg();
        }
        (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(update_hfr)).cmd).cmd_buf_addr, num_regval_pairs, reg_val_pair);
        ((*(update_hfr)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    } else {
        ((*(update_hfr)).cmd).used_bytes = (0 as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_hfr\0".as_ptr()) as *const u8), (3228 as i32), ((b"No reg val pairs. num_wms: %u\0".as_ptr()) as *const u8), (*(vfe_out_data)).num_wm);
 };
}
 };
    }
    return (0 as i32);
}

// source line 3234
unsafe extern "C" fn cam_vfe_bus_update_ubwc_config(mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut update_ubwc: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut vfe_out_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver2_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_wm_resource_data);
    let mut ubwc_plane_cfg: *mut cam_ubwc_plane_cfg_v1 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ubwc_plane_cfg_v1);
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
        wm_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_wm_resource_data);
        ubwc_plane_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ubwc_plane_cfg_v1);
        rc = (0 as i32);
        if (!(!(cmd_args).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_config\0".as_ptr()) as *const u8), (3244 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        update_ubwc = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
        vfe_out_data = (((*((*(update_ubwc)).res)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
        if (((!(!(vfe_out_data).is_null()))) || ((!(!((*(vfe_out_data)).cdm_util_ops).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_config\0".as_ptr()) as *const u8), (3255 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ubwc_plane_cfg = (((*(update_ubwc)).data) as *mut cam_ubwc_plane_cfg_v1);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(vfe_out_data)).num_wm))) { break '__kf_loop_1; }
                wm_data = (((*((*((((&raw mut (*(vfe_out_data)).wm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_vfe_bus_ver2_wm_resource_data);
                if ((i) > ((0 as u32))) {
                    { let __old = ubwc_plane_cfg; let __nv = (__old).wrapping_offset(1); ubwc_plane_cfg = __nv; __old };
                }
                if (!(!((*((*(wm_data)).hw_regs)).ubwc_regs).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_config\0".as_ptr()) as *const u8), (3270 as i32), ((b"No UBWC register to configure.\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (!(((*(wm_data)).en_ubwc) != 0)) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_config\0".as_ptr()) as *const u8), (3276 as i32), ((b"UBWC Disabled\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (((((*(wm_data)).packer_cfg) != ((*(ubwc_plane_cfg)).packer_config))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).packer_cfg = (*(ubwc_plane_cfg)).packer_config;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((!(((*(wm_data)).is_dual) != 0))) && ((((((*(wm_data)).tile_cfg) != ((*(ubwc_plane_cfg)).tile_config))) || ((!((*(wm_data)).init_cfg_done)))))) {
                    (*(wm_data)).tile_cfg = (*(ubwc_plane_cfg)).tile_config;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((!(((*(wm_data)).is_dual) != 0))) && ((((((*(wm_data)).h_init) != ((*(ubwc_plane_cfg)).h_init))) || ((!((*(wm_data)).init_cfg_done)))))) {
                    (*(wm_data)).h_init = (*(ubwc_plane_cfg)).h_init;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).v_init) != ((*(ubwc_plane_cfg)).v_init))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).v_init = (*(ubwc_plane_cfg)).v_init;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).ubwc_meta_stride) != ((*(ubwc_plane_cfg)).meta_stride))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).ubwc_meta_stride = (*(ubwc_plane_cfg)).meta_stride;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).ubwc_mode_cfg_0) != ((*(ubwc_plane_cfg)).mode_config_0))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).ubwc_mode_cfg_0 = (*(ubwc_plane_cfg)).mode_config_0;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).ubwc_mode_cfg_1) != ((*(ubwc_plane_cfg)).mode_config_1))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).ubwc_mode_cfg_1 = (*(ubwc_plane_cfg)).mode_config_1;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).ubwc_meta_offset) != ((*(ubwc_plane_cfg)).meta_offset))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).ubwc_meta_offset = (*(ubwc_plane_cfg)).meta_offset;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 3343
unsafe extern "C" fn cam_vfe_bus_update_ubwc_config_v2(mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut update_ubwc: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut vfe_out_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver2_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_wm_resource_data);
    let mut ubwc_generic_cfg: *mut cam_vfe_generic_ubwc_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_ubwc_config);
    let mut ubwc_generic_plane_cfg: *mut cam_vfe_generic_ubwc_plane_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_ubwc_plane_config);
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
        wm_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_wm_resource_data);
        ubwc_generic_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_ubwc_config);
        ubwc_generic_plane_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_generic_ubwc_plane_config);
        rc = (0 as i32);
        if (!(!(cmd_args).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_config_v2\0".as_ptr()) as *const u8), (3354 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        update_ubwc = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
        vfe_out_data = (((*((*(update_ubwc)).res)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
        if (((!(!(vfe_out_data).is_null()))) || ((!(!((*(vfe_out_data)).cdm_util_ops).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_config_v2\0".as_ptr()) as *const u8), (3365 as i32), ((b"Invalid data\0".as_ptr()) as *const u8));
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
                wm_data = (((*((*((((&raw mut (*(vfe_out_data)).wm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_vfe_bus_ver2_wm_resource_data);
                ubwc_generic_plane_cfg = (((((((&raw mut (*(ubwc_generic_cfg)).ubwc_plane_cfg)) as *mut cam_vfe_generic_ubwc_plane_config)).wrapping_offset((i) as isize))) as *mut cam_vfe_generic_ubwc_plane_config);
                if (!(!((*((*(wm_data)).hw_regs)).ubwc_regs).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_config_v2\0".as_ptr()) as *const u8), (3380 as i32), ((b"No UBWC register to configure.\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (!(((*(wm_data)).en_ubwc) != 0)) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_ubwc_config_v2\0".as_ptr()) as *const u8), (3386 as i32), ((b"UBWC Disabled\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (((((*(wm_data)).packer_cfg) != ((*(ubwc_generic_plane_cfg)).packer_config))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).packer_cfg = (*(ubwc_generic_plane_cfg)).packer_config;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((!(((*(wm_data)).is_dual) != 0))) && ((((((*(wm_data)).tile_cfg) != ((*(ubwc_generic_plane_cfg)).tile_config))) || ((!((*(wm_data)).init_cfg_done)))))) {
                    (*(wm_data)).tile_cfg = (*(ubwc_generic_plane_cfg)).tile_config;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((!(((*(wm_data)).is_dual) != 0))) && ((((((*(wm_data)).h_init) != ((*(ubwc_generic_plane_cfg)).h_init))) || ((!((*(wm_data)).init_cfg_done)))))) {
                    (*(wm_data)).h_init = (*(ubwc_generic_plane_cfg)).h_init;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).v_init) != ((*(ubwc_generic_plane_cfg)).v_init))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).v_init = (*(ubwc_generic_plane_cfg)).v_init;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).ubwc_meta_stride) != ((*(ubwc_generic_plane_cfg)).meta_stride))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).ubwc_meta_stride = (*(ubwc_generic_plane_cfg)).meta_stride;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).ubwc_mode_cfg_0) != ((*(ubwc_generic_plane_cfg)).mode_config_0))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).ubwc_mode_cfg_0 = (*(ubwc_generic_plane_cfg)).mode_config_0;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).ubwc_mode_cfg_1) != ((*(ubwc_generic_plane_cfg)).mode_config_1))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).ubwc_mode_cfg_1 = (*(ubwc_generic_plane_cfg)).mode_config_1;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).ubwc_meta_offset) != ((*(ubwc_generic_plane_cfg)).meta_offset))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).ubwc_meta_offset = (*(ubwc_generic_plane_cfg)).meta_offset;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).ubwc_lossy_threshold_0) != ((*(ubwc_generic_plane_cfg)).lossy_threshold_0))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).ubwc_lossy_threshold_0 = (*(ubwc_generic_plane_cfg)).lossy_threshold_0;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).ubwc_lossy_threshold_1) != ((*(ubwc_generic_plane_cfg)).lossy_threshold_1))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).ubwc_lossy_threshold_1 = (*(ubwc_generic_plane_cfg)).lossy_threshold_1;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
                if (((((*(wm_data)).ubwc_bandwidth_limit) != ((*(ubwc_generic_plane_cfg)).bandwidth_limit))) || ((!((*(wm_data)).init_cfg_done)))) {
                    (*(wm_data)).ubwc_bandwidth_limit = (*(ubwc_generic_plane_cfg)).bandwidth_limit;
                    (*(wm_data)).ubwc_updated = ((1 as i32)) != 0;
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 3481
unsafe extern "C" fn cam_vfe_bus_update_stripe_cfg(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_ver2_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_priv);
    let mut stripe_args: *mut cam_isp_hw_dual_isp_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_dual_isp_update_args);
    let mut vfe_out_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver2_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_wm_resource_data);
    let mut stripe_config: *mut cam_isp_dual_stripe_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_dual_stripe_config);
    let mut outport_id: u32 = 0 as u32;
    let mut ports_plane_idx: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    bus_priv = ((r#priv) as *mut cam_vfe_bus_ver2_priv);
    stripe_args = ((cmd_args) as *mut cam_isp_hw_dual_isp_update_args);
    vfe_out_data = (((*((*(stripe_args)).res)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
    if (!(!(vfe_out_data).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_update_stripe_cfg\0".as_ptr()) as *const u8), (3498 as i32), ((b"Failed! Invalid data\0".as_ptr()) as *const u8));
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
            wm_data = (((*((*((((&raw mut (*(vfe_out_data)).wm_res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_priv) as *mut cam_vfe_bus_ver2_wm_resource_data);
            stripe_config = (((((((&raw mut (*((*(stripe_args)).dual_cfg)).stripes_flex)) as *mut cam_isp_dual_stripe_config)).wrapping_offset((((ports_plane_idx).wrapping_add(i))) as isize))) as *mut cam_isp_dual_stripe_config);
            (*(wm_data)).width = (*(stripe_config)).width;
            (*(wm_data)).offset = (*(stripe_config)).offset;
            (*(wm_data)).tile_cfg = (*(stripe_config)).tileconfig;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_update_stripe_cfg\0".as_ptr()) as *const u8), (3519 as i32), ((b"id:%x wm:%d width:0x%x offset:%x tilecfg:%x\0".as_ptr()) as *const u8), (*((*(stripe_args)).res)).res_id, i, (*(wm_data)).width, (*(wm_data)).offset, (*(wm_data)).tile_cfg);
 };
}
 };
        }
    }
    return (0 as i32);
}

// source line 3525
unsafe extern "C" fn cam_vfe_bus_start_hw(mut hw_priv: *mut core::ffi::c_void, mut start_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return cam_vfe_bus_start_vfe_out(((hw_priv) as *mut cam_isp_resource_node));
}

// source line 3531
unsafe extern "C" fn cam_vfe_bus_stop_hw(mut hw_priv: *mut core::ffi::c_void, mut stop_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return cam_vfe_bus_stop_vfe_out(((hw_priv) as *mut cam_isp_resource_node));
}

// source line 3537
unsafe extern "C" fn cam_vfe_bus_init_hw(mut hw_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_ver2_priv = ((hw_priv) as *mut cam_vfe_bus_ver2_priv);
    let mut top_irq_reg_mask: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    if (!(!(bus_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_init_hw\0".as_ptr()) as *const u8), (3544 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(bus_priv)).common_data).hw_init {
        return (0 as i32);
    }
    (*((((&raw mut (top_irq_reg_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((1 as i32)) << (((*(bus_priv)).top_irq_shift) as u32))) as u32);
    (*(bus_priv)).irq_handle = cam_irq_controller_subscribe_irq(((*(bus_priv)).common_data).vfe_irq_controller, (((2 as i32)) as u32), (((&raw mut (top_irq_reg_mask))) as *mut u32), ((bus_priv) as *mut core::ffi::c_void), Some(cam_vfe_bus_ver2_handle_irq), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32));
    if (((*(bus_priv)).irq_handle) < ((1 as i32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_init_hw\0".as_ptr()) as *const u8), (3565 as i32), ((b"Failed to subscribe BUS IRQ\0".as_ptr()) as *const u8));
 };
        (*(bus_priv)).irq_handle = (0 as i32);
        return ((14 as i32)).wrapping_neg();
    }
    if (((*(bus_priv)).tasklet_info) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        (*(bus_priv)).error_irq_handle = cam_irq_controller_subscribe_irq(((*(bus_priv)).common_data).bus_irq_controller, (0 as u32), (((&raw mut (bus_error_irq_mask))) as *mut u32), ((bus_priv) as *mut core::ffi::c_void), Some(cam_vfe_bus_error_irq_top_half), Some(cam_vfe_bus_err_bottom_half), (*(bus_priv)).tasklet_info, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
        if (((*(bus_priv)).error_irq_handle) < ((1 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_init_hw\0".as_ptr()) as *const u8), (3584 as i32), ((b"Failed to subscribe BUS error IRQ %d\0".as_ptr()) as *const u8), (*(bus_priv)).error_irq_handle);
 };
            (*(bus_priv)).error_irq_handle = (0 as i32);
            return ((14 as i32)).wrapping_neg();
        }
    }
    cam_io_w_mb((((130 as i32)) as u32), (((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).debug_status_cfg) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).addr_sync_frame_hdr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1048575 as i32)) as u32), (((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((8204 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((8476 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((16777215 as i32)) as u32), (((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).addr_sync_no_sync) as isize) as *mut core::ffi::c_void));
    ((*(bus_priv)).common_data).hw_init = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 3614
unsafe extern "C" fn cam_vfe_bus_deinit_hw(mut hw_priv: *mut core::ffi::c_void, mut deinit_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_ver2_priv = ((hw_priv) as *mut cam_vfe_bus_ver2_priv);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    if (!(!(bus_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_deinit_hw\0".as_ptr()) as *const u8), (3622 as i32), ((b"Error: Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(bus_priv)).common_data).hw_init)) {
        return (0 as i32);
    }
    if ((*(bus_priv)).error_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq(((*(bus_priv)).common_data).bus_irq_controller, (((*(bus_priv)).error_irq_handle) as u32));
        (*(bus_priv)).error_irq_handle = (0 as i32);
    }
    if ((*(bus_priv)).irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq(((*(bus_priv)).common_data).vfe_irq_controller, (((*(bus_priv)).irq_handle) as u32));
        (*(bus_priv)).irq_handle = (0 as i32);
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

// source line 3656
unsafe extern "C" fn __cam_vfe_bus_process_cmd(mut r#priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return cam_vfe_bus_process_cmd(((r#priv) as *mut cam_isp_resource_node), cmd_type, cmd_args, arg_size);
}

// source line 3662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_bus_dump_wm_data(mut r#priv: *mut core::ffi::c_void, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut bus_priv: *mut cam_vfe_bus_ver2_priv = ((r#priv) as *mut cam_vfe_bus_ver2_priv);
    let mut event_info: *mut cam_isp_hw_event_info = ((cmd_args) as *mut cam_isp_hw_event_info);
    let mut rsrc_node: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rsrc_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut wm_data: *mut cam_vfe_bus_ver2_wm_resource_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_wm_resource_data);
    let mut i: i32 = 0 as i32;
    let mut wm_idx: i32 = 0 as i32;
    let mut vfe_out_res_id: u32 = cam_vfe_bus_get_out_res_id((*(event_info)).res_id);
    if ((vfe_out_res_id) >= ((((23 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_dump_wm_data\0".as_ptr()) as *const u8), (3676 as i32), ((b"Unsupported res_id: %u\0".as_ptr()) as *const u8), vfe_out_res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rsrc_node = (((((((&raw mut (*(bus_priv)).vfe_out)) as *mut cam_isp_resource_node)).wrapping_offset((vfe_out_res_id) as isize))) as *mut cam_isp_resource_node);
    rsrc_data = (((*(rsrc_node)).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rsrc_data)).num_wm))) { break '__kf_loop_1; }
            wm_idx = cam_vfe_bus_get_wm_idx(vfe_out_res_id, ((i) as u32));
            if ((((wm_idx) < ((0 as i32)))) || (((((wm_idx) as u32)) >= ((*(bus_priv)).num_client)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_dump_wm_data\0".as_ptr()) as *const u8), (3686 as i32), ((b"Unsupported VFE out %d\0".as_ptr()) as *const u8), vfe_out_res_id);
 };
                return ((22 as i32)).wrapping_neg();
            }
            wm_data = ((((*((((&raw mut (*(bus_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((wm_idx) as isize))).res_priv) as *mut cam_vfe_bus_ver2_wm_resource_data);
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_dump_wm_data\0".as_ptr()) as *const u8), (3698 as i32), ((b"VFE:%d WM:%d width:%u height:%u stride:%u x_init:%u en_cfg:%u acquired width:%u height:%u\0".as_ptr()) as *const u8), (*((*(wm_data)).common_data)).core_index, wm_idx, (*(wm_data)).width, (*(wm_data)).height, (*(wm_data)).stride, (*(wm_data)).h_init, (*(wm_data)).en_cfg, (*(wm_data)).acquired_width, (*(wm_data)).acquired_height);
 };
        }
    }
    return (0 as i32);
}

// source line 3703
unsafe extern "C" fn cam_vfe_bus_get_res_for_mid(mut bus_priv: *mut cam_vfe_bus_ver2_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut out_data: *mut cam_vfe_bus_ver2_vfe_out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
    let mut cmd_update: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut get_res: *mut cam_isp_hw_get_res_for_mid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_res_for_mid);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    '__lbl_end: {
        out_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_vfe_out_data);
        cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
        get_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_res_for_mid);
        get_res = (((*(cmd_update)).data) as *mut cam_isp_hw_get_res_for_mid);
        if (!(!(get_res).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_get_res_for_mid\0".as_ptr()) as *const u8), (3715 as i32), ((b"invalid get resource for mid paramas\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_priv)).num_out))) { break '__kf_loop_1; }
                out_data = ((((*((((&raw mut (*(bus_priv)).vfe_out)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_priv) as *mut cam_vfe_bus_ver2_vfe_out_data);
                if (!(!(out_data).is_null())) {
                    continue '__kf_loop_1;
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((4 as i32)))) { break '__kf_loop_2; }
                        if (((*((((&raw mut (*(out_data)).mid)) as *mut u32)).wrapping_offset((j) as isize))) == ((*(get_res)).mid)) {
                            break '__lbl_end;
                        }
                    }
                }
            }
        }
        if ((((i) as u32)) == ((*(bus_priv)).num_out)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_get_res_for_mid\0".as_ptr()) as *const u8), (3735 as i32), ((b"mid:%d does not match with any out resource\0".as_ptr()) as *const u8), (*(get_res)).mid);
 };
            (*(get_res)).out_res_id = (0 as u32);
            return ((22 as i32)).wrapping_neg();
        }
    } // label: end
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_vfe_bus_get_res_for_mid\0".as_ptr()) as *const u8), (3742 as i32), ((b"match mid :%d  out resource:0x%x found\0".as_ptr()) as *const u8), (*(get_res)).mid, ((*((((&raw mut (*(bus_priv)).vfe_out)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id);
 };
    (*(get_res)).out_res_id = ((*((((&raw mut (*(bus_priv)).vfe_out)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id;
    return (0 as i32);
    0 as i32
}

// source line 3747
unsafe extern "C" fn cam_vfe_bus_process_cmd(mut r#priv: *mut cam_isp_resource_node, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut bus_priv: *mut cam_vfe_bus_ver2_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_priv);
    let mut top_mask_0: u32 = (0 as u32);
    let mut vfe_bus_cap: *mut cam_isp_hw_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_cap);
    if (((!(!(r#priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_process_cmd\0".as_ptr()) as *const u8), (3758 as i32), ((b"Invalid input arguments\0".as_ptr()) as *const u8));
 };
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        1 => '__kf_sw_1: {
            rc = cam_vfe_bus_update_wm(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            rc = cam_vfe_bus_update_hfr(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            rc = cam_vfe_bus_get_secure_mode(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            rc = cam_vfe_bus_update_stripe_cfg(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            bus_priv = ((r#priv) as *mut cam_vfe_bus_ver2_priv);
            if ((*(bus_priv)).error_irq_handle) != 0 {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_process_cmd\0".as_ptr()) as *const u8), (3778 as i32), ((b"Mask off bus error irq handler\0".as_ptr()) as *const u8));
 };
}
 };
                rc = cam_irq_controller_unsubscribe_irq(((*(bus_priv)).common_data).bus_irq_controller, (((*(bus_priv)).error_irq_handle) as u32));
                (*(bus_priv)).error_irq_handle = (0 as i32);
            }
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            rc = cam_vfe_bus_update_ubwc_config(cmd_args);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            rc = cam_vfe_bus_dump_wm_data(((r#priv) as *mut core::ffi::c_void), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            rc = cam_vfe_bus_update_ubwc_config_v2(cmd_args);
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            bus_priv = ((r#priv) as *mut cam_vfe_bus_ver2_priv);
            top_mask_0 = cam_io_r_mb((((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).top_irq_mask_0) as isize) as *mut core::ffi::c_void));
            { let __old = top_mask_0; let __nv = (__old | ((((((1 as i32)) << (((*(bus_priv)).top_irq_shift) as u32))) as u32))); top_mask_0 = __nv; __nv };
            cam_io_w_mb(top_mask_0, (((((*(bus_priv)).common_data).mem_base) as *mut u8).wrapping_offset(((*(((*(bus_priv)).common_data).common_reg)).top_irq_mask_0) as isize) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        38 => '__kf_sw_1: {
            bus_priv = ((r#priv) as *mut cam_vfe_bus_ver2_priv);
            rc = cam_vfe_bus_get_res_for_mid(bus_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        44 => '__kf_sw_1: {
            bus_priv = ((r#priv) as *mut cam_vfe_bus_ver2_priv);
            vfe_bus_cap = ((cmd_args) as *mut cam_isp_hw_cap);
            (*(vfe_bus_cap)).max_out_res_type = (*(bus_priv)).max_out_res;
            (*(vfe_bus_cap)).support_consumed_addr = ((*(bus_priv)).common_data).support_consumed_addr;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_bus_process_cmd\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_vfe_bus_process_cmd\0".as_ptr()) as *const u8), (3816 as i32), ((b"Invalid camif process command:%d\0".as_ptr()) as *const u8), cmd_type);
 };
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 3823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_bus_ver2_init(mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut bus_hw_info: *mut core::ffi::c_void, mut vfe_irq_controller: *mut core::ffi::c_void, mut vfe_bus: *mut *mut cam_vfe_bus) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut bus_priv: *mut cam_vfe_bus_ver2_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_priv);
    let mut vfe_bus_local: *mut cam_vfe_bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus);
    let mut ver2_hw_info: *mut cam_vfe_bus_ver2_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_hw_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_end: {
        '__lbl_free_bus_local: {
            '__lbl_free_bus_priv: {
                '__lbl_deinit_wm: {
                    '__lbl_deinit_comp_grp: {
                        '__lbl_deinit_vfe_out: {
                            rc = (0 as i32);
                            bus_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_priv);
                            ver2_hw_info = ((bus_hw_info) as *mut cam_vfe_bus_ver2_hw_info);
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver2_init\0".as_ptr()) as *const u8), (3835 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
                            if (((((((!(!(soc_info).is_null()))) || ((!(!(hw_intf).is_null()))))) || ((!(!(bus_hw_info).is_null()))))) || ((!(!(vfe_irq_controller).is_null())))) {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_init\0".as_ptr()) as *const u8), (3840 as i32), ((b"Inval_prms soc_info:%pK hw_intf:%pK hw_info%pK\0".as_ptr()) as *const u8), soc_info, hw_intf, bus_hw_info);
 };
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_init\0".as_ptr()) as *const u8), (3841 as i32), ((b"controller: %pK\0".as_ptr()) as *const u8), vfe_irq_controller);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            vfe_bus_local = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((128u64), (3264 as u32), ((b"cam_vfe_bus_ver2_init\0".as_ptr()) as *const u8), (3846 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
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
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver2_init\0".as_ptr()) as *const u8), (3848 as i32), ((b"Failed to alloc for vfe_bus\0".as_ptr()) as *const u8));
 };
}
 };
                                rc = ((12 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            bus_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((42648u64), (3264 as u32), ((b"cam_vfe_bus_ver2_init\0".as_ptr()) as *const u8), (3854 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((42648u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((42648u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_vfe_bus_ver2_priv);
                            if (!(!(bus_priv).is_null())) {
                                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver2_init\0".as_ptr()) as *const u8), (3856 as i32), ((b"Failed to alloc for vfe_bus_priv\0".as_ptr()) as *const u8));
 };
}
 };
                                rc = ((12 as i32)).wrapping_neg();
                                break '__lbl_free_bus_local;
                            }
                            (*(vfe_bus_local)).bus_priv = ((bus_priv) as *mut core::ffi::c_void);
                            (*(bus_priv)).num_client = (*(ver2_hw_info)).num_client;
                            (*(bus_priv)).num_out = (*(ver2_hw_info)).num_out;
                            (*(bus_priv)).top_irq_shift = (*(ver2_hw_info)).top_irq_shift;
                            (*(bus_priv)).max_out_res = (*(ver2_hw_info)).max_out_res;
                            ((*(bus_priv)).common_data).num_sec_out = (0 as u32);
                            ((*(bus_priv)).common_data).secure_mode = (0 as u32);
                            ((*(bus_priv)).common_data).core_index = (*(soc_info)).index;
                            ((*(bus_priv)).common_data).mem_base = (if (((!(!(soc_info).is_null()))) || ((((0 as u32)) >= ((*(soc_info)).num_reg_map)))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base });
                            ((*(bus_priv)).common_data).hw_intf = hw_intf;
                            ((*(bus_priv)).common_data).vfe_irq_controller = vfe_irq_controller;
                            ((*(bus_priv)).common_data).common_reg = (((&raw mut (*(ver2_hw_info)).common_reg)) as *mut cam_vfe_bus_ver2_reg_offset_common);
                            ((*(bus_priv)).common_data).addr_no_sync = (((16777215 as i32)) as u32);
                            ((*(bus_priv)).common_data).hw_init = ((0 as i32)) != 0;
                            ((*(bus_priv)).common_data).support_consumed_addr = (*(ver2_hw_info)).support_consumed_addr;
                            ((*(bus_priv)).common_data).disable_ubwc_comp = ((0 as i32)) != 0;
                            {
                                __mutex_init((((&raw mut ((*(bus_priv)).common_data).bus_mutex)) as *mut mutex), ((b"&bus_priv->common_data.bus_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                            }
                            rc = cam_irq_controller_init((((&raw const (drv_name))) as *const u8), ((*(bus_priv)).common_data).mem_base, (((&raw mut ((*(ver2_hw_info)).common_reg).irq_reg_info)) as *mut cam_irq_controller_reg_info), (((&raw mut ((*(bus_priv)).common_data).bus_irq_controller)) as *mut *mut core::ffi::c_void));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_init\0".as_ptr()) as *const u8), (3887 as i32), ((b"cam_irq_controller_init failed\0".as_ptr()) as *const u8));
 };
                                break '__lbl_free_bus_priv;
                            }
                            INIT_LIST_HEAD((((&raw mut (*(bus_priv)).free_comp_grp)) as *mut list_head));
                            INIT_LIST_HEAD((((&raw mut (*(bus_priv)).free_dual_comp_grp)) as *mut list_head));
                            INIT_LIST_HEAD((((&raw mut (*(bus_priv)).used_comp_grp)) as *mut list_head));
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as u32)) < ((*(bus_priv)).num_client))) { break '__kf_loop_1; }
                                    rc = cam_vfe_bus_init_wm_resource(((i) as u32), bus_priv, ((bus_hw_info) as *mut cam_vfe_bus_ver2_hw_info), (((((((&raw mut (*(bus_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_init\0".as_ptr()) as *const u8), (3899 as i32), ((b"Init WM failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__lbl_deinit_wm;
                                    }
                                }
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((12 as i32)))) { break '__kf_loop_2; }
                                    rc = cam_vfe_bus_init_comp_grp(((i) as u32), bus_priv, ((bus_hw_info) as *mut cam_vfe_bus_ver2_hw_info), (((((((&raw mut (*(bus_priv)).comp_grp)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_init\0".as_ptr()) as *const u8), (3908 as i32), ((b"Init Comp Grp failed rc=%d\0".as_ptr()) as *const u8), rc);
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
                                    if !(((((i) as u32)) < ((*(bus_priv)).num_out))) { break '__kf_loop_3; }
                                    rc = cam_vfe_bus_init_vfe_out_resource(((i) as u32), bus_priv, ((bus_hw_info) as *mut cam_vfe_bus_ver2_hw_info));
                                    if ((rc) < ((0 as i32))) {
                                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_init\0".as_ptr()) as *const u8), (3917 as i32), ((b"Init VFE Out failed rc=%d\0".as_ptr()) as *const u8), rc);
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
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((256 as i32)))) { break '__kf_loop_4; }
                                    INIT_LIST_HEAD((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_vfe_bus_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
                                    list_add_tail((((&raw mut ((*((((&raw mut ((*(bus_priv)).common_data).evt_payload)) as *mut cam_vfe_bus_irq_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut ((*(bus_priv)).common_data).free_payload_list)) as *mut list_head));
                                }
                            }
                            ((*(vfe_bus_local)).hw_ops).reserve = Some(cam_vfe_bus_acquire_vfe_out);
                            ((*(vfe_bus_local)).hw_ops).release = Some(cam_vfe_bus_release_vfe_out);
                            ((*(vfe_bus_local)).hw_ops).start = Some(cam_vfe_bus_start_hw);
                            ((*(vfe_bus_local)).hw_ops).stop = Some(cam_vfe_bus_stop_hw);
                            ((*(vfe_bus_local)).hw_ops).init = Some(cam_vfe_bus_init_hw);
                            ((*(vfe_bus_local)).hw_ops).deinit = Some(cam_vfe_bus_deinit_hw);
                            (*(vfe_bus_local)).top_half_handler = Some(cam_vfe_bus_ver2_handle_irq);
                            (*(vfe_bus_local)).bottom_half_handler = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
                            ((*(vfe_bus_local)).hw_ops).process_cmd = Some(__cam_vfe_bus_process_cmd);
                            (*(vfe_bus)) = vfe_bus_local;
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_bus_ver2_init\0".as_ptr()) as *const u8), (3942 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
                            return rc;
                        } // label: deinit_vfe_out
                        {
                            { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                            let mut __kf_first_5: bool = true;
                            '__kf_loop_5: loop {
                                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                                if !(((i) >= ((0 as i32)))) { break '__kf_loop_5; }
                                cam_vfe_bus_deinit_vfe_out_resource((((((((&raw mut (*(bus_priv)).vfe_out)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                            }
                        }
                    } // label: deinit_comp_grp
                    if ((i) < ((0 as i32))) {
                        i = (12 as i32);
                    }
                    {
                        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                        let mut __kf_first_6: bool = true;
                        '__kf_loop_6: loop {
                            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                            if !(((i) >= ((0 as i32)))) { break '__kf_loop_6; }
                            cam_vfe_bus_deinit_comp_grp((((((((&raw mut (*(bus_priv)).comp_grp)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                        }
                    }
                } // label: deinit_wm
                if ((i) < ((0 as i32))) {
                    i = (((*(bus_priv)).num_client) as i32);
                }
                {
                    { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                    let mut __kf_first_7: bool = true;
                    '__kf_loop_7: loop {
                        if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_7; }
                        cam_vfe_bus_deinit_wm_resource((((((((&raw mut (*(bus_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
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

// source line 3971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_bus_ver2_deinit(mut vfe_bus: *mut *mut cam_vfe_bus) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut bus_priv: *mut cam_vfe_bus_ver2_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_priv);
    let mut vfe_bus_local: *mut cam_vfe_bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus);
    let mut flags: u64 = 0 as u64;
    '__lbl_free_bus_local: {
        rc = (0 as i32);
        bus_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_bus_ver2_priv);
        if (((!(!(vfe_bus).is_null()))) || ((!(!((*(vfe_bus))).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_deinit\0".as_ptr()) as *const u8), (3980 as i32), ((b"Invalid input\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        vfe_bus_local = (*(vfe_bus));
        bus_priv = (((*(vfe_bus_local)).bus_priv) as *mut cam_vfe_bus_ver2_priv);
        if (!(!(bus_priv).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_deinit\0".as_ptr()) as *const u8), (3987 as i32), ((b"bus_priv is NULL\0".as_ptr()) as *const u8));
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
        spin_unlock_irqrestore((((&raw mut ((*(bus_priv)).common_data).spin_lock)) as *mut spinlock), flags);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(bus_priv)).num_client))) { break '__kf_loop_2; }
                rc = cam_vfe_bus_deinit_wm_resource((((((((&raw mut (*(bus_priv)).bus_client)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_deinit\0".as_ptr()) as *const u8), (4003 as i32), ((b"Deinit WM failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((12 as i32)))) { break '__kf_loop_3; }
                rc = cam_vfe_bus_deinit_comp_grp((((((((&raw mut (*(bus_priv)).comp_grp)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_deinit\0".as_ptr()) as *const u8), (4010 as i32), ((b"Deinit Comp Grp failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((23 as i32)))) { break '__kf_loop_4; }
                rc = cam_vfe_bus_deinit_vfe_out_resource((((((((&raw mut (*(bus_priv)).vfe_out)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_deinit\0".as_ptr()) as *const u8), (4017 as i32), ((b"Deinit VFE Out failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                }
            }
        }
        INIT_LIST_HEAD((((&raw mut (*(bus_priv)).free_comp_grp)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (*(bus_priv)).free_dual_comp_grp)) as *mut list_head));
        INIT_LIST_HEAD((((&raw mut (*(bus_priv)).used_comp_grp)) as *mut list_head));
        rc = cam_irq_controller_deinit((((&raw mut ((*(bus_priv)).common_data).bus_irq_controller)) as *mut *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_bus_ver2_deinit\0".as_ptr()) as *const u8), (4028 as i32), ((b"Deinit IRQ Controller failed rc=%d\0".as_ptr()) as *const u8), rc);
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

