// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_mem_main
// Source: qcom/opensource/datarmnet-ext/mem/rmnet_mem_main.c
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
    pub static mut rmnet_mem_lock: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut rmnet_mem_debug: u32 = 0 as u32;
    pub static __param_str_rmnet_mem_debug: [u8; 16] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 109u8, 101u8, 109u8, 95u8, 100u8, 101u8, 98u8, 117u8, 103u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_mem_debug: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_rmnet_mem_debug))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (rmnet_mem_debug))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut rmnet_mem_pool_check_boundary: u32 = (((5 as i32)) as u32);
    pub static __param_str_rmnet_mem_pool_check_boundary: [u8; 30] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 109u8, 101u8, 109u8, 95u8, 112u8, 111u8, 111u8, 108u8, 95u8, 99u8, 104u8, 101u8, 99u8, 107u8, 95u8, 98u8, 111u8, 117u8, 110u8, 100u8, 97u8, 114u8, 121u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_mem_pool_check_boundary: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_rmnet_mem_pool_check_boundary))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (rmnet_mem_pool_check_boundary))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut rmnet_mem_id_gaveup: [i32; 4] = [0 as i32; 4];
    pub static __param_arr_rmnet_mem_id_gaveup: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (rmnet_mem_id_gaveup))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_rmnet_mem_id_gaveup: [u8; 20] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 109u8, 101u8, 109u8, 95u8, 105u8, 100u8, 95u8, 103u8, 97u8, 118u8, 101u8, 117u8, 112u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_mem_id_gaveup: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_mem_id_gaveup))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((292 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_rmnet_mem_id_gaveup))) as *const kparam_array));
__init } };
    #[unsafe(no_mangle)]
    pub static mut max_pool_size: [i32; 4] = unsafe { { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (0 as i32);
__init[1] = (0 as i32);
__init[2] = (224 as i32);
__init[3] = (675 as i32);
__init } };
    pub static __param_arr_max_pool_size: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (max_pool_size))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_max_pool_size: [u8; 14] = [109u8, 97u8, 120u8, 95u8, 112u8, 111u8, 111u8, 108u8, 95u8, 115u8, 105u8, 122u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_max_pool_size: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_max_pool_size))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_max_pool_size))) as *const kparam_array));
__init } };
    #[unsafe(no_mangle)]
    pub static mut static_pool_size: [i32; 4] = [0 as i32; 4];
    pub static __param_arr_static_pool_size: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (static_pool_size))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_static_pool_size: [u8; 17] = [115u8, 116u8, 97u8, 116u8, 105u8, 99u8, 95u8, 112u8, 111u8, 111u8, 108u8, 95u8, 115u8, 105u8, 122u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_static_pool_size: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_static_pool_size))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((292 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_static_pool_size))) as *const kparam_array));
__init } };
    #[unsafe(no_mangle)]
    pub static mut pool_unbound_feature: [i32; 4] = unsafe { { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (0 as i32);
__init[1] = (0 as i32);
__init[2] = (1 as i32);
__init[3] = (1 as i32);
__init } };
    pub static __param_arr_pool_unbound_feature: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (pool_unbound_feature))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_pool_unbound_feature: [u8; 21] = [112u8, 111u8, 111u8, 108u8, 95u8, 117u8, 110u8, 98u8, 111u8, 117u8, 110u8, 100u8, 95u8, 102u8, 101u8, 97u8, 116u8, 117u8, 114u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_pool_unbound_feature: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_pool_unbound_feature))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_pool_unbound_feature))) as *const kparam_array));
__init } };
    #[unsafe(no_mangle)]
    pub static mut rmnet_mem_order_requests: [i32; 4] = [0 as i32; 4];
    pub static __param_arr_rmnet_mem_order_requests: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (rmnet_mem_order_requests))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_rmnet_mem_order_requests: [u8; 25] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 109u8, 101u8, 109u8, 95u8, 111u8, 114u8, 100u8, 101u8, 114u8, 95u8, 114u8, 101u8, 113u8, 117u8, 101u8, 115u8, 116u8, 115u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_mem_order_requests: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_mem_order_requests))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((292 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_rmnet_mem_order_requests))) as *const kparam_array));
