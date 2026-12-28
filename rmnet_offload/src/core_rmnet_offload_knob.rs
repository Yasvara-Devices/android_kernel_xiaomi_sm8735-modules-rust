// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_offload_knob
// Source: qcom/opensource/datarmnet-ext/offload/rmnet_offload_knob.c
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
    pub static mut rmnet_offload_knobs: [__rmnet_offload_knob; 3] = unsafe { { let mut __init: [__rmnet_offload_knob; 3] = core::mem::zeroed();
__init[0].knob_val = (((65000 as i32)) as u64);
__init[0].knob_min = (0 as u64);
__init[0].knob_max = (((65000 as i32)) as u64);
__init[0].knob_cb = (Option::<unsafe extern "C" fn(u64, u64) -> i32>::None);
__init[0].knob_ops.set = Some(__RMNET_OFFLOAD_KNOB_TCP_BYTE_LIMIT);
__init[0].knob_ops.get = Some(param_get_ullong);
__init[1].knob_val = (((65000 as i32)) as u64);
__init[1].knob_min = (0 as u64);
__init[1].knob_max = (((65000 as i32)) as u64);
__init[1].knob_cb = (Option::<unsafe extern "C" fn(u64, u64) -> i32>::None);
__init[1].knob_ops.set = Some(__RMNET_OFFLOAD_KNOB_UDP_BYTE_LIMIT);
__init[1].knob_ops.get = Some(param_get_ullong);
__init[2].knob_val = (0 as u64);
__init[2].knob_min = (0 as u64);
__init[2].knob_max = (((3 as i32)) as u64);
__init[2].knob_cb = Some(rmnet_offload_engine_mode_change);
__init[2].knob_ops.set = Some(__RMNET_OFFLOAD_KNOB_ENGINE_MODE);
__init[2].knob_ops.get = Some(param_get_ullong);
__init } };
    pub static __param_str_rmnet_offload_knob0: [u8; 20] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 111u8, 102u8, 102u8, 108u8, 111u8, 97u8, 100u8, 95u8, 107u8, 110u8, 111u8, 98u8, 48u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_offload_knob0: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_offload_knob0))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((((&raw mut ((*((((&raw mut (rmnet_offload_knobs))) as *mut __rmnet_offload_knob)).wrapping_offset(((0 as i32)) as isize))).knob_ops)) as *mut kernel_param_ops)) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut ((*((((&raw mut (rmnet_offload_knobs))) as *mut __rmnet_offload_knob)).wrapping_offset(((0 as i32)) as isize))).knob_val)) as *mut u64)) as *mut core::ffi::c_void));
__init } };
    pub static __param_str_rmnet_offload_knob1: [u8; 20] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 111u8, 102u8, 102u8, 108u8, 111u8, 97u8, 100u8, 95u8, 107u8, 110u8, 111u8, 98u8, 49u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_offload_knob1: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_offload_knob1))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((((&raw mut ((*((((&raw mut (rmnet_offload_knobs))) as *mut __rmnet_offload_knob)).wrapping_offset(((1 as i32)) as isize))).knob_ops)) as *mut kernel_param_ops)) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut ((*((((&raw mut (rmnet_offload_knobs))) as *mut __rmnet_offload_knob)).wrapping_offset(((1 as i32)) as isize))).knob_val)) as *mut u64)) as *mut core::ffi::c_void));
__init } };
    pub static __param_str_rmnet_offload_knob2: [u8; 20] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 111u8, 102u8, 102u8, 108u8, 111u8, 97u8, 100u8, 95u8, 107u8, 110u8, 111u8, 98u8, 50u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_offload_knob2: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_offload_knob2))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((((&raw mut ((*((((&raw mut (rmnet_offload_knobs))) as *mut __rmnet_offload_knob)).wrapping_offset(((2 as i32)) as isize))).knob_ops)) as *mut kernel_param_ops)) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut ((*((((&raw mut (rmnet_offload_knobs))) as *mut __rmnet_offload_knob)).wrapping_offset(((2 as i32)) as isize))).knob_val)) as *mut u64)) as *mut core::ffi::c_void));
__init } };
}
use __globals::rmnet_offload_knobs;
use __globals::__param_str_rmnet_offload_knob0;
use __globals::__param_rmnet_offload_knob0;
use __globals::__param_str_rmnet_offload_knob1;
use __globals::__param_rmnet_offload_knob1;
use __globals::__param_str_rmnet_offload_knob2;
use __globals::__param_rmnet_offload_knob2;

// source line 87
unsafe extern "C" fn __RMNET_OFFLOAD_KNOB_TCP_BYTE_LIMIT(mut val: *const u8, mut kp: *const kernel_param) -> i32 {
    return __rmnet_offload_knob_set(val, kp, (0 as u32));
}

// source line 88
unsafe extern "C" fn __RMNET_OFFLOAD_KNOB_UDP_BYTE_LIMIT(mut val: *const u8, mut kp: *const kernel_param) -> i32 {
    return __rmnet_offload_knob_set(val, kp, (((1 as i32)) as u32));
}

// source line 89
unsafe extern "C" fn __RMNET_OFFLOAD_KNOB_ENGINE_MODE(mut val: *const u8, mut kp: *const kernel_param) -> i32 {
    return __rmnet_offload_knob_set(val, kp, (((2 as i32)) as u32));
}

// source line 116
unsafe extern "C" fn __rmnet_offload_knob_set(mut val: *const u8, mut kp: *const kernel_param, mut knob: u32) -> i32 {
    let mut knob_def: *mut __rmnet_offload_knob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __rmnet_offload_knob);
    let mut new_val: u64 = 0 as u64;
    let mut old_val: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    if ((knob) >= ((((3 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = kstrtoull(val, (0 as u32), (((&raw mut (new_val))) as *mut u64));
    if ((rc) < ((0 as i32))) {
        return rc;
    }
    knob_def = (((((((&raw mut (rmnet_offload_knobs))) as *mut __rmnet_offload_knob)).wrapping_offset((knob) as isize))) as *mut __rmnet_offload_knob);
    if ((((new_val) < ((*(knob_def)).knob_min))) || (((new_val) > ((*(knob_def)).knob_max)))) {
        return ((34 as i32)).wrapping_neg();
    }
    rmnet_offload_lock();
    old_val = (*(((kernel_param::__fld_get_arg(((kp) as *const kernel_param))) as *mut u64)));
    if ((new_val) == (old_val)) {
        rmnet_offload_unlock();
        return (0 as i32);
    }
    if ((*(knob_def)).knob_cb).is_some() {
        rc = (((*(knob_def)).knob_cb).unwrap_unchecked())(old_val, new_val);
        if ((rc) < ((0 as i32))) {
            rmnet_offload_unlock();
            return rc;
        }
    }
    (*(((kernel_param::__fld_get_arg(((kp) as *const kernel_param))) as *mut u64))) = new_val;
    rmnet_offload_unlock();
    return (0 as i32);
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_knob_get(mut knob: u32) -> u64 {
    let mut knob_def: *mut __rmnet_offload_knob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __rmnet_offload_knob);
    if ((knob) >= ((((3 as i32)) as u32))) {
        return (((!((0 as i32)))) as u64);
    }
    knob_def = (((((((&raw mut (rmnet_offload_knobs))) as *mut __rmnet_offload_knob)).wrapping_offset((knob) as isize))) as *mut __rmnet_offload_knob);
    return (*(knob_def)).knob_val;
}

