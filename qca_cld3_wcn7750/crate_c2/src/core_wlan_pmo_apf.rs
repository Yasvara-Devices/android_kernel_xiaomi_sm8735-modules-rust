// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_apf
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_apf.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_get_apf_instruction_size(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut apf: bool = ((0 as i32)) != 0;
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            apf = pmo_intersect_apf(psoc_ctx);
        }
    }
    return (if (((apf) as i32)) != 0 { (0 as u32) } else { (4294967295 as u32) });
}

