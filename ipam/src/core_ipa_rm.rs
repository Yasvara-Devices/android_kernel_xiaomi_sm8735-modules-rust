// ===========================================================================
// LAYER 1: Module Core Logic — ipa_rm
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_rm.c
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
    pub static mut resource_name_to_str: [*const u8; 22] = unsafe { { let mut __init: [*const u8; 22] = core::mem::zeroed();
__init[0] = ((b"IPA_RM_RESOURCE_Q6_PROD\0".as_ptr()) as *const u8);
__init[1] = ((b"IPA_RM_RESOURCE_Q6_CONS\0".as_ptr()) as *const u8);
__init[2] = ((b"IPA_RM_RESOURCE_USB_PROD\0".as_ptr()) as *const u8);
__init[3] = ((b"IPA_RM_RESOURCE_USB_CONS\0".as_ptr()) as *const u8);
__init[4] = ((b"IPA_RM_RESOURCE_USB_DPL_DUMMY_PROD\0".as_ptr()) as *const u8);
__init[5] = ((b"IPA_RM_RESOURCE_USB_DPL_CONS\0".as_ptr()) as *const u8);
__init[6] = ((b"IPA_RM_RESOURCE_HSIC_PROD\0".as_ptr()) as *const u8);
__init[7] = ((b"IPA_RM_RESOURCE_HSIC_CONS\0".as_ptr()) as *const u8);
__init[8] = ((b"IPA_RM_RESOURCE_STD_ECM_PROD\0".as_ptr()) as *const u8);
__init[9] = ((b"IPA_RM_RESOURCE_APPS_CONS\0".as_ptr()) as *const u8);
__init[10] = ((b"IPA_RM_RESOURCE_RNDIS_PROD\0".as_ptr()) as *const u8);
__init[11] = ((b"RESERVED_CONS_11\0".as_ptr()) as *const u8);
__init[12] = ((b"IPA_RM_RESOURCE_WWAN_0_PROD\0".as_ptr()) as *const u8);
__init[13] = ((b"RESERVED_CONS_13\0".as_ptr()) as *const u8);
__init[14] = ((b"IPA_RM_RESOURCE_WLAN_PROD\0".as_ptr()) as *const u8);
__init[15] = ((b"IPA_RM_RESOURCE_WLAN_CONS\0".as_ptr()) as *const u8);
__init[16] = ((b"IPA_RM_RESOURCE_ODU_ADAPT_PROD\0".as_ptr()) as *const u8);
__init[17] = ((b"IPA_RM_RESOURCE_ODU_ADAPT_CONS\0".as_ptr()) as *const u8);
__init[18] = ((b"IPA_RM_RESOURCE_MHI_PROD\0".as_ptr()) as *const u8);
__init[19] = ((b"IPA_RM_RESOURCE_MHI_CONS\0".as_ptr()) as *const u8);
__init[20] = ((b"IPA_RM_RESOURCE_ETHERNET_PROD\0".as_ptr()) as *const u8);
__init[21] = ((b"IPA_RM_RESOURCE_ETHERNET_CONS\0".as_ptr()) as *const u8);
__init } };
    pub static mut ipa_rm_ctx: *mut ipa_rm_context_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_context_type);
}
use __globals::resource_name_to_str;
use __globals::ipa_rm_ctx;

// source line 59
unsafe extern "C" fn _ipa_rm_add_dependency(mut resource_name: u32, mut depends_on_name: u32, mut userspace_dep: bool) -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut result: i32 = 0 as i32;
    if core::hint::unlikely((!(!(ipa_rm_ctx).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipa_rm %s:%d IPA RM was not initialized\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency\0".as_ptr()) as *const u8), (67 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d IPA RM was not initialized\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency\0".as_ptr()) as *const u8), (67 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d IPA RM was not initialized\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency\0".as_ptr()) as *const u8), (67 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s -> %s\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency\0".as_ptr()) as *const u8), (72 as i32), ipa_rm_resource_str(resource_name), ipa_rm_resource_str(depends_on_name));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s -> %s\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency\0".as_ptr()) as *const u8), (72 as i32), ipa_rm_resource_str(resource_name), ipa_rm_resource_str(depends_on_name));
            }
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    result = ipa_rm_dep_graph_add_dependency((*(ipa_rm_ctx)).dep_graph, resource_name, depends_on_name, userspace_dep);
    spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency\0".as_ptr()) as *const u8), (80 as i32), result);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency\0".as_ptr()) as *const u8), (80 as i32), result);
            }
        }
    }
    return result;
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_add_dependency_from_ioctl(mut resource_name: u32, mut depends_on_name: u32) -> i32 {
    return _ipa_rm_add_dependency(resource_name, depends_on_name, ((1 as i32)) != 0);
}

