// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_ftm
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ftm.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_cds_config_ftm(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut cds_cfg: *mut cds_config_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_config_info);
    let mut status: u32 = 0 as u32;
    let mut self_recovery: bool = false;
    cds_cfg = ((__qdf_mem_malloc((148u64), ((b"hdd_update_cds_config_ftm\0".as_ptr()) as *const u8), (((64 as i32)) as u32))) as *mut cds_config_info);
    if (!(!(cds_cfg).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    status = ucfg_mlme_get_self_recovery((*(hdd_ctx)).psoc, (((&raw mut (self_recovery))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get self recovery ini config\0".as_ptr()) as *const u8), ((b"hdd_update_cds_config_ftm\0".as_ptr()) as *const u8));
        return ((5 as i32)).wrapping_neg();
    }
    (*(cds_cfg)).driver_type = (((1 as i32)) as u32);
    hdd_lpass_populate_cds_config(cds_cfg, hdd_ctx);
    (*(cds_cfg)).sub_20_channel_width = (0 as u32);
    (*(cds_cfg)).self_recovery_enabled = self_recovery;
    (*(cds_cfg)).num_vdevs = (((*((*(hdd_ctx)).config)).num_vdevs) as u32);
    cds_init_ini_config(cds_cfg);
    return (0 as i32);
}

// source line 93
unsafe extern "C" fn wlan_hdd_qcmbr_ioctl(mut adapter: *mut hdd_adapter, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cmd: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut __rgu_ptr: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut __rgu_val: i32 = 0 as i32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                hdd_ctx = (*(adapter)).hdd_ctx;
                ret = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_qcmbr_ioctl\0".as_ptr()) as *const u8));
                if (ret) != 0 {
                    return ret;
                }
                if (({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
let mut __rgu_ptr: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
let mut __rgu_val: i32 = 0 as i32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = ((data) as *mut i32);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut i32);
__rgu_ptr = __p;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_qca_cld3_wcn7750_c0_wlan_hdd_ftm_1((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as i32);
}
uaccess_ttbr0_disable();
cmd = __rgu_val;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
uaccess_ttbr0_disable();
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
}
2 => {
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
__kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
3 => {
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
}
4 => {
cmd = (0 as i32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != ((0 as i32))) {
                    return (16 as i32);
                }
                ret = wlan_ioctl_ftm_testmode_cmd((*(hdd_ctx)).pdev, cmd, (((data) as *mut u8)).wrapping_offset(((4u64)) as isize));
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_qcmbr_unified_ioctl(mut adapter: *mut hdd_adapter, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = wlan_hdd_qcmbr_ioctl(adapter, data);
    return ret;
}

