// ===========================================================================
// LAYER 1: Module Core Logic — wlan_ioctl_ftm
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/ftm/src/wlan_ioctl_ftm.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_ioctl_ftm_testmode_cmd: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_ioctl_ftm_testmode_cmd ; .previous");

// source line 32
unsafe extern "C" fn wlan_process_ftm_ioctl_cmd(mut pdev: *mut wlan_objmgr_pdev, mut userdata: *mut u8) -> u32 {
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut error: u32 = 0 as u32;
    let mut length: i32 = 0 as i32;
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: i32 = 0 as i32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if (({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: i32 = 0 as i32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = ((userdata) as *mut u32);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr = __p;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_qca_cld3_wcn7750_c2_wlan_ioctl_ftm_1((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((((__gu_val) as u32)) as i32);
}
uaccess_ttbr0_disable();
length = __rgu_val;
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
length = (0 as i32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != ((0 as i32))) {
                    return (((16 as i32)) as u32);
                }
                if ((length) > ((2048 as i32))) {
                    return (((16 as i32)) as u32);
                }
                buffer = ((__qdf_mem_malloc(((length) as u64), ((b"wlan_process_ftm_ioctl_cmd\0".as_ptr()) as *const u8), (((44 as i32)) as u32))) as *mut u8);
                if (!(!(buffer).is_null())) {
                    return (((2 as i32)) as u32);
                }
                if (copy_from_user(((buffer) as *mut core::ffi::c_void), ((((((userdata).wrapping_offset(((4u64)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((length) as u64))) != 0 {
                    error = (((16 as i32)) as u32);
                } else {
                    error = ucfg_wlan_ftm_testmode_cmd(pdev, buffer, ((length) as u32));
                }
                __qdf_mem_free(((buffer) as *mut core::ffi::c_void));
                return error;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 59
unsafe extern "C" fn wlan_process_ftm_ioctl_rsp(mut pdev: *mut wlan_objmgr_pdev, mut userdata: *mut u8) -> u32 {
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut error: u32 = 0 as u32;
    let mut length: i32 = (((2052 as u64)) as i32);
    buffer = ((__qdf_mem_malloc(((length) as u64), ((b"wlan_process_ftm_ioctl_rsp\0".as_ptr()) as *const u8), (((67 as i32)) as u32))) as *mut u8);
    if (!(!(buffer).is_null())) {
        return (((2 as i32)) as u32);
    }
    error = ucfg_wlan_ftm_testmode_rsp(pdev, buffer);
    if (!((error) != 0)) {
        error = ((copy_to_user((((userdata).wrapping_offset((((4u64)) as isize).wrapping_neg())) as *mut core::ffi::c_void), ((buffer) as *const core::ffi::c_void), ((length) as u64))) as u32);
    } else {
        error = (((3 as i32)) as u32);
    }
    __qdf_mem_free(((buffer) as *mut core::ffi::c_void));
    return error;
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ioctl_ftm_testmode_cmd(mut pdev: *mut wlan_objmgr_pdev, mut cmd: i32, mut userdata: *mut u8) -> i32 {
    let mut error: u32 = 0 as u32;
    let mut ftm_pdev_obj: *mut wifi_ftm_pdev_priv_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((23 as i32)) as u32))) as *mut wifi_ftm_pdev_priv_obj);
    if (!(!(ftm_pdev_obj).is_null())) {
        return (16 as i32);
    }
    (*(ftm_pdev_obj)).cmd_type = (((1 as i32)) as u32);
    match ((cmd) as i128) {
        4096 => '__kf_sw_1: {
            error = wlan_process_ftm_ioctl_cmd(pdev, userdata);
            break '__kf_sw_1;
        },
        4097 => '__kf_sw_1: {
            error = wlan_process_ftm_ioctl_rsp(pdev, userdata);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            error = (((11 as i32)) as u32);
        },
    }
    return qdf_status_to_os_return(error);
}

