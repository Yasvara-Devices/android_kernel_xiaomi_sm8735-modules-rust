// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_shs_freq
// Source: qcom/opensource/datarmnet-ext/shs/rmnet_shs_freq.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_shs_t5_trace_rmnet_freq_boost"]
    fn trace_rmnet_freq_boost(core: u8, newfreq: u32);
    #[link_name = "__kabi_wrap_rmnet_shs_t5_trace_rmnet_freq_reset"]
    fn trace_rmnet_freq_reset(core: u8, newfreq: u32);
    #[link_name = "__kabi_wrap_rmnet_shs_t5_trace_rmnet_shs_low"]
    fn trace_rmnet_shs_low(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    pub static mut DATARMNET666c9ff35e: u32 = (((1 as i32)) as u32);
    pub static __param_str_DATARMNET666c9ff35e: [u8; 20] = [68u8, 65u8, 84u8, 65u8, 82u8, 77u8, 78u8, 69u8, 84u8, 54u8, 54u8, 54u8, 99u8, 57u8, 102u8, 102u8, 51u8, 53u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_DATARMNET666c9ff35e: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_DATARMNET666c9ff35e))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arg(&raw mut (*__p), (((((&raw mut (DATARMNET666c9ff35e))) as *mut u32)) as *mut core::ffi::c_void));
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETde8f350999: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    pub static mut DATARMNETc4b1be7898: DATARMNET4e6b0cd2b8 = unsafe { core::mem::zeroed() };
    pub static mut DATARMNETbfcbb4b8ac: work_struct = unsafe { core::mem::zeroed() };
    #[unsafe(link_section = ".data..percpu")]
    #[used(compiler)]
    pub static mut DATARMNET17d6a9530a: freq_qos_request = unsafe { core::mem::zeroed() };
    pub static mut DATARMNET7cf8d49bd5: DATARMNET257fd3bf84 = unsafe { core::mem::zeroed() };
    pub static mut DATARMNET3dc8e3c69f: work_struct = unsafe { core::mem::zeroed() };
    #[unsafe(link_section = ".data..percpu")]
    #[used(compiler)]
    pub static mut DATARMNET68a4af61b9: freq_qos_request = unsafe { core::mem::zeroed() };
}
pub use __globals::DATARMNET666c9ff35e;
use __globals::__param_str_DATARMNET666c9ff35e;
use __globals::__param_DATARMNET666c9ff35e;
pub use __globals::DATARMNETde8f350999;
use __globals::DATARMNETc4b1be7898;
use __globals::DATARMNETbfcbb4b8ac;
use __globals::DATARMNET17d6a9530a;
use __globals::DATARMNET7cf8d49bd5;
use __globals::DATARMNET3dc8e3c69f;
use __globals::DATARMNET68a4af61b9;

// source line 39
unsafe extern "C" fn DATARMNETb90d2272b4(mut DATARMNET33110a3ff5: *mut work_struct) {
    let mut DATARMNETe24d518157: *mut cpu_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq);
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut DATARMNETddcafd8b91: *mut freq_qos_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut freq_qos_request);
    cpus_read_lock();
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_online_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((i) as u64))) as u32); i = __v; __v }; ((i) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            DATARMNETe24d518157 = { {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((DATARMNETc4b1be7898).DATARMNET9dd9bc4abb) as u64)) as *mut cpu_freq)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut cpu_freq) };
            DATARMNETddcafd8b91 = (({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut freq_qos_request)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (DATARMNET17d6a9530a))) as *mut freq_qos_request)) as u64)) as *mut freq_qos_request)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut freq_qos_request) }) as *mut freq_qos_request);
            ret = freq_qos_update_request(DATARMNETddcafd8b91, (((*(DATARMNETe24d518157)).DATARMNET103c8d34fe) as i32));
        }
    }
    cpus_read_unlock();
}

