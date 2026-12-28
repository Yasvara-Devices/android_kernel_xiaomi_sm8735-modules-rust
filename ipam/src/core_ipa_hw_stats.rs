// ===========================================================================
// LAYER 1: Module Core Logic — ipa_hw_stats
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_hw_stats.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_ipam_t23_dma_map_single_attrs"]
    fn dma_map_single_attrs(dev: *mut device, ptr: *mut core::ffi::c_void, size: u64, dir: u32, attrs: u64) -> u64;
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut dbg_buff: [u8; 4096] = [0 as u8; 4096];
    pub static ipa3_quota_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa_debugfs_print_quota_stats);
__init.write = Some(ipa_debugfs_reset_quota_stats);
__init } };
    pub static ipa3_tethering_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa_debugfs_print_tethering_stats);
__init.write = Some(ipa_debugfs_reset_tethering_stats);
__init } };
    pub static ipa3_flt_rt_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa_debugfs_print_flt_rt_stats);
__init.write = Some(ipa_debugfs_control_flt_rt_stats);
__init } };
    pub static ipa3_drop_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa_debugfs_print_drop_stats);
__init.write = Some(ipa_debugfs_reset_drop_stats);
__init } };
    pub static ipa3_enable_drop_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.write = Some(ipa_debugfs_enable_disable_drop_stats);
__init } };
}
use __globals::dbg_buff;
use __globals::ipa3_quota_ops;
use __globals::ipa3_tethering_ops;
use __globals::ipa3_flt_rt_ops;
use __globals::ipa3_drop_ops;
use __globals::ipa3_enable_drop_ops;

