// ===========================================================================
// LAYER 1: Module Core Logic — hw_fence_drv_interop
// Source: qcom/opensource/mm-drivers/hw_fence/src/hw_fence_drv_interop.c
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
    pub static mut synx_interops: synx_hwfence_interops = unsafe { { let mut __init: synx_hwfence_interops = core::mem::zeroed();
__init.share_handle_status = (Option::<unsafe extern "C" fn(*mut synx_import_indv_params, u32, *mut u32) -> i32>::None);
__init.get_fence = (Option::<unsafe extern "C" fn(u32) -> *mut core::ffi::c_void>::None);
__init.notify_recover = (Option::<unsafe extern "C" fn(u32) -> i32>::None);
__init } };
}
pub use __globals::synx_interops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_synx_hwfence_init_interops: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad synx_hwfence_init_interops ; .previous");

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_interop_to_synx_status(mut hw_fence_status_code: i32) -> i32 {
    let mut synx_status_code: i32 = 0 as i32;
    match ((hw_fence_status_code) as i128) {
        0 => '__kf_sw_1: {
            synx_status_code = (0 as i32);
            break '__kf_sw_1;
        },
        -12 => '__kf_sw_1: {
            synx_status_code = ((12 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        -1 => '__kf_sw_1: {
            synx_status_code = ((1 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        -110 => '__kf_sw_1: {
            synx_status_code = ((110 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        -114 => '__kf_sw_1: {
            synx_status_code = ((114 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        -2 => '__kf_sw_1: {
            synx_status_code = ((2 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        -22 => '__kf_sw_1: {
            synx_status_code = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        -16 => '__kf_sw_1: {
            synx_status_code = ((16 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        -11 => '__kf_sw_1: {
            synx_status_code = ((11 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            synx_status_code = hw_fence_status_code;
            break '__kf_sw_1;
        },
    }
    return synx_status_code;
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_interop_to_synx_signal_status(mut flags: u32, mut error: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        if (!((((((flags) as u64)) & ((1 as u64)))) != 0)) {
            status = (((1 as i32)) as u32);
            break '__lbl_end;
        }
        match ((error) as i128) {
            0 => '__kf_sw_1: {
                status = (((2 as i32)) as u32);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                status = (((6 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                status = error;
                break '__kf_sw_1;
            },
        }
    } // label: end
    {
        if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]fence flags:%u err:%u status:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_to_synx_signal_status\0".as_ptr()) as *const u8), (94 as i32), flags, error, status) };
            }
        }
    }
    return status;
    0 as u32
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_interop_to_hw_fence_error(mut status: u32) -> u32 {
    let mut error: u32 = 0 as u32;
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] converting error status for invalid fence\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_to_hw_fence_error\0".as_ptr()) as *const u8), (105 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            error = (((22 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] converting error status for unsignaled fence\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_to_hw_fence_error\0".as_ptr()) as *const u8), (109 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            error = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            error = (0 as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            error = (((1 as u64)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            error = status;
            break '__kf_sw_1;
        },
    }
    {
        if (((msm_hw_fence_debug_level) & ((((2 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgl:%s:%d]fence status:%u err:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_to_hw_fence_error\0".as_ptr()) as *const u8), (122 as i32), status, error) };
            }
        }
    }
    return error;
}

// source line 127
unsafe extern "C" fn _update_interop_fence(mut params: *mut synx_import_indv_params, mut handle: u64) -> i32 {
    let mut signal_status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut error: i32 = 0 as i32;
    if (((!(!((*(params)).new_h_synx).is_null()))) || ((!(((synx_interops).share_handle_status).is_some())))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid new_h_synx:0x%pK share_handle_status:0x%pK\n\0".as_ptr()) as *const u8), ((b"_update_interop_fence\0".as_ptr()) as *const u8), (134 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(params)).new_h_synx, (synx_interops).share_handle_status) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = (((synx_interops).share_handle_status).unwrap_unchecked())(params, ((handle) as u32), (((&raw mut (signal_status))) as *mut u32));
    if (((ret) != 0) || (((signal_status) == ((0 as u32))))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to share handle and signal status handle:%llu ret:%d\n\0".as_ptr()) as *const u8), ((b"_update_interop_fence\0".as_ptr()) as *const u8), (141 as i32), core::ptr::null_mut::<core::ffi::c_void>(), handle, ret) };
        hw_fence_destroy_refcount(hw_fence_drv_data, handle, (((2147483648 as u64)) as u32));
        return ret;
    }
    if ((signal_status) != ((((1 as i32)) as u32))) {
        error = ((hw_fence_interop_to_hw_fence_error(signal_status)) as i32);
        ret = hw_fence_signal_fence(hw_fence_drv_data, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence), handle, ((error) as u32), ((1 as i32)) != 0);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to signal hwfence handle:%llu error:%u\n\0".as_ptr()) as *const u8), ((b"_update_interop_fence\0".as_ptr()) as *const u8), (151 as i32), core::ptr::null_mut::<core::ffi::c_void>(), handle, error) };
            return ret;
        }
    }
    ret = hw_fence_update_hsynx(hw_fence_drv_data, handle, (*((*(params)).new_h_synx)), ((0 as i32)) != 0);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to update hwfence handle:%llu h_synx:%u\n\0".as_ptr()) as *const u8), ((b"_update_interop_fence\0".as_ptr()) as *const u8), (160 as i32), core::ptr::null_mut::<core::ffi::c_void>(), handle, (*((*(params)).new_h_synx))) };
    }
    return ret;
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_interop_create_fence_from_import(mut params: *mut synx_import_indv_params) -> i32 {
    let mut dummy_client: msm_hw_fence_client = core::mem::zeroed::<msm_hw_fence_client>();
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut destroy_ret: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut is_synx: bool = false;
    let mut handle: u64 = 0 as u64;
    '__lbl_error: {
        if (((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(params)).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid params:0x%pK fence:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_create_fence_from_import\0".as_ptr()) as *const u8), (176 as i32), core::ptr::null_mut::<core::ffi::c_void>(), params, (if (((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0 { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { (*(params)).fence })) };
            return ((22 as i32)).wrapping_neg();
        }
        fence = (((*(params)).fence) as *mut dma_fence);
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check(dma_fence_spinlock(fence)));
            }
            {
            }
            {
            }
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            spin_unlock_irqrestore(dma_fence_spinlock(fence), flags);
            return (0 as i32);
        }
        is_synx = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((29 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((29 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0;
        (dummy_client).client_id = (if (((is_synx) as i32)) != 0 { (!((((1 as i32)) as u32))) } else { (!((((2 as i32)) as u32))) });
        ret = hw_fence_create(hw_fence_drv_data, (((&raw mut (dummy_client))) as *mut msm_hw_fence_client), ((fence) as u64), (*(fence)).context, (*(fence)).seqno, (((&raw mut (handle))) as *mut u64));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed create fence client:%d ctx:%llu seq:%llu is_synx:%s ret:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_create_fence_from_import\0".as_ptr()) as *const u8), (198 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (dummy_client).client_id, (*(fence)).context, (*(fence)).seqno, (if (((is_synx) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), ret) };
            spin_unlock_irqrestore(dma_fence_spinlock(fence), flags);
            return hw_fence_interop_to_synx_status(ret);
        }
        set_bit((((31 as i32)) as i64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *mut u64));
        spin_unlock_irqrestore(dma_fence_spinlock(fence), flags);
        if is_synx {
            ret = _update_interop_fence(params, handle);
        } else {
            ret = hw_fence_destroy_refcount(hw_fence_drv_data, handle, (((2147483648 as u64)) as u32));
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to update for signaling client handle:%llu is_synx:%s ret:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_create_fence_from_import\0".as_ptr()) as *const u8), (214 as i32), core::ptr::null_mut::<core::ffi::c_void>(), handle, (if (((is_synx) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), ret) };
            break '__lbl_error;
        }
        ret = hw_fence_add_callback(hw_fence_drv_data, fence, handle);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to add signal callback for fence handle:%llu is_synx:%s ret:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_create_fence_from_import\0".as_ptr()) as *const u8), (221 as i32), core::ptr::null_mut::<core::ffi::c_void>(), handle, (if (((is_synx) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), ret) };
        }
    } // label: error
    destroy_ret = hw_fence_destroy_with_hash(hw_fence_drv_data, (((&raw mut (dummy_client))) as *mut msm_hw_fence_client), handle);
    if (destroy_ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed destroy fence client:%d handle:%llu is_synx:%s ret:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_create_fence_from_import\0".as_ptr()) as *const u8), (229 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (dummy_client).client_id, handle, (if (((is_synx) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }), ret) };
        ret = destroy_ret;
    }
    return hw_fence_interop_to_synx_status(ret);
    0 as i32
}

// source line 236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_interop_share_handle_status(mut params: *mut synx_import_indv_params, mut h_synx: u32, mut signal_status: *mut u32) -> i32 {
    let mut hw_fence: *mut msm_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence);
    let mut destroy_ret: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut flags: u64 = 0 as u64;
    let mut handle: u64 = 0 as u64;
    let mut is_signaled: bool = false;
    let mut error: u32 = 0 as u32;
    '__lbl_end: {
        ret = (0 as i32);
        ret = hw_fence_check_hw_fence_driver(hw_fence_drv_data);
        if (ret) != 0 {
            return hw_fence_interop_to_synx_status(ret);
        }
        if (!((*(hw_fence_drv_data)).fctl_ready)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] fctl in invalid state, cannot perform operation\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_share_handle_status\0".as_ptr()) as *const u8), (251 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
            return ((11 as i32)).wrapping_neg();
        }
        if (((((((((((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(params)).new_h_synx) as *const core::ffi::c_void))) as i32)) != 0))) || ((!(((((*(params)).flags) & ((((8 as i32)) as u32)))) != 0))))) || (((((*(params)).flags) & ((((4 as i32)) as u32)))) != 0))) || ((((IS_ERR_OR_NULL((((*(params)).fence) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid params:0x%pK h_synx:0x%pK flags:0x%x fence:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_share_handle_status\0".as_ptr()) as *const u8), (261 as i32), core::ptr::null_mut::<core::ffi::c_void>(), params, (if (((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0 { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32) } else { (*(params)).new_h_synx }), (if (((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0 { (0 as u32) } else { (*(params)).flags }), (if (((IS_ERR_OR_NULL(((params) as *const core::ffi::c_void))) as i32)) != 0 { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { (*(params)).fence })) };
            return ((22 as i32)).wrapping_neg();
        }
        fence = (((*(params)).fence) as *mut dma_fence);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid hwfence ctx:%llu seqno:%llu flags:%lx\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_share_handle_status\0".as_ptr()) as *const u8), (267 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(fence)).context, (*(fence)).seqno, (*(fence)).flags) };
            return ((22 as i32)).wrapping_neg();
        }
        hw_fence = hw_fence_find_with_dma_fence(hw_fence_drv_data, (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client), fence, (((&raw mut (handle))) as *mut u64), (((&raw mut (is_signaled))) as *mut bool), ((0 as i32)) != 0);
        if is_signaled {
            (*(signal_status)) = ((dma_fence_get_status(fence)) as u32);
            return (0 as i32);
        }
        if (!(!(hw_fence).is_null())) {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to find hw-fence for ctx:%llu seq:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_share_handle_status\0".as_ptr()) as *const u8), (280 as i32), core::ptr::null_mut::<core::ffi::c_void>(), (*(fence)).context, (*(fence)).seqno) };
            return ((22 as i32)).wrapping_neg();
        }
        ret = hw_fence_get_flags_error(hw_fence_drv_data, handle, (((&raw mut (flags))) as *mut u64), (((&raw mut (error))) as *mut u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to get flags and error hwfence handle:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_share_handle_status\0".as_ptr()) as *const u8), (286 as i32), core::ptr::null_mut::<core::ffi::c_void>(), handle) };
            break '__lbl_end;
        }
        (*(signal_status)) = hw_fence_interop_to_synx_signal_status(((flags) as u32), error);
        if (((*(signal_status))) >= ((((2 as i32)) as u32))) {
            break '__lbl_end;
        }
        ret = hw_fence_update_hsynx(hw_fence_drv_data, handle, h_synx, ((1 as i32)) != 0);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to set h_synx for hw-fence handle:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_share_handle_status\0".as_ptr()) as *const u8), (297 as i32), core::ptr::null_mut::<core::ffi::c_void>(), handle) };
            break '__lbl_end;
        }
        (*((*(params)).new_h_synx)) = ((handle) as u32);
    } // label: end
    destroy_ret = hw_fence_destroy_with_hash(hw_fence_drv_data, (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_client), handle);
    if (destroy_ret) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Failed to decrement refcount on hw-fence handle:%llu\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_share_handle_status\0".as_ptr()) as *const u8), (306 as i32), core::ptr::null_mut::<core::ffi::c_void>(), handle) };
        ret = destroy_ret;
    }
    return hw_fence_interop_to_synx_status(ret);
    0 as i32
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_interop_get_fence(mut h_synx: u32) -> *mut core::ffi::c_void {
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut ret: i32 = hw_fence_check_hw_fence_driver(hw_fence_drv_data);
    if (ret) != 0 {
        return __kforge_err_ptr((((hw_fence_interop_to_synx_status(ret)) as i64)) as i64);
    }
    if (!((((((h_synx) as u64)) & ((2147483648 as u64)))) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid h_synx:%u does not have hw-fence handle bit set:%lu\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_get_fence\0".as_ptr()) as *const u8), (324 as i32), core::ptr::null_mut::<core::ffi::c_void>(), h_synx, (2147483648 as u64)) };
        return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
    }
    { let __old = h_synx; let __nv = (__old & ((((131071 as u64)) as u32))); h_synx = __nv; __nv };
    fence = hw_fence_dma_fence_find(hw_fence_drv_data, ((h_synx) as u64), ((1 as i32)) != 0);
    if (!(!(fence).is_null())) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] failed to find dma-fence for hw-fence idx:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_interop_get_fence\0".as_ptr()) as *const u8), (331 as i32), core::ptr::null_mut::<core::ffi::c_void>(), h_synx) };
        return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
    }
    return ((fence) as *mut core::ffi::c_void);
}

// source line 338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn synx_hwfence_init_interops(mut synx_ops: *mut synx_hwfence_interops, mut hwfence_ops: *mut synx_hwfence_interops) -> i32 {
    if (((((IS_ERR_OR_NULL(((synx_ops) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((hwfence_ops) as *const core::ffi::c_void))) as i32)) != 0)) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid params synx_ops:0x%pK hwfence_ops:0x%pK\n\0".as_ptr()) as *const u8), ((b"synx_hwfence_init_interops\0".as_ptr()) as *const u8), (343 as i32), core::ptr::null_mut::<core::ffi::c_void>(), synx_ops, hwfence_ops) };
        return ((22 as i32)).wrapping_neg();
    }
    (synx_interops).share_handle_status = (*(synx_ops)).share_handle_status;
    (synx_interops).get_fence = (*(synx_ops)).get_fence;
    (synx_interops).notify_recover = (*(synx_ops)).notify_recover;
    (*(hwfence_ops)).share_handle_status = Some(hw_fence_interop_share_handle_status);
    (*(hwfence_ops)).get_fence = Some(hw_fence_interop_get_fence);
    return (0 as i32);
}