__init } };
    #[unsafe(no_mangle)]
    pub static mut rmnet_mem_id_req: [i32; 4] = [0 as i32; 4];
    pub static __param_arr_rmnet_mem_id_req: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (rmnet_mem_id_req))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_rmnet_mem_id_req: [u8; 17] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 109u8, 101u8, 109u8, 95u8, 105u8, 100u8, 95u8, 114u8, 101u8, 113u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_mem_id_req: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_mem_id_req))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((292 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_rmnet_mem_id_req))) as *const kparam_array));
__init } };
    #[unsafe(no_mangle)]
    pub static mut rmnet_mem_id_recycled: [i32; 4] = [0 as i32; 4];
    pub static __param_arr_rmnet_mem_id_recycled: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (rmnet_mem_id_recycled))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_rmnet_mem_id_recycled: [u8; 22] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 109u8, 101u8, 109u8, 95u8, 105u8, 100u8, 95u8, 114u8, 101u8, 99u8, 121u8, 99u8, 108u8, 101u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_mem_id_recycled: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_mem_id_recycled))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((292 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_rmnet_mem_id_recycled))) as *const kparam_array));
__init } };
    #[unsafe(no_mangle)]
    pub static mut rmnet_mem_stats: [i32; 5] = [0 as i32; 5];
    pub static __param_arr_rmnet_mem_stats: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((5 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (rmnet_mem_stats))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_rmnet_mem_stats: [u8; 16] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 109u8, 101u8, 109u8, 95u8, 115u8, 116u8, 97u8, 116u8, 115u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_mem_stats: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_mem_stats))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((292 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_rmnet_mem_stats))) as *const kparam_array));
__init } };
    #[unsafe(no_mangle)]
    pub static mut rmnet_mem_err: [i32; 4] = [0 as i32; 4];
    pub static __param_arr_rmnet_mem_err: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (rmnet_mem_err))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_rmnet_mem_err: [u8; 14] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 109u8, 101u8, 109u8, 95u8, 101u8, 114u8, 114u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_mem_err: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_mem_err))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((292 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_rmnet_mem_err))) as *const kparam_array));
__init } };
    #[unsafe(no_mangle)]
    pub static mut rmnet_mem_pb_ind_max: [u32; 4] = [0 as u32; 4];
    pub static __param_arr_rmnet_mem_pb_ind_max: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (rmnet_mem_pb_ind_max))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_rmnet_mem_pb_ind_max: [u8; 21] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 109u8, 101u8, 109u8, 95u8, 112u8, 98u8, 95u8, 105u8, 110u8, 100u8, 95u8, 109u8, 97u8, 120u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_mem_pb_ind_max: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_mem_pb_ind_max))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_rmnet_mem_pb_ind_max))) as *const kparam_array));
__init } };
    #[unsafe(no_mangle)]
    pub static mut target_pool_size: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (((190 as i32)) as u32);
__init[3] = (((600 as i32)) as u32);
__init } };
    pub static __param_arr_target_pool_size: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (target_pool_size))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_target_pool_size: [u8; 17] = [116u8, 97u8, 114u8, 103u8, 101u8, 116u8, 95u8, 112u8, 111u8, 111u8, 108u8, 95u8, 115u8, 105u8, 122u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_target_pool_size: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_target_pool_size))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((292 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_target_pool_size))) as *const kparam_array));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut rmnet_lowmem_target_enabled: i32 = (0 as i32);
    pub static __param_str_rmnet_lowmem_target_enabled: [u8; 28] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 108u8, 111u8, 119u8, 109u8, 101u8, 109u8, 95u8, 116u8, 97u8, 114u8, 103u8, 101u8, 116u8, 95u8, 101u8, 110u8, 97u8, 98u8, 108u8, 101u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_lowmem_target_enabled: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_rmnet_lowmem_target_enabled))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (rmnet_lowmem_target_enabled))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static mut verinfo: [*mut u8; 1] = unsafe { { let mut __init: [*mut u8; 1] = core::mem::zeroed();
__init[0] = ((b"2003bae3\0".as_ptr()) as *mut u8);
__init } };
    pub static __param_arr_verinfo: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((1 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_charp))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (verinfo))) as *mut *mut u8)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_verinfo: [u8; 8] = [118u8, 101u8, 114u8, 105u8, 110u8, 102u8, 111u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_verinfo: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_verinfo))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((292 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_verinfo))) as *const kparam_array));