// source line 19
#[inline(always)]
unsafe extern "C" fn ipa_hw_stats_get_ep_bit_n_idx(mut client: u32, mut reg_idx: *mut u32) -> u32 {
    let mut ep: i32 = ipa_get_ep_mapping(client);
    if ((ep) == (((1 as i32)).wrapping_neg())) {
        return (0 as u32);
    }
    (*(reg_idx)) = ipahal_get_ep_reg_idx(((ep) as u32));
    return ipahal_get_ep_bit(((ep) as u32));
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_hw_stats_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ep_index: i32 = 0 as i32;
    let mut teth_stats_init: *mut ipa_teth_stats_endpoints = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_teth_stats_endpoints);
    let mut reg_idx: u32 = 0 as u32;
    let mut mask: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_free_stats_ctx: {
        ret = (0 as i32);
        mask = (0 as u32);
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
            return (0 as i32);
        }
        (*(ipa3_ctx)).hw_stats = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64984u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64984u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_hw_stats);
        if (!(!((*(ipa3_ctx)).hw_stats).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d mem allocated failed!\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (43 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d mem allocated failed!\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (43 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d mem allocated failed!\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (43 as i32));
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        (*((*(ipa3_ctx)).hw_stats)).enabled = ((1 as i32)) != 0;
        if (((*(ipa3_ctx)).ipa_hw_type) == ((((21 as i32)) as u32))) {
            return (0 as i32);
        }
        teth_stats_init = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((296u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((296u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut ipa_teth_stats_endpoints);
        if (!(!(teth_stats_init).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d mem allocated failed!\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (56 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d mem allocated failed!\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (56 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d mem allocated failed!\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (56 as i32));
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        if (((*(ipa3_ctx)).platform_type) == ((((2 as i32)) as u32))) {
            mask = ipa_hw_stats_get_ep_bit_n_idx((((96 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            (*((((&raw mut (*(teth_stats_init)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize)) = mask;
            mask = ipa_hw_stats_get_ep_bit_n_idx((((18 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            { let __lp = ((((((&raw mut (*(teth_stats_init)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            if (*(ipa3_ctx)).ipa_wdi3_over_gsi {
                mask = ipa_hw_stats_get_ep_bit_n_idx((((12 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((&raw mut (*(teth_stats_init)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            } else {
                mask = ipa_hw_stats_get_ep_bit_n_idx((((10 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((&raw mut (*(teth_stats_init)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            }
            mask = ipa_hw_stats_get_ep_bit_n_idx((((86 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            { let __lp = ((((((&raw mut (*(teth_stats_init)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            if (ipa_hw_stats_get_ep_bit_n_idx((((96 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32))) != 0 {
                ep_index = ipa_get_ep_mapping((((96 as i32)) as u32));
                if ((ep_index) == (((1 as i32)).wrapping_neg())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (94 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (94 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (94 as i32));
                                }
                            }
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_fail_free_stats_ctx;
                }
                mask = ipa_hw_stats_get_ep_bit_n_idx((((19 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                (*((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize)) = mask;
                if (*(ipa3_ctx)).ipa_wdi3_over_gsi {
                    mask = ipa_hw_stats_get_ep_bit_n_idx((((13 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                    { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                } else {
                    mask = ipa_hw_stats_get_ep_bit_n_idx((((11 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                    { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                }
                mask = ipa_hw_stats_get_ep_bit_n_idx((((87 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                mask = ipa_hw_stats_get_ep_bit_n_idx((((89 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                mask = ipa_hw_stats_get_ep_bit_n_idx((((91 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                mask = ipa_hw_stats_get_ep_bit_n_idx((((93 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            }
        } else {
            mask = ipa_hw_stats_get_ep_bit_n_idx((((52 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            (*((((&raw mut (*(teth_stats_init)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize)) = mask;
            mask = ipa_hw_stats_get_ep_bit_n_idx((((18 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            { let __lp = ((((((&raw mut (*(teth_stats_init)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            if (*(ipa3_ctx)).ipa_wdi3_over_gsi {
                mask = ipa_hw_stats_get_ep_bit_n_idx((((12 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((&raw mut (*(teth_stats_init)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            } else {
                mask = ipa_hw_stats_get_ep_bit_n_idx((((10 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((&raw mut (*(teth_stats_init)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            }
            mask = ipa_hw_stats_get_ep_bit_n_idx((((86 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            { let __lp = ((((((&raw mut (*(teth_stats_init)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))) {
                mask = ipa_hw_stats_get_ep_bit_n_idx((((74 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((&raw mut (*(teth_stats_init)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            }
            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((22 as i32)) as u32))) {
                mask = ipa_hw_stats_get_ep_bit_n_idx((((122 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((&raw mut (*(teth_stats_init)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            }
            if (ipa_hw_stats_get_ep_bit_n_idx((((52 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32))) != 0 {
                ep_index = ipa_get_ep_mapping((((52 as i32)) as u32));
                if ((ep_index) == (((1 as i32)).wrapping_neg())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (179 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (179 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (179 as i32));
                                }
                            }
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_fail_free_stats_ctx;
                }
                mask = ipa_hw_stats_get_ep_bit_n_idx((((19 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                (*((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize)) = mask;
                if (*(ipa3_ctx)).ipa_wdi3_over_gsi {
                    mask = ipa_hw_stats_get_ep_bit_n_idx((((13 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                    { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                } else {
                    mask = ipa_hw_stats_get_ep_bit_n_idx((((11 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                    { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                }
                mask = ipa_hw_stats_get_ep_bit_n_idx((((87 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                mask = ipa_hw_stats_get_ep_bit_n_idx((((89 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                mask = ipa_hw_stats_get_ep_bit_n_idx((((91 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                mask = ipa_hw_stats_get_ep_bit_n_idx((((93 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            }
            if (((ipa_hw_stats_get_ep_bit_n_idx((((74 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32))) != 0) && ((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))))) {
                ep_index = ipa_get_ep_mapping((((74 as i32)) as u32));
                if ((ep_index) == (((1 as i32)).wrapping_neg())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (227 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (227 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (227 as i32));
                                }
                            }
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_fail_free_stats_ctx;
                }
                mask = ipa_hw_stats_get_ep_bit_n_idx((((19 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                (*((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize)) = mask;
                if (*(ipa3_ctx)).ipa_wdi3_over_gsi {
                    mask = ipa_hw_stats_get_ep_bit_n_idx((((13 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                    { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                } else {
                    mask = ipa_hw_stats_get_ep_bit_n_idx((((11 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                    { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                }
                mask = ipa_hw_stats_get_ep_bit_n_idx((((87 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                mask = ipa_hw_stats_get_ep_bit_n_idx((((89 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                mask = ipa_hw_stats_get_ep_bit_n_idx((((91 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                mask = ipa_hw_stats_get_ep_bit_n_idx((((93 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            }
            if (((ipa_hw_stats_get_ep_bit_n_idx((((122 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32))) != 0) && ((((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))))) {
                ep_index = ipa_get_ep_mapping((((122 as i32)) as u32));
                if ((ep_index) == (((1 as i32)).wrapping_neg())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (274 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (274 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (274 as i32));
                                }
                            }
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_fail_free_stats_ctx;
                }
                mask = ipa_hw_stats_get_ep_bit_n_idx((((19 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                (*((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize)) = mask;
                if (*(ipa3_ctx)).ipa_wdi3_over_gsi {
                    mask = ipa_hw_stats_get_ep_bit_n_idx((((13 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                    { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                } else {
                    mask = ipa_hw_stats_get_ep_bit_n_idx((((11 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                    { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                }
                mask = ipa_hw_stats_get_ep_bit_n_idx((((87 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                mask = ipa_hw_stats_get_ep_bit_n_idx((((89 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                mask = ipa_hw_stats_get_ep_bit_n_idx((((91 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                mask = ipa_hw_stats_get_ep_bit_n_idx((((93 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            }
        }
        if (ipa_hw_stats_get_ep_bit_n_idx((((18 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32))) != 0 {
            ep_index = ipa_get_ep_mapping((((18 as i32)) as u32));
            if ((ep_index) == (((1 as i32)).wrapping_neg())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (321 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (321 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (321 as i32));
                            }
                        }
                    }
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail_free_stats_ctx;
            }
            mask = ipa_hw_stats_get_ep_bit_n_idx((((53 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            (*((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize)) = mask;
            if (((*(ipa3_ctx)).platform_type) == ((((2 as i32)) as u32))) {
                mask = ipa_hw_stats_get_ep_bit_n_idx((((97 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            } else {
                if (((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))) {
                    mask = ipa_hw_stats_get_ep_bit_n_idx((((75 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                    { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                }
            }
        }
        if (ipa_hw_stats_get_ep_bit_n_idx((((10 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32))) != 0 {
            ep_index = ipa_get_ep_mapping((((10 as i32)) as u32));
            if ((ep_index) == (((1 as i32)).wrapping_neg())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (350 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (350 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (350 as i32));
                            }
                        }
                    }
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail_free_stats_ctx;
            }
            mask = ipa_hw_stats_get_ep_bit_n_idx((((53 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            (*((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize)) = mask;
            if (((*(ipa3_ctx)).platform_type) == ((((2 as i32)) as u32))) {
                mask = ipa_hw_stats_get_ep_bit_n_idx((((97 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            } else {
                if (((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))) {
                    mask = ipa_hw_stats_get_ep_bit_n_idx((((75 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                    { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                }
            }
        }
        if (ipa_hw_stats_get_ep_bit_n_idx((((12 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32))) != 0 {
            ep_index = ipa_get_ep_mapping((((12 as i32)) as u32));
            if ((ep_index) == (((1 as i32)).wrapping_neg())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (379 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (379 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (379 as i32));
                            }
                        }
                    }
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail_free_stats_ctx;
            }
            mask = ipa_hw_stats_get_ep_bit_n_idx((((53 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            (*((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize)) = mask;
            if (((*(ipa3_ctx)).platform_type) == ((((2 as i32)) as u32))) {
                mask = ipa_hw_stats_get_ep_bit_n_idx((((97 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            } else {
                if (((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))) {
                    mask = ipa_hw_stats_get_ep_bit_n_idx((((75 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                    { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                }
            }
        }
        if (ipa_hw_stats_get_ep_bit_n_idx((((86 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32))) != 0 {
            ep_index = ipa_get_ep_mapping((((86 as i32)) as u32));
            if ((ep_index) == (((1 as i32)).wrapping_neg())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (408 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (408 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (408 as i32));
                            }
                        }
                    }
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail_free_stats_ctx;
            }
            mask = ipa_hw_stats_get_ep_bit_n_idx((((53 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            (*((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize)) = mask;
            if (((*(ipa3_ctx)).platform_type) == ((((2 as i32)) as u32))) {
                mask = ipa_hw_stats_get_ep_bit_n_idx((((97 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            } else {
                if (((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))) {
                    mask = ipa_hw_stats_get_ep_bit_n_idx((((75 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
                    { let __lp = ((((((((((&raw mut (*(teth_stats_init)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((ep_index) as isize))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
                }
            }
        }
        ret = ipa_init_teth_stats(teth_stats_init);
        if ((ret) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d init teth stats fails\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (435 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d init teth stats fails\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (435 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d init teth stats fails\n\0".as_ptr()) as *const u8), ((b"ipa_hw_stats_init\0".as_ptr()) as *const u8), (435 as i32));
                        }
                    }
                }
            }
            break '__lbl_fail_free_stats_ctx;
        }
        (*((*(ipa3_ctx)).hw_stats)).teth_stats_enabled = ((1 as i32)) != 0;
        kfree(((teth_stats_init) as *const core::ffi::c_void));
        return ret;
    } // label: fail_free_stats_ctx
    kfree(((teth_stats_init) as *const core::ffi::c_void));
    kfree((((*(ipa3_ctx)).hw_stats) as *const core::ffi::c_void));
    (*(ipa3_ctx)).hw_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hw_stats);
    return ret;
    0 as i32
}

// source line 450
unsafe extern "C" fn ipa_close_coal_frame(mut coal_cmd_pyld: *mut *mut ipahal_imm_cmd_pyld) {
    let mut i: i32 = 0 as i32;
    let mut valmask: ipahal_reg_valmask = core::mem::zeroed::<ipahal_reg_valmask>();
    let mut reg_write_coal_close: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut offset: u32 = (0 as u32);
    i = ipa_get_ep_mapping((((95 as i32)) as u32));
    (reg_write_coal_close).skip_pipeline_clear = ((0 as i32)) != 0;
    (reg_write_coal_close).pipeline_clear_options = (0 as u32);
    if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
        offset = ipahal_get_reg_ofst((((44 as i32)) as u32));
    } else {
        offset = ipahal_get_ep_reg_offset((((133 as i32)) as u32), ((i) as u32));
    }
    (reg_write_coal_close).offset = offset;
    ipahal_get_aggr_force_close_valmask(i, (((&raw mut (valmask))) as *mut ipahal_reg_valmask));
    (reg_write_coal_close).value = (valmask).val;
    (reg_write_coal_close).value_mask = (valmask).mask;
    (*(coal_cmd_pyld)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (reg_write_coal_close))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
}

// source line 475
unsafe extern "C" fn ipa_validate_quota_stats_sram_size(mut needed_len: u32) -> bool {
    let mut sram_size: u32 = 0 as u32;
    if (((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Not supported ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipa_validate_quota_stats_sram_size\0".as_ptr()) as *const u8), (482 as i32), (*(ipa3_ctx)).ipa_hw_type) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not supported ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipa_validate_quota_stats_sram_size\0".as_ptr()) as *const u8), (482 as i32), (*(ipa3_ctx)).ipa_hw_type);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not supported ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipa_validate_quota_stats_sram_size\0".as_ptr()) as *const u8), (482 as i32), (*(ipa3_ctx)).ipa_hw_type);
                    }
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    sram_size = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_quota_ap_size;
    if ((needed_len) > (sram_size)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d SRAM partition too small: %u needed %u\n\0".as_ptr()) as *const u8), ((b"ipa_validate_quota_stats_sram_size\0".as_ptr()) as *const u8), (489 as i32), sram_size, needed_len) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d SRAM partition too small: %u needed %u\n\0".as_ptr()) as *const u8), ((b"ipa_validate_quota_stats_sram_size\0".as_ptr()) as *const u8), (489 as i32), sram_size, needed_len);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SRAM partition too small: %u needed %u\n\0".as_ptr()) as *const u8), ((b"ipa_validate_quota_stats_sram_size\0".as_ptr()) as *const u8), (489 as i32), sram_size, needed_len);
                    }
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_init_quota_stats(mut pipe_bitmask: *mut u32) -> i32 {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut quota_base: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut quota_base_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut quota_mask: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut quota_mask_pyld: [*mut ipahal_imm_cmd_pyld; 2] = core::mem::zeroed::<[*mut ipahal_imm_cmd_pyld; 2]>();
    let mut coal_cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut desc: [ipa3_desc; 5] = core::mem::zeroed::<[ipa3_desc; 5]>();
    let mut dma_address: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut num_cmd: i32 = 0 as i32;
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    '__lbl_destroy_init_pyld: {
        '__lbl_unmap: {
            '__lbl_destroy_coal_cmd: {
                '__lbl_destroy_quota_mask: {
                    '__lbl_destroy_quota_base: {
                        '__lbl_destroy_imm: {
                            cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
                            quota_base = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                            quota_mask = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                            quota_mask_pyld = { let mut __init: [*mut ipahal_imm_cmd_pyld; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
__init };
                            coal_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
                            desc = { let mut __init: [ipa3_desc; 5] = core::mem::zeroed();
__init[0].r#type = (0 as u32);
__init };
                            num_cmd = (0 as i32);
                            ipa_ep_idx = ((1 as i32)).wrapping_neg();
                            if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
                                return (0 as i32);
                            }
                            if (!(!(pipe_bitmask).is_null())) {
                                return ((1 as i32)).wrapping_neg();
                            }
                            memset((((((&raw mut (*((*(ipa3_ctx)).hw_stats)).quota)) as *mut ipa_hw_stats_quota)) as *mut core::ffi::c_void), (0 as i32), (872u64));
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                                    (*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).quota).init).enabled_bitmask)) as *mut u32)).wrapping_offset((i) as isize)) = (*(pipe_bitmask).wrapping_offset((i) as isize));
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pipe_bitmask[%d]=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (524 as i32), i, (*(pipe_bitmask).wrapping_offset((i) as isize)));
                                            }
                                        }
                                    }
                                }
                            }
                            pyld = ipahal_stats_generate_init_pyld((0 as u32), (((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).quota).init)) as *mut ipahal_stats_init_quota)) as *mut core::ffi::c_void), ((0 as i32)) != 0);
                            if (!(!(pyld).is_null())) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to generate pyld\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (530 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to generate pyld\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (530 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to generate pyld\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (530 as i32));
                                            }
                                        }
                                    }
                                }
                                return ((1 as i32)).wrapping_neg();
                            }
                            if (!(ipa_validate_quota_stats_sram_size((((*(pyld)).len) as u32)))) {
                                ret = ((1 as i32)).wrapping_neg();
                                break '__lbl_destroy_init_pyld;
                            }
                            dma_address = dma_map_single_attrs((*(ipa3_ctx)).pdev, (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut core::ffi::c_void), (((*(pyld)).len) as u64), (((1 as i32)) as u32), (0 as u64));
                            if (dma_mapping_error((*(ipa3_ctx)).pdev, dma_address)) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to DMA map\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (544 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to DMA map\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (544 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to DMA map\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (544 as i32));
                                            }
                                        }
                                    }
                                }
                                ret = ((1 as i32)).wrapping_neg();
                                break '__lbl_destroy_init_pyld;
                            }
                            ipa_ep_idx = ipa_get_ep_mapping((((95 as i32)) as u32));
                            if ((((ipa_ep_idx) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
                                ipa_close_coal_frame((((&raw mut (coal_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld));
                                if (!(!(coal_cmd_pyld).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (554 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (554 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (554 as i32));
                                                }
                                            }
                                        }
                                    }
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_unmap;
                                }
                                ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), coal_cmd_pyld);
                                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                            }
                            (quota_mask).skip_pipeline_clear = ((0 as i32)) != 0;
                            (quota_mask).pipeline_clear_options = (((2 as i32)) as u32);
                            if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
                                (quota_mask).offset = ipahal_get_reg_n_ofst((((104 as i32)) as u32), (*(ipa3_ctx)).ee);
                                (quota_mask).value = (*(pipe_bitmask).wrapping_offset(((0 as i32)) as isize));
                                (quota_mask).value_mask = (((!((0 as i32)))) as u32);
                                (*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (quota_mask))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                if (!(!((*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize))).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (574 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (574 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (574 as i32));
                                                }
                                            }
                                        }
                                    }
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_destroy_coal_cmd;
                                }
                                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*((*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)))).opcode;
                                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*((*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)))).data)) as *mut u8)) as *mut core::ffi::c_void);
                                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*((*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)))).len;
                                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __old };
                            } else {
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_2: bool = true;
                                    '__kf_loop_2: loop {
                                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                                        (quota_mask).value = (*(pipe_bitmask).wrapping_offset((i) as isize));
                                        (quota_mask).value_mask = (((!((0 as i32)))) as u32);
                                        (quota_mask).offset = ipahal_get_reg_nk_offset((((134 as i32)) as u32), (*(ipa3_ctx)).ee, ((i) as u32));
                                        (*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (quota_mask))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                        if (!(!((*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize))).is_null())) {
                                            {
                                                { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (598 as i32)) };
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (598 as i32));
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (598 as i32));
                                                        }
                                                    }
                                                }
                                            }
                                            {
                                                j = ((i).wrapping_sub((1 as i32)));
                                                let mut __kf_first_3: bool = true;
                                                '__kf_loop_3: loop {
                                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
                                                    if !(((j) >= ((0 as i32)))) { break '__kf_loop_3; }
                                                    ipahal_destroy_imm_cmd((*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((j) as isize)));
                                                }
                                            }
                                            ret = ((12 as i32)).wrapping_neg();
                                            break '__lbl_destroy_coal_cmd;
                                        }
                                        ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*((*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)))).opcode;
                                        ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*((*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)))).data)) as *mut u8)) as *mut core::ffi::c_void);
                                        ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*((*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)))).len;
                                        ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                        { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __old };
                                    }
                                }
                            }
                            (quota_base).skip_pipeline_clear = ((0 as i32)) != 0;
                            (quota_base).pipeline_clear_options = (((2 as i32)) as u32);
                            (quota_base).offset = ipahal_get_reg_n_ofst((((103 as i32)) as u32), (*(ipa3_ctx)).ee);
                            (quota_base).value = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_quota_ap_ofst));
                            (quota_base).value_mask = (((!((0 as i32)))) as u32);
                            quota_base_pyld = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (quota_base))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                            if (!(!(quota_base_pyld).is_null())) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (623 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (623 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (623 as i32));
                                            }
                                        }
                                    }
                                }
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_destroy_quota_mask;
                            }
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*(quota_base_pyld)).opcode;
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*(quota_base_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*(quota_base_pyld)).len;
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                            { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __old };
                            (cmd).is_read = ((0 as i32)) != 0;
                            (cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                            (cmd).pipeline_clear_options = (((2 as i32)) as u32);
                            (cmd).size = (((*(pyld)).len) as u32);
                            (cmd).system_addr = dma_address;
                            (cmd).local_addr = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_quota_ap_ofst));
                            cmd_pyld = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                            if (!(!(cmd_pyld).is_null())) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (643 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (643 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (643 as i32));
                                            }
                                        }
                                    }
                                }
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_destroy_quota_base;
                            }
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*(cmd_pyld)).opcode;
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*(cmd_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*(cmd_pyld)).len;
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                            { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __old };
                            ret = ipa3_send_cmd(((num_cmd) as u16), (((&raw mut (desc))) as *mut ipa3_desc));
                            if (ret) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (655 as i32), ret) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (655 as i32), ret);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_init_quota_stats\0".as_ptr()) as *const u8), (655 as i32), ret);
                                            }
                                        }
                                    }
                                }
                                break '__lbl_destroy_imm;
                            }
                            ret = (0 as i32);
                        } // label: destroy_imm
                        ipahal_destroy_imm_cmd(cmd_pyld);
                    } // label: destroy_quota_base
                    ipahal_destroy_imm_cmd(quota_base_pyld);
                } // label: destroy_quota_mask
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((2 as i32)))) { break '__kf_loop_4; }
                        if !((*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize))).is_null() {
                            ipahal_destroy_imm_cmd((*((((&raw mut (quota_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)));
                        }
                    }
                }
            } // label: destroy_coal_cmd
            ipahal_destroy_imm_cmd(coal_cmd_pyld);
        } // label: unmap
        dma_unmap_single_attrs((*(ipa3_ctx)).pdev, dma_address, (((*(pyld)).len) as u64), (((1 as i32)) as u32), (0 as u64));
    } // label: destroy_init_pyld
    ipahal_destroy_stats_init_pyld(pyld);
    return ret;
    0 as i32
}

// source line 678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_get_quota_stats(mut out: *mut ipa_quota_stats_all) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut get_offset: ipahal_stats_get_offset_quota = core::mem::zeroed::<ipahal_stats_get_offset_quota>();
    let mut offset: ipahal_stats_offset = core::mem::zeroed::<ipahal_stats_offset>();
    let mut cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut cmd_pyld: [*mut ipahal_imm_cmd_pyld; 2] = core::mem::zeroed::<[*mut ipahal_imm_cmd_pyld; 2]>();
    let mut mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut desc: [ipa3_desc; 2] = core::mem::zeroed::<[ipa3_desc; 2]>();
    let mut stats: *mut ipahal_stats_quota_all = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_quota_all);
    let mut num_cmd: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ep_idx: i32 = 0 as i32;
    '__lbl_free_dma_mem: {
        '__lbl_destroy_imm: {
            '__lbl_free_stats: {
                get_offset = { let mut __init: ipahal_stats_get_offset_quota = core::mem::zeroed();
__init };
                offset = { let mut __init: ipahal_stats_offset = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
                num_cmd = (0 as i32);
                if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
                    return (0 as i32);
                }
                memset((((((&raw mut (desc))) as *mut ipa3_desc)) as *mut core::ffi::c_void), (0 as i32), (208u64));
                memset((((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                (get_offset).init = ((*((*(ipa3_ctx)).hw_stats)).quota).init;
                ret = ipahal_stats_get_offset((0 as u32), (((((&raw mut (get_offset))) as *mut ipahal_stats_get_offset_quota)) as *mut core::ffi::c_void), (((&raw mut (offset))) as *mut ipahal_stats_offset));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (701 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (701 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (701 as i32), ret);
                                }
                            }
                        }
                    }
                    return ret;
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d offset = %d size = %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (705 as i32), (offset).offset, (((offset).size) as i32));
                        }
                    }
                }
                if (((((offset).size) as i32)) == ((0 as i32))) {
                    return (0 as i32);
                }
                (mem).size = (((offset).size) as u32);
                (mem).base = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (((&raw mut (mem).phys_base)) as *mut u64), (3264 as u32));
                if (!(!((mem).base).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to alloc DMA memory\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (716 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc DMA memory\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (716 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc DMA memory\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (716 as i32));
                                }
                            }
                        }
                    }
                    return ret;
                }
                if ((((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
                    ipa_close_coal_frame((((((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))) as *mut *mut ipahal_imm_cmd_pyld));
                    if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (725 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (725 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (725 as i32));
                                    }
                                }
                            }
                        }
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_dma_mem;
                    }
                    ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                }
                (cmd).is_read = ((1 as i32)) != 0;
                (cmd).clear_after_read = ((1 as i32)) != 0;
                (cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                (cmd).pipeline_clear_options = (0 as u32);
                (cmd).size = (mem).size;
                (cmd).system_addr = (mem).phys_base;
                (cmd).local_addr = (((((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_quota_ap_ofst))).wrapping_add((offset).offset));
                (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (744 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (744 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (744 as i32));
                                }
                            }
                        }
                    }
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_dma_mem;
                }
                ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                ret = ipa3_send_cmd(((num_cmd) as u16), (((&raw mut (desc))) as *mut ipa3_desc));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (753 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (753 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (753 as i32), ret);
                                }
                            }
                        }
                    }
                    break '__lbl_destroy_imm;
                }
                stats = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1152u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1152u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_quota_all);
                if (!(!(stats).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_destroy_imm;
                }
                ret = ipahal_parse_stats((0 as u32), (((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).quota).init)) as *mut ipahal_stats_init_quota)) as *mut core::ffi::c_void), (mem).base, ((stats) as *mut core::ffi::c_void));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to parse stats (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (766 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to parse stats (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (766 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to parse stats (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_quota_stats\0".as_ptr()) as *const u8), (766 as i32), ret);
                                }
                            }
                        }
                    }
                    break '__lbl_free_stats;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((134 as i32)))) { break '__kf_loop_1; }
                        ep_idx = ipa_get_ep_mapping(((i) as u32));
                        if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                            continue '__kf_loop_1;
                        }
                        if ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).client) != (((i) as u32))) {
                            continue '__kf_loop_1;
                        }
                        { let __lp = ((&raw mut ((*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).quota).stats).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).stats)) as *mut ipahal_stats_quota)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).quota).stats).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).stats)) as *mut ipahal_stats_quota)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts) as u32)); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).quota).stats).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).stats)) as *mut ipahal_stats_quota)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).quota).stats).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((*((((&raw mut (*(stats)).stats)) as *mut ipahal_stats_quota)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts) as u32)); *__lp = __nv; __nv };
                    }
                }
                if !(out).is_null() {
                    (*(out)) = ((*((*(ipa3_ctx)).hw_stats)).quota).stats;
                }
                ret = (0 as i32);
            } // label: free_stats
            kfree(((stats) as *const core::ffi::c_void));
        } // label: destroy_imm
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_cmd))) { break '__kf_loop_2; }
                ipahal_destroy_imm_cmd((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)));
            }
        }
    } // label: free_dma_mem
    dma_free_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (mem).base, (mem).phys_base);
    return ret;
    0 as i32
}

// source line 809
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_reset_quota_stats(mut client: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut stats: *mut ipa_quota_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_quota_stats);
    let mut ep_idx: i32 = 0 as i32;
    if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
        return (0 as i32);
    }
    if ((client) >= ((((134 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_quota_stats\0".as_ptr()) as *const u8), (819 as i32), client) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_quota_stats\0".as_ptr()) as *const u8), (819 as i32), client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_quota_stats\0".as_ptr()) as *const u8), (819 as i32), client);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = ipa_get_quota_stats((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_quota_stats_all));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa_get_quota_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_quota_stats\0".as_ptr()) as *const u8), (826 as i32), ret) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa_get_quota_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_quota_stats\0".as_ptr()) as *const u8), (826 as i32), ret);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa_get_quota_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_quota_stats\0".as_ptr()) as *const u8), (826 as i32), ret);
                    }
                }
            }
        }
        return ret;
    }
    ep_idx = ipa_get_ep_mapping(client);
    if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d EP not allocated for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_quota_stats\0".as_ptr()) as *const u8), (832 as i32), client) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP not allocated for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_quota_stats\0".as_ptr()) as *const u8), (832 as i32), client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP not allocated for client %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_quota_stats\0".as_ptr()) as *const u8), (832 as i32), client);
                    }
                }
            }
        }
        return (22 as i32);
    }
    stats = (((((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).quota).stats).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))) as *mut ipa_quota_stats);
    memset(((stats) as *mut core::ffi::c_void), (0 as i32), (24u64));
    return (0 as i32);
}

// source line 842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_reset_all_quota_stats() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut stats: *mut ipa_quota_stats_all = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_quota_stats_all);
    if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
        return (0 as i32);
    }
    ret = ipa_get_quota_stats((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_quota_stats_all));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa_get_quota_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_quota_stats\0".as_ptr()) as *const u8), (853 as i32), ret) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa_get_quota_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_quota_stats\0".as_ptr()) as *const u8), (853 as i32), ret);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa_get_quota_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_quota_stats\0".as_ptr()) as *const u8), (853 as i32), ret);
                    }
                }
            }
        }
        return ret;
    }
    stats = (((&raw mut ((*((*(ipa3_ctx)).hw_stats)).quota).stats)) as *mut ipa_quota_stats_all);
    memset(((stats) as *mut core::ffi::c_void), (0 as i32), (864u64));
    return (0 as i32);
}

// source line 863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_init_teth_stats(mut r#in: *mut ipa_teth_stats_endpoints) -> i32 {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut teth_base: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut teth_base_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut teth_mask: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut teth_mask_pyld: [*mut ipahal_imm_cmd_pyld; 2] = core::mem::zeroed::<[*mut ipahal_imm_cmd_pyld; 2]>();
    let mut coal_cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut desc: [ipa3_desc; 5] = core::mem::zeroed::<[ipa3_desc; 5]>();
    let mut dma_address: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut reg_idx: i32 = 0 as i32;
    let mut num_cmd: i32 = 0 as i32;
    let mut has_cons: bool = false;
    '__lbl_destroy_init_pyld: {
        '__lbl_unmap: {
            '__lbl_destroy_coal_cmd: {
                '__lbl_destroy_teth_mask: {
                    '__lbl_destroy_teth_base: {
                        '__lbl_destroy_imm: {
                            cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
                            teth_base = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                            teth_mask = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                            teth_mask_pyld = { let mut __init: [*mut ipahal_imm_cmd_pyld; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
__init };
                            coal_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
                            desc = { let mut __init: [ipa3_desc; 5] = core::mem::zeroed();
__init[0].r#type = (0 as u32);
__init };
                            num_cmd = (0 as i32);
                            if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
                                return (0 as i32);
                            }
                            if (((!(!(r#in).is_null()))) || ((((!(((*((((&raw mut (*(r#in)).prod_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0))) && ((!(((*((((&raw mut (*(r#in)).prod_mask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) != 0)))))) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (885 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (885 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (885 as i32));
                                            }
                                        }
                                    }
                                }
                                return ((22 as i32)).wrapping_neg();
                            }
                            reg_idx = (0 as i32);
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((36 as i32)))) { break '__kf_loop_1; }
                                    if ((((i) > ((0 as i32)))) && ((!(({ let __a: i32 = i; let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
                                        { let __old = reg_idx; let __nv = (__old).wrapping_add(1); reg_idx = __nv; __old };
                                    }
                                    if ((((*((((&raw mut (*(r#in)).prod_mask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) & (ipahal_get_ep_bit(((i) as u32))))) != 0 {
                                        has_cons = ((0 as i32)) != 0;
                                        {
                                            j = (0 as i32);
                                            let mut __kf_first_2: bool = true;
                                            '__kf_loop_2: loop {
                                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                                if !(((j) < ((2 as i32)))) { break '__kf_loop_2; }
                                                if ((*((((((((&raw mut (*(r#in)).dst_ep_mask)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize))) != 0 {
                                                    has_cons = ((1 as i32)) != 0;
                                                }
                                            }
                                        }
                                        if (!(has_cons)) {
                                            {
                                                { {
}
_printk(((b"\x013ipa %s:%d prod %d doesn't have cons\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (902 as i32), i) };
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d prod %d doesn't have cons\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (902 as i32), i);
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d prod %d doesn't have cons\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (902 as i32), i);
                                                        }
                                                    }
                                                }
                                            }
                                            return ((22 as i32)).wrapping_neg();
                                        }
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d prod_mask=[0x%x][0x%x]\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (909 as i32), (*((((&raw mut (*(r#in)).prod_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(r#in)).prod_mask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d prod_mask=[0x%x][0x%x]\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (909 as i32), (*((((&raw mut (*(r#in)).prod_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(r#in)).prod_mask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
                                        }
                                    }
                                }
                            }
                            memset((((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).teth).init)) as *mut ipahal_stats_init_tethering)) as *mut core::ffi::c_void), (0 as i32), (296u64));
                            {
                                i = (0 as i32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((36 as i32)))) { break '__kf_loop_3; }
                                    memset((((((((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).teth).prod_stats_sum)) as *mut ipa_quota_stats_all)).wrapping_offset((i) as isize))) as *mut ipa_quota_stats_all)) as *mut core::ffi::c_void), (0 as i32), (864u64));
                                    memset((((((((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).teth).prod_stats)) as *mut ipa_quota_stats_all)).wrapping_offset((i) as isize))) as *mut ipa_quota_stats_all)) as *mut core::ffi::c_void), (0 as i32), (864u64));
                                }
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((2 as i32)))) { break '__kf_loop_4; }
                                    (*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).teth).init).prod_bitmask)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(r#in)).prod_mask)) as *mut u32)).wrapping_offset((i) as isize));
                                }
                            }
                            memcpy((((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).teth).init).cons_bitmask)) as *mut [u32; 2])) as *mut core::ffi::c_void), (((((&raw mut (*(r#in)).dst_ep_mask)) as *mut [u32; 2])) as *const core::ffi::c_void), (288u64));
                            pyld = ipahal_stats_generate_init_pyld((((1 as i32)) as u32), (((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).teth).init)) as *mut ipahal_stats_init_tethering)) as *mut core::ffi::c_void), ((0 as i32)) != 0);
                            if (!(!(pyld).is_null())) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to generate pyld\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (930 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to generate pyld\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (930 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to generate pyld\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (930 as i32));
                                            }
                                        }
                                    }
                                }
                                return ((1 as i32)).wrapping_neg();
                            }
                            if (((((*(pyld)).len) as u32)) > ((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_tethering_size)) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d SRAM partition too small: %d needed %d\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (936 as i32), (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_tethering_size, (((*(pyld)).len) as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d SRAM partition too small: %d needed %d\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (936 as i32), (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_tethering_size, (((*(pyld)).len) as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SRAM partition too small: %d needed %d\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (936 as i32), (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_tethering_size, (((*(pyld)).len) as i32));
                                            }
                                        }
                                    }
                                }
                                ret = ((1 as i32)).wrapping_neg();
                                break '__lbl_destroy_init_pyld;
                            }
                            dma_address = dma_map_single_attrs((*(ipa3_ctx)).pdev, (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut core::ffi::c_void), (((*(pyld)).len) as u64), (((1 as i32)) as u32), (0 as u64));
                            if (dma_mapping_error((*(ipa3_ctx)).pdev, dma_address)) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to DMA map\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (946 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to DMA map\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (946 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to DMA map\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (946 as i32));
                                            }
                                        }
                                    }
                                }
                                ret = ((1 as i32)).wrapping_neg();
                                break '__lbl_destroy_init_pyld;
                            }
                            if ((((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
                                ipa_close_coal_frame((((&raw mut (coal_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld));
                                if (!(!(coal_cmd_pyld).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (956 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (956 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (956 as i32));
                                                }
                                            }
                                        }
                                    }
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_unmap;
                                }
                                ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), coal_cmd_pyld);
                                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                            }
                            (teth_mask).skip_pipeline_clear = ((0 as i32)) != 0;
                            (teth_mask).pipeline_clear_options = (((2 as i32)) as u32);
                            (teth_mask).value_mask = (((!((0 as i32)))) as u32);
                            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_5: bool = true;
                                    '__kf_loop_5: loop {
                                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((i) < ((2 as i32)))) { break '__kf_loop_5; }
                                        (teth_mask).offset = ipahal_get_reg_nk_offset((((138 as i32)) as u32), (*(ipa3_ctx)).ee, ((i) as u32));
                                        (teth_mask).value = (*((((&raw mut (*(r#in)).prod_mask)) as *mut u32)).wrapping_offset((i) as isize));
                                        (*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (teth_mask))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                        if (!(!((*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize))).is_null())) {
                                            {
                                                { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (979 as i32)) };
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (979 as i32));
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (979 as i32));
                                                        }
                                                    }
                                                }
                                            }
                                            {
                                                j = ((i).wrapping_sub((1 as i32)));
                                                let mut __kf_first_6: bool = true;
                                                '__kf_loop_6: loop {
                                                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
                                                    if !(((j) >= ((0 as i32)))) { break '__kf_loop_6; }
                                                    ipahal_destroy_imm_cmd((*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((j) as isize)));
                                                    (*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
                                                }
                                            }
                                            ret = ((12 as i32)).wrapping_neg();
                                            break '__lbl_destroy_coal_cmd;
                                        }
                                        ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*((*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)))).opcode;
                                        ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*((*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)))).data)) as *mut u8)) as *mut core::ffi::c_void);
                                        ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*((*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)))).len;
                                        ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                        { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                                    }
                                }
                            } else {
                                (teth_mask).offset = ipahal_get_reg_n_ofst((((106 as i32)) as u32), (*(ipa3_ctx)).ee);
                                (teth_mask).value = (*((((&raw mut (*(r#in)).prod_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                                (*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (teth_mask))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                if (!(!((*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize))).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (1004 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (1004 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (1004 as i32));
                                                }
                                            }
                                        }
                                    }
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_destroy_coal_cmd;
                                }
                                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*((*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)))).opcode;
                                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*((*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)))).data)) as *mut u8)) as *mut core::ffi::c_void);
                                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*((*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)))).len;
                                ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                            }
                            (teth_base).skip_pipeline_clear = ((0 as i32)) != 0;
                            (teth_base).pipeline_clear_options = (((2 as i32)) as u32);
                            (teth_base).offset = ipahal_get_reg_n_ofst((((105 as i32)) as u32), (*(ipa3_ctx)).ee);
                            (teth_base).value = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_tethering_ofst));
                            (teth_base).value_mask = (((!((0 as i32)))) as u32);
                            teth_base_pyld = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (teth_base))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                            if (!(!(teth_base_pyld).is_null())) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (1025 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (1025 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (1025 as i32));
                                            }
                                        }
                                    }
                                }
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_destroy_teth_mask;
                            }
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*(teth_base_pyld)).opcode;
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*(teth_base_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*(teth_base_pyld)).len;
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                            { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                            (cmd).is_read = ((0 as i32)) != 0;
                            (cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                            (cmd).pipeline_clear_options = (((2 as i32)) as u32);
                            (cmd).size = (((*(pyld)).len) as u32);
                            (cmd).system_addr = dma_address;
                            (cmd).local_addr = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_tethering_ofst));
                            cmd_pyld = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                            if (!(!(cmd_pyld).is_null())) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (1045 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (1045 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (1045 as i32));
                                            }
                                        }
                                    }
                                }
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_destroy_teth_base;
                            }
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*(cmd_pyld)).opcode;
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*(cmd_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*(cmd_pyld)).len;
                            ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                            { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                            ret = ipa3_send_cmd(((num_cmd) as u16), (((&raw mut (desc))) as *mut ipa3_desc));
                            if (ret) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (1057 as i32), ret) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (1057 as i32), ret);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_init_teth_stats\0".as_ptr()) as *const u8), (1057 as i32), ret);
                                            }
                                        }
                                    }
                                }
                                break '__lbl_destroy_imm;
                            }
                            ret = (0 as i32);
                        } // label: destroy_imm
                        ipahal_destroy_imm_cmd(cmd_pyld);
                    } // label: destroy_teth_base
                    ipahal_destroy_imm_cmd(teth_base_pyld);
                } // label: destroy_teth_mask
                {
                    i = (0 as i32);
                    let mut __kf_first_7: bool = true;
                    '__kf_loop_7: loop {
                        if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((2 as i32)))) { break '__kf_loop_7; }
                        if !((*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize))).is_null() {
                            ipahal_destroy_imm_cmd((*((((&raw mut (teth_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)));
                        }
                    }
                }
            } // label: destroy_coal_cmd
            if !(coal_cmd_pyld).is_null() {
                ipahal_destroy_imm_cmd(coal_cmd_pyld);
            }
        } // label: unmap
        dma_unmap_single_attrs((*(ipa3_ctx)).pdev, dma_address, (((*(pyld)).len) as u64), (((1 as i32)) as u32), (0 as u64));
    } // label: destroy_init_pyld
    ipahal_destroy_stats_init_pyld(pyld);
    return ret;
    0 as i32
}

// source line 1082
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_get_teth_stats() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut prod_reg: i32 = 0 as i32;
    let mut cons_reg: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut get_offset: ipahal_stats_get_offset_tethering = core::mem::zeroed::<ipahal_stats_get_offset_tethering>();
    let mut offset: ipahal_stats_offset = core::mem::zeroed::<ipahal_stats_offset>();
    let mut cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut cmd_pyld: [*mut ipahal_imm_cmd_pyld; 2] = core::mem::zeroed::<[*mut ipahal_imm_cmd_pyld; 2]>();
    let mut mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut desc: [ipa3_desc; 2] = core::mem::zeroed::<[ipa3_desc; 2]>();
    let mut stats_all: *mut ipahal_stats_tethering_all = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_tethering_all);
    let mut sw_stats: *mut ipa_hw_stats_teth = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hw_stats_teth);
    let mut stats: *mut ipahal_stats_tethering = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_tethering);
    let mut quota_stats: *mut ipa_quota_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_quota_stats);
    let mut init: *mut ipahal_stats_init_tethering = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_tethering);
    let mut num_cmd: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut prod_idx: i32 = 0 as i32;
    let mut cons_idx: i32 = 0 as i32;
    '__lbl_free_dma_mem: {
        '__lbl_destroy_imm: {
            '__lbl_free_stats: {
                offset = { let mut __init: ipahal_stats_offset = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
                num_cmd = (0 as i32);
                if (!(((((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0))) && (((((*((*(ipa3_ctx)).hw_stats)).teth_stats_enabled) as i32)) != 0)))) {
                    return (0 as i32);
                }
                sw_stats = (((&raw mut (*((*(ipa3_ctx)).hw_stats)).teth)) as *mut ipa_hw_stats_teth);
                init = (((&raw mut ((*((*(ipa3_ctx)).hw_stats)).teth).init)) as *mut ipahal_stats_init_tethering);
                memset((((((&raw mut (desc))) as *mut ipa3_desc)) as *mut core::ffi::c_void), (0 as i32), (208u64));
                memset((((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                memset((((((&raw mut (get_offset))) as *mut ipahal_stats_get_offset_tethering)) as *mut core::ffi::c_void), (0 as i32), (296u64));
                (get_offset).init = ((*((*(ipa3_ctx)).hw_stats)).teth).init;
                ret = ipahal_stats_get_offset((((1 as i32)) as u32), (((((&raw mut (get_offset))) as *mut ipahal_stats_get_offset_tethering)) as *mut core::ffi::c_void), (((&raw mut (offset))) as *mut ipahal_stats_offset));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1116 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1116 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1116 as i32), ret);
                                }
                            }
                        }
                    }
                    return ret;
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d offset = %d size = %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1120 as i32), (offset).offset, (((offset).size) as i32));
                        }
                    }
                }
                if (((((offset).size) as i32)) == ((0 as i32))) {
                    return (0 as i32);
                }
                (mem).size = (((offset).size) as u32);
                (mem).base = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (((&raw mut (mem).phys_base)) as *mut u64), (3264 as u32));
                if (!(!((mem).base).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to alloc DMA memory\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1131 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc DMA memory\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1131 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc DMA memory\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1131 as i32));
                                }
                            }
                        }
                    }
                    return ret;
                }
                if ((((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
                    ipa_close_coal_frame((((((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))) as *mut *mut ipahal_imm_cmd_pyld));
                    if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1140 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1140 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1140 as i32));
                                    }
                                }
                            }
                        }
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_dma_mem;
                    }
                    ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                }
                (cmd).is_read = ((1 as i32)) != 0;
                (cmd).clear_after_read = ((1 as i32)) != 0;
                (cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                (cmd).pipeline_clear_options = (0 as u32);
                (cmd).size = (mem).size;
                (cmd).system_addr = (mem).phys_base;
                (cmd).local_addr = (((((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_tethering_ofst))).wrapping_add((offset).offset));
                (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1159 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1159 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1159 as i32));
                                }
                            }
                        }
                    }
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_destroy_imm;
                }
                ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                ret = ipa3_send_cmd(((num_cmd) as u16), (((&raw mut (desc))) as *mut ipa3_desc));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1168 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1168 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1168 as i32), ret);
                                }
                            }
                        }
                    }
                    break '__lbl_destroy_imm;
                }
                stats_all = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((41472u64));
    {
    }
} else {
    _res = vmalloc_noprof((41472u64));
}
_res } }) as *mut ipahal_stats_tethering_all);
                if (!(!(stats_all).is_null())) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc memory\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1174 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc memory\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1174 as i32));
                                }
                            }
                        }
                    }
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_destroy_imm;
                }
                ret = ipahal_parse_stats((((1 as i32)) as u32), (((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).teth).init)) as *mut ipahal_stats_init_tethering)) as *mut core::ffi::c_void), (mem).base, ((stats_all) as *mut core::ffi::c_void));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to parse stats_all (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1182 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to parse stats_all (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1182 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to parse stats_all (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1182 as i32), ret);
                                }
                            }
                        }
                    }
                    break '__lbl_free_stats;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((36 as i32)))) { break '__kf_loop_1; }
                        memset((((((((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).teth).prod_stats)) as *mut ipa_quota_stats_all)).wrapping_offset((i) as isize))) as *mut ipa_quota_stats_all)) as *mut core::ffi::c_void), (0 as i32), (864u64));
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((134 as i32)))) { break '__kf_loop_2; }
                        {
                            j = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < ((134 as i32)))) { break '__kf_loop_3; }
                                prod_idx = ipa_get_ep_mapping(((i) as u32));
                                cons_idx = ipa_get_ep_mapping(((j) as u32));
                                if ((((prod_idx) == (((1 as i32)).wrapping_neg()))) || (((((prod_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                                    continue '__kf_loop_3;
                                }
                                if ((((cons_idx) == (((1 as i32)).wrapping_neg()))) || (((((cons_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                                    continue '__kf_loop_3;
                                }
                                prod_reg = ((ipahal_get_ep_reg_idx(((prod_idx) as u32))) as i32);
                                cons_reg = ((ipahal_get_ep_reg_idx(((cons_idx) as u32))) as i32);
                                if ((((((*((((&raw mut (*(init)).prod_bitmask)) as *mut u32)).wrapping_offset((prod_reg) as isize))) & (ipahal_get_ep_bit(((prod_idx) as u32))))) != 0) && (((((*((((((((&raw mut (*(init)).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((prod_idx) as isize))) as *mut u32)).wrapping_offset((cons_reg) as isize))) & (ipahal_get_ep_bit(((cons_idx) as u32))))) != 0)) {
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d prod %d cons %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1219 as i32), prod_idx, cons_idx);
                                            }
                                        }
                                    }
                                    stats = (((((((((((&raw mut (*(stats_all)).stats)) as *mut [ipahal_stats_tethering; 36])).wrapping_offset((prod_idx) as isize))) as *mut ipahal_stats_tethering)).wrapping_offset((cons_idx) as isize))) as *mut ipahal_stats_tethering);
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_ipv4_bytes %lld\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1222 as i32), (*(stats)).num_ipv4_bytes);
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_ipv4_pkts %lld\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1224 as i32), (*(stats)).num_ipv4_pkts);
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_ipv6_pkts %lld\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1226 as i32), (*(stats)).num_ipv6_pkts);
                                            }
                                        }
                                    }
                                    {
                                        (0 as i32);
                                        if !(ipa3_ctx).is_null() {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_ipv6_bytes %lld\n\0".as_ptr()) as *const u8), ((b"ipa_get_teth_stats\0".as_ptr()) as *const u8), (1228 as i32), (*(stats)).num_ipv6_bytes);
                                            }
                                        }
                                    }
                                    quota_stats = (((((((&raw mut ((*((((&raw mut (*(sw_stats)).prod_stats)) as *mut ipa_quota_stats_all)).wrapping_offset((prod_idx) as isize))).client)) as *mut ipa_quota_stats)).wrapping_offset((cons_idx) as isize))) as *mut ipa_quota_stats);
                                    (*(quota_stats)).num_ipv4_bytes = (*(stats)).num_ipv4_bytes;
                                    (*(quota_stats)).num_ipv4_pkts = (((*(stats)).num_ipv4_pkts) as u32);
                                    (*(quota_stats)).num_ipv6_bytes = (*(stats)).num_ipv6_bytes;
                                    (*(quota_stats)).num_ipv6_pkts = (((*(stats)).num_ipv6_pkts) as u32);
                                    quota_stats = (((((((&raw mut ((*((((&raw mut (*(sw_stats)).prod_stats_sum)) as *mut ipa_quota_stats_all)).wrapping_offset((prod_idx) as isize))).client)) as *mut ipa_quota_stats)).wrapping_offset((cons_idx) as isize))) as *mut ipa_quota_stats);
                                    { let __lp = ((&raw mut (*(quota_stats)).num_ipv4_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(stats)).num_ipv4_bytes); *__lp = __nv; __nv };
                                    { let __lp = ((&raw mut (*(quota_stats)).num_ipv4_pkts)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(stats)).num_ipv4_pkts) as u32)); *__lp = __nv; __nv };
                                    { let __lp = ((&raw mut (*(quota_stats)).num_ipv6_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(stats)).num_ipv6_bytes); *__lp = __nv; __nv };
                                    { let __lp = ((&raw mut (*(quota_stats)).num_ipv6_pkts)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(stats)).num_ipv6_pkts) as u32)); *__lp = __nv; __nv };
                                }
                            }
                        }
                    }
                }
                ret = (0 as i32);
            } // label: free_stats
            vfree(((stats_all) as *const core::ffi::c_void));
            stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_tethering);
        } // label: destroy_imm
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_cmd))) { break '__kf_loop_4; }
                ipahal_destroy_imm_cmd((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)));
            }
        }
    } // label: free_dma_mem
    dma_free_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (mem).base, (mem).phys_base);
    return ret;
    0 as i32
}

// source line 1270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_query_teth_stats(mut prod: u32, mut out: *mut ipa_quota_stats_all, mut reset: bool) -> i32 {
    let mut ipa_ep_idx: i32 = 0 as i32;
    if (!(((((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0))) && (((((*((*(ipa3_ctx)).hw_stats)).teth_stats_enabled) as i32)) != 0)))) {
        return (0 as i32);
    }
    if (((!(((((prod) < ((((134 as i32)) as u32)))) && (((((prod) & ((((1 as i32)) as u32)))) == ((0 as u32)))))))) || (((ipa_get_ep_mapping(prod)) == (((1 as i32)).wrapping_neg())))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_query_teth_stats\0".as_ptr()) as *const u8), (1280 as i32), prod) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_query_teth_stats\0".as_ptr()) as *const u8), (1280 as i32), prod);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_query_teth_stats\0".as_ptr()) as *const u8), (1280 as i32), prod);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ipa_ep_idx = ipa_get_ep_mapping(prod);
    if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d EP not allocated for prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_query_teth_stats\0".as_ptr()) as *const u8), (1286 as i32), prod) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP not allocated for prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_query_teth_stats\0".as_ptr()) as *const u8), (1286 as i32), prod);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP not allocated for prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_query_teth_stats\0".as_ptr()) as *const u8), (1286 as i32), prod);
                    }
                }
            }
        }
        return (22 as i32);
    }
    if reset {
        (*(out)) = (*((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).teth).prod_stats)) as *mut ipa_quota_stats_all)).wrapping_offset((ipa_ep_idx) as isize));
    } else {
        (*(out)) = (*((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).teth).prod_stats_sum)) as *mut ipa_quota_stats_all)).wrapping_offset((ipa_ep_idx) as isize));
    }
    return (0 as i32);
}

