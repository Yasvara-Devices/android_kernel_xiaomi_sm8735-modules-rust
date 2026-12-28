// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_wlan_stats
// Source: qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_stats.c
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
    pub static mut DATARMNET24d235c444: [u64; 23] = [0 as u64; 23];
    pub static __param_arr_rmnet_wlan_stat: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((23 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET24d235c444))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_rmnet_wlan_stat: [u8; 16] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 119u8, 108u8, 97u8, 110u8, 95u8, 115u8, 116u8, 97u8, 116u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_wlan_stat: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_rmnet_wlan_stat))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_rmnet_wlan_stat))) as *const kparam_array);
__init } };
    pub static mut DATARMNET9f5801b25f: [u64; 46] = [0 as u64; 46];
    pub static __param_arr_rmnet_wlan_forward_stat: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((46 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET9f5801b25f))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_rmnet_wlan_forward_stat: [u8; 24] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 119u8, 108u8, 97u8, 110u8, 95u8, 102u8, 111u8, 114u8, 119u8, 97u8, 114u8, 100u8, 95u8, 115u8, 116u8, 97u8, 116u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_wlan_forward_stat: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_rmnet_wlan_forward_stat))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_rmnet_wlan_forward_stat))) as *const kparam_array);
__init } };
}
use __globals::DATARMNET24d235c444;
use __globals::__param_arr_rmnet_wlan_stat;
use __globals::__param_str_rmnet_wlan_stat;
use __globals::__param_rmnet_wlan_stat;
use __globals::DATARMNET9f5801b25f;
use __globals::__param_arr_rmnet_wlan_forward_stat;
use __globals::__param_str_rmnet_wlan_forward_stat;
use __globals::__param_rmnet_wlan_forward_stat;

// source line 14
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET5ca94dbc3c(mut DATARMNET248f120dd5: u32) {
    if ((DATARMNET248f120dd5) < ((((23 as i32)) as u32))) {
        { let __lp = ((((((&raw mut (DATARMNET24d235c444))) as *mut u64)).wrapping_offset((DATARMNET248f120dd5) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
    }
}

// source line 16
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET17f6bc1be5(mut DATARMNET248f120dd5: u32) {
    if ((DATARMNET248f120dd5) < ((((46 as i32)) as u32))) {
        { let __lp = ((((((&raw mut (DATARMNET9f5801b25f))) as *mut u64)).wrapping_offset((DATARMNET248f120dd5) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
    }
}