// source line 45
unsafe extern "C" fn DATARMNET5a406b068f(mut DATARMNET33110a3ff5: *mut work_struct) {
    let mut DATARMNETe24d518157: *mut cpu_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq);
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut DATARMNETddcafd8b91: *mut freq_qos_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut freq_qos_request);
    cpus_read_lock();
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_online_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((i) as u64))) as u32); i = __v; __v }; ((i) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            DATARMNETe24d518157 = { {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((DATARMNET7cf8d49bd5).DATARMNETde47bee4ac) as u64)) as *mut cpu_freq)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut cpu_freq) };
            DATARMNETddcafd8b91 = (({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut freq_qos_request)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (DATARMNET68a4af61b9))) as *mut freq_qos_request)) as u64)) as *mut freq_qos_request)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut freq_qos_request) }) as *mut freq_qos_request);
            ret = freq_qos_update_request(DATARMNETddcafd8b91, (((*(DATARMNETe24d518157)).DATARMNET103c8d34fe) as i32));
            {
                if (DATARMNET756bdd424a) != 0 {
                    trace_rmnet_shs_low((((10 as i32)) as u8), (((65 as i32)) as u8), (*(DATARMNETe24d518157)).DATARMNET103c8d34fe, (*(DATARMNETe24d518157)).DATARMNET1159aa2cb6, (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
            }
        }
    }
    cpus_read_unlock();
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET82d7f4ffa2() {
    let mut DATARMNETe24d518157: *mut cpu_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((i) as u64))) as i32); i = __v; __v }; ((((i) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            DATARMNETe24d518157 = { {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((DATARMNETc4b1be7898).DATARMNET9dd9bc4abb) as u64)) as *mut cpu_freq)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut cpu_freq) };
            (*(DATARMNETe24d518157)).DATARMNET103c8d34fe = (0 as u32);
            (*(DATARMNETe24d518157)).DATARMNET1159aa2cb6 = (((((2147483647 as u32)) as i32)) as u32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((i) as u64))) as i32); i = __v; __v }; ((((i) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_2; }
            DATARMNETe24d518157 = { {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((DATARMNET7cf8d49bd5).DATARMNETde47bee4ac) as u64)) as *mut cpu_freq)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut cpu_freq) };
            (*(DATARMNETe24d518157)).DATARMNET103c8d34fe = (0 as u32);
            (*(DATARMNETe24d518157)).DATARMNET1159aa2cb6 = (((((2147483647 as u32)) as i32)) as u32);
        }
    }
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET5e4aeef593(mut cpu: i32) {
    let mut DATARMNETe24d518157: *mut cpu_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq);
    let mut i: i32 = cpu;
    if ((((cpu) < ((0 as i32)))) || (((cpu) >= ((8 as i32))))) {
        return;
    }
    if ((((((1 as i32)) << ((i) as u32))) & ((((DATARMNETecc0627c70).DATARMNET637025ccc1) as i32)))) != 0 {
        return;
    }
    DATARMNETe24d518157 = { {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((DATARMNETc4b1be7898).DATARMNET9dd9bc4abb) as u64)) as *mut cpu_freq)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut cpu_freq) };
    (*(DATARMNETe24d518157)).DATARMNET103c8d34fe = (DATARMNETecc0627c70).DATARMNETe306607c08;
    (*(DATARMNETe24d518157)).DATARMNET1159aa2cb6 = (((((2147483647 as u32)) as i32)) as u32);
    trace_rmnet_freq_boost(((i) as u8), (DATARMNETecc0627c70).DATARMNETe306607c08);
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETfb7007f025() {
    let mut DATARMNETe24d518157: *mut cpu_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((i) as u64))) as i32); i = __v; __v }; ((((i) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            if ((((((1 as i32)) << ((i) as u32))) & ((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)))) != 0 {
                continue '__kf_loop_1;
            }
            DATARMNETe24d518157 = { {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((DATARMNETc4b1be7898).DATARMNET9dd9bc4abb) as u64)) as *mut cpu_freq)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut cpu_freq) };
            (*(DATARMNETe24d518157)).DATARMNET103c8d34fe = (DATARMNETecc0627c70).DATARMNETe306607c08;
            (*(DATARMNETe24d518157)).DATARMNET1159aa2cb6 = (((((2147483647 as u32)) as i32)) as u32);
            trace_rmnet_freq_boost(((i) as u8), (DATARMNETecc0627c70).DATARMNETe306607c08);
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((&raw mut (*((((&raw mut (DATARMNETbfcbb4b8ac))) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((((&raw mut (*((((&raw mut (DATARMNETbfcbb4b8ac))) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((((&raw mut (*((((&raw mut (DATARMNETbfcbb4b8ac))) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    if !(DATARMNETde8f350999).is_null() {
        queue_work_on((2 as i32), DATARMNETde8f350999, (((&raw mut (DATARMNETbfcbb4b8ac))) as *mut work_struct));
    }
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET202a68d7d0() {
    let mut DATARMNETe24d518157: *mut cpu_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((i) as u64))) as i32); i = __v; __v }; ((((i) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            if ((((((1 as i32)) << ((i) as u32))) & ((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)))) != 0 {
                continue '__kf_loop_1;
            }
            DATARMNETe24d518157 = { {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((DATARMNET7cf8d49bd5).DATARMNETde47bee4ac) as u64)) as *mut cpu_freq)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut cpu_freq) };
            (*(DATARMNETe24d518157)).DATARMNET103c8d34fe = (DATARMNETecc0627c70).DATARMNETe306607c08;
            (*(DATARMNETe24d518157)).DATARMNET1159aa2cb6 = (((((2147483647 as u32)) as i32)) as u32);
            trace_rmnet_freq_boost(((i) as u8), (DATARMNETecc0627c70).DATARMNETe306607c08);
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((&raw mut (*((((&raw mut (DATARMNET3dc8e3c69f))) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((((&raw mut (*((((&raw mut (DATARMNET3dc8e3c69f))) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((((&raw mut (*((((&raw mut (DATARMNET3dc8e3c69f))) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    if !(DATARMNETde8f350999).is_null() {
        queue_work_on((2 as i32), DATARMNETde8f350999, (((&raw mut (DATARMNET3dc8e3c69f))) as *mut work_struct));
    }
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET371703c28d() {
    let mut DATARMNETe24d518157: *mut cpu_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((i) as u64))) as i32); i = __v; __v }; ((((i) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            DATARMNETe24d518157 = { {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((DATARMNETc4b1be7898).DATARMNET9dd9bc4abb) as u64)) as *mut cpu_freq)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut cpu_freq) };
            (*(DATARMNETe24d518157)).DATARMNET103c8d34fe = (0 as u32);
            (*(DATARMNETe24d518157)).DATARMNET1159aa2cb6 = (((((2147483647 as u32)) as i32)) as u32);
            trace_rmnet_freq_reset(((i) as u8), (0 as u32));
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((&raw mut (*((((&raw mut (DATARMNETbfcbb4b8ac))) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((((&raw mut (*((((&raw mut (DATARMNETbfcbb4b8ac))) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((((&raw mut (*((((&raw mut (DATARMNETbfcbb4b8ac))) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    if !(DATARMNETde8f350999).is_null() {
        queue_work_on((2 as i32), DATARMNETde8f350999, (((&raw mut (DATARMNETbfcbb4b8ac))) as *mut work_struct));
    }
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf20806b279() {
    let mut DATARMNETe24d518157: *mut cpu_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((i) as u64))) as i32); i = __v; __v }; ((((i) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            DATARMNETe24d518157 = { {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((DATARMNET7cf8d49bd5).DATARMNETde47bee4ac) as u64)) as *mut cpu_freq)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut cpu_freq) };
            (*(DATARMNETe24d518157)).DATARMNET103c8d34fe = (0 as u32);
            (*(DATARMNETe24d518157)).DATARMNET1159aa2cb6 = (((((2147483647 as u32)) as i32)) as u32);
            trace_rmnet_freq_reset(((i) as u8), (0 as u32));
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((&raw mut (*((((&raw mut (DATARMNET3dc8e3c69f))) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((((&raw mut (*((((&raw mut (DATARMNET3dc8e3c69f))) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((((&raw mut (*((((&raw mut (DATARMNET3dc8e3c69f))) as *mut work_struct))).data)) as *mut atomic64_t)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    if !(DATARMNETde8f350999).is_null() {
        queue_work_on((2 as i32), DATARMNETde8f350999, (((&raw mut (DATARMNET3dc8e3c69f))) as *mut work_struct));
    }
}

// source line 94
unsafe extern "C" fn DATARMNET009d37d173() {
    let mut DATARMNETddcafd8b91: *mut freq_qos_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut freq_qos_request);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((i) as u64))) as i32); i = __v; __v }; ((((i) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            DATARMNETddcafd8b91 = (({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut freq_qos_request)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (DATARMNET17d6a9530a))) as *mut freq_qos_request)) as u64)) as *mut freq_qos_request)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut freq_qos_request) }) as *mut freq_qos_request);
            if ((!(DATARMNETddcafd8b91).is_null()) && ((freq_qos_request_active(DATARMNETddcafd8b91)) != 0)) {
                freq_qos_remove_request(DATARMNETddcafd8b91);
            }
            DATARMNETddcafd8b91 = (({ {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut freq_qos_request)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((((&raw mut (DATARMNET68a4af61b9))) as *mut freq_qos_request)) as u64)) as *mut freq_qos_request)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut freq_qos_request) }) as *mut freq_qos_request);
            if ((!(DATARMNETddcafd8b91).is_null()) && ((freq_qos_request_active(DATARMNETddcafd8b91)) != 0)) {
                freq_qos_remove_request(DATARMNETddcafd8b91);
            }
        }
    }
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe6e8431304() -> i32 {
    let mut DATARMNETe24d518157: *mut cpu_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut DATARMNETddcafd8b91: *mut freq_qos_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut freq_qos_request);
    let mut policy: *mut cpufreq_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpufreq_policy);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __vpp_verify: *const core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
    let mut __vpp_verify__5: *const core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
    let mut __vpp_verify__6: *const core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__7: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        ret = (0 as i32);
        (DATARMNETc4b1be7898).DATARMNET9dd9bc4abb = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = pcpu_alloc_noprof((8u64), (4u64), ((0 as i32)) != 0, (3264 as u32));
    {
    }
} else {
    _res = pcpu_alloc_noprof((8u64), (4u64), ((0 as i32)) != 0, (3264 as u32));
}
_res } }) as *mut cpu_freq);
        if (!(!((DATARMNETc4b1be7898).DATARMNET9dd9bc4abb).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (DATARMNET7cf8d49bd5).DATARMNETde47bee4ac = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = pcpu_alloc_noprof((8u64), (4u64), ((0 as i32)) != 0, (3264 as u32));
    {
    }
} else {
    _res__1 = pcpu_alloc_noprof((8u64), (4u64), ((0 as i32)) != 0, (3264 as u32));
}
_res__1 } }) as *mut cpu_freq);
        if (!(!((DATARMNET7cf8d49bd5).DATARMNETde47bee4ac).is_null())) {
            free_percpu((((DATARMNETc4b1be7898).DATARMNET9dd9bc4abb) as *mut core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        if (!(!(DATARMNETde8f350999).is_null())) {
            DATARMNETde8f350999 = { { let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = alloc_workqueue_noprof(((b"shs_boost_wq\0".as_ptr()) as *const u8), (((272 as i32)) as u32), (0 as i32));
    {
    }
} else {
    _res__3 = alloc_workqueue_noprof(((b"shs_boost_wq\0".as_ptr()) as *const u8), (((272 as i32)) as u32), (0 as i32));
}
_res__3 } };
        }
        if (!(!(DATARMNETde8f350999).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((i) as u64))) as i32); i = __v; __v }; ((((i) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
                DATARMNETe24d518157 = { {
    let mut __vpp_verify: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_freq)) as *const core::ffi::c_void);
    __vpp_verify;
}
(((((((((((DATARMNETc4b1be7898).DATARMNET9dd9bc4abb) as u64)) as *mut cpu_freq)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut cpu_freq) };
                DATARMNETddcafd8b91 = (({ {
    let mut __vpp_verify__5: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut freq_qos_request)) as *const core::ffi::c_void);
    __vpp_verify__5;
}
(((((((((((((&raw mut (DATARMNET17d6a9530a))) as *mut freq_qos_request)) as u64)) as *mut freq_qos_request)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut freq_qos_request) }) as *mut freq_qos_request);
                policy = cpufreq_cpu_get(((i) as u32));
                if (!(!(policy).is_null())) {
                    { {
}
_printk(((b"\x013%s: cpufreq policy not found for cpu%d\n\0".as_ptr()) as *const u8), ((b"DATARMNETe6e8431304\0".as_ptr()) as *const u8), i) };
                    return ((3 as i32)).wrapping_neg();
                }
                ret = freq_qos_add_request((((&raw mut (*(policy)).constraints)) as *mut freq_constraints), DATARMNETddcafd8b91, (((1 as i32)) as u32), (0 as i32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: Failed to add freq constraint (%d)\n\0".as_ptr()) as *const u8), ((b"DATARMNETe6e8431304\0".as_ptr()) as *const u8), ret) };
                    return ret;
                }
                DATARMNETddcafd8b91 = (({ {
    let mut __vpp_verify__6: *const core::ffi::c_void = (((core::ptr::null_mut::<core::ffi::c_void>() as *mut freq_qos_request)) as *const core::ffi::c_void);
    __vpp_verify__6;
}
(((((((((((((&raw mut (DATARMNET68a4af61b9))) as *mut freq_qos_request)) as u64)) as *mut freq_qos_request)) as u64)).wrapping_add((*((((&raw mut (__per_cpu_offset))) as *mut u64)).wrapping_offset((i) as isize))))) as *mut freq_qos_request) }) as *mut freq_qos_request);
                policy = cpufreq_cpu_get(((i) as u32));
                if (!(!(policy).is_null())) {
                    { {
}
_printk(((b"\x013%s: cpufreq policy not found for pb cpu%d\n\0".as_ptr()) as *const u8), ((b"DATARMNETe6e8431304\0".as_ptr()) as *const u8), i) };
                    return ((3 as i32)).wrapping_neg();
                }
                ret = freq_qos_add_request((((&raw mut (*(policy)).constraints)) as *mut freq_constraints), DATARMNETddcafd8b91, (((1 as i32)) as u32), (0 as i32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: Failed to add pb freq constraint (%d)\n\0".as_ptr()) as *const u8), ((b"DATARMNETe6e8431304\0".as_ptr()) as *const u8), ret) };
                    return ret;
                }
            }
        }
        {
            {
                __init_work((((&raw mut (DATARMNETbfcbb4b8ac))) as *mut work_struct), (0 as i32));
                (*((((&raw mut (DATARMNETbfcbb4b8ac))) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (DATARMNETbfcbb4b8ac))) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (DATARMNETbfcbb4b8ac))) as *mut work_struct))).func = Some(DATARMNETb90d2272b4);
            }
        }
        {
            {
                __init_work((((&raw mut (DATARMNET3dc8e3c69f))) as *mut work_struct), (0 as i32));
                (*((((&raw mut (DATARMNET3dc8e3c69f))) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (DATARMNET3dc8e3c69f))) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (DATARMNET3dc8e3c69f))) as *mut work_struct))).func = Some(DATARMNET5a406b068f);
            }
        }
        DATARMNET82d7f4ffa2();
        return (0 as i32);
    } // label: err
    DATARMNET82d7f4ffa2();
    free_percpu((((DATARMNETc4b1be7898).DATARMNET9dd9bc4abb) as *mut core::ffi::c_void));
    free_percpu((((DATARMNET7cf8d49bd5).DATARMNETde47bee4ac) as *mut core::ffi::c_void));
    if !(DATARMNETde8f350999).is_null() {
        destroy_workqueue(DATARMNETde8f350999);
        DATARMNETde8f350999 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    }
    return ret;
    0 as i32
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETdf74db7e38() -> i32 {
    DATARMNET009d37d173();
    if !(DATARMNETde8f350999).is_null() {
        destroy_workqueue(DATARMNETde8f350999);
        DATARMNETde8f350999 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    }
    free_percpu((((DATARMNETc4b1be7898).DATARMNET9dd9bc4abb) as *mut core::ffi::c_void));
    free_percpu((((DATARMNET7cf8d49bd5).DATARMNETde47bee4ac) as *mut core::ffi::c_void));
    return (0 as i32);
}