// source line 1298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_reset_teth_stats(mut prod: u32, mut cons: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut stats: *mut ipa_quota_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_quota_stats);
    let mut prod_ep_idx: i32 = 0 as i32;
    let mut cons_ep_idx: i32 = 0 as i32;
    if (!(((((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0))) && (((((*((*(ipa3_ctx)).hw_stats)).teth_stats_enabled) as i32)) != 0)))) {
        return (0 as i32);
    }
    if (((!(((((prod) < ((((134 as i32)) as u32)))) && (((((prod) & ((((1 as i32)) as u32)))) == ((0 as u32)))))))) || ((!(((((cons) < ((((134 as i32)) as u32)))) && (((((cons) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid prod %d or cons %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_teth_stats\0".as_ptr()) as *const u8), (1309 as i32), prod, cons) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid prod %d or cons %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_teth_stats\0".as_ptr()) as *const u8), (1309 as i32), prod, cons);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid prod %d or cons %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_teth_stats\0".as_ptr()) as *const u8), (1309 as i32), prod, cons);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    prod_ep_idx = ipa_get_ep_mapping(prod);
    if ((prod_ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d EP not allocated for prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_teth_stats\0".as_ptr()) as *const u8), (1315 as i32), prod) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP not allocated for prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_teth_stats\0".as_ptr()) as *const u8), (1315 as i32), prod);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP not allocated for prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_teth_stats\0".as_ptr()) as *const u8), (1315 as i32), prod);
                    }
                }
            }
        }
        return (22 as i32);
    }
    cons_ep_idx = ipa_get_ep_mapping(cons);
    if ((cons_ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d EP not allocated for cons %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_teth_stats\0".as_ptr()) as *const u8), (1321 as i32), cons) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP not allocated for cons %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_teth_stats\0".as_ptr()) as *const u8), (1321 as i32), cons);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP not allocated for cons %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_teth_stats\0".as_ptr()) as *const u8), (1321 as i32), cons);
                    }
                }
            }
        }
        return (22 as i32);
    }
    ret = ipa_get_teth_stats();
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa_get_teth_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_teth_stats\0".as_ptr()) as *const u8), (1328 as i32), ret) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa_get_teth_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_teth_stats\0".as_ptr()) as *const u8), (1328 as i32), ret);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa_get_teth_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_teth_stats\0".as_ptr()) as *const u8), (1328 as i32), ret);
                    }
                }
            }
        }
        return ret;
    }
    stats = (((((((&raw mut ((*((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).teth).prod_stats_sum)) as *mut ipa_quota_stats_all)).wrapping_offset((prod_ep_idx) as isize))).client)) as *mut ipa_quota_stats)).wrapping_offset((cons_ep_idx) as isize))) as *mut ipa_quota_stats);
    memset(((stats) as *mut core::ffi::c_void), (0 as i32), (24u64));
    return (0 as i32);
}