__init } };
    #[unsafe(no_mangle)]
    pub static mut mem_wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    #[unsafe(no_mangle)]
    pub static mut pool_adjust_work: delayed_work = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut pb_ind_pending: i32 = 0 as i32;
    #[unsafe(no_mangle)]
    pub static mut rmnet_max_static_pool_size: u32 = (((700 as i32)) as u32);
    #[unsafe(no_mangle)]
    pub static mut pb_timer: hrtimer = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut rmnet_mem_pool: [list_head; 4] = [unsafe { core::mem::zeroed() }; 4];
    #[unsafe(no_mangle)]
    pub static mut rmnet_mem_notifier: rmnet_mem_notif_s = unsafe { { let mut __init: rmnet_mem_notif_s = core::mem::zeroed();
__init.chain.head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
__init.lock.rlock.raw_lock.val.counter = (0 as i32);
__init } };
}
pub use __globals::rmnet_mem_lock;
pub use __globals::rmnet_mem_debug;
use __globals::__param_str_rmnet_mem_debug;
use __globals::__param_rmnet_mem_debug;
pub use __globals::rmnet_mem_pool_check_boundary;
use __globals::__param_str_rmnet_mem_pool_check_boundary;
use __globals::__param_rmnet_mem_pool_check_boundary;
pub use __globals::rmnet_mem_id_gaveup;
use __globals::__param_arr_rmnet_mem_id_gaveup;
use __globals::__param_str_rmnet_mem_id_gaveup;
use __globals::__param_rmnet_mem_id_gaveup;
pub use __globals::max_pool_size;
use __globals::__param_arr_max_pool_size;
use __globals::__param_str_max_pool_size;
use __globals::__param_max_pool_size;
pub use __globals::static_pool_size;
use __globals::__param_arr_static_pool_size;
use __globals::__param_str_static_pool_size;
use __globals::__param_static_pool_size;
pub use __globals::pool_unbound_feature;
use __globals::__param_arr_pool_unbound_feature;
use __globals::__param_str_pool_unbound_feature;
use __globals::__param_pool_unbound_feature;
pub use __globals::rmnet_mem_order_requests;
use __globals::__param_arr_rmnet_mem_order_requests;
use __globals::__param_str_rmnet_mem_order_requests;
use __globals::__param_rmnet_mem_order_requests;
pub use __globals::rmnet_mem_id_req;
use __globals::__param_arr_rmnet_mem_id_req;
use __globals::__param_str_rmnet_mem_id_req;
use __globals::__param_rmnet_mem_id_req;
pub use __globals::rmnet_mem_id_recycled;
use __globals::__param_arr_rmnet_mem_id_recycled;
use __globals::__param_str_rmnet_mem_id_recycled;
use __globals::__param_rmnet_mem_id_recycled;
pub use __globals::rmnet_mem_stats;
use __globals::__param_arr_rmnet_mem_stats;
use __globals::__param_str_rmnet_mem_stats;
use __globals::__param_rmnet_mem_stats;
pub use __globals::rmnet_mem_err;
use __globals::__param_arr_rmnet_mem_err;
use __globals::__param_str_rmnet_mem_err;
use __globals::__param_rmnet_mem_err;
pub use __globals::rmnet_mem_pb_ind_max;
use __globals::__param_arr_rmnet_mem_pb_ind_max;
use __globals::__param_str_rmnet_mem_pb_ind_max;
use __globals::__param_rmnet_mem_pb_ind_max;
pub use __globals::target_pool_size;
use __globals::__param_arr_target_pool_size;
use __globals::__param_str_target_pool_size;
use __globals::__param_target_pool_size;
pub use __globals::rmnet_lowmem_target_enabled;
use __globals::__param_str_rmnet_lowmem_target_enabled;
use __globals::__param_rmnet_lowmem_target_enabled;
use __globals::verinfo;
use __globals::__param_arr_verinfo;
use __globals::__param_str_verinfo;
use __globals::__param_verinfo;
pub use __globals::mem_wq;
pub use __globals::pool_adjust_work;
pub use __globals::pb_ind_pending;
pub use __globals::rmnet_max_static_pool_size;
pub use __globals::pb_timer;
pub use __globals::rmnet_mem_pool;
pub use __globals::rmnet_mem_notifier;

