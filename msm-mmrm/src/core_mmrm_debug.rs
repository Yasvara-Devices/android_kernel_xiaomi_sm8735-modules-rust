// ===========================================================================
// LAYER 1: Module Core Logic — mmrm_debug
// Source: qcom/opensource/mmrm-driver/driver/src/mmrm_debug.c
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
    pub static mut msm_mmrm_debug: i32 = (65545 as i32);
    #[unsafe(no_mangle)]
    pub static mut msm_mmrm_enable_throttle_feature: u8 = (((1 as i32)) as u8);
    #[unsafe(no_mangle)]
    pub static mut msm_mmrm_allow_multiple_register: u8 = (0 as u8);
    #[unsafe(no_mangle)]
    pub static msm_mmrm_debugfs_info_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(msm_mmrm_debugfs_info_read);
__init } };
}
pub use __globals::msm_mmrm_debug;
pub use __globals::msm_mmrm_enable_throttle_feature;
pub use __globals::msm_mmrm_allow_multiple_register;
pub use __globals::msm_mmrm_debugfs_info_fops;

// source line 18
unsafe extern "C" fn msm_mmrm_debugfs_info_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cur: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut end: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i64 = (0 as i64);
    dbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(dbuf).is_null())) {
        {
            if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Allocation failed!\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_debugfs_info_read\0".as_ptr()) as *const u8)) };
                }
            }
        }
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    cur = dbuf;
    end = (cur).wrapping_offset(((4096 as i32)) as isize);
    len = simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, ((dbuf) as *const core::ffi::c_void), ((((((((cur) as usize as isize).wrapping_sub((dbuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64));
    kfree(((dbuf) as *const core::ffi::c_void));
    return len;
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_mmrm_debugfs_init() -> *mut dentry {
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut file_val: i32 = 0 as i32;
    '__lbl_failed_create_dir: {
        dir = debugfs_create_dir(((b"msm_mmrm\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Call to debugfs_create_dir(%s) failed!\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_debugfs_init\0".as_ptr()) as *const u8), ((b"mmrm\0".as_ptr()) as *mut u8)) };
                    }
                }
            }
            break '__lbl_failed_create_dir;
        }
        if (!(!(debugfs_create_file_full(((b"info\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, (((((&raw mut (file_val))) as *mut i32)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (msm_mmrm_debugfs_info_fops))) as *const file_operations))).is_null())) {
            {
                if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
                    if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: Call to debugfs_create_file(%s) failed!\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_debugfs_init\0".as_ptr()) as *const u8), ((b"info\0".as_ptr()) as *mut u8)) };
                    }
                }
            }
            break '__lbl_failed_create_dir;
        }
        debugfs_create_u32(((b"debug_level\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((((&raw mut (msm_mmrm_debug))) as *mut i32)) as *mut u32));
        debugfs_create_u8(((b"allow_multiple_register\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (msm_mmrm_allow_multiple_register))) as *mut u8));
        debugfs_create_u8(((b"enable_throttle_feature\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (msm_mmrm_enable_throttle_feature))) as *mut u8));
        return dir;
    } // label: failed_create_dir
    {
        if (((msm_mmrm_debug) & ((1 as i32)))) != 0 {
            if (((msm_mmrm_debug) & ((65536 as i32)))) != 0 {
                { {
}
_printk(((b"\x016msm_mmrm: %4s: %s: error\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"msm_mmrm_debugfs_init\0".as_ptr()) as *const u8)) };
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry)
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_mmrm_debugfs_deinit(mut dir: *mut dentry) {
    debugfs_remove(dir);
}