// source line 1338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_reset_all_cons_teth_stats(mut prod: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut stats: *mut ipa_quota_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_quota_stats);
    let mut ipa_ep_idx: i32 = 0 as i32;
    if (!(((((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0))) && (((((*((*(ipa3_ctx)).hw_stats)).teth_stats_enabled) as i32)) != 0)))) {
        return (0 as i32);
    }
    if (!(((((prod) < ((((134 as i32)) as u32)))) && (((((prod) & ((((1 as i32)) as u32)))) == ((0 as u32))))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_cons_teth_stats\0".as_ptr()) as *const u8), (1350 as i32), prod) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_cons_teth_stats\0".as_ptr()) as *const u8), (1350 as i32), prod);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_cons_teth_stats\0".as_ptr()) as *const u8), (1350 as i32), prod);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ipa_ep_idx = ipa_get_ep_mapping(prod);
    if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d EP not allocated for prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_cons_teth_stats\0".as_ptr()) as *const u8), (1356 as i32), prod) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP not allocated for prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_cons_teth_stats\0".as_ptr()) as *const u8), (1356 as i32), prod);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP not allocated for prod %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_cons_teth_stats\0".as_ptr()) as *const u8), (1356 as i32), prod);
                    }
                }
            }
        }
        return (22 as i32);
    }
    ret = ipa_get_teth_stats();
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa_get_teth_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_cons_teth_stats\0".as_ptr()) as *const u8), (1363 as i32), ret) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa_get_teth_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_cons_teth_stats\0".as_ptr()) as *const u8), (1363 as i32), ret);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa_get_teth_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_cons_teth_stats\0".as_ptr()) as *const u8), (1363 as i32), ret);
                    }
                }
            }
        }
        return ret;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_1; }
            stats = (((((((&raw mut ((*((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).teth).prod_stats_sum)) as *mut ipa_quota_stats_all)).wrapping_offset((ipa_ep_idx) as isize))).client)) as *mut ipa_quota_stats)).wrapping_offset((i) as isize))) as *mut ipa_quota_stats);
            memset(((stats) as *mut core::ffi::c_void), (0 as i32), (24u64));
        }
    }
    return (0 as i32);
}

// source line 1376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_reset_all_teth_stats() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut stats: *mut ipa_quota_stats_all = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_quota_stats_all);
    if (!(((((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0))) && (((((*((*(ipa3_ctx)).hw_stats)).teth_stats_enabled) as i32)) != 0)))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((134 as i32)))) { break '__kf_loop_1; }
            if ((((((i) < ((134 as i32)))) && (((((i) & ((1 as i32)))) == ((0 as i32)))))) && (((ipa_get_ep_mapping(((i) as u32))) != (((1 as i32)).wrapping_neg())))) {
                ret = ipa_get_teth_stats();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d ipa_get_teth_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_teth_stats\0".as_ptr()) as *const u8), (1391 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa_get_teth_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_teth_stats\0".as_ptr()) as *const u8), (1391 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa_get_teth_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_teth_stats\0".as_ptr()) as *const u8), (1391 as i32), ret);
                                }
                            }
                        }
                    }
                    return ret;
                }
                break '__kf_loop_1;
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((36 as i32)))) { break '__kf_loop_2; }
            stats = (((((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).teth).prod_stats_sum)) as *mut ipa_quota_stats_all)).wrapping_offset((i) as isize))) as *mut ipa_quota_stats_all);
            memset(((stats) as *mut core::ffi::c_void), (0 as i32), (864u64));
        }
    }
    return (0 as i32);
}

