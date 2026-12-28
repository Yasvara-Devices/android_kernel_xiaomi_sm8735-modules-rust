// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_offload_stats
// Source: qcom/opensource/datarmnet-ext/offload/rmnet_offload_stats.c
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
    pub static mut rmnet_offload_stats: [u64; 28] = [0 as u64; 28];
    pub static __param_arr_rmnet_offload_stat: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((28 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (rmnet_offload_stats))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_rmnet_offload_stat: [u8; 19] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 111u8, 102u8, 102u8, 108u8, 111u8, 97u8, 100u8, 95u8, 115u8, 116u8, 97u8, 116u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_offload_stat: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_rmnet_offload_stat))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_rmnet_offload_stat))) as *const kparam_array);
__init } };
}
use __globals::rmnet_offload_stats;
use __globals::__param_arr_rmnet_offload_stat;
use __globals::__param_str_rmnet_offload_stat;
use __globals::__param_rmnet_offload_stat;

// source line 15
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __rmnet_offload_stats_update(mut stat: u32, mut inc: u64) {
    if ((stat) < ((((28 as i32)) as u32))) {
        { let __lp = ((((((&raw mut (rmnet_offload_stats))) as *mut u64)).wrapping_offset((stat) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(inc); *__lp = __nv; __nv };
    }
}

// source line 21
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_stats_update(mut stat: u32) {
    __rmnet_offload_stats_update(stat, (((1 as i32)) as u64));
}