// source line 104
unsafe extern "C" fn _ipa_rm_add_dependency_sync(mut resource_name: u32, mut depends_on_name: u32, mut userspsace_dep: bool) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut consumer: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut time: u64 = 0 as u64;
    let mut flags: u64 = 0 as u64;
    if core::hint::unlikely((!(!(ipa_rm_ctx).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipa_rm %s:%d IPA RM was not initialized\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (114 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d IPA RM was not initialized\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (114 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d IPA RM was not initialized\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (114 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s -> %s\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (119 as i32), ipa_rm_resource_str(resource_name), ipa_rm_resource_str(depends_on_name));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s -> %s\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (119 as i32), ipa_rm_resource_str(resource_name), ipa_rm_resource_str(depends_on_name));
            }
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    result = ipa_rm_dep_graph_add_dependency((*(ipa_rm_ctx)).dep_graph, resource_name, depends_on_name, userspsace_dep);
    spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
    if ((result) == (((115 as i32)).wrapping_neg())) {
        ipa_rm_dep_graph_get_resource((*(ipa_rm_ctx)).dep_graph, depends_on_name, (((&raw mut (consumer))) as *mut *mut ipa_rm_resource));
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s waits for GRANT of %s.\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (133 as i32), ipa_rm_resource_str(resource_name), ipa_rm_resource_str(depends_on_name));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s waits for GRANT of %s.\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (133 as i32), ipa_rm_resource_str(resource_name), ipa_rm_resource_str(depends_on_name));
                }
            }
        }
        time = wait_for_completion_timeout((((&raw mut (*(((consumer) as *mut ipa_rm_resource_cons))).request_consumer_in_progress)) as *mut completion), (((1500 as i32)) as u64));
        result = (0 as i32);
        if (!((time) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d TIMEOUT waiting for %s GRANT event.\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (141 as i32), ipa_rm_resource_str(depends_on_name)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d TIMEOUT waiting for %s GRANT event.\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (141 as i32), ipa_rm_resource_str(depends_on_name));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d TIMEOUT waiting for %s GRANT event.\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (141 as i32), ipa_rm_resource_str(depends_on_name));
                    }
                }
            }
            result = ((62 as i32)).wrapping_neg();
        } else {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s waited for %s GRANT %lu time.\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (147 as i32), ipa_rm_resource_str(resource_name), ipa_rm_resource_str(depends_on_name), time);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s waited for %s GRANT %lu time.\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (147 as i32), ipa_rm_resource_str(resource_name), ipa_rm_resource_str(depends_on_name), time);
                    }
                }
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (150 as i32), result);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_add_dependency_sync\0".as_ptr()) as *const u8), (150 as i32), result);
            }
        }
    }
    return result;
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_add_dependency_sync_from_ioctl(mut resource_name: u32, mut depends_on_name: u32) -> i32 {
    return _ipa_rm_add_dependency_sync(resource_name, depends_on_name, ((1 as i32)) != 0);
}

// source line 176
unsafe extern "C" fn _ipa_rm_delete_dependency(mut resource_name: u32, mut depends_on_name: u32, mut userspace_dep: bool) -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut result: i32 = 0 as i32;
    if core::hint::unlikely((!(!(ipa_rm_ctx).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipa_rm %s:%d IPA RM was not initialized\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_delete_dependency\0".as_ptr()) as *const u8), (184 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d IPA RM was not initialized\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_delete_dependency\0".as_ptr()) as *const u8), (184 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d IPA RM was not initialized\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_delete_dependency\0".as_ptr()) as *const u8), (184 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d %s -> %s\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_delete_dependency\0".as_ptr()) as *const u8), (189 as i32), ipa_rm_resource_str(resource_name), ipa_rm_resource_str(depends_on_name));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s -> %s\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_delete_dependency\0".as_ptr()) as *const u8), (189 as i32), ipa_rm_resource_str(resource_name), ipa_rm_resource_str(depends_on_name));
            }
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    result = ipa_rm_dep_graph_delete_dependency((*(ipa_rm_ctx)).dep_graph, resource_name, depends_on_name, userspace_dep);
    spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_delete_dependency\0".as_ptr()) as *const u8), (197 as i32), result);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d EXIT with %d\n\0".as_ptr()) as *const u8), ((b"_ipa_rm_delete_dependency\0".as_ptr()) as *const u8), (197 as i32), result);
            }
        }
    }
    return result;
}

// source line 215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_delete_dependency_from_ioctl(mut resource_name: u32, mut depends_on_name: u32) -> i32 {
    return _ipa_rm_delete_dependency(resource_name, depends_on_name, ((1 as i32)) != 0);
}