// source line 1408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_init_flt_rt_stats() -> i32 {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut smem_ofst: i32 = 0 as i32;
    let mut smem_size: i32 = 0 as i32;
    let mut stats_base_flt_v4: i32 = 0 as i32;
    let mut stats_base_flt_v6: i32 = 0 as i32;
    let mut stats_base_rt_v4: i32 = 0 as i32;
    let mut stats_base_rt_v6: i32 = 0 as i32;
    let mut cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut flt_v4_base: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut flt_v4_base_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut flt_v6_base: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut flt_v6_base_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut rt_v4_base: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut rt_v4_base_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut rt_v6_base: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut rt_v6_base_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut coal_cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut desc: [ipa3_desc; 6] = core::mem::zeroed::<[ipa3_desc; 6]>();
    let mut dma_address: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut num_cmd: i32 = 0 as i32;
    '__lbl_destroy_init_pyld: {
        '__lbl_unmap: {
            '__lbl_destroy_coal_cmd: {
                '__lbl_destroy_flt_v4_base: {
                    '__lbl_destroy_flt_v6_base: {
                        '__lbl_destroy_rt_v4_base: {
                            '__lbl_destroy_rt_v6_base: {
                                '__lbl_destroy_imm: {
                                    cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
                                    flt_v4_base = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                                    flt_v6_base = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                                    rt_v4_base = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                                    rt_v6_base = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                                    coal_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
                                    desc = { let mut __init: [ipa3_desc; 6] = core::mem::zeroed();
__init[0].r#type = (0 as u32);
__init };
                                    num_cmd = (0 as i32);
                                    if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
                                        return (0 as i32);
                                    }
                                    smem_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as i32);
                                    smem_size = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_size) as i32);
                                    pyld = ipahal_stats_generate_init_pyld((((2 as i32)) as u32), (((((128 as i32)) as u64)) as *mut core::ffi::c_void), ((0 as i32)) != 0);
                                    if (!(!(pyld).is_null())) {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to generate pyld\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1439 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to generate pyld\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1439 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to generate pyld\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1439 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        return ((1 as i32)).wrapping_neg();
                                    }
                                    if (((((*(pyld)).len) as i32)) > (smem_size)) {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d SRAM partition too small: %d needed %d\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1445 as i32), smem_size, (((*(pyld)).len) as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d SRAM partition too small: %d needed %d\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1445 as i32), smem_size, (((*(pyld)).len) as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SRAM partition too small: %d needed %d\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1445 as i32), smem_size, (((*(pyld)).len) as i32));
                                                    }
                                                }
                                            }
                                        }
                                        ret = ((1 as i32)).wrapping_neg();
                                        break '__lbl_destroy_init_pyld;
                                    }
                                    dma_address = dma_map_single_attrs((*(ipa3_ctx)).pdev, (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut core::ffi::c_void), (((*(pyld)).len) as u64), (((1 as i32)) as u32), (0 as u64));
                                    if (dma_mapping_error((*(ipa3_ctx)).pdev, dma_address)) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to DMA map\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1455 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to DMA map\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1455 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to DMA map\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1455 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        ret = ((1 as i32)).wrapping_neg();
                                        break '__lbl_destroy_init_pyld;
                                    }
                                    if ((((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
                                        ipa_close_coal_frame((((&raw mut (coal_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld));
                                        if (!(!(coal_cmd_pyld).is_null())) {
                                            {
                                                { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1465 as i32)) };
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1465 as i32));
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1465 as i32));
                                                        }
                                                    }
                                                }
                                            }
                                            ret = ((12 as i32)).wrapping_neg();
                                            break '__lbl_unmap;
                                        }
                                        ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), coal_cmd_pyld);
                                        { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                                    }
                                    stats_base_flt_v4 = ((ipahal_get_reg_ofst((((107 as i32)) as u32))) as i32);
                                    stats_base_flt_v6 = ((ipahal_get_reg_ofst((((108 as i32)) as u32))) as i32);
                                    stats_base_rt_v4 = ((ipahal_get_reg_ofst((((109 as i32)) as u32))) as i32);
                                    stats_base_rt_v6 = ((ipahal_get_reg_ofst((((110 as i32)) as u32))) as i32);
                                    (flt_v4_base).skip_pipeline_clear = ((0 as i32)) != 0;
                                    (flt_v4_base).pipeline_clear_options = (((2 as i32)) as u32);
                                    (flt_v4_base).offset = ((stats_base_flt_v4) as u32);
                                    (flt_v4_base).value = (((((((*(ipa3_ctx)).smem_restricted_bytes) as i32)).wrapping_add(smem_ofst))) as u32);
                                    (flt_v4_base).value_mask = (((!((0 as i32)))) as u32);
                                    flt_v4_base_pyld = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (flt_v4_base))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                    if (!(!(flt_v4_base_pyld).is_null())) {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1489 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1489 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1489 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        ret = ((12 as i32)).wrapping_neg();
                                        break '__lbl_destroy_coal_cmd;
                                    }
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*(flt_v4_base_pyld)).opcode;
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*(flt_v4_base_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*(flt_v4_base_pyld)).len;
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                                    (flt_v6_base).skip_pipeline_clear = ((0 as i32)) != 0;
                                    (flt_v6_base).pipeline_clear_options = (((2 as i32)) as u32);
                                    (flt_v6_base).offset = ((stats_base_flt_v6) as u32);
                                    (flt_v6_base).value = (((((((*(ipa3_ctx)).smem_restricted_bytes) as i32)).wrapping_add(smem_ofst))) as u32);
                                    (flt_v6_base).value_mask = (((!((0 as i32)))) as u32);
                                    flt_v6_base_pyld = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (flt_v6_base))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                    if (!(!(flt_v6_base_pyld).is_null())) {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1509 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1509 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1509 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        ret = ((12 as i32)).wrapping_neg();
                                        break '__lbl_destroy_flt_v4_base;
                                    }
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*(flt_v6_base_pyld)).opcode;
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*(flt_v6_base_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*(flt_v6_base_pyld)).len;
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                                    (rt_v4_base).skip_pipeline_clear = ((0 as i32)) != 0;
                                    (rt_v4_base).pipeline_clear_options = (((2 as i32)) as u32);
                                    (rt_v4_base).offset = ((stats_base_rt_v4) as u32);
                                    (rt_v4_base).value = (((((((*(ipa3_ctx)).smem_restricted_bytes) as i32)).wrapping_add(smem_ofst))) as u32);
                                    (rt_v4_base).value_mask = (((!((0 as i32)))) as u32);
                                    rt_v4_base_pyld = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (rt_v4_base))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                    if (!(!(rt_v4_base_pyld).is_null())) {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1529 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1529 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1529 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        ret = ((12 as i32)).wrapping_neg();
                                        break '__lbl_destroy_flt_v6_base;
                                    }
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*(rt_v4_base_pyld)).opcode;
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*(rt_v4_base_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*(rt_v4_base_pyld)).len;
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                                    (rt_v6_base).skip_pipeline_clear = ((0 as i32)) != 0;
                                    (rt_v6_base).pipeline_clear_options = (((2 as i32)) as u32);
                                    (rt_v6_base).offset = ((stats_base_rt_v6) as u32);
                                    (rt_v6_base).value = (((((((*(ipa3_ctx)).smem_restricted_bytes) as i32)).wrapping_add(smem_ofst))) as u32);
                                    (rt_v6_base).value_mask = (((!((0 as i32)))) as u32);
                                    rt_v6_base_pyld = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (rt_v6_base))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                    if (!(!(rt_v6_base_pyld).is_null())) {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1549 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1549 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1549 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        ret = ((12 as i32)).wrapping_neg();
                                        break '__lbl_destroy_rt_v4_base;
                                    }
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*(rt_v6_base_pyld)).opcode;
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*(rt_v6_base_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*(rt_v6_base_pyld)).len;
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                                    (cmd).is_read = ((0 as i32)) != 0;
                                    (cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                                    (cmd).pipeline_clear_options = (((2 as i32)) as u32);
                                    (cmd).size = (((*(pyld)).len) as u32);
                                    (cmd).system_addr = dma_address;
                                    (cmd).local_addr = (((((((*(ipa3_ctx)).smem_restricted_bytes) as i32)).wrapping_add(smem_ofst))) as u32);
                                    cmd_pyld = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                    if (!(!(cmd_pyld).is_null())) {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1569 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1569 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1569 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        ret = ((12 as i32)).wrapping_neg();
                                        break '__lbl_destroy_rt_v6_base;
                                    }
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).opcode = (*(cmd_pyld)).opcode;
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*(cmd_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).len = (*(cmd_pyld)).len;
                                    ((*((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                                    ret = ipa3_send_cmd(((num_cmd) as u16), (((&raw mut (desc))) as *mut ipa3_desc));
                                    if (ret) != 0 {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1581 as i32), ret) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1581 as i32), ret);
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_init_flt_rt_stats\0".as_ptr()) as *const u8), (1581 as i32), ret);
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_destroy_imm;
                                    }
                                    ret = (0 as i32);
                                } // label: destroy_imm
                                ipahal_destroy_imm_cmd(cmd_pyld);
                            } // label: destroy_rt_v6_base
                            ipahal_destroy_imm_cmd(rt_v6_base_pyld);
                        } // label: destroy_rt_v4_base
                        ipahal_destroy_imm_cmd(rt_v4_base_pyld);
                    } // label: destroy_flt_v6_base
                    ipahal_destroy_imm_cmd(flt_v6_base_pyld);
                } // label: destroy_flt_v4_base
                ipahal_destroy_imm_cmd(flt_v4_base_pyld);
            } // label: destroy_coal_cmd
            if !(coal_cmd_pyld).is_null() {
                ipahal_destroy_imm_cmd(coal_cmd_pyld);
            }
        } // label: unmap
        dma_unmap_single_attrs((*(ipa3_ctx)).pdev, dma_address, (((*(pyld)).len) as u64), (((1 as i32)) as u32), (0 as u64));
    } // label: destroy_init_pyld
    ipahal_destroy_stats_init_pyld(pyld);
    return ret;
    0 as i32
}

// source line 1607
unsafe extern "C" fn __ipa_get_flt_rt_stats(mut query: *mut ipa_ioc_flt_rt_query) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut smem_ofst: i32 = 0 as i32;
    let mut clear: bool = false;
    let mut get_offset: *mut ipahal_stats_get_offset_flt_rt_v4_5 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_get_offset_flt_rt_v4_5);
    let mut offset: ipahal_stats_offset = core::mem::zeroed::<ipahal_stats_offset>();
    let mut cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut cmd_pyld: [*mut ipahal_imm_cmd_pyld; 2] = core::mem::zeroed::<[*mut ipahal_imm_cmd_pyld; 2]>();
    let mut mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut desc: [ipa3_desc; 2] = core::mem::zeroed::<[ipa3_desc; 2]>();
    let mut num_cmd: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_offset: {
        '__lbl_free_dma_mem: {
            '__lbl_destroy_imm: {
                clear = ((*(query)).reset) != 0;
                offset = { let mut __init: ipahal_stats_offset = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
                num_cmd = (0 as i32);
                memset((((((&raw mut (desc))) as *mut ipa3_desc)) as *mut core::ffi::c_void), (0 as i32), (208u64));
                memset((((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                get_offset = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_get_offset_flt_rt_v4_5);
                if (!(!(get_offset).is_null())) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1626 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1626 as i32));
                                }
                            }
                        }
                    }
                    return ((12 as i32)).wrapping_neg();
                }
                smem_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as i32);
                (*(get_offset)).start_id = (*(query)).start_id;
                (*(get_offset)).end_id = (*(query)).end_id;
                ret = ipahal_stats_get_offset((((2 as i32)) as u32), ((get_offset) as *mut core::ffi::c_void), (((&raw mut (offset))) as *mut ipahal_stats_offset));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1638 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1638 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1638 as i32), ret);
                                }
                            }
                        }
                    }
                    break '__lbl_free_offset;
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d offset = %d size = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1642 as i32), (offset).offset, (((offset).size) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d offset = %d size = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1642 as i32), (offset).offset, (((offset).size) as i32));
                            }
                        }
                    }
                }
                if (((((offset).size) as i32)) == ((0 as i32))) {
                    ret = (0 as i32);
                    break '__lbl_free_offset;
                }
                (mem).size = (((offset).size) as u32);
                (mem).base = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (((&raw mut (mem).phys_base)) as *mut u64), (3264 as u32));
                if (!(!((mem).base).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to alloc DMA memory\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1655 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc DMA memory\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1655 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc DMA memory\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1655 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_free_offset;
                }
                if ((((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
                    ipa_close_coal_frame((((((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))) as *mut *mut ipahal_imm_cmd_pyld));
                    if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1664 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1664 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1664 as i32));
                                    }
                                }
                            }
                        }
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_dma_mem;
                    }
                    ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                }
                (cmd).is_read = ((1 as i32)) != 0;
                (cmd).clear_after_read = clear;
                (cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                (cmd).pipeline_clear_options = (0 as u32);
                (cmd).size = (mem).size;
                (cmd).system_addr = (mem).phys_base;
                (cmd).local_addr = (((((((((*(ipa3_ctx)).smem_restricted_bytes) as i32)).wrapping_add(smem_ofst))) as u32)).wrapping_add((offset).offset));
                (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1683 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1683 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1683 as i32));
                                }
                            }
                        }
                    }
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_destroy_imm;
                }
                ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                ret = ipa3_send_cmd(((num_cmd) as u16), (((&raw mut (desc))) as *mut ipa3_desc));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1692 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1692 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1692 as i32), ret);
                                }
                            }
                        }
                    }
                    break '__lbl_destroy_imm;
                }
                ret = ipahal_parse_stats((((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (mem).base, ((query) as *mut core::ffi::c_void));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to parse stats (error %d)\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1699 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to parse stats (error %d)\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1699 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to parse stats (error %d)\n\0".as_ptr()) as *const u8), ((b"__ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1699 as i32), ret);
                                }
                            }
                        }
                    }
                    break '__lbl_destroy_imm;
                }
                ret = (0 as i32);
            } // label: destroy_imm
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_cmd))) { break '__kf_loop_1; }
                    ipahal_destroy_imm_cmd((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)));
                }
            }
        } // label: free_dma_mem
        dma_free_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (mem).base, (mem).phys_base);
    } // label: free_offset
    kfree(((get_offset) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_get_flt_rt_stats(mut query: *mut ipa_ioc_flt_rt_query) -> i32 {
    if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d hw_stats is not enabled\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1717 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d hw_stats is not enabled\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1717 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d hw_stats is not enabled\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1717 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    }
    if (((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d FnR stats not supported in %d hw_type\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1723 as i32), (*(ipa3_ctx)).ipa_hw_type) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d FnR stats not supported in %d hw_type\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1723 as i32), (*(ipa3_ctx)).ipa_hw_type);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d FnR stats not supported in %d hw_type\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1723 as i32), (*(ipa3_ctx)).ipa_hw_type);
                    }
                }
            }
        }
        return (0 as i32);
    }
    if (((((((*(query)).start_id) as i32)) == ((0 as i32)))) || ((((((*(query)).end_id) as i32)) == ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Invalid start_id/end_id, must be not 0\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1728 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid start_id/end_id, must be not 0\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1728 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid start_id/end_id, must be not 0\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1728 as i32));
                    }
                }
            }
        }
        {
            { {
}
_printk(((b"\x013ipa %s:%d start_id %d, end_id %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1730 as i32), (((*(query)).start_id) as i32), (((*(query)).end_id) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d start_id %d, end_id %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1730 as i32), (((*(query)).start_id) as i32), (((*(query)).end_id) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d start_id %d, end_id %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1730 as i32), (((*(query)).start_id) as i32), (((*(query)).end_id) as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(query)).start_id) as i32)) > ((128 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d start_cnt_id %d out of range\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1735 as i32), (((*(query)).start_id) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d start_cnt_id %d out of range\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1735 as i32), (((*(query)).start_id) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d start_cnt_id %d out of range\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1735 as i32), (((*(query)).start_id) as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(query)).end_id) as i32)) > ((128 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d end_cnt_id %d out of range\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1740 as i32), (((*(query)).end_id) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d end_cnt_id %d out of range\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1740 as i32), (((*(query)).end_id) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d end_cnt_id %d out of range\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1740 as i32), (((*(query)).end_id) as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(query)).end_id) as i32)) < ((((*(query)).start_id) as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d end_id %d < start_id %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1746 as i32), (((*(query)).end_id) as i32), (((*(query)).start_id) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d end_id %d < start_id %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1746 as i32), (((*(query)).end_id) as i32), (((*(query)).start_id) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d end_id %d < start_id %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1746 as i32), (((*(query)).end_id) as i32), (((*(query)).start_id) as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(query)).stats_size) as u64)) > ((16u64))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d stats_size %d > ipa_flt_rt_stats %lu\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1752 as i32), (*(query)).stats_size, (16u64)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d stats_size %d > ipa_flt_rt_stats %lu\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1752 as i32), (*(query)).stats_size, (16u64));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d stats_size %d > ipa_flt_rt_stats %lu\n\0".as_ptr()) as *const u8), ((b"ipa_get_flt_rt_stats\0".as_ptr()) as *const u8), (1752 as i32), (*(query)).stats_size, (16u64));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return __ipa_get_flt_rt_stats(query);
}

// source line 1760
unsafe extern "C" fn __ipa_set_flt_rt_stats(mut index: i32, mut stats: ipa_flt_rt_stats) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut smem_ofst: i32 = 0 as i32;
    let mut get_offset: *mut ipahal_stats_get_offset_flt_rt_v4_5 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_get_offset_flt_rt_v4_5);
    let mut offset: ipahal_stats_offset = core::mem::zeroed::<ipahal_stats_offset>();
    let mut cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut desc: ipa3_desc = core::mem::zeroed::<ipa3_desc>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_offset: {
        '__lbl_free_dma_mem: {
            '__lbl_destroy_imm: {
                offset = { let mut __init: ipahal_stats_offset = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
                desc = { let mut __init: ipa3_desc = core::mem::zeroed();
__init.r#type = (0 as u32);
__init };
                get_offset = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_get_offset_flt_rt_v4_5);
                if (!(!(get_offset).is_null())) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1773 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1773 as i32));
                                }
                            }
                        }
                    }
                    return ((12 as i32)).wrapping_neg();
                }
                smem_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_fnr_ofst) as i32);
                (*(get_offset)).start_id = ((index) as u8);
                (*(get_offset)).end_id = ((index) as u8);
                ret = ipahal_stats_get_offset((((2 as i32)) as u32), ((get_offset) as *mut core::ffi::c_void), (((&raw mut (offset))) as *mut ipahal_stats_offset));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1785 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1785 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1785 as i32), ret);
                                }
                            }
                        }
                    }
                    break '__lbl_free_offset;
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d offset = %d size = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1789 as i32), (offset).offset, (((offset).size) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d offset = %d size = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1789 as i32), (offset).offset, (((offset).size) as i32));
                            }
                        }
                    }
                }
                if (((((offset).size) as i32)) == ((0 as i32))) {
                    ret = (0 as i32);
                    break '__lbl_free_offset;
                }
                (mem).size = (((offset).size) as u32);
                (mem).base = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (((&raw mut (mem).phys_base)) as *mut u64), (3264 as u32));
                if (!(!((mem).base).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to alloc DMA memory\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1802 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc DMA memory\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1802 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc DMA memory\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1802 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_free_offset;
                }
                ipahal_set_flt_rt_sw_stats((mem).base, stats);
                (cmd).is_read = ((0 as i32)) != 0;
                (cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                (cmd).pipeline_clear_options = (0 as u32);
                (cmd).size = (mem).size;
                (cmd).system_addr = (mem).phys_base;
                (cmd).local_addr = (((((((((*(ipa3_ctx)).smem_restricted_bytes) as i32)).wrapping_add(smem_ofst))) as u32)).wrapping_add((offset).offset));
                cmd_pyld = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                if (!(!(cmd_pyld).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1817 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1817 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1817 as i32));
                                }
                            }
                        }
                    }
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_dma_mem;
                }
                (desc).opcode = (*(cmd_pyld)).opcode;
                (desc).pyld = (((((&raw mut (*(cmd_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
                (desc).len = (*(cmd_pyld)).len;
                (desc).r#type = (((3 as i32)) as u32);
                ret = ipa3_send_cmd((((1 as i32)) as u16), (((&raw mut (desc))) as *mut ipa3_desc));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1828 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1828 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"__ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1828 as i32), ret);
                                }
                            }
                        }
                    }
                    break '__lbl_destroy_imm;
                }
                ret = (0 as i32);
            } // label: destroy_imm
            ipahal_destroy_imm_cmd(cmd_pyld);
        } // label: free_dma_mem
        dma_free_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (mem).base, (mem).phys_base);
    } // label: free_offset
    kfree(((get_offset) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1843
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_set_flt_rt_stats(mut index: i32, mut stats: ipa_flt_rt_stats) -> i32 {
    if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d hw_stats is not enabled\n\0".as_ptr()) as *const u8), ((b"ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1846 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d hw_stats is not enabled\n\0".as_ptr()) as *const u8), ((b"ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1846 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d hw_stats is not enabled\n\0".as_ptr()) as *const u8), ((b"ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1846 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    }
    if (((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d FnR stats not supported in %d hw_type\n\0".as_ptr()) as *const u8), ((b"ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1852 as i32), (*(ipa3_ctx)).ipa_hw_type) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d FnR stats not supported in %d hw_type\n\0".as_ptr()) as *const u8), ((b"ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1852 as i32), (*(ipa3_ctx)).ipa_hw_type);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d FnR stats not supported in %d hw_type\n\0".as_ptr()) as *const u8), ((b"ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1852 as i32), (*(ipa3_ctx)).ipa_hw_type);
                    }
                }
            }
        }
        return (0 as i32);
    }
    if ((index) > ((128 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d index %d out of range\n\0".as_ptr()) as *const u8), ((b"ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1857 as i32), index) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d index %d out of range\n\0".as_ptr()) as *const u8), ((b"ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1857 as i32), index);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d index %d out of range\n\0".as_ptr()) as *const u8), ((b"ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1857 as i32), index);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((index) <= ((120 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d index %d invalid, only support sw counter set\n\0".as_ptr()) as *const u8), ((b"ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1863 as i32), index) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d index %d invalid, only support sw counter set\n\0".as_ptr()) as *const u8), ((b"ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1863 as i32), index);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d index %d invalid, only support sw counter set\n\0".as_ptr()) as *const u8), ((b"ipa_set_flt_rt_stats\0".as_ptr()) as *const u8), (1863 as i32), index);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return __ipa_set_flt_rt_stats(index, stats);
}

