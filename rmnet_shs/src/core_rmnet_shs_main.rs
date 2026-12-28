// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_shs_main
// Source: qcom/opensource/datarmnet-ext/shs/rmnet_shs_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_shs_t2_trace_print_icmp_rx"]
    fn trace_print_icmp_rx(skb: *mut sk_buff, ip_proto: u16, r#type: u8, sequence: u16, saddr: *const u8, daddr: *const u8);
    #[link_name = "__kabi_wrap_rmnet_shs_t2_trace_print_icmp_rx_enabled"]
    fn trace_print_icmp_rx_enabled() -> bool;
    #[link_name = "__kabi_wrap_rmnet_shs_t2_trace_rmnet_shs_err"]
    fn trace_rmnet_shs_err(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_shs_t2_trace_rmnet_shs_high"]
    fn trace_rmnet_shs_high(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_shs_t2_trace_rmnet_shs_low"]
    fn trace_rmnet_shs_low(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut verinfo: [*mut u8; 11] = unsafe { { let mut __init: [*mut u8; 11] = core::mem::zeroed();
__init[0] = ((b"77ef4226\0".as_ptr()) as *mut u8);
__init[1] = ((b"7025ca0f\0".as_ptr()) as *mut u8);
__init[2] = ((b"20dd85e1\0".as_ptr()) as *mut u8);
__init[3] = ((b"08116b3c\0".as_ptr()) as *mut u8);
__init[4] = ((b"33d1744f\0".as_ptr()) as *mut u8);
__init[5] = ((b"148a8c9c\0".as_ptr()) as *mut u8);
__init[6] = ((b"1acc8362\0".as_ptr()) as *mut u8);
__init[7] = ((b"f855e9c0\0".as_ptr()) as *mut u8);
__init[8] = ((b"0b140f5e\0".as_ptr()) as *mut u8);
__init[9] = ((b"e619dd08\0".as_ptr()) as *mut u8);
__init[10] = ((b"670244c5\0".as_ptr()) as *mut u8);
__init } };
    pub static __param_arr_verinfo: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((11 as u64)) as u32);
__init.num = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init.ops = (((&raw const (param_ops_charp))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (verinfo))) as *mut *mut u8)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_verinfo: [u8; 8] = [118u8, 101u8, 114u8, 105u8, 110u8, 102u8, 111u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_verinfo: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_verinfo))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
__init.perm = (((292 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arr = (((&raw const (__param_arr_verinfo))) as *const kparam_array);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET3764d083f0: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETbfe1afe595: [hlist_head; 512] = unsafe { { let mut __init: [hlist_head; 512] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 511 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET0997c5650d: [DATARMNETe600c5b727; 8] = [unsafe { core::mem::zeroed() }; 8];
    #[unsafe(no_mangle)]
    pub static mut DATARMNETcff375d916: [i32; 8] = [0 as i32; 8];
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET064fbe9e3a: u32 = (0 as u32);
    pub static __param_str_DATARMNET064fbe9e3a: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 48u8, 54u8, 52u8, 102u8, 98u8, 101u8, 57u8, 101u8, 51u8, 97u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET064fbe9e3a: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET064fbe9e3a))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET064fbe9e3a))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNETe4a6d22824: u32 = (((200 as i32)) as u32);
    pub static __param_str_DATARMNETe4a6d22824: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 101u8, 52u8, 97u8, 54u8, 100u8, 50u8, 50u8, 56u8, 50u8, 52u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETe4a6d22824: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETe4a6d22824))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETe4a6d22824))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNETaf998640fd: u32 = (((850 as i32)) as u32);
    pub static __param_str_DATARMNETaf998640fd: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 97u8, 102u8, 57u8, 57u8, 56u8, 54u8, 52u8, 48u8, 102u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETaf998640fd: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETaf998640fd))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETaf998640fd))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET566e381630: u32 = (((140 as i32)) as u32);
    pub static __param_str_DATARMNET566e381630: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 53u8, 54u8, 54u8, 101u8, 51u8, 56u8, 49u8, 54u8, 51u8, 48u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET566e381630: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET566e381630))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET566e381630))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNETf4cacbb5dc: u32 = (((7000 as i32)) as u32);
    pub static __param_str_DATARMNETf4cacbb5dc: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 102u8, 52u8, 99u8, 97u8, 99u8, 98u8, 98u8, 53u8, 100u8, 99u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETf4cacbb5dc: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETf4cacbb5dc))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETf4cacbb5dc))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET673cf85e28: u32 = (0 as u32);
    pub static __param_str_DATARMNET673cf85e28: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 54u8, 55u8, 51u8, 99u8, 102u8, 56u8, 53u8, 101u8, 50u8, 56u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET673cf85e28: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET673cf85e28))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET673cf85e28))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNETcb9ef310a4: u32 = (0 as u32);
    pub static __param_str_DATARMNETcb9ef310a4: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 99u8, 98u8, 57u8, 101u8, 102u8, 51u8, 49u8, 48u8, 97u8, 52u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNETcb9ef310a4: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNETcb9ef310a4))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNETcb9ef310a4))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET2be16c76ac: u32 = (((50 as i32)) as u32);
    pub static __param_str_DATARMNET2be16c76ac: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 50u8, 98u8, 101u8, 49u8, 54u8, 99u8, 55u8, 54u8, 97u8, 99u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET2be16c76ac: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET2be16c76ac))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET2be16c76ac))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETecc0627c70: DATARMNETa6b20d7e8b = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut shs_rx_work: DATARMNET37ef896af8 = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET016351c9e4: u32 = (0 as u32);
    pub static mut DATARMNET105c85d84c: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(DATARMNET2aa4ef6ff9);