// source line 221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn delayed_release_work_func(mut work: *mut work_struct) {
    let mut flags: u64 = 0 as u64;
    let mut resource: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut rwork: *mut ipa_rm_delayed_release_work_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_delayed_release_work_type);
    '__lbl_bail: {
        rwork = { {
}
(((((((to_delayed_work(work)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_rm_delayed_release_work_type) };
        if (!((((((*(rwork)).resource_name) < ((((22 as i32)) as u32)))) && ((((((*(rwork)).resource_name) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d can be called on CONS only\n\0".as_ptr()) as *const u8), ((b"delayed_release_work_func\0".as_ptr()) as *const u8), (231 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d can be called on CONS only\n\0".as_ptr()) as *const u8), ((b"delayed_release_work_func\0".as_ptr()) as *const u8), (231 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d can be called on CONS only\n\0".as_ptr()) as *const u8), ((b"delayed_release_work_func\0".as_ptr()) as *const u8), (231 as i32));
                    }
                }
            }
            kfree(((rwork) as *const core::ffi::c_void));
            return;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if ((ipa_rm_dep_graph_get_resource((*(ipa_rm_ctx)).dep_graph, (*(rwork)).resource_name, (((&raw mut (resource))) as *mut *mut ipa_rm_resource))) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"delayed_release_work_func\0".as_ptr()) as *const u8), (239 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"delayed_release_work_func\0".as_ptr()) as *const u8), (239 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"delayed_release_work_func\0".as_ptr()) as *const u8), (239 as i32));
                    }
                }
            }
            break '__lbl_bail;
        }
        ipa_rm_resource_consumer_release(((resource) as *mut ipa_rm_resource_cons), (*(rwork)).needed_bw, (*(rwork)).dec_usage_count);
    } // label: bail
    spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
    kfree(((rwork) as *const core::ffi::c_void));
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_request_resource_with_timer(mut resource_name: u32) -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut resource: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut release_work: *mut ipa_rm_delayed_release_work_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_delayed_release_work_type);
    let mut result: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_bail: {
        if (!(((((resource_name) < ((((22 as i32)) as u32)))) && (((((resource_name) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d can be called on CONS only\n\0".as_ptr()) as *const u8), ((b"ipa_rm_request_resource_with_timer\0".as_ptr()) as *const u8), (268 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d can be called on CONS only\n\0".as_ptr()) as *const u8), ((b"ipa_rm_request_resource_with_timer\0".as_ptr()) as *const u8), (268 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d can be called on CONS only\n\0".as_ptr()) as *const u8), ((b"ipa_rm_request_resource_with_timer\0".as_ptr()) as *const u8), (268 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if ((ipa_rm_dep_graph_get_resource((*(ipa_rm_ctx)).dep_graph, resource_name, (((&raw mut (resource))) as *mut *mut ipa_rm_resource))) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_request_resource_with_timer\0".as_ptr()) as *const u8), (276 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_request_resource_with_timer\0".as_ptr()) as *const u8), (276 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_request_resource_with_timer\0".as_ptr()) as *const u8), (276 as i32));
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        result = ipa_rm_resource_consumer_request(((resource) as *mut ipa_rm_resource_cons), (0 as u32), ((0 as i32)) != 0, ((1 as i32)) != 0);
        if ((((result) != ((0 as i32)))) && (((result) != (((115 as i32)).wrapping_neg())))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d consumer request returned error %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_request_resource_with_timer\0".as_ptr()) as *const u8), (283 as i32), result) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d consumer request returned error %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_request_resource_with_timer\0".as_ptr()) as *const u8), (283 as i32), result);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d consumer request returned error %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_request_resource_with_timer\0".as_ptr()) as *const u8), (283 as i32), result);
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        release_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_rm_delayed_release_work_type);
        if (!(!(release_work).is_null())) {
            result = ((12 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        (*(release_work)).resource_name = (*(resource)).name;
        (*(release_work)).needed_bw = (0 as u32);
        (*(release_work)).dec_usage_count = ((0 as i32)) != 0;
        {
            {
                {
                    __init_work((((&raw mut (*((((&raw mut (*(release_work)).work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*((((&raw mut (*(release_work)).work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(release_work)).work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*((((&raw mut (*(release_work)).work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(delayed_release_work_func);
                }
            }
            timer_init_key((((&raw mut (*((((&raw mut (*(release_work)).work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
        }
        schedule_delayed_work((((&raw mut (*(release_work)).work)) as *mut delayed_work), msecs_to_jiffies((((1000 as i32)) as u32)));
        result = (0 as i32);
    } // label: bail
    spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
    return result;
    0 as i32
}

// source line 306
unsafe extern "C" fn ipa_rm_wq_handler(mut work: *mut work_struct) {
    let mut flags: u64 = 0 as u64;
    let mut resource: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut ipa_rm_work: *mut ipa_rm_wq_work_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_wq_work_type);
    '__lbl_free_work: {
        ipa_rm_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_rm_wq_work_type) };
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s cmd=%d event=%d notify_registered_only=%d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_handler\0".as_ptr()) as *const u8), (318 as i32), ipa_rm_resource_str((*(ipa_rm_work)).resource_name), (*(ipa_rm_work)).wq_cmd, (*(ipa_rm_work)).event, (((*(ipa_rm_work)).notify_registered_only) as i32));
                }
            }
        }
        match (((*(ipa_rm_work)).wq_cmd) as i128) {
            0 => '__kf_sw_1: {
                if (!((((((*(ipa_rm_work)).resource_name) < ((((22 as i32)) as u32)))) && ((((((*(ipa_rm_work)).resource_name) & ((((1 as i32)) as u32)))) == ((0 as u32))))))) {
                    {
                        { {
}
_printk(((b"\x013ipa_rm %s:%d resource is not PROD\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_handler\0".as_ptr()) as *const u8), (322 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d resource is not PROD\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_handler\0".as_ptr()) as *const u8), (322 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d resource is not PROD\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_handler\0".as_ptr()) as *const u8), (322 as i32));
                            }
                        }
                    }
                    break '__lbl_free_work;
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                if ((ipa_rm_dep_graph_get_resource((*(ipa_rm_ctx)).dep_graph, (*(ipa_rm_work)).resource_name, (((&raw mut (resource))) as *mut *mut ipa_rm_resource))) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_handler\0".as_ptr()) as *const u8), (329 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_handler\0".as_ptr()) as *const u8), (329 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_handler\0".as_ptr()) as *const u8), (329 as i32));
                            }
                        }
                    }
                    spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
                    break '__lbl_free_work;
                }
                ipa_rm_resource_producer_notify_clients(((resource) as *mut ipa_rm_resource_prod), (*(ipa_rm_work)).event, (*(ipa_rm_work)).notify_registered_only);
                spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                if ((ipa_rm_dep_graph_get_resource((*(ipa_rm_ctx)).dep_graph, (*(ipa_rm_work)).resource_name, (((&raw mut (resource))) as *mut *mut ipa_rm_resource))) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_handler\0".as_ptr()) as *const u8), (346 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_handler\0".as_ptr()) as *const u8), (346 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_handler\0".as_ptr()) as *const u8), (346 as i32));
                            }
                        }
                    }
                    spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
                    break '__lbl_free_work;
                }
                ipa_rm_resource_consumer_handle_cb(((resource) as *mut ipa_rm_resource_cons), (*(ipa_rm_work)).event);
                spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: free_work
    kfree(((((work) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
}

// source line 363
unsafe extern "C" fn ipa_rm_wq_resume_handler(mut work: *mut work_struct) {
    let mut flags: u64 = 0 as u64;
    let mut resource: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut ipa_rm_work: *mut ipa_rm_wq_suspend_resume_work_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_wq_suspend_resume_work_type);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_bail: {
        ipa_rm_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_rm_wq_suspend_resume_work_type) };
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d resume work handler: %s\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_resume_handler\0".as_ptr()) as *const u8), (372 as i32), ipa_rm_resource_str((*(ipa_rm_work)).resource_name));
                }
            }
        }
        if (!((((((*(ipa_rm_work)).resource_name) < ((((22 as i32)) as u32)))) && ((((((*(ipa_rm_work)).resource_name) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d resource is not CONS\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_resume_handler\0".as_ptr()) as *const u8), (375 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d resource is not CONS\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_resume_handler\0".as_ptr()) as *const u8), (375 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d resource is not CONS\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_resume_handler\0".as_ptr()) as *const u8), (375 as i32));
                    }
                }
            }
            return;
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_rm.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_rm.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_rm.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (379 as i32);
            (log_info).r#type = (((2 as i32)) as u32);
            (log_info).id_string = ipa_rm_resource_str((*(ipa_rm_work)).resource_name);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if ((ipa_rm_dep_graph_get_resource((*(ipa_rm_ctx)).dep_graph, (*(ipa_rm_work)).resource_name, (((&raw mut (resource))) as *mut *mut ipa_rm_resource))) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_resume_handler\0".as_ptr()) as *const u8), (384 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_resume_handler\0".as_ptr()) as *const u8), (384 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_resume_handler\0".as_ptr()) as *const u8), (384 as i32));
                    }
                }
            }
            spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
            {
                (log_info__1).file = (if !(strrchr(((b"ipa/ipa_rm.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_rm.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_rm.c\0".as_ptr()) as *mut u8) });
                (log_info__1).line = (387 as i32);
                (log_info__1).r#type = (((2 as i32)) as u32);
                (log_info__1).id_string = ipa_rm_resource_str((*(ipa_rm_work)).resource_name);
                ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
            }
            break '__lbl_bail;
        }
        ipa_rm_resource_consumer_request_work(((resource) as *mut ipa_rm_resource_cons), (*(ipa_rm_work)).prev_state, (*(ipa_rm_work)).needed_bw, ((1 as i32)) != 0, (*(ipa_rm_work)).inc_usage_count);
        spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
    } // label: bail
    kfree(((ipa_rm_work) as *const core::ffi::c_void));
}

// source line 400
unsafe extern "C" fn ipa_rm_wq_suspend_handler(mut work: *mut work_struct) {
    let mut flags: u64 = 0 as u64;
    let mut resource: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut ipa_rm_work: *mut ipa_rm_wq_suspend_resume_work_type = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_rm_wq_suspend_resume_work_type) };
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d suspend work handler: %s\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_suspend_handler\0".as_ptr()) as *const u8), (409 as i32), ipa_rm_resource_str((*(ipa_rm_work)).resource_name));
            }
        }
    }
    if (!((((((*(ipa_rm_work)).resource_name) < ((((22 as i32)) as u32)))) && ((((((*(ipa_rm_work)).resource_name) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))))) {
        {
            { {
}
_printk(((b"\x013ipa_rm %s:%d resource is not CONS\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_suspend_handler\0".as_ptr()) as *const u8), (412 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d resource is not CONS\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_suspend_handler\0".as_ptr()) as *const u8), (412 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d resource is not CONS\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_suspend_handler\0".as_ptr()) as *const u8), (412 as i32));
                }
            }
        }
        return;
    }
    ipa3_suspend_resource_sync((*(ipa_rm_work)).resource_name);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((ipa_rm_dep_graph_get_resource((*(ipa_rm_ctx)).dep_graph, (*(ipa_rm_work)).resource_name, (((&raw mut (resource))) as *mut *mut ipa_rm_resource))) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_suspend_handler\0".as_ptr()) as *const u8), (420 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_suspend_handler\0".as_ptr()) as *const u8), (420 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_suspend_handler\0".as_ptr()) as *const u8), (420 as i32));
                }
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
        return;
    }
    ipa_rm_resource_consumer_release_work(((resource) as *mut ipa_rm_resource_cons), (*(ipa_rm_work)).prev_state, ((1 as i32)) != 0);
    spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
    kfree(((ipa_rm_work) as *const core::ffi::c_void));
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_wq_send_cmd(mut wq_cmd: u32, mut resource_name: u32, mut event: u32, mut notify_registered_only: bool) -> i32 {
    let mut result: i32 = ((12 as i32)).wrapping_neg();
    let mut work: *mut ipa_rm_wq_work_type = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_rm_wq_work_type);
    if !(work).is_null() {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work(((work) as *mut work_struct), (0 as i32));
                (*(((work) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*(((work) as *mut work_struct))).entry)) as *mut list_head));
                (*(((work) as *mut work_struct))).func = Some(ipa_rm_wq_handler);
            }
        }
        (*(work)).wq_cmd = wq_cmd;
        (*(work)).resource_name = resource_name;
        (*(work)).event = event;
        (*(work)).notify_registered_only = notify_registered_only;
        result = ((queue_work((*(ipa_rm_ctx)).ipa_rm_wq, ((work) as *mut work_struct))) as i32);
    }
    return result;
}

