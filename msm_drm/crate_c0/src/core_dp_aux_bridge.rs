// ===========================================================================
// LAYER 1: Module Core Logic — dp_aux_bridge
// Source: qcom/opensource/display-drivers/msm/dp/dp_aux_bridge.c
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
    pub static mut dp_aux_bridge_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut du_aux_bridge_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (du_aux_bridge_list))) as *mut list_head);
__init.prev = (((&raw mut (du_aux_bridge_list))) as *mut list_head);
__init } };
}
use __globals::dp_aux_bridge_lock;
use __globals::du_aux_bridge_list;

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_aux_add_bridge(mut bridge: *mut dp_aux_bridge) -> i32 {
    mutex_lock((((&raw mut (dp_aux_bridge_lock))) as *mut mutex));
    list_add_tail((((&raw mut (*(bridge)).head)) as *mut list_head), (((&raw mut (du_aux_bridge_list))) as *mut list_head));
    mutex_unlock((((&raw mut (dp_aux_bridge_lock))) as *mut mutex));
    return (0 as i32);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn of_dp_aux_find_bridge(mut np: *mut device_node) -> *mut dp_aux_bridge {
    let mut bridge: *mut dp_aux_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_bridge);
    mutex_lock((((&raw mut (dp_aux_bridge_lock))) as *mut mutex));
    {
        bridge = { {
}
((((((((*((((&raw mut (du_aux_bridge_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_bridge) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_aux_bridge = { {
}
(((((((((*(bridge)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_aux_bridge) }; bridge = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(bridge)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (du_aux_bridge_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(bridge)).of_node) == (np)) {
                mutex_unlock((((&raw mut (dp_aux_bridge_lock))) as *mut mutex));
                return bridge;
            }
        }
    }
    mutex_unlock((((&raw mut (dp_aux_bridge_lock))) as *mut mutex));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_bridge);
}