core::arch::global_asm!(".globl init_module\n.set init_module, rmnet_mem_module_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, rmnet_mem_module_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_mem_page_ref_inc_entry: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_mem_page_ref_inc_entry ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_mem_notifier: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_mem_notifier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_mem_get_pool_size: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_mem_get_pool_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_mem_register_notifier: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_mem_register_notifier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_mem_unregister_notifier: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_mem_unregister_notifier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_mem_get_pages_entry: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_mem_get_pages_entry ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_mem_put_page_entry: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_mem_put_page_entry ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_rmnet_mem_pb_ind: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad rmnet_mem_pb_ind ; .previous");

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_page_ref_inc_entry(mut page: *mut page, mut id: u32) {
    page_ref_inc(page);
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_get_pool_size(mut order: u32) -> i32 {
    if ((order) >= ((((4 as i32)) as u32))) {
        { let __lp = ((((((&raw mut (rmnet_mem_err))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    return (((if ((*((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset((order) as isize))) != 0 { (((*((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset((order) as isize))) as u32) } else { (*((((&raw mut (target_pool_size))) as *mut u32)).wrapping_offset((order) as isize)) })) as i32);
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_mode_notify(mut pool_size: u32) -> i32 {
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (rmnet_mem_notifier).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    raw_notifier_call_chain((((&raw mut (rmnet_mem_notifier).chain)) as *mut raw_notifier_head), ((pool_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    spin_unlock_irqrestore((((&raw mut (rmnet_mem_notifier).lock)) as *mut spinlock), flags);
    return (1 as i32);
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_register_notifier(mut nb: *mut notifier_block) -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (rmnet_mem_notifier).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    ret = raw_notifier_chain_register((((&raw mut (rmnet_mem_notifier).chain)) as *mut raw_notifier_head), nb);
    spin_unlock_irqrestore((((&raw mut (rmnet_mem_notifier).lock)) as *mut spinlock), flags);
    return ret;
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_unregister_notifier(mut nb: *mut notifier_block) -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (rmnet_mem_notifier).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    ret = raw_notifier_chain_unregister((((&raw mut (rmnet_mem_notifier).chain)) as *mut raw_notifier_head), nb);
    spin_unlock_irqrestore((((&raw mut (rmnet_mem_notifier).lock)) as *mut spinlock), flags);
    return ret;
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_add_page(mut page: *mut page, mut pageorder: u8) -> *mut mem_info {
    let mut mem_slot: *mut mem_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mem_info);
    mem_slot = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut mem_info);
    if (!(!(mem_slot).is_null())) {
        { let __lp = ((((((&raw mut (rmnet_mem_err))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mem_info);
    }
    { let __lp = ((((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset((pageorder) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(mem_slot)).order = pageorder;
    (*(mem_slot)).addr = ((((page) as *mut core::ffi::c_void)) as *mut page);
    INIT_LIST_HEAD((((&raw mut (*(mem_slot)).mem_head)) as *mut list_head));
    if ((((pageorder) as i32)) < ((4 as i32))) {
        list_add_rcu((((&raw mut (*(mem_slot)).mem_head)) as *mut list_head), (((((((&raw mut (rmnet_mem_pool))) as *mut list_head)).wrapping_offset((pageorder) as isize))) as *mut list_head));
    }
    return mem_slot;
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_check_all() {
    let mut mem_info: *mut mem_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mem_info);
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut free_stats: [i32; 4] = { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (0 as i32);
__init[1] = (0 as i32);
__init[2] = (0 as i32);
__init[3] = (0 as i32);
__init };
    let mut first_free_page: [i32; 4] = { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (0 as i32);
__init[1] = (0 as i32);
__init[2] = (0 as i32);
__init[3] = (0 as i32);
__init };
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            {
                { { let __v: *mut list_head = (*((((((((&raw mut (rmnet_mem_pool))) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
                    if !((!((list_is_head(((ptr) as *const list_head), (((((((((&raw mut (rmnet_mem_pool))) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    mem_info = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mem_info) };
                    if ((page_ref_count((((*(mem_info)).addr) as *const page))) == ((1 as i32))) {
                        if (!(((*((((&raw mut (first_free_page))) as *mut i32)).wrapping_offset((i) as isize))) != 0)) {
                            (*((((&raw mut (first_free_page))) as *mut i32)).wrapping_offset((i) as isize)) = j;
                        }
                        { let __lp = ((((((&raw mut (free_stats))) as *mut i32)).wrapping_offset((i) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                }
            }
            if ((j) != ((*((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset((i) as isize)))) {
                { {
}
_printk(((b"\x016Invalid static pool size %d i %d \n\0".as_ptr()) as *const u8), j, (*((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset((i) as isize))) };
                {
                    {
                        __kabi_asm_rmnet_mem_rmnet_mem_main_1();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                }
            }
            j = (0 as i32);
        }
    }
    { {
}
_printk(((b"\x016free stat order 2: %d order 3: %d f2: %d f3:%d \n\0".as_ptr()) as *const u8), (*((((&raw mut (free_stats))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (free_stats))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (first_free_page))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (first_free_page))) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) };
    { {
}
_printk(((b"\x016stat order 2: %d  order 3: %d \n\0".as_ptr()) as *const u8), (*((((&raw mut (free_stats))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (free_stats))) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) };
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_free_all() {
    let mut flags: u64 = 0 as u64;
    let mut mem_slot: *mut mem_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mem_info);
    let mut ptr: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut i: i32 = 0 as i32;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (rmnet_mem_lock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            {
                { { let __v: *mut list_head = (*((((((((&raw mut (rmnet_mem_pool))) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head))).next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut list_head = next; ptr = __v; __v }; { let __v: *mut list_head = (*(ptr)).next; next = __v; __v } }; }
                    if !((!((list_is_head(((ptr) as *const list_head), (((((((((&raw mut (rmnet_mem_pool))) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    mem_slot = { {
}
(((((((ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mem_info) };
                    list_del((((&raw mut (*(mem_slot)).mem_head)) as *mut list_head));
                    put_page((*(mem_slot)).addr);
                    { let __lp = ((((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset(((*(mem_slot)).order) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    kfree(((mem_slot) as *const core::ffi::c_void));
                }
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (rmnet_mem_lock))) as *mut spinlock), flags);
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_get_pages_entry(mut gfp_mask: u32, mut order: u32, mut code: *mut i32, mut pageorder: *mut i32, mut id: u32) -> *mut page {
    let mut flags: u64 = 0 as u64;
    let mut mem_page: *mut mem_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mem_info);
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut adding: i32 = (0 as i32);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (rmnet_mem_lock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((order) < ((((4 as i32)) as u32))) {
        { let __lp = ((((((&raw mut (rmnet_mem_id_req))) as *mut i32)).wrapping_offset((id) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((((((&raw mut (rmnet_mem_order_requests))) as *mut i32)).wrapping_offset((order) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            j = ((order) as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) > ((0 as i32)))) && (((j) < ((4 as i32)))))) { break '__kf_loop_1; }
                '__kf_loop_2: loop {
                    '__kf_dw_2: {
                        mem_page = { let mut head__: *mut list_head = (((((((&raw mut (rmnet_mem_pool))) as *mut list_head)).wrapping_offset((j) as isize))) as *mut list_head);
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mem_info) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut mem_info) }) };
                        if (!(!(mem_page).is_null())) {
                            break '__kf_loop_2;
                        }
                        if ((page_ref_count((((*(mem_page)).addr) as *const page))) == ((1 as i32))) {
                            { let __lp = ((((((&raw mut (rmnet_mem_id_recycled))) as *mut i32)).wrapping_offset((j) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            page = (*(mem_page)).addr;
                            page_ref_inc((*(mem_page)).addr);
                            list_rotate_left((((((((&raw mut (rmnet_mem_pool))) as *mut list_head)).wrapping_offset((j) as isize))) as *mut list_head));
                            break '__kf_loop_2;
                        }
                        list_rotate_left((((((((&raw mut (rmnet_mem_pool))) as *mut list_head)).wrapping_offset((j) as isize))) as *mut list_head));
                        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                    }
                    if !(((((i) as u32)) <= (rmnet_mem_pool_check_boundary))) { break '__kf_loop_2; }
                }
                if ((!(page).is_null()) && (!(pageorder).is_null())) {
                    (*(pageorder)) = j;
                    break '__kf_loop_1;
                }
                i = (0 as i32);
                if (((rmnet_lowmem_target_enabled) != 0) && (((id) == ((((1 as i32)) as u32))))) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    if (((((*((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset((order) as isize))) < ((*((((&raw mut (max_pool_size))) as *mut i32)).wrapping_offset((order) as isize))))) && (((*((((&raw mut (pool_unbound_feature))) as *mut i32)).wrapping_offset((order) as isize))) != 0)) {
        adding = (1 as i32);
    } else {
        spin_unlock_irqrestore((((&raw mut (rmnet_mem_lock))) as *mut spinlock), flags);
    }
    if (!(!(page).is_null())) {
        { let __lp = ((((((&raw mut (rmnet_mem_id_gaveup))) as *mut i32)).wrapping_offset((id) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if ((order) < ((((3 as i32)) as u32))) {
            page = { { let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __dev_alloc_pages_noprof((if (adding) != 0 { (2080 as u32) } else { gfp_mask }), order);
    {
    }
} else {
    _res = __dev_alloc_pages_noprof((if (adding) != 0 { (2080 as u32) } else { gfp_mask }), order);
}
_res } };
            if !(page).is_null() {
                if (adding) != 0 {
                    rmnet_mem_add_page(page, ((order) as u8));
                    page_ref_inc(page);
                }
                if !(pageorder).is_null() {
                    (*(pageorder)) = ((order) as i32);
                }
            }
        } else {
            if (adding) != 0 {
                page = { { let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __dev_alloc_pages_noprof((if (adding) != 0 { (2080 as u32) } else { gfp_mask }), order);
    {
    }
} else {
    _res = __dev_alloc_pages_noprof((if (adding) != 0 { (2080 as u32) } else { gfp_mask }), order);
}
_res } };
                if !(page).is_null() {
                    rmnet_mem_add_page(page, ((order) as u8));
                    page_ref_inc(page);
                }
                if !(pageorder).is_null() {
                    (*(pageorder)) = ((order) as i32);
                }
            }
        }
    }
    if (adding) != 0 {
        spin_unlock_irqrestore((((&raw mut (rmnet_mem_lock))) as *mut spinlock), flags);
    }
    if ((((!(pageorder).is_null()) && (!(code).is_null()))) && (!(page).is_null())) {
        if (((((*(pageorder))) as u32)) == (order)) {
            (*(code)) = (0 as i32);
        } else {
            if (((((*(pageorder))) as u32)) > (order)) {
                (*(code)) = ((3 as i32)).wrapping_neg();
            } else {
                if (((((*(pageorder))) as u32)) < (order)) {
                    (*(code)) = ((2 as i32)).wrapping_neg();
                }
            }
        }
    } else {
        if ((!(pageorder).is_null()) && (!(code).is_null())) {
            (*(code)) = ((1 as i32)).wrapping_neg();
            (*(pageorder)) = (0 as i32);
        }
    }
    return page;
}

// source line 334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_put_page_entry(mut page: *mut page) {
    put_page(page);
}

// source line 340
unsafe extern "C" fn mem_update_pool_work(mut work: *mut work_struct) {
    let mut i: i32 = 0 as i32;
    let mut new_size: i32 = 0 as i32;
    local_bh_disable();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            new_size = (((if (((pb_ind_pending) != 0) && (((*((((&raw mut (rmnet_mem_pb_ind_max))) as *mut u32)).wrapping_offset((i) as isize))) != 0)) { (if (((*((((&raw mut (rmnet_mem_pb_ind_max))) as *mut u32)).wrapping_offset((i) as isize))) > ((*((((&raw mut (target_pool_size))) as *mut u32)).wrapping_offset((i) as isize)))) { (*((((&raw mut (rmnet_mem_pb_ind_max))) as *mut u32)).wrapping_offset((i) as isize)) } else { (*((((&raw mut (target_pool_size))) as *mut u32)).wrapping_offset((i) as isize)) }) } else { (*((((&raw mut (target_pool_size))) as *mut u32)).wrapping_offset((i) as isize)) })) as i32);
            rmnet_mem_adjust(((new_size) as u32), ((i) as u8));
        }
    }
    local_bh_enable();
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_adjust(mut perm_size: u32, mut pageorder: u8) {
    let mut entry: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut mem_slot: *mut mem_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mem_info);
    let mut i: i32 = 0 as i32;
    let mut newpage: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut adjustment: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    if ((((((pageorder) as i32)) >= ((4 as i32)))) || (((perm_size) > (rmnet_max_static_pool_size)))) {
        { let __lp = ((((((&raw mut (rmnet_mem_err))) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    adjustment = ((((perm_size).wrapping_sub((((*((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset((pageorder) as isize))) as u32)))) as i32);
    if ((perm_size) == ((((*((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset((pageorder) as isize))) as u32))) {
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (rmnet_mem_lock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((perm_size) > ((((*((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset((pageorder) as isize))) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (adjustment))) { break '__kf_loop_1; }
                newpage = { { let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __dev_alloc_pages_noprof((2080 as u32), ((pageorder) as u32));
    {
    }
} else {
    _res = __dev_alloc_pages_noprof((2080 as u32), ((pageorder) as u32));
}
_res } };
                if (!(!(newpage).is_null())) {
                    continue '__kf_loop_1;
                }
                rmnet_mem_add_page(newpage, pageorder);
            }
        }
    } else {
        {
            { { let __v: *mut list_head = (*((((((((&raw mut (rmnet_mem_pool))) as *mut list_head)).wrapping_offset((pageorder) as isize))) as *mut list_head))).next; entry = __v; __v }; { let __v: *mut list_head = (*(entry)).next; next = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut list_head = next; entry = __v; __v }; { let __v: *mut list_head = (*(entry)).next; next = __v; __v } }; }
                if !((!((list_is_head(((entry) as *const list_head), (((((((((&raw mut (rmnet_mem_pool))) as *mut list_head)).wrapping_offset((pageorder) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                mem_slot = { {
}
(((((((entry) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut mem_info) };
                list_del((((&raw mut (*(mem_slot)).mem_head)) as *mut list_head));
                put_page((*(mem_slot)).addr);
                kfree(((mem_slot) as *const core::ffi::c_void));
                { let __lp = ((((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset((pageorder) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                if (((((*((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset((pageorder) as isize))) as u32)) == (perm_size)) {
                    break '__kf_loop_2;
                }
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (rmnet_mem_lock))) as *mut spinlock), flags);
    if ((((pageorder) as i32)) == ((3 as i32))) {
        rmnet_mem_mode_notify(perm_size);
    }
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_pb_timer_cb(mut t: *mut hrtimer) -> u32 {
    let mut jiffies: u32 = 0 as u32;
    pb_ind_pending = (0 as i32);
    { let __lp = ((((((&raw mut (rmnet_mem_stats))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    jiffies = ((msecs_to_jiffies((((3000 as i32)) as u32))) as u32);
    queue_delayed_work(mem_wq, (((&raw mut (pool_adjust_work))) as *mut delayed_work), ((jiffies) as u64));
    return (0 as u32);
}

// source line 424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_pb_ind() {
    if (!(((*((((&raw mut (rmnet_mem_pb_ind_max))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) != 0)) {
        { let __lp = ((((((&raw mut (rmnet_mem_stats))) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    pb_ind_pending = (1 as i32);
    if hrtimer_active((((((&raw mut (pb_timer))) as *mut hrtimer)) as *const hrtimer)) {
        hrtimer_cancel((((&raw mut (pb_timer))) as *mut hrtimer));
    } else {
        cancel_delayed_work((((&raw mut (pool_adjust_work))) as *mut delayed_work));
        queue_delayed_work(mem_wq, (((&raw mut (pool_adjust_work))) as *mut delayed_work), (0 as u64));
    }
    { let __lp = ((((((&raw mut (rmnet_mem_stats))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    hrtimer_start((((&raw mut (pb_timer))) as *mut hrtimer), ns_to_ktime((((105000000 as i32)) as u64)), (((3 as i32)) as u32));
}

// source line 446
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn rmnet_mem_module_init() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    { {
}
_printk(((b"\x016%s(): Starting rmnet mem module\n\0".as_ptr()) as *const u8), ((b"rmnet_mem_module_init\0".as_ptr()) as *const u8)) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((((((&raw mut (rmnet_mem_pool))) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head));
        }
    }
    mem_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"mem_wq\0".as_ptr()) as *const u8), (((272 as i32)) as u32), (0 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"mem_wq\0".as_ptr()) as *const u8), (((272 as i32)) as u32), (0 as i32));
}
_res } };
    if (!(!(mem_wq).is_null())) {
        { {
}
_printk(((b"\x013%s(): Failed to alloc workqueue \n\0".as_ptr()) as *const u8), ((b"rmnet_mem_module_init\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (pool_adjust_work))) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (pool_adjust_work))) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (pool_adjust_work))) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (pool_adjust_work))) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(mem_update_pool_work);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (pool_adjust_work))) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    rc = rmnet_mem_nl_register();
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s(): Failed to register generic netlink family\n\0".as_ptr()) as *const u8), ((b"rmnet_mem_module_init\0".as_ptr()) as *const u8)) };
        destroy_workqueue(mem_wq);
        mem_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
        return ((12 as i32)).wrapping_neg();
    }
    hrtimer_setup((((&raw mut (pb_timer))) as *mut hrtimer), Some(rmnet_mem_pb_timer_cb), (1 as i32), (((1 as i32)) as u32));
    return (0 as i32);
}

// source line 477
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
pub unsafe extern "C" fn rmnet_mem_module_exit() {
    rmnet_mem_nl_unregister();
    if !(mem_wq).is_null() {
        cancel_delayed_work_sync((((&raw mut (pool_adjust_work))) as *mut delayed_work));
        drain_workqueue(mem_wq);
        destroy_workqueue(mem_wq);
        mem_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    }
    rmnet_mem_free_all();
}