// source line 463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_wq_send_suspend_cmd(mut resource_name: u32, mut prev_state: u32, mut needed_bw: u32) -> i32 {
    let mut result: i32 = ((12 as i32)).wrapping_neg();
    let mut work: *mut ipa_rm_wq_suspend_resume_work_type = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_rm_wq_suspend_resume_work_type);
    if !(work).is_null() {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work(((work) as *mut work_struct), (0 as i32));
                (*(((work) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*(((work) as *mut work_struct))).entry)) as *mut list_head));
                (*(((work) as *mut work_struct))).func = Some(ipa_rm_wq_suspend_handler);
            }
        }
        (*(work)).resource_name = resource_name;
        (*(work)).prev_state = prev_state;
        (*(work)).needed_bw = needed_bw;
        result = ((queue_work((*(ipa_rm_ctx)).ipa_rm_wq, ((work) as *mut work_struct))) as i32);
    }
    return result;
}

// source line 483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_wq_send_resume_cmd(mut resource_name: u32, mut prev_state: u32, mut needed_bw: u32, mut inc_usage_count: bool) -> i32 {
    let mut result: i32 = ((12 as i32)).wrapping_neg();
    let mut work: *mut ipa_rm_wq_suspend_resume_work_type = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_rm_wq_suspend_resume_work_type);
    if !(work).is_null() {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work(((work) as *mut work_struct), (0 as i32));
                (*(((work) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*(((work) as *mut work_struct))).entry)) as *mut list_head));
                (*(((work) as *mut work_struct))).func = Some(ipa_rm_wq_resume_handler);
            }
        }
        (*(work)).resource_name = resource_name;
        (*(work)).prev_state = prev_state;
        (*(work)).needed_bw = needed_bw;
        (*(work)).inc_usage_count = inc_usage_count;
        result = ((queue_work((*(ipa_rm_ctx)).ipa_rm_wq, ((work) as *mut work_struct))) as i32);
    } else {
        {
            { {
}
_printk(((b"\x013ipa_rm %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_send_resume_cmd\0".as_ptr()) as *const u8), (500 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_send_resume_cmd\0".as_ptr()) as *const u8), (500 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa_rm_wq_send_resume_cmd\0".as_ptr()) as *const u8), (500 as i32));
                }
            }
        }
    }
    return result;
}