// source line 1870
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_drop_stats_init() -> i32 {
    let mut reg_idx: u32 = 0 as u32;
    let mut mask: u32 = 0 as u32;
    let mut pipe_bitmask: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    mask = ipa_hw_stats_get_ep_bit_n_idx((((19 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
    { let __lp = ((((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
    if ((((*(ipa3_ctx)).ipa_wdi3_5g_holb_timeout) != 0) || ((((((*(ipa3_ctx)).uc_ctx).ipa_use_uc_holb_monitor) as i32)) != 0)) {
        mask = ipa_hw_stats_get_ep_bit_n_idx((((13 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
        { let __lp = ((((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
    }
    if (((*(ipa3_ctx)).platform_type) == ((0 as u32))) {
        if ((*(ipa3_ctx)).ipa_wdi3_2g_holb_timeout) != 0 {
            mask = ipa_hw_stats_get_ep_bit_n_idx((((119 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            { let __lp = ((((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
        }
        if (*(ipa3_ctx)).use_tput_est_ep {
            mask = ipa_hw_stats_get_ep_bit_n_idx((((125 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            { let __lp = ((((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
        }
    } else {
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
            mask = ipa_hw_stats_get_ep_bit_n_idx((((27 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            { let __lp = ((((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
            mask = ipa_hw_stats_get_ep_bit_n_idx((((83 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            { let __lp = ((((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
        }
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((23 as i32)) as u32))) {
            mask = ipa_hw_stats_get_ep_bit_n_idx((((35 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            { let __lp = ((((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
        }
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((24 as i32)) as u32))) {
            mask = ipa_hw_stats_get_ep_bit_n_idx((((95 as i32)) as u32), (((&raw mut (reg_idx))) as *mut u32));
            { let __lp = ((((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (mask)); *__lp = __nv; __nv };
        }
    }
    return ipa_init_drop_stats((((&raw mut (pipe_bitmask))) as *mut u32));
}

// source line 1942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_init_drop_stats(mut pipe_bitmask: *mut u32) -> i32 {
    let mut pyld: *mut ipahal_stats_init_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_init_pyld);
    let mut cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut drop_base: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut drop_base_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut drop_mask: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut drop_mask_pyld: [*mut ipahal_imm_cmd_pyld; 2] = core::mem::zeroed::<[*mut ipahal_imm_cmd_pyld; 2]>();
    let mut coal_cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut desc: *mut ipa3_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_desc);
    let mut tmp_drop: ipa_hw_stats_drop = core::mem::zeroed::<ipa_hw_stats_drop>();
    let mut dma_address: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_cmd: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut j: i32 = 0 as i32;
    '__lbl_fail_free_desc: {
        '__lbl_destroy_init_pyld: {
            '__lbl_unmap: {
                '__lbl_destroy_coal_cmd: {
                    '__lbl_destroy_drop_mask: {
                        '__lbl_destroy_drop_base: {
                            '__lbl_destroy_imm: {
                                cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
                                drop_base = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                                drop_mask = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                                drop_mask_pyld = { let mut __init: [*mut ipahal_imm_cmd_pyld; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
__init };
                                coal_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
                                desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_desc);
                                num_cmd = (0 as i32);
                                if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
                                    return (0 as i32);
                                }
                                if (!(!(pipe_bitmask).is_null())) {
                                    return ((1 as i32)).wrapping_neg();
                                }
                                desc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((520 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((520 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_desc);
                                if (!(!(desc).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (1967 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (1967 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (1967 as i32));
                                                }
                                            }
                                        }
                                    }
                                    return ((12 as i32)).wrapping_neg();
                                }
                                memset((((((&raw mut (tmp_drop))) as *mut ipa_hw_stats_drop)) as *mut core::ffi::c_void), (0 as i32), (1080u64));
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_1: bool = true;
                                    '__kf_loop_1: loop {
                                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                                        (*((((&raw mut ((tmp_drop).init).enabled_bitmask)) as *mut u32)).wrapping_offset((i) as isize)) = (*(pipe_bitmask).wrapping_offset((i) as isize));
                                        {
                                            (0 as i32);
                                            if !(ipa3_ctx).is_null() {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pipe_bitmask[%d]=0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (1975 as i32), i, (*(pipe_bitmask).wrapping_offset((i) as isize)));
                                                }
                                            }
                                        }
                                    }
                                }
                                pyld = ipahal_stats_generate_init_pyld((((3 as i32)) as u32), (((((&raw mut (tmp_drop).init)) as *mut ipahal_stats_init_drop)) as *mut core::ffi::c_void), ((0 as i32)) != 0);
                                if (!(!(pyld).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to generate pyld\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (1981 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to generate pyld\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (1981 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to generate pyld\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (1981 as i32));
                                                }
                                            }
                                        }
                                    }
                                    ret = ((1 as i32)).wrapping_neg();
                                    break '__lbl_fail_free_desc;
                                }
                                if (((((*(pyld)).len) as u32)) > ((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_drop_size)) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d SRAM partition too small: %d bytes (%d pipes).Tried to add %d bytes (%d pipes).Please disable some stats before adding new ones.\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (1991 as i32), (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_drop_size, { let __a: u32 = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_drop_size; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (((*(pyld)).len) as i32), { let __a: i32 = (((*(pyld)).len) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d SRAM partition too small: %d bytes (%d pipes).Tried to add %d bytes (%d pipes).Please disable some stats before adding new ones.\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (1991 as i32), (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_drop_size, { let __a: u32 = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_drop_size; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (((*(pyld)).len) as i32), { let __a: i32 = (((*(pyld)).len) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SRAM partition too small: %d bytes (%d pipes).Tried to add %d bytes (%d pipes).Please disable some stats before adding new ones.\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (1991 as i32), (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_drop_size, { let __a: u32 = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_drop_size; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (((*(pyld)).len) as i32), { let __a: i32 = (((*(pyld)).len) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
                                                }
                                            }
                                        }
                                    }
                                    ret = ((1 as i32)).wrapping_neg();
                                    break '__lbl_destroy_init_pyld;
                                }
                                memset((((((&raw mut (*((*(ipa3_ctx)).hw_stats)).drop)) as *mut ipa_hw_stats_drop)) as *mut core::ffi::c_void), (0 as i32), (1080u64));
                                (*((*(ipa3_ctx)).hw_stats)).drop = tmp_drop;
                                dma_address = dma_map_single_attrs((*(ipa3_ctx)).pdev, (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut core::ffi::c_void), (((*(pyld)).len) as u64), (((1 as i32)) as u32), (0 as u64));
                                if (dma_mapping_error((*(ipa3_ctx)).pdev, dma_address)) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to DMA map\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2005 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to DMA map\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2005 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to DMA map\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2005 as i32));
                                                }
                                            }
                                        }
                                    }
                                    ret = ((1 as i32)).wrapping_neg();
                                    break '__lbl_destroy_init_pyld;
                                }
                                if ((((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
                                    ipa_close_coal_frame((((&raw mut (coal_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld));
                                    if (!(!(coal_cmd_pyld).is_null())) {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2015 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2015 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2015 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        ret = ((12 as i32)).wrapping_neg();
                                        break '__lbl_unmap;
                                    }
                                    ipa3_init_imm_cmd_desc(((((desc).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), coal_cmd_pyld);
                                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                                }
                                (drop_mask).skip_pipeline_clear = ((0 as i32)) != 0;
                                (drop_mask).pipeline_clear_options = (((2 as i32)) as u32);
                                (drop_mask).value_mask = (((!((0 as i32)))) as u32);
                                if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
                                    (drop_mask).offset = ipahal_get_reg_n_ofst((((120 as i32)) as u32), (*(ipa3_ctx)).ee);
                                    (drop_mask).value = (*(pipe_bitmask).wrapping_offset(((0 as i32)) as isize));
                                    (*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (drop_mask))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                    if (!(!((*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize))).is_null())) {
                                        {
                                            { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2036 as i32)) };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2036 as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2036 as i32));
                                                    }
                                                }
                                            }
                                        }
                                        ret = ((12 as i32)).wrapping_neg();
                                        break '__lbl_destroy_coal_cmd;
                                    }
                                    ((*(desc).wrapping_offset((num_cmd) as isize))).opcode = (*((*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)))).opcode;
                                    ((*(desc).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*((*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)))).data)) as *mut u8)) as *mut core::ffi::c_void);
                                    ((*(desc).wrapping_offset((num_cmd) as isize))).len = (*((*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)))).len;
                                    ((*(desc).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                                } else {
                                    {
                                        i = (0 as i32);
                                        let mut __kf_first_2: bool = true;
                                        '__kf_loop_2: loop {
                                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                            if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                                            (drop_mask).offset = ipahal_get_reg_nk_offset((((139 as i32)) as u32), (*(ipa3_ctx)).ee, ((i) as u32));
                                            (drop_mask).value = (*(pipe_bitmask).wrapping_offset((i) as isize));
                                            (*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (drop_mask))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                            if (!(!((*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize))).is_null())) {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2059 as i32)) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2059 as i32));
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2059 as i32));
                                                            }
                                                        }
                                                    }
                                                }
                                                {
                                                    j = ((i).wrapping_sub((1 as i32)));
                                                    let mut __kf_first_3: bool = true;
                                                    '__kf_loop_3: loop {
                                                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
                                                        if !(((j) >= ((0 as i32)))) { break '__kf_loop_3; }
                                                        ipahal_destroy_imm_cmd((*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((j) as isize)));
                                                    }
                                                }
                                                ret = ((12 as i32)).wrapping_neg();
                                                break '__lbl_destroy_coal_cmd;
                                            }
                                            ((*(desc).wrapping_offset((num_cmd) as isize))).opcode = (*((*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)))).opcode;
                                            ((*(desc).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*((*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)))).data)) as *mut u8)) as *mut core::ffi::c_void);
                                            ((*(desc).wrapping_offset((num_cmd) as isize))).len = (*((*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)))).len;
                                            ((*(desc).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                            { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                                        }
                                    }
                                }
                                (drop_base).skip_pipeline_clear = ((0 as i32)) != 0;
                                (drop_base).pipeline_clear_options = (((2 as i32)) as u32);
                                (drop_base).offset = ipahal_get_reg_n_ofst((((119 as i32)) as u32), (*(ipa3_ctx)).ee);
                                (drop_base).value = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_drop_ofst));
                                (drop_base).value_mask = (((!((0 as i32)))) as u32);
                                drop_base_pyld = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (drop_base))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                if (!(!(drop_base_pyld).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2084 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2084 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2084 as i32));
                                                }
                                            }
                                        }
                                    }
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_destroy_drop_mask;
                                }
                                ((*(desc).wrapping_offset((num_cmd) as isize))).opcode = (*(drop_base_pyld)).opcode;
                                ((*(desc).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*(drop_base_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
                                ((*(desc).wrapping_offset((num_cmd) as isize))).len = (*(drop_base_pyld)).len;
                                ((*(desc).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                                (cmd).is_read = ((0 as i32)) != 0;
                                (cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                                (cmd).pipeline_clear_options = (((2 as i32)) as u32);
                                (cmd).size = (((*(pyld)).len) as u32);
                                (cmd).system_addr = dma_address;
                                (cmd).local_addr = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_drop_ofst));
                                cmd_pyld = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                if (!(!(cmd_pyld).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2104 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2104 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2104 as i32));
                                                }
                                            }
                                        }
                                    }
                                    ret = ((12 as i32)).wrapping_neg();
                                    break '__lbl_destroy_drop_base;
                                }
                                ((*(desc).wrapping_offset((num_cmd) as isize))).opcode = (*(cmd_pyld)).opcode;
                                ((*(desc).wrapping_offset((num_cmd) as isize))).pyld = (((((&raw mut (*(cmd_pyld)).data)) as *mut u8)) as *mut core::ffi::c_void);
                                ((*(desc).wrapping_offset((num_cmd) as isize))).len = (*(cmd_pyld)).len;
                                ((*(desc).wrapping_offset((num_cmd) as isize))).r#type = (((3 as i32)) as u32);
                                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                                ret = ipa3_send_cmd(((num_cmd) as u16), desc);
                                if (ret) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2116 as i32), ret) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2116 as i32), ret);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_init_drop_stats\0".as_ptr()) as *const u8), (2116 as i32), ret);
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_destroy_imm;
                                }
                                ret = (0 as i32);
                            } // label: destroy_imm
                            ipahal_destroy_imm_cmd(cmd_pyld);
                        } // label: destroy_drop_base
                        ipahal_destroy_imm_cmd(drop_base_pyld);
                    } // label: destroy_drop_mask
                    {
                        i = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((2 as i32)))) { break '__kf_loop_4; }
                            if !((*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize))).is_null() {
                                ipahal_destroy_imm_cmd((*((((&raw mut (drop_mask_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)));
                            }
                        }
                    }
                } // label: destroy_coal_cmd
                if !(coal_cmd_pyld).is_null() {
                    ipahal_destroy_imm_cmd(coal_cmd_pyld);
                }
            } // label: unmap
            dma_unmap_single_attrs((*(ipa3_ctx)).pdev, dma_address, (((*(pyld)).len) as u64), (((1 as i32)) as u32), (0 as u64));
        } // label: destroy_init_pyld
        ipahal_destroy_stats_init_pyld(pyld);
    } // label: fail_free_desc
    kfree(((desc) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_get_drop_stats(mut out: *mut ipa_drop_stats_all) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut get_offset: ipahal_stats_get_offset_drop = core::mem::zeroed::<ipahal_stats_get_offset_drop>();
    let mut offset: ipahal_stats_offset = core::mem::zeroed::<ipahal_stats_offset>();
    let mut cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut cmd_pyld: [*mut ipahal_imm_cmd_pyld; 2] = core::mem::zeroed::<[*mut ipahal_imm_cmd_pyld; 2]>();
    let mut mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut desc: [ipa3_desc; 2] = core::mem::zeroed::<[ipa3_desc; 2]>();
    let mut stats: *mut ipahal_stats_drop_all = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_stats_drop_all);
    let mut num_cmd: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ep_idx: i32 = 0 as i32;
    '__lbl_free_dma_mem: {
        '__lbl_destroy_imm: {
            '__lbl_free_stats: {
                get_offset = { let mut __init: ipahal_stats_get_offset_drop = core::mem::zeroed();
__init };
                offset = { let mut __init: ipahal_stats_offset = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
                num_cmd = (0 as i32);
                if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
                    return (0 as i32);
                }
                memset((((((&raw mut (desc))) as *mut ipa3_desc)) as *mut core::ffi::c_void), (0 as i32), (208u64));
                memset((((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                (get_offset).init = ((*((*(ipa3_ctx)).hw_stats)).drop).init;
                ret = ipahal_stats_get_offset((((3 as i32)) as u32), (((((&raw mut (get_offset))) as *mut ipahal_stats_get_offset_drop)) as *mut core::ffi::c_void), (((&raw mut (offset))) as *mut ipahal_stats_offset));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2165 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2165 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get offset from hal %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2165 as i32), ret);
                                }
                            }
                        }
                    }
                    return ret;
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d offset = %d size = %d\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2169 as i32), (offset).offset, (((offset).size) as i32));
                        }
                    }
                }
                if (((((offset).size) as i32)) == ((0 as i32))) {
                    return (0 as i32);
                }
                (mem).size = (((offset).size) as u32);
                (mem).base = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (((&raw mut (mem).phys_base)) as *mut u64), (3264 as u32));
                if (!(!((mem).base).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to alloc DMA memory\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2180 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc DMA memory\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2180 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc DMA memory\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2180 as i32));
                                }
                            }
                        }
                    }
                    return ret;
                }
                if ((((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
                    ipa_close_coal_frame((((((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))) as *mut *mut ipahal_imm_cmd_pyld));
                    if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2189 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2189 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2189 as i32));
                                    }
                                }
                            }
                        }
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_dma_mem;
                    }
                    ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                }
                (cmd).is_read = ((1 as i32)) != 0;
                (cmd).clear_after_read = ((1 as i32)) != 0;
                (cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                (cmd).pipeline_clear_options = (0 as u32);
                (cmd).size = (mem).size;
                (cmd).system_addr = (mem).phys_base;
                (cmd).local_addr = (((((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).stats_drop_ofst))).wrapping_add((offset).offset));
                (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2208 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2208 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct dma_shared_mem imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2208 as i32));
                                }
                            }
                        }
                    }
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_destroy_imm;
                }
                ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                ret = ipa3_send_cmd(((num_cmd) as u16), (((&raw mut (desc))) as *mut ipa3_desc));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2217 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2217 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to send immediate command (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2217 as i32), ret);
                                }
                            }
                        }
                    }
                    break '__lbl_destroy_imm;
                }
                stats = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((288u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((288u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_stats_drop_all);
                if (!(!(stats).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_destroy_imm;
                }
                ret = ipahal_parse_stats((((3 as i32)) as u32), (((((&raw mut ((*((*(ipa3_ctx)).hw_stats)).drop).init)) as *mut ipahal_stats_init_drop)) as *mut core::ffi::c_void), (mem).base, ((stats) as *mut core::ffi::c_void));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to parse stats (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2230 as i32), ret) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to parse stats (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2230 as i32), ret);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to parse stats (error %d)\n\0".as_ptr()) as *const u8), ((b"ipa_get_drop_stats\0".as_ptr()) as *const u8), (2230 as i32), ret);
                                }
                            }
                        }
                    }
                    break '__lbl_free_stats;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((134 as i32)))) { break '__kf_loop_1; }
                        ep_idx = ipa_get_ep_mapping(((i) as u32));
                        if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((((ep_idx) as u32)) >= (ipa3_get_max_num_pipes())))) {
                            continue '__kf_loop_1;
                        }
                        if ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))).client) != (((i) as u32))) {
                            continue '__kf_loop_1;
                        }
                        { let __lp = ((&raw mut ((*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).drop).stats).client)) as *mut ipa_drop_stats)).wrapping_offset((i) as isize))).drop_byte_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).stats)) as *mut ipahal_stats_drop)).wrapping_offset((ep_idx) as isize))).drop_byte_cnt); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).drop).stats).client)) as *mut ipa_drop_stats)).wrapping_offset((i) as isize))).drop_packet_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).stats)) as *mut ipahal_stats_drop)).wrapping_offset((ep_idx) as isize))).drop_packet_cnt); *__lp = __nv; __nv };
                    }
                }
                if (!(!(out).is_null())) {
                    ret = (0 as i32);
                    break '__lbl_free_stats;
                }
                (*(out)) = ((*((*(ipa3_ctx)).hw_stats)).drop).stats;
                ret = (0 as i32);
            } // label: free_stats
            kfree(((stats) as *const core::ffi::c_void));
        } // label: destroy_imm
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_cmd))) { break '__kf_loop_2; }
                ipahal_destroy_imm_cmd((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)));
            }
        }
    } // label: free_dma_mem
    dma_free_coherent((*(ipa3_ctx)).pdev, (((mem).size) as u64), (mem).base, (mem).phys_base);
    return ret;
    0 as i32
}

