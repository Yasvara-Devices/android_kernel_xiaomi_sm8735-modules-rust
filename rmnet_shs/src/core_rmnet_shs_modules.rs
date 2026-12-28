// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_shs_modules
// Source: qcom/opensource/datarmnet-ext/shs/rmnet_shs_modules.c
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
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET1fc3ad67fd: u32 = (((100 as i32)) as u32);
    pub static __param_str_DATARMNET1fc3ad67fd: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 49u8, 102u8, 99u8, 51u8, 97u8, 100u8, 54u8, 55u8, 102u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET1fc3ad67fd: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET1fc3ad67fd))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET1fc3ad67fd))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNETa804c0b904: u64 = (((15 as i32)) as u64);
    pub static __param_str_DATARMNETa804c0b904: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 97u8, 56u8, 48u8, 52u8, 99u8, 48u8, 98u8, 57u8, 48u8, 52u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETa804c0b904: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETa804c0b904))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_ulong))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETa804c0b904))) as *mut u64)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNETcab56af6d5: u32 = (((80 as i32)) as u32);
    pub static __param_str_DATARMNETcab56af6d5: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 99u8, 97u8, 98u8, 53u8, 54u8, 97u8, 102u8, 54u8, 100u8, 53u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETcab56af6d5: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETcab56af6d5))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETcab56af6d5))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET713717107f: [u64; 8] = unsafe { { let mut __init: [u64; 8] = core::mem::zeroed();
__init[0] = (((100000 as i32)) as u64);
__init[1] = (((100000 as i32)) as u64);
__init[2] = (((210000 as i32)) as u64);
__init[3] = (((210000 as i32)) as u64);
__init[4] = (((210000 as i32)) as u64);
__init[5] = (((100000 as i32)) as u64);
__init[6] = (((100000 as i32)) as u64);
__init[7] = (((210000 as i32)) as u64);
__init } };
    pub static __param_arr_DATARMNET713717107f: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET713717107f))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET713717107f: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 55u8, 49u8, 51u8, 55u8, 49u8, 55u8, 49u8, 48u8, 55u8, 102u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET713717107f: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET713717107f))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET713717107f))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET4793ed48af: [u64; 8] = unsafe { { let mut __init: [u64; 8] = core::mem::zeroed();
__init[0] = (0 as u64);
__init[1] = (0 as u64);
__init[2] = (((40000 as i32)) as u64);
__init[3] = (((40000 as i32)) as u64);
__init[4] = (((40000 as i32)) as u64);
__init[5] = (0 as u64);
__init[6] = (0 as u64);
__init[7] = (((40000 as i32)) as u64);
__init } };
    pub static __param_arr_DATARMNET4793ed48af: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET4793ed48af))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET4793ed48af: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 52u8, 55u8, 57u8, 51u8, 101u8, 100u8, 52u8, 56u8, 97u8, 102u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET4793ed48af: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET4793ed48af))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET4793ed48af))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET18f2ba4444: [u32; 8] = [0 as u32; 8];
    pub static __param_arr_DATARMNET18f2ba4444: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET18f2ba4444))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET18f2ba4444: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 49u8, 56u8, 102u8, 50u8, 98u8, 97u8, 52u8, 52u8, 52u8, 52u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET18f2ba4444: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET18f2ba4444))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET18f2ba4444))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET2d482e7d9f: [u32; 8] = [0 as u32; 8];
    pub static __param_arr_DATARMNET2d482e7d9f: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET2d482e7d9f))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET2d482e7d9f: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 50u8, 100u8, 52u8, 56u8, 50u8, 101u8, 55u8, 100u8, 57u8, 102u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET2d482e7d9f: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET2d482e7d9f))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET2d482e7d9f))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET77240d48ee: [u64; 8] = [0 as u64; 8];
    pub static __param_arr_DATARMNET77240d48ee: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET77240d48ee))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET77240d48ee: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 55u8, 55u8, 50u8, 52u8, 48u8, 100u8, 52u8, 56u8, 101u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET77240d48ee: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET77240d48ee))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET77240d48ee))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET77189ab85c: [u64; 8] = [0 as u64; 8];
    pub static __param_arr_DATARMNET77189ab85c: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET77189ab85c))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET77189ab85c: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 55u8, 55u8, 49u8, 56u8, 57u8, 97u8, 98u8, 56u8, 53u8, 99u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET77189ab85c: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET77189ab85c))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET77189ab85c))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET79263b1183: [u64; 8] = [0 as u64; 8];
    pub static __param_arr_DATARMNET79263b1183: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET79263b1183))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET79263b1183: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 55u8, 57u8, 50u8, 54u8, 51u8, 98u8, 49u8, 49u8, 56u8, 51u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET79263b1183: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET79263b1183))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET79263b1183))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET229d52b629: [u64; 8] = [0 as u64; 8];
    pub static __param_arr_DATARMNET229d52b629: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET229d52b629))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET229d52b629: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 50u8, 50u8, 57u8, 100u8, 53u8, 50u8, 98u8, 54u8, 50u8, 57u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET229d52b629: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET229d52b629))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET229d52b629))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETd27ed7efea: [u64; 8] = [0 as u64; 8];
    pub static __param_arr_DATARMNETd27ed7efea: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNETd27ed7efea))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNETd27ed7efea: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 100u8, 50u8, 55u8, 101u8, 100u8, 55u8, 101u8, 102u8, 101u8, 97u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETd27ed7efea: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNETd27ed7efea))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNETd27ed7efea))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET377ecf13ca: [u64; 8] = [0 as u64; 8];
    pub static __param_arr_DATARMNET377ecf13ca: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET377ecf13ca))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET377ecf13ca: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 51u8, 55u8, 55u8, 101u8, 99u8, 102u8, 49u8, 51u8, 99u8, 97u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET377ecf13ca: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET377ecf13ca))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET377ecf13ca))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETbf3b6fdfc8: [u64; 32] = [0 as u64; 32];
    pub static __param_arr_DATARMNETbf3b6fdfc8: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((32 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ulong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNETbf3b6fdfc8))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNETbf3b6fdfc8: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 98u8, 102u8, 51u8, 98u8, 54u8, 102u8, 100u8, 102u8, 99u8, 56u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETbf3b6fdfc8: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNETbf3b6fdfc8))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNETbf3b6fdfc8))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET0fec241216: [u64; 32] = [0 as u64; 32];
    pub static __param_arr_DATARMNET0fec241216: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((32 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ulong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET0fec241216))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET0fec241216: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 48u8, 102u8, 101u8, 99u8, 50u8, 52u8, 49u8, 50u8, 49u8, 54u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET0fec241216: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET0fec241216))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET0fec241216))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET9e5e8e4048: [u64; 32] = [0 as u64; 32];
    pub static __param_arr_DATARMNET9e5e8e4048: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((32 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET9e5e8e4048))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET9e5e8e4048: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 57u8, 101u8, 53u8, 101u8, 56u8, 101u8, 52u8, 48u8, 52u8, 56u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET9e5e8e4048: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET9e5e8e4048))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET9e5e8e4048))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETdba344c809: [i32; 32] = unsafe { { let mut __init: [i32; 32] = core::mem::zeroed();
__init[0] = ((1 as i32)).wrapping_neg();
__init[1] = ((1 as i32)).wrapping_neg();
__init[2] = ((1 as i32)).wrapping_neg();
__init[3] = ((1 as i32)).wrapping_neg();
__init[4] = ((1 as i32)).wrapping_neg();
__init[5] = ((1 as i32)).wrapping_neg();
__init[6] = ((1 as i32)).wrapping_neg();
__init[7] = ((1 as i32)).wrapping_neg();
__init[8] = ((1 as i32)).wrapping_neg();
__init[9] = ((1 as i32)).wrapping_neg();
__init[10] = ((1 as i32)).wrapping_neg();
__init[11] = ((1 as i32)).wrapping_neg();
__init[12] = ((1 as i32)).wrapping_neg();
__init[13] = ((1 as i32)).wrapping_neg();
__init[14] = ((1 as i32)).wrapping_neg();
__init[15] = ((1 as i32)).wrapping_neg();
__init } };
    pub static __param_arr_DATARMNETdba344c809: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((32 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (DATARMNETdba344c809))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNETdba344c809: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 100u8, 98u8, 97u8, 51u8, 52u8, 52u8, 99u8, 56u8, 48u8, 57u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETdba344c809: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNETdba344c809))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNETdba344c809))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET99a934c43a: [i32; 32] = unsafe { { let mut __init: [i32; 32] = core::mem::zeroed();
__init[0] = ((1 as i32)).wrapping_neg();
__init[1] = ((1 as i32)).wrapping_neg();
__init[2] = ((1 as i32)).wrapping_neg();
__init[3] = ((1 as i32)).wrapping_neg();
__init[4] = ((1 as i32)).wrapping_neg();
__init[5] = ((1 as i32)).wrapping_neg();
__init[6] = ((1 as i32)).wrapping_neg();
__init[7] = ((1 as i32)).wrapping_neg();
__init[8] = ((1 as i32)).wrapping_neg();
__init[9] = ((1 as i32)).wrapping_neg();
__init[10] = ((1 as i32)).wrapping_neg();
__init[11] = ((1 as i32)).wrapping_neg();
__init[12] = ((1 as i32)).wrapping_neg();
__init[13] = ((1 as i32)).wrapping_neg();
__init[14] = ((1 as i32)).wrapping_neg();
__init[15] = ((1 as i32)).wrapping_neg();
__init } };
    pub static __param_arr_DATARMNET99a934c43a: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((32 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET99a934c43a))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET99a934c43a: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 57u8, 57u8, 97u8, 57u8, 51u8, 52u8, 99u8, 52u8, 51u8, 97u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET99a934c43a: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET99a934c43a))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET99a934c43a))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET47956cbb0f: [u64; 32] = [0 as u64; 32];
    pub static __param_arr_DATARMNET47956cbb0f: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((32 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET47956cbb0f))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET47956cbb0f: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 52u8, 55u8, 57u8, 53u8, 54u8, 99u8, 98u8, 98u8, 48u8, 102u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET47956cbb0f: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET47956cbb0f))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET47956cbb0f))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET338c8e7a2b: [u64; 32] = [0 as u64; 32];
    pub static __param_arr_DATARMNET338c8e7a2b: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((32 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET338c8e7a2b))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET338c8e7a2b: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 51u8, 51u8, 56u8, 99u8, 56u8, 101u8, 55u8, 97u8, 50u8, 98u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET338c8e7a2b: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET338c8e7a2b))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET338c8e7a2b))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET4b1ae621cd: [u64; 32] = [0 as u64; 32];
    pub static __param_arr_DATARMNET4b1ae621cd: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((32 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET4b1ae621cd))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET4b1ae621cd: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 52u8, 98u8, 49u8, 97u8, 101u8, 54u8, 50u8, 49u8, 99u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET4b1ae621cd: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET4b1ae621cd))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET4b1ae621cd))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETf5133a99c6: [u64; 32] = [0 as u64; 32];
    pub static __param_arr_DATARMNETf5133a99c6: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((32 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNETf5133a99c6))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNETf5133a99c6: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 102u8, 53u8, 49u8, 51u8, 51u8, 97u8, 57u8, 57u8, 99u8, 54u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETf5133a99c6: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNETf5133a99c6))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNETf5133a99c6))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETc5d73c43e6: [u64; 32] = [0 as u64; 32];
    pub static __param_arr_DATARMNETc5d73c43e6: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((32 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNETc5d73c43e6))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNETc5d73c43e6: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 99u8, 53u8, 100u8, 55u8, 51u8, 99u8, 52u8, 51u8, 101u8, 54u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETc5d73c43e6: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNETc5d73c43e6))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNETc5d73c43e6))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETf4aa8ec23f: [u64; 32] = [0 as u64; 32];
    pub static __param_arr_DATARMNETf4aa8ec23f: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((32 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNETf4aa8ec23f))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNETf4aa8ec23f: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 102u8, 52u8, 97u8, 97u8, 56u8, 101u8, 99u8, 50u8, 51u8, 102u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETf4aa8ec23f: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNETf4aa8ec23f))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNETf4aa8ec23f))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET6d75219ffb: [u64; 32] = [0 as u64; 32];
    pub static __param_arr_DATARMNET6d75219ffb: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((32 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET6d75219ffb))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET6d75219ffb: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 54u8, 100u8, 55u8, 53u8, 50u8, 49u8, 57u8, 102u8, 102u8, 98u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET6d75219ffb: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET6d75219ffb))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET6d75219ffb))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETb7ddf3c5dd: [u64; 25] = [0 as u64; 25];
    pub static __param_arr_DATARMNETb7ddf3c5dd: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((25 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ulong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNETb7ddf3c5dd: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 98u8, 55u8, 100u8, 100u8, 102u8, 51u8, 99u8, 53u8, 100u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETb7ddf3c5dd: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNETb7ddf3c5dd))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNETb7ddf3c5dd))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET14ed771dfb: [u64; 14] = [0 as u64; 14];
    pub static __param_arr_DATARMNET14ed771dfb: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((14 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ulong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET14ed771dfb: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 49u8, 52u8, 101u8, 100u8, 55u8, 55u8, 49u8, 100u8, 102u8, 98u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET14ed771dfb: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET14ed771dfb))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET14ed771dfb))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNETea75c7b6f6: u32 = (((30144000 as i32)) as u32);
    pub static __param_str_DATARMNETea75c7b6f6: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 101u8, 97u8, 55u8, 53u8, 99u8, 55u8, 98u8, 54u8, 102u8, 54u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETea75c7b6f6: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETea75c7b6f6))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETea75c7b6f6))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET7d18c0bcf8: u32 = (((24000 as i32)) as u32);
    pub static __param_str_DATARMNET7d18c0bcf8: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 55u8, 100u8, 49u8, 56u8, 99u8, 48u8, 98u8, 99u8, 102u8, 56u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET7d18c0bcf8: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET7d18c0bcf8))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET7d18c0bcf8))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET227d2ff866: u32 = (((55 as i32)) as u32);
    pub static __param_str_DATARMNET227d2ff866: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 50u8, 50u8, 55u8, 100u8, 50u8, 102u8, 102u8, 56u8, 54u8, 54u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET227d2ff866: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET227d2ff866))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET227d2ff866))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNETa1ac2608b5: u32 = (((20 as i32)) as u32);
    pub static __param_str_DATARMNETa1ac2608b5: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 97u8, 49u8, 97u8, 99u8, 50u8, 54u8, 48u8, 56u8, 98u8, 53u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETa1ac2608b5: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETa1ac2608b5))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETa1ac2608b5))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET12565c8f98: u32 = (0 as u32);
    pub static __param_str_DATARMNET12565c8f98: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 49u8, 50u8, 53u8, 54u8, 53u8, 99u8, 56u8, 102u8, 57u8, 56u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET12565c8f98: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET12565c8f98))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET12565c8f98))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET365ddeca1c: u32 = (((1 as i32)) as u32);
    pub static __param_str_DATARMNET365ddeca1c: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 51u8, 54u8, 53u8, 100u8, 100u8, 101u8, 99u8, 97u8, 49u8, 99u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET365ddeca1c: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET365ddeca1c))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET365ddeca1c))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETbc049ffc4c: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((900 as i32)) as u32);