// source line 510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_initialize() -> i32 {
    let mut result: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        '__lbl_create_wq_fail: {
            '__lbl_graph_alloc_fail: {
                ipa_rm_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((208u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((208u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_rm_context_type);
                if (!(!(ipa_rm_ctx).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa_rm %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa_rm_initialize\0".as_ptr()) as *const u8), (516 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa_rm_initialize\0".as_ptr()) as *const u8), (516 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa_rm_initialize\0".as_ptr()) as *const u8), (516 as i32));
                            }
                        }
                    }
                    result = ((12 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*(ipa_rm_ctx)).ipa_rm_wq = { { let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"ipa_rm_wq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__1 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"ipa_rm_wq\0".as_ptr()) as *mut u8));
}
_res__1 } };
                if (!(!((*(ipa_rm_ctx)).ipa_rm_wq).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa_rm %s:%d create workqueue failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_initialize\0".as_ptr()) as *const u8), (522 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d create workqueue failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_initialize\0".as_ptr()) as *const u8), (522 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d create workqueue failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_initialize\0".as_ptr()) as *const u8), (522 as i32));
                            }
                        }
                    }
                    result = ((12 as i32)).wrapping_neg();
                    break '__lbl_create_wq_fail;
                }
                result = ipa_rm_dep_graph_create((((&raw mut (*(ipa_rm_ctx)).dep_graph)) as *mut *mut ipa_rm_dep_graph));
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_rm %s:%d create dependency graph failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_initialize\0".as_ptr()) as *const u8), (528 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d create dependency graph failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_initialize\0".as_ptr()) as *const u8), (528 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d create dependency graph failed\n\0".as_ptr()) as *const u8), ((b"ipa_rm_initialize\0".as_ptr()) as *const u8), (528 as i32));
                            }
                        }
                    }
                    break '__lbl_graph_alloc_fail;
                }
                {
                    spinlock_check((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock));
                    (*((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d SUCCESS\n\0".as_ptr()) as *const u8), ((b"ipa_rm_initialize\0".as_ptr()) as *const u8), (532 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d SUCCESS\n\0".as_ptr()) as *const u8), ((b"ipa_rm_initialize\0".as_ptr()) as *const u8), (532 as i32));
                        }
                    }
                }
                return (0 as i32);
            } // label: graph_alloc_fail
            destroy_workqueue((*(ipa_rm_ctx)).ipa_rm_wq);
        } // label: create_wq_fail
        kfree(((ipa_rm_ctx) as *const core::ffi::c_void));
    } // label: bail
    return result;
    0 as i32
}

