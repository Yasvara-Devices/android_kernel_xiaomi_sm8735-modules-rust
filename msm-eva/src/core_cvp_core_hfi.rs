// ===========================================================================
// LAYER 1: Module Core Logic — cvp_core_hfi
// Source: qcom/opensource/eva-kernel/msm/eva/cvp_core_hfi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 13
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_hfi_initialize(mut hfi_type: u32, mut res: *mut msm_cvp_platform_resources, mut callback: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void)>) -> *mut cvp_hfi_ops {
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_hfi_init: {
        ops_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
        rc = (0 as i32);
        ops_tbl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((200u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((200u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_hfi_ops);
        if (!(!(ops_tbl).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed to allocate ops_tbl\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_hfi_initialize\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
        }
        rc = cvp_iris_hfi_initialize(ops_tbl, res, callback);
        if (rc) != 0 {
            if ((rc) != (((517 as i32)).wrapping_neg())) {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s device init failed rc = %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_hfi_initialize\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            break '__lbl_err_hfi_init;
        }
        return ops_tbl;
    } // label: err_hfi_init
    kfree(((ops_tbl) as *const core::ffi::c_void));
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut cvp_hfi_ops);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops)
}

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_hfi_deinitialize(mut hfi_type: u32, mut ops_tbl: *mut cvp_hfi_ops) {
    if (!(!(ops_tbl).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid device %pK\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_hfi_deinitialize\0".as_ptr()) as *const u8), ops_tbl) };
                    }
                }
            }
        }
        return;
    }
    cvp_iris_hfi_delete_device((*(ops_tbl)).hfi_device_data);
    kfree(((ops_tbl) as *const core::ffi::c_void));
}