__init[1] = (((1100 as i32)) as u32);
__init[2] = (((1100 as i32)) as u32);
__init[3] = (((1100 as i32)) as u32);
__init[4] = (((1100 as i32)) as u32);
__init[5] = (((1100 as i32)) as u32);
__init[6] = (((1100 as i32)) as u32);
__init[7] = (((1100 as i32)) as u32);
__init } };
    pub static __param_arr_DATARMNETbc049ffc4c: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (DATARMNETbc049ffc4c))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNETbc049ffc4c: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 98u8, 99u8, 48u8, 52u8, 57u8, 102u8, 102u8, 99u8, 52u8, 99u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETbc049ffc4c: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNETbc049ffc4c))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNETbc049ffc4c))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET65393dea13: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((3100 as i32)) as u32);
__init[1] = (((3100 as i32)) as u32);
__init[2] = (((3100 as i32)) as u32);
__init[3] = (((3100 as i32)) as u32);
__init[4] = (((3100 as i32)) as u32);
__init[5] = (((3100 as i32)) as u32);
__init[6] = (((3100 as i32)) as u32);
__init[7] = (((3100 as i32)) as u32);
__init } };
    pub static __param_arr_DATARMNET65393dea13: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET65393dea13))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET65393dea13: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 54u8, 53u8, 51u8, 57u8, 51u8, 100u8, 101u8, 97u8, 49u8, 51u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET65393dea13: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET65393dea13))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET65393dea13))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET4ac8af832c: u32 = (((6 as i32)) as u32);
    pub static __param_str_DATARMNET4ac8af832c: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 52u8, 97u8, 99u8, 56u8, 97u8, 102u8, 56u8, 51u8, 50u8, 99u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET4ac8af832c: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET4ac8af832c))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET4ac8af832c))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNETa7909611da: u32 = (((1 as i32)) as u32);
    pub static __param_str_DATARMNETa7909611da: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 97u8, 55u8, 57u8, 48u8, 57u8, 54u8, 49u8, 49u8, 100u8, 97u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETa7909611da: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETa7909611da))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETa7909611da))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET84413d1257: [u32; 8] = [0 as u32; 8];
    pub static __param_arr_DATARMNET84413d1257: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET84413d1257))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET84413d1257: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 56u8, 52u8, 52u8, 49u8, 51u8, 100u8, 49u8, 50u8, 53u8, 55u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET84413d1257: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET84413d1257))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET84413d1257))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET443cf5aaaf: [u32; 8] = [0 as u32; 8];
    pub static __param_arr_DATARMNET443cf5aaaf: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET443cf5aaaf))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET443cf5aaaf: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 52u8, 52u8, 51u8, 99u8, 102u8, 53u8, 97u8, 97u8, 97u8, 102u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET443cf5aaaf: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET443cf5aaaf))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET443cf5aaaf))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETd75e474598: [u32; 8] = [0 as u32; 8];
    pub static __param_arr_DATARMNETd75e474598: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((8 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (DATARMNETd75e474598))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNETd75e474598: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 100u8, 55u8, 53u8, 101u8, 52u8, 55u8, 52u8, 53u8, 57u8, 56u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETd75e474598: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNETd75e474598))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNETd75e474598))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET25c61a512c: u32 = (((3 as i32)) as u32);
    pub static __param_str_DATARMNET25c61a512c: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 50u8, 53u8, 99u8, 54u8, 49u8, 97u8, 53u8, 49u8, 50u8, 99u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET25c61a512c: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET25c61a512c))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET25c61a512c))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET1ad396a890: u32 = (((5000 as i32)) as u32);
    pub static __param_str_DATARMNET1ad396a890: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 49u8, 97u8, 100u8, 51u8, 57u8, 54u8, 97u8, 56u8, 57u8, 48u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET1ad396a890: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET1ad396a890))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET1ad396a890))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET121c8bc82a: u32 = (0 as u32);
    pub static __param_str_DATARMNET121c8bc82a: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 49u8, 50u8, 49u8, 99u8, 56u8, 98u8, 99u8, 56u8, 50u8, 97u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET121c8bc82a: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET121c8bc82a))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET121c8bc82a))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNETf55430ea0a: u32 = (0 as u32);
    pub static __param_str_DATARMNETf55430ea0a: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 102u8, 53u8, 53u8, 52u8, 51u8, 48u8, 101u8, 97u8, 48u8, 97u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETf55430ea0a: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETf55430ea0a))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETf55430ea0a))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET756bdd424a: u32 = 0 as u32;
    pub static __param_str_DATARMNET756bdd424a: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 55u8, 53u8, 54u8, 98u8, 100u8, 100u8, 52u8, 50u8, 52u8, 97u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET756bdd424a: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET756bdd424a))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET756bdd424a))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET58b009b16b: u32 = (((1 as i32)) as u32);
    pub static __param_str_DATARMNET58b009b16b: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 53u8, 56u8, 98u8, 48u8, 48u8, 57u8, 98u8, 49u8, 54u8, 98u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET58b009b16b: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET58b009b16b))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET58b009b16b))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET930a441406: [u64; 4] = [0 as u64; 4];
    pub static __param_arr_DATARMNET930a441406: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((4 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ulong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET930a441406))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET930a441406: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 57u8, 51u8, 48u8, 97u8, 52u8, 52u8, 49u8, 52u8, 48u8, 54u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET930a441406: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET930a441406))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET930a441406))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET68d84e7b98: [u64; 35] = [0 as u64; 35];
    pub static __param_arr_DATARMNET68d84e7b98: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((35 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_ulong))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_DATARMNET68d84e7b98: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 54u8, 56u8, 100u8, 56u8, 52u8, 101u8, 55u8, 98u8, 57u8, 56u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET68d84e7b98: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_DATARMNET68d84e7b98))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_DATARMNET68d84e7b98))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET3874292c18: u32 = (((4 as i32)) as u32);
    pub static __param_str_DATARMNET3874292c18: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 51u8, 56u8, 55u8, 52u8, 50u8, 57u8, 50u8, 99u8, 49u8, 56u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET3874292c18: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET3874292c18))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET3874292c18))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETbb1a9dff8b: u32 = (((2 as i32)) as u32);
    pub static __param_str_DATARMNETbb1a9dff8b: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 98u8, 98u8, 49u8, 97u8, 57u8, 100u8, 102u8, 102u8, 56u8, 98u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETbb1a9dff8b: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETbb1a9dff8b))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETbb1a9dff8b))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETd619186789: u32 = (0 as u32);
    pub static __param_str_DATARMNETd619186789: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 100u8, 54u8, 49u8, 57u8, 49u8, 56u8, 54u8, 55u8, 56u8, 57u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETd619186789: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETd619186789))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETd619186789))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETaf95716235: u32 = (0 as u32);
    pub static __param_str_DATARMNETaf95716235: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 97u8, 102u8, 57u8, 53u8, 55u8, 49u8, 54u8, 50u8, 51u8, 53u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETaf95716235: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETaf95716235))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETaf95716235))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET7e039054c6: u32 = (0 as u32);
    pub static __param_str_DATARMNET7e039054c6: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 55u8, 101u8, 48u8, 51u8, 57u8, 48u8, 53u8, 52u8, 99u8, 54u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET7e039054c6: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET7e039054c6))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET7e039054c6))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET68dc14b50d: u32 = (((1 as i32)) as u32);
    pub static __param_str_DATARMNET68dc14b50d: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 54u8, 56u8, 100u8, 99u8, 49u8, 52u8, 98u8, 53u8, 48u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET68dc14b50d: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET68dc14b50d))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET68dc14b50d))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut rmnet_shs_no_sync_off: u32 = (0 as u32);
    pub static __param_str_rmnet_shs_no_sync_off: [u8; 22] = [114u8, 109u8, 110u8, 101u8, 116u8, 95u8, 115u8, 104u8, 115u8, 95u8, 110u8, 111u8, 95u8, 115u8, 121u8, 110u8, 99u8, 95u8, 111u8, 102u8, 102u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_rmnet_shs_no_sync_off: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_rmnet_shs_no_sync_off))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (rmnet_shs_no_sync_off))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET952c960091: u32 = (0 as u32);
    pub static __param_str_DATARMNET952c960091: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 57u8, 53u8, 50u8, 99u8, 57u8, 54u8, 48u8, 48u8, 57u8, 49u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET952c960091: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET952c960091))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET952c960091))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
}
pub use __globals::DATARMNET1fc3ad67fd;
use __globals::__param_str_DATARMNET1fc3ad67fd;
use __globals::__param_DATARMNET1fc3ad67fd;
pub use __globals::DATARMNETa804c0b904;
use __globals::__param_str_DATARMNETa804c0b904;
use __globals::__param_DATARMNETa804c0b904;
pub use __globals::DATARMNETcab56af6d5;
use __globals::__param_str_DATARMNETcab56af6d5;
use __globals::__param_DATARMNETcab56af6d5;
pub use __globals::DATARMNET713717107f;
use __globals::__param_arr_DATARMNET713717107f;
use __globals::__param_str_DATARMNET713717107f;
use __globals::__param_DATARMNET713717107f;
pub use __globals::DATARMNET4793ed48af;
use __globals::__param_arr_DATARMNET4793ed48af;
use __globals::__param_str_DATARMNET4793ed48af;
use __globals::__param_DATARMNET4793ed48af;
pub use __globals::DATARMNET18f2ba4444;
use __globals::__param_arr_DATARMNET18f2ba4444;
use __globals::__param_str_DATARMNET18f2ba4444;
use __globals::__param_DATARMNET18f2ba4444;
pub use __globals::DATARMNET2d482e7d9f;
use __globals::__param_arr_DATARMNET2d482e7d9f;
use __globals::__param_str_DATARMNET2d482e7d9f;
use __globals::__param_DATARMNET2d482e7d9f;
pub use __globals::DATARMNET77240d48ee;
use __globals::__param_arr_DATARMNET77240d48ee;
use __globals::__param_str_DATARMNET77240d48ee;
use __globals::__param_DATARMNET77240d48ee;
pub use __globals::DATARMNET77189ab85c;
use __globals::__param_arr_DATARMNET77189ab85c;
use __globals::__param_str_DATARMNET77189ab85c;
use __globals::__param_DATARMNET77189ab85c;
pub use __globals::DATARMNET79263b1183;
use __globals::__param_arr_DATARMNET79263b1183;
use __globals::__param_str_DATARMNET79263b1183;
use __globals::__param_DATARMNET79263b1183;
pub use __globals::DATARMNET229d52b629;
use __globals::__param_arr_DATARMNET229d52b629;
use __globals::__param_str_DATARMNET229d52b629;
use __globals::__param_DATARMNET229d52b629;
pub use __globals::DATARMNETd27ed7efea;
use __globals::__param_arr_DATARMNETd27ed7efea;
use __globals::__param_str_DATARMNETd27ed7efea;
use __globals::__param_DATARMNETd27ed7efea;
pub use __globals::DATARMNET377ecf13ca;
use __globals::__param_arr_DATARMNET377ecf13ca;
use __globals::__param_str_DATARMNET377ecf13ca;
use __globals::__param_DATARMNET377ecf13ca;
pub use __globals::DATARMNETbf3b6fdfc8;
use __globals::__param_arr_DATARMNETbf3b6fdfc8;
use __globals::__param_str_DATARMNETbf3b6fdfc8;
use __globals::__param_DATARMNETbf3b6fdfc8;
pub use __globals::DATARMNET0fec241216;
use __globals::__param_arr_DATARMNET0fec241216;
use __globals::__param_str_DATARMNET0fec241216;
use __globals::__param_DATARMNET0fec241216;
pub use __globals::DATARMNET9e5e8e4048;
use __globals::__param_arr_DATARMNET9e5e8e4048;
use __globals::__param_str_DATARMNET9e5e8e4048;
use __globals::__param_DATARMNET9e5e8e4048;
pub use __globals::DATARMNETdba344c809;
use __globals::__param_arr_DATARMNETdba344c809;
use __globals::__param_str_DATARMNETdba344c809;
use __globals::__param_DATARMNETdba344c809;
pub use __globals::DATARMNET99a934c43a;
use __globals::__param_arr_DATARMNET99a934c43a;
use __globals::__param_str_DATARMNET99a934c43a;
use __globals::__param_DATARMNET99a934c43a;
pub use __globals::DATARMNET47956cbb0f;
use __globals::__param_arr_DATARMNET47956cbb0f;
use __globals::__param_str_DATARMNET47956cbb0f;
use __globals::__param_DATARMNET47956cbb0f;
pub use __globals::DATARMNET338c8e7a2b;
use __globals::__param_arr_DATARMNET338c8e7a2b;
use __globals::__param_str_DATARMNET338c8e7a2b;
use __globals::__param_DATARMNET338c8e7a2b;
pub use __globals::DATARMNET4b1ae621cd;
use __globals::__param_arr_DATARMNET4b1ae621cd;
use __globals::__param_str_DATARMNET4b1ae621cd;
use __globals::__param_DATARMNET4b1ae621cd;
pub use __globals::DATARMNETf5133a99c6;
use __globals::__param_arr_DATARMNETf5133a99c6;
use __globals::__param_str_DATARMNETf5133a99c6;
use __globals::__param_DATARMNETf5133a99c6;
pub use __globals::DATARMNETc5d73c43e6;
use __globals::__param_arr_DATARMNETc5d73c43e6;
use __globals::__param_str_DATARMNETc5d73c43e6;
use __globals::__param_DATARMNETc5d73c43e6;
pub use __globals::DATARMNETf4aa8ec23f;
use __globals::__param_arr_DATARMNETf4aa8ec23f;
use __globals::__param_str_DATARMNETf4aa8ec23f;
use __globals::__param_DATARMNETf4aa8ec23f;
pub use __globals::DATARMNET6d75219ffb;
use __globals::__param_arr_DATARMNET6d75219ffb;
use __globals::__param_str_DATARMNET6d75219ffb;
use __globals::__param_DATARMNET6d75219ffb;
pub use __globals::DATARMNETb7ddf3c5dd;
use __globals::__param_arr_DATARMNETb7ddf3c5dd;
use __globals::__param_str_DATARMNETb7ddf3c5dd;
use __globals::__param_DATARMNETb7ddf3c5dd;
pub use __globals::DATARMNET14ed771dfb;
use __globals::__param_arr_DATARMNET14ed771dfb;
use __globals::__param_str_DATARMNET14ed771dfb;
use __globals::__param_DATARMNET14ed771dfb;
pub use __globals::DATARMNETea75c7b6f6;
use __globals::__param_str_DATARMNETea75c7b6f6;
use __globals::__param_DATARMNETea75c7b6f6;
pub use __globals::DATARMNET7d18c0bcf8;
use __globals::__param_str_DATARMNET7d18c0bcf8;
use __globals::__param_DATARMNET7d18c0bcf8;
pub use __globals::DATARMNET227d2ff866;
use __globals::__param_str_DATARMNET227d2ff866;
use __globals::__param_DATARMNET227d2ff866;
pub use __globals::DATARMNETa1ac2608b5;
use __globals::__param_str_DATARMNETa1ac2608b5;
use __globals::__param_DATARMNETa1ac2608b5;
pub use __globals::DATARMNET12565c8f98;
use __globals::__param_str_DATARMNET12565c8f98;
use __globals::__param_DATARMNET12565c8f98;
pub use __globals::DATARMNET365ddeca1c;
use __globals::__param_str_DATARMNET365ddeca1c;
use __globals::__param_DATARMNET365ddeca1c;
pub use __globals::DATARMNETbc049ffc4c;
use __globals::__param_arr_DATARMNETbc049ffc4c;
use __globals::__param_str_DATARMNETbc049ffc4c;
use __globals::__param_DATARMNETbc049ffc4c;
pub use __globals::DATARMNET65393dea13;
use __globals::__param_arr_DATARMNET65393dea13;
use __globals::__param_str_DATARMNET65393dea13;
use __globals::__param_DATARMNET65393dea13;
pub use __globals::DATARMNET4ac8af832c;
use __globals::__param_str_DATARMNET4ac8af832c;
use __globals::__param_DATARMNET4ac8af832c;
pub use __globals::DATARMNETa7909611da;
use __globals::__param_str_DATARMNETa7909611da;
use __globals::__param_DATARMNETa7909611da;
pub use __globals::DATARMNET84413d1257;
use __globals::__param_arr_DATARMNET84413d1257;
use __globals::__param_str_DATARMNET84413d1257;
use __globals::__param_DATARMNET84413d1257;
pub use __globals::DATARMNET443cf5aaaf;
use __globals::__param_arr_DATARMNET443cf5aaaf;
use __globals::__param_str_DATARMNET443cf5aaaf;
use __globals::__param_DATARMNET443cf5aaaf;
pub use __globals::DATARMNETd75e474598;
use __globals::__param_arr_DATARMNETd75e474598;
use __globals::__param_str_DATARMNETd75e474598;
use __globals::__param_DATARMNETd75e474598;
pub use __globals::DATARMNET25c61a512c;
use __globals::__param_str_DATARMNET25c61a512c;
use __globals::__param_DATARMNET25c61a512c;
pub use __globals::DATARMNET1ad396a890;
use __globals::__param_str_DATARMNET1ad396a890;
use __globals::__param_DATARMNET1ad396a890;
pub use __globals::DATARMNET121c8bc82a;
use __globals::__param_str_DATARMNET121c8bc82a;
use __globals::__param_DATARMNET121c8bc82a;
pub use __globals::DATARMNETf55430ea0a;
use __globals::__param_str_DATARMNETf55430ea0a;
use __globals::__param_DATARMNETf55430ea0a;
pub use __globals::DATARMNET756bdd424a;
use __globals::__param_str_DATARMNET756bdd424a;
use __globals::__param_DATARMNET756bdd424a;
pub use __globals::DATARMNET58b009b16b;
use __globals::__param_str_DATARMNET58b009b16b;
use __globals::__param_DATARMNET58b009b16b;
pub use __globals::DATARMNET930a441406;
use __globals::__param_arr_DATARMNET930a441406;
use __globals::__param_str_DATARMNET930a441406;
use __globals::__param_DATARMNET930a441406;
pub use __globals::DATARMNET68d84e7b98;
use __globals::__param_arr_DATARMNET68d84e7b98;
use __globals::__param_str_DATARMNET68d84e7b98;
use __globals::__param_DATARMNET68d84e7b98;
pub use __globals::DATARMNET3874292c18;
use __globals::__param_str_DATARMNET3874292c18;
use __globals::__param_DATARMNET3874292c18;
pub use __globals::DATARMNETbb1a9dff8b;
use __globals::__param_str_DATARMNETbb1a9dff8b;
use __globals::__param_DATARMNETbb1a9dff8b;
pub use __globals::DATARMNETd619186789;
use __globals::__param_str_DATARMNETd619186789;
use __globals::__param_DATARMNETd619186789;
pub use __globals::DATARMNETaf95716235;
use __globals::__param_str_DATARMNETaf95716235;
use __globals::__param_DATARMNETaf95716235;
pub use __globals::DATARMNET7e039054c6;
use __globals::__param_str_DATARMNET7e039054c6;
use __globals::__param_DATARMNET7e039054c6;
pub use __globals::DATARMNET68dc14b50d;
use __globals::__param_str_DATARMNET68dc14b50d;
use __globals::__param_DATARMNET68dc14b50d;
pub use __globals::rmnet_shs_no_sync_off;
use __globals::__param_str_rmnet_shs_no_sync_off;
use __globals::__param_rmnet_shs_no_sync_off;
pub use __globals::DATARMNET952c960091;
use __globals::__param_str_DATARMNET952c960091;
use __globals::__param_DATARMNET952c960091;