// source line 553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_stat(mut buf: *mut u8, mut size: i32) -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut resource: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut sum_bw_prod: u32 = 0 as u32;
    let mut sum_bw_cons: u32 = 0 as u32;
    '__lbl_bail: {
        cnt = (0 as i32);
        result = (22 as i32);
        resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
        sum_bw_prod = (0 as u32);
        sum_bw_cons = (0 as u32);
        if (((!(!(buf).is_null()))) || (((size) < ((0 as i32))))) {
            return result;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock)));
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
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < ((22 as i32)))) { break '__kf_loop_1; }
                if (!(((((i) < ((22 as i32)))) && (((((i) & ((1 as i32)))) == ((0 as i32))))))) {
                    continue '__kf_loop_1;
                }
                result = ipa_rm_dep_graph_get_resource((*(ipa_rm_ctx)).dep_graph, ((i) as u32), (((&raw mut (resource))) as *mut *mut ipa_rm_resource));
                if (!((result) != 0)) {
                    result = ipa_rm_resource_producer_print_stat(resource, (buf).wrapping_offset((cnt) as isize), ((size).wrapping_sub(cnt)));
                    if ((result) < ((0 as i32))) {
                        break '__lbl_bail;
                    }
                    { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((22 as i32)))) { break '__kf_loop_2; }
                if ((((i) < ((22 as i32)))) && (((((i) & ((1 as i32)))) == ((0 as i32))))) {
                    { let __old = sum_bw_prod; let __nv = __old.wrapping_add((*((((&raw mut ((*(ipa_rm_ctx)).prof_vote).bw_resources)) as *mut u32)).wrapping_offset((i) as isize))); sum_bw_prod = __nv; __nv };
                } else {
                    { let __old = sum_bw_cons; let __nv = __old.wrapping_add((*((((&raw mut ((*(ipa_rm_ctx)).prof_vote).bw_resources)) as *mut u32)).wrapping_offset((i) as isize))); sum_bw_cons = __nv; __nv };
                }
            }
        }
        result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"All prod bandwidth: %d, All cons bandwidth: %d\n\0".as_ptr()) as *const u8), sum_bw_prod, sum_bw_cons);
        { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
        result = scnprintf((buf).wrapping_offset((cnt) as isize), ((((size).wrapping_sub(cnt))) as u64), ((b"Voting: voltage %d, bandwidth %d\n\0".as_ptr()) as *const u8), ((*(ipa_rm_ctx)).prof_vote).curr_volt, ((*(ipa_rm_ctx)).prof_vote).curr_bw);
        { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
        result = cnt;
    } // label: bail
    spin_unlock_irqrestore((((&raw mut (*(ipa_rm_ctx)).ipa_rm_lock)) as *mut spinlock), flags);
    return result;
    0 as i32
}

