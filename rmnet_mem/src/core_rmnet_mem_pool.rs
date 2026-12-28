// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_mem_pool
// Source: qcom/opensource/datarmnet-ext/mem/rmnet_mem_pool.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 19
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_nl_cmd_update_mode(mut skb: *mut sk_buff, mut info: *mut genl_info) -> i32 {
    let mut mode: u8 = (0 as u8);
    let mut mem_info: rmnet_memzone_req = core::mem::zeroed::<rmnet_memzone_req>();
    let mut na: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    if !((*((*(info)).attrs).wrapping_offset(((1 as i32)) as isize))).is_null() {
        na = (*((*(info)).attrs).wrapping_offset(((1 as i32)) as isize));
        if ((nla_memcpy((((((&raw mut (mem_info))) as *mut rmnet_memzone_req)) as *mut core::ffi::c_void), ((na) as *const nlattr), (((8u64)) as i32))) > ((0 as i32))) {
            {
            }
        }
        {
        }
        rmnet_mem_genl_send_int_to_userspace_no_info((400 as i32), info);
    } else {
        rmnet_mem_genl_send_int_to_userspace_no_info((401 as i32), info);
    }
    return (0 as i32);
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_nl_cmd_update_pool_size(mut skb: *mut sk_buff, mut info: *mut genl_info) -> i32 {
    let mut mem_info: rmnet_pool_update_req = core::mem::zeroed::<rmnet_pool_update_req>();
    let mut na: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: i32 = 0 as i32;
    let mut jiffies: u64 = 0 as u64;
    let mut update_flag: u8 = (0 as u8);
    let mut increase: u8 = (0 as u8);
    { let __lp = ((((((&raw mut (rmnet_mem_stats))) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if !((*((*(info)).attrs).wrapping_offset(((2 as i32)) as isize))).is_null() {
        na = (*((*(info)).attrs).wrapping_offset(((2 as i32)) as isize));
        if ((nla_memcpy((((((&raw mut (mem_info))) as *mut rmnet_pool_update_req)) as *mut core::ffi::c_void), ((na) as *const nlattr), (((20u64)) as i32))) > ((0 as i32))) {
            {
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if ((((((((mem_info).valid_mask) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0) && ((((*((((&raw mut (mem_info).poolsize)) as *mut u32)).wrapping_offset((i) as isize))) > ((0 as u32)))))) && ((((*((((&raw mut (mem_info).poolsize)) as *mut u32)).wrapping_offset((i) as isize))) <= (rmnet_max_static_pool_size)))) {
                    (*((((&raw mut (target_pool_size))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (mem_info).poolsize)) as *mut u32)).wrapping_offset((i) as isize));
                    (*((((&raw mut (max_pool_size))) as *mut i32)).wrapping_offset((i) as isize)) = (((*((((&raw mut (mem_info).poolsize)) as *mut u32)).wrapping_offset((i) as isize))) as i32);
                    update_flag = (((1 as i32)) as u8);
                    if (((!((increase) != 0))) && ((((*((((&raw mut (mem_info).poolsize)) as *mut u32)).wrapping_offset((i) as isize))) > ((((*((((&raw mut (static_pool_size))) as *mut i32)).wrapping_offset((i) as isize))) as u32))))) {
                        increase = (((1 as i32)) as u8);
                    }
                }
            }
        }
        {
        }
        if (((((update_flag) as i32)) != 0) && (!(mem_wq).is_null())) {
            jiffies = msecs_to_jiffies((((3000 as i32)) as u32));
            cancel_delayed_work_sync((((&raw mut (pool_adjust_work))) as *mut delayed_work));
            queue_delayed_work(mem_wq, (((&raw mut (pool_adjust_work))) as *mut delayed_work), (if (((increase) as i32)) != 0 { (0 as u64) } else { jiffies }));
        }
        rmnet_mem_genl_send_int_to_userspace_no_info((400 as i32), info);
    } else {
        rmnet_mem_genl_send_int_to_userspace_no_info((401 as i32), info);
    }
    return (0 as i32);
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_nl_cmd_peak_pool_size(mut skb: *mut sk_buff, mut info: *mut genl_info) -> i32 {
    let mut mem_info: rmnet_pool_update_req = core::mem::zeroed::<rmnet_pool_update_req>();
    let mut na: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: i32 = 0 as i32;
    { let __lp = ((((((&raw mut (rmnet_mem_stats))) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if !((*((*(info)).attrs).wrapping_offset(((2 as i32)) as isize))).is_null() {
        na = (*((*(info)).attrs).wrapping_offset(((2 as i32)) as isize));
        if ((nla_memcpy((((((&raw mut (mem_info))) as *mut rmnet_pool_update_req)) as *mut core::ffi::c_void), ((na) as *const nlattr), (((20u64)) as i32))) > ((0 as i32))) {
            {
            }
        }
        {
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if ((((mem_info).valid_mask) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                    if (((((*((((&raw mut (mem_info).poolsize)) as *mut u32)).wrapping_offset((i) as isize))) > ((0 as u32)))) && ((((*((((&raw mut (mem_info).poolsize)) as *mut u32)).wrapping_offset((i) as isize))) <= (rmnet_max_static_pool_size)))) {
                        (*((((&raw mut (rmnet_mem_pb_ind_max))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (mem_info).poolsize)) as *mut u32)).wrapping_offset((i) as isize));
                    }
                }
            }
        }
        rmnet_mem_genl_send_int_to_userspace_no_info((400 as i32), info);
    } else {
        rmnet_mem_genl_send_int_to_userspace_no_info((401 as i32), info);
    }
    return (0 as i32);
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_mem_nl_cmd_set_lowmem_mode(mut skb: *mut sk_buff, mut info: *mut genl_info) -> i32 {
    let mut lowmem_mode: u32 = 0 as u32;
    if (!(!((*((*(info)).attrs).wrapping_offset(((4 as i32)) as isize))).is_null())) {
        {
        }
        rmnet_mem_genl_send_int_to_userspace_no_info((401 as i32), info);
        return (0 as i32);
    }
    lowmem_mode = nla_get_u32((((*((*(info)).attrs).wrapping_offset(((4 as i32)) as isize))) as *const nlattr));
    if (rmnet_lowmem_target_enabled) != 0 {
        {
        }
        rmnet_mem_genl_send_int_to_userspace_no_info((400 as i32), info);
        return (0 as i32);
    }
    rmnet_lowmem_target_enabled = (if (lowmem_mode) != 0 { (1 as i32) } else { (0 as i32) });
    if (rmnet_lowmem_target_enabled) != 0 {
        rmnet_mem_pool_check_boundary = (((40 as i32)) as u32);
        rmnet_max_static_pool_size = (((1000 as i32)) as u32);
        {
        }
    } else {
        rmnet_max_static_pool_size = (((700 as i32)) as u32);
        {
        }
    }
    rmnet_mem_genl_send_int_to_userspace_no_info((400 as i32), info);
    return (0 as i32);
}