// source line 2275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_reset_drop_stats(mut client: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut stats: *mut ipa_drop_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_drop_stats);
    if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
        return (0 as i32);
    }
    if ((client) >= ((((134 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_drop_stats\0".as_ptr()) as *const u8), (2284 as i32), client) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_drop_stats\0".as_ptr()) as *const u8), (2284 as i32), client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_drop_stats\0".as_ptr()) as *const u8), (2284 as i32), client);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = ipa_get_drop_stats((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_drop_stats_all));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa_get_drop_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_drop_stats\0".as_ptr()) as *const u8), (2291 as i32), ret) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa_get_drop_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_drop_stats\0".as_ptr()) as *const u8), (2291 as i32), ret);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa_get_drop_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_drop_stats\0".as_ptr()) as *const u8), (2291 as i32), ret);
                    }
                }
            }
        }
        return ret;
    }
    stats = (((((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).drop).stats).client)) as *mut ipa_drop_stats)).wrapping_offset((client) as isize))) as *mut ipa_drop_stats);
    memset(((stats) as *mut core::ffi::c_void), (0 as i32), (8u64));
    return (0 as i32);
}

// source line 2301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_reset_all_drop_stats() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut stats: *mut ipa_drop_stats_all = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_drop_stats_all);
    if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
        return (0 as i32);
    }
    ret = ipa_get_drop_stats((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_drop_stats_all));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa_get_drop_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_drop_stats\0".as_ptr()) as *const u8), (2312 as i32), ret) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa_get_drop_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_drop_stats\0".as_ptr()) as *const u8), (2312 as i32), ret);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa_get_drop_stats failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_reset_all_drop_stats\0".as_ptr()) as *const u8), (2312 as i32), ret);
                    }
                }
            }
        }
        return ret;
    }
    stats = (((&raw mut ((*((*(ipa3_ctx)).hw_stats)).drop).stats)) as *mut ipa_drop_stats_all);
    memset(((stats) as *mut core::ffi::c_void), (0 as i32), (1072u64));
    return (0 as i32);
}

