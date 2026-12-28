// ===========================================================================
// LAYER 1: Module Core Logic — mmrm_internal
// Source: qcom/opensource/mmrm-driver/driver/src/mmrm_internal.c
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
    pub static mut common_pt_data: [mmrm_common_data; 1] = unsafe { { let mut __init: [mmrm_common_data; 1] = core::mem::zeroed();
__init[0].key[0] = 113u8;
__init[0].key[1] = 99u8;
__init[0].key[2] = 111u8;
__init[0].key[3] = 109u8;
__init[0].key[4] = 44u8;
__init[0].key[5] = 109u8;
__init[0].key[6] = 109u8;
__init[0].key[7] = 114u8;
__init[0].key[8] = 109u8;
__init[0].key[9] = 95u8;
__init[0].key[10] = 99u8;
__init[0].key[11] = 108u8;
__init[0].key[12] = 107u8;
__init[0].key[13] = 95u8;
__init[0].key[14] = 109u8;
__init[0].key[15] = 103u8;
__init[0].key[16] = 114u8;
__init[0].key[17] = 95u8;
__init[0].key[18] = 115u8;
__init[0].key[19] = 99u8;
__init[0].key[20] = 104u8;
__init[0].key[21] = 101u8;
__init[0].key[22] = 109u8;
__init[0].key[23] = 101u8;
__init[0].value = (0 as i32);
__init } };
    pub static mut common_pt_throttle_clients_data: [mmrm_throttle_clients_data; 5] = unsafe { { let mut __init: [mmrm_throttle_clients_data; 5] = core::mem::zeroed();
__init[0].domain = (((3 as i32)) as u32);
__init[0].id = (((61 as i32)) as u32);
__init[1].domain = (((4 as i32)) as u32);
__init[1].id = (((3 as i32)) as u32);
__init[2].domain = (((1 as i32)) as u32);
__init[2].id = (((70 as i32)) as u32);
__init[3].domain = (((2 as i32)) as u32);
__init[3].id = (((8 as i32)) as u32);
__init[4].domain = (((1 as i32)) as u32);
__init[4].id = (((2 as i32)) as u32);
__init } };
    pub static mut common_pt_throttle_clients_data_pineapple: [mmrm_throttle_clients_data; 5] = unsafe { { let mut __init: [mmrm_throttle_clients_data; 5] = core::mem::zeroed();
__init[0].domain = (((3 as i32)) as u32);
__init[0].id = (((61 as i32)) as u32);
__init[1].domain = (((4 as i32)) as u32);
__init[1].id = (((3 as i32)) as u32);
__init[2].domain = (((1 as i32)) as u32);
__init[2].id = (((70 as i32)) as u32);
__init[3].domain = (((2 as i32)) as u32);
__init[3].id = (((8 as i32)) as u32);
__init[4].domain = (((1 as i32)) as u32);
__init[4].id = (((2 as i32)) as u32);
__init } };
    pub static mut common_pt_throttle_clients_data_sun: [mmrm_throttle_clients_data; 5] = unsafe { { let mut __init: [mmrm_throttle_clients_data; 5] = core::mem::zeroed();
__init[0].domain = (((3 as i32)) as u32);
__init[0].id = (((66 as i32)) as u32);
__init[1].domain = (((4 as i32)) as u32);
__init[1].id = (((3 as i32)) as u32);
__init[2].domain = (((1 as i32)) as u32);
__init[2].id = (((69 as i32)) as u32);
__init[3].domain = (((2 as i32)) as u32);
__init[3].id = (((3 as i32)) as u32);
__init[4].domain = (((1 as i32)) as u32);
__init[4].id = (((79 as i32)) as u32);
__init } };
    pub static mut common_pt_throttle_clients_data_tuna: [mmrm_throttle_clients_data; 5] = unsafe { { let mut __init: [mmrm_throttle_clients_data; 5] = core::mem::zeroed();
__init[0].domain = (((3 as i32)) as u32);
__init[0].id = (((66 as i32)) as u32);
__init[1].domain = (((4 as i32)) as u32);
__init[1].id = (((3 as i32)) as u32);
__init[2].domain = (((1 as i32)) as u32);
__init[2].id = (((69 as i32)) as u32);
__init[3].domain = (((2 as i32)) as u32);
__init[3].id = (((3 as i32)) as u32);
__init[4].domain = (((1 as i32)) as u32);
__init[4].id = (((79 as i32)) as u32);
__init } };
    pub static mut commom_pt_platform_data: mmrm_platform_data = unsafe { { let mut __init: mmrm_platform_data = core::mem::zeroed();
__init.common_data = (((&raw mut (common_pt_data))) as *mut mmrm_common_data);
__init.common_data_length = (((1 as u64)) as u32);
__init.throttle_clk_clients_data = (((&raw mut (common_pt_throttle_clients_data))) as *mut mmrm_throttle_clients_data);
__init.throttle_clk_clients_data_length = (((5 as u64)) as u16);
__init } };
    pub static mut commom_pt_platform_data_pineapple: mmrm_platform_data = unsafe { { let mut __init: mmrm_platform_data = core::mem::zeroed();
__init.common_data = (((&raw mut (common_pt_data))) as *mut mmrm_common_data);
__init.common_data_length = (((1 as u64)) as u32);
__init.throttle_clk_clients_data = (((&raw mut (common_pt_throttle_clients_data_pineapple))) as *mut mmrm_throttle_clients_data);
__init.throttle_clk_clients_data_length = (((5 as u64)) as u16);
__init } };
    pub static mut commom_pt_platform_data_sun: mmrm_platform_data = unsafe { { let mut __init: mmrm_platform_data = core::mem::zeroed();
__init.common_data = (((&raw mut (common_pt_data))) as *mut mmrm_common_data);
__init.common_data_length = (((1 as u64)) as u32);
__init.throttle_clk_clients_data = (((&raw mut (common_pt_throttle_clients_data_sun))) as *mut mmrm_throttle_clients_data);
__init.throttle_clk_clients_data_length = (((5 as u64)) as u16);
__init } };
    pub static mut commom_pt_platform_data_tuna: mmrm_platform_data = unsafe { { let mut __init: mmrm_platform_data = core::mem::zeroed();
__init.common_data = (((&raw mut (common_pt_data))) as *mut mmrm_common_data);
__init.common_data_length = (((1 as u64)) as u32);
__init.throttle_clk_clients_data = (((&raw mut (common_pt_throttle_clients_data_tuna))) as *mut mmrm_throttle_clients_data);
__init.throttle_clk_clients_data_length = (((5 as u64)) as u16);
__init } };
    pub static mmrm_dt_match: [of_device_id; 6] = unsafe { { let mut __init: [of_device_id; 6] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 119u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 105u8;
__init[0].compatible[8] = 112u8;
__init[0].compatible[9] = 105u8;
__init[0].compatible[10] = 111u8;
__init[0].compatible[11] = 45u8;
__init[0].compatible[12] = 109u8;
__init[0].compatible[13] = 109u8;
__init[0].compatible[14] = 114u8;
__init[0].compatible[15] = 109u8;
__init[0].data = (((((&raw mut (commom_pt_platform_data))) as *mut mmrm_platform_data)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 107u8;
__init[1].compatible[6] = 97u8;
__init[1].compatible[7] = 108u8;
__init[1].compatible[8] = 97u8;
__init[1].compatible[9] = 109u8;
__init[1].compatible[10] = 97u8;
__init[1].compatible[11] = 45u8;
__init[1].compatible[12] = 109u8;
__init[1].compatible[13] = 109u8;
__init[1].compatible[14] = 114u8;
__init[1].compatible[15] = 109u8;
__init[1].data = (((((&raw mut (commom_pt_platform_data))) as *mut mmrm_platform_data)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 112u8;
__init[2].compatible[6] = 105u8;
__init[2].compatible[7] = 110u8;
__init[2].compatible[8] = 101u8;
__init[2].compatible[9] = 97u8;
__init[2].compatible[10] = 112u8;
__init[2].compatible[11] = 112u8;
__init[2].compatible[12] = 108u8;
__init[2].compatible[13] = 101u8;
__init[2].compatible[14] = 45u8;
__init[2].compatible[15] = 109u8;
__init[2].compatible[16] = 109u8;
__init[2].compatible[17] = 114u8;
__init[2].compatible[18] = 109u8;
__init[2].data = (((((&raw mut (commom_pt_platform_data_pineapple))) as *mut mmrm_platform_data)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 115u8;
__init[3].compatible[6] = 117u8;
__init[3].compatible[7] = 110u8;
__init[3].compatible[8] = 45u8;
__init[3].compatible[9] = 109u8;
__init[3].compatible[10] = 109u8;
__init[3].compatible[11] = 114u8;
__init[3].compatible[12] = 109u8;
__init[3].data = (((((&raw mut (commom_pt_platform_data_sun))) as *mut mmrm_platform_data)) as *const core::ffi::c_void);
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 116u8;
__init[4].compatible[6] = 117u8;
__init[4].compatible[7] = 110u8;
__init[4].compatible[8] = 97u8;
__init[4].compatible[9] = 45u8;
__init[4].compatible[10] = 109u8;
__init[4].compatible[11] = 109u8;
__init[4].compatible[12] = 114u8;
__init[4].compatible[13] = 109u8;
__init[4].data = (((((&raw mut (commom_pt_platform_data_tuna))) as *mut mmrm_platform_data)) as *const core::ffi::c_void);
__init } };
}
use __globals::common_pt_data;
use __globals::common_pt_throttle_clients_data;
use __globals::common_pt_throttle_clients_data_pineapple;
use __globals::common_pt_throttle_clients_data_sun;
use __globals::common_pt_throttle_clients_data_tuna;
use __globals::commom_pt_platform_data;
use __globals::commom_pt_platform_data_pineapple;
use __globals::commom_pt_platform_data_sun;
use __globals::commom_pt_platform_data_tuna;
use __globals::mmrm_dt_match;

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_get_platform_data(mut dev: *mut device) -> *mut mmrm_platform_data {
    let mut platform_data: *mut mmrm_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_platform_data);
    let mut r#match: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    '__lbl_exit: {
        platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_platform_data);
        r#match = of_match_node((((&raw const (mmrm_dt_match))) as *const of_device_id), (((*(dev)).of_node) as *const device_node));
        if !(r#match).is_null() {
            platform_data = (((*(r#match)).data) as *mut mmrm_platform_data);
        }
        if (!(!(platform_data).is_null())) {
            break '__lbl_exit;
        }
    } // label: exit
    return platform_data;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_platform_data)
}

// source line 186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_init(mut __loc_drv_data: *mut mmrm_driver_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_get_clk_mgr_ops: {
        '__lbl_err_init_clk_mgr: {
            rc = (0 as i32);
            rc = mmrm_get_clk_mgr_ops(((__loc_drv_data) as *mut core::ffi::c_void));
            if (rc) != 0 {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: init clk mgr failed\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_init\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_err_get_clk_mgr_ops;
            }
            rc = (((*((*(__loc_drv_data)).clk_mgr_ops)).init_clk_mgr).unwrap_unchecked())(((__loc_drv_data) as *mut core::ffi::c_void));
            if (rc) != 0 {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: init clk mgr failed\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_init\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_err_init_clk_mgr;
            }
            return rc;
        } // label: err_init_clk_mgr
    } // label: err_get_clk_mgr_ops
    return rc;
    0 as i32
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_deinit(mut __loc_drv_data: *mut mmrm_driver_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((!(!(__loc_drv_data).is_null()))) || ((!(!((*(__loc_drv_data)).clk_mgr_ops).is_null()))))) || ((!(((*((*(__loc_drv_data)).clk_mgr_ops)).destroy_clk_mgr).is_some())))) {
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid driver data or clk mgr ops\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_deinit\0".as_ptr()) as *const u8)) };
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = (((*((*(__loc_drv_data)).clk_mgr_ops)).destroy_clk_mgr).unwrap_unchecked())((*(__loc_drv_data)).clk_mgr);
    if (rc) != 0 {
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: destroy clk mgr failed\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_deinit\0".as_ptr()) as *const u8)) };
                }
            }
        }
        (*(__loc_drv_data)).clk_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_clk_mgr);
    }
    return rc;
}

