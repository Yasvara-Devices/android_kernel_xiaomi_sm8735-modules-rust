// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_shs_wq
// Source: qcom/opensource/datarmnet-ext/shs/rmnet_shs_wq.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_shs_t4_trace_rmnet_shs_wq_high"]
    fn trace_rmnet_shs_wq_high(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_shs_t4_trace_rmnet_shs_wq_low"]
    fn trace_rmnet_shs_wq_low(func: u8, evt: u8, uint1: u32, uint2: u32, ulong1: u64, ulong2: u64, ptr1: *mut core::ffi::c_void, ptr2: *mut core::ffi::c_void);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut DATARMNETfbdbab2ef6: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETec2a4f5211: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut DATARMNETb3a4036d6d: i64 = 0 as i64;
    #[unsafe(no_mangle)]
    pub static mut DATARMNETf141197982: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    pub static mut DATARMNET9dc7755be5: *mut DATARMNETa144e2bd00 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa144e2bd00);
    pub static mut DATARMNET6cdd58e74c: DATARMNETc8fdbf9c85 = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET63229bfce5: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (DATARMNET63229bfce5))) as *mut list_head);
__init.prev = (((&raw mut (DATARMNET63229bfce5))) as *mut list_head);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET9825511866: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (DATARMNET9825511866))) as *mut list_head);
__init.prev = (((&raw mut (DATARMNET9825511866))) as *mut list_head);
__init } };
    pub static mut DATARMNETe038d33545: i32 = 0 as i32;
    #[unsafe(no_mangle)]
    pub static mut DATARMNET30a3e83974: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (DATARMNET30a3e83974))) as *mut list_head);
__init.prev = (((&raw mut (DATARMNET30a3e83974))) as *mut list_head);
__init } };
}
pub use __globals::DATARMNETfbdbab2ef6;
pub use __globals::DATARMNETec2a4f5211;
use __globals::DATARMNETb3a4036d6d;
pub use __globals::DATARMNETf141197982;
use __globals::DATARMNET9dc7755be5;
use __globals::DATARMNET6cdd58e74c;
pub use __globals::DATARMNET63229bfce5;
pub use __globals::DATARMNET9825511866;
use __globals::DATARMNETe038d33545;
pub use __globals::DATARMNET30a3e83974;

// source line 56
unsafe extern "C" fn DATARMNET882958a556(mut cpu: i32) -> i32 {
    let mut DATARMNETaec9fb9581: cpumask = walt_get_cpus_taken();
    return ((cpumask_test_cpu(cpu, (((((&raw mut (DATARMNETaec9fb9581))) as *mut cpumask)) as *const cpumask))) as i32);
}

// source line 63
unsafe extern "C" fn DATARMNET6f7f8bf494() {
    let mut DATARMNETecb92a9ca5: DATARMNET177911299b = core::mem::zeroed::<DATARMNET177911299b>();
    DATARMNET1d4b1eff85((((&raw mut (DATARMNETecb92a9ca5))) as *mut DATARMNET177911299b), (DATARMNETecc0627c70).DATARMNET7d667e828e, (DATARMNETecc0627c70).DATARMNET7d667e828e);
    DATARMNETb5d58adbe7((((&raw mut (DATARMNETecb92a9ca5))) as *mut DATARMNET177911299b));
}