// source line 611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_resource_str(mut resource_name: u32) -> *const u8 {
    if ((((resource_name) < ((0 as u32)))) || (((resource_name) >= ((((22 as i32)) as u32))))) {
        return ((b"INVALID RESOURCE\0".as_ptr()) as *const u8);
    }
    return (*((((&raw mut (resource_name_to_str))) as *mut *const u8)).wrapping_offset((resource_name) as isize));
}

// source line 619
unsafe extern "C" fn ipa_rm_perf_profile_notify_to_ipa_work(mut work: *mut work_struct) {
    let mut notify_work: *mut ipa_rm_notify_ipa_work_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_notify_ipa_work_type);
    let mut res: i32 = 0 as i32;
    '__lbl_bail: {
        notify_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_rm_notify_ipa_work_type) };
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d calling to IPA driver. voltage %d bandwidth %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_notify_to_ipa_work\0".as_ptr()) as *const u8), (627 as i32), (*(notify_work)).volt, (*(notify_work)).bandwidth_mbps);
                }
            }
        }
        res = ipa3_set_required_perf_profile((*(notify_work)).volt, (*(notify_work)).bandwidth_mbps);
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d ipa3_set_required_perf_profile failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_notify_to_ipa_work\0".as_ptr()) as *const u8), (632 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d ipa3_set_required_perf_profile failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_notify_to_ipa_work\0".as_ptr()) as *const u8), (632 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d ipa3_set_required_perf_profile failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_notify_to_ipa_work\0".as_ptr()) as *const u8), (632 as i32), res);
                    }
                }
            }
            break '__lbl_bail;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d IPA driver notified\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_notify_to_ipa_work\0".as_ptr()) as *const u8), (636 as i32));
                }
            }
        }
    } // label: bail
    kfree(((notify_work) as *const core::ffi::c_void));
}

// source line 641
unsafe extern "C" fn ipa_rm_perf_profile_notify_to_ipa(mut volt: u32, mut bandwidth: u32) {
    let mut work: *mut ipa_rm_notify_ipa_work_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_notify_ipa_work_type);
    work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_rm_notify_ipa_work_type);
    if (!(!(work).is_null())) {
        return;
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(work)).work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(work)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(work)).work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(work)).work)) as *mut work_struct))).func = Some(ipa_rm_perf_profile_notify_to_ipa_work);
        }
    }
    (*(work)).volt = volt;
    (*(work)).bandwidth_mbps = bandwidth;
    queue_work((*(ipa_rm_ctx)).ipa_rm_wq, (((&raw mut (*(work)).work)) as *mut work_struct));
}

