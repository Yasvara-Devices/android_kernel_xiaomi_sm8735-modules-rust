// ===========================================================================
// LAYER 1: Module Core Logic — dsi_display_test
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_display_test.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 11
unsafe extern "C" fn dsi_display_test_dump_modes(mut mode: *mut dsi_display_mode, mut count: u32) {
}

// source line 16
unsafe extern "C" fn dsi_display_test_work(mut work: *mut work_struct) {
    let mut test: *mut dsi_display_test = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_test);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut modes: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut count: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_test_fail: {
        '__lbl_test_fail_free_modes: {
            '__lbl_test_fail_unprep_disp: {
                count = (0 as u32);
                rc = (0 as i32);
                test = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_display_test) };
                display = (*(test)).display;
                rc = dsi_display_get_mode_count(display, (((&raw mut (count))) as *mut u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get modes count, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_test_fail;
                }
                rc = dsi_display_get_modes(display, (((&raw mut (modes))) as *mut *mut dsi_display_mode));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get modes, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_test_fail_free_modes;
                }
                dsi_display_test_dump_modes(modes, count);
                rc = dsi_display_set_mode(display, ((((modes).wrapping_offset(((0 as i32)) as isize))) as *mut dsi_display_mode), (0 as u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set mode, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_test_fail_free_modes;
                }
                rc = dsi_display_prepare(display);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to prepare display, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_test_fail_free_modes;
                }
                rc = dsi_display_enable(display);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable display, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    break '__lbl_test_fail_unprep_disp;
                }
                return;
            } // label: test_fail_unprep_disp
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to unprep display, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_test_fail_free_modes;
            }
        } // label: test_fail_free_modes
        kfree(((modes) as *const core::ffi::c_void));
    } // label: test_fail
    return;
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_test_init(mut display: *mut dsi_display) -> i32 {
    static mut done: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut test: *mut dsi_display_test = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_test);
    if (done) != 0 {
        return rc;
    }
    done = (1 as i32);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    test = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dsi_display_test);
    if (!(!(test).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(test)).display = display;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(test)).test_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(test)).test_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(test)).test_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(test)).test_work)) as *mut work_struct))).func = Some(dsi_display_test_work);
        }
    }
    dsi_display_test_work((((&raw mut (*(test)).test_work)) as *mut work_struct));
    return rc;
}

