// ===========================================================================
// LAYER 1: Module Core Logic — msm_cvp_clocks
// Source: qcom/opensource/eva-kernel/msm/eva/msm_cvp_clocks.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 12
unsafe extern "C" fn __mmrm_client_check_scaling_supported(mut client: *mut mmrm_client_desc) -> bool {
    return mmrm_client_check_scaling_supported((*(client)).client_type, (((*(client)).client_info).desc).client_domain);
}

// source line 24
unsafe extern "C" fn __mmrm_client_register(mut client: *mut mmrm_client_desc) -> *mut mmrm_client {
    return mmrm_client_register(client);
}

// source line 34
unsafe extern "C" fn __mmrm_client_deregister(mut client: *mut mmrm_client) -> i32 {
    return mmrm_client_deregister(client);
}

// source line 43
unsafe extern "C" fn __mmrm_client_set_value_in_range(mut client: *mut mmrm_client, mut data: *mut mmrm_client_data, mut val: *mut mmrm_client_res_value) -> i32 {
    return mmrm_client_set_value_in_range(client, data, val);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_mmrm_notifier_cb(mut notifier_data: *mut mmrm_client_notifier_data) -> i32 {
    if (!(!(notifier_data).is_null())) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid notifier data: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_mmrm_notifier_cb\0".as_ptr()) as *const u8), notifier_data) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(notifier_data)).cb_type) == ((((1 as i32)) as u32))) {
        let mut dev: *mut iris_hfi_device = (((*(notifier_data)).pvt_data) as *mut iris_hfi_device);
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: Clock %s throttled from %ld to %ld \n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_mmrm_notifier_cb\0".as_ptr()) as *const u8), (((&raw mut ((((*(dev)).mmrm_desc).client_info).desc).name)) as *const u8), (((*(notifier_data)).cb_data).val_chng).old_val, (((*(notifier_data)).cb_data).val_chng).new_val) };
                    }
                }
            }
        }
    } else {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid cb type: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_mmrm_notifier_cb\0".as_ptr()) as *const u8), (*(notifier_data)).cb_type) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_set_clocks(mut core: *mut msm_cvp_core) -> i32 {
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut rc: i32 = 0 as i32;
    if (((!(!(core).is_null()))) || ((!(!((*(core)).dev_ops).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid args: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_set_clocks\0".as_ptr()) as *const u8), core) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ops_tbl = (*(core)).dev_ops;
    rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).scale_clocks).is_some())) { (((*(ops_tbl)).scale_clocks).unwrap_unchecked())((*(ops_tbl)).hfi_device_data, (((*(core)).curr_freq) as u32)) } else { (0 as i32) });
    return rc;
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_mmrm_register(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut isSupport: bool = false;
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_mmrm_register\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    name = (((((&raw mut ((((*(device)).mmrm_desc).client_info).desc).name)) as *const u8)) as *mut u8);
    (*(device)).mmrm_cvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
    ((*(device)).mmrm_desc).client_type = (0 as u32);
    ((*(device)).mmrm_desc).priority = (((2 as i32)) as u32);
    ((*(device)).mmrm_desc).pvt_data = ((device) as *mut core::ffi::c_void);
    ((*(device)).mmrm_desc).notifier_callback_fn = Some(msm_cvp_mmrm_notifier_cb);
    ((((*(device)).mmrm_desc).client_info).desc).client_domain = (((2 as i32)) as u32);
    {
        cl = ((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cl; let __nv = (__old).wrapping_offset(1); cl = __nv; __nv }; }
            if !(((cl) < ((((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info)).wrapping_offset((((*((*(device)).res)).clock_set).count) as isize)))) { break '__kf_loop_1; }
            if (*(cl)).has_scaling {
                ((((*(device)).mmrm_desc).client_info).desc).clk = (*(cl)).clk;
                ((((*(device)).mmrm_desc).client_info).desc).client_id = (*(cl)).clk_id;
                sized_strscpy(name, (*(cl)).name, (128 as u64));
            }
        }
    }
    isSupport = __mmrm_client_check_scaling_supported((((&raw mut (*(device)).mmrm_desc)) as *mut mmrm_client_desc));
    if (!(isSupport)) {
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: mmrm not supported, flag: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_mmrm_register\0".as_ptr()) as *const u8), ((isSupport) as i32)) };
                    }
                }
            }
        }
        return rc;
    }
    {
        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: Register for %s, clk_id %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_mmrm_register\0".as_ptr()) as *const u8), (((&raw mut ((((*(device)).mmrm_desc).client_info).desc).name)) as *const u8), ((((*(device)).mmrm_desc).client_info).desc).client_id) };
                }
            }
        }
    }
    (*(device)).mmrm_cvp = __mmrm_client_register((((&raw mut (*(device)).mmrm_desc)) as *mut mmrm_client_desc));
    if (((*(device)).mmrm_cvp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed mmrm_client_register with mmrm_cvp: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_mmrm_register\0".as_ptr()) as *const u8), (*(device)).mmrm_cvp) };
                    }
                }
            }
        }
        rc = ((2 as i32)).wrapping_neg();
    } else {
        {
            if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: mmrm_client_register done: %pK, type:%d, uid:%ld\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_mmrm_register\0".as_ptr()) as *const u8), (*(device)).mmrm_cvp, (*((*(device)).mmrm_cvp)).client_type, (*((*(device)).mmrm_cvp)).client_uid) };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_mmrm_deregister(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid args: device %pK \n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_mmrm_deregister\0".as_ptr()) as *const u8), device) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(device)).mmrm_cvp).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s device->mmrm_cvp not initialized \n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_mmrm_deregister\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return rc;
    }
    {
        cl = ((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cl; let __nv = (__old).wrapping_offset(1); cl = __nv; __nv }; }
            if !(((cl) < ((((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info)).wrapping_offset((((*((*(device)).res)).clock_set).count) as isize)))) { break '__kf_loop_1; }
            if ((((((*(cl)).has_scaling) as i32)) != 0) && ((((__clk_is_enabled((*(cl)).clk)) as i32)) != 0)) {
                rc = msm_cvp_mmrm_set_value_in_range(device, (0 as u32), (0 as u32));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed set clock %s: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_mmrm_deregister\0".as_ptr()) as *const u8), (*(cl)).name, rc) };
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    rc = __mmrm_client_deregister((*(device)).mmrm_cvp);
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed mmrm_client_deregister with rc: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_mmrm_deregister\0".as_ptr()) as *const u8), rc) };
                    }
                }
            }
        }
    }
    (*(device)).mmrm_cvp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
    return rc;
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_mmrm_set_value_in_range(mut device: *mut iris_hfi_device, mut freq_min: u32, mut freq_cur: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut val: mmrm_client_res_value = core::mem::zeroed::<mmrm_client_res_value>();
    let mut data: mmrm_client_data = core::mem::zeroed::<mmrm_client_data>();
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_mmrm_set_value_in_range\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: set clock rate for mmrm_cvp: %pK, type :%d, uid: %ld\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_mmrm_set_value_in_range\0".as_ptr()) as *const u8), (*(device)).mmrm_cvp, (*((*(device)).mmrm_cvp)).client_type, (*((*(device)).mmrm_cvp)).client_uid) };
                }
            }
        }
    }
    (val).min = ((freq_min) as u64);
    (val).cur = ((freq_cur) as u64);
    (data).num_hw_blocks = (((1 as i32)) as u32);
    (data).flags = (0 as u32);
    {
        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: set clock rate to min %u cur %u: %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_mmrm_set_value_in_range\0".as_ptr()) as *const u8), (val).min, (val).cur, rc) };
                }
            }
        }
    }
    rc = __mmrm_client_set_value_in_range((*(device)).mmrm_cvp, (((&raw mut (data))) as *mut mmrm_client_data), (((&raw mut (val))) as *mut mmrm_client_res_value));
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed to set clock rate to min %u cur %u: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_mmrm_set_value_in_range\0".as_ptr()) as *const u8), (val).min, (val).cur, rc) };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_set_clocks_impl(mut device: *mut iris_hfi_device, mut freq: u32) -> i32 {
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut rc: i32 = (0 as i32);
    let mut fsrc2clk: i32 = (3 as i32);
    let mut freq_min: u32 = ((((*((*((*(device)).res)).allowed_clks_tbl).wrapping_offset(((0 as i32)) as isize))).clock_rate).wrapping_mul(((fsrc2clk) as u32)));
    {
        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: entering with freq : %ld\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_set_clocks_impl\0".as_ptr()) as *const u8), freq) };
                }
            }
        }
    }
    {
        cl = ((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cl; let __nv = (__old).wrapping_offset(1); cl = __nv; __nv }; }
            if !(((cl) < ((((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info)).wrapping_offset((((*((*(device)).res)).clock_set).count) as isize)))) { break '__kf_loop_1; }
            if (*(cl)).has_scaling {
                (*(device)).clk_freq = freq;
                if (msm_cvp_clock_voting) != 0 {
                    freq = ((msm_cvp_clock_voting) as u32);
                }
                freq = ((freq).wrapping_mul(((fsrc2clk) as u32)));
                {
                    if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s: clock source rate set to: %ld\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_set_clocks_impl\0".as_ptr()) as *const u8), freq) };
                            }
                        }
                    }
                }
                if (((*(device)).mmrm_cvp) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client))) {
                    rc = msm_cvp_mmrm_set_value_in_range(device, freq_min, freq);
                    if (rc) != 0 {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed set clock %s: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(cl)).name, rc) };
                                    }
                                }
                            }
                        }
                        return rc;
                    }
                } else {
                    {
                        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: set clock with clk_set_rate\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_set_clocks_impl\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    rc = clk_set_rate((*(cl)).clk, ((freq) as u64));
                    if (rc) != 0 {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed set clock %u %s: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), freq, (*(cl)).name, rc) };
                                    }
                                }
                            }
                        }
                        return rc;
                    }
                    {
                        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: Scaling clock %s to %u\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (*(cl)).name, freq) };
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_scale_clocks(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut allowed_clks_tbl: *mut allowed_clock_rates_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut allowed_clock_rates_table);
    let mut rate: u32 = (0 as u32);
    allowed_clks_tbl = (*((*(device)).res)).allowed_clks_tbl;
    rate = (if ((*(device)).clk_freq) != 0 { (*(device)).clk_freq } else { ((*(allowed_clks_tbl).wrapping_offset(((0 as i32)) as isize))).clock_rate });
    {
        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: scale clock rate %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_scale_clocks\0".as_ptr()) as *const u8), rate) };
                }
            }
        }
    }
    rc = msm_cvp_set_clocks_impl(device, rate);
    return rc;
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_prepare_enable_clk(mut device: *mut iris_hfi_device, mut name: *const u8) -> i32 {
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), device) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        cl = ((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cl; let __nv = (__old).wrapping_offset(1); cl = __nv; __nv }; }
            if !(((cl) < ((((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info)).wrapping_offset((((*((*(device)).res)).clock_set).count) as isize)))) { break '__kf_loop_1; }
            if (strcmp((*(cl)).name, name)) != 0 {
                continue '__kf_loop_1;
            }
            if (!(!((*(cl)).clk).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s %s already enabled by framework\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_prepare_enable_clk\0".as_ptr()) as *const u8), (*(cl)).name) };
                            }
                        }
                    }
                }
                return (0 as i32);
            }
            if (*(cl)).has_scaling {
                if (((*(device)).mmrm_cvp) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client))) {
                    rc = msm_cvp_mmrm_set_value_in_range(device, (0 as u32), (0 as u32));
                    if (rc) != 0 {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed set clock %s: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_prepare_enable_clk\0".as_ptr()) as *const u8), (*(cl)).name, rc) };
                                }
                            }
                        }
                    }
                } else {
                    {
                        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: set clock with clk_set_rate\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_prepare_enable_clk\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    clk_set_rate((*(cl)).clk, ((clk_round_rate((*(cl)).clk, (0 as u64))) as u64));
                }
            }
            rc = clk_prepare_enable((*(cl)).clk);
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enable clock %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(cl)).name) };
                            }
                        }
                    }
                }
                return rc;
            }
            if (!(__clk_is_enabled((*(cl)).clk))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: clock %s not enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_prepare_enable_clk\0".as_ptr()) as *const u8), (*(cl)).name) };
                            }
                        }
                    }
                }
                clk_disable_unprepare((*(cl)).clk);
                return ((22 as i32)).wrapping_neg();
            }
            {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Clock: %s prepared and enabled\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (*(cl)).name) };
                        }
                    }
                }
            }
            return (0 as i32);
        }
    }
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s clock %s not found\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_prepare_enable_clk\0".as_ptr()) as *const u8), name) };
                }
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_disable_unprepare_clk(mut device: *mut iris_hfi_device, mut name: *const u8) -> i32 {
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(device).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), device) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        cl = ((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset((((((*((*(device)).res)).clock_set).count).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut clock_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cl; let __nv = (__old).wrapping_offset(-1); cl = __nv; __nv }; }
            if !(((cl) >= (((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info)))) { break '__kf_loop_1; }
            if (strcmp((*(cl)).name, name)) != 0 {
                continue '__kf_loop_1;
            }
            if (!(!((*(cl)).clk).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s %s always enabled by framework\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), ((b"msm_cvp_disable_unprepare_clk\0".as_ptr()) as *const u8), (*(cl)).name) };
                            }
                        }
                    }
                }
                return (0 as i32);
            }
            clk_disable_unprepare((*(cl)).clk);
            {
                if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Clock: %s disable and unprepare\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (*(cl)).name) };
                        }
                    }
                }
            }
            if (*(cl)).has_scaling {
                if (((*(device)).mmrm_cvp) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client))) {
                    rc = msm_cvp_mmrm_set_value_in_range(device, (0 as u32), (0 as u32));
                    if (rc) != 0 {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Failed set clock %s: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_disable_unprepare_clk\0".as_ptr()) as *const u8), (*(cl)).name, rc) };
                                }
                            }
                        }
                    }
                }
            }
            return (0 as i32);
        }
    }
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s clock %s not found\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_disable_unprepare_clk\0".as_ptr()) as *const u8), name) };
                }
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_init_clocks(mut device: *mut iris_hfi_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    '__lbl_err_clk_get: {
        rc = (0 as i32);
        cl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
        if (!(!(device).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), device) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            cl = ((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cl; let __nv = (__old).wrapping_offset(1); cl = __nv; __nv }; }
                if !(((cl) < ((((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info)).wrapping_offset((((*((*(device)).res)).clock_set).count) as isize)))) { break '__kf_loop_1; }
                {
                    if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s: scalable? %d, count %d\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (*(cl)).name, (((*(cl)).has_scaling) as i32), (*(cl)).count) };
                            }
                        }
                    }
                }
            }
        }
        {
            cl = ((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cl; let __nv = (__old).wrapping_offset(1); cl = __nv; __nv }; }
                if !(((cl) < ((((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info)).wrapping_offset((((*((*(device)).res)).clock_set).count) as isize)))) { break '__kf_loop_2; }
                if (!(!((*(cl)).clk).is_null())) {
                    (*(cl)).clk = clk_get((((&raw mut (*((*((*(device)).res)).pdev)).dev)) as *mut device), (*(cl)).name);
                    if __kforge_is_err((((*(cl)).clk) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err((((*(cl)).clk) as *const core::ffi::c_void))) as i32);
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get clock: %s, rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(cl)).name, rc) };
                                    }
                                }
                            }
                        }
                        (*(cl)).clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                        break '__lbl_err_clk_get;
                    }
                }
            }
        }
        (*(device)).clk_freq = (0 as u32);
        return (0 as i32);
    } // label: err_clk_get
    msm_cvp_deinit_clocks(device);
    return rc;
    0 as i32
}