// source line 662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_perf_profile_change(mut resource_name: u32) {
    let mut old_volt: u32 = 0 as u32;
    let mut bw_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut old_bw: u32 = 0 as u32;
    let mut resource: *mut ipa_rm_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_resource);
    let mut i: i32 = 0 as i32;
    let mut sum_bw_prod: u32 = (0 as u32);
    let mut sum_bw_cons: u32 = (0 as u32);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d %s\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_change\0".as_ptr()) as *const u8), (672 as i32), ipa_rm_resource_str(resource_name));
            }
        }
    }
    if ((ipa_rm_dep_graph_get_resource((*(ipa_rm_ctx)).dep_graph, resource_name, (((&raw mut (resource))) as *mut *mut ipa_rm_resource))) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_change\0".as_ptr()) as *const u8), (677 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_change\0".as_ptr()) as *const u8), (677 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d resource does not exists\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_change\0".as_ptr()) as *const u8), (677 as i32));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_rm_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    old_volt = ((*(ipa_rm_ctx)).prof_vote).curr_volt;
    old_bw = ((*(ipa_rm_ctx)).prof_vote).curr_bw;
    bw_ptr = (((((((&raw mut ((*(ipa_rm_ctx)).prof_vote).bw_resources)) as *mut u32)).wrapping_offset((resource_name) as isize))) as *mut u32);
    match (((*(resource)).state) as i128) {
        2 | 1 => '__kf_sw_1: {
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d max_bw = %d, needed_bw = %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_change\0".as_ptr()) as *const u8), (691 as i32), (*(resource)).max_bw, (*(resource)).needed_bw);
                    }
                }
            }
            (*(bw_ptr)) = { let mut __UNIQUE_ID_x__921: u32 = (*(resource)).max_bw;
let mut __UNIQUE_ID_y__922: u32 = (*(resource)).needed_bw;
{
    {
    }
}
(if ((__UNIQUE_ID_x__921) < (__UNIQUE_ID_y__922)) { __UNIQUE_ID_x__921 } else { __UNIQUE_ID_y__922 }) };
            (*((((&raw mut ((*(ipa_rm_ctx)).prof_vote).volt)) as *mut u32)).wrapping_offset((resource_name) as isize)) = (*(resource)).floor_voltage;
            break '__kf_sw_1;
        },
        3 | 0 => '__kf_sw_1: {
            (*(bw_ptr)) = (0 as u32);
            (*((((&raw mut ((*(ipa_rm_ctx)).prof_vote).volt)) as *mut u32)).wrapping_offset((resource_name) as isize)) = (0 as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_rm %s:%d unknown state %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_change\0".as_ptr()) as *const u8), (704 as i32), (*(resource)).state) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d unknown state %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_change\0".as_ptr()) as *const u8), (704 as i32), (*(resource)).state);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d unknown state %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_change\0".as_ptr()) as *const u8), (704 as i32), (*(resource)).state);
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_rm_2();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            return;
        },
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d resource bandwidth: %d voltage: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_change\0".as_ptr()) as *const u8), (709 as i32), (*(bw_ptr)), (*(resource)).floor_voltage);
            }
        }
    }
    ((*(ipa_rm_ctx)).prof_vote).curr_volt = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((22 as i32)))) { break '__kf_loop_2; }
            if (((*((((&raw mut ((*(ipa_rm_ctx)).prof_vote).volt)) as *mut u32)).wrapping_offset((i) as isize))) > (((*(ipa_rm_ctx)).prof_vote).curr_volt)) {
                ((*(ipa_rm_ctx)).prof_vote).curr_volt = (*((((&raw mut ((*(ipa_rm_ctx)).prof_vote).volt)) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((22 as i32)))) { break '__kf_loop_3; }
            if ((((i) < ((22 as i32)))) && (((((i) & ((1 as i32)))) == ((0 as i32))))) {
                { let __old = sum_bw_prod; let __nv = __old.wrapping_add((*((((&raw mut ((*(ipa_rm_ctx)).prof_vote).bw_resources)) as *mut u32)).wrapping_offset((i) as isize))); sum_bw_prod = __nv; __nv };
            } else {
                { let __old = sum_bw_cons; let __nv = __old.wrapping_add((*((((&raw mut ((*(ipa_rm_ctx)).prof_vote).bw_resources)) as *mut u32)).wrapping_offset((i) as isize))); sum_bw_cons = __nv; __nv };
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d all prod bandwidth: %d all cons bandwidth: %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_change\0".as_ptr()) as *const u8), (728 as i32), sum_bw_prod, sum_bw_cons);
            }
        }
    }
    ((*(ipa_rm_ctx)).prof_vote).curr_bw = { let mut __UNIQUE_ID_x__924: u32 = sum_bw_prod;
let mut __UNIQUE_ID_y__925: u32 = sum_bw_cons;
{
    {
    }
}
(if ((__UNIQUE_ID_x__924) < (__UNIQUE_ID_y__925)) { __UNIQUE_ID_x__924 } else { __UNIQUE_ID_y__925 }) };
    if ((((((*(ipa_rm_ctx)).prof_vote).curr_volt) == (old_volt))) && (((((*(ipa_rm_ctx)).prof_vote).curr_bw) == (old_bw)))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d same voting\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_change\0".as_ptr()) as *const u8), (733 as i32));
                }
            }
        }
        return;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d new voting: voltage %d bandwidth %d\n\0".as_ptr()) as *const u8), ((b"ipa_rm_perf_profile_change\0".as_ptr()) as *const u8), (739 as i32), ((*(ipa_rm_ctx)).prof_vote).curr_volt, ((*(ipa_rm_ctx)).prof_vote).curr_bw);
            }
        }
    }
    ipa_rm_perf_profile_notify_to_ipa(((*(ipa_rm_ctx)).prof_vote).curr_volt, ((*(ipa_rm_ctx)).prof_vote).curr_bw);
    return;
}

// source line 749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rm_exit() {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d ENTER\n\0".as_ptr()) as *const u8), ((b"ipa_rm_exit\0".as_ptr()) as *const u8), (751 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d ENTER\n\0".as_ptr()) as *const u8), ((b"ipa_rm_exit\0".as_ptr()) as *const u8), (751 as i32));
            }
        }
    }
    ipa_rm_dep_graph_delete((*(ipa_rm_ctx)).dep_graph);
    destroy_workqueue((*(ipa_rm_ctx)).ipa_rm_wq);
    kfree(((ipa_rm_ctx) as *const core::ffi::c_void));
    ipa_rm_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rm_context_type);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_rm %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_rm_exit\0".as_ptr()) as *const u8), (756 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_rm %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_rm_exit\0".as_ptr()) as *const u8), (756 as i32));
            }
        }
    }
}