__init } };
    pub static DATARMNETef42b9f0b2: rmnet_module_hook_register_info = unsafe { { let mut __init: rmnet_module_hook_register_info = core::mem::zeroed();
__init.hooknum = (2 as i32);
__init.func = ((DATARMNET756778f14f as *const ()) as *mut core::ffi::c_void);
__init } };
    pub static DATARMNET28a9685974: rmnet_module_hook_register_info = unsafe { { let mut __init: rmnet_module_hook_register_info = core::mem::zeroed();
__init.hooknum = (4 as i32);
__init.func = ((DATARMNET2594c2fa60 as *const ()) as *mut core::ffi::c_void);
__init } };
}
use __globals::verinfo;
use __globals::__param_arr_verinfo;
use __globals::__param_str_verinfo;
use __globals::__param_verinfo;
pub use __globals::DATARMNET3764d083f0;
pub use __globals::DATARMNETbfe1afe595;
pub use __globals::DATARMNET0997c5650d;
pub use __globals::DATARMNETcff375d916;
pub use __globals::DATARMNET064fbe9e3a;
use __globals::__param_str_DATARMNET064fbe9e3a;
use __globals::__param_DATARMNET064fbe9e3a;
pub use __globals::DATARMNETe4a6d22824;
use __globals::__param_str_DATARMNETe4a6d22824;
use __globals::__param_DATARMNETe4a6d22824;
pub use __globals::DATARMNETaf998640fd;
use __globals::__param_str_DATARMNETaf998640fd;
use __globals::__param_DATARMNETaf998640fd;
pub use __globals::DATARMNET566e381630;
use __globals::__param_str_DATARMNET566e381630;
use __globals::__param_DATARMNET566e381630;
pub use __globals::DATARMNETf4cacbb5dc;
use __globals::__param_str_DATARMNETf4cacbb5dc;
use __globals::__param_DATARMNETf4cacbb5dc;
pub use __globals::DATARMNET673cf85e28;
use __globals::__param_str_DATARMNET673cf85e28;
use __globals::__param_DATARMNET673cf85e28;
pub use __globals::DATARMNETcb9ef310a4;
use __globals::__param_str_DATARMNETcb9ef310a4;
use __globals::__param_DATARMNETcb9ef310a4;
pub use __globals::DATARMNET2be16c76ac;
use __globals::__param_str_DATARMNET2be16c76ac;
use __globals::__param_DATARMNET2be16c76ac;
pub use __globals::DATARMNETecc0627c70;
pub use __globals::shs_rx_work;
pub use __globals::DATARMNET016351c9e4;
use __globals::DATARMNET105c85d84c;
use __globals::DATARMNETef42b9f0b2;
use __globals::DATARMNET28a9685974;

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET713da9913c(mut DATARMNETb4180393e4: *mut netdev_rx_queue, mut cpu: u8, mut DATARMNET5780499e9c: u8) -> i64 {
    let mut DATARMNETaeb4918e65: *mut rps_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rps_map);
    let mut map: *mut rps_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rps_map);
    let mut mask: [cpumask; 1] = core::mem::zeroed::<[cpumask; 1]>();
    map = { let mut __UNIQUE_ID_rcu_1142: *mut rps_map = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNETb4180393e4)).rps_map)) as *mut *mut rps_map)) as *const *mut rps_map)) as *const *mut rps_map) };
{
}
__UNIQUE_ID_rcu_1142 };
    if !(map).is_null() {
        (*((((&raw mut (*(map)).cpus)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = ((cpu) as u16);
        (*(map)).len = (((1 as i32)) as u32);
        if ((((((1 as i32)) << ((((cpu) as i32)) as u32))) & ((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)))) != 0 {
            { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((9 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((8 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        return (0 as i64);
    }
    if (!(alloc_cpumask_var((((&raw mut (mask))) as *mut [cpumask; 1]), (2080 as u32)))) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    cpumask_set_cpu(((cpu) as u32), (((((&raw mut (mask))) as *mut [cpumask; 1])) as *mut cpumask));
    map = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((({ let mut __UNIQUE_ID_x__1144: u32 = (((((24u64)).wrapping_add(((((cpumask_weight((((((&raw mut (mask))) as *mut cpumask)) as *const cpumask))) as u64)).wrapping_mul((2u64)))))) as u32);
let mut __UNIQUE_ID_y__1145: u32 = (((64 as i32)) as u32);
(if ((__UNIQUE_ID_x__1144) > (__UNIQUE_ID_y__1145)) { __UNIQUE_ID_x__1144 } else { __UNIQUE_ID_y__1145 }) }) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((({ let mut __UNIQUE_ID_x__1144: u32 = (((((24u64)).wrapping_add(((((cpumask_weight((((((&raw mut (mask))) as *mut cpumask)) as *const cpumask))) as u64)).wrapping_mul((2u64)))))) as u32);
let mut __UNIQUE_ID_y__1145: u32 = (((64 as i32)) as u32);
(if ((__UNIQUE_ID_x__1144) > (__UNIQUE_ID_y__1145)) { __UNIQUE_ID_x__1144 } else { __UNIQUE_ID_y__1145 }) }) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rps_map);
    if (!(!(map).is_null())) {
        free_cpumask_var((((&raw mut (mask))) as *mut cpumask));
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (*(map)).cpus)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = ((cpu) as u16);
    (*(map)).len = (((1 as i32)) as u32);
    if ((((((1 as i32)) << ((((cpu) as i32)) as u32))) & ((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)))) != 0 {
        { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((9 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((8 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    rcu_read_lock();
    DATARMNETaeb4918e65 = { let mut __UNIQUE_ID_rcu_1146: *mut rps_map = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(DATARMNETb4180393e4)).rps_map)) as *mut *mut rps_map)) as *const *mut rps_map)) as *const *mut rps_map) };
{
}
__UNIQUE_ID_rcu_1146 };
    { let mut _r_a_p__v: u64 = ((map) as u64);
{
    {
    }
    {
        let mut __p: *mut *mut rps_map = (((&raw mut (*(DATARMNETb4180393e4)).rps_map)) as *mut *mut rps_map);
        let mut __u: __anon_rec_0cdba33b6e73 = { let mut __init: __anon_rec_0cdba33b6e73 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut rps_map);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_rmnet_shs_rmnet_shs_main_1(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
    kfree(((DATARMNETaeb4918e65) as *const core::ffi::c_void));
    free_cpumask_var((((&raw mut (mask))) as *mut cpumask));
    rcu_read_unlock();
    return (0 as i64);
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET9303cec796(mut skb: *mut sk_buff, mut ret: *mut u8) -> i32 {
    let mut DATARMNETbd864aa442: i32 = 0 as i32;
    let mut ip4h: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut DATARMNETc00baf31c3: iphdr = core::mem::zeroed::<iphdr>();
    let mut ip6h: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
    let mut DATARMNETcf1d9e2c1e: ipv6hdr = core::mem::zeroed::<ipv6hdr>();
    let mut DATARMNET7b34b7b5be: *const ipv6_opt_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipv6_opt_hdr);
    let mut DATARMNET1688a97aa4: ipv6_opt_hdr = core::mem::zeroed::<ipv6_opt_hdr>();
    let mut DATARMNETe30c7cdaf5: i64 = 0 as i64;
    let mut time: timespec64 = core::mem::zeroed::<timespec64>();
    let mut DATARMNET441081ddc0: i32 = 0 as i32;
    let mut saddr: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut daddr: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut ip_proto: u16 = 0 as u16;
    let mut sequence: u16 = 0 as u16;
    let mut r#type: u8 = 0 as u8;
    let mut icmphdr: *mut icmphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icmphdr);
    let mut DATARMNET5aa29a2264: icmphdr = core::mem::zeroed::<icmphdr>();
    let mut saddr__1: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut daddr__2: [u8; 48] = core::mem::zeroed::<[u8; 48]>();
    let mut ip_proto__3: u16 = 0 as u16;
    let mut sequence__4: u16 = 0 as u16;
    let mut r#type__5: u8 = 0 as u8;
    let mut icmp6hdr: *mut icmp6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icmp6hdr);
    let mut DATARMNETaa41336581: icmp6hdr = core::mem::zeroed::<icmp6hdr>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                DATARMNETbd864aa442 = (0 as i32);
                if (rmnet_module_hook_perf_ingress((((&raw mut (DATARMNET441081ddc0))) as *mut i32), skb)) != 0 {
                    if (!((DATARMNET441081ddc0) != 0)) {
                        __kforge_lbl = 7; continue '__kforge_sm;
                    }
                }
                match (((((*(skb)).protocol) as i32)) as i128) {
                    8 => '__kf_sw_1: {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    56710 => '__kf_sw_1: {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    },
                    _ => '__kf_sw_1: {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    },
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_0
            1 => {
                ip4h = ((DATARMNETefcaf5fbe9(skb, (0 as u32), (((20u64)) as u32), (((((&raw mut (DATARMNETc00baf31c3))) as *mut iphdr)) as *mut core::ffi::c_void))) as *mut iphdr);
                if (!(!(ip4h).is_null())) {
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if (((!(ip_is_fragment(((ip4h) as *const iphdr))))) && ((((((((*(ip4h)).protocol) as i32)) == ((6 as i32)))) || ((((((*(ip4h)).protocol) as i32)) == ((17 as i32))))))) {
                    DATARMNETbd864aa442 = (1 as i32);
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if (((((*(ip4h)).protocol) as i32)) == ((1 as i32))) {
                    (*(skb)).hash = (0 as u32);
                    sk_buff::__bf_set_sw_hash(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                    ktime_get_boottime_ts64((((&raw mut (time))) as *mut timespec64));
                    DATARMNETe30c7cdaf5 = ktime_ms_delta(ktime_set((time).tv_sec, (((time).tv_nsec) as u64)), (DATARMNETecc0627c70).DATARMNETdd3caf9200);
                    if hrtimer_active((((((&raw mut (DATARMNETecc0627c70).hrtimer_wake)) as *mut hrtimer)) as *const hrtimer)) {
                        hrtimer_cancel((((&raw mut (DATARMNETecc0627c70).hrtimer_wake)) as *mut hrtimer));
                        hrtimer_start((((&raw mut (DATARMNETecc0627c70).hrtimer_wake)) as *mut hrtimer), ns_to_ktime((((1200000000 as i32)) as u64)), (((3 as i32)) as u32));
                        DATARMNET064fbe9e3a = (((2 as i32)) as u32);
                    } else {
                        hrtimer_start((((&raw mut (DATARMNETecc0627c70).hrtimer_wake)) as *mut hrtimer), ns_to_ktime((((1200000000 as i32)) as u64)), (((3 as i32)) as u32));
                        __pm_stay_awake((DATARMNETecc0627c70).ws);
                        DATARMNET064fbe9e3a = (((2 as i32)) as u32);
                    }
                    if (!(hrtimer_active((((((&raw mut (DATARMNETecc0627c70).DATARMNET645fb3b468)) as *mut hrtimer)) as *const hrtimer)))) {
                        hrtimer_start((((&raw mut (DATARMNETecc0627c70).DATARMNET645fb3b468)) as *mut hrtimer), ns_to_ktime((((950000000 as i32)) as u64)), (((3 as i32)) as u32));
                        if ((((DATARMNETe30c7cdaf5) > ((((200 as i32)) as i64)))) && (((DATARMNETecc0627c70).DATARMNETdd3caf9200) != 0)) {
                            { let __lp = ((((((&raw mut (DATARMNET930a441406))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        } else {
                            (*(ret)) = (((1 as i32)) as u8);
                        }
                    } else {
                        { let __lp = ((((((&raw mut (DATARMNET930a441406))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    if trace_print_icmp_rx_enabled() {
                        ip_proto = (0 as u16);
                        sequence = (0 as u16);
                        r#type = (0 as u8);
                        memset((((((&raw mut (saddr))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((48 as i32)) as u64));
                        memset((((((&raw mut (daddr))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((48 as i32)) as u64));
                        icmphdr = ((DATARMNETefcaf5fbe9(skb, ((((((iphdr::__bf_get_ihl(((ip4h) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as u32), (((8u64)) as u32), (((((&raw mut (DATARMNET5aa29a2264))) as *mut icmphdr)) as *mut core::ffi::c_void))) as *mut icmphdr);
                        if (!(!(icmphdr).is_null())) {
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                        if (((((((*(icmphdr)).r#type) as i32)) != ((0 as i32)))) && ((((((*(icmphdr)).r#type) as i32)) != ((8 as i32))))) {
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                        ip_proto = (((((((8 as i32)) as u16)) as i32)) as u16);
                        r#type = (*(icmphdr)).r#type;
                        sequence = (((*(icmphdr)).un).echo).sequence;
                        snprintf((((&raw mut (saddr))) as *mut u8), (((48 as i32)) as u64), ((b"%pI4\0".as_ptr()) as *const u8), (((&raw mut (*(ip4h)).saddr)) as *mut u32));
                        snprintf((((&raw mut (daddr))) as *mut u8), (((48 as i32)) as u64), ((b"%pI4\0".as_ptr()) as *const u8), (((&raw mut (*(ip4h)).daddr)) as *mut u32));
                        trace_print_icmp_rx(skb, ip_proto, r#type, sequence, (((((&raw mut (saddr))) as *mut u8)) as *const u8), (((((&raw mut (daddr))) as *mut u8)) as *const u8));
                    }
                } else {
                    if (((((*(ip4h)).protocol) as i32)) == ((50 as i32))) {
                        (*(skb)).hash = (((11184810 as i32)) as u32);
                        sk_buff::__bf_set_sw_hash(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                        { let __old = DATARMNETcb9ef310a4; let __nv = (__old).wrapping_add(1); DATARMNETcb9ef310a4 = __nv; __old };
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: DATARMNET03fd0cd6e6
            2 => {
                __kforge_lbl = 6; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_1
            3 => {
                ip6h = ((DATARMNETefcaf5fbe9(skb, (0 as u32), (((40u64)) as u32), (((((&raw mut (DATARMNETcf1d9e2c1e))) as *mut ipv6hdr)) as *mut core::ffi::c_void))) as *mut ipv6hdr);
                if (!(!(ip6h).is_null())) {
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if (((!((((((*(ip6h)).nexthdr) as i32)) == ((44 as i32)))))) && ((((((((*(ip6h)).nexthdr) as i32)) == ((6 as i32)))) || ((((((*(ip6h)).nexthdr) as i32)) == ((17 as i32))))))) {
                    DATARMNETbd864aa442 = (1 as i32);
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if (((((*(ip6h)).nexthdr) as i32)) == ((58 as i32))) {
                    (*(skb)).hash = (0 as u32);
                    sk_buff::__bf_set_sw_hash(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                    ktime_get_boottime_ts64((((&raw mut (time))) as *mut timespec64));
                    DATARMNETe30c7cdaf5 = ktime_ms_delta(ktime_set((time).tv_sec, (((time).tv_nsec) as u64)), (DATARMNETecc0627c70).DATARMNETdd3caf9200);
                    if hrtimer_active((((((&raw mut (DATARMNETecc0627c70).hrtimer_wake)) as *mut hrtimer)) as *const hrtimer)) {
                        hrtimer_cancel((((&raw mut (DATARMNETecc0627c70).hrtimer_wake)) as *mut hrtimer));
                        hrtimer_start((((&raw mut (DATARMNETecc0627c70).hrtimer_wake)) as *mut hrtimer), ns_to_ktime((((1200000000 as i32)) as u64)), (((3 as i32)) as u32));
                        DATARMNET064fbe9e3a = (((2 as i32)) as u32);
                    } else {
                        hrtimer_start((((&raw mut (DATARMNETecc0627c70).hrtimer_wake)) as *mut hrtimer), ns_to_ktime((((1200000000 as i32)) as u64)), (((3 as i32)) as u32));
                        __pm_stay_awake((DATARMNETecc0627c70).ws);
                        DATARMNET064fbe9e3a = (((2 as i32)) as u32);
                    }
                    if (!(hrtimer_active((((((&raw mut (DATARMNETecc0627c70).DATARMNET645fb3b468)) as *mut hrtimer)) as *const hrtimer)))) {
                        hrtimer_start((((&raw mut (DATARMNETecc0627c70).DATARMNET645fb3b468)) as *mut hrtimer), ns_to_ktime((((950000000 as i32)) as u64)), (((3 as i32)) as u32));
                        if ((((DATARMNETe30c7cdaf5) > ((((200 as i32)) as i64)))) && (((DATARMNETecc0627c70).DATARMNETdd3caf9200) != 0)) {
                            { let __lp = ((((((&raw mut (DATARMNET930a441406))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        } else {
                            (*(ret)) = (((1 as i32)) as u8);
                        }
                    } else {
                        { let __lp = ((((((&raw mut (DATARMNET930a441406))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    if trace_print_icmp_rx_enabled() {
                        ip_proto__3 = (0 as u16);
                        sequence__4 = (0 as u16);
                        r#type__5 = (0 as u8);
                        memset((((((&raw mut (saddr__1))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((48 as i32)) as u64));
                        memset((((((&raw mut (daddr__2))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((48 as i32)) as u64));
                        icmp6hdr = ((DATARMNETefcaf5fbe9(skb, (((40u64)) as u32), (((8u64)) as u32), (((((&raw mut (DATARMNETaa41336581))) as *mut icmp6hdr)) as *mut core::ffi::c_void))) as *mut icmp6hdr);
                        if (!(!(icmp6hdr).is_null())) {
                            __kforge_lbl = 4; continue '__kforge_sm;
                        }
                        if (((((((*(icmp6hdr)).icmp6_type) as i32)) != ((128 as i32)))) && ((((((*(icmp6hdr)).icmp6_type) as i32)) != ((129 as i32))))) {
                            __kforge_lbl = 4; continue '__kforge_sm;
                        }
                        ip_proto__3 = (((((((56710 as i32)) as u16)) as i32)) as u16);
                        r#type__5 = (*(icmp6hdr)).icmp6_type;
                        sequence__4 = (((*(icmp6hdr)).icmp6_dataun).u_echo).sequence;
                        snprintf((((&raw mut (saddr__1))) as *mut u8), (((48 as i32)) as u64), ((b"%pI6\0".as_ptr()) as *const u8), (((&raw mut (*(ip6h)).saddr)) as *mut in6_addr));
                        snprintf((((&raw mut (daddr__2))) as *mut u8), (((48 as i32)) as u64), ((b"%pI6\0".as_ptr()) as *const u8), (((&raw mut (*(ip6h)).daddr)) as *mut in6_addr));
                        trace_print_icmp_rx(skb, ip_proto__3, r#type__5, sequence__4, (((((&raw mut (saddr__1))) as *mut u8)) as *const u8), (((((&raw mut (daddr__2))) as *mut u8)) as *const u8));
                    }
                } else {
                    if (((((*(ip6h)).nexthdr) as i32)) == ((50 as i32))) {
                        (*(skb)).hash = (((11184810 as i32)) as u32);
                        sk_buff::__bf_set_sw_hash(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                        { let __old = DATARMNETcb9ef310a4; let __nv = (__old).wrapping_add(1); DATARMNETcb9ef310a4 = __nv; __old };
                    } else {
                        if (((((*(ip6h)).nexthdr) as i32)) == ((44 as i32))) {
                            if (((((((*(skb)).len) as u64)).wrapping_sub((40u64)))) < ((((((2u64)) as i32)) as u64))) {
                                __kforge_lbl = 6; continue '__kforge_sm;
                            }
                            DATARMNET7b34b7b5be = ((skb_header_pointer(((skb) as *const sk_buff), (((40u64)) as i32), (((2u64)) as i32), (((((&raw mut (DATARMNET1688a97aa4))) as *mut ipv6_opt_hdr)) as *mut core::ffi::c_void))) as *const ipv6_opt_hdr);
                            if ((!(DATARMNET7b34b7b5be).is_null()) && (((((core::ptr::read_unaligned(((&raw const (*(DATARMNET7b34b7b5be)).nexthdr)) as *const u8)) as i32)) == ((50 as i32))))) {
                                (*(skb)).hash = (((11184810 as i32)) as u32);
                                sk_buff::__bf_set_sw_hash(((skb) as *mut sk_buff), (((1 as i32)) as u8));
                                { let __old = DATARMNETcb9ef310a4; let __nv = (__old).wrapping_add(1); DATARMNETcb9ef310a4 = __nv; __old };
                            }
                        }
                    }
                }
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: DATARMNETf623862dd4
            4 => {
                __kforge_lbl = 6; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_2
            5 => {
                __kforge_lbl = 6; continue '__kforge_sm;
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_swend_0
            6 => {
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: done
            7 => {
                {
                    if (DATARMNET756bdd424a) != 0 {
                        trace_rmnet_shs_low((((2 as i32)) as u8), (((10 as i32)) as u8), ((DATARMNETbd864aa442) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((skb) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    }
                }
                return DATARMNETbd864aa442;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 222
unsafe extern "C" fn DATARMNETfa919d00dc(mut cpu: i32, mut DATARMNET8a461bad56: i32) {
    let mut DATARMNET2e47295bf1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut DATARMNET736ac5582e: *mut timespec64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timespec64);
    let mut DATARMNETb64270afc1: i64 = 0 as i64;
    let mut DATARMNETa67155ba38: i32 = (((if ((DATARMNETa1ac2608b5) < ((((5 as i32)) as u32))) { (((5 as i32)) as u32) } else { DATARMNETa1ac2608b5 })) as i32);
    ktime_get_boottime_ts64((((&raw mut (DATARMNET2e47295bf1))) as *mut timespec64));
    DATARMNET736ac5582e = (((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((cpu) as isize))).DATARMNET251b97a380)) as *mut timespec64);
    DATARMNETb64270afc1 = (((((((((DATARMNET2e47295bf1).tv_sec).wrapping_sub((*(DATARMNET736ac5582e)).tv_sec))).wrapping_mul((((1000000000 as i32)) as i64)))).wrapping_add((DATARMNET2e47295bf1).tv_nsec))).wrapping_sub((*(DATARMNET736ac5582e)).tv_nsec));
    if ((DATARMNETb64270afc1) >= (((((DATARMNETa67155ba38).wrapping_mul((1000000 as i32)))) as i64))) {
        if ((((((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((cpu) as isize))).DATARMNETe61d62310f) as u32)) > ((*((((&raw mut (DATARMNETd75e474598))) as *mut u32)).wrapping_offset((cpu) as isize)))) {
            (*((((&raw mut (DATARMNETd75e474598))) as *mut u32)).wrapping_offset((cpu) as isize)) = ((((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((cpu) as isize))).DATARMNETe61d62310f) as u32);
        }
        (((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((cpu) as isize))).DATARMNET251b97a380).tv_sec = (DATARMNET2e47295bf1).tv_sec;
        (((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((cpu) as isize))).DATARMNET251b97a380).tv_nsec = (DATARMNET2e47295bf1).tv_nsec;
        ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((cpu) as isize))).DATARMNETe61d62310f = DATARMNET8a461bad56;
    } else {
        { let __lp = ((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((cpu) as isize))).DATARMNETe61d62310f)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(DATARMNET8a461bad56); *__lp = __nv; __nv };
    }
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe767554e6e(mut skb: *mut sk_buff) {
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((4 as i32)) as u8), (((13 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((skb) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    netif_receive_skb(skb);
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET514ce0bf59(mut skb: *mut sk_buff) {
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((4 as i32)) as u8), (((13 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((skb) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    netif_rx(skb);
}

// source line 244
unsafe extern "C" fn DATARMNET0e315f0262(mut skb: *mut sk_buff, mut DATARMNETf8272cfb41: u16) -> *mut sk_buff {
    let mut shinfo: *mut skb_shared_info = ((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info);
    let mut DATARMNET6643e66666: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut tmp: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut gso_size: u16 = (*(shinfo)).gso_size;
    let mut gso_segs: u16 = (*(shinfo)).gso_segs;
    let mut gso_type: u32 = (*(shinfo)).gso_type;
    if ((((DATARMNETf8272cfb41) as i32)) >= (((gso_segs) as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    (*(shinfo)).gso_segs = (({ let __a: i32 = ((((((gso_segs) as i32)).wrapping_add(((DATARMNETf8272cfb41) as i32)))).wrapping_sub((1 as i32))); let __b: i32 = ((DATARMNETf8272cfb41) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (*(shinfo)).gso_size = ((((((gso_size) as i32)).wrapping_mul(((DATARMNETf8272cfb41) as i32)))) as u16);
    DATARMNET6643e66666 = __skb_gso_segment(skb, (1 as u64), ((0 as i32)) != 0, (0 as u32));
    if core::hint::unlikely(IS_ERR_OR_NULL(((DATARMNET6643e66666) as *const core::ffi::c_void))) {
        (*(shinfo)).gso_size = gso_size;
        (*(shinfo)).gso_segs = gso_segs;
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    if ((((DATARMNETf8272cfb41) as i32)) <= ((1 as i32))) {
        return DATARMNET6643e66666;
    }
    {
        tmp = DATARMNET6643e66666;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sk_buff = (*(tmp)).next; tmp = __v; __v }; }
            if !(!(tmp).is_null()) { break '__kf_loop_1; }
            let mut DATARMNETa7dac37e66: *mut skb_shared_info = ((skb_end_pointer(((tmp) as *const sk_buff))) as *mut skb_shared_info);
            (*(DATARMNETa7dac37e66)).gso_type = gso_type;
            (*(DATARMNETa7dac37e66)).gso_size = gso_size;
            if ((((gso_segs) as i32)) >= (((DATARMNETf8272cfb41) as i32))) {
                (*(DATARMNETa7dac37e66)).gso_segs = DATARMNETf8272cfb41;
            } else {
                (*(DATARMNETa7dac37e66)).gso_segs = gso_segs;
            }
            { let __old = gso_segs; let __nv = __old.wrapping_sub(((((DATARMNETf8272cfb41) as i32)) as u16)); gso_segs = __nv; __nv };
            if ((((gso_segs) as i32)) <= ((1 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    return DATARMNET6643e66666;
}

// source line 259
unsafe extern "C" fn DATARMNET21243b86ae(mut DATARMNETe08e18123e: *mut sk_buff, mut DATARMNETf345c1d909: u8, mut DATARMNET87636d0152: u16) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETcebafc57a4: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNET39bcb0d197: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut count: i32 = (0 as i32);
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((4 as i32)) as u8), (((13 as i32)) as u8), (((1 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNETe08e18123e) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    DATARMNET39bcb0d197 = DATARMNET0e315f0262(DATARMNETe08e18123e, DATARMNET87636d0152);
    if ((DATARMNET39bcb0d197) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
        if ((((DATARMNETf345c1d909) as i32)) == ((0 as i32))) {
            netif_receive_skb(DATARMNETe08e18123e);
        } else {
            netif_rx(DATARMNETe08e18123e);
        }
        return;
    }
    {
        skb = DATARMNET39bcb0d197;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sk_buff = DATARMNETcebafc57a4; skb = __v; __v }; }
            if !(((skb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)))) { break '__kf_loop_1; }
            DATARMNETcebafc57a4 = (*(skb)).next;
            (*(skb)).hash = (*(DATARMNETe08e18123e)).hash;
            (*(skb)).dev = (*(DATARMNETe08e18123e)).dev;
            (*(skb)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            if ((((DATARMNETf345c1d909) as i32)) == ((0 as i32))) {
                netif_receive_skb(skb);
            } else {
                netif_rx(skb);
            }
            { let __old = count; let __nv = __old.wrapping_add((1 as i32)); count = __nv; __nv };
        }
    }
    consume_skb(DATARMNETe08e18123e);
    return;
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET2efb1a51c7(mut node_p: *mut DATARMNET63d7680df2) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut DATARMNET42c3ecbd5e: i32 = (1 as i32);
    let mut idx: u16 = (0 as u16);
    {
        idx = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((*((*(node_p)).DATARMNET341ea38662)).DATARMNET1a1d89d417) & (((DATARMNET42c3ecbd5e) as u32)))) != 0 {
                { let __old = ret; let __nv = (__old).wrapping_add(1); ret = __nv; __old };
            }
            DATARMNET42c3ecbd5e = ((DATARMNET42c3ecbd5e) << (((1 as i32)) as u32));
        }
    }
    return ret;
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET762cfa52fe(mut mask: u8) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut DATARMNETd416f5b047: i32 = ((1 as i32)).wrapping_neg();
    let mut DATARMNET05e5e122cd: u8 = (0 as u8);
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if (!((((((mask) as i32)) & ((((1 as i32)) << ((((i) as i32)) as u32))))) != 0)) {
                continue '__kf_loop_1;
            }
            if (((((mask) as i32)) & ((((1 as i32)) << ((((i) as i32)) as u32))))) != 0 {
                { let __old = DATARMNET05e5e122cd; let __nv = (__old).wrapping_add(1); DATARMNET05e5e122cd = __nv; __old };
            }
            if (list_empty((((((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((i) as isize))).DATARMNET3dc4262f53)) as *mut list_head)) as *const list_head))) != 0 {
                return ((i) as i32);
            }
            if (((((*((((&raw mut (DATARMNETcff375d916))) as *mut i32)).wrapping_offset((i) as isize))) <= (DATARMNETd416f5b047))) || (((DATARMNETd416f5b047) == (((1 as i32)).wrapping_neg())))) {
                ret = ((i) as i32);
                DATARMNETd416f5b047 = (*((((&raw mut (DATARMNETcff375d916))) as *mut i32)).wrapping_offset((i) as isize));
            }
        }
    }
    return ret;
}

// source line 283
unsafe extern "C" fn DATARMNETaef946bb68(mut index: u8, mut mask: u8) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut DATARMNET05e5e122cd: u8 = (0 as u8);
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((((DATARMNET05e5e122cd) as i32)) == (((index) as i32)))) && ((((((mask) as i32)) & ((((1 as i32)) << ((((i) as i32)) as u32))))) != 0)) {
                return ((i) as i32);
            }
            if (((((mask) as i32)) & ((((1 as i32)) << ((((i) as i32)) as u32))))) != 0 {
                { let __old = DATARMNET05e5e122cd; let __nv = (__old).wrapping_add(1); DATARMNET05e5e122cd = __nv; __old };
            }
        }
    }
    return ret;
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET6af33ebb5b(mut DATARMNET63b1a086d5: *mut DATARMNET63d7680df2) -> i32 {
    let mut cpu: i32 = ((1 as i32)).wrapping_neg();
    let mut DATARMNETd4a0b11b47: u8 = 0 as u8;
    let mut DATARMNET7dc3d97229: u8 = 0 as u8;
    if ((*(DATARMNET63b1a086d5)).DATARMNET85c698ec34) != 0 {
        return (((DATARMNETecc0627c70).DATARMNET5c24e1df05) as i32);
    } else {
        if (((((((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset(((*(DATARMNET63b1a086d5)).map_cpu) as isize))).DATARMNETef866573e0) as i32)) != 0) && ((DATARMNET362b15f941((*(DATARMNET63b1a086d5)).map_cpu)) != 0)) {
            cpu = DATARMNET762cfa52fe((((((((((((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))) as u32)) & ((!(DATARMNETf55430ea0a))))) & ((((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as u32)))) as u8));
            if ((((cpu) < ((0 as i32)))) && ((((*(DATARMNET63b1a086d5)).DATARMNET341ea38662) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24))))) {
                cpu = (((*((*(DATARMNET63b1a086d5)).DATARMNET341ea38662)).DATARMNET6e1a4eaf09) as i32);
            }
        } else {
            if (((*(DATARMNET63b1a086d5)).DATARMNET341ea38662) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24))) {
                cpu = (((*((*(DATARMNET63b1a086d5)).DATARMNET341ea38662)).DATARMNET6e1a4eaf09) as i32);
                if ((((((((((1 as i32)) << (((((*(DATARMNET63b1a086d5)).map_cpu) as i32)) as u32))) as u32)) & ((((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as u32)) | (DATARMNETf55430ea0a))))) != 0) || ((!(cpu_active((((*(DATARMNET63b1a086d5)).map_cpu) as u32)))))) {
                    DATARMNETd4a0b11b47 = (((if ((((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)) & ((((1 as i32)) << ((cpu) as u32))))) != 0 { (((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32) } else { (((DATARMNETecc0627c70).DATARMNET637025ccc1) as i32) })) as u8);
                    if (!((((((((((((((DATARMNETd4a0b11b47) as i32)) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))) as u32)) & ((!(DATARMNETf55430ea0a))))) & ((((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as u32)))) & ((((!((((*(DATARMNET63b1a086d5)).map_cpu) as i32)))) as u32)))) != 0)) {
                        DATARMNETd4a0b11b47 = (DATARMNETecc0627c70).DATARMNETf510b48c29;
                    }
                    cpu = DATARMNET762cfa52fe(((((((((((((DATARMNETd4a0b11b47) as i32)) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))) as u32)) & ((!(DATARMNETf55430ea0a))))) & ((((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as u32)))) as u8));
                    if ((((((1 as i32)) << (((((*(DATARMNET63b1a086d5)).map_cpu) as i32)) as u32))) & ((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))) != 0 {
                        { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((10 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    } else {
                        if (!(cpu_active((((*(DATARMNET63b1a086d5)).map_cpu) as u32)))) {
                            { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((22 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                    }
                } else {
                    if ((((((1 as i32)) << ((cpu) as u32))) & ((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))) != 0 {
                        DATARMNETd4a0b11b47 = (((if ((((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)) & ((((1 as i32)) << ((cpu) as u32))))) != 0 { (((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32) } else { (((DATARMNETecc0627c70).DATARMNET637025ccc1) as i32) })) as u8);
                        DATARMNET7dc3d97229 = (((if ((((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)) & ((((1 as i32)) << (((((*(DATARMNET63b1a086d5)).map_cpu) as i32)) as u32))))) != 0 { (((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32) } else { (((DATARMNETecc0627c70).DATARMNET637025ccc1) as i32) })) as u8);
                        if (!((((((((((((DATARMNETd4a0b11b47) as i32)) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))) as u32)) & ((!(DATARMNETf55430ea0a))))) & ((((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as u32)))) != 0)) {
                            DATARMNETd4a0b11b47 = (DATARMNETecc0627c70).DATARMNETf510b48c29;
                        }
                        if ((((DATARMNETd4a0b11b47) as i32)) != (((DATARMNET7dc3d97229) as i32))) {
                            cpu = DATARMNET762cfa52fe(((((((((DATARMNETd4a0b11b47) as i32)) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))) & ((((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as i32)))) as u8));
                        } else {
                            cpu = (((*(DATARMNET63b1a086d5)).map_cpu) as i32);
                        }
                    } else {
                        if (((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((cpu) as isize))).DATARMNETef866573e0) != 0 {
                            cpu = (((*(DATARMNET63b1a086d5)).map_cpu) as i32);
                        }
                    }
                }
            }
        }
    }
    return cpu;
}

// source line 321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETb6bff4a724(mut DATARMNET63b1a086d5: *mut DATARMNET63d7680df2) -> i32 {
    let mut cpu: i32 = 0 as i32;
    let mut idx: i32 = ((1 as i32)).wrapping_neg();
    cpu = DATARMNET6af33ebb5b(DATARMNET63b1a086d5);
    idx = DATARMNET04e8d1b862(((cpu) as u8), (((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as u8));
    if core::hint::unlikely(((idx) < ((0 as i32)))) {
        idx = DATARMNET04e8d1b862((((*(DATARMNET63b1a086d5)).map_cpu) as u8), (((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as u8));
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((6 as i32)) as u8), (((25 as i32)) as u8), (*(DATARMNET63b1a086d5)).hash, ((cpu) as u32), ((idx) as u64), (((3567 as i32)) as u64), ((DATARMNET63b1a086d5) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    return idx;
}

// source line 328
unsafe extern "C" fn DATARMNET2af09ccd0b(mut cpu: i32, mut DATARMNET63a222ae1f: i32, mut DATARMNETea08087fc0: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((((((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((cpu) as isize))).DATARMNETe61d62310f) as u32)) >= ((*((((&raw mut (DATARMNET65393dea13))) as *mut u32)).wrapping_offset((cpu) as isize)))) {
        ret = (4 as i32);
    }
    if (((DATARMNET63a222ae1f) != 0) && (((((DATARMNETeea3cef5b6(((cpu) as u8))).wrapping_add(((DATARMNETea08087fc0) as u32)))) >= ((*((((&raw mut (DATARMNETbc049ffc4c))) as *mut u32)).wrapping_offset((cpu) as isize)))))) {
        ret = (5 as i32);
    }
    return ret;
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET349c3a0cab(mut map_cpu: u16, mut DATARMNETb639f6e1b1: bool) {
    if ((((map_cpu) as i32)) < ((8 as i32))) {
        (if (((DATARMNETb639f6e1b1) as i32)) != 0 { { let __lp = ((((((&raw mut (DATARMNETcff375d916))) as *mut i32)).wrapping_offset((map_cpu) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old } } else { { let __lp = ((((((&raw mut (DATARMNETcff375d916))) as *mut i32)).wrapping_offset((map_cpu) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old } });
    } else {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((21 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETb1157fd5c4(mut DATARMNET42a992465f: u8) {
    if ((((DATARMNET42a992465f) as i32)) >= ((8 as i32))) {
        return;
    }
    rcu_read_lock();
    ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETae196235f2 = ((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((DATARMNET42a992465f) as isize))))) as *mut softnet_data) }))).input_queue_head;
    ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).qtail = ((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((DATARMNET42a992465f) as isize))))) as *mut softnet_data) }))).input_queue_tail;
    rcu_read_unlock();
    ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET96571b28de = ((((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).qtail).wrapping_sub(((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETae196235f2));
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((5 as i32)) as u8), (((22 as i32)) as u8), ((DATARMNET42a992465f) as u32), ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETae196235f2, ((((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).qtail) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
}

// source line 346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe074a09496() {
    let mut DATARMNET42a992465f: u8 = 0 as u8;
    rcu_read_lock();
    {
        DATARMNET42a992465f = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET42a992465f; let __nv = (__old).wrapping_add(1); DATARMNET42a992465f = __nv; __old }; }
            if !(((((DATARMNET42a992465f) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if (!(cpu_active(((DATARMNET42a992465f) as u32)))) {
                continue '__kf_loop_1;
            }
            DATARMNETb1157fd5c4(DATARMNET42a992465f);
            {
                if (DATARMNET756bdd424a) != 0 {
                    trace_rmnet_shs_low((((5 as i32)) as u8), (((22 as i32)) as u8), ((DATARMNET42a992465f) as u32), ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETae196235f2, ((((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).qtail) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
            }
        }
    }
    rcu_read_unlock();
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET765b8ecfba(mut dev: *mut net_device, mut cpu: u8, mut DATARMNET5780499e9c: u8) -> i32 {
    let mut DATARMNETecb92a9ca5: DATARMNET177911299b = core::mem::zeroed::<DATARMNET177911299b>();
    if (rmnet_is_real_dev_registered(((dev) as *const net_device))) != 0 {
        if ((DATARMNET713da9913c((*(dev))._rx, cpu, DATARMNET5780499e9c)) == ((0 as i64))) {
            (DATARMNETecc0627c70).DATARMNETba3f7a11ef = (((((1 as i32)) << ((((cpu) as i32)) as u32))) as u8);
            (DATARMNETecc0627c70).DATARMNET6625085b71 = (DATARMNETecc0627c70).DATARMNET7d667e828e;
            (DATARMNETecc0627c70).DATARMNET7d667e828e = cpu;
            DATARMNET1d4b1eff85((((&raw mut (DATARMNETecb92a9ca5))) as *mut DATARMNET177911299b), (DATARMNETecc0627c70).DATARMNET6625085b71, cpu);
            DATARMNETb5d58adbe7((((&raw mut (DATARMNETecb92a9ca5))) as *mut DATARMNET177911299b));
        } else {
            return ((1 as i32)).wrapping_neg();
        }
    } else {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((25 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return (0 as i32);
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe488c1c396(mut DATARMNET63b1a086d5: *mut DATARMNET63d7680df2, mut DATARMNETd87669e323: u8, mut DATARMNET5447204733: u8) -> i32 {
    let mut DATARMNET5c4a331b9c: i32 = 0 as i32;
    let mut DATARMNETd3673fd5f0: u32 = 0 as u32;
    let mut DATARMNET9bbfe49633: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    let mut DATARMNET5a2e9192f9: i32 = ((1 as i32)).wrapping_neg();
    let mut DATARMNET8ceb7a8cc9: i32 = 0 as i32;
    let mut DATARMNET42a992465f: i32 = 0 as i32;
    let mut DATARMNETcfb5dc7296: i32 = 0 as i32;
    let mut DATARMNET373e474754: *mut DATARMNETe600c5b727 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe600c5b727);
    let mut map: u8 = (((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as u8);
    DATARMNET5c4a331b9c = DATARMNETb6bff4a724(DATARMNET63b1a086d5);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            DATARMNET5a2e9192f9 = (((*(DATARMNET63b1a086d5)).map_cpu) as i32);
            if ((DATARMNET5c4a331b9c) < ((0 as i32))) {
                (*(DATARMNET63b1a086d5)).DATARMNET6250e93187 = (0 as u8);
                ret = (1 as i32);
                break '__kf_loop_1;
            }
            (*(DATARMNET63b1a086d5)).DATARMNET6250e93187 = (((1 as i32)) as u8);
            if (!((map) != 0)) {
                (*(DATARMNET63b1a086d5)).DATARMNET6250e93187 = (0 as u8);
                ret = (1 as i32);
                break '__kf_loop_1;
            }
            if ((DATARMNET5c4a331b9c) == ((((*(DATARMNET63b1a086d5)).map_index) as i32))) {
                ret = (1 as i32);
                break '__kf_loop_1;
            }
            if (!(((*(DATARMNET63b1a086d5)).DATARMNET85c698ec34) != 0)) {
                DATARMNETd3673fd5f0 = DATARMNETadb0248bd4((((*(DATARMNET63b1a086d5)).map_cpu) as u8));
            } else {
                DATARMNETd3673fd5f0 = DATARMNETadb0248bd4((DATARMNETecc0627c70).DATARMNET7d667e828e);
            }
            DATARMNET9bbfe49633 = (*(DATARMNET63b1a086d5)).queue_head;
            DATARMNET42a992465f = (((*(DATARMNET63b1a086d5)).map_cpu) as i32);
            if (((((((!(((*(DATARMNET63b1a086d5)).DATARMNET85c698ec34) != 0))) && (((DATARMNETd3673fd5f0) >= (((DATARMNET9bbfe49633).wrapping_add((((*(DATARMNET63b1a086d5)).DATARMNET0371465875) as u32)))))))) || (((((((DATARMNETd87669e323) as i32)) >= ((4 as i32)))) || ((((((DATARMNETd87669e323) as i32)) != 0) && (((((*(DATARMNET63b1a086d5)).DATARMNET85c698ec34) as i32)) != 0))))))) || ((((((!(((*(DATARMNET63b1a086d5)).DATARMNET85c698ec34) != 0))) && ((!((DATARMNETeea3cef5b6(((DATARMNET42a992465f) as u8))) != 0))))) && (({ let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((12 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) != 0)))) {
                if core::hint::likely((DATARMNETa7909611da) != 0) {
                    DATARMNETcfb5dc7296 = DATARMNETaef946bb68(((DATARMNET5c4a331b9c) as u8), (((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as u8));
                    if ((DATARMNETcfb5dc7296) < ((0 as i32))) {
                        ret = (1 as i32);
                        break '__kf_loop_1;
                    }
                    { let __lp = ((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNETcfb5dc7296) as isize))).DATARMNET4133fc9428)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNET6215127f48); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset(((*(DATARMNET63b1a086d5)).map_cpu) as isize))).DATARMNET4133fc9428)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNET6215127f48); *__lp = __nv; __nv };
                    (*(DATARMNET63b1a086d5)).map_index = ((DATARMNET5c4a331b9c) as u16);
                    (*(DATARMNET63b1a086d5)).map_cpu = ((DATARMNETcfb5dc7296) as u16);
                    DATARMNET8ceb7a8cc9 = (((*(DATARMNET63b1a086d5)).map_cpu) as i32);
                    if ((DATARMNETd3673fd5f0) < (((DATARMNET9bbfe49633).wrapping_add((((*(DATARMNET63b1a086d5)).DATARMNET0371465875) as u32))))) {
                        { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((2 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((((DATARMNET9bbfe49633).wrapping_sub(DATARMNETd3673fd5f0))).wrapping_add((((*(DATARMNET63b1a086d5)).DATARMNET0371465875) as u32)))) as u64)); *__lp = __nv; __nv };
                        DATARMNET4bde88919f(((DATARMNET42a992465f) as u8), ((((((DATARMNET9bbfe49633).wrapping_sub(DATARMNETd3673fd5f0))).wrapping_add((((*(DATARMNET63b1a086d5)).DATARMNET0371465875) as u32)))) as i32));
                        { {
}
_printk(((b"\x016shs ooo: phy %d new_cpu %d old_cpu %d, offset %d node_qhead %d, cur_qhead %d, ff %d old cpu qdiff %d new qdiff %d \n\0".as_ptr()) as *const u8), (((*(DATARMNET63b1a086d5)).DATARMNET85c698ec34) as i32), DATARMNETcfb5dc7296, DATARMNET42a992465f, (((*(DATARMNET63b1a086d5)).DATARMNET0371465875) as i32), DATARMNET9bbfe49633, DATARMNETd3673fd5f0, ((DATARMNETd87669e323) as i32), DATARMNETeea3cef5b6(((DATARMNET42a992465f) as u8)), DATARMNETeea3cef5b6(((DATARMNETcfb5dc7296) as u8))) };
                    }
                    if (((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETef866573e0) != 0 {
                        ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET8ceb7a8cc9) as isize))).DATARMNET1e1f197118 = (((1 as i32)) as u8);
                        { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    } else {
                        if ((((((((1 as i32)) << ((DATARMNET42a992465f) as u32))) as u32)) & (DATARMNETf55430ea0a))) != 0 {
                            { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((13 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        } else {
                            { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                    }
                    DATARMNET373e474754 = (((((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset(((*(DATARMNET63b1a086d5)).map_cpu) as isize))) as *mut DATARMNETe600c5b727);
                    DATARMNETe074a09496();
                    (*(DATARMNET63b1a086d5)).queue_head = (*(DATARMNET373e474754)).DATARMNETae196235f2;
                    { let __lp = ((&raw mut (*(DATARMNET63b1a086d5)).queue_head)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNET6215127f48); *__lp = __nv; __nv };
                    if !((*(DATARMNET63b1a086d5)).DATARMNET341ea38662).is_null() {
                        (*((*(DATARMNET63b1a086d5)).DATARMNET341ea38662)).DATARMNET6e1a4eaf09 = ((DATARMNET8ceb7a8cc9) as u16);
                    }
                    DATARMNETe102b3a798(DATARMNET63b1a086d5, (((&raw mut (*(DATARMNET373e474754)).DATARMNET3dc4262f53)) as *mut list_head), DATARMNET42a992465f);
                    {
                        if (DATARMNET756bdd424a) != 0 {
                            trace_rmnet_shs_high((((8 as i32)) as u8), (((53 as i32)) as u8), (((*(DATARMNET63b1a086d5)).map_cpu) as u32), ((DATARMNET5a2e9192f9) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNET63b1a086d5) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        }
                    }
                }
                ret = (1 as i32);
            }
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((8 as i32)) as u8), (((52 as i32)) as u8), ((ret) as u32), (((*(DATARMNET63b1a086d5)).map_cpu) as u32), ((DATARMNET5a2e9192f9) as u64), (((3567 as i32)) as u64), ((DATARMNET63b1a086d5) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    return ret;
}

// source line 420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETfbc06e60f1(mut DATARMNET42a992465f: u8) {
    let mut DATARMNET3f85732c70: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    let mut DATARMNET7b34b7b5be: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut DATARMNET61ab18a4bd: u32 = 0 as u32;
    let mut DATARMNETed7800fc72: u32 = (0 as u32);
    let mut DATARMNETa0df5de99d: u32 = (0 as u32);
    let mut DATARMNET8bf94cc2f7: u32 = (0 as u32);
    let mut DATARMNET76192fa639: u32 = (0 as u32);
    DATARMNETe074a09496();
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((8 as i32)) as u8), (((39 as i32)) as u8), (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) as u32), (((DATARMNETecc0627c70).DATARMNETc252a1f55d) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    spin_lock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    DATARMNET61ab18a4bd = DATARMNETeb3978575d(DATARMNET42a992465f);
    {
        { { let __v: *mut list_head = (*((((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET3dc4262f53)) as *mut list_head))).next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } }; }
            if !((!((list_is_head(((DATARMNET7b34b7b5be) as *const list_head), (((((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET3dc4262f53)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            DATARMNET3f85732c70 = { {
}
(((((((DATARMNET7b34b7b5be) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET63d7680df2) };
            if (((*(DATARMNET3f85732c70)).DATARMNETae4b27456e).DATARMNET6215127f48) != 0 {
                DATARMNETed7800fc72 = ((*(DATARMNET3f85732c70)).DATARMNETae4b27456e).DATARMNET6215127f48;
                DATARMNETa0df5de99d = ((((*(DATARMNET3f85732c70)).DATARMNETae4b27456e).DATARMNETbaa5765693) as u32);
                DATARMNETe02152c351(DATARMNET3f85732c70, (((7 as i32)) as u8), (((1 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut sk_buff));
                { let __old = DATARMNET8bf94cc2f7; let __nv = __old.wrapping_add(DATARMNETed7800fc72); DATARMNET8bf94cc2f7 = __nv; __nv };
                { let __old = DATARMNET76192fa639; let __nv = __old.wrapping_add(DATARMNETa0df5de99d); DATARMNET76192fa639 = __nv; __nv };
                if (((((*(DATARMNET3f85732c70)).map_cpu) as i32)) == (((DATARMNET42a992465f) as i32))) {
                    { let __old = DATARMNET61ab18a4bd; let __nv = __old.wrapping_add(DATARMNETed7800fc72); DATARMNET61ab18a4bd = __nv; __nv };
                    (*(DATARMNET3f85732c70)).queue_head = DATARMNET61ab18a4bd;
                }
            }
        }
    }
    { let __lp = ((&raw mut (DATARMNETecc0627c70).DATARMNETc252a1f55d)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_sub(((DATARMNET76192fa639) as i64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (DATARMNETecc0627c70).DATARMNETa2e32cdd3a)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_sub(((DATARMNET8bf94cc2f7) as i64)); *__lp = __nv; __nv };
    ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETef866573e0 = (0 as u8);
    ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETe61d62310f = (0 as i32);
    ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET4133fc9428 = (0 as u32);
    spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    if ((((((DATARMNET42a992465f) as i32)) == ((((DATARMNETecc0627c70).DATARMNET6625085b71) as i32)))) && ((((rmnet_module_hook_is_set((4 as i32))) as i32)) != 0)) {
        DATARMNETa871eeb7e7();
        (DATARMNETecc0627c70).DATARMNETfeee6933fc = (0 as u16);
        (DATARMNETecc0627c70).DATARMNET6625085b71 = (DATARMNETecc0627c70).DATARMNET7d667e828e;
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((8 as i32)) as u8), (((56 as i32)) as u8), (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) as u32), (((DATARMNETecc0627c70).DATARMNETc252a1f55d) as u32), ((DATARMNET8bf94cc2f7) as u64), ((DATARMNET76192fa639) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
}

// source line 451
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET056c939591(mut DATARMNET33110a3ff5: *mut work_struct) {
    let mut DATARMNET4b39dc1574: *mut DATARMNETa6f2d499b2 = { {
}
(((((((DATARMNET33110a3ff5) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETa6f2d499b2) };
    DATARMNETfbc06e60f1((*(DATARMNET4b39dc1574)).DATARMNET42c3ecbd5e);
    { let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((7 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETcba2f7f7b6(mut DATARMNET63b1a086d5: *mut DATARMNET63d7680df2, mut DATARMNETf345c1d909: u8, mut DATARMNETc88d0a6cdd: *mut *mut sk_buff) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETcebafc57a4: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETe20a9cab2b: u32 = (0 as u32);
    let mut DATARMNETb481d13a78: u32 = (0 as u32);
    let mut DATARMNET1fcbf046ec: u32 = (0 as u32);
    let mut map: u8 = (0 as u8);
    let mut DATARMNET0258668025: u8 = (0 as u8);
    let mut DATARMNET87636d0152: u16 = (0 as u16);
    let mut index: u16 = 0 as u16;
    let mut DATARMNET3894230a14: u8 = (0 as u8);
    let mut cpu: u8 = 0 as u8;
    if (!(!(((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).head).is_null())) {
        return;
    }
    if (!(((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) != 0)) {
        map = (DATARMNETecc0627c70).map_mask;
        DATARMNET0258668025 = (DATARMNETecc0627c70).map_len;
        index = (*(DATARMNET63b1a086d5)).map_index;
    } else {
        map = (((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as u8);
        DATARMNET0258668025 = (((*(DATARMNET63b1a086d5)).DATARMNETa59ce1fd2d) as u8);
        index = (*(DATARMNET63b1a086d5)).map_index;
    }
    cpu = (((*(DATARMNET63b1a086d5)).map_cpu) as u8);
    if (((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((cpu) as isize))).DATARMNET72067bf727) != 0 {
        DATARMNET3894230a14 = (((((((((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((cpu) as isize))).DATARMNET72067bf727) as i32)) != 0) && ((rmnet_shs_no_sync_off) != 0))) as u8);
    }
    if (map) != 0 {
        DATARMNET1fcbf046ec = DATARMNET8532ab3089(((index) as u32), ((DATARMNET0258668025) as u32), (*(((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).head)).hash, DATARMNET3894230a14);
    } else {
        (*(DATARMNET63b1a086d5)).DATARMNET6250e93187 = (0 as u8);
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((8 as i32)) as u8), (((51 as i32)) as u8), (*(DATARMNET63b1a086d5)).hash, DATARMNET1fcbf046ec, ((((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNET6215127f48) as u64), ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNETbaa5765693, ((DATARMNET63b1a086d5) as *mut core::ffi::c_void), ((((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).head) as *mut core::ffi::c_void));
        }
    }
    DATARMNET87636d0152 = (((*((*(DATARMNET63b1a086d5)).DATARMNET341ea38662)).DATARMNET87636d0152) as u16);
    {
        skb = ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).head;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sk_buff = DATARMNETcebafc57a4; skb = __v; __v }; }
            if !(((skb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)))) { break '__kf_loop_1; }
            DATARMNETcebafc57a4 = (*(skb)).next;
            if ((*(DATARMNET63b1a086d5)).DATARMNET6250e93187) != 0 {
                (*(skb)).hash = DATARMNET1fcbf046ec;
            }
            (*(skb)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            { let __old = DATARMNETe20a9cab2b; let __nv = __old.wrapping_add((((1 as i32)) as u32)); DATARMNETe20a9cab2b = __nv; __nv };
            { let __old = DATARMNETb481d13a78; let __nv = __old.wrapping_add((*(skb)).len); DATARMNETb481d13a78 = __nv; __nv };
            if (DATARMNET3894230a14) != 0 {
                { let __old = DATARMNET952c960091; let __nv = (__old).wrapping_add(1); DATARMNET952c960091 = __nv; __old };
            }
            if ((((((DATARMNET87636d0152) as i32)) > ((0 as i32)))) && ((!(((*(DATARMNET63b1a086d5)).DATARMNET85c698ec34) != 0)))) {
                if (((((*(DATARMNET63b1a086d5)).DATARMNET1e9d25d9ff) as i32)) == ((17 as i32))) {
                    { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((23 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                DATARMNET21243b86ae(skb, DATARMNETf345c1d909, DATARMNET87636d0152);
            } else {
                if ((((((DATARMNETf345c1d909) as i32)) == ((0 as i32)))) && ((!(((*(DATARMNET63b1a086d5)).DATARMNET85c698ec34) != 0)))) {
                    DATARMNETe767554e6e(skb);
                } else {
                    if ((((((DATARMNETf345c1d909) as i32)) == ((1 as i32)))) && ((!(((*(DATARMNET63b1a086d5)).DATARMNET85c698ec34) != 0)))) {
                        DATARMNET514ce0bf59(skb);
                    } else {
                        if ((((((((*(DATARMNET63b1a086d5)).DATARMNET85c698ec34) as i32)) != 0) && (((((DATARMNETf345c1d909) as i32)) == ((0 as i32)))))) && (!(DATARMNETc88d0a6cdd).is_null())) {
                            if (!(!((*(DATARMNETc88d0a6cdd))).is_null())) {
                                (*(skb)).prev = skb;
                                (*(DATARMNETc88d0a6cdd)) = skb;
                            } else {
                                (*((*((*(DATARMNETc88d0a6cdd)))).prev)).next = skb;
                                (*((*(DATARMNETc88d0a6cdd)))).prev = skb;
                            }
                        } else {
                            { let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((11 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            netif_rx(skb);
                        }
                    }
                }
            }
        }
    }
    ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNET6215127f48 = (0 as u32);
    ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNETbaa5765693 = (0 as u64);
    ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((8 as i32)) as u8), (((54 as i32)) as u8), (*(DATARMNET63b1a086d5)).hash, DATARMNET1fcbf046ec, ((DATARMNETe20a9cab2b) as u64), ((DATARMNETb481d13a78) as u64), ((DATARMNET63b1a086d5) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
}

// source line 499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET23c7ddd780(mut DATARMNET63b1a086d5: *mut DATARMNET63d7680df2, mut DATARMNET5447204733: u8) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETcebafc57a4: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETe20a9cab2b: u32 = (0 as u32);
    let mut DATARMNETb481d13a78: u32 = (0 as u32);
    let mut DATARMNET1fcbf046ec: u32 = 0 as u32;
    let mut map: u8 = 0 as u8;
    let mut DATARMNET0258668025: u8 = 0 as u8;
    if (!(!(((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).head).is_null())) {
        return;
    }
    map = (((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as u8);
    DATARMNET0258668025 = (((*(DATARMNET63b1a086d5)).DATARMNETa59ce1fd2d) as u8);
    if (map) != 0 {
        DATARMNET1fcbf046ec = DATARMNET8532ab3089((((*(DATARMNET63b1a086d5)).map_index) as u32), ((DATARMNET0258668025) as u32), (*(((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).head)).hash, (0 as u8));
    } else {
        (*(DATARMNET63b1a086d5)).DATARMNET6250e93187 = (0 as u8);
    }
    {
        skb = ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).head;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sk_buff = DATARMNETcebafc57a4; skb = __v; __v }; }
            if !(((skb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)))) { break '__kf_loop_1; }
            DATARMNETcebafc57a4 = (*(skb)).next;
            if ((*(DATARMNET63b1a086d5)).DATARMNET6250e93187) != 0 {
                (*(skb)).hash = DATARMNET1fcbf046ec;
            }
            (*(skb)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            { let __old = DATARMNETe20a9cab2b; let __nv = __old.wrapping_add((((1 as i32)) as u32)); DATARMNETe20a9cab2b = __nv; __nv };
            { let __old = DATARMNETb481d13a78; let __nv = __old.wrapping_add((*(skb)).len); DATARMNETb481d13a78 = __nv; __nv };
            if ((((((DATARMNET5447204733) as i32)) == ((0 as i32)))) && ((!(((*(DATARMNET63b1a086d5)).DATARMNET85c698ec34) != 0)))) {
                DATARMNETe767554e6e(skb);
            } else {
                if ((((((DATARMNET5447204733) as i32)) == ((1 as i32)))) && ((!(((*(DATARMNET63b1a086d5)).DATARMNET85c698ec34) != 0)))) {
                    DATARMNET514ce0bf59(skb);
                } else {
                    netif_rx(skb);
                }
            }
        }
    }
    { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((13 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut (DATARMNETecc0627c70).DATARMNETc252a1f55d)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_sub(((DATARMNETb481d13a78) as i64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (DATARMNETecc0627c70).DATARMNETa2e32cdd3a)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_sub(((DATARMNETe20a9cab2b) as i64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset(((*(DATARMNET63b1a086d5)).map_cpu) as isize))).DATARMNET4133fc9428)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(DATARMNETe20a9cab2b); *__lp = __nv; __nv };
}

// source line 519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe02152c351(mut DATARMNET63b1a086d5: *mut DATARMNET63d7680df2, mut DATARMNETd87669e323: u8, mut DATARMNET5447204733: u8, mut DATARMNETc88d0a6cdd: *mut *mut sk_buff) -> i32 {
    let mut DATARMNETbd864aa442: i32 = (0 as i32);
    let mut map: i32 = (((*(DATARMNET63b1a086d5)).DATARMNETfbbec4c537) as i32);
    let mut DATARMNET5643f7b5e9: i32 = 0 as i32;
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((8 as i32)) as u8), (((50 as i32)) as u8), ((DATARMNETd87669e323) as u32), ((DATARMNET5447204733) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNET63b1a086d5) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    if ((DATARMNETaef946bb68((((*(DATARMNET63b1a086d5)).map_index) as u8), ((map) as u8))) != ((((*(DATARMNET63b1a086d5)).map_cpu) as i32))) {
        DATARMNET5643f7b5e9 = DATARMNET04e8d1b862((((*(DATARMNET63b1a086d5)).map_cpu) as u8), ((map) as u8));
        if ((DATARMNET5643f7b5e9) >= ((0 as i32))) {
            (*(DATARMNET63b1a086d5)).map_index = ((DATARMNET5643f7b5e9) as u16);
            (*(DATARMNET63b1a086d5)).map_cpu = ((DATARMNETaef946bb68(((DATARMNET5643f7b5e9) as u8), ((map) as u8))) as u16);
        } else {
            let mut map_cpu: i32 = DATARMNETaef946bb68((0 as u8), ((map) as u8));
            (*(DATARMNET63b1a086d5)).map_index = (0 as u16);
            if ((map_cpu) < ((0 as i32))) {
                (*(DATARMNET63b1a086d5)).map_cpu = (0 as u16);
            } else {
                (*(DATARMNET63b1a086d5)).map_cpu = ((map_cpu) as u16);
            }
        }
        DATARMNETd87669e323 = (((1 as i32)) as u8);
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((16 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            if (DATARMNET756bdd424a) != 0 {
                trace_rmnet_shs_err((((7 as i32)) as u8), (((35 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
        }
    }
    if (DATARMNETe488c1c396(DATARMNET63b1a086d5, DATARMNETd87669e323, DATARMNET5447204733)) != 0 {
        DATARMNETcba2f7f7b6(DATARMNET63b1a086d5, DATARMNET5447204733, DATARMNETc88d0a6cdd);
        DATARMNETbd864aa442 = (1 as i32);
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((8 as i32)) as u8), (((55 as i32)) as u8), ((DATARMNETbd864aa442) as u32), ((DATARMNETd87669e323) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNET63b1a086d5) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    return DATARMNETbd864aa442;
}

// source line 541
unsafe extern "C" fn DATARMNETc54e431bbc(mut DATARMNET42a992465f: u8, mut DATARMNET7845d39672: u8, mut DATARMNETea08087fc0: u32) {
    let mut DATARMNETba6017a3a9: u32 = (if (!((DATARMNET227d2ff866) != 0)) { (((1 as i32)) as u32) } else { DATARMNET227d2ff866 });
    let mut DATARMNETd9d8392917: i32 = 0 as i32;
    if ((((((((({ let __v: i32 = DATARMNET2af09ccd0b(((DATARMNET42a992465f) as i32), ((DATARMNET7845d39672) as i32), ((DATARMNETea08087fc0) as i32)); DATARMNETd9d8392917 = __v; __v }) != 0) && ((DATARMNET362b15f941(((DATARMNET42a992465f) as u16))) != 0))) && ((!((((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETef866573e0) != 0))))) && ((((((DATARMNETecc0627c70).DATARMNET6625085b71) as i32)) != (((DATARMNET42a992465f) as i32)))))) && (((((DATARMNET42a992465f) as i32)) != ((1 as i32))))) {
        DATARMNETba6017a3a9 = (if (!((DATARMNET7845d39672) != 0)) { (((10 as i32)) as u32) } else { DATARMNETba6017a3a9 });
        ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETef866573e0 = (((1 as i32)) as u8);
        DATARMNETfb7007f025();
        if hrtimer_active((((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET758a55f103)) as *mut hrtimer)) as *const hrtimer)) {
            hrtimer_cancel((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET758a55f103)) as *mut hrtimer));
        }
        hrtimer_start((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET758a55f103)) as *mut hrtimer), ns_to_ktime(((((DATARMNETba6017a3a9).wrapping_mul((((1000000 as i32)) as u32)))) as u64)), (((1 as i32)) as u32));
        { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset((DATARMNETd9d8392917) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}

// source line 555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe377e0368d(mut DATARMNETded3da1a77: u8, mut DATARMNET5447204733: u8) {
    let mut DATARMNET3f85732c70: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    let mut DATARMNETbb236c7d08: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    let mut DATARMNET7b34b7b5be: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut DATARMNETc88d0a6cdd: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNET42a992465f: i32 = 0 as i32;
    let mut DATARMNET61ab18a4bd: u32 = 0 as u32;
    let mut DATARMNETed7800fc72: u32 = (0 as u32);
    let mut DATARMNETa0df5de99d: u32 = (0 as u32);
    let mut DATARMNETe56f4fbbe6: u32 = (0 as u32);
    let mut DATARMNET8bf94cc2f7: u32 = (0 as u32);
    let mut DATARMNET76192fa639: u32 = (0 as u32);
    let mut DATARMNET870611bedd: u32 = (0 as u32);
    let mut DATARMNETa6424e3c4e: u32 = (0 as u32);
    let mut DATARMNET77e7f4db43: u8 = (0 as u8);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETcebafc57a4: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETa4055affd5: *mut DATARMNETe600c5b727 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe600c5b727);
    DATARMNETe074a09496();
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((8 as i32)) as u8), (((39 as i32)) as u8), (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) as u32), (((DATARMNETecc0627c70).DATARMNETc252a1f55d) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    {
        DATARMNET42a992465f = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET42a992465f; let __nv = (__old).wrapping_add(1); DATARMNET42a992465f = __nv; __old }; }
            if !(((DATARMNET42a992465f) < ((8 as i32)))) { break '__kf_loop_1; }
            DATARMNET61ab18a4bd = DATARMNETeb3978575d(((DATARMNET42a992465f) as u8));
            DATARMNET870611bedd = (0 as u32);
            DATARMNETe56f4fbbe6 = (0 as u32);
            {
                { { let __v: *mut list_head = (*((((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET3dc4262f53)) as *mut list_head))).next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut list_head = next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } }; }
                    if !((!((list_is_head(((DATARMNET7b34b7b5be) as *const list_head), (((((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET3dc4262f53)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    DATARMNET3f85732c70 = { {
}
(((((((DATARMNET7b34b7b5be) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET63d7680df2) };
                    { let __old = DATARMNETe56f4fbbe6; let __nv = __old.wrapping_add(((*(DATARMNET3f85732c70)).DATARMNETae4b27456e).DATARMNET35234676d4); DATARMNETe56f4fbbe6 = __nv; __nv };
                }
            }
            if (DATARMNET12565c8f98) != 0 {
                DATARMNETc54e431bbc(((DATARMNET42a992465f) as u8), (((1 as i32)) as u8), DATARMNETe56f4fbbe6);
            }
            {
                { { let __v: *mut list_head = (*((((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET3dc4262f53)) as *mut list_head))).next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut list_head = next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } }; }
                    if !((!((list_is_head(((DATARMNET7b34b7b5be) as *const list_head), (((((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET3dc4262f53)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    DATARMNET3f85732c70 = { {
}
(((((((DATARMNET7b34b7b5be) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET63d7680df2) };
                    if (((*(DATARMNET3f85732c70)).DATARMNETae4b27456e).DATARMNET6215127f48) != 0 {
                        if ((*(DATARMNET3f85732c70)).DATARMNET85c698ec34) != 0 {
                            DATARMNETbb236c7d08 = DATARMNET3f85732c70;
                        }
                        DATARMNETed7800fc72 = ((*(DATARMNET3f85732c70)).DATARMNETae4b27456e).DATARMNET6215127f48;
                        DATARMNETa0df5de99d = ((((*(DATARMNET3f85732c70)).DATARMNETae4b27456e).DATARMNETbaa5765693) as u32);
                        DATARMNETa6424e3c4e = ((*(DATARMNET3f85732c70)).DATARMNETae4b27456e).DATARMNET35234676d4;
                        DATARMNET77e7f4db43 = ((DATARMNETe02152c351(DATARMNET3f85732c70, DATARMNETded3da1a77, DATARMNET5447204733, (((&raw mut (DATARMNETc88d0a6cdd))) as *mut *mut sk_buff))) as u8);
                        if (DATARMNET77e7f4db43) != 0 {
                            { let __old = DATARMNET870611bedd; let __nv = __old.wrapping_add(DATARMNETa6424e3c4e); DATARMNET870611bedd = __nv; __nv };
                            { let __old = DATARMNET8bf94cc2f7; let __nv = __old.wrapping_add(DATARMNETed7800fc72); DATARMNET8bf94cc2f7 = __nv; __nv };
                            { let __old = DATARMNET76192fa639; let __nv = __old.wrapping_add(DATARMNETa0df5de99d); DATARMNET76192fa639 = __nv; __nv };
                            { let __lp = ((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset(((*(DATARMNET3f85732c70)).map_cpu) as isize))).DATARMNET4133fc9428)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(DATARMNETed7800fc72); *__lp = __nv; __nv };
                            ((*(DATARMNET3f85732c70)).DATARMNETae4b27456e).DATARMNET35234676d4 = (0 as u32);
                            if (((((*(DATARMNET3f85732c70)).map_cpu) as i32)) == (DATARMNET42a992465f)) {
                                { let __old = DATARMNET61ab18a4bd; let __nv = __old.wrapping_add(DATARMNETed7800fc72); DATARMNET61ab18a4bd = __nv; __nv };
                                (*(DATARMNET3f85732c70)).queue_head = DATARMNET61ab18a4bd;
                            }
                        }
                    }
                }
            }
            if (DATARMNET12565c8f98) != 0 {
                if (((DATARMNET362b15f941(((DATARMNET42a992465f) as u16))) != 0) && ((!((((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETef866573e0) != 0)))) {
                    DATARMNETfa919d00dc(DATARMNET42a992465f, ((DATARMNET870611bedd) as i32));
                }
                DATARMNETc54e431bbc(((DATARMNET42a992465f) as u8), (((1 as i32)) as u8), (0 as u32));
            }
            if ((((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET4133fc9428) < ((0 as u32))) {
                { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((14 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            if ((DATARMNETeea3cef5b6(((DATARMNET42a992465f) as u8))) >= ((*((((&raw mut (DATARMNET84413d1257))) as *mut u32)).wrapping_offset((DATARMNET42a992465f) as isize)))) {
                (*((((&raw mut (DATARMNET84413d1257))) as *mut u32)).wrapping_offset((DATARMNET42a992465f) as isize)) = DATARMNETeea3cef5b6(((DATARMNET42a992465f) as u8));
            }
        }
    }
    { let __lp = ((&raw mut (DATARMNETecc0627c70).DATARMNETc252a1f55d)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_sub(((DATARMNET76192fa639) as i64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (DATARMNETecc0627c70).DATARMNETa2e32cdd3a)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_sub(((DATARMNET8bf94cc2f7) as i64)); *__lp = __nv; __nv };
    if ((!(DATARMNETc88d0a6cdd).is_null()) && (!(DATARMNETbb236c7d08).is_null())) {
        DATARMNETa4055affd5 = (((((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset(((*(DATARMNETbb236c7d08)).map_cpu) as isize))) as *mut DATARMNETe600c5b727);
        (DATARMNETecc0627c70).DATARMNET75af9f3c31 = (((1 as i32)) as u8);
        spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
        (*(DATARMNETbb236c7d08)).DATARMNET0371465875 = (0 as u16);
        {
            skb = DATARMNETc88d0a6cdd;
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut sk_buff = DATARMNETcebafc57a4; skb = __v; __v }; }
                if !(((skb) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)))) { break '__kf_loop_4; }
                DATARMNETcebafc57a4 = (*(skb)).next;
                (*(skb)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                DATARMNETde8ee16f92(DATARMNETbb236c7d08);
                rmnet_rx_handler((((&raw mut (skb))) as *mut *mut sk_buff));
                DATARMNET3e37ad2816(DATARMNETbb236c7d08, (((&raw mut (*(DATARMNETa4055affd5)).DATARMNET3dc4262f53)) as *mut list_head));
            }
        }
        spin_lock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
        DATARMNETa871eeb7e7();
        (DATARMNETecc0627c70).DATARMNET75af9f3c31 = (0 as u8);
        (DATARMNETecc0627c70).DATARMNETfeee6933fc = (0 as u16);
        (DATARMNETecc0627c70).DATARMNET6625085b71 = (DATARMNETecc0627c70).DATARMNET7d667e828e;
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((8 as i32)) as u8), (((56 as i32)) as u8), (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) as u32), (((DATARMNETecc0627c70).DATARMNETc252a1f55d) as u32), ((DATARMNET8bf94cc2f7) as u64), ((DATARMNET76192fa639) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    if (((((DATARMNETecc0627c70).DATARMNETc252a1f55d) <= ((0 as i64)))) || ((((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) <= ((0 as i64))))) {
        (DATARMNETecc0627c70).DATARMNETc252a1f55d = (0 as i64);
        (DATARMNETecc0627c70).DATARMNETa2e32cdd3a = (0 as i64);
        (DATARMNETecc0627c70).DATARMNETd9cfd2812b = (0 as u8);
        (DATARMNETecc0627c70).DATARMNET34097703c8 = (((2 as i32)) as u8);
    }
}

// source line 622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETa4bf9fbf64(mut DATARMNETded3da1a77: u8, mut DATARMNET5447204733: u8) {
    spin_lock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    DATARMNETe377e0368d(DATARMNETded3da1a77, DATARMNET5447204733);
    spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    if ((((DATARMNET5447204733) as i32)) == ((1 as i32))) {
        if (((((DATARMNET365ddeca1c) != 0) && (((DATARMNETecc0627c70).DATARMNETc252a1f55d) != 0))) && (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) != 0)) {
            if hrtimer_active((((((&raw mut (DATARMNETecc0627c70).DATARMNET6fd692fc7a)) as *mut hrtimer)) as *const hrtimer)) {
                hrtimer_cancel((((&raw mut (DATARMNETecc0627c70).DATARMNET6fd692fc7a)) as *mut hrtimer));
            }
            hrtimer_start((((&raw mut (DATARMNETecc0627c70).DATARMNET6fd692fc7a)) as *mut hrtimer), ns_to_ktime(((((DATARMNET4ac8af832c).wrapping_mul((((1000000 as i32)) as u32)))) as u64)), (((1 as i32)) as u32));
        }
        { let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((6 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}

// source line 631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET495dab3d72(mut skb: *mut sk_buff, mut DATARMNET63b1a086d5: *mut DATARMNET63d7680df2, mut DATARMNET0bf01e7c6f: *mut rmnet_shs_clnt_s) {
    let mut DATARMNET7d63e92341: u8 = (0 as u8);
    if ((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_segs) != 0 {
        { let __lp = ((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET11930c5df8)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_segs) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset(((*(DATARMNET63b1a086d5)).map_cpu) as isize))).DATARMNET4133fc9428)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNET35234676d4)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_segs) as u32)); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET11930c5df8)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset(((*(DATARMNET63b1a086d5)).map_cpu) as isize))).DATARMNET4133fc9428)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNET35234676d4)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    { let __lp = ((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETa8940e4a7b)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET3ecedac168)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut rmnet_skb_cb))).coal_bytes) as u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(DATARMNET63b1a086d5)).DATARMNETce5f56eab9)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut rmnet_skb_cb))).coal_bufsize) as u64)); *__lp = __nv; __nv };
    (*(DATARMNET63b1a086d5)).bif = (*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut rmnet_skb_cb))).bif;
    (*(DATARMNET63b1a086d5)).ack_thresh = (*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut rmnet_skb_cb))).ack_thresh;
    { let __lp = ((&raw mut (*(DATARMNET63b1a086d5)).DATARMNET2594c418db)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNETbaa5765693)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (DATARMNETecc0627c70).DATARMNETc252a1f55d)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as i64)); *__lp = __nv; __nv };
    if ((((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNET6215127f48) > ((0 as u32))) {
        (*(((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).tail)).next = skb;
        ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).tail = (*(((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).tail)).next;
    } else {
        ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).head = skb;
        ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).tail = skb;
    }
    { let __lp = ((&raw mut ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNET6215127f48)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (DATARMNETecc0627c70).DATARMNETa2e32cdd3a)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as i64)); *__lp = __nv; __nv };
    if core::hint::unlikely((DATARMNET7d63e92341) != 0) {
        DATARMNETe377e0368d((0 as u8), (0 as u8));
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((7 as i32)) as u8), (((32 as i32)) as u8), ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNET6215127f48, ((((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNETbaa5765693) as u32), (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) as u64), (((DATARMNETecc0627c70).DATARMNETc252a1f55d) as u64), ((skb) as *mut core::ffi::c_void), ((DATARMNET63b1a086d5) as *mut core::ffi::c_void));
        }
    }
}

// source line 664
unsafe extern "C" fn DATARMNETa7afc8cdaa(mut DATARMNET33110a3ff5: *mut work_struct) {
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((8 as i32)) as u8), (((43 as i32)) as u8), (0 as u32), (((DATARMNETecc0627c70).DATARMNET34097703c8) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    if ((((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) != 0) && ((((((DATARMNETecc0627c70).DATARMNET34097703c8) as i32)) == ((1 as i32))))) {
        local_bh_disable();
        DATARMNETa4bf9fbf64((0 as u8), (((1 as i32)) as u8));
        local_bh_enable();
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((8 as i32)) as u8), (((44 as i32)) as u8), (0 as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
}

// source line 672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET0a73c53ae6(mut DATARMNET6e4292679f: *mut hrtimer) -> u32 {
    let mut ret: u32 = (0 as u32);
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((8 as i32)) as u8), (((40 as i32)) as u8), (((DATARMNETecc0627c70).DATARMNET34097703c8) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    if (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) > ((0 as i64))) {
        if (((((DATARMNETecc0627c70).DATARMNET34097703c8) as i32)) == ((0 as i32))) {
            (DATARMNETecc0627c70).DATARMNET34097703c8 = (((1 as i32)) as u8);
            hrtimer_forward(DATARMNET6e4292679f, hrtimer_cb_get_time(((DATARMNET6e4292679f) as *const hrtimer)), ns_to_ktime((((2000000 as i32)) as u64)));
            ret = (((1 as i32)) as u32);
            {
                if (DATARMNET756bdd424a) != 0 {
                    trace_rmnet_shs_high((((8 as i32)) as u8), (((41 as i32)) as u8), (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
            }
        } else {
            if (((((DATARMNETecc0627c70).DATARMNET34097703c8) as i32)) == ((2 as i32))) {
                (DATARMNETecc0627c70).DATARMNET34097703c8 = (0 as u8);
            } else {
                if (((((DATARMNETecc0627c70).DATARMNET34097703c8) as i32)) == ((1 as i32))) {
                    {
                        if (DATARMNET756bdd424a) != 0 {
                            trace_rmnet_shs_high((((8 as i32)) as u8), (((42 as i32)) as u8), (((DATARMNETecc0627c70).DATARMNET34097703c8) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        }
                    }
                    schedule_work((((((&raw mut (shs_rx_work))) as *mut DATARMNET37ef896af8)) as *mut work_struct));
                }
            }
        }
    }
    return ret;
}

// source line 689
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET2ba63fbd90(mut DATARMNET6e4292679f: *mut hrtimer) -> u32 {
    __pm_relax((DATARMNETecc0627c70).ws);
    DATARMNET064fbe9e3a = (((1 as i32)) as u32);
    return (0 as u32);
}

// source line 691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETc2b0dbbb32(mut DATARMNET6e4292679f: *mut hrtimer) -> u32 {
    let mut DATARMNET9f249e95ee: DATARMNET177911299b = core::mem::zeroed::<DATARMNET177911299b>();
    let mut time: timespec64 = core::mem::zeroed::<timespec64>();
    DATARMNET8d0d510d45(DATARMNETe4a6d22824, (((&raw mut (DATARMNET9f249e95ee))) as *mut DATARMNET177911299b));
    DATARMNETb5d58adbe7((((&raw mut (DATARMNET9f249e95ee))) as *mut DATARMNET177911299b));
    ktime_get_boottime_ts64((((&raw mut (time))) as *mut timespec64));
    (DATARMNETecc0627c70).DATARMNETdd3caf9200 = ktime_set((time).tv_sec, (((time).tv_nsec) as u64));
    return (0 as u32);
}

// source line 696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET4ce9744605(mut DATARMNET6e4292679f: *mut hrtimer) -> u32 {
    let mut DATARMNET4b39dc1574: *mut DATARMNETa6f2d499b2 = { {
}
(((((((DATARMNET6e4292679f) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETa6f2d499b2) };
    DATARMNET371703c28d();
    schedule_work((((&raw mut (*(DATARMNET4b39dc1574)).DATARMNET33110a3ff5)) as *mut work_struct));
    return (0 as u32);
}

// source line 700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETbfbe1f5cd0(mut DATARMNET6e4292679f: *mut hrtimer) -> u32 {
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((10 as i32)) as u8), (((66 as i32)) as u8), (0 as u32), (0 as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    DATARMNETf20806b279();
    return (0 as u32);
}

// source line 704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe1f95274f1() {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((i) as isize))).DATARMNET42c3ecbd5e = ((i) as u8);
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                {
                    __init_work((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((i) as isize))).DATARMNET33110a3ff5)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((i) as isize))).DATARMNET33110a3ff5)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((i) as isize))).DATARMNET33110a3ff5)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((i) as isize))).DATARMNET33110a3ff5)) as *mut work_struct))).func = Some(DATARMNET056c939591);
                }
            }
            hrtimer_setup((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((i) as isize))).DATARMNET758a55f103)) as *mut hrtimer), Some(DATARMNET4ce9744605), (1 as i32), (((1 as i32)) as u32));
        }
    }
    hrtimer_setup((((&raw mut (DATARMNETecc0627c70).DATARMNET6fd692fc7a)) as *mut hrtimer), Some(DATARMNET0a73c53ae6), (1 as i32), (((1 as i32)) as u32));
    hrtimer_setup((((&raw mut (DATARMNETecc0627c70).DATARMNET645fb3b468)) as *mut hrtimer), Some(DATARMNETc2b0dbbb32), (1 as i32), (((1 as i32)) as u32));
    hrtimer_setup((((&raw mut (DATARMNETecc0627c70).hrtimer_wake)) as *mut hrtimer), Some(DATARMNET2ba63fbd90), (1 as i32), (((1 as i32)) as u32));
    hrtimer_setup((((&raw mut (DATARMNETecc0627c70).DATARMNET533dba0f29)) as *mut hrtimer), Some(DATARMNETbfbe1f5cd0), (1 as i32), (((1 as i32)) as u32));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (shs_rx_work).DATARMNET33110a3ff5)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (shs_rx_work).DATARMNET33110a3ff5)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (shs_rx_work).DATARMNET33110a3ff5)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (shs_rx_work).DATARMNET33110a3ff5)) as *mut work_struct))).func = Some(DATARMNETa7afc8cdaa);
        }
    }
}

// source line 715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET02cdd9b125() -> u32 {
    let mut DATARMNET9f4bc49c6f: u32 = DATARMNET12565c8f98;
    let mut i: i32 = 0 as i32;
    DATARMNET12565c8f98 = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            hrtimer_cancel((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((i) as isize))).DATARMNET758a55f103)) as *mut hrtimer));
            cancel_work_sync((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset((i) as isize))).DATARMNET33110a3ff5)) as *mut work_struct));
        }
    }
    cancel_work_sync((((&raw mut (shs_rx_work).DATARMNET33110a3ff5)) as *mut work_struct));
    return DATARMNET9f4bc49c6f;
}

// source line 720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET82e88dbb56(mut list: *mut sk_buff_head, mut cpu: i32) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut DATARMNETe95ad852b4: *mut softnet_data = (({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((cpu) as isize))))) as *mut softnet_data) }) as *mut softnet_data);
    rtnl_lock();
    '__kf_loop_1: while (({ let __v: *mut sk_buff = skb_dequeue_tail(list); skb = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
        if (rmnet_is_real_dev_registered((((*(skb)).dev) as *const net_device))) != 0 {
            { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((22 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            dev_core_stats_rx_dropped_inc((*(skb)).dev);
            rps_input_queue_head_incr(DATARMNETe95ad852b4);
            kfree_skb(skb);
        }
    }
    rtnl_unlock();
    return (0 as i32);
}

// source line 732
unsafe extern "C" fn DATARMNET2aa4ef6ff9(mut DATARMNETea991f24f2: *mut notifier_block, mut DATARMNET7ee7b05b93: u64, mut DATARMNETe53e117dd2: *mut core::ffi::c_void) -> i32 {
    let mut DATARMNETc3193054f2: i32 = 0 as i32;
    let mut DATARMNET25fc1e341e: i32 = 0 as i32;
    let mut cpu: i32 = 0 as i32;
    let mut DATARMNETc628e18b55: *mut i32 = ((DATARMNETe53e117dd2) as *mut i32);
    let mut DATARMNET49115bea94: *mut sk_buff_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff_head);
    let mut DATARMNETaf21dd6000: *mut sk_buff_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff_head);
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            DATARMNET49115bea94 = (((&raw mut ((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((cpu) as isize))))) as *mut softnet_data) }))).process_queue)) as *mut sk_buff_head);
            DATARMNETaf21dd6000 = (((&raw mut ((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((cpu) as isize))))) as *mut softnet_data) }))).input_pkt_queue)) as *mut sk_buff_head);
            DATARMNETc3193054f2 = ((skb_queue_len(((DATARMNET49115bea94) as *const sk_buff_head))) as i32);
            DATARMNET25fc1e341e = ((skb_queue_len(((DATARMNETaf21dd6000) as *const sk_buff_head))) as i32);
            if (((DATARMNET1ad396a890) != 0) && (((((((DATARMNETc3193054f2).wrapping_add(DATARMNET25fc1e341e))) as u32)) >= (DATARMNET1ad396a890)))) {
                DATARMNET82e88dbb56((((&raw mut ((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((cpu) as isize))))) as *mut softnet_data) }))).input_pkt_queue)) as *mut sk_buff_head), cpu);
                DATARMNETc3193054f2 = ((skb_queue_len(((DATARMNET49115bea94) as *const sk_buff_head))) as i32);
                DATARMNET25fc1e341e = ((skb_queue_len(((DATARMNETaf21dd6000) as *const sk_buff_head))) as i32);
                if ((((DATARMNET25fc1e341e) as u32)) >= (DATARMNET1ad396a890)) {
                    DATARMNET82e88dbb56(DATARMNET49115bea94, cpu);
                }
                { let __lp = (DATARMNETc628e18b55) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    return (0 as i32);
}

// source line 746
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET4684d6c911(mut DATARMNET4e61dda775: *mut rmnet_map_pb_ind_hdr) {
    let mut DATARMNET9c579dacb5: *mut hrtimer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hrtimer);
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((10 as i32)) as u8), (((64 as i32)) as u8), ((*(DATARMNET4e61dda775)).le).seq_num, ((*(DATARMNET4e61dda775)).le).start_end_seq_num, ((((*(DATARMNET4e61dda775)).le).row_bytes_pending) as u64), ((((*(DATARMNET4e61dda775)).le).fc_bytes_pending) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    DATARMNET202a68d7d0();
    DATARMNET9c579dacb5 = (((&raw mut (DATARMNETecc0627c70).DATARMNET533dba0f29)) as *mut hrtimer);
    if hrtimer_active(((DATARMNET9c579dacb5) as *const hrtimer)) {
        hrtimer_cancel(DATARMNET9c579dacb5);
    }
    hrtimer_start(DATARMNET9c579dacb5, ns_to_ktime(((((DATARMNET2be16c76ac).wrapping_mul((((1000000 as i32)) as u32)))) as u64)), (((1 as i32)) as u32));
    return;
}

// source line 754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET78bb6be330(mut dlhdr: *mut rmnet_map_dl_ind_hdr, mut qcmd: *mut rmnet_map_control_command_header) {
    DATARMNET7ed4cef8a3(dlhdr);
}

// source line 756
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET7ed4cef8a3(mut dlhdr: *mut rmnet_map_dl_ind_hdr) {
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_low((((9 as i32)) as u8), (((58 as i32)) as u8), ((*(dlhdr)).le).seq, ((*(dlhdr)).le).pkts, (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    if (((!((DATARMNET016351c9e4) != 0))) || (((DATARMNET016351c9e4) < (((*(dlhdr)).le).seq)))) {
        DATARMNET016351c9e4 = ((*(dlhdr)).le).seq;
    } else {
        if (DATARMNET756bdd424a) != 0 {
            { {
}
_printk(((b"\x016rmnet_shs: OFO dl seq %u before %u\n\0".as_ptr()) as *const u8), DATARMNET016351c9e4, ((*(dlhdr)).le).seq) };
        }
        DATARMNET016351c9e4 = ((*(dlhdr)).le).seq;
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((31 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (!((spin_is_locked((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock))) != 0)) {
        if (((((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) > ((0 as i64)))) && ((((((DATARMNETecc0627c70).DATARMNET6fe0db3a49) as i32)) != ((2 as i32))))) {
            { let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((13 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            DATARMNETa4bf9fbf64((0 as u8), (0 as u8));
        }
        (DATARMNETecc0627c70).DATARMNET6fe0db3a49 = (((1 as i32)) as u8);
    }
}

// source line 768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf61cd23b90(mut dltrl: *mut rmnet_map_dl_ind_trl, mut qcmd: *mut rmnet_map_control_command_header) {
    DATARMNET613a81eca8(dltrl);
}

// source line 770
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET613a81eca8(mut dltrl: *mut rmnet_map_dl_ind_trl) {
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((9 as i32)) as u8), (((48 as i32)) as u8), (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) as u32), (0 as u32), (((*(dltrl)).seq_le) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    (DATARMNETecc0627c70).DATARMNET6fe0db3a49 = (((2 as i32)) as u8);
    if (((((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) > ((0 as i64)))) && ((!((spin_is_locked((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock))) != 0)))) {
        { let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((4 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        DATARMNETa4bf9fbf64((0 as u8), (0 as u8));
    }
}

// source line 777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET45d8cdb224(mut dev: *mut net_device, mut vnd: *mut net_device) {
    let mut map: *mut rps_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rps_map);
    let mut rc: i32 = 0 as i32;
    let mut DATARMNET0e4304d903: u8 = 0 as u8;
    let mut map_mask: u8 = 0 as u8;
    let mut map_len: u8 = 0 as u8;
    if ((DATARMNETecc0627c70).DATARMNETfc89d842ae) != 0 {
        return;
    }
    map = { let mut __UNIQUE_ID_rcu_1150: *mut rps_map = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*((*(vnd))._rx)).rps_map)) as *mut *mut rps_map)) as *const *mut rps_map)) as *const *mut rps_map) };
{
}
__UNIQUE_ID_rcu_1150 };
    if (!(!(map).is_null())) {
        map_mask = (0 as u8);
        map_len = (0 as u8);
    } else {
        map_mask = DATARMNET928c931df9(map);
        map_len = ((DATARMNET310c3eb16e(map_mask)) as u8);
    }
    (DATARMNETecc0627c70).port = rmnet_get_port(dev);
    (DATARMNETecc0627c70).map_mask = map_mask;
    (DATARMNETecc0627c70).map_len = map_len;
    (DATARMNETecc0627c70).DATARMNETba3f7a11ef = (((2 as i32)) as u8);
    (DATARMNETecc0627c70).DATARMNET5c24e1df05 = (((1 as i32)) as u8);
    (DATARMNETecc0627c70).DATARMNET6625085b71 = (((1 as i32)) as u8);
    (DATARMNETecc0627c70).DATARMNET7d667e828e = (((1 as i32)) as u8);
    (DATARMNETecc0627c70).DATARMNETf510b48c29 = (((156 as i32)) as u8);
    (DATARMNETecc0627c70).DATARMNET637025ccc1 = (((99 as i32)) as u8);
    (DATARMNETecc0627c70).DATARMNET2f954f58f8 = (((4 as i32)) as u8);
    {
        DATARMNET0e4304d903 = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET0e4304d903; let __nv = (__old).wrapping_add(1); DATARMNET0e4304d903 = __nv; __old }; }
            if !(((((DATARMNET0e4304d903) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET0e4304d903) as isize))).DATARMNET3dc4262f53)) as *mut list_head));
        }
    }
    DATARMNETe6e8431304();
    DATARMNET44499733f2();
    rc = register_oom_notifier((((&raw mut (DATARMNET105c85d84c))) as *mut notifier_block));
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x016Rmnet_shs_oom register failure\n\0".as_ptr()) as *const u8)) };
    }
    { {
}
_printk(((b"\x016rmnet_shs init with %x\n\0".as_ptr()) as *const u8), (((DATARMNETecc0627c70).map_mask) as i32)) };
    (DATARMNETecc0627c70).ws = wakeup_source_register((core::ptr::null_mut::<core::ffi::c_void>() as *mut device), ((b"RMNET_SHS\0".as_ptr()) as *const u8));
    (DATARMNETecc0627c70).DATARMNETfc89d842ae = (((1 as i32)) as u8);
}

// source line 799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETeacad8334e() {
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut DATARMNET63b1a086d5: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    let mut DATARMNET9a788b5480: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut bkt: i32 = 0 as i32;
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if (!(((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) != 0)) {
        return;
    }
    spin_lock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    {
        { { let __v: i32 = (0 as i32); bkt = __v; __v }; { let __v: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2); DATARMNET63b1a086d5 = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
            if !(((((DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2)))) && (((((bkt) as u64)) < ((512 as u64)))))) { break '__kf_loop_1; }
            {
                DATARMNET63b1a086d5 = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNETbfe1afe595))) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((128 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET63d7680df2) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET63d7680df2 = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((128 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET63d7680df2) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2) }) }; DATARMNET63b1a086d5 = __v; __v }; }
                    if !(((!(DATARMNET63b1a086d5).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    {
                        buf = ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).head;
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut sk_buff = DATARMNET9a788b5480; buf = __v; __v }; }
                            if !(((buf) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)))) { break '__kf_loop_3; }
                            DATARMNET9a788b5480 = (*(buf)).next;
                            if !(buf).is_null() {
                                consume_skb(buf);
                            }
                        }
                    }
                    ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNET6215127f48 = (0 as u32);
                    ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).DATARMNETbaa5765693 = (0 as u64);
                    ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                    ((*(DATARMNET63b1a086d5)).DATARMNETae4b27456e).tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                }
            }
        }
    }
    (DATARMNETecc0627c70).DATARMNETc252a1f55d = (0 as i64);
    (DATARMNETecc0627c70).DATARMNETa2e32cdd3a = (0 as i64);
    (DATARMNETecc0627c70).DATARMNETd9cfd2812b = (0 as u8);
    (DATARMNETecc0627c70).DATARMNET34097703c8 = (((2 as i32)) as u8);
    spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
}

// source line 812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET02fc8b29a0(mut node_p: *mut DATARMNET63d7680df2, mut DATARMNET0bf01e7c6f: *mut rmnet_shs_clnt_s, mut dev: *mut net_device) {
    let mut DATARMNET421230d879: u32 = 0 as u32;
    let mut DATARMNET5eee131e74: u32 = 0 as u32;
    (*(node_p)).DATARMNET85c698ec34 = (((1 as i32)) as u8);
    (*(node_p)).DATARMNETfbbec4c537 = (*(DATARMNET0bf01e7c6f)).map_mask;
    (*(node_p)).DATARMNETa59ce1fd2d = ((DATARMNET310c3eb16e((((*(node_p)).DATARMNETfbbec4c537) as u8))) as u16);
    (*(node_p)).map_cpu = (((DATARMNETecc0627c70).DATARMNET7d667e828e) as u16);
    (*(node_p)).map_index = (*(node_p)).map_cpu;
    (*(node_p)).DATARMNET0371465875 = (0 as u16);
    if (((DATARMNET362b15f941((*(node_p)).map_cpu)) != 0) && ((!((DATARMNET362b15f941((((DATARMNETecc0627c70).DATARMNET5c24e1df05) as u16))) != 0)))) {
        DATARMNET5e4aeef593((((DATARMNETecc0627c70).DATARMNET5c24e1df05) as i32));
        DATARMNETfb7007f025();
    }
    DATARMNET765b8ecfba(dev, (DATARMNETecc0627c70).DATARMNET5c24e1df05, (((1 as i32)) as u8));
    DATARMNET421230d879 = (((((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset(((*(node_p)).map_cpu) as isize))))) as *mut softnet_data) }))).process_queue).qlen).wrapping_add((((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset(((*(node_p)).map_cpu) as isize))))) as *mut softnet_data) }))).input_pkt_queue).qlen));
    if ((DATARMNET421230d879) > (DATARMNET673cf85e28)) {
        DATARMNET673cf85e28 = DATARMNET421230d879;
    }
    (*(node_p)).queue_head = ((DATARMNETeb3978575d((DATARMNETecc0627c70).DATARMNET5c24e1df05)).wrapping_add(DATARMNET421230d879));
    DATARMNET5eee131e74 = (((((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset(((DATARMNETecc0627c70).DATARMNET5c24e1df05) as isize))))) as *mut softnet_data) }))).process_queue).qlen).wrapping_add((((*({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut softnet_data)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (softnet_data))) as *mut softnet_data)) as u64)) as *mut softnet_data)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset(((DATARMNETecc0627c70).DATARMNET5c24e1df05) as isize))))) as *mut softnet_data) }))).input_pkt_queue).qlen));
    if (DATARMNET362b15f941((*(node_p)).map_cpu)) != 0 {
        if (!(hrtimer_active((((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset(((*(node_p)).map_cpu) as isize))).DATARMNET758a55f103)) as *mut hrtimer)) as *const hrtimer)))) {
            hrtimer_start((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset(((*(node_p)).map_cpu) as isize))).DATARMNET758a55f103)) as *mut hrtimer), ns_to_ktime(((((DATARMNET566e381630).wrapping_mul((((1000000 as i32)) as u32)))) as u64)), (((1 as i32)) as u32));
        }
    } else {
        if ((((DATARMNET421230d879).wrapping_add(DATARMNET5eee131e74))) < ((((5 as i32)) as u32))) {
            if (!(hrtimer_active((((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset(((*(node_p)).map_cpu) as isize))).DATARMNET758a55f103)) as *mut hrtimer)) as *const hrtimer)))) {
                hrtimer_start((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset(((*(node_p)).map_cpu) as isize))).DATARMNET758a55f103)) as *mut hrtimer), ns_to_ktime((((({ let __a: u32 = DATARMNET566e381630; let __b: u32 = (((20 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((1000000 as i32)) as u32)))) as u64)), (((1 as i32)) as u32));
            }
        } else {
            if (!(hrtimer_active((((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset(((*(node_p)).map_cpu) as isize))).DATARMNET758a55f103)) as *mut hrtimer)) as *const hrtimer)))) {
                hrtimer_start((((&raw mut ((*((((&raw mut (DATARMNETecc0627c70).DATARMNET132b9c7dc4)) as *mut DATARMNETa6f2d499b2)).wrapping_offset(((*(node_p)).map_cpu) as isize))).DATARMNET758a55f103)) as *mut hrtimer), ns_to_ktime((((({ let __a: u32 = DATARMNET566e381630; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((1000000 as i32)) as u32)))) as u64)), (((1 as i32)) as u32));
            }
        }
    }
}

// source line 839
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET756778f14f(mut skb: *mut sk_buff, mut DATARMNET0bf01e7c6f: *mut rmnet_shs_clnt_s) -> i32 {
    let mut node_p: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut map: i32 = (((DATARMNETecc0627c70).map_mask) as i32);
    let mut DATARMNETcfb5dc7296: i32 = 0 as i32;
    let mut map_cpu: i32 = 0 as i32;
    let mut DATARMNET5c4a331b9c: u32 = 0 as u32;
    let mut hash: u32 = 0 as u32;
    let mut is_match_found: u8 = (0 as u8);
    let mut DATARMNET935af10724: u8 = (0 as u8);
    let mut DATARMNET7c5ef97eab: u8 = (0 as u8);
    let mut DATARMNETa4055affd5: *mut DATARMNETe600c5b727 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe600c5b727);
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    let mut DATARMNET5b3782c91e: u8 = (0 as u8);
    let mut DATARMNET9f249e95ee: DATARMNET177911299b = core::mem::zeroed::<DATARMNET177911299b>();
    let mut DATARMNETd0bfb31db5: i32 = (0 as i32);
    let mut DATARMNETd07e717728: u8 = (0 as u8);
    if (((!(((((((*(DATARMNET0bf01e7c6f)).config) as u64)) & ((1 as u64)))) != 0))) && ((!((DATARMNET9303cec796(skb, (((&raw mut (DATARMNET5b3782c91e))) as *mut u8))) != 0)))) {
        if (DATARMNET5b3782c91e) != 0 {
            DATARMNETe767554e6e(skb);
            DATARMNET8d0d510d45((((1 as i32)) as u32), (((&raw mut (DATARMNET9f249e95ee))) as *mut DATARMNET177911299b));
            DATARMNETb5d58adbe7((((&raw mut (DATARMNET9f249e95ee))) as *mut DATARMNET177911299b));
        } else {
            DATARMNETe767554e6e(skb);
        }
        return (0 as i32);
    }
    if ((core::hint::unlikely((!((map) != 0)))) || ((!(((DATARMNETecc0627c70).DATARMNETfc89d842ae) != 0)))) {
        DATARMNETe767554e6e(skb);
        {
            if (DATARMNET756bdd424a) != 0 {
                trace_rmnet_shs_err((((7 as i32)) as u8), (((37 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
        }
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    {
        if (DATARMNET756bdd424a) != 0 {
            trace_rmnet_shs_high((((7 as i32)) as u8), (((28 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((skb) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    hash = skb_get_hash(skb);
    if ((*(DATARMNET0bf01e7c6f)).map_mask) != 0 {
        (*(skb)).hash = (((57005 as i32)) as u32);
        hash = (((57005 as i32)) as u32);
        if (((((*(((get_current()) as *mut thread_info))).cpu) == ((((DATARMNETecc0627c70).DATARMNET6625085b71) as u32)))) && ((((((DATARMNETecc0627c70).DATARMNET6625085b71) as i32)) != ((((DATARMNETecc0627c70).DATARMNET7d667e828e) as i32))))) {
            netif_rx(skb);
            { let __lp = ((&raw mut (DATARMNETecc0627c70).DATARMNETfeee6933fc)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((((DATARMNETecc0627c70).DATARMNETfeee6933fc) as u32)) > (DATARMNETf4cacbb5dc)) {
                DATARMNETa4bf9fbf64((((8 as i32)) as u8), (0 as u8));
                DATARMNETa871eeb7e7();
                { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((27 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (DATARMNETecc0627c70).DATARMNETfeee6933fc = (0 as u16);
            }
            return (0 as i32);
        }
    }
    spin_lock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            {
                node_p = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNETbfe1afe595))) as *mut hlist_head)).wrapping_offset((hash_32(hash, (((9 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((128 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET63d7680df2) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET63d7680df2 = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((128 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET63d7680df2) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2) }) }; node_p = __v; __v }; }
                    if !(((!(node_p).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if ((hash) != ((*(node_p)).hash)) {
                        continue '__kf_loop_2;
                    }
                    {
                        if (DATARMNET756bdd424a) != 0 {
                            trace_rmnet_shs_low((((7 as i32)) as u8), (((31 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((skb) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        }
                    }
                    DATARMNET5c4a331b9c = (((*(node_p)).map_index) as u32);
                    is_match_found = (((1 as i32)) as u8);
                    DATARMNET935af10724 = (((1 as i32)) as u8);
                    if ((*(node_p)).DATARMNET80eb31d7b8) != 0 {
                        if (((((*(node_p)).DATARMNET80eb31d7b8) as i32)) == ((2 as i32))) {
                            if (DATARMNETe24386452c(skb)) != 0 {
                                (*(node_p)).DATARMNET80eb31d7b8 = (((1 as i32)) as u8);
                            } else {
                                (*(node_p)).DATARMNET80eb31d7b8 = (0 as u8);
                            }
                        }
                        spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
                        { let __lp = ((&raw mut (*(node_p)).DATARMNET11930c5df8)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut (*(node_p)).DATARMNET2594c418db)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
                        DATARMNETf5821256ad(skb, DATARMNET0bf01e7c6f);
                        return (0 as i32);
                    }
                    if ((*(node_p)).DATARMNET85c698ec34) != 0 {
                        DATARMNETe074a09496();
                        if (((*(((get_current()) as *mut thread_info))).cpu) != ((((DATARMNETecc0627c70).DATARMNET7d667e828e) as u32))) {
                            { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((30 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                        if (((((DATARMNETecc0627c70).DATARMNET5c24e1df05) as i32)) != ((((DATARMNETecc0627c70).DATARMNET7d667e828e) as i32))) {
                            if (((((*(node_p)).map_cpu) as i32)) != ((((DATARMNETecc0627c70).DATARMNET7d667e828e) as i32))) {
                                DATARMNETa4055affd5 = (((((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset(((DATARMNETecc0627c70).DATARMNET7d667e828e) as isize))) as *mut DATARMNETe600c5b727);
                                DATARMNETe102b3a798(node_p, (((&raw mut (*(DATARMNETa4055affd5)).DATARMNET3dc4262f53)) as *mut list_head), (((*(node_p)).map_cpu) as i32));
                                { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((12 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            }
                            DATARMNET02fc8b29a0(node_p, DATARMNET0bf01e7c6f, (*(skb)).dev);
                            netif_rx(skb);
                            break '__kf_loop_2;
                        }
                        { let __lp = ((&raw mut (*(node_p)).DATARMNET0371465875)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        DATARMNET495dab3d72(skb, node_p, DATARMNET0bf01e7c6f);
                        if (!(rmnet_module_hook_is_set((4 as i32)))) {
                            { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((28 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            DATARMNET7c5ef97eab = (((2 as i32)) as u8);
                            break '__kf_loop_2;
                        }
                        if ((DATARMNETadb0248bd4((DATARMNETecc0627c70).DATARMNET7d667e828e)) >= ((((*(node_p)).queue_head).wrapping_add((((*(node_p)).DATARMNET0371465875) as u32))))) {
                            DATARMNET7c5ef97eab = (((3 as i32)) as u8);
                            break '__kf_loop_2;
                        }
                        if (((DATARMNETaf998640fd) != 0) && (((((*(node_p)).DATARMNETae4b27456e).DATARMNET6215127f48) > (DATARMNETaf998640fd)))) {
                            { let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            DATARMNET7c5ef97eab = (((1 as i32)) as u8);
                            break '__kf_loop_2;
                        }
                        spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
                        return (0 as i32);
                    } else {
                        DATARMNET495dab3d72(skb, node_p, DATARMNET0bf01e7c6f);
                    }
                    break '__kf_loop_2;
                }
            }
            if (is_match_found) != 0 {
                break '__kf_loop_1;
            }
            DATARMNETd0bfb31db5 = (if ((((((((((((DATARMNETecc0627c70).DATARMNET637025ccc1) as i32)) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))) as u32)) & ((!(DATARMNETf55430ea0a))))) & ((((DATARMNETecc0627c70).map_mask) as u32)))) != 0 { (((DATARMNETecc0627c70).DATARMNET637025ccc1) as i32) } else { (((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32) });
            if ((*(DATARMNET0bf01e7c6f)).map_mask) != 0 {
                DATARMNETcfb5dc7296 = DATARMNET362c14e98b((((((((((((((DATARMNETecc0627c70).map_mask) as i32)) & (DATARMNETd0bfb31db5))) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))) as u32)) & ((!(DATARMNETf55430ea0a))))) as u16));
            } else {
                DATARMNETcfb5dc7296 = DATARMNET762cfa52fe((((((((((((((DATARMNETecc0627c70).map_mask) as i32)) & (DATARMNETd0bfb31db5))) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))) as u32)) & ((!(DATARMNETf55430ea0a))))) as u8));
            }
            if ((DATARMNETcfb5dc7296) < ((0 as i32))) {
                { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((16 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
            if ((atomic_long_read((((((&raw mut (DATARMNETecc0627c70).DATARMNET64bb8a8f57)) as *mut atomic64_t)) as *const atomic64_t))) > ((((700 as i32)) as i64))) {
                { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((6 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
            node_p = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((224u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((224u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET63d7680df2);
            if (!(!(node_p).is_null())) {
                { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((4 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
            atomic_long_inc((((&raw mut (DATARMNETecc0627c70).DATARMNET64bb8a8f57)) as *mut atomic64_t));
            (*(node_p)).dev = (*(skb)).dev;
            (*(node_p)).hash = (*(skb)).hash;
            (*(node_p)).map_cpu = ((DATARMNETcfb5dc7296) as u16);
            (*(node_p)).map_index = ((DATARMNET04e8d1b862((((*(node_p)).map_cpu) as u8), ((map) as u8))) as u16);
            INIT_LIST_HEAD((((&raw mut (*(node_p)).DATARMNET04c88b8191)) as *mut list_head));
            DATARMNET44459105b4(skb, node_p);
            DATARMNET350f55bfca(node_p);
            if (!(!((*(node_p)).DATARMNET341ea38662).is_null())) {
                atomic_long_dec((((&raw mut (DATARMNETecc0627c70).DATARMNET64bb8a8f57)) as *mut atomic64_t));
                kfree(((node_p) as *const core::ffi::c_void));
                break '__kf_loop_1;
            }
            if ((*(DATARMNET0bf01e7c6f)).map_mask) != 0 {
                DATARMNETe074a09496();
                DATARMNET02fc8b29a0(node_p, DATARMNET0bf01e7c6f, (*(skb)).dev);
            } else {
                (*(node_p)).DATARMNETfbbec4c537 = (((DATARMNETecc0627c70).map_mask) as u16);
                (*(node_p)).DATARMNETa59ce1fd2d = (((DATARMNETecc0627c70).map_len) as u16);
            }
            map_cpu = (((*(node_p)).map_cpu) as i32);
            DATARMNETa4055affd5 = (((((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((map_cpu) as isize))) as *mut DATARMNETe600c5b727);
            r#priv = ((netdev_priv((((*(node_p)).dev) as *const net_device))) as *mut rmnet_priv);
            if (!(!(r#priv).is_null())) {
                {
                }
                { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                (*((*(node_p)).DATARMNET341ea38662)).mux_id = (*(r#priv)).mux_id;
                {
                }
            }
            DATARMNET3e37ad2816(node_p, (((&raw mut (*(DATARMNETa4055affd5)).DATARMNET3dc4262f53)) as *mut list_head));
            hlist_add_head_rcu((((&raw mut (*(node_p)).list)) as *mut hlist_node), (((((((&raw mut (DATARMNETbfe1afe595))) as *mut hlist_head)).wrapping_offset((hash_32((*(skb)).hash, (((9 as i32)) as u32))) as isize))) as *mut hlist_head));
            if (DATARMNETe24386452c(skb)) != 0 {
                (*(node_p)).DATARMNET80eb31d7b8 = (((1 as i32)) as u8);
                spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
                DATARMNETf5821256ad(skb, DATARMNET0bf01e7c6f);
                return (0 as i32);
            }
            if (!(((*(node_p)).DATARMNET85c698ec34) != 0)) {
                DATARMNET495dab3d72(skb, node_p, DATARMNET0bf01e7c6f);
            } else {
                netif_rx(skb);
                spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
                return (0 as i32);
            }
            DATARMNET935af10724 = (((1 as i32)) as u8);
            break '__kf_loop_1;
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    if (!((DATARMNET935af10724) != 0)) {
        spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((2 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        DATARMNETe767554e6e(skb);
        {
            if (DATARMNET756bdd424a) != 0 {
                trace_rmnet_shs_err((((7 as i32)) as u8), (((37 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
        }
        return (0 as i32);
    }
    if (((((!(((DATARMNETecc0627c70).DATARMNETd9cfd2812b) != 0))) && (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) != 0))) && ((DATARMNET365ddeca1c) != 0)) {
        (DATARMNETecc0627c70).DATARMNETd9cfd2812b = (((1 as i32)) as u8);
        (DATARMNETecc0627c70).DATARMNET34097703c8 = (0 as u8);
        DATARMNETd07e717728 = (((1 as i32)) as u8);
    }
    spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    if (DATARMNETd07e717728) != 0 {
        if hrtimer_active((((((&raw mut (DATARMNETecc0627c70).DATARMNET6fd692fc7a)) as *mut hrtimer)) as *const hrtimer)) {
            {
                if (DATARMNET756bdd424a) != 0 {
                    trace_rmnet_shs_low((((7 as i32)) as u8), (((34 as i32)) as u8), (((2000000 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((skb) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
            }
            hrtimer_cancel((((&raw mut (DATARMNETecc0627c70).DATARMNET6fd692fc7a)) as *mut hrtimer));
        }
        hrtimer_start((((&raw mut (DATARMNETecc0627c70).DATARMNET6fd692fc7a)) as *mut hrtimer), ns_to_ktime(((((DATARMNET4ac8af832c).wrapping_mul((((1000000 as i32)) as u32)))) as u64)), (((1 as i32)) as u32));
        {
            if (DATARMNET756bdd424a) != 0 {
                trace_rmnet_shs_low((((7 as i32)) as u8), (((33 as i32)) as u8), (((2000000 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((skb) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
        }
    }
    if (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) > (((DATARMNET7d18c0bcf8) as i64))) {
        if (DATARMNET58b009b16b) != 0 {
            { let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        {
            if (DATARMNET756bdd424a) != 0 {
                trace_rmnet_shs_high((((8 as i32)) as u8), (((47 as i32)) as u8), (0 as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
        }
        DATARMNETa4bf9fbf64((((5 as i32)) as u8), (0 as u8));
    } else {
        if (((DATARMNETecc0627c70).DATARMNETc252a1f55d) > (((DATARMNETea75c7b6f6) as i64))) {
            if (DATARMNET58b009b16b) != 0 {
                { let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((2 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            {
                if (DATARMNET756bdd424a) != 0 {
                    trace_rmnet_shs_high((((8 as i32)) as u8), (((46 as i32)) as u8), (0 as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
            }
            DATARMNETa4bf9fbf64((((6 as i32)) as u8), (0 as u8));
        } else {
            if (DATARMNET7c5ef97eab) != 0 {
                {
                    if (DATARMNET756bdd424a) != 0 {
                        trace_rmnet_shs_high((((8 as i32)) as u8), (((47 as i32)) as u8), (((1 as i32)) as u32), (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    }
                }
                if (DATARMNET58b009b16b) != 0 {
                    { let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((10 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                DATARMNETa4bf9fbf64(DATARMNET7c5ef97eab, (0 as u8));
            } else {
                if ((((((((*(DATARMNET0bf01e7c6f)).config) as u64)) & ((4 as u64)))) != 0) && (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) != 0)) {
                    if (DATARMNET58b009b16b) != 0 {
                        { let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((9 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    DATARMNETa4bf9fbf64((0 as u8), (0 as u8));
                } else {
                    if (((((DATARMNETecc0627c70).DATARMNET34097703c8) as i32)) == ((1 as i32))) {
                        { let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        {
                            if (DATARMNET756bdd424a) != 0 {
                                trace_rmnet_shs_high((((8 as i32)) as u8), (((45 as i32)) as u8), (((1 as i32)) as u32), (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            }
                        }
                        DATARMNETa4bf9fbf64((0 as u8), (0 as u8));
                    } else {
                        if (((((!(((((((*(DATARMNET0bf01e7c6f)).config) as u64)) & ((4 as u64)))) != 0))) && (((DATARMNETecc0627c70).DATARMNETa2e32cdd3a) != 0))) && ((((((DATARMNETecc0627c70).DATARMNET6fe0db3a49) as i32)) != ((1 as i32))))) {
                            { let __lp = ((((((&raw mut (DATARMNET14ed771dfb))) as *mut u64)).wrapping_offset(((5 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            DATARMNETa4bf9fbf64((0 as u8), (0 as u8));
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET203752febd() {
    rmnet_module_hook_unregister_no_sync((((&raw const (DATARMNETef42b9f0b2))) as *const rmnet_module_hook_register_info), (1 as i32));
}

// source line 976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET7520667b38() {
    rmnet_module_hook_register((((&raw const (DATARMNETef42b9f0b2))) as *const rmnet_module_hook_register_info), (1 as i32));
}

// source line 977
unsafe extern "C" fn DATARMNET2594c2fa60(mut skb: *mut sk_buff, mut DATARMNET9e820fbfe3: *mut rmnet_shs_clnt_s) -> i32 {
    let mut cb: *mut rmnet_skb_cb = (((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut rmnet_skb_cb);
    if (((!(((*(cb)).qmap_steer) != 0))) && ((((*(skb)).priority) != ((((55834 as i32)) as u32))))) {
        (*(cb)).qmap_steer = (((1 as i32)) as u8);
        DATARMNET756778f14f(skb, DATARMNET9e820fbfe3);
        return (1 as i32);
    }
    return (0 as i32);
}

// source line 983
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETa871eeb7e7() {
    rmnet_module_hook_unregister_no_sync((((&raw const (DATARMNET28a9685974))) as *const rmnet_module_hook_register_info), (1 as i32));
}

// source line 985
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET8f9da46b14() {
    rmnet_module_hook_register((((&raw const (DATARMNET28a9685974))) as *const rmnet_module_hook_register_info), (1 as i32));
}

// source line 986
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET9297340f58(mut DATARMNET9f4bc49c6f: u32) {
    DATARMNETdf74db7e38();
    DATARMNET90fe3a4b56();
    (DATARMNETecc0627c70).DATARMNET9c869c1ec2 = (0 as u8);
    unregister_oom_notifier((((&raw mut (DATARMNET105c85d84c))) as *mut notifier_block));
    hrtimer_cancel((((&raw mut (DATARMNETecc0627c70).DATARMNET6fd692fc7a)) as *mut hrtimer));
    hrtimer_cancel((((&raw mut (DATARMNETecc0627c70).DATARMNET645fb3b468)) as *mut hrtimer));
    hrtimer_cancel((((&raw mut (DATARMNETecc0627c70).hrtimer_wake)) as *mut hrtimer));
    wakeup_source_unregister((DATARMNETecc0627c70).ws);
    memset((((((&raw mut (DATARMNETecc0627c70))) as *mut DATARMNETa6b20d7e8b)) as *mut core::ffi::c_void), (0 as i32), (1584u64));
    (DATARMNETecc0627c70).port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    (DATARMNETecc0627c70).DATARMNETfc89d842ae = (0 as u8);
    DATARMNET12565c8f98 = DATARMNET9f4bc49c6f;
}