// source line 449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_deinit_clocks(mut device: *mut iris_hfi_device) {
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    (*(device)).clk_freq = (0 as u32);
    {
        cl = ((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset((((((*((*(device)).res)).clock_set).count).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut clock_info);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cl; let __nv = (__old).wrapping_offset(-1); cl = __nv; __nv }; }
            if !(((cl) >= (((((((*((*(device)).res)).clock_set).clock_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut clock_info)))) { break '__kf_loop_1; }
            if !((*(cl)).clk).is_null() {
                clk_put((*(cl)).clk);
                (*(cl)).clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            }
        }
    }
}

// source line 462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_set_bw(mut core: *mut msm_cvp_core, mut bus: *mut bus_info, mut bw: u64) -> i32 {
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut rc: i32 = 0 as i32;
    if (((!(!(core).is_null()))) || ((!(!((*(core)).dev_ops).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Invalid args: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_set_bw\0".as_ptr()) as *const u8), core) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ops_tbl = (*(core)).dev_ops;
    rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).vote_bus).is_some())) { (((*(ops_tbl)).vote_bus).unwrap_unchecked())((*(ops_tbl)).hfi_device_data, bus, bw) } else { (0 as i32) });
    return rc;
}

// source line 478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_set_bw(mut bus: *mut bus_info, mut bw: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!((*(bus)).client).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_cvp_debug) & ((1024 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: bus->name = %s to bw = %u\n\0".as_ptr()) as *const u8), get_debug_level_str((1024 as i32)), (*(bus)).name, bw) };
                }
            }
        }
    }
    rc = icc_set_bw((*(bus)).client, ((bw) as u32), (0 as u32));
    if (rc) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed voting bus %s to ab %u\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(bus)).name, bw) };
                }
            }
        }
    }
    return rc;
}