// source line 2329
unsafe extern "C" fn ipa_debugfs_reset_quota_stats(mut file: *mut file, mut ubuf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut client: i8 = 0 as i8;
    let mut ret: i32 = 0 as i32;
    '__lbl_bail: {
        client = (0 as i8);
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        ret = kstrtos8_from_user(ubuf, count, (0 as u32), (((&raw mut (client))) as *mut i8));
        if (ret) != 0 {
            break '__lbl_bail;
        }
        if ((((client) as i32)) == (((1 as i32)).wrapping_neg())) {
            ipa_reset_all_quota_stats();
        } else {
            ipa_reset_quota_stats(((client) as u32));
        }
        ret = ((count) as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ((ret) as i64);
    0 as i64
}

// source line 2352
unsafe extern "C" fn ipa_debugfs_print_quota_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = (0 as i32);
    let mut out: *mut ipa_quota_stats_all = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_quota_stats_all);
    let mut i: i32 = 0 as i32;
    let mut reg_idx: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    out = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((864u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((864u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_quota_stats_all);
    if (!(!(out).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
        return (0 as i64);
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    res = ipa_get_quota_stats(out);
    if (res) != 0 {
        mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        kfree(((out) as *const core::ffi::c_void));
        return ((res) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((134 as i32)))) { break '__kf_loop_1; }
            let mut ep_idx: i32 = ipa_get_ep_mapping(((i) as u32));
            if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
                continue '__kf_loop_1;
            }
            if ((((((((((((i) == ((62 as i32)))) || (((i) == ((64 as i32)))))) || (((i) == ((66 as i32)))))) || (((i) == ((68 as i32)))))) || (((i) == ((70 as i32)))))) || (((((((((((i) == ((63 as i32)))) || (((i) == ((65 as i32)))))) || (((i) == ((67 as i32)))))) || (((i) == ((69 as i32)))))) || (((i) == ((71 as i32))))))) {
                continue '__kf_loop_1;
            }
            reg_idx = ((ipahal_get_ep_reg_idx(((ep_idx) as u32))) as i32);
            if (!(((((*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).quota).init).enabled_bitmask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) & (ipahal_get_ep_bit(((ep_idx) as u32))))) != 0)) {
                continue '__kf_loop_1;
            }
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"%s:\n\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((i) as isize)))); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"num_ipv4_bytes=%llu\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(out)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_bytes)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"num_ipv6_bytes=%llu\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(out)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_bytes)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"num_ipv4_pkts=%u\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(out)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv4_pkts)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"num_ipv6_pkts=%u\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(out)).client)) as *mut ipa_quota_stats)).wrapping_offset((ep_idx) as isize))).num_ipv6_pkts)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    kfree(((out) as *const core::ffi::c_void));
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 2419
unsafe extern "C" fn ipa_debugfs_reset_tethering_stats(mut file: *mut file, mut ubuf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut client: i8 = 0 as i8;
    let mut ret: i32 = 0 as i32;
    '__lbl_bail: {
        client = (0 as i8);
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        ret = kstrtos8_from_user(ubuf, count, (0 as u32), (((&raw mut (client))) as *mut i8));
        if (ret) != 0 {
            break '__lbl_bail;
        }
        if ((((client) as i32)) == (((1 as i32)).wrapping_neg())) {
            ipa_reset_all_teth_stats();
        } else {
            ipa_reset_all_cons_teth_stats(((client) as u32));
        }
        ret = ((count) as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ((ret) as i64);
    0 as i64
}

// source line 2442
unsafe extern "C" fn ipa_debugfs_print_tethering_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = (0 as i32);
    let mut out: *mut ipa_quota_stats_all = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_quota_stats_all);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut prod_reg: i32 = 0 as i32;
    let mut cons_reg: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    out = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((864u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((864u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_quota_stats_all);
    if (!(!(out).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    if (!(((((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0))) && (((((*((*(ipa3_ctx)).hw_stats)).teth_stats_enabled) as i32)) != 0)))) {
        return (0 as i64);
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    res = ipa_get_teth_stats();
    if (res) != 0 {
        mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        kfree(((out) as *const core::ffi::c_void));
        return ((res) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((134 as i32)))) { break '__kf_loop_1; }
            let mut ep_idx: i32 = ipa_get_ep_mapping(((i) as u32));
            if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
                continue '__kf_loop_1;
            }
            if (!(((((i) < ((134 as i32)))) && (((((i) & ((1 as i32)))) == ((0 as i32))))))) {
                continue '__kf_loop_1;
            }
            if ((((((((((((i) == ((62 as i32)))) || (((i) == ((64 as i32)))))) || (((i) == ((66 as i32)))))) || (((i) == ((68 as i32)))))) || (((i) == ((70 as i32)))))) || (((((((((((i) == ((63 as i32)))) || (((i) == ((65 as i32)))))) || (((i) == ((67 as i32)))))) || (((i) == ((69 as i32)))))) || (((i) == ((71 as i32))))))) {
                continue '__kf_loop_1;
            }
            prod_reg = ((ipahal_get_ep_reg_idx(((ep_idx) as u32))) as i32);
            if (!(((((*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).teth).init).prod_bitmask)) as *mut u32)).wrapping_offset((prod_reg) as isize))) & (ipahal_get_ep_bit(((ep_idx) as u32))))) != 0)) {
                continue '__kf_loop_1;
            }
            res = ipa_query_teth_stats(((i) as u32), out, ((0 as i32)) != 0);
            if (res) != 0 {
                mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
                kfree(((out) as *const core::ffi::c_void));
                return ((res) as i64);
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((134 as i32)))) { break '__kf_loop_2; }
                    let mut cons_idx: i32 = ipa_get_ep_mapping(((j) as u32));
                    if ((cons_idx) == (((1 as i32)).wrapping_neg())) {
                        continue '__kf_loop_2;
                    }
                    if ((((((((((((j) == ((62 as i32)))) || (((j) == ((64 as i32)))))) || (((j) == ((66 as i32)))))) || (((j) == ((68 as i32)))))) || (((j) == ((70 as i32)))))) || (((((((((((j) == ((63 as i32)))) || (((j) == ((65 as i32)))))) || (((j) == ((67 as i32)))))) || (((j) == ((69 as i32)))))) || (((j) == ((71 as i32))))))) {
                        continue '__kf_loop_2;
                    }
                    cons_reg = ((ipahal_get_ep_reg_idx(((cons_idx) as u32))) as i32);
                    if (!(((((*((((((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).teth).init).cons_bitmask)) as *mut [u32; 2])).wrapping_offset((ep_idx) as isize))) as *mut u32)).wrapping_offset((cons_reg) as isize))) & (ipahal_get_ep_bit(((cons_idx) as u32))))) != 0)) {
                        continue '__kf_loop_2;
                    }
                    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"%s->%s:\n\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((i) as isize)), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((j) as isize)))); nbytes = __nv; __nv };
                    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"num_ipv4_bytes=%llu\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(out)).client)) as *mut ipa_quota_stats)).wrapping_offset((cons_idx) as isize))).num_ipv4_bytes)); nbytes = __nv; __nv };
                    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"num_ipv6_bytes=%llu\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(out)).client)) as *mut ipa_quota_stats)).wrapping_offset((cons_idx) as isize))).num_ipv6_bytes)); nbytes = __nv; __nv };
                    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"num_ipv4_pkts=%u\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(out)).client)) as *mut ipa_quota_stats)).wrapping_offset((cons_idx) as isize))).num_ipv4_pkts)); nbytes = __nv; __nv };
                    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"num_ipv6_pkts=%u\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(out)).client)) as *mut ipa_quota_stats)).wrapping_offset((cons_idx) as isize))).num_ipv6_pkts)); nbytes = __nv; __nv };
                    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    kfree(((out) as *const core::ffi::c_void));
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 2538
unsafe extern "C" fn ipa_debugfs_control_flt_rt_stats(mut file: *mut file, mut ubuf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut query: *mut ipa_ioc_flt_rt_query = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_flt_rt_query);
    let mut missing: u64 = 0 as u64;
    let mut pyld_size: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        pyld_size = (0 as i32);
        query = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_flt_rt_query);
        if (!(!(query).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        (*(query)).stats_size = (((16u64)) as u32);
        pyld_size = (((2048 as u64)) as i32);
        (*(query)).stats = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((pyld_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((pyld_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as u64);
        if (!(((*(query)).stats) != 0)) {
            kfree(((query) as *const core::ffi::c_void));
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        if ((count) >= ((4096u64))) {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        missing = copy_from_user((((((&raw mut (dbg_buff))) as *mut u8)) as *mut core::ffi::c_void), ((ubuf) as *const core::ffi::c_void), count);
        if (missing) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        (*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
        if ((strcmp((((((&raw mut (dbg_buff))) as *mut u8)) as *const u8), ((b"reset\n\0".as_ptr()) as *const u8))) == ((0 as i32))) {
            (*(query)).reset = (((1 as i32)) as u8);
            (*(query)).start_id = (((1 as i32)) as u8);
            (*(query)).end_id = (((128 as i32)) as u8);
            ipa_get_flt_rt_stats(query);
        } else {
            {
                { {
}
_printk(((b"\x013ipa %s:%d unsupport flt_rt command\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_control_flt_rt_stats\0".as_ptr()) as *const u8), (2578 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unsupport flt_rt command\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_control_flt_rt_stats\0".as_ptr()) as *const u8), (2578 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unsupport flt_rt command\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_control_flt_rt_stats\0".as_ptr()) as *const u8), (2578 as i32));
                        }
                    }
                }
            }
        }
        ret = ((count) as i32);
    } // label: bail
    kfree((((((*(query)).stats) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    kfree(((query) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ((ret) as i64);
    0 as i64
}

// source line 2589
unsafe extern "C" fn ipa_debugfs_print_flt_rt_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut pyld_size: i32 = (0 as i32);
    let mut query: *mut ipa_ioc_flt_rt_query = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_flt_rt_query);
    query = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_flt_rt_query);
    if (!(!(query).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    (*(query)).start_id = (((1 as i32)) as u8);
    (*(query)).end_id = (((128 as i32)) as u8);
    (*(query)).reset = (0 as u8);
    (*(query)).stats_size = (((16u64)) as u32);
    pyld_size = (((2048 as u64)) as i32);
    (*(query)).stats = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((pyld_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((pyld_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as u64);
    if (!(((*(query)).stats) != 0)) {
        kfree(((query) as *const core::ffi::c_void));
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    res = ipa_get_flt_rt_stats(query);
    if (res) != 0 {
        mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        kfree((((((*(query)).stats) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        kfree(((query) as *const core::ffi::c_void));
        return ((res) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((128 as i32)))) { break '__kf_loop_1; }
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"cnt_id: %d\n\0".as_ptr()) as *const u8), ((i).wrapping_add((1 as i32))))); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"num_pkts: %d\n\0".as_ptr()) as *const u8), ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset((i) as isize))).num_pkts)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"num_pkts_hash: %d\n\0".as_ptr()) as *const u8), ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset((i) as isize))).num_pkts_hash)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"num_bytes: %lld\n\0".as_ptr()) as *const u8), ((*((((*(query)).stats) as *mut ipa_flt_rt_stats)).wrapping_offset((i) as isize))).num_bytes)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    kfree((((((*(query)).stats) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    kfree(((query) as *const core::ffi::c_void));
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 2650
unsafe extern "C" fn ipa_debugfs_reset_drop_stats(mut file: *mut file, mut ubuf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut client: i8 = 0 as i8;
    let mut ret: i32 = 0 as i32;
    '__lbl_bail: {
        client = (0 as i8);
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        ret = kstrtos8_from_user(ubuf, count, (0 as u32), (((&raw mut (client))) as *mut i8));
        if (ret) != 0 {
            break '__lbl_bail;
        }
        if ((((client) as i32)) == (((1 as i32)).wrapping_neg())) {
            ipa_reset_all_drop_stats();
        } else {
            ipa_reset_drop_stats(((client) as u32));
        }
        ret = ((count) as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ((count) as i64);
    0 as i64
}

// source line 2673
unsafe extern "C" fn ipa_debugfs_print_drop_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = (0 as i32);
    let mut out: *mut ipa_drop_stats_all = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_drop_stats_all);
    let mut i: i32 = 0 as i32;
    let mut reg_idx: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    out = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1072u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1072u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_drop_stats_all);
    if (!(!(out).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
        return (0 as i64);
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    res = ipa_get_drop_stats(out);
    if (res) != 0 {
        mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        kfree(((out) as *const core::ffi::c_void));
        return ((res) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((134 as i32)))) { break '__kf_loop_1; }
            let mut ep_idx: i32 = ipa_get_ep_mapping(((i) as u32));
            if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
                continue '__kf_loop_1;
            }
            if (!(((((i) < ((134 as i32)))) && (((((i) & ((1 as i32)))) == ((1 as i32))))))) {
                continue '__kf_loop_1;
            }
            if ((((((((((((i) == ((62 as i32)))) || (((i) == ((64 as i32)))))) || (((i) == ((66 as i32)))))) || (((i) == ((68 as i32)))))) || (((i) == ((70 as i32)))))) || (((((((((((i) == ((63 as i32)))) || (((i) == ((65 as i32)))))) || (((i) == ((67 as i32)))))) || (((i) == ((69 as i32)))))) || (((i) == ((71 as i32))))))) {
                continue '__kf_loop_1;
            }
            reg_idx = ((ipahal_get_ep_reg_idx(((ep_idx) as u32))) as i32);
            if (!(((((*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).drop).init).enabled_bitmask)) as *mut u32)).wrapping_offset((reg_idx) as isize))) & (ipahal_get_ep_bit(((ep_idx) as u32))))) != 0)) {
                continue '__kf_loop_1;
            }
            if ((i) == ((13 as i32))) {
                { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"IPA_CLIENT_WLAN2_HIGHSPEED_CONS:\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
            } else {
                if ((i) == ((119 as i32))) {
                    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b" IPA_CLIENT_WLAN2_LOWSPEED_CONS:\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
                } else {
                    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"%s:\n\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((i) as isize)))); nbytes = __nv; __nv };
                }
            }
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"drop_byte_cnt=%u\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(out)).client)) as *mut ipa_drop_stats)).wrapping_offset((i) as isize))).drop_byte_cnt)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"drop_packet_cnt=%u\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(out)).client)) as *mut ipa_drop_stats)).wrapping_offset((i) as isize))).drop_packet_cnt)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    kfree(((out) as *const core::ffi::c_void));
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 2748
unsafe extern "C" fn ipa_debugfs_enable_disable_drop_stats(mut file: *mut file, mut ubuf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut missing: u64 = 0 as u64;
    let mut pipe_num: u32 = 0 as u32;
    let mut enable_pipe: bool = false;
    let mut pipe_bitmask: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut pipe_ep_reg_idx: u32 = 0 as u32;
    let mut pipe_ep_reg_bit: u32 = 0 as u32;
    let mut seprator: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut is_pipe: bool = false;
    let mut ret: i64 = 0 as i64;
    let mut pipe_num_temp: i32 = 0 as i32;
    '__lbl_bail: {
        pipe_num = (0 as u32);
        enable_pipe = ((1 as i32)) != 0;
        pipe_bitmask = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        pipe_ep_reg_idx = (0 as u32);
        pipe_ep_reg_bit = (0 as u32);
        seprator = (((44 as i32)) as u8);
        is_pipe = ((0 as i32)) != 0;
        if ((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                    (*((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (((*((*(ipa3_ctx)).hw_stats)).drop).init).enabled_bitmask)) as *mut u32)).wrapping_offset((i) as isize));
                }
            }
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        if ((count) >= ((4096u64))) {
            ret = ((((14 as i32)).wrapping_neg()) as i64);
            break '__lbl_bail;
        }
        missing = copy_from_user((((((&raw mut (dbg_buff))) as *mut u8)) as *mut core::ffi::c_void), ((ubuf) as *const core::ffi::c_void), count);
        if (missing) != 0 {
            ret = ((((14 as i32)).wrapping_neg()) as i64);
            break '__lbl_bail;
        }
        (*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d data is %s\0".as_ptr()) as *const u8), ((b"ipa_debugfs_enable_disable_drop_stats\0".as_ptr()) as *const u8), (2782 as i32), (((&raw mut (dbg_buff))) as *mut u8));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d data is %s\0".as_ptr()) as *const u8), ((b"ipa_debugfs_enable_disable_drop_stats\0".as_ptr()) as *const u8), (2782 as i32), (((&raw mut (dbg_buff))) as *mut u8));
                    }
                }
            }
        }
        i = (0 as i32);
        '__kf_loop_2: while (((((((*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((32 as i32)))) && (((((i) as u64)) < (count)))) {
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
        j = i;
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        if ((((i) as u64)) < (count)) {
            if (((((*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((48 as i32))) {
                enable_pipe = ((0 as i32)) != 0;
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Drop stats will be disabled for pipes:\0".as_ptr()) as *const u8), ((b"ipa_debugfs_enable_disable_drop_stats\0".as_ptr()) as *const u8), (2792 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Drop stats will be disabled for pipes:\0".as_ptr()) as *const u8), ((b"ipa_debugfs_enable_disable_drop_stats\0".as_ptr()) as *const u8), (2792 as i32));
                            }
                        }
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (j))) { break '__kf_loop_3; }
                if (((((((*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) >= ((48 as i32)))) && ((((((*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) <= ((57 as i32))))) {
                    pipe_num = ((((pipe_num).wrapping_mul((((10 as i32)) as u32)))).wrapping_add((((((((*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((i) as isize))) as i32)).wrapping_sub((48 as i32)))) as u32)));
                    pipe_ep_reg_idx = ipahal_get_ep_reg_idx(pipe_num);
                    pipe_ep_reg_bit = ipahal_get_ep_bit(pipe_num);
                    is_pipe = ((1 as i32)) != 0;
                }
                pipe_num_temp = ((ipa3_get_client_by_pipe(((pipe_num) as i32))) as i32);
                if (((((*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == (((seprator) as i32))) {
                    if ((((((pipe_num_temp) == ((27 as i32)))) || (((pipe_num_temp) == ((83 as i32)))))) && ((((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))))) {
                        pipe_num = (0 as u32);
                        is_pipe = ((0 as i32)) != 0;
                        continue '__kf_loop_3;
                    } else {
                        if ((((((pipe_num) >= ((0 as u32)))) && (((pipe_num) < ((*(ipa3_ctx)).ipa_num_pipes))))) && (((pipe_num_temp) < ((134 as i32))))) {
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d pipe number %u\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_enable_disable_drop_stats\0".as_ptr()) as *const u8), (2816 as i32), pipe_num);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pipe number %u\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_enable_disable_drop_stats\0".as_ptr()) as *const u8), (2816 as i32), pipe_num);
                                        }
                                    }
                                }
                            }
                            if enable_pipe {
                                { let __lp = ((((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((pipe_ep_reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (pipe_ep_reg_bit)); *__lp = __nv; __nv };
                            } else {
                                { let __lp = ((((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((pipe_ep_reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(pipe_ep_reg_bit)))); *__lp = __nv; __nv };
                            }
                        }
                    }
                    pipe_num = (0 as u32);
                    is_pipe = ((0 as i32)) != 0;
                }
            }
        }
        pipe_num_temp = ((ipa3_get_client_by_pipe(((pipe_num) as i32))) as i32);
        if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32)))) && (((((pipe_num_temp) == ((27 as i32)))) || (((pipe_num_temp) == ((83 as i32))))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Enable/Disable hw stats on DPL is not supported\0".as_ptr()) as *const u8), ((b"ipa_debugfs_enable_disable_drop_stats\0".as_ptr()) as *const u8), (2833 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Enable/Disable hw stats on DPL is not supported\0".as_ptr()) as *const u8), ((b"ipa_debugfs_enable_disable_drop_stats\0".as_ptr()) as *const u8), (2833 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Enable/Disable hw stats on DPL is not supported\0".as_ptr()) as *const u8), ((b"ipa_debugfs_enable_disable_drop_stats\0".as_ptr()) as *const u8), (2833 as i32));
                        }
                    }
                }
            }
        } else {
            if (((((((((is_pipe) as i32)) != 0) && (((pipe_num) >= ((0 as u32)))))) && (((pipe_num) < ((*(ipa3_ctx)).ipa_num_pipes))))) && (((ipa3_get_client_by_pipe(((pipe_num) as i32))) < ((((134 as i32)) as u32))))) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d pipe number %u\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_enable_disable_drop_stats\0".as_ptr()) as *const u8), (2836 as i32), pipe_num);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pipe number %u\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_enable_disable_drop_stats\0".as_ptr()) as *const u8), (2836 as i32), pipe_num);
                            }
                        }
                    }
                }
                if enable_pipe {
                    { let __lp = ((((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((pipe_ep_reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (pipe_ep_reg_bit)); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((((((&raw mut (pipe_bitmask))) as *mut u32)).wrapping_offset((pipe_ep_reg_idx) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(pipe_ep_reg_bit)))); *__lp = __nv; __nv };
                }
            }
        }
        ipa_init_drop_stats((((&raw mut (pipe_bitmask))) as *mut u32));
        ret = ((count) as i64);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i64
}

// source line 2874
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_debugfs_init_stats(mut parent: *mut dentry) -> i32 {
    let mut read_write_mode: u32 = 0 as u32;
    let mut write_mode: u32 = 0 as u32;
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut dent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_fail: {
        read_write_mode = (((436 as i32)) as u32);
        write_mode = (((144 as i32)) as u32);
        if (!(((!((*(ipa3_ctx)).hw_stats).is_null()) && (((((*((*(ipa3_ctx)).hw_stats)).enabled) as i32)) != 0)))) {
            return (0 as i32);
        }
        dent = debugfs_create_dir(((b"hw_stats\0".as_ptr()) as *const u8), parent);
        if IS_ERR_OR_NULL(((dent) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to create folder in debug_fs\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2886 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create folder in debug_fs\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2886 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create folder in debug_fs\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2886 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        file = debugfs_create_file_full(((b"quota\0".as_ptr()) as *const u8), ((read_write_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ipa3_quota_ops))) as *const file_operations));
        if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2893 as i32), ((b"quota\0".as_ptr()) as *mut u8)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2893 as i32), ((b"quota\0".as_ptr()) as *mut u8));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2893 as i32), ((b"quota\0".as_ptr()) as *mut u8));
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        file = debugfs_create_file_full(((b"drop\0".as_ptr()) as *const u8), ((read_write_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ipa3_drop_ops))) as *const file_operations));
        if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2900 as i32), ((b"drop\0".as_ptr()) as *mut u8)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2900 as i32), ((b"drop\0".as_ptr()) as *mut u8));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2900 as i32), ((b"drop\0".as_ptr()) as *mut u8));
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        file = debugfs_create_file_full(((b"enable_drop_stats\0".as_ptr()) as *const u8), ((write_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ipa3_enable_drop_ops))) as *const file_operations));
        if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2907 as i32), ((b"enable_drop_stats\0".as_ptr()) as *mut u8)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2907 as i32), ((b"enable_drop_stats\0".as_ptr()) as *mut u8));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2907 as i32), ((b"enable_drop_stats\0".as_ptr()) as *mut u8));
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        file = debugfs_create_file_full(((b"tethering\0".as_ptr()) as *const u8), ((read_write_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ipa3_tethering_ops))) as *const file_operations));
        if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2914 as i32), ((b"tethering\0".as_ptr()) as *mut u8)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2914 as i32), ((b"tethering\0".as_ptr()) as *mut u8));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create file %s\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2914 as i32), ((b"tethering\0".as_ptr()) as *mut u8));
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        file = debugfs_create_file_full(((b"flt_rt\0".as_ptr()) as *const u8), ((read_write_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (ipa3_flt_rt_ops))) as *const file_operations));
        if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to create file flt_rt\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2921 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create file flt_rt\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2921 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create file flt_rt\n\0".as_ptr()) as *const u8), ((b"ipa_debugfs_init_stats\0".as_ptr()) as *const u8), (2921 as i32));
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        return (0 as i32);
    } // label: fail
    debugfs_remove(dent);
    return ((14 as i32)).wrapping_neg();
    0 as i32
}

