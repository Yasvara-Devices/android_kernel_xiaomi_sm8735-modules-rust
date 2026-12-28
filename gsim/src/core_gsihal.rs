// ===========================================================================
// LAYER 1: Module Core Logic — gsihal
// Source: qcom/opensource/dataipa/drivers/platform/msm/gsi/gsihal/gsihal.c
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
    #[unsafe(no_mangle)]
    pub static mut gsihal_ctx: *mut gsihal_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsihal_context);
}
pub use __globals::gsihal_ctx;

// source line 12
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_init(mut gsi_ver: u32, mut base: *mut core::ffi::c_void) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail_err_exit: {
        '__lbl_bail_free_ctx: {
            result = (0 as i32);
            {
                {  };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d initializing GSI HAL, GSI ver %d, base = %pK\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (17 as i32), gsi_ver, base);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d initializing GSI HAL, GSI ver %d, base = %pK\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (17 as i32), gsi_ver, base);
                        }
                    }
                }
            }
            if !(gsihal_ctx).is_null() {
                {
                    {  };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d gsihal already initialized\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (20 as i32));
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d gsihal already initialized\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (20 as i32));
                            }
                        }
                    }
                }
                if ((base) != ((*(gsihal_ctx)).base)) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d base address of early init is differnet.\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (24 as i32));
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d base address of early init is differnet.\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (24 as i32));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d base address of early init is differnet.\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (24 as i32));
                                }
                            }
                        }
                    }
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_46();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
                result = ((17 as i32)).wrapping_neg();
                break '__lbl_bail_err_exit;
            }
            if ((((gsi_ver) < ((((1 as i32)) as u32)))) || (((gsi_ver) >= ((((14 as i32)) as u32))))) {
                {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid GSI version %d\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (32 as i32), gsi_ver);
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid GSI version %d\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (32 as i32), gsi_ver);
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid GSI version %d\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (32 as i32), gsi_ver);
                            }
                        }
                    }
                }
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_bail_err_exit;
            }
            if (!(!(base).is_null())) {
                {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid memory io mapping addr\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (38 as i32));
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid memory io mapping addr\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (38 as i32));
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid memory io mapping addr\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (38 as i32));
                            }
                        }
                    }
                }
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_bail_err_exit;
            }
            gsihal_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gsihal_context);
            if (!(!(gsihal_ctx).is_null())) {
                {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d kzalloc err for gsihal_ctx\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (45 as i32));
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d kzalloc err for gsihal_ctx\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (45 as i32));
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d kzalloc err for gsihal_ctx\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (45 as i32));
                            }
                        }
                    }
                }
                result = ((12 as i32)).wrapping_neg();
                break '__lbl_bail_err_exit;
            }
            (*(gsihal_ctx)).gsi_ver = gsi_ver;
            (*(gsihal_ctx)).base = base;
            if (gsihal_reg_init(gsi_ver)) != 0 {
                {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d failed to initialize gsihal regs\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (54 as i32));
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d failed to initialize gsihal regs\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (54 as i32));
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d failed to initialize gsihal regs\n\0".as_ptr()) as *const u8), ((b"gsihal_init\0".as_ptr()) as *const u8), (54 as i32));
                            }
                        }
                    }
                }
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_bail_free_ctx;
            }
            return (0 as i32);
        } // label: bail_free_ctx
        kfree(((gsihal_ctx) as *const core::ffi::c_void));
        gsihal_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsihal_context);
    } // label: bail_err_exit
    return result;
    0 as i32
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_destroy() {
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Entry\n\0".as_ptr()) as *const u8), ((b"gsihal_destroy\0".as_ptr()) as *const u8), (69 as i32));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Entry\n\0".as_ptr()) as *const u8), ((b"gsihal_destroy\0".as_ptr()) as *const u8), (69 as i32));
                }
            }
        }
    }
    kfree(((gsihal_ctx) as *const core::ffi::c_void));
    gsihal_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsihal_context);
}

