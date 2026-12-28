// ===========================================================================
// LAYER 1: Module Core Logic — msm_cvp_ioctl
// Source: qcom/opensource/eva-kernel/msm/eva/msm_cvp_ioctl.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 11
unsafe extern "C" fn _get_pkt_hdr_from_user(mut up: *mut eva_kmd_arg, mut pkt_hdr: *mut cvp_hal_session_cmd_pkt) -> i32 {
    let mut u: *mut eva_kmd_hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_packet);
    let mut hdr: *mut cvp_hfi_msg_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_msg_session_hdr);
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: u32 = 0 as u32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __gu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__4: u32 = 0 as u32;
    let mut __gu_val__5: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                hdr = ((pkt_hdr) as *mut cvp_hfi_msg_session_hdr);
                u = (((&raw mut ((*(up)).data).hfi_pkt)) as *mut eva_kmd_hfi_packet);
                if ({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: u32 = 0 as u32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((((((&raw mut (*(u)).pkt_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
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
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_2((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as u32);
}
uaccess_ttbr0_disable();
(*(pkt_hdr)).size = __rgu_val;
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
(*(pkt_hdr)).size = (0 as u32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                if ({ let mut __gu_err__1: i32 = 0 as i32;
let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__4: u32 = 0 as u32;
let mut __gu_val__5: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__1 = (0 as i32);
{
}
__p__2 = (((((((&raw mut (*(u)).pkt_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__3 = __p__2;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_3((((&raw mut (__gu_val__5))) as *mut u64), ((__rgu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__4 = ((__gu_val__5) as u32);
}
uaccess_ttbr0_disable();
(*(pkt_hdr)).packet_type = __rgu_val__4;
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
(*(pkt_hdr)).packet_type = (0 as u32);
__gu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__1 }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                if ((get_pkt_index(pkt_hdr)) < ((0 as i32))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: user mode provides incorrect hfi\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (((((*(pkt_hdr)).size) as u64)) > ((1960 as u64))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: user HFI packet too large %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(pkt_hdr)).size) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                return (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: set_default_pkt_hdr
            1 => {
                (*(pkt_hdr)).size = get_msg_size(hdr);
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 45
unsafe extern "C" fn _get_fence_pkt_hdr_from_user(mut up: *mut eva_kmd_arg, mut pkt_hdr: *mut cvp_hal_session_cmd_pkt) -> i32 {
    let mut u: *mut eva_kmd_hfi_synx_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_synx_packet);
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: u32 = 0 as u32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __gu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__4: u32 = 0 as u32;
    let mut __gu_val__5: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                u = (((&raw mut ((*(up)).data).hfi_synx_pkt)) as *mut eva_kmd_hfi_synx_packet);
                if ({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: u32 = 0 as u32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((((((&raw mut (*(u)).pkt_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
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
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_4((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as u32);
}
uaccess_ttbr0_disable();
(*(pkt_hdr)).size = __rgu_val;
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
(*(pkt_hdr)).size = (0 as u32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                if ({ let mut __gu_err__1: i32 = 0 as i32;
let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__4: u32 = 0 as u32;
let mut __gu_val__5: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__1 = (0 as i32);
{
}
__p__2 = (((((((&raw mut (*(u)).pkt_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__3 = __p__2;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_5((((&raw mut (__gu_val__5))) as *mut u64), ((__rgu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__4 = ((__gu_val__5) as u32);
}
uaccess_ttbr0_disable();
(*(pkt_hdr)).packet_type = __rgu_val__4;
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
(*(pkt_hdr)).packet_type = (0 as u32);
__gu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__1 }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                if (((((*(pkt_hdr)).size) as u64)) > ((1960 as u64))) {
                    return ((22 as i32)).wrapping_neg();
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 65
unsafe extern "C" fn _copy_pkt_from_user(mut kp: *mut eva_kmd_arg, mut up: *mut eva_kmd_arg, mut start: u32, mut size: u32) -> i32 {
    let mut k: *mut eva_kmd_hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_packet);
    let mut u: *mut eva_kmd_hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_packet);
    let mut i: i32 = 0 as i32;
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: u32 = 0 as u32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __gu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    let mut __rgu_ptr__3: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    let mut __rgu_val__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __gu_val__5: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                k = (((&raw mut ((*(kp)).data).hfi_pkt)) as *mut eva_kmd_hfi_packet);
                u = (((&raw mut ((*(up)).data).hfi_pkt)) as *mut eva_kmd_hfi_packet);
                {
                    i = ((start) as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (((size).wrapping_add(start))))) { break '__kf_loop_1; }
                        if ({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: u32 = 0 as u32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((((((&raw mut (*(u)).pkt_data)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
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
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_6((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (*(k)).pkt_data)) as *mut u32)).wrapping_offset((i) as isize)) = __rgu_val;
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
(*((((&raw mut (*(k)).pkt_data)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != 0 {
                            return ((14 as i32)).wrapping_neg();
                        }
                    }
                }
                if ({ let mut __gu_err__1: i32 = 0 as i32;
let mut __p__2: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
let mut __rgu_ptr__3: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
let mut __rgu_val__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
let mut __gu_val__5: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__1 = (0 as i32);
{
}
__p__2 = (((&raw mut (*(u)).oob_buf)) as *mut *mut core::ffi::c_void);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (8u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut *mut core::ffi::c_void);
__rgu_ptr__3 = __p__2;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_7((((&raw mut (__gu_val__5))) as *mut u64), ((__rgu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__4 = ((__gu_val__5) as *mut core::ffi::c_void);
}
uaccess_ttbr0_disable();
(*(k)).oob_buf = __rgu_val__4;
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
(*(k)).oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__gu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__1 }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 84
unsafe extern "C" fn _copy_synx_data_from_user(mut k: *mut eva_kmd_hfi_synx_packet, mut u: *mut eva_kmd_hfi_synx_packet) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: u32 = 0 as u32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __gu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut eva_kmd_oob_buf);
    let mut __rgu_ptr__3: *mut *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut eva_kmd_oob_buf);
    let mut __rgu_val__4: *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_oob_buf);
    let mut __gu_val__5: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((70 as i32)))) { break '__kf_loop_1; }
                        if ({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: u32 = 0 as u32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((((((&raw mut (*(u)).fence_data)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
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
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_8((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (*(k)).fence_data)) as *mut u32)).wrapping_offset((i) as isize)) = __rgu_val;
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
(*((((&raw mut (*(k)).fence_data)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != 0 {
                            return ((14 as i32)).wrapping_neg();
                        }
                    }
                }
                if ({ let mut __gu_err__1: i32 = 0 as i32;
let mut __p__2: *mut *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut eva_kmd_oob_buf);
let mut __rgu_ptr__3: *mut *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut eva_kmd_oob_buf);
let mut __rgu_val__4: *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_oob_buf);
let mut __gu_val__5: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__1 = (0 as i32);
{
}
__p__2 = (((&raw mut (*(u)).oob_buf)) as *mut *mut eva_kmd_oob_buf);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (8u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut *mut eva_kmd_oob_buf);
__rgu_ptr__3 = __p__2;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_9((((&raw mut (__gu_val__5))) as *mut u64), ((__rgu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__4 = ((__gu_val__5) as *mut eva_kmd_oob_buf);
}
uaccess_ttbr0_disable();
(*(k)).oob_buf = __rgu_val__4;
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
(*(k)).oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_oob_buf);
__gu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__1 }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 102
unsafe extern "C" fn _copy_fence_data_from_user_deprecate(mut k: *mut eva_kmd_hfi_fence_packet, mut u: *mut eva_kmd_hfi_fence_packet) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: u32 = 0 as u32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __gu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut __rgu_ptr__3: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut __rgu_val__4: u64 = 0 as u64;
    let mut __gu_val__5: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
                        if ({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: u32 = 0 as u32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((((((&raw mut (*(u)).fence_data)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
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
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_10((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (*(k)).fence_data)) as *mut u32)).wrapping_offset((i) as isize)) = __rgu_val;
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
(*((((&raw mut (*(k)).fence_data)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != 0 {
                            return ((14 as i32)).wrapping_neg();
                        }
                    }
                }
                if ({ let mut __gu_err__1: i32 = 0 as i32;
let mut __p__2: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
let mut __rgu_ptr__3: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
let mut __rgu_val__4: u64 = 0 as u64;
let mut __gu_val__5: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__1 = (0 as i32);
{
}
__p__2 = (((&raw mut (*(u)).frame_id)) as *mut u64);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (8u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut u64);
__rgu_ptr__3 = __p__2;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_11((((&raw mut (__gu_val__5))) as *mut u64), ((__rgu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__4 = __gu_val__5;
}
uaccess_ttbr0_disable();
(*(k)).frame_id = __rgu_val__4;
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
(*(k)).frame_id = (0 as u64);
__gu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__1 }) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get frame id from fence pkt\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 121
unsafe extern "C" fn _copy_fence_pkt_from_user(mut kp: *mut eva_kmd_arg, mut up: *mut eva_kmd_arg) -> i32 {
    let mut k: *mut eva_kmd_hfi_synx_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_synx_packet);
    let mut u: *mut eva_kmd_hfi_synx_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_synx_packet);
    let mut u1: *mut eva_kmd_hfi_fence_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_fence_packet);
    let mut i: i32 = 0 as i32;
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: u32 = 0 as u32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __gu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__4: u32 = 0 as u32;
    let mut __gu_val__5: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                k = (((&raw mut ((*(kp)).data).hfi_synx_pkt)) as *mut eva_kmd_hfi_synx_packet);
                u = (((&raw mut ((*(up)).data).hfi_synx_pkt)) as *mut eva_kmd_hfi_synx_packet);
                u1 = (((&raw mut ((*(up)).data).hfi_fence_pkt)) as *mut eva_kmd_hfi_fence_packet);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((490 as i32)))) { break '__kf_loop_1; }
                        if ({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: u32 = 0 as u32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((((((&raw mut (*(u)).pkt_data)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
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
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_12((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (*(k)).pkt_data)) as *mut u32)).wrapping_offset((i) as isize)) = __rgu_val;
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
(*((((&raw mut (*(k)).pkt_data)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != 0 {
                            return ((14 as i32)).wrapping_neg();
                        }
                    }
                }
                if ({ let mut __gu_err__1: i32 = 0 as i32;
let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__4: u32 = 0 as u32;
let mut __gu_val__5: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__1 = (0 as i32);
{
}
__p__2 = (((((((&raw mut (*(u)).fence_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__3 = __p__2;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_13((((&raw mut (__gu_val__5))) as *mut u64), ((__rgu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__4 = ((__gu_val__5) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (*(k)).fence_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = __rgu_val__4;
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
(*((((&raw mut (*(k)).fence_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
__gu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__1 }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                if (((*((((&raw mut (*(k)).fence_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((4277009102 as u32))) {
                    return _copy_synx_data_from_user(k, u);
                } else {
                    return _copy_fence_data_from_user_deprecate(((k) as *mut eva_kmd_hfi_fence_packet), u1);
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 146
unsafe extern "C" fn _copy_frameid_from_user(mut kp: *mut eva_kmd_arg, mut up: *mut eva_kmd_arg) -> i32 {
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut __rgu_ptr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut __rgu_val: u64 = 0 as u64;
    let mut __gu_val: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if ({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
let mut __rgu_ptr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
let mut __rgu_val: u64 = 0 as u64;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((&raw mut ((*(up)).data).frame_id)) as *mut u64);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (8u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u64);
__rgu_ptr = __p;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_14((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = __gu_val;
}
uaccess_ttbr0_disable();
((*(kp)).data).frame_id = __rgu_val;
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
((*(kp)).data).frame_id = (0 as u64);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get frame id from user\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 157
unsafe extern "C" fn _copy_sysprop_from_user(mut kp: *mut eva_kmd_arg, mut up: *mut eva_kmd_arg) -> i32 {
    let mut k: *mut eva_kmd_sys_properties = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_sys_properties);
    let mut u: *mut eva_kmd_sys_properties = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_sys_properties);
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: u32 = 0 as u32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                k = (((&raw mut ((*(kp)).data).sys_properties)) as *mut eva_kmd_sys_properties);
                u = (((&raw mut ((*(up)).data).sys_properties)) as *mut eva_kmd_sys_properties);
                if ({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: u32 = 0 as u32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((&raw mut (*(u)).prop_num)) as *mut u32);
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
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_15((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as u32);
}
uaccess_ttbr0_disable();
(*(k)).prop_num = __rgu_val;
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
(*(k)).prop_num = (0 as u32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                if (((((*(k)).prop_num) < ((((1 as i32)) as u32)))) || ((((*(k)).prop_num) > ((((64 as i32)) as u32))))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Num of prop out of range %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(k)).prop_num) };
                                }
                            }
                        }
                    }
                    return ((14 as i32)).wrapping_neg();
                }
                return _copy_pkt_from_user(kp, up, (((1 as i32)) as u32), (((((((*(k)).prop_num) as u64)).wrapping_mul((2 as u64)))) as u32));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 177
unsafe extern "C" fn _copy_pkt_to_user(mut kp: *mut eva_kmd_arg, mut up: *mut eva_kmd_arg, mut size: u32) -> i32 {
    let mut k: *mut eva_kmd_hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_packet);
    let mut u: *mut eva_kmd_hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_packet);
    let mut i: i32 = 0 as i32;
    let mut __pu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val: u32 = 0 as u32;
    let mut __pu_val: u32 = 0 as u32;
    let mut __pu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    let mut __rpu_ptr__3: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
    let mut __rpu_val__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __pu_val__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                k = (((&raw mut ((*(kp)).data).hfi_pkt)) as *mut eva_kmd_hfi_packet);
                u = (((&raw mut ((*(up)).data).hfi_pkt)) as *mut eva_kmd_hfi_packet);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (size))) { break '__kf_loop_1; }
                        if ({ let mut __pu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val: u32 = 0 as u32;
let mut __pu_val: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err = (0 as i32);
{
}
__p = (((((((&raw mut (*(u)).pkt_data)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr = __p;
__rpu_val = (*((((&raw mut (*(k)).pkt_data)) as *mut u32)).wrapping_offset((i) as isize));
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val = __rpu_val;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_16(__pu_val, ((__rpu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err }) != 0 {
                            return ((14 as i32)).wrapping_neg();
                        }
                    }
                }
                if ({ let mut __pu_err__1: i32 = 0 as i32;
let mut __p__2: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
let mut __rpu_ptr__3: *mut *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut core::ffi::c_void);
let mut __rpu_val__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
let mut __pu_val__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__1 = (0 as i32);
{
}
__p__2 = (((&raw mut (*(u)).oob_buf)) as *mut *mut core::ffi::c_void);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (8u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut *mut core::ffi::c_void);
{
}
__rpu_ptr__3 = __p__2;
__rpu_val__4 = (*(k)).oob_buf;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__5 = __rpu_val__4;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_17(__pu_val__5, ((__rpu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__1 }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 196
unsafe extern "C" fn _copy_fence_pkt_to_user(mut kp: *mut eva_kmd_arg, mut up: *mut eva_kmd_arg) -> i32 {
    let mut k: *mut eva_kmd_hfi_synx_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_synx_packet);
    let mut u: *mut eva_kmd_hfi_synx_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_synx_packet);
    let mut i: i32 = 0 as i32;
    let mut __pu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val: u32 = 0 as u32;
    let mut __pu_val: u32 = 0 as u32;
    let mut __pu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut eva_kmd_oob_buf);
    let mut __rpu_ptr__3: *mut *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut eva_kmd_oob_buf);
    let mut __rpu_val__4: *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_oob_buf);
    let mut __pu_val__5: *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_oob_buf);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                k = (((&raw mut ((*(kp)).data).hfi_synx_pkt)) as *mut eva_kmd_hfi_synx_packet);
                u = (((&raw mut ((*(up)).data).hfi_synx_pkt)) as *mut eva_kmd_hfi_synx_packet);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((490 as i32)))) { break '__kf_loop_1; }
                        if ({ let mut __pu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val: u32 = 0 as u32;
let mut __pu_val: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err = (0 as i32);
{
}
__p = (((((((&raw mut (*(u)).pkt_data)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr = __p;
__rpu_val = (*((((&raw mut (*(k)).pkt_data)) as *mut u32)).wrapping_offset((i) as isize));
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val = __rpu_val;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_18(__pu_val, ((__rpu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err }) != 0 {
                            return ((14 as i32)).wrapping_neg();
                        }
                    }
                }
                if ({ let mut __pu_err__1: i32 = 0 as i32;
let mut __p__2: *mut *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut eva_kmd_oob_buf);
let mut __rpu_ptr__3: *mut *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut eva_kmd_oob_buf);
let mut __rpu_val__4: *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_oob_buf);
let mut __pu_val__5: *mut eva_kmd_oob_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_oob_buf);
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__1 = (0 as i32);
{
}
__p__2 = (((&raw mut (*(u)).oob_buf)) as *mut *mut eva_kmd_oob_buf);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (8u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut *mut eva_kmd_oob_buf);
{
}
__rpu_ptr__3 = __p__2;
__rpu_val__4 = (*(k)).oob_buf;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__5 = __rpu_val__4;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_19(((__pu_val__5) as *mut core::ffi::c_void), ((__rpu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__1 }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 216
unsafe extern "C" fn _copy_sysprop_to_user(mut kp: *mut eva_kmd_arg, mut up: *mut eva_kmd_arg) -> i32 {
    let mut k: *mut eva_kmd_sys_properties = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_sys_properties);
    let mut u: *mut eva_kmd_sys_properties = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_sys_properties);
    let mut i: i32 = 0 as i32;
    let mut __pu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val: u32 = 0 as u32;
    let mut __pu_val: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                k = (((&raw mut ((*(kp)).data).sys_properties)) as *mut eva_kmd_sys_properties);
                u = (((&raw mut ((*(up)).data).sys_properties)) as *mut eva_kmd_sys_properties);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                        if ({ let mut __pu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val: u32 = 0 as u32;
let mut __pu_val: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err = (0 as i32);
{
}
__p = (((&raw mut ((*((((&raw mut (*(u)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data)) as *mut u32);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr = __p;
__rpu_val = ((*((((&raw mut (*(k)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val = __rpu_val;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_20(__pu_val, ((__rpu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err }) != 0 {
                            return ((14 as i32)).wrapping_neg();
                        }
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 234
unsafe extern "C" fn print_hfi_short(mut up: *mut eva_kmd_arg) {
    let mut pkt: *mut eva_kmd_hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_packet);
    let mut words: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: u32 = 0 as u32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __gu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__4: u32 = 0 as u32;
    let mut __gu_val__5: u64 = 0 as u64;
    let mut __gu_err__6: i32 = 0 as i32;
    let mut __p__7: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__8: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__9: u32 = 0 as u32;
    let mut __gu_val__10: u64 = 0 as u64;
    let mut __gu_err__11: i32 = 0 as i32;
    let mut __p__12: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__13: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__14: u32 = 0 as u32;
    let mut __gu_val__15: u64 = 0 as u64;
    let mut __gu_err__16: i32 = 0 as i32;
    let mut __p__17: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__18: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__19: u32 = 0 as u32;
    let mut __gu_val__20: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                pkt = (((&raw mut ((*(up)).data).hfi_pkt)) as *mut eva_kmd_hfi_packet);
                if ((((((((({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: u32 = 0 as u32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((&raw mut (*(up)).r#type)) as *mut u32);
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
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_21((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (words))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = __rgu_val;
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
(*((((&raw mut (words))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != 0) || (({ let mut __gu_err__1: i32 = 0 as i32;
let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__4: u32 = 0 as u32;
let mut __gu_val__5: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__1 = (0 as i32);
{
}
__p__2 = (((&raw mut (*(up)).buf_offset)) as *mut u32);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__3 = __p__2;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_22((((&raw mut (__gu_val__5))) as *mut u64), ((__rgu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__4 = ((__gu_val__5) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (words))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = __rgu_val__4;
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
(*((((&raw mut (words))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
__gu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__1 }) != 0))) || (({ let mut __gu_err__6: i32 = 0 as i32;
let mut __p__7: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__8: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__9: u32 = 0 as u32;
let mut __gu_val__10: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__6 = (0 as i32);
{
}
__p__7 = (((&raw mut (*(up)).buf_num)) as *mut u32);
might_fault();
if (!((access_ok(((__p__7) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__7 = ((__uaccess_mask_ptr(((__p__7) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__8 = __p__7;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_23((((&raw mut (__gu_val__10))) as *mut u64), ((__rgu_ptr__8) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__9 = ((__gu_val__10) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (words))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = __rgu_val__9;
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
(*((((&raw mut (words))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
__gu_err__6 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__6 }) != 0))) || (({ let mut __gu_err__11: i32 = 0 as i32;
let mut __p__12: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__13: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__14: u32 = 0 as u32;
let mut __gu_val__15: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__11 = (0 as i32);
{
}
__p__12 = (((((((&raw mut (*(pkt)).pkt_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__12) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__12 = ((__uaccess_mask_ptr(((__p__12) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__13 = __p__12;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_24((((&raw mut (__gu_val__15))) as *mut u64), ((__rgu_ptr__13) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__14 = ((__gu_val__15) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (words))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = __rgu_val__14;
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
(*((((&raw mut (words))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (0 as u32);
__gu_err__11 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__11 }) != 0))) || (({ let mut __gu_err__16: i32 = 0 as i32;
let mut __p__17: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__18: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__19: u32 = 0 as u32;
let mut __gu_val__20: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__16 = (0 as i32);
{
}
__p__17 = (((((((&raw mut (*(pkt)).pkt_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__17) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__17 = ((__uaccess_mask_ptr(((__p__17) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__18 = __p__17;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_25((((&raw mut (__gu_val__20))) as *mut u64), ((__rgu_ptr__18) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__19 = ((__gu_val__20) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (words))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = __rgu_val__19;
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
(*((((&raw mut (words))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = (0 as u32);
__gu_err__16 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__16 }) != 0)) {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to print ioctl cmd\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                {
                    if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: IOCTL cmd type %#x, offset %d, num %d, pkt %d %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), (*((((&raw mut (words))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (words))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (words))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (words))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (words))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) };
                            }
                        }
                    }
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 251
unsafe extern "C" fn _copy_session_ctrl_to_user(mut k: *mut eva_kmd_session_control, mut u: *mut eva_kmd_session_control) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut __pu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val: u32 = 0 as u32;
    let mut __pu_val: u32 = 0 as u32;
    let mut __pu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__4: u32 = 0 as u32;
    let mut __pu_val__5: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if ({ let mut __pu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val: u32 = 0 as u32;
let mut __pu_val: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err = (0 as i32);
{
}
__p = (((&raw mut (*(u)).ctrl_type)) as *mut u32);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr = __p;
__rpu_val = (*(k)).ctrl_type;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val = __rpu_val;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_26(__pu_val, ((__rpu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                        if ({ let mut __pu_err__1: i32 = 0 as i32;
let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__4: u32 = 0 as u32;
let mut __pu_val__5: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__1 = (0 as i32);
{
}
__p__2 = (((((((&raw mut (*(u)).ctrl_data)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__3 = __p__2;
__rpu_val__4 = (*((((&raw mut (*(k)).ctrl_data)) as *mut u32)).wrapping_offset((i) as isize));
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__5 = __rpu_val__4;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_27(__pu_val__5, ((__rpu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__1 }) != 0 {
                            return ((14 as i32)).wrapping_neg();
                        }
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 265
unsafe extern "C" fn _get_session_ctrl_from_user(mut k: *mut eva_kmd_session_control, mut u: *mut eva_kmd_session_control) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: u32 = 0 as u32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __gu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__4: u32 = 0 as u32;
    let mut __gu_val__5: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if ({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: u32 = 0 as u32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((&raw mut (*(u)).ctrl_type)) as *mut u32);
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
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_28((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as u32);
}
uaccess_ttbr0_disable();
(*(k)).ctrl_type = __rgu_val;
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
(*(k)).ctrl_type = (0 as u32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                        if ({ let mut __gu_err__1: i32 = 0 as i32;
let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__4: u32 = 0 as u32;
let mut __gu_val__5: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__1 = (0 as i32);
{
}
__p__2 = (((((((&raw mut (*(u)).ctrl_data)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__3 = __p__2;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_29((((&raw mut (__gu_val__5))) as *mut u64), ((__rgu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__4 = ((__gu_val__5) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (*(k)).ctrl_data)) as *mut u32)).wrapping_offset((i) as isize)) = __rgu_val__4;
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
(*((((&raw mut (*(k)).ctrl_data)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
__gu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__1 }) != 0 {
                            return ((14 as i32)).wrapping_neg();
                        }
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 280
unsafe extern "C" fn _get_session_info_from_user(mut k: *mut eva_kmd_session_info, mut u: *mut eva_kmd_session_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: u32 = 0 as u32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __gu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__4: u32 = 0 as u32;
    let mut __gu_val__5: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if ({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: u32 = 0 as u32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((&raw mut (*(u)).session_id)) as *mut u32);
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
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_30((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as u32);
}
uaccess_ttbr0_disable();
(*(k)).session_id = __rgu_val;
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
(*(k)).session_id = (0 as u32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
                        if ({ let mut __gu_err__1: i32 = 0 as i32;
let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__4: u32 = 0 as u32;
let mut __gu_val__5: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__1 = (0 as i32);
{
}
__p__2 = (((((((&raw mut (*(u)).reserved)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__3 = __p__2;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_31((((&raw mut (__gu_val__5))) as *mut u64), ((__rgu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__4 = ((__gu_val__5) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (*(k)).reserved)) as *mut u32)).wrapping_offset((i) as isize)) = __rgu_val__4;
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
(*((((&raw mut (*(k)).reserved)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
__gu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__1 }) != 0 {
                            return ((14 as i32)).wrapping_neg();
                        }
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 295
unsafe extern "C" fn convert_from_user(mut kp: *mut eva_kmd_arg, mut arg: u64, mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut up: *mut eva_kmd_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_arg);
    let mut pkt_hdr: cvp_hal_session_cmd_pkt = core::mem::zeroed::<cvp_hal_session_cmd_pkt>();
    let mut pkt_idx: i32 = 0 as i32;
    let mut __gu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val: u32 = 0 as u32;
    let mut __gu_val: u64 = 0 as u64;
    let mut __gu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__4: u32 = 0 as u32;
    let mut __gu_val__5: u64 = 0 as u64;
    let mut __gu_err__6: i32 = 0 as i32;
    let mut __p__7: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__8: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__9: u32 = 0 as u32;
    let mut __gu_val__10: u64 = 0 as u64;
    let mut k: *mut eva_kmd_session_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_session_info);
    let mut u: *mut eva_kmd_session_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_session_info);
    let mut k__11: *mut eva_kmd_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_buffer);
    let mut u__12: *mut eva_kmd_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_buffer);
    let mut __gu_err__13: i32 = 0 as i32;
    let mut __p__14: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__15: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__16: u32 = 0 as u32;
    let mut __gu_val__17: u64 = 0 as u64;
    let mut __gu_err__18: i32 = 0 as i32;
    let mut __p__19: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__20: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__21: u32 = 0 as u32;
    let mut __gu_val__22: u64 = 0 as u64;
    let mut __gu_err__23: i32 = 0 as i32;
    let mut __p__24: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__25: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__26: u32 = 0 as u32;
    let mut __gu_val__27: u64 = 0 as u64;
    let mut __gu_err__28: i32 = 0 as i32;
    let mut __p__29: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__30: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__31: u32 = 0 as u32;
    let mut __gu_val__32: u64 = 0 as u64;
    let mut __gu_err__33: i32 = 0 as i32;
    let mut __p__34: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__35: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__36: u32 = 0 as u32;
    let mut __gu_val__37: u64 = 0 as u64;
    let mut __gu_err__38: i32 = 0 as i32;
    let mut __p__39: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__40: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__41: u32 = 0 as u32;
    let mut __gu_val__42: u64 = 0 as u64;
    let mut __gu_err__43: i32 = 0 as i32;
    let mut __p__44: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__45: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__46: u32 = 0 as u32;
    let mut __gu_val__47: u64 = 0 as u64;
    let mut __gu_err__48: i32 = 0 as i32;
    let mut __p__49: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__50: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__51: u32 = 0 as u32;
    let mut __gu_val__52: u64 = 0 as u64;
    let mut k__53: *mut eva_kmd_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_buffer);
    let mut u__54: *mut eva_kmd_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_buffer);
    let mut __gu_err__55: i32 = 0 as i32;
    let mut __p__56: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__57: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__58: u32 = 0 as u32;
    let mut __gu_val__59: u64 = 0 as u64;
    let mut __gu_err__60: i32 = 0 as i32;
    let mut __p__61: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__62: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__63: u32 = 0 as u32;
    let mut __gu_val__64: u64 = 0 as u64;
    let mut __gu_err__65: i32 = 0 as i32;
    let mut __p__66: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__67: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__68: u32 = 0 as u32;
    let mut __gu_val__69: u64 = 0 as u64;
    let mut __gu_err__70: i32 = 0 as i32;
    let mut __p__71: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__72: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__73: u32 = 0 as u32;
    let mut __gu_val__74: u64 = 0 as u64;
    let mut __gu_err__75: i32 = 0 as i32;
    let mut __p__76: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__77: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__78: u32 = 0 as u32;
    let mut __gu_val__79: u64 = 0 as u64;
    let mut __gu_err__80: i32 = 0 as i32;
    let mut __p__81: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__82: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__83: u32 = 0 as u32;
    let mut __gu_val__84: u64 = 0 as u64;
    let mut __gu_err__85: i32 = 0 as i32;
    let mut __p__86: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__87: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__88: u32 = 0 as u32;
    let mut __gu_val__89: u64 = 0 as u64;
    let mut __gu_err__90: i32 = 0 as i32;
    let mut __p__91: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_ptr__92: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rgu_val__93: u32 = 0 as u32;
    let mut __gu_val__94: u64 = 0 as u64;
    let mut k__95: *mut eva_kmd_session_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_session_control);
    let mut u__96: *mut eva_kmd_session_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_session_control);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                up = ((arg) as *mut eva_kmd_arg);
                if (((!(!(kp).is_null()))) || ((!(!(up).is_null())))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"convert_from_user\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"convert_from_user\0".as_ptr()) as *const u8)) };
}
 };
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                print_hfi_short(up);
                if ({ let mut __gu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val: u32 = 0 as u32;
let mut __gu_val: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err = (0 as i32);
{
}
__p = (((&raw mut (*(up)).r#type)) as *mut u32);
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
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_32((((&raw mut (__gu_val))) as *mut u64), ((__rgu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val = ((__gu_val) as u32);
}
uaccess_ttbr0_disable();
(*(kp)).r#type = __rgu_val;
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
(*(kp)).r#type = (0 as u32);
__gu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                if ((({ let mut __gu_err__1: i32 = 0 as i32;
let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__4: u32 = 0 as u32;
let mut __gu_val__5: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__1 = (0 as i32);
{
}
__p__2 = (((&raw mut (*(up)).buf_offset)) as *mut u32);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__3 = __p__2;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_33((((&raw mut (__gu_val__5))) as *mut u64), ((__rgu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__4 = ((__gu_val__5) as u32);
}
uaccess_ttbr0_disable();
(*(kp)).buf_offset = __rgu_val__4;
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
(*(kp)).buf_offset = (0 as u32);
__gu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__1 }) != 0) || (({ let mut __gu_err__6: i32 = 0 as i32;
let mut __p__7: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__8: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__9: u32 = 0 as u32;
let mut __gu_val__10: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__6 = (0 as i32);
{
}
__p__7 = (((&raw mut (*(up)).buf_num)) as *mut u32);
might_fault();
if (!((access_ok(((__p__7) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__7 = ((__uaccess_mask_ptr(((__p__7) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__8 = __p__7;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_34((((&raw mut (__gu_val__10))) as *mut u64), ((__rgu_ptr__8) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__9 = ((__gu_val__10) as u32);
}
uaccess_ttbr0_disable();
(*(kp)).buf_num = __rgu_val__9;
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
(*(kp)).buf_num = (0 as u32);
__gu_err__6 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__6 }) != 0)) {
                    return ((14 as i32)).wrapping_neg();
                }
                match (((*(kp)).r#type) as i128) {
                    268439553 => '__kf_sw_1: {
                        {
                            k = (((&raw mut ((*(kp)).data).session)) as *mut eva_kmd_session_info);
                            u = (((&raw mut ((*(up)).data).session)) as *mut eva_kmd_session_info);
                            if (_get_session_info_from_user(k, u)) != 0 {
                                {
                                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: fail to get sess info\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                            }
                                        }
                                    }
                                }
                                return ((14 as i32)).wrapping_neg();
                            }
                            break '__kf_sw_1;
                        }
                    },
                    268439555 => '__kf_sw_1: {
                        {
                            k__11 = (((&raw mut ((*(kp)).data).regbuf)) as *mut eva_kmd_buffer);
                            u__12 = (((&raw mut ((*(up)).data).regbuf)) as *mut eva_kmd_buffer);
                            if ((((((((((((({ let mut __gu_err__13: i32 = 0 as i32;
let mut __p__14: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__15: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__16: u32 = 0 as u32;
let mut __gu_val__17: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__13 = (0 as i32);
{
}
__p__14 = (((&raw mut (*(u__12)).r#type)) as *mut u32);
might_fault();
if (!((access_ok(((__p__14) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__14 = ((__uaccess_mask_ptr(((__p__14) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__15 = __p__14;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_35((((&raw mut (__gu_val__17))) as *mut u64), ((__rgu_ptr__15) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__16 = ((__gu_val__17) as u32);
}
uaccess_ttbr0_disable();
(*(k__11)).r#type = __rgu_val__16;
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
(*(k__11)).r#type = (0 as u32);
__gu_err__13 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__13 }) != 0) || (({ let mut __gu_err__18: i32 = 0 as i32;
let mut __p__19: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__20: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__21: u32 = 0 as u32;
let mut __gu_val__22: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__18 = (0 as i32);
{
}
__p__19 = (((&raw mut (*(u__12)).index)) as *mut u32);
might_fault();
if (!((access_ok(((__p__19) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__19 = ((__uaccess_mask_ptr(((__p__19) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__20 = __p__19;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_36((((&raw mut (__gu_val__22))) as *mut u64), ((__rgu_ptr__20) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__21 = ((__gu_val__22) as u32);
}
uaccess_ttbr0_disable();
(*(k__11)).index = __rgu_val__21;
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
(*(k__11)).index = (0 as u32);
__gu_err__18 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__18 }) != 0))) || (({ let mut __gu_err__23: i32 = 0 as i32;
let mut __p__24: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__25: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__26: u32 = 0 as u32;
let mut __gu_val__27: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__23 = (0 as i32);
{
}
__p__24 = (((&raw mut (*(u__12)).fd)) as *mut u32);
might_fault();
if (!((access_ok(((__p__24) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__24 = ((__uaccess_mask_ptr(((__p__24) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__25 = __p__24;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_37((((&raw mut (__gu_val__27))) as *mut u64), ((__rgu_ptr__25) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__26 = ((__gu_val__27) as u32);
}
uaccess_ttbr0_disable();
(*(k__11)).fd = __rgu_val__26;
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
(*(k__11)).fd = (0 as u32);
__gu_err__23 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__23 }) != 0))) || (({ let mut __gu_err__28: i32 = 0 as i32;
let mut __p__29: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__30: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__31: u32 = 0 as u32;
let mut __gu_val__32: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__28 = (0 as i32);
{
}
__p__29 = (((&raw mut (*(u__12)).size)) as *mut u32);
might_fault();
if (!((access_ok(((__p__29) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__29 = ((__uaccess_mask_ptr(((__p__29) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__30 = __p__29;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_38((((&raw mut (__gu_val__32))) as *mut u64), ((__rgu_ptr__30) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__31 = ((__gu_val__32) as u32);
}
uaccess_ttbr0_disable();
(*(k__11)).size = __rgu_val__31;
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
(*(k__11)).size = (0 as u32);
__gu_err__28 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__28 }) != 0))) || (({ let mut __gu_err__33: i32 = 0 as i32;
let mut __p__34: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__35: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__36: u32 = 0 as u32;
let mut __gu_val__37: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__33 = (0 as i32);
{
}
__p__34 = (((&raw mut (*(u__12)).offset)) as *mut u32);
might_fault();
if (!((access_ok(((__p__34) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__34 = ((__uaccess_mask_ptr(((__p__34) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__35 = __p__34;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_39((((&raw mut (__gu_val__37))) as *mut u64), ((__rgu_ptr__35) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__36 = ((__gu_val__37) as u32);
}
uaccess_ttbr0_disable();
(*(k__11)).offset = __rgu_val__36;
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
(*(k__11)).offset = (0 as u32);
__gu_err__33 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__33 }) != 0))) || (({ let mut __gu_err__38: i32 = 0 as i32;
let mut __p__39: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__40: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__41: u32 = 0 as u32;
let mut __gu_val__42: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__38 = (0 as i32);
{
}
__p__39 = (((&raw mut (*(u__12)).pixelformat)) as *mut u32);
might_fault();
if (!((access_ok(((__p__39) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__39 = ((__uaccess_mask_ptr(((__p__39) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__40 = __p__39;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_40((((&raw mut (__gu_val__42))) as *mut u64), ((__rgu_ptr__40) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__41 = ((__gu_val__42) as u32);
}
uaccess_ttbr0_disable();
(*(k__11)).pixelformat = __rgu_val__41;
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
(*(k__11)).pixelformat = (0 as u32);
__gu_err__38 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__38 }) != 0))) || (({ let mut __gu_err__43: i32 = 0 as i32;
let mut __p__44: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__45: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__46: u32 = 0 as u32;
let mut __gu_val__47: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__43 = (0 as i32);
{
}
__p__44 = (((&raw mut (*(u__12)).flags)) as *mut u32);
might_fault();
if (!((access_ok(((__p__44) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__44 = ((__uaccess_mask_ptr(((__p__44) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__45 = __p__44;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_41((((&raw mut (__gu_val__47))) as *mut u64), ((__rgu_ptr__45) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__46 = ((__gu_val__47) as u32);
}
uaccess_ttbr0_disable();
(*(k__11)).flags = __rgu_val__46;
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
(*(k__11)).flags = (0 as u32);
__gu_err__43 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__43 }) != 0)) {
                                return ((14 as i32)).wrapping_neg();
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((5 as i32)))) { break '__kf_loop_2; }
                                    if ({ let mut __gu_err__48: i32 = 0 as i32;
let mut __p__49: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__50: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__51: u32 = 0 as u32;
let mut __gu_val__52: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__48 = (0 as i32);
{
}
__p__49 = (((((((&raw mut (*(u__12)).reserved)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__49) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__49 = ((__uaccess_mask_ptr(((__p__49) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__50 = __p__49;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_42((((&raw mut (__gu_val__52))) as *mut u64), ((__rgu_ptr__50) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__51 = ((__gu_val__52) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (*(k__11)).reserved)) as *mut u32)).wrapping_offset((i) as isize)) = __rgu_val__51;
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
(*((((&raw mut (*(k__11)).reserved)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
__gu_err__48 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__48 }) != 0 {
                                        return ((14 as i32)).wrapping_neg();
                                    }
                                }
                            }
                            break '__kf_sw_1;
                        }
                    },
                    268439556 => '__kf_sw_1: {
                        {
                            k__53 = (((&raw mut ((*(kp)).data).unregbuf)) as *mut eva_kmd_buffer);
                            u__54 = (((&raw mut ((*(up)).data).unregbuf)) as *mut eva_kmd_buffer);
                            if ((((((((((((({ let mut __gu_err__55: i32 = 0 as i32;
let mut __p__56: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__57: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__58: u32 = 0 as u32;
let mut __gu_val__59: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__55 = (0 as i32);
{
}
__p__56 = (((&raw mut (*(u__54)).r#type)) as *mut u32);
might_fault();
if (!((access_ok(((__p__56) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__56 = ((__uaccess_mask_ptr(((__p__56) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__57 = __p__56;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_43((((&raw mut (__gu_val__59))) as *mut u64), ((__rgu_ptr__57) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__58 = ((__gu_val__59) as u32);
}
uaccess_ttbr0_disable();
(*(k__53)).r#type = __rgu_val__58;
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
(*(k__53)).r#type = (0 as u32);
__gu_err__55 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__55 }) != 0) || (({ let mut __gu_err__60: i32 = 0 as i32;
let mut __p__61: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__62: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__63: u32 = 0 as u32;
let mut __gu_val__64: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__60 = (0 as i32);
{
}
__p__61 = (((&raw mut (*(u__54)).index)) as *mut u32);
might_fault();
if (!((access_ok(((__p__61) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__61 = ((__uaccess_mask_ptr(((__p__61) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__62 = __p__61;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_44((((&raw mut (__gu_val__64))) as *mut u64), ((__rgu_ptr__62) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__63 = ((__gu_val__64) as u32);
}
uaccess_ttbr0_disable();
(*(k__53)).index = __rgu_val__63;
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
(*(k__53)).index = (0 as u32);
__gu_err__60 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__60 }) != 0))) || (({ let mut __gu_err__65: i32 = 0 as i32;
let mut __p__66: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__67: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__68: u32 = 0 as u32;
let mut __gu_val__69: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__65 = (0 as i32);
{
}
__p__66 = (((&raw mut (*(u__54)).fd)) as *mut u32);
might_fault();
if (!((access_ok(((__p__66) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__66 = ((__uaccess_mask_ptr(((__p__66) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__67 = __p__66;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_45((((&raw mut (__gu_val__69))) as *mut u64), ((__rgu_ptr__67) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__68 = ((__gu_val__69) as u32);
}
uaccess_ttbr0_disable();
(*(k__53)).fd = __rgu_val__68;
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
(*(k__53)).fd = (0 as u32);
__gu_err__65 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__65 }) != 0))) || (({ let mut __gu_err__70: i32 = 0 as i32;
let mut __p__71: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__72: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__73: u32 = 0 as u32;
let mut __gu_val__74: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__70 = (0 as i32);
{
}
__p__71 = (((&raw mut (*(u__54)).size)) as *mut u32);
might_fault();
if (!((access_ok(((__p__71) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__71 = ((__uaccess_mask_ptr(((__p__71) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__72 = __p__71;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_46((((&raw mut (__gu_val__74))) as *mut u64), ((__rgu_ptr__72) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__73 = ((__gu_val__74) as u32);
}
uaccess_ttbr0_disable();
(*(k__53)).size = __rgu_val__73;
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
(*(k__53)).size = (0 as u32);
__gu_err__70 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__70 }) != 0))) || (({ let mut __gu_err__75: i32 = 0 as i32;
let mut __p__76: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__77: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__78: u32 = 0 as u32;
let mut __gu_val__79: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__75 = (0 as i32);
{
}
__p__76 = (((&raw mut (*(u__54)).offset)) as *mut u32);
might_fault();
if (!((access_ok(((__p__76) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__76 = ((__uaccess_mask_ptr(((__p__76) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__77 = __p__76;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_47((((&raw mut (__gu_val__79))) as *mut u64), ((__rgu_ptr__77) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__78 = ((__gu_val__79) as u32);
}
uaccess_ttbr0_disable();
(*(k__53)).offset = __rgu_val__78;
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
(*(k__53)).offset = (0 as u32);
__gu_err__75 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__75 }) != 0))) || (({ let mut __gu_err__80: i32 = 0 as i32;
let mut __p__81: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__82: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__83: u32 = 0 as u32;
let mut __gu_val__84: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__80 = (0 as i32);
{
}
__p__81 = (((&raw mut (*(u__54)).pixelformat)) as *mut u32);
might_fault();
if (!((access_ok(((__p__81) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__81 = ((__uaccess_mask_ptr(((__p__81) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__82 = __p__81;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_48((((&raw mut (__gu_val__84))) as *mut u64), ((__rgu_ptr__82) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__83 = ((__gu_val__84) as u32);
}
uaccess_ttbr0_disable();
(*(k__53)).pixelformat = __rgu_val__83;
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
(*(k__53)).pixelformat = (0 as u32);
__gu_err__80 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__80 }) != 0))) || (({ let mut __gu_err__85: i32 = 0 as i32;
let mut __p__86: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__87: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__88: u32 = 0 as u32;
let mut __gu_val__89: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__85 = (0 as i32);
{
}
__p__86 = (((&raw mut (*(u__54)).flags)) as *mut u32);
might_fault();
if (!((access_ok(((__p__86) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__86 = ((__uaccess_mask_ptr(((__p__86) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__87 = __p__86;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_49((((&raw mut (__gu_val__89))) as *mut u64), ((__rgu_ptr__87) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__88 = ((__gu_val__89) as u32);
}
uaccess_ttbr0_disable();
(*(k__53)).flags = __rgu_val__88;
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
(*(k__53)).flags = (0 as u32);
__gu_err__85 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__85 }) != 0)) {
                                return ((14 as i32)).wrapping_neg();
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((5 as i32)))) { break '__kf_loop_3; }
                                    if ({ let mut __gu_err__90: i32 = 0 as i32;
let mut __p__91: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_ptr__92: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rgu_val__93: u32 = 0 as u32;
let mut __gu_val__94: u64 = 0 as u64;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__gu_err__90 = (0 as i32);
{
}
__p__91 = (((((((&raw mut (*(u__54)).reserved)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__91) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__91 = ((__uaccess_mask_ptr(((__p__91) as *const core::ffi::c_void))) as *mut u32);
__rgu_ptr__92 = __p__91;
(0 as i32);
{
}
uaccess_ttbr0_enable();
{
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_50((((&raw mut (__gu_val__94))) as *mut u64), ((__rgu_ptr__92) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
    __rgu_val__93 = ((__gu_val__94) as u32);
}
uaccess_ttbr0_disable();
(*((((&raw mut (*(k__53)).reserved)) as *mut u32)).wrapping_offset((i) as isize)) = __rgu_val__93;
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
(*((((&raw mut (*(k__53)).reserved)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
__gu_err__90 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__gu_err__90 }) != 0 {
                                        return ((14 as i32)).wrapping_neg();
                                    }
                                }
                            }
                            break '__kf_sw_1;
                        }
                    },
                    268439616 => '__kf_sw_1: {
                        {
                            if (_get_pkt_hdr_from_user(up, (((&raw mut (pkt_hdr))) as *mut cvp_hal_session_cmd_pkt))) != 0 {
                                {
                                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid syscall: %x, %x, %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(kp)).r#type, (pkt_hdr).size, (pkt_hdr).packet_type) };
                                            }
                                        }
                                    }
                                }
                                return ((14 as i32)).wrapping_neg();
                            }
                            rc = _copy_pkt_from_user(kp, up, (0 as u32), (((pkt_hdr).size) >> (((2 as i32)) as u32)));
                            break '__kf_sw_1;
                        }
                    },
                    268439621 => '__kf_sw_1: {
                        {
                            if (_get_fence_pkt_hdr_from_user(up, (((&raw mut (pkt_hdr))) as *mut cvp_hal_session_cmd_pkt))) != 0 {
                                {
                                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid syscall: %x, %x, %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(kp)).r#type, (pkt_hdr).size, (pkt_hdr).packet_type) };
                                            }
                                        }
                                    }
                                }
                                return ((14 as i32)).wrapping_neg();
                            }
                            {
                                if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016msm_cvp: %4s: system call cmd pkt: %d 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), (pkt_hdr).size, (pkt_hdr).packet_type) };
                                        }
                                    }
                                }
                            }
                            pkt_idx = get_pkt_index((((&raw mut (pkt_hdr))) as *mut cvp_hal_session_cmd_pkt));
                            if ((pkt_idx) < ((0 as i32))) {
                                {
                                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s incorrect packet %d, %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"convert_from_user\0".as_ptr()) as *const u8), (pkt_hdr).size, (pkt_hdr).packet_type) };
                                            }
                                        }
                                    }
                                }
                                return ((14 as i32)).wrapping_neg();
                            }
                            rc = _copy_fence_pkt_from_user(kp, up);
                            break '__kf_sw_1;
                        }
                    },
                    268439617 => '__kf_sw_1: {
                        break '__kf_sw_1;
                    },
                    268439620 => '__kf_sw_1: {
                        {
                            k__95 = (((&raw mut ((*(kp)).data).session_ctrl)) as *mut eva_kmd_session_control);
                            u__96 = (((&raw mut ((*(up)).data).session_ctrl)) as *mut eva_kmd_session_control);
                            rc = _get_session_ctrl_from_user(k__95, u__96);
                            break '__kf_sw_1;
                        }
                    },
                    268439619 => '__kf_sw_1: {
                        {
                            if (_copy_sysprop_from_user(kp, up)) != 0 {
                                {
                                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get sysprop from user\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                            }
                                        }
                                    }
                                }
                                return ((14 as i32)).wrapping_neg();
                            }
                            break '__kf_sw_1;
                        }
                    },
                    268439618 => '__kf_sw_1: {
                        {
                            if (_copy_sysprop_from_user(kp, up)) != 0 {
                                {
                                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to set sysprop from user\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                            }
                                        }
                                    }
                                }
                                return ((14 as i32)).wrapping_neg();
                            }
                            break '__kf_sw_1;
                        }
                    },
                    268439622 | 268439569 => '__kf_sw_1: {
                        break '__kf_sw_1;
                    },
                    268439623 => '__kf_sw_1: {
                        {
                            if (_copy_frameid_from_user(kp, up)) != 0 {
                                return ((14 as i32)).wrapping_neg();
                            }
                            break '__kf_sw_1;
                        }
                    },
                    _ => '__kf_sw_1: {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    { static mut _rs__97: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__97))) as *mut ratelimit_state), ((b"convert_from_user\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: unknown cmd type 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"convert_from_user\0".as_ptr()) as *const u8), (*(kp)).r#type) };
}
 };
                                }
                            }
                        }
                        rc = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    },
                }
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 452
unsafe extern "C" fn _put_user_session_info(mut k: *mut eva_kmd_session_info, mut u: *mut eva_kmd_session_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut __pu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val: u32 = 0 as u32;
    let mut __pu_val: u32 = 0 as u32;
    let mut __pu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__4: u32 = 0 as u32;
    let mut __pu_val__5: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if ({ let mut __pu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val: u32 = 0 as u32;
let mut __pu_val: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err = (0 as i32);
{
}
__p = (((&raw mut (*(u)).session_id)) as *mut u32);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr = __p;
__rpu_val = (*(k)).session_id;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val = __rpu_val;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_51(__pu_val, ((__rpu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
                        if ({ let mut __pu_err__1: i32 = 0 as i32;
let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__4: u32 = 0 as u32;
let mut __pu_val__5: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__1 = (0 as i32);
{
}
__p__2 = (((((((&raw mut (*(u)).reserved)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__3 = __p__2;
__rpu_val__4 = (*((((&raw mut (*(k)).reserved)) as *mut u32)).wrapping_offset((i) as isize));
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__5 = __rpu_val__4;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_52(__pu_val__5, ((__rpu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__1 }) != 0 {
                            return ((14 as i32)).wrapping_neg();
                        }
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 468
unsafe extern "C" fn convert_to_user(mut kp: *mut eva_kmd_arg, mut arg: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut size: i32 = 0 as i32;
    let mut up: *mut eva_kmd_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_arg);
    let mut pkt_hdr: cvp_hal_session_cmd_pkt = core::mem::zeroed::<cvp_hal_session_cmd_pkt>();
    let mut __pu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val: u32 = 0 as u32;
    let mut __pu_val: u32 = 0 as u32;
    let mut k: *mut eva_kmd_hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_packet);
    let mut u: *mut eva_kmd_hfi_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_hfi_packet);
    let mut hdr: *mut cvp_hfi_msg_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_msg_session_hdr);
    let mut __pu_err__1: i32 = 0 as i32;
    let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__4: u32 = 0 as u32;
    let mut __pu_val__5: u32 = 0 as u32;
    let mut k__6: *mut eva_kmd_session_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_session_info);
    let mut u__7: *mut eva_kmd_session_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_session_info);
    let mut k__8: *mut eva_kmd_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_buffer);
    let mut u__9: *mut eva_kmd_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_buffer);
    let mut __pu_err__10: i32 = 0 as i32;
    let mut __p__11: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__12: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__13: u32 = 0 as u32;
    let mut __pu_val__14: u32 = 0 as u32;
    let mut __pu_err__15: i32 = 0 as i32;
    let mut __p__16: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__17: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__18: u32 = 0 as u32;
    let mut __pu_val__19: u32 = 0 as u32;
    let mut __pu_err__20: i32 = 0 as i32;
    let mut __p__21: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__22: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__23: u32 = 0 as u32;
    let mut __pu_val__24: u32 = 0 as u32;
    let mut __pu_err__25: i32 = 0 as i32;
    let mut __p__26: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__27: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__28: u32 = 0 as u32;
    let mut __pu_val__29: u32 = 0 as u32;
    let mut __pu_err__30: i32 = 0 as i32;
    let mut __p__31: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__32: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__33: u32 = 0 as u32;
    let mut __pu_val__34: u32 = 0 as u32;
    let mut __pu_err__35: i32 = 0 as i32;
    let mut __p__36: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__37: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__38: u32 = 0 as u32;
    let mut __pu_val__39: u32 = 0 as u32;
    let mut __pu_err__40: i32 = 0 as i32;
    let mut __p__41: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__42: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__43: u32 = 0 as u32;
    let mut __pu_val__44: u32 = 0 as u32;
    let mut __pu_err__45: i32 = 0 as i32;
    let mut __p__46: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__47: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__48: u32 = 0 as u32;
    let mut __pu_val__49: u32 = 0 as u32;
    let mut k__50: *mut eva_kmd_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_buffer);
    let mut u__51: *mut eva_kmd_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_buffer);
    let mut __pu_err__52: i32 = 0 as i32;
    let mut __p__53: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__54: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__55: u32 = 0 as u32;
    let mut __pu_val__56: u32 = 0 as u32;
    let mut __pu_err__57: i32 = 0 as i32;
    let mut __p__58: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__59: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__60: u32 = 0 as u32;
    let mut __pu_val__61: u32 = 0 as u32;
    let mut __pu_err__62: i32 = 0 as i32;
    let mut __p__63: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__64: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__65: u32 = 0 as u32;
    let mut __pu_val__66: u32 = 0 as u32;
    let mut __pu_err__67: i32 = 0 as i32;
    let mut __p__68: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__69: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__70: u32 = 0 as u32;
    let mut __pu_val__71: u32 = 0 as u32;
    let mut __pu_err__72: i32 = 0 as i32;
    let mut __p__73: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__74: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__75: u32 = 0 as u32;
    let mut __pu_val__76: u32 = 0 as u32;
    let mut __pu_err__77: i32 = 0 as i32;
    let mut __p__78: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__79: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__80: u32 = 0 as u32;
    let mut __pu_val__81: u32 = 0 as u32;
    let mut __pu_err__82: i32 = 0 as i32;
    let mut __p__83: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__84: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__85: u32 = 0 as u32;
    let mut __pu_val__86: u32 = 0 as u32;
    let mut __pu_err__87: i32 = 0 as i32;
    let mut __p__88: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr__89: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val__90: u32 = 0 as u32;
    let mut __pu_val__91: u32 = 0 as u32;
    let mut k__92: *mut eva_kmd_session_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_session_control);
    let mut u__93: *mut eva_kmd_session_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_session_control);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                up = ((arg) as *mut eva_kmd_arg);
                if (((!(!(kp).is_null()))) || ((!(!(up).is_null())))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"convert_to_user\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if ({ let mut __pu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val: u32 = 0 as u32;
let mut __pu_val: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err = (0 as i32);
{
}
__p = (((&raw mut (*(up)).r#type)) as *mut u32);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr = __p;
__rpu_val = (*(kp)).r#type;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val = __rpu_val;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_53(__pu_val, ((__rpu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err }) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                match (((*(kp)).r#type) as i128) {
                    268439617 => '__kf_sw_1: {
                        {
                            k = (((&raw mut ((*(kp)).data).hfi_pkt)) as *mut eva_kmd_hfi_packet);
                            u = (((&raw mut ((*(up)).data).hfi_pkt)) as *mut eva_kmd_hfi_packet);
                            hdr = ((k) as *mut cvp_hfi_msg_session_hdr);
                            size = ((((get_msg_size(hdr)) >> (((2 as i32)) as u32))) as i32);
                            {
                                i = (0 as i32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < (size))) { break '__kf_loop_2; }
                                    if ({ let mut __pu_err__1: i32 = 0 as i32;
let mut __p__2: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__4: u32 = 0 as u32;
let mut __pu_val__5: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__1 = (0 as i32);
{
}
__p__2 = (((((((&raw mut (*(u)).pkt_data)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__2) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__2 = ((__uaccess_mask_ptr(((__p__2) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__3 = __p__2;
__rpu_val__4 = (*((((&raw mut (*(k)).pkt_data)) as *mut u32)).wrapping_offset((i) as isize));
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__5 = __rpu_val__4;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_54(__pu_val__5, ((__rpu_ptr__3) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__1 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__1 }) != 0 {
                                        return ((14 as i32)).wrapping_neg();
                                    }
                                }
                            }
                            break '__kf_sw_1;
                        }
                    },
                    268439553 => '__kf_sw_1: {
                        {
                            k__6 = (((&raw mut ((*(kp)).data).session)) as *mut eva_kmd_session_info);
                            u__7 = (((&raw mut ((*(up)).data).session)) as *mut eva_kmd_session_info);
                            if (_put_user_session_info(k__6, u__7)) != 0 {
                                {
                                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: fail to copy sess info to user\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                            }
                                        }
                                    }
                                }
                                return ((14 as i32)).wrapping_neg();
                            }
                            break '__kf_sw_1;
                        }
                    },
                    268439555 => '__kf_sw_1: {
                        {
                            k__8 = (((&raw mut ((*(kp)).data).regbuf)) as *mut eva_kmd_buffer);
                            u__9 = (((&raw mut ((*(up)).data).regbuf)) as *mut eva_kmd_buffer);
                            if ((((((((((((({ let mut __pu_err__10: i32 = 0 as i32;
let mut __p__11: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__12: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__13: u32 = 0 as u32;
let mut __pu_val__14: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__10 = (0 as i32);
{
}
__p__11 = (((&raw mut (*(u__9)).r#type)) as *mut u32);
might_fault();
if (!((access_ok(((__p__11) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__11 = ((__uaccess_mask_ptr(((__p__11) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__12 = __p__11;
__rpu_val__13 = (*(k__8)).r#type;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__14 = __rpu_val__13;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_55(__pu_val__14, ((__rpu_ptr__12) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__10 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__10 }) != 0) || (({ let mut __pu_err__15: i32 = 0 as i32;
let mut __p__16: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__17: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__18: u32 = 0 as u32;
let mut __pu_val__19: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__15 = (0 as i32);
{
}
__p__16 = (((&raw mut (*(u__9)).index)) as *mut u32);
might_fault();
if (!((access_ok(((__p__16) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__16 = ((__uaccess_mask_ptr(((__p__16) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__17 = __p__16;
__rpu_val__18 = (*(k__8)).index;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__19 = __rpu_val__18;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_56(__pu_val__19, ((__rpu_ptr__17) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__15 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__15 }) != 0))) || (({ let mut __pu_err__20: i32 = 0 as i32;
let mut __p__21: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__22: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__23: u32 = 0 as u32;
let mut __pu_val__24: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__20 = (0 as i32);
{
}
__p__21 = (((&raw mut (*(u__9)).fd)) as *mut u32);
might_fault();
if (!((access_ok(((__p__21) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__21 = ((__uaccess_mask_ptr(((__p__21) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__22 = __p__21;
__rpu_val__23 = (*(k__8)).fd;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__24 = __rpu_val__23;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_57(__pu_val__24, ((__rpu_ptr__22) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__20 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__20 }) != 0))) || (({ let mut __pu_err__25: i32 = 0 as i32;
let mut __p__26: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__27: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__28: u32 = 0 as u32;
let mut __pu_val__29: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__25 = (0 as i32);
{
}
__p__26 = (((&raw mut (*(u__9)).size)) as *mut u32);
might_fault();
if (!((access_ok(((__p__26) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__26 = ((__uaccess_mask_ptr(((__p__26) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__27 = __p__26;
__rpu_val__28 = (*(k__8)).size;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__29 = __rpu_val__28;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_58(__pu_val__29, ((__rpu_ptr__27) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__25 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__25 }) != 0))) || (({ let mut __pu_err__30: i32 = 0 as i32;
let mut __p__31: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__32: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__33: u32 = 0 as u32;
let mut __pu_val__34: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__30 = (0 as i32);
{
}
__p__31 = (((&raw mut (*(u__9)).offset)) as *mut u32);
might_fault();
if (!((access_ok(((__p__31) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__31 = ((__uaccess_mask_ptr(((__p__31) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__32 = __p__31;
__rpu_val__33 = (*(k__8)).offset;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__34 = __rpu_val__33;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_59(__pu_val__34, ((__rpu_ptr__32) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__30 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__30 }) != 0))) || (({ let mut __pu_err__35: i32 = 0 as i32;
let mut __p__36: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__37: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__38: u32 = 0 as u32;
let mut __pu_val__39: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__35 = (0 as i32);
{
}
__p__36 = (((&raw mut (*(u__9)).pixelformat)) as *mut u32);
might_fault();
if (!((access_ok(((__p__36) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__36 = ((__uaccess_mask_ptr(((__p__36) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__37 = __p__36;
__rpu_val__38 = (*(k__8)).pixelformat;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__39 = __rpu_val__38;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_60(__pu_val__39, ((__rpu_ptr__37) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__35 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__35 }) != 0))) || (({ let mut __pu_err__40: i32 = 0 as i32;
let mut __p__41: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__42: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__43: u32 = 0 as u32;
let mut __pu_val__44: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__40 = (0 as i32);
{
}
__p__41 = (((&raw mut (*(u__9)).flags)) as *mut u32);
might_fault();
if (!((access_ok(((__p__41) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__41 = ((__uaccess_mask_ptr(((__p__41) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__42 = __p__41;
__rpu_val__43 = (*(k__8)).flags;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__44 = __rpu_val__43;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_61(__pu_val__44, ((__rpu_ptr__42) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__40 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__40 }) != 0)) {
                                return ((14 as i32)).wrapping_neg();
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((5 as i32)))) { break '__kf_loop_3; }
                                    if ({ let mut __pu_err__45: i32 = 0 as i32;
let mut __p__46: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__47: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__48: u32 = 0 as u32;
let mut __pu_val__49: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__45 = (0 as i32);
{
}
__p__46 = (((((((&raw mut (*(u__9)).reserved)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__46) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__46 = ((__uaccess_mask_ptr(((__p__46) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__47 = __p__46;
__rpu_val__48 = (*((((&raw mut (*(k__8)).reserved)) as *mut u32)).wrapping_offset((i) as isize));
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__49 = __rpu_val__48;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_62(__pu_val__49, ((__rpu_ptr__47) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__45 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__45 }) != 0 {
                                        return ((14 as i32)).wrapping_neg();
                                    }
                                }
                            }
                            break '__kf_sw_1;
                        }
                    },
                    268439556 => '__kf_sw_1: {
                        {
                            k__50 = (((&raw mut ((*(kp)).data).unregbuf)) as *mut eva_kmd_buffer);
                            u__51 = (((&raw mut ((*(up)).data).unregbuf)) as *mut eva_kmd_buffer);
                            if ((((((((((((({ let mut __pu_err__52: i32 = 0 as i32;
let mut __p__53: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__54: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__55: u32 = 0 as u32;
let mut __pu_val__56: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__52 = (0 as i32);
{
}
__p__53 = (((&raw mut (*(u__51)).r#type)) as *mut u32);
might_fault();
if (!((access_ok(((__p__53) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__53 = ((__uaccess_mask_ptr(((__p__53) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__54 = __p__53;
__rpu_val__55 = (*(k__50)).r#type;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__56 = __rpu_val__55;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_63(__pu_val__56, ((__rpu_ptr__54) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__52 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__52 }) != 0) || (({ let mut __pu_err__57: i32 = 0 as i32;
let mut __p__58: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__59: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__60: u32 = 0 as u32;
let mut __pu_val__61: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__57 = (0 as i32);
{
}
__p__58 = (((&raw mut (*(u__51)).index)) as *mut u32);
might_fault();
if (!((access_ok(((__p__58) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__58 = ((__uaccess_mask_ptr(((__p__58) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__59 = __p__58;
__rpu_val__60 = (*(k__50)).index;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__61 = __rpu_val__60;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_64(__pu_val__61, ((__rpu_ptr__59) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__57 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__57 }) != 0))) || (({ let mut __pu_err__62: i32 = 0 as i32;
let mut __p__63: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__64: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__65: u32 = 0 as u32;
let mut __pu_val__66: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__62 = (0 as i32);
{
}
__p__63 = (((&raw mut (*(u__51)).fd)) as *mut u32);
might_fault();
if (!((access_ok(((__p__63) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__63 = ((__uaccess_mask_ptr(((__p__63) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__64 = __p__63;
__rpu_val__65 = (*(k__50)).fd;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__66 = __rpu_val__65;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_65(__pu_val__66, ((__rpu_ptr__64) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__62 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__62 }) != 0))) || (({ let mut __pu_err__67: i32 = 0 as i32;
let mut __p__68: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__69: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__70: u32 = 0 as u32;
let mut __pu_val__71: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__67 = (0 as i32);
{
}
__p__68 = (((&raw mut (*(u__51)).size)) as *mut u32);
might_fault();
if (!((access_ok(((__p__68) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__68 = ((__uaccess_mask_ptr(((__p__68) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__69 = __p__68;
__rpu_val__70 = (*(k__50)).size;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__71 = __rpu_val__70;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_66(__pu_val__71, ((__rpu_ptr__69) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__67 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__67 }) != 0))) || (({ let mut __pu_err__72: i32 = 0 as i32;
let mut __p__73: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__74: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__75: u32 = 0 as u32;
let mut __pu_val__76: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__72 = (0 as i32);
{
}
__p__73 = (((&raw mut (*(u__51)).offset)) as *mut u32);
might_fault();
if (!((access_ok(((__p__73) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__73 = ((__uaccess_mask_ptr(((__p__73) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__74 = __p__73;
__rpu_val__75 = (*(k__50)).offset;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__76 = __rpu_val__75;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_67(__pu_val__76, ((__rpu_ptr__74) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__72 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__72 }) != 0))) || (({ let mut __pu_err__77: i32 = 0 as i32;
let mut __p__78: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__79: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__80: u32 = 0 as u32;
let mut __pu_val__81: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__77 = (0 as i32);
{
}
__p__78 = (((&raw mut (*(u__51)).pixelformat)) as *mut u32);
might_fault();
if (!((access_ok(((__p__78) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__78 = ((__uaccess_mask_ptr(((__p__78) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__79 = __p__78;
__rpu_val__80 = (*(k__50)).pixelformat;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__81 = __rpu_val__80;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_68(__pu_val__81, ((__rpu_ptr__79) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__77 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__77 }) != 0))) || (({ let mut __pu_err__82: i32 = 0 as i32;
let mut __p__83: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__84: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__85: u32 = 0 as u32;
let mut __pu_val__86: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__82 = (0 as i32);
{
}
__p__83 = (((&raw mut (*(u__51)).flags)) as *mut u32);
might_fault();
if (!((access_ok(((__p__83) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__83 = ((__uaccess_mask_ptr(((__p__83) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__84 = __p__83;
__rpu_val__85 = (*(k__50)).flags;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__86 = __rpu_val__85;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_69(__pu_val__86, ((__rpu_ptr__84) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__82 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__82 }) != 0)) {
                                return ((14 as i32)).wrapping_neg();
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((5 as i32)))) { break '__kf_loop_4; }
                                    if ({ let mut __pu_err__87: i32 = 0 as i32;
let mut __p__88: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr__89: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val__90: u32 = 0 as u32;
let mut __pu_val__91: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err__87 = (0 as i32);
{
}
__p__88 = (((((((&raw mut (*(u__51)).reserved)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
might_fault();
if (!((access_ok(((__p__88) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p__88 = ((__uaccess_mask_ptr(((__p__88) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr__89 = __p__88;
__rpu_val__90 = (*((((&raw mut (*(k__50)).reserved)) as *mut u32)).wrapping_offset((i) as isize));
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val__91 = __rpu_val__90;
    {
        match __kabi_asm_goto_msm_eva_msm_cvp_ioctl_70(__pu_val__91, ((__rpu_ptr__89) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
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
__pu_err__87 = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err__87 }) != 0 {
                                        return ((14 as i32)).wrapping_neg();
                                    }
                                }
                            }
                            break '__kf_sw_1;
                        }
                    },
                    268439616 => '__kf_sw_1: {
                        {
                            if (_get_pkt_hdr_from_user(up, (((&raw mut (pkt_hdr))) as *mut cvp_hal_session_cmd_pkt))) != 0 {
                                return ((14 as i32)).wrapping_neg();
                            }
                            {
                                if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016msm_cvp: %4s: Send user cmd pkt: %d %d\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), (pkt_hdr).size, (pkt_hdr).packet_type) };
                                        }
                                    }
                                }
                            }
                            rc = _copy_pkt_to_user(kp, up, (((pkt_hdr).size) >> (((2 as i32)) as u32)));
                            break '__kf_sw_1;
                        }
                    },
                    268439621 => '__kf_sw_1: {
                        {
                            if (_get_fence_pkt_hdr_from_user(up, (((&raw mut (pkt_hdr))) as *mut cvp_hal_session_cmd_pkt))) != 0 {
                                return ((14 as i32)).wrapping_neg();
                            }
                            {
                                if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016msm_cvp: %4s: Send user cmd pkt: %d %d\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), (pkt_hdr).size, (pkt_hdr).packet_type) };
                                        }
                                    }
                                }
                            }
                            rc = _copy_fence_pkt_to_user(kp, up);
                            break '__kf_sw_1;
                        }
                    },
                    268439620 => '__kf_sw_1: {
                        {
                            k__92 = (((&raw mut ((*(kp)).data).session_ctrl)) as *mut eva_kmd_session_control);
                            u__93 = (((&raw mut ((*(up)).data).session_ctrl)) as *mut eva_kmd_session_control);
                            rc = _copy_session_ctrl_to_user(k__92, u__93);
                            break '__kf_sw_1;
                        }
                    },
                    268439619 => '__kf_sw_1: {
                        {
                            if (_copy_sysprop_to_user(kp, up)) != 0 {
                                {
                                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                                            {
                                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Fail to copy sysprop to user\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                            }
                                        }
                                    }
                                }
                                return ((14 as i32)).wrapping_neg();
                            }
                            break '__kf_sw_1;
                        }
                    },
                    268439622 | 268439623 | 268439618 | 268439569 => '__kf_sw_1: {
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: unknown cmd type 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"convert_to_user\0".as_ptr()) as *const u8), (*(kp)).r#type) };
                                    }
                                }
                            }
                        }
                        rc = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    },
                }
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 603
unsafe extern "C" fn cvp_ioctl(mut inst: *mut msm_cvp_inst, mut cmd: u32, mut arg: u64) -> i64 {
    let mut rc: i32 = 0 as i32;
    let mut karg: *mut eva_kmd_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_arg);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_ioctl\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    karg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut eva_kmd_arg);
    if (!(!(karg).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    if (convert_from_user(karg, arg, inst)) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cvp_ioctl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: failed to get from user cmd %x\n\0".as_ptr()) as *const u8), get_debug_level_str((1 as i32)), ((b"cvp_ioctl\0".as_ptr()) as *const u8), (*(karg)).r#type) };
}
 };
                }
            }
        }
        kfree(((karg) as *const core::ffi::c_void));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    rc = msm_cvp_private(((inst) as *mut core::ffi::c_void), cmd, karg);
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed cmd type %x %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_ioctl\0".as_ptr()) as *const u8), (*(karg)).r#type, rc) };
                    }
                }
            }
        }
        kfree(((karg) as *const core::ffi::c_void));
        return ((rc) as i64);
    }
    if (convert_to_user(karg, arg)) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed to copy to user cmd %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_ioctl\0".as_ptr()) as *const u8), (*(karg)).r#type) };
                    }
                }
            }
        }
        kfree(((karg) as *const core::ffi::c_void));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    kfree(((karg) as *const core::ffi::c_void));
    return ((rc) as i64);
}

// source line 644
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_unblocked_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    if (((!(!(filp).is_null()))) || ((!(!((*(filp)).private_data).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_unblocked_ioctl\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    inst = (((*(filp)).private_data) as *mut msm_cvp_inst);
    return cvp_ioctl(inst, cmd, arg);
}

// source line 658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_compat_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    if (((!(!(filp).is_null()))) || ((!(!((*(filp)).private_data).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_compat_ioctl\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    inst = (((*(filp)).private_data) as *mut msm_cvp_inst);
    return cvp_ioctl(inst, cmd, ((compat_ptr(((arg) as u32))) as u64));
}