// source line 66
unsafe extern "C" fn DATARMNETdb368d4fbd() {
    let mut DATARMNETaec9fb9581: cpumask = core::mem::zeroed::<cpumask>();
    let mut DATARMNETda889fd34d: i32 = 0 as i32;
    let mut DATARMNET9824ef7d49: u32 = (0 as u32);
    if (!(((((((DATARMNETecc0627c70).DATARMNET85a9848b29) as i32)) & ((1 as i32)))) != 0)) {
        return;
    }
    walt_get_cpus_in_state1((((&raw mut (DATARMNETaec9fb9581))) as *mut cpumask));
    {
        DATARMNETda889fd34d = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNETda889fd34d; let __nv = (__old).wrapping_add(1); DATARMNETda889fd34d = __nv; __old }; }
            if !(((DATARMNETda889fd34d) < ((8 as i32)))) { break '__kf_loop_1; }
            if cpumask_test_cpu(DATARMNETda889fd34d, (((((&raw mut (DATARMNETaec9fb9581))) as *mut cpumask)) as *const cpumask)) {
                { let __old = DATARMNET9824ef7d49; let __nv = (__old | ((((((1 as i32)) << ((DATARMNETda889fd34d) as u32))) as u32))); DATARMNET9824ef7d49 = __nv; __nv };
            }
        }
    }
    if (((((DATARMNET9824ef7d49) & ((((32 as i32)) as u32)))) != 0) && ((((DATARMNET9824ef7d49) & ((((64 as i32)) as u32)))) != 0)) {
        if (((((DATARMNETecc0627c70).DATARMNET2f954f58f8) as i32)) != ((4 as i32))) {
            (DATARMNETecc0627c70).DATARMNET2f954f58f8 = (((4 as i32)) as u8);
            (DATARMNETecc0627c70).DATARMNETf510b48c29 = (((156 as i32)) as u8);
            (DATARMNETecc0627c70).DATARMNET637025ccc1 = (((99 as i32)) as u8);
            (*((((&raw mut (DATARMNET4793ed48af))) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = (0 as u64);
            (*((((&raw mut (DATARMNET4793ed48af))) as *mut u64)).wrapping_offset(((6 as i32)) as isize)) = (0 as u64);
            (*((((&raw mut (DATARMNET713717107f))) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = (((100000 as i32)) as u64);
            (*((((&raw mut (DATARMNET713717107f))) as *mut u64)).wrapping_offset(((6 as i32)) as isize)) = (((100000 as i32)) as u64);
            trace_rmnet_shs_wq_low((((11 as i32)) as u8), (((67 as i32)) as u8), (((DATARMNETecc0627c70).DATARMNETf510b48c29) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((20 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } else {
        if (((((DATARMNETecc0627c70).DATARMNET2f954f58f8) as i32)) != ((2 as i32))) {
            (DATARMNETecc0627c70).DATARMNET2f954f58f8 = (((2 as i32)) as u8);
            (DATARMNETecc0627c70).DATARMNETf510b48c29 = (((252 as i32)) as u8);
            (DATARMNETecc0627c70).DATARMNET637025ccc1 = (((3 as i32)) as u8);
            (*((((&raw mut (DATARMNET4793ed48af))) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = (((40000 as i32)) as u64);
            (*((((&raw mut (DATARMNET4793ed48af))) as *mut u64)).wrapping_offset(((6 as i32)) as isize)) = (((40000 as i32)) as u64);
            (*((((&raw mut (DATARMNET713717107f))) as *mut u64)).wrapping_offset(((5 as i32)) as isize)) = (((210000 as i32)) as u64);
            (*((((&raw mut (DATARMNET713717107f))) as *mut u64)).wrapping_offset(((6 as i32)) as isize)) = (((210000 as i32)) as u64);
            trace_rmnet_shs_wq_low((((11 as i32)) as u8), (((67 as i32)) as u8), (((DATARMNETecc0627c70).DATARMNETf510b48c29) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((21 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
}

// source line 98
unsafe extern "C" fn DATARMNETae3b7a67f8() {
    let mut DATARMNETda889fd34d: i32 = (0 as i32);
    let mut DATARMNETb9aecdfadd: i32 = (0 as i32);
    let mut DATARMNET054dda278c: i32 = (0 as i32);
    let mut DATARMNETcfb5dc7296: i32 = (0 as i32);
    let mut DATARMNET09cb196c21: i32 = (1 as i32);
    let mut DATARMNETc75c1d6029: i32 = (0 as i32);
    let mut DATARMNETd4a0b11b47: i32 = 0 as i32;
    let mut DATARMNET92d24dd679: i32 = ((DATARMNETf55430ea0a) as i32);
    let mut DATARMNETaec9fb9581: cpumask = walt_get_cpus_taken();
    let mut DATARMNET1ef0d62aea: cpumask = walt_get_halted_cpus();
    if (!((DATARMNET68dc14b50d) != 0)) {
        return;
    }
    {
        DATARMNETda889fd34d = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNETda889fd34d; let __nv = (__old).wrapping_add(1); DATARMNETda889fd34d = __nv; __old }; }
            if !(((DATARMNETda889fd34d) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((((((1 as i32)) << ((DATARMNETda889fd34d) as u32))) & ((((DATARMNETecc0627c70).map_mask) as i32)))) != 0) && ((((cpumask_test_cpu(DATARMNETda889fd34d, (((((&raw mut (DATARMNET1ef0d62aea))) as *mut cpumask)) as *const cpumask))) as i32)) != 0)) {
                { let __old = DATARMNETb9aecdfadd; let __nv = (__old).wrapping_add(1); DATARMNETb9aecdfadd = __nv; __old };
                if ((DATARMNETb9aecdfadd) > ((2 as i32))) {
                    { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((34 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_loop_1;
                }
                { let __old = DATARMNET054dda278c; let __nv = (__old | ((((1 as i32)) << ((DATARMNETda889fd34d) as u32)))); DATARMNET054dda278c = __nv; __nv };
            }
        }
    }
    {
        DATARMNETda889fd34d = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = DATARMNETda889fd34d; let __nv = (__old).wrapping_add(1); DATARMNETda889fd34d = __nv; __old }; }
            if !(((((DATARMNETda889fd34d) < ((8 as i32)))) && (((DATARMNETb9aecdfadd) < ((2 as i32)))))) { break '__kf_loop_2; }
            if ((((((((1 as i32)) << ((DATARMNETda889fd34d) as u32))) & ((((DATARMNETecc0627c70).map_mask) as i32)))) != 0) && ((((cpumask_test_cpu(DATARMNETda889fd34d, (((((&raw mut (DATARMNETaec9fb9581))) as *mut cpumask)) as *const cpumask))) as i32)) != 0)) {
                { let __old = DATARMNETb9aecdfadd; let __nv = (__old).wrapping_add(1); DATARMNETb9aecdfadd = __nv; __old };
                if ((DATARMNETb9aecdfadd) > ((2 as i32))) {
                    { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((34 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    break '__kf_loop_2;
                }
                { let __old = DATARMNETc75c1d6029; let __nv = (__old | ((((1 as i32)) << ((DATARMNETda889fd34d) as u32)))); DATARMNETc75c1d6029 = __nv; __nv };
                { let __old = DATARMNET054dda278c; let __nv = (__old | ((((1 as i32)) << ((DATARMNETda889fd34d) as u32)))); DATARMNET054dda278c = __nv; __nv };
            }
        }
    }
    if ((DATARMNET92d24dd679) != (DATARMNET054dda278c)) {
        { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((24 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    DATARMNET121c8bc82a = ((DATARMNETc75c1d6029) as u32);
    DATARMNETf55430ea0a = ((DATARMNET054dda278c) as u32);
    if ((((((((1 as i32)) << (((((DATARMNETecc0627c70).DATARMNET7d667e828e) as i32)) as u32))) as u32)) & (DATARMNETf55430ea0a))) != 0 {
        DATARMNETd4a0b11b47 = (if ((((((DATARMNETecc0627c70).DATARMNET85a9848b29) as i32)) & ((8 as i32)))) != 0 { (((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32) } else { (((DATARMNETecc0627c70).DATARMNET637025ccc1) as i32) });
        DATARMNETcfb5dc7296 = DATARMNET362c14e98b((((((((((((((DATARMNETecc0627c70).map_mask) as i32)) & (DATARMNETd4a0b11b47))) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))) as u32)) & ((!(DATARMNETf55430ea0a))))) as u16));
        if ((DATARMNETcfb5dc7296) > ((0 as i32))) {
            DATARMNET09cb196c21 = DATARMNETcfb5dc7296;
            (DATARMNETecc0627c70).DATARMNET5c24e1df05 = ((DATARMNET09cb196c21) as u8);
            { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((23 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            DATARMNET8f9da46b14();
        }
    }
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETdc7bead533(mut DATARMNET42a992465f: u32, mut DATARMNET435f2b5517: u32) -> i32 {
    let mut DATARMNETf632b170b1: *mut DATARMNET228056d4b7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET228056d4b7);
    let mut DATARMNET7bea4a06a6: *mut DATARMNETc8fdbf9c85 = (((&raw mut (DATARMNET6cdd58e74c))) as *mut DATARMNETc8fdbf9c85);
    if ((DATARMNET42a992465f) >= ((((8 as i32)) as u32))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((17 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    DATARMNETf632b170b1 = (((((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))) as *mut DATARMNET228056d4b7);
    return (((((*(DATARMNETf632b170b1)).DATARMNET324c1a8f98) > (((DATARMNET435f2b5517) as u64)))) as i32);
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETa6e92c3315(mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24) {
    (*(DATARMNETd2a694d52a)).DATARMNETadd51beef4 = (0 as i64);
    (*(DATARMNETd2a694d52a)).DATARMNET68714ac92c = (0 as i64);
    (*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    (*(DATARMNETd2a694d52a)).DATARMNET42ceaf5cc2 = (0 as i64);
    (*(DATARMNETd2a694d52a)).DATARMNET4b4a76b094 = (0 as u64);
    (*(DATARMNETd2a694d52a)).DATARMNETa7352711af = (0 as u64);
    (*(DATARMNETd2a694d52a)).rx_bytes = (0 as u64);
    (*(DATARMNETd2a694d52a)).DATARMNET324c1a8f98 = (0 as u64);
    (*(DATARMNETd2a694d52a)).DATARMNETbb80fccd97 = (0 as u64);
    (*(DATARMNETd2a694d52a)).DATARMNET0d682bcb29 = (0 as u64);
    (*(DATARMNETd2a694d52a)).DATARMNET20e8fc9db8 = (0 as u64);
    (*(DATARMNETd2a694d52a)).DATARMNETd34f4b12cd = (0 as u64);
    (*(DATARMNETd2a694d52a)).DATARMNET96e0dea53e = (0 as u64);
    (*(DATARMNETd2a694d52a)).DATARMNET3ecedac168 = (0 as u64);
    (*(DATARMNETd2a694d52a)).DATARMNETce5f56eab9 = (0 as u64);
    (*(DATARMNETd2a694d52a)).DATARMNET6edbc8b649 = (0 as u64);
    (*(DATARMNETd2a694d52a)).DATARMNET77b978dd84 = (0 as u32);
    (*(DATARMNETd2a694d52a)).DATARMNET3b7421773f = (0 as u32);
    (*(DATARMNETd2a694d52a)).DATARMNET29c6349349 = (0 as u8);
    (*(DATARMNETd2a694d52a)).DATARMNETde6a309f37 = (0 as u64);
    (*(DATARMNETd2a694d52a)).DATARMNET9fb369ce5f = (0 as u32);
    (*(DATARMNETd2a694d52a)).DATARMNET17f2abdf03 = (0 as u32);
    (*(DATARMNETd2a694d52a)).DATARMNET399c840115 = (0 as u32);
    (*(DATARMNETd2a694d52a)).DATARMNET1a1d89d417 = (0 as u32);
    (*(DATARMNETd2a694d52a)).DATARMNETb932033f50 = (0 as u32);
    (*(DATARMNETd2a694d52a)).hash = (0 as u32);
    (*(DATARMNETd2a694d52a)).DATARMNET6e1a4eaf09 = (0 as u16);
    (*(DATARMNETd2a694d52a)).DATARMNET7c894c2f8f = (0 as u16);
    (*(DATARMNETd2a694d52a)).DATARMNET87636d0152 = (0 as u8);
    (*(DATARMNETd2a694d52a)).DATARMNET1e9d25d9ff = (0 as u16);
    (*(DATARMNETd2a694d52a)).DATARMNETb5f5519502 = ((1 as i32)).wrapping_neg();
    (*(DATARMNETd2a694d52a)).bif = (0 as u32);
    (*(DATARMNETd2a694d52a)).ack_thresh = (0 as u32);
    INIT_LIST_HEAD((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET742867e97a)) as *mut list_head));
    (*(DATARMNETd2a694d52a)).DATARMNET8a4e1d5aaa = (0 as u8);
    (*(DATARMNETd2a694d52a)).DATARMNET0dc393a345 = (0 as u8);
    trace_rmnet_shs_wq_low((((4 as i32)) as u8), (((9 as i32)) as u8), (((*(DATARMNETd2a694d52a)).DATARMNET0bfc2b2c85) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNETd2a694d52a) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf5b8fce55d(mut DATARMNETe9030b7691: u8, mut DATARMNET1f19f4b029: u8) {
    let mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    '__kf_loop_1: while ((((DATARMNETe9030b7691) as i32)) > ((0 as i32))) {
        DATARMNETd2a694d52a = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((320u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((320u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET6c78e47d24);
        if !(DATARMNETd2a694d52a).is_null() {
            (*(DATARMNETd2a694d52a)).DATARMNET0bfc2b2c85 = DATARMNET1f19f4b029;
            DATARMNETa6e92c3315(DATARMNETd2a694d52a);
            INIT_LIST_HEAD((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb)) as *mut list_head));
            INIT_LIST_HEAD((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET742867e97a)) as *mut list_head));
            DATARMNET36e5e526fa(DATARMNETd2a694d52a);
        } else {
            { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((9 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        DATARMNETd2a694d52a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
        { let __old = DATARMNETe9030b7691; let __nv = (__old).wrapping_sub(1); DATARMNETe9030b7691 = __nv; __old };
    }
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETb062995420() -> *mut DATARMNET6c78e47d24 {
    let mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    let mut DATARMNETe70783182f: *mut DATARMNET6c78e47d24 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    rcu_read_lock();
    spin_lock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
    {
        { {  }; { let __v: *mut DATARMNET6c78e47d24 = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*((((&raw mut (DATARMNET9825511866))) as *mut list_head))).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) }; DATARMNETd2a694d52a = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET6c78e47d24 = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) }; DATARMNETd2a694d52a = __v; __v }; }
            if !((((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb)) as *mut list_head)) != ((((&raw mut (DATARMNET9825511866))) as *mut list_head)))) { break '__kf_loop_1; }
            if (((((*(DATARMNETd2a694d52a)).DATARMNET0dc393a345) as i32)) == ((0 as i32))) {
                DATARMNETe70783182f = DATARMNETd2a694d52a;
                (*(DATARMNETe70783182f)).DATARMNET0dc393a345 = (((1 as i32)) as u8);
                (*(DATARMNETe70783182f)).DATARMNET8a4e1d5aaa = (((1 as i32)) as u8);
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_bh((((&raw mut (DATARMNETfbdbab2ef6))) as *mut spinlock));
    rcu_read_unlock();
    if !(DATARMNETe70783182f).is_null() {
        trace_rmnet_shs_wq_low((((4 as i32)) as u8), (((11 as i32)) as u8), (((*(DATARMNETd2a694d52a)).DATARMNET0bfc2b2c85) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNETd2a694d52a) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        return DATARMNETe70783182f;
    }
    DATARMNETe70783182f = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((320u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((320u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET6c78e47d24);
    if (!(!(DATARMNETe70783182f).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((9 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    }
    DATARMNETa6e92c3315(DATARMNETe70783182f);
    (*(DATARMNETe70783182f)).DATARMNET0bfc2b2c85 = (0 as u8);
    (*(DATARMNETe70783182f)).DATARMNET0dc393a345 = (((1 as i32)) as u8);
    (*(DATARMNETe70783182f)).DATARMNET8a4e1d5aaa = (((1 as i32)) as u8);
    INIT_LIST_HEAD((((&raw mut (*(DATARMNETe70783182f)).DATARMNET6de26f0feb)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(DATARMNETe70783182f)).DATARMNET742867e97a)) as *mut list_head));
    trace_rmnet_shs_wq_low((((4 as i32)) as u8), (((12 as i32)) as u8), (((*(DATARMNETe70783182f)).DATARMNET0bfc2b2c85) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNETe70783182f) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    DATARMNET36e5e526fa(DATARMNETe70783182f);
    return DATARMNETe70783182f;
}

// source line 197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET350f55bfca(mut node_p: *mut DATARMNET63d7680df2) {
    let mut time: timespec64 = core::mem::zeroed::<timespec64>();
    if (!(!(node_p).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    (*(node_p)).DATARMNET341ea38662 = DATARMNETb062995420();
    if (((*(node_p)).DATARMNET341ea38662) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24))) {
        ktime_get_boottime_ts64((((&raw mut (time))) as *mut timespec64));
        (*((*(node_p)).DATARMNET341ea38662)).hash = (*(node_p)).hash;
        (*((*(node_p)).DATARMNET341ea38662)).DATARMNET1e9d25d9ff = (*(node_p)).DATARMNET1e9d25d9ff;
        (*((*(node_p)).DATARMNET341ea38662)).DATARMNET7c894c2f8f = (*(node_p)).map_cpu;
        (*((*(node_p)).DATARMNET341ea38662)).DATARMNET6e1a4eaf09 = (*(node_p)).map_cpu;
        (*((*(node_p)).DATARMNET341ea38662)).DATARMNET87636d0152 = (0 as u8);
        if (((DATARMNETc252c204a8) != 0) && ((((((*((*(node_p)).DATARMNET341ea38662)).DATARMNET1e9d25d9ff) as i32)) == ((6 as i32))))) {
            (*((*(node_p)).DATARMNET341ea38662)).DATARMNET87636d0152 = (((2 as i32)) as u8);
        }
        (*((*(node_p)).DATARMNET341ea38662)).DATARMNET63b1a086d5 = node_p;
        (*((*(node_p)).DATARMNET341ea38662)).DATARMNETadd51beef4 = (((((time).tv_sec).wrapping_mul((((1000000000 as i32)) as i64)))).wrapping_add((time).tv_nsec));
        (*((*(node_p)).DATARMNET341ea38662)).DATARMNET68714ac92c = (((((time).tv_sec).wrapping_mul((((1000000000 as i32)) as i64)))).wrapping_add((time).tv_nsec));
    }
    trace_rmnet_shs_wq_high((((4 as i32)) as u8), (((10 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((node_p) as *mut core::ffi::c_void), (((*(node_p)).DATARMNET341ea38662) as *mut core::ffi::c_void));
}

// source line 213
unsafe extern "C" fn DATARMNETf553c2afd2(mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24) -> u64 {
    let mut DATARMNET253a9fc708: u64 = 0 as u64;
    let mut DATARMNET950c035603: u64 = 0 as u64;
    let mut DATARMNETab4cf0ad84: u16 = 0 as u16;
    let mut DATARMNET0c72af011b: u16 = 0 as u16;
    if (!(!(DATARMNETd2a694d52a).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as u64);
    }
    DATARMNET0c72af011b = ((DATARMNETcab56af6d5) as u16);
    DATARMNETab4cf0ad84 = (((((((100 as i32)) as u32)).wrapping_sub(DATARMNETcab56af6d5))) as u16);
    if (((*(DATARMNETd2a694d52a)).DATARMNET6c2816c16a) == ((0 as u64))) {
        DATARMNET253a9fc708 = (*(DATARMNETd2a694d52a)).DATARMNET324c1a8f98;
    } else {
        DATARMNET950c035603 = { let __a: u64 = (((*(DATARMNETd2a694d52a)).DATARMNET6c2816c16a).wrapping_add((*(DATARMNETd2a694d52a)).DATARMNET253a9fc708)); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        DATARMNET253a9fc708 = { let __a: u64 = ((((((DATARMNETab4cf0ad84) as u64)).wrapping_mul((*(DATARMNETd2a694d52a)).DATARMNET324c1a8f98))).wrapping_add(((((DATARMNET0c72af011b) as u64)).wrapping_mul(DATARMNET950c035603)))); let __b: u64 = ((((((DATARMNETab4cf0ad84) as i32)).wrapping_add(((DATARMNET0c72af011b) as i32)))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    return DATARMNET253a9fc708;
}

// source line 225
unsafe extern "C" fn DATARMNET183789850d(mut DATARMNET42a992465f: u16) -> u64 {
    let mut DATARMNET253a9fc708: u64 = 0 as u64;
    let mut DATARMNET950c035603: u64 = 0 as u64;
    let mut DATARMNETab4cf0ad84: u16 = 0 as u16;
    let mut DATARMNET0c72af011b: u16 = 0 as u16;
    let mut DATARMNETf632b170b1: *mut DATARMNET228056d4b7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET228056d4b7);
    let mut DATARMNET7bea4a06a6: *mut DATARMNETc8fdbf9c85 = (((&raw mut (DATARMNET6cdd58e74c))) as *mut DATARMNETc8fdbf9c85);
    if ((((DATARMNET42a992465f) as i32)) >= ((8 as i32))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((17 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as u64);
    }
    DATARMNETf632b170b1 = (((((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))) as *mut DATARMNET228056d4b7);
    DATARMNET0c72af011b = ((DATARMNETcab56af6d5) as u16);
    DATARMNETab4cf0ad84 = (((((((100 as i32)) as u32)).wrapping_sub(DATARMNETcab56af6d5))) as u16);
    if (((*(DATARMNETf632b170b1)).DATARMNET27c3925eff) == ((0 as u64))) {
        DATARMNET253a9fc708 = (*(DATARMNETf632b170b1)).DATARMNET253a9fc708;
    } else {
        DATARMNET950c035603 = { let __a: u64 = (((*(DATARMNETf632b170b1)).DATARMNET27c3925eff).wrapping_add((*(DATARMNETf632b170b1)).DATARMNET253a9fc708)); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        DATARMNET253a9fc708 = { let __a: u64 = ((((((DATARMNETab4cf0ad84) as u64)).wrapping_mul((*(DATARMNETf632b170b1)).DATARMNET324c1a8f98))).wrapping_add(((((DATARMNET0c72af011b) as u64)).wrapping_mul(DATARMNET950c035603)))); let __b: u64 = ((((((DATARMNETab4cf0ad84) as i32)).wrapping_add(((DATARMNET0c72af011b) as i32)))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    trace_rmnet_shs_wq_high((((7 as i32)) as u8), (((38 as i32)) as u8), ((DATARMNET42a992465f) as u32), (((*(DATARMNETf632b170b1)).DATARMNET324c1a8f98) as u32), (*(DATARMNETf632b170b1)).DATARMNET27c3925eff, DATARMNET253a9fc708, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return DATARMNET253a9fc708;
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET0aa47ce397(mut DATARMNET7b2c1bbf38: *mut DATARMNET6c78e47d24) {
    let mut node_p: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    let mut ep: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    if (!(!(DATARMNET7b2c1bbf38).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    node_p = (*(DATARMNET7b2c1bbf38)).DATARMNET63b1a086d5;
    {
        ep = { {
}
((((((((*((((&raw mut (DATARMNET30a3e83974))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET9b44b71ee9 = { {
}
(((((((((*(ep)).DATARMNET0763436b8d).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) }; ep = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET30a3e83974))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(node_p)).dev) == ((*(ep)).ep)) {
                (*(DATARMNET7b2c1bbf38)).DATARMNET9fb369ce5f = (((*(ep)).DATARMNET9fb369ce5f) as u32);
                (*(DATARMNET7b2c1bbf38)).DATARMNET399c840115 = (((*(ep)).DATARMNET24a91635db) as u32);
                (*(DATARMNET7b2c1bbf38)).DATARMNET1a1d89d417 = (((*(ep)).DATARMNET1a1d89d417) as u32);
                if (((((*(DATARMNET7b2c1bbf38)).DATARMNET1e9d25d9ff) as i32)) == ((6 as i32))) {
                    {
                    }
                    { let __lp = ((&raw mut (*(ep)).DATARMNET4eb77c78e6)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(DATARMNET7b2c1bbf38)).DATARMNETbb80fccd97); *__lp = __nv; __nv };
                } else {
                    if (((((*(DATARMNET7b2c1bbf38)).DATARMNET1e9d25d9ff) as i32)) == ((17 as i32))) {
                        {
                        }
                        { let __lp = ((&raw mut (*(ep)).DATARMNET257fc4b2d4)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(DATARMNET7b2c1bbf38)).DATARMNETbb80fccd97); *__lp = __nv; __nv };
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    trace_rmnet_shs_wq_low((((6 as i32)) as u8), (((21 as i32)) as u8), (*(DATARMNET7b2c1bbf38)).DATARMNET9fb369ce5f, (*(DATARMNET7b2c1bbf38)).DATARMNET399c840115, (((*(DATARMNET7b2c1bbf38)).DATARMNET1a1d89d417) as u64), (((3567 as i32)) as u64), ((DATARMNET7b2c1bbf38) as *mut core::ffi::c_void), ((node_p) as *mut core::ffi::c_void));
}

// source line 261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETc55315279b(mut DATARMNETdbe9f3dbe3: *mut DATARMNET6c78e47d24, mut node_p: *mut DATARMNET63d7680df2) {
    let mut idx: i32 = DATARMNETe038d33545;
    if (!((DATARMNET58b009b16b) != 0)) {
        return;
    }
    if (((!(!(DATARMNETdbe9f3dbe3).is_null()))) || ((!(!(node_p).is_null())))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    if (((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) < ((0 as i32))) {
        idx = { let __a: i32 = idx; let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
        (*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502 = idx;
        { let __old = DATARMNETe038d33545; let __nv = (__old).wrapping_add(1); DATARMNETe038d33545 = __nv; __old };
    }
    (*((((&raw mut (DATARMNETbf3b6fdfc8))) as *mut u64)).wrapping_offset(((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) as isize)) = (((*(DATARMNETdbe9f3dbe3)).hash) as u64);
    (*((((&raw mut (DATARMNET0fec241216))) as *mut u64)).wrapping_offset(((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) as isize)) = (((*(node_p)).DATARMNET1e9d25d9ff) as u64);
    (*((((&raw mut (DATARMNET9e5e8e4048))) as *mut u64)).wrapping_offset(((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) as isize)) = (({ let __a: i64 = (*(DATARMNETdbe9f3dbe3)).DATARMNET42ceaf5cc2; let __b: i64 = (((1000000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    (*((((&raw mut (DATARMNET4b1ae621cd))) as *mut u64)).wrapping_offset(((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) as isize)) = (*(DATARMNETdbe9f3dbe3)).DATARMNETbb80fccd97;
    (*((((&raw mut (DATARMNETf5133a99c6))) as *mut u64)).wrapping_offset(((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) as isize)) = (*(DATARMNETdbe9f3dbe3)).DATARMNET324c1a8f98;
    (*((((&raw mut (DATARMNET47956cbb0f))) as *mut u64)).wrapping_offset(((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) as isize)) = (*(DATARMNETdbe9f3dbe3)).rx_bytes;
    (*((((&raw mut (DATARMNET338c8e7a2b))) as *mut u64)).wrapping_offset(((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) as isize)) = (*(DATARMNETdbe9f3dbe3)).DATARMNET4b4a76b094;
    (*((((&raw mut (DATARMNETdba344c809))) as *mut i32)).wrapping_offset(((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) as isize)) = (((*(DATARMNETdbe9f3dbe3)).DATARMNET7c894c2f8f) as i32);
    (*((((&raw mut (DATARMNET99a934c43a))) as *mut i32)).wrapping_offset(((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) as isize)) = (((*(DATARMNETdbe9f3dbe3)).DATARMNET6e1a4eaf09) as i32);
    (*((((&raw mut (DATARMNETc5d73c43e6))) as *mut u64)).wrapping_offset(((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) as isize)) = (*((((&raw mut (*(DATARMNETdbe9f3dbe3)).DATARMNET61e1ee0e95)) as *mut u64)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (DATARMNETf4aa8ec23f))) as *mut u64)).wrapping_offset(((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) as isize)) = (*((((&raw mut (*(DATARMNETdbe9f3dbe3)).DATARMNET61e1ee0e95)) as *mut u64)).wrapping_offset(((2 as i32)) as isize));
    (*((((&raw mut (DATARMNET6d75219ffb))) as *mut u64)).wrapping_offset(((*(DATARMNETdbe9f3dbe3)).DATARMNETb5f5519502) as isize)) = (*((((&raw mut (*(DATARMNETdbe9f3dbe3)).DATARMNET61e1ee0e95)) as *mut u64)).wrapping_offset(((3 as i32)) as isize));
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETd245b71b63(mut DATARMNETdbe9f3dbe3: *mut DATARMNET6c78e47d24, mut node_p: *mut DATARMNET63d7680df2) -> u8 {
    if (((!(!(DATARMNETdbe9f3dbe3).is_null()))) || ((!(!(node_p).is_null())))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as u8);
    }
    if (((*(node_p)).DATARMNET11930c5df8) == ((*(DATARMNETdbe9f3dbe3)).DATARMNET4b4a76b094)) {
        return (0 as u8);
    }
    return (((1 as i32)) as u8);
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETb49b4f6385(mut DATARMNETdbe9f3dbe3: *mut DATARMNET6c78e47d24, mut node_p: *mut DATARMNET63d7680df2) {
    let mut DATARMNET96f21fddc1: i64 = 0 as i64;
    if (((!(!(DATARMNETdbe9f3dbe3).is_null()))) || ((!(!(node_p).is_null())))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    DATARMNET96f21fddc1 = ((DATARMNETb3a4036d6d).wrapping_sub((*(DATARMNETdbe9f3dbe3)).DATARMNETadd51beef4));
    (*(DATARMNETdbe9f3dbe3)).DATARMNET42ceaf5cc2 = DATARMNET96f21fddc1;
    trace_rmnet_shs_wq_low((((6 as i32)) as u8), (((25 as i32)) as u8), (*(DATARMNETdbe9f3dbe3)).hash, ((DATARMNET96f21fddc1) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNETdbe9f3dbe3) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET9a7769cf21(mut DATARMNETdbe9f3dbe3: *mut DATARMNET6c78e47d24) {
    let mut DATARMNET96f21fddc1: i64 = 0 as i64;
    let mut DATARMNETee9f72f13f: u64 = 0 as u64;
    let mut DATARMNET539a572f34: u64 = 0 as u64;
    let mut DATARMNET33b006454e: u64 = 0 as u64;
    let mut node_p: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    if (!(!(DATARMNETdbe9f3dbe3).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    node_p = (*(DATARMNETdbe9f3dbe3)).DATARMNET63b1a086d5;
    if (!((DATARMNETd245b71b63(DATARMNETdbe9f3dbe3, node_p)) != 0)) {
        (*(DATARMNETdbe9f3dbe3)).DATARMNET324c1a8f98 = (0 as u64);
        (*(DATARMNETdbe9f3dbe3)).DATARMNET253a9fc708 = (0 as u64);
        (*(DATARMNETdbe9f3dbe3)).DATARMNETbb80fccd97 = (0 as u64);
        DATARMNETb49b4f6385(DATARMNETdbe9f3dbe3, node_p);
        DATARMNETc55315279b(DATARMNETdbe9f3dbe3, node_p);
        return;
    }
    trace_rmnet_shs_wq_low((((6 as i32)) as u8), (((20 as i32)) as u8), (*(DATARMNETdbe9f3dbe3)).hash, (((3567 as i32)) as u32), (*(DATARMNETdbe9f3dbe3)).DATARMNET324c1a8f98, (*(DATARMNETdbe9f3dbe3)).DATARMNETbb80fccd97, ((DATARMNETdbe9f3dbe3) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    DATARMNET0aa47ce397(DATARMNETdbe9f3dbe3);
    (*(DATARMNETdbe9f3dbe3)).DATARMNET42ceaf5cc2 = (0 as i64);
    (*(DATARMNETdbe9f3dbe3)).DATARMNET68714ac92c = (*((*(node_p)).DATARMNET341ea38662)).DATARMNETadd51beef4;
    (*(DATARMNETdbe9f3dbe3)).DATARMNET6edbc8b649 = (*((*(node_p)).DATARMNET341ea38662)).DATARMNET4b4a76b094;
    (*(DATARMNETdbe9f3dbe3)).DATARMNET3b7421773f = (*((*(node_p)).DATARMNET341ea38662)).DATARMNET77b978dd84;
    (*(DATARMNETdbe9f3dbe3)).DATARMNET4025a4ec90 = (*((*(node_p)).DATARMNET341ea38662)).DATARMNETa7352711af;
    (*(DATARMNETdbe9f3dbe3)).DATARMNETd34f4b12cd = (*((*(node_p)).DATARMNET341ea38662)).DATARMNET3ecedac168;
    (*(DATARMNETdbe9f3dbe3)).DATARMNET96e0dea53e = (*((*(node_p)).DATARMNET341ea38662)).DATARMNETce5f56eab9;
    (*(DATARMNETdbe9f3dbe3)).DATARMNETde6a309f37 = (*((*(node_p)).DATARMNET341ea38662)).rx_bytes;
    (*(DATARMNETdbe9f3dbe3)).DATARMNETadd51beef4 = DATARMNETb3a4036d6d;
    (*(DATARMNETdbe9f3dbe3)).DATARMNET4b4a76b094 = (*(node_p)).DATARMNET11930c5df8;
    (*(DATARMNETdbe9f3dbe3)).DATARMNET77b978dd84 = (*(node_p)).DATARMNET1743c92e66;
    (*(DATARMNETdbe9f3dbe3)).DATARMNET29c6349349 = (((((*(DATARMNETdbe9f3dbe3)).DATARMNET77b978dd84) != ((*(DATARMNETdbe9f3dbe3)).DATARMNET3b7421773f))) as u8);
    (*(DATARMNETdbe9f3dbe3)).DATARMNETa7352711af = (*(node_p)).DATARMNETa8940e4a7b;
    (*(DATARMNETdbe9f3dbe3)).DATARMNET3ecedac168 = (*(node_p)).DATARMNET3ecedac168;
    (*(DATARMNETdbe9f3dbe3)).DATARMNETce5f56eab9 = (*(node_p)).DATARMNETce5f56eab9;
    (*(DATARMNETdbe9f3dbe3)).rx_bytes = (*(node_p)).DATARMNET2594c418db;
    DATARMNET96f21fddc1 = (((*(DATARMNETdbe9f3dbe3)).DATARMNETadd51beef4).wrapping_sub((*(DATARMNETdbe9f3dbe3)).DATARMNET68714ac92c));
    DATARMNET96f21fddc1 = (if ((((DATARMNET96f21fddc1) > (((((DATARMNET1fc3ad67fd).wrapping_mul((((1000000 as i32)) as u32)))) as i64)))) && (((DATARMNET1fc3ad67fd) > ((0 as u32))))) { DATARMNET96f21fddc1 } else { (((100000000 as i32)) as i64) });
    DATARMNETee9f72f13f = (((*(DATARMNETdbe9f3dbe3)).DATARMNET4b4a76b094).wrapping_sub((*(DATARMNETdbe9f3dbe3)).DATARMNET6edbc8b649));
    DATARMNET539a572f34 = (((*(DATARMNETdbe9f3dbe3)).DATARMNETa7352711af).wrapping_sub((*(DATARMNETdbe9f3dbe3)).DATARMNET4025a4ec90));
    DATARMNET33b006454e = (((*(DATARMNETdbe9f3dbe3)).rx_bytes).wrapping_sub((*(DATARMNETdbe9f3dbe3)).DATARMNETde6a309f37));
    {
    }
    (*(DATARMNETdbe9f3dbe3)).DATARMNET324c1a8f98 = { let __a: u64 = ((DATARMNETee9f72f13f).wrapping_mul((((1000000000 as i32)) as u64))); let __b: u64 = ((DATARMNET96f21fddc1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(DATARMNETdbe9f3dbe3)).DATARMNETbb80fccd97 = { let __a: u64 = ((DATARMNET33b006454e).wrapping_mul((((1000000000 as i32)) as u64))); let __b: u64 = ((DATARMNET96f21fddc1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(DATARMNETdbe9f3dbe3)).DATARMNETbb80fccd97 = (((*(DATARMNETdbe9f3dbe3)).DATARMNETbb80fccd97).wrapping_mul((((8 as i32)) as u64)));
    (*(DATARMNETdbe9f3dbe3)).DATARMNET253a9fc708 = DATARMNETf553c2afd2(DATARMNETdbe9f3dbe3);
    if ((DATARMNET539a572f34) > ((0 as u64))) {
        (*(DATARMNETdbe9f3dbe3)).DATARMNET95266642d1 = { let __a: u64 = DATARMNETee9f72f13f; let __b: u64 = DATARMNET539a572f34; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        {
        }
    } else {
        (*(DATARMNETdbe9f3dbe3)).DATARMNET95266642d1 = (0 as u64);
    }
    (*(DATARMNETdbe9f3dbe3)).DATARMNET0d682bcb29 = (((*(DATARMNETdbe9f3dbe3)).DATARMNET3ecedac168).wrapping_sub((*(DATARMNETdbe9f3dbe3)).DATARMNETd34f4b12cd));
    (*(DATARMNETdbe9f3dbe3)).DATARMNET20e8fc9db8 = (((*(DATARMNETdbe9f3dbe3)).DATARMNETce5f56eab9).wrapping_sub((*(DATARMNETdbe9f3dbe3)).DATARMNET96e0dea53e));
    {
    }
    {
    }
    {
    }
    (*(DATARMNETdbe9f3dbe3)).DATARMNET6c2816c16a = (*(DATARMNETdbe9f3dbe3)).DATARMNET324c1a8f98;
    DATARMNETc55315279b(DATARMNETdbe9f3dbe3, node_p);
    trace_rmnet_shs_wq_high((((6 as i32)) as u8), (((27 as i32)) as u8), (*(DATARMNETdbe9f3dbe3)).hash, (((*(DATARMNETdbe9f3dbe3)).DATARMNET324c1a8f98) as u32), (*(DATARMNETdbe9f3dbe3)).DATARMNETbb80fccd97, (({ let __a: i64 = DATARMNET96f21fddc1; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64), ((DATARMNETdbe9f3dbe3) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    (*(DATARMNETdbe9f3dbe3)).bif = (*(node_p)).bif;
    (*(DATARMNETdbe9f3dbe3)).ack_thresh = (*(node_p)).ack_thresh;
    {
    }
}

// source line 373
unsafe extern "C" fn DATARMNET33f47350f0(mut cpu: u16, mut DATARMNETcf7ef40ff9: *mut DATARMNET228056d4b7) {
    if (!((DATARMNET58b009b16b) != 0)) {
        return;
    }
    if ((((cpu) as i32)) >= ((8 as i32))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((17 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    if (!(!(DATARMNETcf7ef40ff9).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    (*((((&raw mut (DATARMNET79263b1183))) as *mut u64)).wrapping_offset((cpu) as isize)) = (*(DATARMNETcf7ef40ff9)).DATARMNETbb80fccd97;
    (*((((&raw mut (DATARMNET229d52b629))) as *mut u64)).wrapping_offset((cpu) as isize)) = (*(DATARMNETcf7ef40ff9)).DATARMNET324c1a8f98;
    (*((((&raw mut (DATARMNET18f2ba4444))) as *mut u32)).wrapping_offset((cpu) as isize)) = (((*(DATARMNETcf7ef40ff9)).flows) as u32);
    (*((((&raw mut (DATARMNET77240d48ee))) as *mut u64)).wrapping_offset((cpu) as isize)) = (*(DATARMNETcf7ef40ff9)).rx_bytes;
    (*((((&raw mut (DATARMNET77189ab85c))) as *mut u64)).wrapping_offset((cpu) as isize)) = (*(DATARMNETcf7ef40ff9)).DATARMNET7fc41d655d;
    (*((((&raw mut (DATARMNETd27ed7efea))) as *mut u64)).wrapping_offset((cpu) as isize)) = (((*(DATARMNETcf7ef40ff9)).DATARMNET69770f8ef7) as u64);
    (*((((&raw mut (DATARMNET377ecf13ca))) as *mut u64)).wrapping_offset((cpu) as isize)) = (((*(DATARMNETcf7ef40ff9)).DATARMNET17380ba0f8) as u64);
}

// source line 383
unsafe extern "C" fn DATARMNET8b2fb5dc3c() {
    let mut DATARMNET3c48cbf7e4: *mut DATARMNETc8fdbf9c85 = (((&raw mut (DATARMNET6cdd58e74c))) as *mut DATARMNETc8fdbf9c85);
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut DATARMNETe3ed6089ca: u64 = 0 as u64;
    let mut byte_diff: u64 = 0 as u64;
    let mut DATARMNET96f21fddc1: i64 = 0 as i64;
    (*(DATARMNET3c48cbf7e4)).DATARMNET601156672d = (*(DATARMNET3c48cbf7e4)).DATARMNET4947607c52;
    (*(DATARMNET3c48cbf7e4)).DATARMNETbfe25a2160 = (*(DATARMNET3c48cbf7e4)).DATARMNET903a2cea81;
    port = (DATARMNETecc0627c70).port;
    if (!(!(port).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((11 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    (*(DATARMNET3c48cbf7e4)).DATARMNET903a2cea81 = ((*(port)).stats).dl_hdr_total_pkts;
    (*(DATARMNET3c48cbf7e4)).DATARMNET4947607c52 = ((*(port)).stats).dl_hdr_total_bytes;
    DATARMNET96f21fddc1 = ((DATARMNETb3a4036d6d).wrapping_sub((*(DATARMNET3c48cbf7e4)).DATARMNET68714ac92c));
    DATARMNET96f21fddc1 = (if ((((DATARMNET96f21fddc1) > (((((DATARMNET1fc3ad67fd).wrapping_mul((((1000000 as i32)) as u32)))) as i64)))) && (((DATARMNET1fc3ad67fd) > ((0 as u32))))) { DATARMNET96f21fddc1 } else { (((100000000 as i32)) as i64) });
    DATARMNETe3ed6089ca = (((*(DATARMNET3c48cbf7e4)).DATARMNET903a2cea81).wrapping_sub((*(DATARMNET3c48cbf7e4)).DATARMNETbfe25a2160));
    byte_diff = (((*(DATARMNET3c48cbf7e4)).DATARMNET4947607c52).wrapping_sub((*(DATARMNET3c48cbf7e4)).DATARMNET601156672d));
    (*(DATARMNET3c48cbf7e4)).DATARMNET3067b3dafd = { let __a: u64 = ((DATARMNETe3ed6089ca).wrapping_mul((((1000000000 as i32)) as u64))); let __b: u64 = ((DATARMNET96f21fddc1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(DATARMNET3c48cbf7e4)).DATARMNET47334112aa = { let __a: u64 = ((byte_diff).wrapping_mul((((1000000000 as i32)) as u64))); let __b: u64 = ((DATARMNET96f21fddc1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(DATARMNET3c48cbf7e4)).DATARMNET47334112aa = (((*(DATARMNET3c48cbf7e4)).DATARMNET47334112aa).wrapping_mul((((8 as i32)) as u64)));
}

// source line 402
unsafe extern "C" fn DATARMNET0ce3f33785() {
    let mut DATARMNET3c48cbf7e4: *mut DATARMNETc8fdbf9c85 = (((&raw mut (DATARMNET6cdd58e74c))) as *mut DATARMNETc8fdbf9c85);
    let mut DATARMNETe3ed6089ca: u64 = 0 as u64;
    let mut byte_diff: u64 = 0 as u64;
    let mut DATARMNETccb5dc8a5c: u64 = 0 as u64;
    let mut DATARMNET4df302dbd6: u64 = 0 as u64;
    let mut DATARMNET96f21fddc1: i64 = ((DATARMNETb3a4036d6d).wrapping_sub((*(DATARMNET3c48cbf7e4)).DATARMNET68714ac92c));
    DATARMNET96f21fddc1 = (if ((((DATARMNET96f21fddc1) > (((((DATARMNET1fc3ad67fd).wrapping_mul((((1000000 as i32)) as u32)))) as i64)))) && (((DATARMNET1fc3ad67fd) > ((0 as u32))))) { DATARMNET96f21fddc1 } else { (((100000000 as i32)) as i64) });
    DATARMNETe3ed6089ca = (((*(DATARMNET3c48cbf7e4)).DATARMNET7fc41d655d).wrapping_sub((*(DATARMNET3c48cbf7e4)).DATARMNET9853a006ae));
    byte_diff = (((*(DATARMNET3c48cbf7e4)).rx_bytes).wrapping_sub((*(DATARMNET3c48cbf7e4)).DATARMNETde6a309f37));
    DATARMNETccb5dc8a5c = { let __a: u64 = ((DATARMNETe3ed6089ca).wrapping_mul((((1000000000 as i32)) as u64))); let __b: u64 = ((DATARMNET96f21fddc1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    DATARMNET4df302dbd6 = { let __a: u64 = ((byte_diff).wrapping_mul((((1000000000 as i32)) as u64))); let __b: u64 = ((DATARMNET96f21fddc1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(DATARMNET3c48cbf7e4)).DATARMNET8233cb4988 = (*(DATARMNET3c48cbf7e4)).DATARMNETbb80fccd97;
    (*(DATARMNET3c48cbf7e4)).DATARMNET27c3925eff = (*(DATARMNET3c48cbf7e4)).DATARMNET324c1a8f98;
    (*(DATARMNET3c48cbf7e4)).DATARMNETbb80fccd97 = ((DATARMNET4df302dbd6).wrapping_mul((((8 as i32)) as u64)));
    (*(DATARMNET3c48cbf7e4)).DATARMNET324c1a8f98 = DATARMNETccb5dc8a5c;
    (*(DATARMNET3c48cbf7e4)).DATARMNET68714ac92c = DATARMNETb3a4036d6d;
    (*(DATARMNET3c48cbf7e4)).DATARMNETde6a309f37 = (*(DATARMNET3c48cbf7e4)).rx_bytes;
    (*(DATARMNET3c48cbf7e4)).DATARMNET9853a006ae = (*(DATARMNET3c48cbf7e4)).DATARMNET7fc41d655d;
    trace_rmnet_shs_wq_high((((8 as i32)) as u8), (((44 as i32)) as u8), (((*(DATARMNET3c48cbf7e4)).DATARMNET324c1a8f98) as u32), (((*(DATARMNET3c48cbf7e4)).DATARMNET3067b3dafd) as u32), (*(DATARMNET3c48cbf7e4)).DATARMNETbb80fccd97, (*(DATARMNET3c48cbf7e4)).DATARMNET47334112aa, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 424
unsafe extern "C" fn DATARMNET73d2153565(mut cpu: u16) {
    let mut DATARMNETcf7ef40ff9: *mut DATARMNET228056d4b7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET228056d4b7);
    let mut DATARMNET96f21fddc1: i64 = 0 as i64;
    let mut DATARMNET55fffa9aa9: u64 = 0 as u64;
    let mut DATARMNETedf00aed6f: u64 = 0 as u64;
    let mut DATARMNET8233cb4988: u64 = 0 as u64;
    let mut DATARMNET27c3925eff: u64 = 0 as u64;
    let mut DATARMNET8f1cb43b32: u32 = 0 as u32;
    if ((((cpu) as i32)) >= ((8 as i32))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((17 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    DATARMNETcf7ef40ff9 = (((((((&raw mut (DATARMNET6cdd58e74c).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((cpu) as isize))) as *mut DATARMNET228056d4b7);
    DATARMNET55fffa9aa9 = (((*(DATARMNETcf7ef40ff9)).DATARMNET7fc41d655d).wrapping_sub((*(DATARMNETcf7ef40ff9)).DATARMNET9853a006ae));
    DATARMNET8f1cb43b32 = DATARMNETadb0248bd4(((cpu) as u8));
    if (((*(DATARMNETcf7ef40ff9)).DATARMNET14b0d18481) == ((0 as u32))) {
        (*(DATARMNETcf7ef40ff9)).DATARMNET14b0d18481 = DATARMNET8f1cb43b32;
    }
    (*(DATARMNETcf7ef40ff9)).DATARMNET8b9956a3f9 = (*(DATARMNETcf7ef40ff9)).DATARMNETae196235f2;
    (*(DATARMNETcf7ef40ff9)).DATARMNETae196235f2 = DATARMNET8f1cb43b32;
    (*(DATARMNETcf7ef40ff9)).DATARMNET69770f8ef7 = (((*(DATARMNETcf7ef40ff9)).DATARMNETae196235f2).wrapping_sub((*(DATARMNETcf7ef40ff9)).DATARMNET8b9956a3f9));
    (*(DATARMNETcf7ef40ff9)).DATARMNET17380ba0f8 = (((*(DATARMNETcf7ef40ff9)).DATARMNETae196235f2).wrapping_sub((*(DATARMNETcf7ef40ff9)).DATARMNET14b0d18481));
    if (((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((cpu) as isize))).DATARMNET1e1f197118) != 0 {
        ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((cpu) as isize))).DATARMNET1e1f197118 = (({ let __a: u32 = ((((((((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((cpu) as isize))).DATARMNET1e1f197118) as i32)).wrapping_add((1 as i32)))) as u32); let __b: u32 = (if (!((DATARMNET25c61a512c) != 0)) { (((2 as i32)) as u32) } else { DATARMNET25c61a512c }); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    }
    if ((DATARMNET55fffa9aa9) == ((0 as u64))) {
        (*(DATARMNETcf7ef40ff9)).DATARMNET68714ac92c = DATARMNETb3a4036d6d;
        (*(DATARMNETcf7ef40ff9)).DATARMNETbb80fccd97 = (0 as u64);
        (*(DATARMNETcf7ef40ff9)).DATARMNET324c1a8f98 = (0 as u64);
        (*(DATARMNETcf7ef40ff9)).DATARMNET253a9fc708 = (0 as u64);
        if (DATARMNETc252c204a8) != 0 {
            DATARMNETc6439e3d71((((&raw mut (DATARMNET6cdd58e74c))) as *mut DATARMNETc8fdbf9c85), DATARMNETcf7ef40ff9, (((&raw mut (DATARMNETe46ae760db))) as *mut list_head));
        }
        DATARMNET33f47350f0(cpu, DATARMNETcf7ef40ff9);
        ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((cpu) as isize))).DATARMNET72067bf727 = (0 as u8);
        return;
    }
    DATARMNET96f21fddc1 = ((DATARMNETb3a4036d6d).wrapping_sub((*(DATARMNETcf7ef40ff9)).DATARMNET68714ac92c));
    DATARMNETedf00aed6f = (((*(DATARMNETcf7ef40ff9)).rx_bytes).wrapping_sub((*(DATARMNETcf7ef40ff9)).DATARMNETde6a309f37));
    DATARMNET96f21fddc1 = (if ((((DATARMNET96f21fddc1) > (((((DATARMNET1fc3ad67fd).wrapping_mul((((1000000 as i32)) as u32)))) as i64)))) && (((DATARMNET1fc3ad67fd) > ((0 as u32))))) { DATARMNET96f21fddc1 } else { (((100000000 as i32)) as i64) });
    DATARMNET8233cb4988 = (*(DATARMNETcf7ef40ff9)).DATARMNETbb80fccd97;
    DATARMNET27c3925eff = (*(DATARMNETcf7ef40ff9)).DATARMNET324c1a8f98;
    (*(DATARMNETcf7ef40ff9)).DATARMNET324c1a8f98 = { let __a: u64 = ((DATARMNET55fffa9aa9).wrapping_mul((((1000000000 as i32)) as u64))); let __b: u64 = ((DATARMNET96f21fddc1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(DATARMNETcf7ef40ff9)).DATARMNETbb80fccd97 = { let __a: u64 = ((DATARMNETedf00aed6f).wrapping_mul((((1000000000 as i32)) as u64))); let __b: u64 = ((DATARMNET96f21fddc1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(DATARMNETcf7ef40ff9)).DATARMNETbb80fccd97 = (((*(DATARMNETcf7ef40ff9)).DATARMNETbb80fccd97).wrapping_mul((((8 as i32)) as u64)));
    (*(DATARMNETcf7ef40ff9)).DATARMNET253a9fc708 = DATARMNET183789850d(cpu);
    (*(DATARMNETcf7ef40ff9)).DATARMNET8233cb4988 = DATARMNET8233cb4988;
    (*(DATARMNETcf7ef40ff9)).DATARMNET27c3925eff = DATARMNET27c3925eff;
    (*(DATARMNETcf7ef40ff9)).DATARMNET68714ac92c = DATARMNETb3a4036d6d;
    (*(DATARMNETcf7ef40ff9)).DATARMNET9853a006ae = (*(DATARMNETcf7ef40ff9)).DATARMNET7fc41d655d;
    (*(DATARMNETcf7ef40ff9)).DATARMNETde6a309f37 = (*(DATARMNETcf7ef40ff9)).rx_bytes;
    (*(DATARMNETcf7ef40ff9)).DATARMNETc0b20e240a = (*(DATARMNETcf7ef40ff9)).DATARMNETbb80fccd97;
    if (((((DATARMNET362b15f941(cpu)) != 0) && ((((*(DATARMNETcf7ef40ff9)).DATARMNET324c1a8f98) < ((((34000 as i32)) as u64)))))) && ((((*(DATARMNETcf7ef40ff9)).DATARMNET324c1a8f98) > ((((15000 as i32)) as u64))))) {
        ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((cpu) as isize))).DATARMNET72067bf727 = (((1 as i32)) as u8);
    } else {
        ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((cpu) as isize))).DATARMNET72067bf727 = (0 as u8);
    }
    if (DATARMNETc252c204a8) != 0 {
        DATARMNETc6439e3d71((((&raw mut (DATARMNET6cdd58e74c))) as *mut DATARMNETc8fdbf9c85), DATARMNETcf7ef40ff9, (((&raw mut (DATARMNETe46ae760db))) as *mut list_head));
    }
    trace_rmnet_shs_wq_high((((7 as i32)) as u8), (((35 as i32)) as u8), ((cpu) as u32), (((*(DATARMNETcf7ef40ff9)).flows) as u32), (*(DATARMNETcf7ef40ff9)).DATARMNET324c1a8f98, (*(DATARMNETcf7ef40ff9)).DATARMNETbb80fccd97, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    DATARMNET33f47350f0(cpu, DATARMNETcf7ef40ff9);
}

// source line 475
unsafe extern "C" fn DATARMNET617b443145() {
    let mut cpu: u16 = 0 as u16;
    trace_rmnet_shs_wq_high((((7 as i32)) as u8), (((28 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    {
        cpu = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !(((((cpu) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            DATARMNET73d2153565(cpu);
        }
    }
    trace_rmnet_shs_wq_high((((7 as i32)) as u8), (((42 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET5b2ed86112(mut DATARMNET7b2c1bbf38: *mut DATARMNET6c78e47d24) {
    let mut DATARMNET3c48cbf7e4: *mut DATARMNETc8fdbf9c85 = (((&raw mut (DATARMNET6cdd58e74c))) as *mut DATARMNETc8fdbf9c85);
    let mut node_p: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    let mut DATARMNETee9f72f13f: u64 = 0 as u64;
    let mut byte_diff: u64 = 0 as u64;
    let mut DATARMNET42a992465f: u16 = 0 as u16;
    if (!(!(DATARMNET7b2c1bbf38).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    node_p = (*(DATARMNET7b2c1bbf38)).DATARMNET63b1a086d5;
    if (((*(DATARMNET7b2c1bbf38)).DATARMNET42ceaf5cc2) > ((0 as i64))) {
        return;
    }
    DATARMNET42a992465f = (*(node_p)).map_cpu;
    if ((((DATARMNET42a992465f) as i32)) >= ((8 as i32))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    DATARMNETee9f72f13f = (((*(DATARMNET7b2c1bbf38)).DATARMNET4b4a76b094).wrapping_sub((*(DATARMNET7b2c1bbf38)).DATARMNET6edbc8b649));
    byte_diff = (((*(DATARMNET7b2c1bbf38)).rx_bytes).wrapping_sub((*(DATARMNET7b2c1bbf38)).DATARMNETde6a309f37));
    if ((((((DATARMNET42a992465f) as i32)) != ((((*(DATARMNET7b2c1bbf38)).DATARMNET7c894c2f8f) as i32)))) && ((!(((*(DATARMNET7b2c1bbf38)).DATARMNET8a4e1d5aaa) != 0)))) {
        {
        }
        trace_rmnet_shs_wq_high((((6 as i32)) as u8), (((22 as i32)) as u8), (*(DATARMNET7b2c1bbf38)).hash, (((*(DATARMNET7b2c1bbf38)).DATARMNET7c894c2f8f) as u32), ((DATARMNET42a992465f) as u64), (((3567 as i32)) as u64), ((DATARMNET7b2c1bbf38) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        DATARMNET9914e9761e(DATARMNET7b2c1bbf38, (((&raw mut ((*((((&raw mut (*(DATARMNET3c48cbf7e4)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETab5c1e9ad5)) as *mut list_head));
        DATARMNET0349051465(DATARMNET42a992465f);
        DATARMNET3669e7b703((*(DATARMNET7b2c1bbf38)).DATARMNET7c894c2f8f);
        (*(DATARMNET7b2c1bbf38)).DATARMNET7c894c2f8f = DATARMNET42a992465f;
    } else {
        if ((*(DATARMNET7b2c1bbf38)).DATARMNET8a4e1d5aaa) != 0 {
            DATARMNET0349051465(DATARMNET42a992465f);
            DATARMNETd8a6375e9c(DATARMNET7b2c1bbf38, (((&raw mut ((*((((&raw mut (*(DATARMNET3c48cbf7e4)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNETab5c1e9ad5)) as *mut list_head));
            {
            }
            (*(DATARMNET7b2c1bbf38)).DATARMNET8a4e1d5aaa = (0 as u8);
            (*(DATARMNET7b2c1bbf38)).DATARMNET7c894c2f8f = DATARMNET42a992465f;
        }
    }
    { let __lp = ((&raw mut ((*((((&raw mut (*(DATARMNET3c48cbf7e4)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET7fc41d655d)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(DATARMNETee9f72f13f); *__lp = __nv; __nv };
    { let __lp = ((&raw mut ((*((((&raw mut (*(DATARMNET3c48cbf7e4)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))).rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(byte_diff); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(DATARMNET3c48cbf7e4)).DATARMNET7fc41d655d)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(DATARMNETee9f72f13f); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(DATARMNET3c48cbf7e4)).rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(byte_diff); *__lp = __nv; __nv };
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETdfb8ee742f(mut DATARMNET035f475d5c: u16, mut DATARMNETcfb5dc7296: u16, mut ep: *mut DATARMNET9b44b71ee9) {
    let mut node_p: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    let mut DATARMNET7b2c1bbf38: *mut DATARMNET6c78e47d24 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut bkt: u16 = 0 as u16;
    spin_lock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    {
        { { let __v: u16 = (0 as u16); bkt = __v; __v }; { let __v: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2); node_p = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
            if !(((((node_p) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2)))) && (((((bkt) as u64)) < ((512 as u64)))))) { break '__kf_loop_1; }
            {
                node_p = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNETbfe1afe595))) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first;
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
                    if (!(!(node_p).is_null())) {
                        continue '__kf_loop_2;
                    }
                    if (!(!((*(node_p)).DATARMNET341ea38662).is_null())) {
                        continue '__kf_loop_2;
                    }
                    DATARMNET7b2c1bbf38 = (*(node_p)).DATARMNET341ea38662;
                    if (((((((*(DATARMNET7b2c1bbf38)).DATARMNET6e1a4eaf09) as i32)) == (((DATARMNET035f475d5c) as i32)))) && ((((*(node_p)).dev) == ((*(ep)).ep)))) {
                        trace_rmnet_shs_wq_high((((6 as i32)) as u8), (((23 as i32)) as u8), (*(DATARMNET7b2c1bbf38)).hash, (((*(DATARMNET7b2c1bbf38)).DATARMNET6e1a4eaf09) as u32), ((DATARMNETcfb5dc7296) as u64), (((3567 as i32)) as u64), ((DATARMNET7b2c1bbf38) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        (*((*(node_p)).DATARMNET341ea38662)).DATARMNET6e1a4eaf09 = DATARMNETcfb5dc7296;
                    }
                }
            }
        }
    }
    spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
}

// source line 529
unsafe extern "C" fn DATARMNETc2de347e4d(mut DATARMNETa3f89581b5: u32, mut DATARMNET7b2c1bbf38: *mut DATARMNET6c78e47d24) {
    if ((((DATARMNETa3f89581b5) >= ((((8 as i32)) as u32)))) || (((DATARMNET7b2c1bbf38) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24))))) {
        return;
    }
    { let __lp = ((((((&raw mut (*(DATARMNET7b2c1bbf38)).DATARMNET61e1ee0e95)) as *mut u64)).wrapping_offset((DATARMNETa3f89581b5) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u64)); *__lp = __nv; __nv };
}

// source line 533
unsafe extern "C" fn DATARMNET6f56fe7597(mut DATARMNET035f475d5c: u16, mut DATARMNETcfb5dc7296: u16, mut ep: *mut DATARMNET9b44b71ee9, mut DATARMNET4da4612f1e: u32, mut DATARMNETa3f89581b5: u32) -> i32 {
    let mut node_p: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    let mut DATARMNET7b2c1bbf38: *mut DATARMNET6c78e47d24 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut rc: i32 = (0 as i32);
    let mut bkt: u16 = 0 as u16;
    if (!(!(ep).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((12 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    if ((((((DATARMNET035f475d5c) as i32)) >= ((8 as i32)))) || (((((DATARMNETcfb5dc7296) as i32)) >= ((8 as i32))))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((17 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    spin_lock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    {
        { { let __v: u16 = (0 as u16); bkt = __v; __v }; { let __v: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2); node_p = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
            if !(((((node_p) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2)))) && (((((bkt) as u64)) < ((512 as u64)))))) { break '__kf_loop_1; }
            {
                node_p = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNETbfe1afe595))) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first;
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
                    if (!(!(node_p).is_null())) {
                        continue '__kf_loop_2;
                    }
                    if (!(!((*(node_p)).DATARMNET341ea38662).is_null())) {
                        continue '__kf_loop_2;
                    }
                    DATARMNET7b2c1bbf38 = (*(node_p)).DATARMNET341ea38662;
                    if ((DATARMNET4da4612f1e) != ((0 as u32))) {
                        if (((*(DATARMNET7b2c1bbf38)).hash) != (DATARMNET4da4612f1e)) {
                            continue '__kf_loop_2;
                        }
                    }
                    {
                    }
                    if (((((((*(DATARMNET7b2c1bbf38)).DATARMNET6e1a4eaf09) as i32)) == (((DATARMNET035f475d5c) as i32)))) && ((((*(node_p)).dev) == ((*(ep)).ep)))) {
                        trace_rmnet_shs_wq_high((((6 as i32)) as u8), (((23 as i32)) as u8), (*(DATARMNET7b2c1bbf38)).hash, (((*(DATARMNET7b2c1bbf38)).DATARMNET6e1a4eaf09) as u32), ((DATARMNETcfb5dc7296) as u64), (((3567 as i32)) as u64), ((DATARMNET7b2c1bbf38) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        (*((*(node_p)).DATARMNET341ea38662)).DATARMNET6e1a4eaf09 = DATARMNETcfb5dc7296;
                        DATARMNETc2de347e4d(DATARMNETa3f89581b5, DATARMNET7b2c1bbf38);
                        if (DATARMNET4da4612f1e) != 0 {
                            {
                            }
                            rc = (1 as i32);
                            break '__kf_loop_2;
                        }
                        {
                        }
                        { let __old = rc; let __nv = (__old | ((1 as i32))); rc = __nv; __nv };
                    }
                }
            }
        }
    }
    spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    return rc;
}

// source line 563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETd406e89a85(mut DATARMNETfaedbb66a9: u32) -> u64 {
    let mut DATARMNET42a992465f: i32 = 0 as i32;
    let mut DATARMNET5a8059a7ce: u64 = (0 as u64);
    let mut DATARMNET7bea4a06a6: *mut DATARMNETc8fdbf9c85 = (((&raw mut (DATARMNET6cdd58e74c))) as *mut DATARMNETc8fdbf9c85);
    {
        DATARMNET42a992465f = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET42a992465f; let __nv = (__old).wrapping_add(1); DATARMNET42a992465f = __nv; __old }; }
            if !(((DATARMNET42a992465f) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((((((((1 as i32)) << ((DATARMNET42a992465f) as u32))) as u32)) & (DATARMNETfaedbb66a9))) != 0) && (((((*((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET324c1a8f98) > (DATARMNET5a8059a7ce)))) {
                DATARMNET5a8059a7ce = ((*((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))).DATARMNET324c1a8f98;
            }
        }
    }
    return DATARMNET5a8059a7ce;
}

// source line 571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET362c14e98b(mut DATARMNETfaedbb66a9: u16) -> i32 {
    let mut DATARMNET7bea4a06a6: *mut DATARMNETc8fdbf9c85 = (((&raw mut (DATARMNET6cdd58e74c))) as *mut DATARMNETc8fdbf9c85);
    let mut DATARMNET65385af8a0: *mut DATARMNET228056d4b7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET228056d4b7);
    let mut DATARMNET609049f7b7: u64 = (!((0 as u64)));
    let mut DATARMNET84d36cfd28: u32 = (!((0 as u32)));
    let mut DATARMNETbd864aa442: i32 = ((1 as i32)).wrapping_neg();
    let mut DATARMNETd415a9f9bd: i32 = ((1 as i32)).wrapping_neg();
    let mut DATARMNETb6773d2790: i32 = ((1 as i32)).wrapping_neg();
    let mut DATARMNET42a992465f: i32 = (0 as i32);
    let mut DATARMNETdebcca6b26: u16 = 0 as u16;
    {
        DATARMNET42a992465f = (7 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET42a992465f; let __nv = (__old).wrapping_sub(1); DATARMNET42a992465f = __nv; __old }; }
            if !(((DATARMNET42a992465f) >= ((0 as i32)))) { break '__kf_loop_1; }
            DATARMNETdebcca6b26 = ((((((((((((1 as i32)) << ((DATARMNET42a992465f) as u32))) & (((DATARMNETfaedbb66a9) as i32)))) != 0) && ((((cpu_active(((DATARMNET42a992465f) as u32))) as i32)) != 0))) && ((!((DATARMNET882958a556(DATARMNET42a992465f)) != 0))))) as u16);
            if (!((DATARMNETdebcca6b26) != 0)) {
                continue '__kf_loop_1;
            }
            DATARMNET65385af8a0 = (((((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))) as *mut DATARMNET228056d4b7);
            trace_rmnet_shs_wq_low((((7 as i32)) as u8), (((29 as i32)) as u8), ((DATARMNET42a992465f) as u32), (((*(DATARMNET65385af8a0)).DATARMNET324c1a8f98) as u32), DATARMNET609049f7b7, (0 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (((*(DATARMNET65385af8a0)).flows) == ((0 as i32))) {
                DATARMNETb6773d2790 = DATARMNET42a992465f;
                break '__kf_loop_1;
            }
            if (((((*(DATARMNET65385af8a0)).DATARMNET324c1a8f98) == ((0 as u64)))) && ((((((*(DATARMNET65385af8a0)).flows) as u32)) < (DATARMNET84d36cfd28)))) {
                DATARMNET84d36cfd28 = (((*(DATARMNET65385af8a0)).flows) as u32);
                DATARMNETd415a9f9bd = DATARMNET42a992465f;
            }
            if (((*(DATARMNET65385af8a0)).DATARMNET324c1a8f98) <= (DATARMNET609049f7b7)) {
                DATARMNET609049f7b7 = (*(DATARMNET65385af8a0)).DATARMNET324c1a8f98;
                DATARMNETbd864aa442 = DATARMNET42a992465f;
            }
        }
    }
    if ((DATARMNETb6773d2790) >= ((0 as i32))) {
        DATARMNETbd864aa442 = DATARMNETb6773d2790;
    } else {
        if ((DATARMNETd415a9f9bd) >= ((0 as i32))) {
            DATARMNETbd864aa442 = DATARMNETd415a9f9bd;
        }
    }
    return DATARMNETbd864aa442;
}

// source line 595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET3c1fc10379(mut DATARMNET7c894c2f8f: u16, mut ep: *mut DATARMNET9b44b71ee9) -> u16 {
    let mut DATARMNET7bea4a06a6: *mut DATARMNETc8fdbf9c85 = (((&raw mut (DATARMNET6cdd58e74c))) as *mut DATARMNETc8fdbf9c85);
    let mut DATARMNET373ff1422a: *mut DATARMNET228056d4b7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET228056d4b7);
    let mut DATARMNETd8755a1440: *mut DATARMNET228056d4b7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET228056d4b7);
    let mut DATARMNETf115ef7639: u64 = 0 as u64;
    let mut DATARMNET64bef917cb: u64 = 0 as u64;
    let mut DATARMNET85bfb4b2ca: u64 = 0 as u64;
    let mut DATARMNET264b01f4d5: u64 = 0 as u64;
    let mut DATARMNET53ce143c7e: u64 = (0 as u64);
    let mut DATARMNETd668725d64: u16 = DATARMNET7c894c2f8f;
    let mut DATARMNET42a992465f: u16 = 0 as u16;
    let mut DATARMNETca535905d7: u8 = 0 as u8;
    let mut DATARMNETa7176e3ad8: u32 = (0 as u32);
    if (!(!(ep).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((12 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return DATARMNETd668725d64;
    }
    DATARMNETd8755a1440 = (((((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET7c894c2f8f) as isize))) as *mut DATARMNET228056d4b7);
    DATARMNET85bfb4b2ca = (*(DATARMNETd8755a1440)).DATARMNET324c1a8f98;
    DATARMNET264b01f4d5 = (*((((&raw mut (DATARMNET713717107f))) as *mut u64)).wrapping_offset((DATARMNET7c894c2f8f) as isize));
    DATARMNET53ce143c7e = (*((((&raw mut (DATARMNET4793ed48af))) as *mut u64)).wrapping_offset((DATARMNET7c894c2f8f) as isize));
    if (((!(((((((DATARMNETecc0627c70).map_mask) as i32)) & ((((DATARMNETecc0627c70).DATARMNETf510b48c29) as i32)))) != 0))) || ((((!((DATARMNET362b15f941(DATARMNET7c894c2f8f)) != 0))) && (((DATARMNET85bfb4b2ca) > (DATARMNET53ce143c7e)))))) {
        return DATARMNETd668725d64;
    }
    if (((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNET7c894c2f8f) as isize))).DATARMNET1e1f197118) != 0 {
        return DATARMNET7c894c2f8f;
    }
    {
        DATARMNET42a992465f = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET42a992465f; let __nv = (__old).wrapping_add(1); DATARMNET42a992465f = __nv; __old }; }
            if !(((((DATARMNET42a992465f) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            DATARMNETca535905d7 = (((((((((((1 as i32)) << ((((DATARMNET42a992465f) as i32)) as u32))) & ((((((*(ep)).DATARMNET9fb369ce5f) as i32)) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))))) as u32)) & ((!(DATARMNETf55430ea0a))))) as u8);
            if ((((((((DATARMNET42a992465f) as i32)) == (((DATARMNET7c894c2f8f) as i32)))) || ((!((DATARMNETca535905d7) != 0))))) || ((!(cpu_active(((DATARMNET42a992465f) as u32)))))) {
                continue '__kf_loop_1;
            }
            DATARMNET264b01f4d5 = (*((((&raw mut (DATARMNET713717107f))) as *mut u64)).wrapping_offset((DATARMNET42a992465f) as isize));
            DATARMNET53ce143c7e = (*((((&raw mut (DATARMNET4793ed48af))) as *mut u64)).wrapping_offset((DATARMNET42a992465f) as isize));
            DATARMNET373ff1422a = (((((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))) as *mut DATARMNET228056d4b7);
            DATARMNETf115ef7639 = (*(DATARMNET373ff1422a)).DATARMNET324c1a8f98;
            DATARMNET64bef917cb = ((DATARMNETf115ef7639).wrapping_add(DATARMNET85bfb4b2ca));
            trace_rmnet_shs_wq_low((((7 as i32)) as u8), (((37 as i32)) as u8), ((DATARMNET7c894c2f8f) as u32), ((DATARMNET42a992465f) as u32), DATARMNET64bef917cb, DATARMNETf115ef7639, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if ((((((DATARMNET64bef917cb) > (DATARMNET53ce143c7e))) && (((DATARMNET64bef917cb) < (DATARMNET264b01f4d5))))) && (((DATARMNETf115ef7639) <= (((DATARMNETa7176e3ad8) as u64))))) {
                DATARMNETd668725d64 = DATARMNET42a992465f;
                DATARMNETa7176e3ad8 = ((DATARMNETf115ef7639) as u32);
            }
        }
    }
    trace_rmnet_shs_wq_high((((7 as i32)) as u8), (((37 as i32)) as u8), ((DATARMNET7c894c2f8f) as u32), ((DATARMNETd668725d64) as u32), DATARMNET85bfb4b2ca, ((*((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNETd668725d64) as isize))).DATARMNET324c1a8f98, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return DATARMNETd668725d64;
}

// source line 629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET466244e5d6(mut DATARMNETc790ff30fc: u16) {
    let mut ep: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    let mut DATARMNETcfb5dc7296: u16 = 0 as u16;
    {
        ep = { {
}
((((((((*((((&raw mut (DATARMNET30a3e83974))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET9b44b71ee9 = { {
}
(((((((((*(ep)).DATARMNET0763436b8d).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) }; ep = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET30a3e83974))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((*(ep)).DATARMNET4a4e6f66b5) != 0)) {
                continue '__kf_loop_1;
            }
            DATARMNETcfb5dc7296 = DATARMNET3c1fc10379(DATARMNETc790ff30fc, ep);
            if ((((DATARMNETcfb5dc7296) as i32)) != (((DATARMNETc790ff30fc) as i32))) {
                DATARMNETdfb8ee742f(DATARMNETc790ff30fc, DATARMNETcfb5dc7296, ep);
            }
        }
    }
}

// source line 634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET769bbe36c6(mut DATARMNET7c894c2f8f: u16, mut DATARMNET208ea67e1d: u16, mut ep: *mut DATARMNET9b44b71ee9) -> i32 {
    let mut DATARMNET553df5e12a: u16 = (0 as u16);
    if (!(!(ep).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((12 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    if ((((((DATARMNET7c894c2f8f) as i32)) >= ((8 as i32)))) || (((((DATARMNET208ea67e1d) as i32)) >= ((8 as i32))))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((17 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    DATARMNET553df5e12a = ((((((((((((((((1 as i32)) << ((((DATARMNET208ea67e1d) as i32)) as u32))) & ((((*(ep)).DATARMNET9fb369ce5f) as i32)))) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))) as u32)) & ((!(DATARMNETf55430ea0a))))) != 0) && ((((cpu_active(((DATARMNET208ea67e1d) as u32))) as i32)) != 0))) as u16);
    {
    }
    if (!((DATARMNET553df5e12a) != 0)) {
        { let __lp = ((((((&raw mut (DATARMNET930a441406))) as *mut u64)).wrapping_offset(((2 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    if ((((((DATARMNET7c894c2f8f) as i32)) == (((DATARMNET208ea67e1d) as i32)))) || ((!(cpu_active(((DATARMNET208ea67e1d) as u32)))))) {
        { let __lp = ((((((&raw mut (DATARMNET930a441406))) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    return (1 as i32);
}

// source line 651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET5f72606f6f(mut DATARMNETc790ff30fc: u16, mut DATARMNET208ea67e1d: u16, mut DATARMNET4da4612f1e: u32, mut DATARMNETa3f89581b5: u32) -> i32 {
    let mut ep: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    if ((((((DATARMNETc790ff30fc) as i32)) >= ((8 as i32)))) || (((((DATARMNET208ea67e1d) as i32)) >= ((8 as i32))))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((17 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    spin_lock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
    {
        ep = { {
}
((((((((*((((&raw mut (DATARMNET30a3e83974))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET9b44b71ee9 = { {
}
(((((((((*(ep)).DATARMNET0763436b8d).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) }; ep = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET30a3e83974))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((*(ep)).DATARMNET4a4e6f66b5) != 0)) {
                continue '__kf_loop_1;
            }
            if (!((DATARMNET769bbe36c6(DATARMNETc790ff30fc, DATARMNET208ea67e1d, ep)) != 0)) {
                {
                }
                continue '__kf_loop_1;
            }
            if (DATARMNET6f56fe7597(DATARMNETc790ff30fc, DATARMNET208ea67e1d, ep, DATARMNET4da4612f1e, DATARMNETa3f89581b5)) != 0 {
                {
                }
                spin_unlock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
                return (1 as i32);
            }
        }
    }
    spin_unlock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
    return (0 as i32);
}

// source line 668
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf85599b9d8(mut DATARMNET8c11bd9466: u32, mut DATARMNET87636d0152: u8) -> i32 {
    let mut node_p: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    let mut DATARMNET7b2c1bbf38: *mut DATARMNET6c78e47d24 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    let mut bkt: u16 = 0 as u16;
    spin_lock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    {
        { { let __v: u16 = (0 as u16); bkt = __v; __v }; { let __v: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2); node_p = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
            if !(((((node_p) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2)))) && (((((bkt) as u64)) < ((512 as u64)))))) { break '__kf_loop_1; }
            {
                node_p = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (DATARMNETbfe1afe595))) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((128 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET63d7680df2) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET63d7680df2 = { let mut ____ptr: *mut hlist_node = ((*(node_p)).list).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((128 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET63d7680df2) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2) }) }; node_p = __v; __v }; }
                    if !(!(node_p).is_null()) { break '__kf_loop_2; }
                    if (!(!(node_p).is_null())) {
                        continue '__kf_loop_2;
                    }
                    if (!(!((*(node_p)).DATARMNET341ea38662).is_null())) {
                        continue '__kf_loop_2;
                    }
                    DATARMNET7b2c1bbf38 = (*(node_p)).DATARMNET341ea38662;
                    if (((*(DATARMNET7b2c1bbf38)).hash) != (DATARMNET8c11bd9466)) {
                        continue '__kf_loop_2;
                    }
                    {
                    }
                    trace_rmnet_shs_wq_high((((6 as i32)) as u8), (((57 as i32)) as u8), (*(DATARMNET7b2c1bbf38)).hash, ((DATARMNET87636d0152) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((DATARMNET7b2c1bbf38) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    (*((*(node_p)).DATARMNET341ea38662)).DATARMNET87636d0152 = DATARMNET87636d0152;
                    spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
                    return (1 as i32);
                }
            }
        }
    }
    spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    {
    }
    return (0 as i32);
}

// source line 684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET1faf2b953f(mut DATARMNET8c11bd9466: u32, mut ack_thresh: u32) -> i32 {
    {
    }
    if (rmnet_module_hook_perf_set_thresh(DATARMNET8c11bd9466, ack_thresh)) != 0 {
        {
        }
        return (1 as i32);
    }
    {
    }
    return (0 as i32);
}

// source line 691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET5e1aaed12b() {
    let mut DATARMNET7bea4a06a6: *mut DATARMNETc8fdbf9c85 = (((&raw mut (DATARMNET6cdd58e74c))) as *mut DATARMNETc8fdbf9c85);
    let mut DATARMNETf632b170b1: *mut DATARMNET228056d4b7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET228056d4b7);
    let mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    let mut flows: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut DATARMNET42a992465f: u16 = (0 as u16);
    return;
    {
        DATARMNET42a992465f = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET42a992465f; let __nv = (__old).wrapping_add(1); DATARMNET42a992465f = __nv; __old }; }
            if !(((((DATARMNET42a992465f) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            DATARMNETf632b170b1 = (((((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))) as *mut DATARMNET228056d4b7);
            flows = ((*((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))).flows;
            {
            }
            rcu_read_lock();
            {
                { {  }; { let __v: *mut DATARMNET6c78e47d24 = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*((((&raw mut (DATARMNET9825511866))) as *mut list_head))).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) }; DATARMNETd2a694d52a = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET6c78e47d24 = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) }; DATARMNETd2a694d52a = __v; __v }; }
                    if !((((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb)) as *mut list_head)) != ((((&raw mut (DATARMNET9825511866))) as *mut list_head)))) { break '__kf_loop_2; }
                    if (((((*(DATARMNETd2a694d52a)).DATARMNET0dc393a345) as i32)) == ((0 as i32))) {
                        continue '__kf_loop_2;
                    }
                    if !((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5).is_null() {
                        if (((((*(DATARMNETd2a694d52a)).DATARMNET7c894c2f8f) as i32)) == (((DATARMNET42a992465f) as i32))) {
                        }
                    }
                }
            }
            rcu_read_unlock();
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((3 as i32)).wrapping_sub(flows))))) { break '__kf_loop_3; }
                    {
                    }
                }
            }
        }
    }
}

// source line 719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET468586cca6(mut DATARMNETb436c3f30b: *mut list_head) {
    let mut DATARMNET4238158b2a: *mut DATARMNET09a412b1c6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET09a412b1c6);
    return;
    if (!(!(DATARMNETb436c3f30b).is_null())) {
        {
        }
        return;
    }
    {
    }
    {
        DATARMNET4238158b2a = { {
}
((((((((*(DATARMNETb436c3f30b)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET09a412b1c6) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET09a412b1c6 = { {
}
(((((((((*(DATARMNET4238158b2a)).DATARMNETd502c0412a).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET09a412b1c6) }; DATARMNET4238158b2a = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNET4238158b2a)).DATARMNETd502c0412a)) as *mut list_head)) as *const list_head), ((DATARMNETb436c3f30b) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
            }
        }
    }
}

// source line 729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET7792d4f4ad(mut __loc_DATARMNETe46ae760db: *mut list_head, mut DATARMNETb436c3f30b: *mut list_head, mut DATARMNETf0fb155a9c: *mut list_head, mut __loc_DATARMNET3208cd0982: *mut list_head, mut DATARMNETf629816d3d: *mut list_head) {
    if (((((((((!(!(__loc_DATARMNETe46ae760db).is_null()))) || ((!(!(DATARMNETb436c3f30b).is_null()))))) || ((!(!(DATARMNETf0fb155a9c).is_null()))))) || ((!(!(__loc_DATARMNET3208cd0982).is_null()))))) || ((!(!(DATARMNETf629816d3d).is_null())))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    list_sort((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), __loc_DATARMNETe46ae760db, Some(DATARMNET85af86a36d));
    list_sort((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), DATARMNETb436c3f30b, Some(DATARMNETd5c15f1ff3));
    list_sort((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), __loc_DATARMNET3208cd0982, Some(DATARMNET3c489db64a));
    list_sort((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), DATARMNETf629816d3d, Some(DATARMNET4e292977da));
    DATARMNET5157210c44(__loc_DATARMNETe46ae760db);
    DATARMNET0e273eab79(DATARMNETb436c3f30b);
    DATARMNETe15af8eb6d(DATARMNETf0fb155a9c);
    DATARMNET78f3a0ca4f(__loc_DATARMNET3208cd0982);
    DATARMNETa3d6c4072d(DATARMNETf629816d3d);
    DATARMNET78666f33a1();
    DATARMNET5945236cd3((828 as i32));
    trace_rmnet_shs_wq_high((((9 as i32)) as u8), (((56 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET95736008d9() {
    let mut DATARMNET7bea4a06a6: *mut DATARMNETc8fdbf9c85 = (((&raw mut (DATARMNET6cdd58e74c))) as *mut DATARMNETc8fdbf9c85);
    let mut DATARMNET373ff1422a: *mut DATARMNET228056d4b7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET228056d4b7);
    let mut DATARMNETc7c10881f4: u64 = 0 as u64;
    let mut DATARMNET4a7d30059b: u64 = 0 as u64;
    let mut DATARMNETed01f76643: u64 = 0 as u64;
    let mut DATARMNET629c75e1fa: u64 = 0 as u64;
    let mut DATARMNET253a9fc708: u64 = 0 as u64;
    let mut DATARMNET264b01f4d5: u64 = 0 as u64;
    let mut DATARMNET53ce143c7e: u64 = (0 as u64);
    let mut DATARMNET42a992465f: u16 = 0 as u16;
    let mut DATARMNETab4cf0ad84: u16 = 0 as u16;
    let mut DATARMNET0c72af011b: u16 = 0 as u16;
    let mut flows: i32 = 0 as i32;
    {
        DATARMNET42a992465f = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET42a992465f; let __nv = (__old).wrapping_add(1); DATARMNET42a992465f = __nv; __old }; }
            if !(((((DATARMNET42a992465f) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            flows = ((*((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))).flows;
            if ((flows) <= ((0 as i32))) {
                continue '__kf_loop_1;
            }
            DATARMNET373ff1422a = (((((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))) as *mut DATARMNET228056d4b7);
            DATARMNETc7c10881f4 = (*(DATARMNET373ff1422a)).DATARMNET324c1a8f98;
            DATARMNET4a7d30059b = (*(DATARMNET373ff1422a)).DATARMNET27c3925eff;
            DATARMNETed01f76643 = (*(DATARMNET373ff1422a)).DATARMNET253a9fc708;
            DATARMNET264b01f4d5 = (*((((&raw mut (DATARMNET713717107f))) as *mut u64)).wrapping_offset((DATARMNET42a992465f) as isize));
            DATARMNET53ce143c7e = (*((((&raw mut (DATARMNET4793ed48af))) as *mut u64)).wrapping_offset((DATARMNET42a992465f) as isize));
            if (DATARMNET362b15f941(DATARMNET42a992465f)) != 0 {
                DATARMNETab4cf0ad84 = ((DATARMNETcab56af6d5) as u16);
                DATARMNET0c72af011b = (((((((100 as i32)) as u32)).wrapping_sub(DATARMNETcab56af6d5))) as u16);
            } else {
                DATARMNET0c72af011b = ((DATARMNETcab56af6d5) as u16);
                DATARMNETab4cf0ad84 = (((((((100 as i32)) as u32)).wrapping_sub(DATARMNETcab56af6d5))) as u16);
            }
            DATARMNET629c75e1fa = { let __a: u64 = ((DATARMNET4a7d30059b).wrapping_add(DATARMNETed01f76643)); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            DATARMNET253a9fc708 = { let __a: u64 = ((((((DATARMNETab4cf0ad84) as u64)).wrapping_mul(DATARMNETc7c10881f4))).wrapping_add(((((DATARMNET0c72af011b) as u64)).wrapping_mul(DATARMNET629c75e1fa)))); let __b: u64 = ((((((DATARMNETab4cf0ad84) as i32)).wrapping_add(((DATARMNET0c72af011b) as i32)))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            (*(DATARMNET373ff1422a)).DATARMNET253a9fc708 = DATARMNET253a9fc708;
            trace_rmnet_shs_wq_high((((7 as i32)) as u8), (((38 as i32)) as u8), ((DATARMNET42a992465f) as u32), ((DATARMNETc7c10881f4) as u32), DATARMNET4a7d30059b, DATARMNET253a9fc708, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if ((((((((DATARMNET253a9fc708) > (DATARMNET264b01f4d5))) || (((((((((1 as i32)) << ((((DATARMNET42a992465f) as i32)) as u32))) as u32)) & ((((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as u32)) | (DATARMNETf55430ea0a))))) != 0))) || ((!(cpu_active(((DATARMNET42a992465f) as u32))))))) || (((((DATARMNET253a9fc708) < (DATARMNET53ce143c7e))) && (((DATARMNETc7c10881f4) < (DATARMNET53ce143c7e)))))) {
                DATARMNET466244e5d6(DATARMNET42a992465f);
            }
        }
    }
}

// source line 772
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe00453a3e4(mut ep: *mut DATARMNET9b44b71ee9) {
    let mut DATARMNET9025861a27: i32 = 0 as i32;
    let mut DATARMNETef87f9e251: i32 = 0 as i32;
    let mut DATARMNETb773055ecd: u16 = 0 as u16;
    let mut DATARMNETc312f6517d: u16 = 0 as u16;
    let mut DATARMNETc35b40fa7b: u16 = 0 as u16;
    let mut DATARMNETffd83bb362: u8 = (0 as u8);
    let mut DATARMNET24f6ce5dc0: u8 = (0 as u8);
    if (!(!(ep).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((12 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    DATARMNETb773055ecd = (*(ep)).DATARMNET9fb369ce5f;
    DATARMNETc312f6517d = (*(ep)).DATARMNET24a91635db;
    DATARMNETc35b40fa7b = (*(ep)).DATARMNET1a1d89d417;
    memset((((((&raw mut (*(ep)).DATARMNET5af04d0405)) as *mut i32)) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), (32 as u64));
    memset((((((&raw mut (*(ep)).DATARMNET7167e10d99)) as *mut i32)) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), (32 as u64));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            DATARMNET9025861a27 = DATARMNET362c14e98b(((((((((((DATARMNETc312f6517d) as i32)) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))) as u32)) & ((!(DATARMNETf55430ea0a))))) as u16));
            if ((DATARMNET9025861a27) >= ((0 as i32))) {
                (*((((&raw mut (*(ep)).DATARMNET5af04d0405)) as *mut i32)).wrapping_offset((DATARMNETffd83bb362) as isize)) = DATARMNET9025861a27;
                DATARMNETc312f6517d = ((((((DATARMNETc312f6517d) as i32)) & ((!((((1 as i32)) << ((DATARMNET9025861a27) as u32))))))) as u16);
                { let __old = DATARMNETffd83bb362; let __nv = (__old).wrapping_add(1); DATARMNETffd83bb362 = __nv; __old };
            } else {
                break '__kf_loop_1;
            }
        }
        if !(((((DATARMNETc312f6517d) as i32)) != ((0 as i32)))) { break '__kf_loop_1; }
    }
    trace_rmnet_shs_wq_low((((7 as i32)) as u8), (((40 as i32)) as u8), (((*((((&raw mut (*(ep)).DATARMNET5af04d0405)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32), (((*((((&raw mut (*(ep)).DATARMNET5af04d0405)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32), (((*((((&raw mut (*(ep)).DATARMNET5af04d0405)) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) as u64), (((*(ep)).DATARMNETd7a83774f8) as u64), ((ep) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    '__kf_loop_2: loop {
        '__kf_dw_2: {
            DATARMNETef87f9e251 = DATARMNET362c14e98b(((((((((((DATARMNETc35b40fa7b) as i32)) & ((!((((DATARMNETecc0627c70).DATARMNETba3f7a11ef) as i32)))))) as u32)) & ((!(DATARMNETf55430ea0a))))) as u16));
            if ((DATARMNETef87f9e251) >= ((0 as i32))) {
                (*((((&raw mut (*(ep)).DATARMNET7167e10d99)) as *mut i32)).wrapping_offset((DATARMNET24f6ce5dc0) as isize)) = DATARMNETef87f9e251;
                DATARMNETc35b40fa7b = ((((((DATARMNETc35b40fa7b) as i32)) & ((!((((1 as i32)) << ((DATARMNETef87f9e251) as u32))))))) as u16);
                { let __old = DATARMNET24f6ce5dc0; let __nv = (__old).wrapping_add(1); DATARMNET24f6ce5dc0 = __nv; __old };
            } else {
                break '__kf_loop_2;
            }
        }
        if !(((((DATARMNETc35b40fa7b) as i32)) != ((0 as i32)))) { break '__kf_loop_2; }
    }
    (*(ep)).DATARMNETd7a83774f8 = ((DATARMNETffd83bb362) as i32);
    (*(ep)).DATARMNET847276e5af = ((DATARMNET24f6ce5dc0) as i32);
    (*(ep)).DATARMNET6bda8fe27e = (0 as i32);
    (*(ep)).DATARMNET121a654efd = (0 as i32);
    trace_rmnet_shs_wq_low((((7 as i32)) as u8), (((41 as i32)) as u8), (((*((((&raw mut (*(ep)).DATARMNET7167e10d99)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32), (((*((((&raw mut (*(ep)).DATARMNET7167e10d99)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32), (((*((((&raw mut (*(ep)).DATARMNET7167e10d99)) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) as u64), (((*(ep)).DATARMNET847276e5af) as u64), ((ep) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return;
}

// source line 801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET0a6fb12cb2() {
    let mut ep: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    {
        ep = { {
}
((((((((*((((&raw mut (DATARMNET30a3e83974))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET9b44b71ee9 = { {
}
(((((((((*(ep)).DATARMNET0763436b8d).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) }; ep = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET30a3e83974))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((*(ep)).DATARMNET4a4e6f66b5) != 0)) {
                continue '__kf_loop_1;
            }
            DATARMNETe00453a3e4(ep);
        }
    }
}

// source line 804
unsafe extern "C" fn DATARMNET1154e4fac6(mut time: i64, mut DATARMNET64bb8a8f57: atomic64_t) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut flows: u32 = ((atomic_long_read((((((&raw mut (DATARMNETecc0627c70).DATARMNET64bb8a8f57)) as *mut atomic64_t)) as *const atomic64_t))) as u32);
    if ((((time) as u64)) > (DATARMNETa804c0b904)) {
        ret = (1 as i32);
    } else {
        if ((((flows) > ((((140 as i32)) as u32)))) && (((time) > ((((2 as i32)) as i64))))) {
            ret = (1 as i32);
        } else {
            if ((((flows) > ((((70 as i32)) as u32)))) && (((time) > ((((8 as i32)) as i64))))) {
                ret = (1 as i32);
            }
        }
    }
    return ret;
}

// source line 808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET39391a8bc5(mut DATARMNETcd94e0d3c7: u8) {
    let mut node_p: *mut DATARMNET63d7680df2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2);
    let mut DATARMNETf48008e7b6: i64 = 0 as i64;
    let mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    let mut DATARMNET7b34b7b5be: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    rcu_read_lock();
    spin_lock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    {
        { { let __v: *mut list_head = (*((((&raw mut (DATARMNET9825511866))) as *mut list_head))).next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } }; }
            if !((!((list_is_head(((DATARMNET7b34b7b5be) as *const list_head), (((((&raw mut (DATARMNET9825511866))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            DATARMNETd2a694d52a = { {
}
(((((((DATARMNET7b34b7b5be) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) };
            if (((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2))) {
                continue '__kf_loop_1;
            }
            if ((((((DATARMNETecc0627c70).DATARMNET75af9f3c31) as i32)) != 0) && ((!((DATARMNETcd94e0d3c7) != 0)))) {
                continue '__kf_loop_1;
            }
            node_p = (*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5;
            DATARMNETf48008e7b6 = { let __a: i64 = (*(DATARMNETd2a694d52a)).DATARMNET42ceaf5cc2; let __b: i64 = (((1000000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            if (((((DATARMNET1154e4fac6(DATARMNETf48008e7b6, (DATARMNETecc0627c70).DATARMNET64bb8a8f57)) != 0) && (((((((((*(node_p)).DATARMNET85c698ec34) as i32)) != 0) && ((!(rmnet_module_hook_is_set((4 as i32))))))) || ((!(((*(node_p)).DATARMNET85c698ec34) != 0))))))) || ((((DATARMNETcd94e0d3c7) as i32)) != 0)) {
                trace_rmnet_shs_wq_low((((6 as i32)) as u8), (((26 as i32)) as u8), (*(node_p)).hash, ((DATARMNETf48008e7b6) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((node_p) as *mut core::ffi::c_void), ((DATARMNETd2a694d52a) as *mut core::ffi::c_void));
                DATARMNET23c7ddd780(node_p, (((1 as i32)) as u8));
                DATARMNET3669e7b703((*(DATARMNETd2a694d52a)).DATARMNET7c894c2f8f);
                if !(node_p).is_null() {
                    if ((*(node_p)).DATARMNET80eb31d7b8) != 0 {
                        spin_lock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
                        DATARMNETde8ee16f92(node_p);
                        hash_del_rcu((((&raw mut (*(node_p)).list)) as *mut hlist_node));
                        ((*(node_p)).DATARMNET04c88b8191).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                        ((*(node_p)).DATARMNET04c88b8191).prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                        kfree(((node_p) as *const core::ffi::c_void));
                        spin_unlock_bh((((&raw mut (DATARMNETd83ee17944))) as *mut spinlock));
                    } else {
                        DATARMNETde8ee16f92(node_p);
                        hash_del_rcu((((&raw mut (*(node_p)).list)) as *mut hlist_node));
                        ((*(node_p)).DATARMNET04c88b8191).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                        ((*(node_p)).DATARMNET04c88b8191).prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                        kfree(((node_p) as *const core::ffi::c_void));
                    }
                }
                {
                }
                DATARMNETb4a6870b3b(DATARMNETd2a694d52a);
                if (((((((*(DATARMNETd2a694d52a)).DATARMNET0bfc2b2c85) as i32)) == ((0 as i32)))) || ((((DATARMNETcd94e0d3c7) as i32)) != 0)) {
                    DATARMNET2fe780019f(DATARMNETd2a694d52a);
                    ((*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                    ((*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb).prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                    kfree(((DATARMNETd2a694d52a) as *const core::ffi::c_void));
                } else {
                    DATARMNETa6e92c3315(DATARMNETd2a694d52a);
                }
                atomic_long_dec((((&raw mut (DATARMNETecc0627c70).DATARMNET64bb8a8f57)) as *mut atomic64_t));
            }
        }
    }
    spin_unlock_bh((((&raw mut (DATARMNET3764d083f0))) as *mut spinlock));
    rcu_read_unlock();
}

// source line 841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe69c918dc8(mut ep: *mut DATARMNET9b44b71ee9) {
    let mut map: *mut rps_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rps_map);
    let mut len: u8 = (0 as u8);
    if (((!(!(ep).is_null()))) || ((!(!((*(ep)).ep).is_null())))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((12 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    rcu_read_lock();
    if (!(!((*(ep)).ep).is_null())) {
        { {
}
_printk(((b"\x016rmnet_shs invalid state %p\n\0".as_ptr()) as *const u8), (*(ep)).ep) };
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((12 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    map = { let mut __UNIQUE_ID_rcu_1080: *mut rps_map = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*((*((*(ep)).ep))._rx)).rps_map)) as *mut *mut rps_map)) as *const *mut rps_map)) as *const *mut rps_map) };
{
}
__UNIQUE_ID_rcu_1080 };
    (*(ep)).DATARMNET9fb369ce5f = (0 as u16);
    if ((map) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rps_map))) {
        {
            len = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }; }
                if !(((((len) as u32)) < ((*(map)).len))) { break '__kf_loop_1; }
                { let __lp = ((&raw mut (*(ep)).DATARMNET9fb369ce5f)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (*(map)).cpus)) as *mut u16)).wrapping_offset((len) as isize))) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            }
        }
    }
    rcu_read_unlock();
    (*(ep)).DATARMNET24a91635db = (((((((*(ep)).DATARMNET9fb369ce5f) as i32)) & ((15 as i32)))) as u16);
    (*(ep)).DATARMNET1a1d89d417 = (((((((*(ep)).DATARMNET9fb369ce5f) as i32)) & ((240 as i32)))) as u16);
}

// source line 851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETd6ee05f1b4(mut dev: *mut net_device) {
    let mut ep: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    let mut tmp: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    if (!(!(dev).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    spin_lock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
    {
        { { let __v: *mut DATARMNET9b44b71ee9 = { {
}
((((((((*((((&raw mut (DATARMNET30a3e83974))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) }; ep = __v; __v }; { let __v: *mut DATARMNET9b44b71ee9 = { {
}
(((((((((*(ep)).DATARMNET0763436b8d).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut DATARMNET9b44b71ee9 = tmp; ep = __v; __v }; { let __v: *mut DATARMNET9b44b71ee9 = { {
}
(((((((((*(tmp)).DATARMNET0763436b8d).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET30a3e83974))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(ep)).ep) == (dev)) {
                (*(ep)).DATARMNET4a4e6f66b5 = (0 as u8);
                DATARMNETf7d317ed55(ep);
                ((*(ep)).DATARMNET0763436b8d).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                ((*(ep)).DATARMNET0763436b8d).prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                kfree(((ep) as *const core::ffi::c_void));
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
}

// source line 858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET7492293980(mut dev: *mut net_device) {
    let mut ep: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    if (!(!(dev).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    spin_lock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
    ep = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((128u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((128u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET9b44b71ee9);
    if (!(!(ep).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((10 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        spin_unlock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
        return;
    }
    (*(ep)).ep = dev;
    (*(ep)).DATARMNET4a4e6f66b5 = (((1 as i32)) as u8);
    INIT_LIST_HEAD((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head));
    DATARMNETe69c918dc8(ep);
    DATARMNET4095253347(ep);
    spin_unlock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
}

// source line 865
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET039ac6d55d() {
    let mut ep: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    {
        ep = { {
}
((((((((*((((&raw mut (DATARMNET30a3e83974))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET9b44b71ee9 = { {
}
(((((((((*(ep)).DATARMNET0763436b8d).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) }; ep = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET30a3e83974))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((*(ep)).DATARMNET4a4e6f66b5) != 0)) {
                continue '__kf_loop_1;
            }
            DATARMNETe69c918dc8(ep);
            (*(ep)).DATARMNET257fc4b2d4 = (0 as u64);
            (*(ep)).DATARMNET4eb77c78e6 = (0 as u64);
        }
    }
}

// source line 868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETedc898218c() {
    let mut cpu: i32 = 0 as i32;
    let mut DATARMNETc790ff30fc: i32 = 0 as i32;
    let mut DATARMNET421230d879: i32 = 0 as i32;
    let mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !(((cpu) < ((8 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (DATARMNET2d482e7d9f))) as *mut u32)).wrapping_offset((cpu) as isize)) = (0 as u32);
            ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((cpu) as isize))).seg = (0 as u32);
        }
    }
    rcu_read_lock();
    {
        { {  }; { let __v: *mut DATARMNET6c78e47d24 = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*((((&raw mut (DATARMNET9825511866))) as *mut list_head))).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) }; DATARMNETd2a694d52a = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut DATARMNET6c78e47d24 = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) }; DATARMNETd2a694d52a = __v; __v }; }
            if !((((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb)) as *mut list_head)) != ((((&raw mut (DATARMNET9825511866))) as *mut list_head)))) { break '__kf_loop_2; }
            if (((((*(DATARMNETd2a694d52a)).DATARMNET0dc393a345) as i32)) == ((0 as i32))) {
                continue '__kf_loop_2;
            }
            if (((((*(DATARMNETd2a694d52a)).DATARMNET253a9fc708) > ((((100 as i32)) as u64)))) && ((((*(DATARMNETd2a694d52a)).DATARMNET4b4a76b094) > ((((200 as i32)) as u64))))) {
                if (((((*(DATARMNETd2a694d52a)).DATARMNET7c894c2f8f) as i32)) < ((8 as i32))) {
                    DATARMNET421230d879 = (((*(DATARMNETd2a694d52a)).DATARMNET7c894c2f8f) as i32);
                    { let __lp = ((((((&raw mut (DATARMNET2d482e7d9f))) as *mut u32)).wrapping_offset((DATARMNET421230d879) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
            DATARMNETc790ff30fc = (((*(DATARMNETd2a694d52a)).DATARMNET7c894c2f8f) as i32);
            if ((((DATARMNETc790ff30fc) >= ((8 as i32)))) || (((DATARMNETc790ff30fc) < ((0 as i32))))) {
                continue '__kf_loop_2;
            }
            if (((((*(DATARMNETd2a694d52a)).DATARMNET87636d0152) as i32)) > ((0 as i32))) {
                { let __lp = ((&raw mut ((*((((&raw mut (DATARMNET0997c5650d))) as *mut DATARMNETe600c5b727)).wrapping_offset((DATARMNETc790ff30fc) as isize))).seg)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    rcu_read_unlock();
}

// source line 883
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETcd6e26f0ad() {
    let mut time: timespec64 = core::mem::zeroed::<timespec64>();
    let mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET6c78e47d24);
    ktime_get_boottime_ts64((((&raw mut (time))) as *mut timespec64));
    DATARMNETb3a4036d6d = (((((time).tv_sec).wrapping_mul((((1000000000 as i32)) as i64)))).wrapping_add((time).tv_nsec));
    DATARMNET039ac6d55d();
    DATARMNETe46c480d71();
    DATARMNETae3b7a67f8();
    DATARMNETdb368d4fbd();
    if ((((DATARMNETd619186789) & ((((127 as i32)) as u32)))) == ((((127 as i32)) as u32))) {
        DATARMNET6f7f8bf494();
    }
    rcu_read_lock();
    {
        { {  }; { let __v: *mut DATARMNET6c78e47d24 = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*((((&raw mut (DATARMNET9825511866))) as *mut list_head))).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) }; DATARMNETd2a694d52a = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET6c78e47d24 = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET6c78e47d24) }; DATARMNETd2a694d52a = __v; __v }; }
            if !((((((&raw mut (*(DATARMNETd2a694d52a)).DATARMNET6de26f0feb)) as *mut list_head)) != ((((&raw mut (DATARMNET9825511866))) as *mut list_head)))) { break '__kf_loop_1; }
            if (((((*(DATARMNETd2a694d52a)).DATARMNET0dc393a345) as i32)) == ((0 as i32))) {
                continue '__kf_loop_1;
            }
            if !((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5).is_null() {
                DATARMNET9a7769cf21(DATARMNETd2a694d52a);
                DATARMNET5b2ed86112(DATARMNETd2a694d52a);
                if (DATARMNETc252c204a8) != 0 {
                    if ((*((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5)).DATARMNET80eb31d7b8) != 0 {
                        DATARMNET312b06829d(DATARMNETd2a694d52a, (((&raw mut (DATARMNET922b4752e2))) as *mut list_head));
                    } else {
                        DATARMNET6f4b0915d3(DATARMNETd2a694d52a, (((&raw mut (DATARMNET3208cd0982))) as *mut list_head));
                    }
                    if ((((((((DATARMNETecc0627c70).DATARMNET85a9848b29) as i32)) & ((4 as i32)))) != 0) || ((!((DATARMNET362b15f941((*(DATARMNETd2a694d52a)).DATARMNET7c894c2f8f)) != 0)))) {
                        DATARMNET24e4475345(DATARMNETd2a694d52a, (((&raw mut (DATARMNET6c23f11e81))) as *mut list_head));
                    }
                    if (((((*(DATARMNETd2a694d52a)).DATARMNET1e9d25d9ff) as i32)) == ((6 as i32))) {
                        DATARMNET28a80d526e(DATARMNETd2a694d52a, (((&raw mut (DATARMNETf91b305f4e))) as *mut list_head));
                    }
                } else {
                    (*((*((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5)).DATARMNET341ea38662)).DATARMNET87636d0152 = (0 as u8);
                }
            }
        }
    }
    rcu_read_unlock();
    DATARMNET617b443145();
    DATARMNET0ce3f33785();
    DATARMNET8b2fb5dc3c();
    if (DATARMNETc252c204a8) != 0 {
        {
        }
        DATARMNET7792d4f4ad((((&raw mut (DATARMNETe46ae760db))) as *mut list_head), (((&raw mut (DATARMNET6c23f11e81))) as *mut list_head), (((&raw mut (DATARMNETf91b305f4e))) as *mut list_head), (((&raw mut (DATARMNET3208cd0982))) as *mut list_head), (((&raw mut (DATARMNET922b4752e2))) as *mut list_head));
        DATARMNETa1b141715b((((&raw mut (DATARMNET6c23f11e81))) as *mut list_head));
        DATARMNET3af54cd726((((&raw mut (DATARMNETf91b305f4e))) as *mut list_head));
        DATARMNETb177316a15((((&raw mut (DATARMNETe46ae760db))) as *mut list_head));
        DATARMNETcc489fbbad((((&raw mut (DATARMNET3208cd0982))) as *mut list_head));
        DATARMNETf7730d41c1((((&raw mut (DATARMNET922b4752e2))) as *mut list_head));
    } else {
        {
        }
        DATARMNET95736008d9();
    }
    DATARMNET0a6fb12cb2();
    DATARMNETedc898218c();
}

// source line 914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETb4b5fc9686(mut DATARMNET33110a3ff5: *mut work_struct) {
    let mut DATARMNET28085cfd14: u64 = 0 as u64;
    trace_rmnet_shs_wq_high((((1 as i32)) as u8), (((46 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    { let __old = DATARMNETd619186789; let __nv = (__old).wrapping_add(1); DATARMNETd619186789 = __nv; __old };
    spin_lock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
    DATARMNETcd6e26f0ad();
    spin_unlock_bh((((&raw mut (DATARMNETec2a4f5211))) as *mut spinlock));
    DATARMNET39391a8bc5((0 as u8));
    DATARMNET5e1aaed12b();
    DATARMNET28085cfd14 = msecs_to_jiffies(DATARMNET1fc3ad67fd);
    queue_delayed_work(DATARMNETf141197982, (((&raw mut (*(DATARMNET9dc7755be5)).DATARMNET1150269da2)) as *mut delayed_work), DATARMNET28085cfd14);
    trace_rmnet_shs_wq_high((((1 as i32)) as u8), (((47 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 924
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET5fb4151598() {
    let mut ep: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    let mut DATARMNET7b34b7b5be: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    {
        { { let __v: *mut list_head = (*((((&raw mut (DATARMNET30a3e83974))) as *mut list_head))).next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } }; }
            if !((!((list_is_head(((DATARMNET7b34b7b5be) as *const list_head), (((((&raw mut (DATARMNET30a3e83974))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            ep = { {
}
(((((((DATARMNET7b34b7b5be) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) };
            trace_rmnet_shs_wq_high((((3 as i32)) as u8), (((3 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), ((ep) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            DATARMNETf7d317ed55(ep);
            ((*(ep)).DATARMNET0763436b8d).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            ((*(ep)).DATARMNET0763436b8d).prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            kfree(((ep) as *const core::ffi::c_void));
        }
    }
}

// source line 931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf7dcab9a9e() {
    if (((!(!(DATARMNETf141197982).is_null()))) || ((!(!(DATARMNET9dc7755be5).is_null())))) {
        return;
    }
    DATARMNET28d33bd09f();
    DATARMNET5945236cd3((42 as i32));
    trace_rmnet_shs_wq_high((((2 as i32)) as u8), (((51 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    DATARMNET4063c95208();
    cancel_delayed_work_sync((((&raw mut (*(DATARMNET9dc7755be5)).DATARMNET1150269da2)) as *mut delayed_work));
    drain_workqueue(DATARMNETf141197982);
    destroy_workqueue(DATARMNETf141197982);
    kfree(((DATARMNET9dc7755be5) as *const core::ffi::c_void));
    DATARMNET9dc7755be5 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa144e2bd00);
    DATARMNETf141197982 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    DATARMNET39391a8bc5((((1 as i32)) as u8));
    DATARMNET5fb4151598();
    trace_rmnet_shs_wq_high((((2 as i32)) as u8), (((52 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETd3d1d13f44() {
    let mut DATARMNET42a992465f: u8 = 0 as u8;
    let mut DATARMNET7bea4a06a6: *mut DATARMNET228056d4b7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET228056d4b7);
    {
        DATARMNET42a992465f = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNET42a992465f; let __nv = (__old).wrapping_add(1); DATARMNET42a992465f = __nv; __old }; }
            if !(((((DATARMNET42a992465f) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            trace_rmnet_shs_wq_high((((5 as i32)) as u8), (((15 as i32)) as u8), ((DATARMNET42a992465f) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            DATARMNET7bea4a06a6 = (((((((&raw mut (DATARMNET6cdd58e74c).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((DATARMNET42a992465f) as isize))) as *mut DATARMNET228056d4b7);
            INIT_LIST_HEAD((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNETab5c1e9ad5)) as *mut list_head));
            (*(DATARMNET7bea4a06a6)).DATARMNET42a992465f = ((DATARMNET42a992465f) as u16);
        }
    }
}

// source line 950
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET4063c95208() {
    let mut cpu: i32 = 0 as i32;
    let mut msg: DATARMNET177911299b = core::mem::zeroed::<DATARMNET177911299b>();
    { let __old = DATARMNETaf95716235; let __nv = (__old).wrapping_add(1); DATARMNETaf95716235 = __nv; __old };
    if ((!(DATARMNETf141197982).is_null()) && (!(DATARMNET9dc7755be5).is_null())) {
        cancel_delayed_work_sync((((&raw mut (*(DATARMNET9dc7755be5)).DATARMNET1150269da2)) as *mut delayed_work));
    }
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !(((cpu) < ((8 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (DATARMNET2d482e7d9f))) as *mut u32)).wrapping_offset((cpu) as isize)) = (0 as u32);
        }
    }
    rcu_read_lock();
    if (((((((DATARMNETecc0627c70).DATARMNET7d667e828e) as i32)) != ((1 as i32)))) && (((((((2 as i32)) as u32)) & ((!(DATARMNETf55430ea0a))))) != 0)) {
        (DATARMNETecc0627c70).DATARMNET5c24e1df05 = (((1 as i32)) as u8);
        DATARMNET8f9da46b14();
        { let __lp = ((((((&raw mut (DATARMNETb7ddf3c5dd))) as *mut u64)).wrapping_offset(((11 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    rcu_read_unlock();
    DATARMNET88ef60041c((0 as u8), (((&raw mut (msg))) as *mut DATARMNET177911299b));
    DATARMNETb5d58adbe7((((&raw mut (msg))) as *mut DATARMNET177911299b));
}

// source line 959
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET7b6c061b06() {
    { let __old = DATARMNET7e039054c6; let __nv = (__old).wrapping_add(1); DATARMNET7e039054c6 = __nv; __old };
    if ((!(DATARMNETf141197982).is_null()) && (!(DATARMNET9dc7755be5).is_null())) {
        queue_delayed_work(DATARMNETf141197982, (((&raw mut (*(DATARMNET9dc7755be5)).DATARMNET1150269da2)) as *mut delayed_work), (0 as u64));
    }
}

// source line 962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET3ae0d614d6() {
    if !(DATARMNETf141197982).is_null() {
        return;
    }
    DATARMNETf5f83b943f();
    trace_rmnet_shs_wq_high((0 as u8), (((49 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    DATARMNETf141197982 = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"rmnet_shs_wq\0".as_ptr()) as *const u8), (((2 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"rmnet_shs_wq\0".as_ptr()) as *const u8), (((2 as i32)) as u32), (1 as i32));
}
_res } };
    if (!(!(DATARMNETf141197982).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((7 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    DATARMNET9dc7755be5 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((88u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETa144e2bd00);
    if (!(!(DATARMNET9dc7755be5).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((8 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        DATARMNETf7dcab9a9e();
        return;
    }
    DATARMNETf5b8fce55d((((16 as i32)) as u8), (((1 as i32)) as u8));
    DATARMNETd3d1d13f44();
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(DATARMNET9dc7755be5)).DATARMNET1150269da2)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(DATARMNET9dc7755be5)).DATARMNET1150269da2)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(DATARMNET9dc7755be5)).DATARMNET1150269da2)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(DATARMNET9dc7755be5)).DATARMNET1150269da2)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(DATARMNETb4b5fc9686);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(DATARMNET9dc7755be5)).DATARMNET1150269da2)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    trace_rmnet_shs_wq_high((0 as u8), (((50 as i32)) as u8), (((3567 as i32)) as u32), (((3567 as i32)) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETb709a938b5(mut cpu: u16) -> i32 {
    let mut flows: i32 = ((1 as i32)).wrapping_neg();
    if ((((cpu) as i32)) >= ((8 as i32))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return flows;
    }
    flows = ((*((((&raw mut (DATARMNET6cdd58e74c).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((cpu) as isize))).flows;
    trace_rmnet_shs_wq_low((((7 as i32)) as u8), (((32 as i32)) as u8), ((cpu) as u32), ((flows) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return flows;
}

// source line 979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET392890a12b() -> i32 {
    let mut cpu: u16 = 0 as u16;
    let mut DATARMNET59bd820724: i32 = ((1 as i32)).wrapping_neg();
    let mut DATARMNET847bd62811: i32 = 0 as i32;
    {
        cpu = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !(((((cpu) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            DATARMNET847bd62811 = DATARMNETb709a938b5(cpu);
            if ((DATARMNET847bd62811) > (DATARMNET59bd820724)) {
                DATARMNET59bd820724 = DATARMNET847bd62811;
            }
            trace_rmnet_shs_wq_low((((7 as i32)) as u8), (((33 as i32)) as u8), ((cpu) as u32), ((DATARMNET847bd62811) as u32), ((DATARMNET59bd820724) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    return DATARMNET59bd820724;
}

// source line 986
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETdd3b17f0c3(mut cpu: u16) -> i32 {
    let mut DATARMNET1802cc4803: u32 = (((16 as i32)) as u32);
    let mut DATARMNETb998398361: u32 = (((1 as i32)) as u32);
    let mut DATARMNETaff7dd6611: u16 = (0 as u16);
    let mut DATARMNET2ab4b15bd2: u16 = (((4 as i32)) as u16);
    let mut DATARMNET59bd820724: i32 = ((1 as i32)).wrapping_neg();
    let mut DATARMNET847bd62811: i32 = 0 as i32;
    if ((((cpu) as i32)) > ((8 as i32))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return DATARMNET59bd820724;
    }
    { let __old = DATARMNETb998398361; let __nv = (__old << ((((cpu) as i32)) as u32)); DATARMNETb998398361 = __nv; __nv };
    if ((DATARMNETb998398361) >= (DATARMNET1802cc4803)) {
        DATARMNETaff7dd6611 = (((4 as i32)) as u16);
        DATARMNET2ab4b15bd2 = (((8 as i32)) as u16);
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = DATARMNETaff7dd6611; let __nv = (__old).wrapping_add(1); DATARMNETaff7dd6611 = __nv; __old }; }
            if !(((((DATARMNETaff7dd6611) as i32)) < (((DATARMNET2ab4b15bd2) as i32)))) { break '__kf_loop_1; }
            DATARMNET847bd62811 = DATARMNETb709a938b5(DATARMNETaff7dd6611);
            if ((DATARMNET847bd62811) > (DATARMNET59bd820724)) {
                DATARMNET59bd820724 = DATARMNET847bd62811;
            }
        }
    }
    trace_rmnet_shs_wq_low((((7 as i32)) as u8), (((34 as i32)) as u8), ((DATARMNETaff7dd6611) as u32), ((DATARMNET2ab4b15bd2) as u32), ((cpu) as u64), ((DATARMNET59bd820724) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return DATARMNET59bd820724;
}

// source line 999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET0349051465(mut cpu: u16) {
    if ((((cpu) as i32)) >= ((8 as i32))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((17 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    { let __lp = ((&raw mut ((*((((&raw mut (DATARMNET6cdd58e74c).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((cpu) as isize))).flows)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    trace_rmnet_shs_wq_low((((7 as i32)) as u8), (((30 as i32)) as u8), ((cpu) as u32), ((((*((((&raw mut (DATARMNET6cdd58e74c).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((cpu) as isize))).flows) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1003
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET3669e7b703(mut cpu: u16) {
    if ((((cpu) as i32)) >= ((8 as i32))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((17 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    if ((((*((((&raw mut (DATARMNET6cdd58e74c).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((cpu) as isize))).flows) > ((0 as i32))) {
        { let __lp = ((&raw mut ((*((((&raw mut (DATARMNET6cdd58e74c).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((cpu) as isize))).flows)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    trace_rmnet_shs_wq_low((((7 as i32)) as u8), (((31 as i32)) as u8), ((cpu) as u32), ((((*((((&raw mut (DATARMNET6cdd58e74c).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset((cpu) as isize))).flows) as u32), (((3567 as i32)) as u64), (((3567 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

