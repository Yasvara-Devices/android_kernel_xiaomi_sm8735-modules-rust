// ===========================================================================
// LAYER 1: Module Core Logic — mmrm_clk_rsrc_mgr
// Source: qcom/opensource/mmrm-driver/driver/src/mmrm_clk_rsrc_mgr.c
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
    pub static mut sw_clk_mgr_ops: mmrm_clk_mgr_ops = unsafe { { let mut __init: mmrm_clk_mgr_ops = core::mem::zeroed();
__init.init_clk_mgr = Some(mmrm_init_sw_clk_mgr);
__init.destroy_clk_mgr = Some(mmrm_destroy_sw_clk_mgr);
__init } };
}
use __globals::sw_clk_mgr_ops;

// source line 15
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_get_clk_mgr_ops(mut driver_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut __loc_drv_data: *mut mmrm_driver_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_driver_data);
    '__lbl_err_exit: {
        rc = (0 as i32);
        __loc_drv_data = ((driver_data) as *mut mmrm_driver_data);
        if ((((*(__loc_drv_data)).clk_res).scheme) == ((0 as u32))) {
            (*(__loc_drv_data)).clk_mgr_ops = (((&raw mut (sw_clk_mgr_ops))) as *mut mmrm_clk_mgr_ops);
        } else {
            if ((((*(__loc_drv_data)).clk_res).scheme) == ((((1 as i32)) as u32))) {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: cxipeak is not supported with mmrm\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_get_clk_mgr_ops\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_exit;
            } else {
                {
                    if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                        if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: unsupported clk mgr scheme\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_get_clk_mgr_ops\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                break '__lbl_err_exit;
            }
        }
        return rc;
    } // label: err_exit
    return rc;
    0 as i32
}

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_clk_client_register(mut clk_mgr: *mut mmrm_clk_mgr, mut client_desc: *mut mmrm_client_desc) -> *mut mmrm_client {
    if (((((!(!(clk_mgr).is_null()))) || ((!(!((*(clk_mgr)).clk_client_ops).is_null()))))) || ((!(((*((*(clk_mgr)).clk_client_ops)).clk_client_reg).is_some())))) {
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid clk mgr\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_clk_client_register\0".as_ptr()) as *const u8)) };
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
    }
    return (((*((*(clk_mgr)).clk_client_ops)).clk_client_reg).unwrap_unchecked())(clk_mgr, ((*(client_desc)).client_info).desc, (*(client_desc)).priority, (*(client_desc)).pvt_data, (*(client_desc)).notifier_callback_fn);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_clk_client_deregister(mut clk_mgr: *mut mmrm_clk_mgr, mut client: *mut mmrm_client) -> i32 {
    if (((((!(!(clk_mgr).is_null()))) || ((!(!((*(clk_mgr)).clk_client_ops).is_null()))))) || ((!(((*((*(clk_mgr)).clk_client_ops)).clk_client_dereg).is_some())))) {
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid clk mgr\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_clk_client_deregister\0".as_ptr()) as *const u8)) };
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(clk_mgr)).clk_client_ops)).clk_client_dereg).unwrap_unchecked())(clk_mgr, client);
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_clk_client_setval(mut clk_mgr: *mut mmrm_clk_mgr, mut client: *mut mmrm_client, mut client_data: *mut mmrm_client_data, mut val: u64) -> i32 {
    if (((((!(!(clk_mgr).is_null()))) || ((!(!((*(clk_mgr)).clk_client_ops).is_null()))))) || ((!(((*((*(clk_mgr)).clk_client_ops)).clk_client_setval).is_some())))) {
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid clk mgr\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_clk_client_setval\0".as_ptr()) as *const u8)) };
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(clk_mgr)).clk_client_ops)).clk_client_setval).unwrap_unchecked())(clk_mgr, client, client_data, val);
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_clk_client_setval_inrange(mut clk_mgr: *mut mmrm_clk_mgr, mut client: *mut mmrm_client, mut client_data: *mut mmrm_client_data, mut val: *mut mmrm_client_res_value) -> i32 {
    if (((((!(!(clk_mgr).is_null()))) || ((!(!((*(clk_mgr)).clk_client_ops).is_null()))))) || ((!(((*((*(clk_mgr)).clk_client_ops)).clk_client_setval_inrange).is_some())))) {
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid clk mgr\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_clk_client_setval_inrange\0".as_ptr()) as *const u8)) };
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(clk_mgr)).clk_client_ops)).clk_client_setval_inrange).unwrap_unchecked())(clk_mgr, client, client_data, val);
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_clk_client_getval(mut clk_mgr: *mut mmrm_clk_mgr, mut client: *mut mmrm_client, mut val: *mut mmrm_client_res_value) -> i32 {
    if (((((!(!(clk_mgr).is_null()))) || ((!(!((*(clk_mgr)).clk_client_ops).is_null()))))) || ((!(((*((*(clk_mgr)).clk_client_ops)).clk_client_getval).is_some())))) {
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid clk mgr\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_clk_client_getval\0".as_ptr()) as *const u8)) };
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(clk_mgr)).clk_client_ops)).clk_client_getval).unwrap_unchecked())(clk_mgr, client, val);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mmrm_clk_print_enabled_client_info(mut clk_mgr: *mut mmrm_clk_mgr, mut buf: *mut u8, mut sz: i32) -> i32 {
    if (((((!(!(clk_mgr).is_null()))) || ((!(!((*(clk_mgr)).clk_client_ops).is_null()))))) || ((!(((*((*(clk_mgr)).clk_client_ops)).clk_print_enabled_client_info).is_some())))) {
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: invalid clk mgr\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"mmrm_clk_print_enabled_client_info\0".as_ptr()) as *const u8)) };
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(clk_mgr)).clk_client_ops)).clk_print_enabled_client_info).unwrap_unchecked())(clk_mgr, buf, sz);
}

