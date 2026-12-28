// ===========================================================================
// LAYER 1: Module Core Logic — ipa_rm_ut
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_test_module/ipa_rm_ut.c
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
    pub static mut ipa_rm_ut_cb: __anon_rec_aea276ca2d38 = unsafe { core::mem::zeroed() };
    pub static usb_device_manager: device_manager_type = unsafe { { let mut __init: device_manager_type = core::mem::zeroed();
__init.user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init.notify_cb = Some(usb_mgr_notify_function);
__init.release_function = Some(usb_mgr_release_function);
__init.request_function = Some(usb_mgr_request_function);
__init } };
    pub static hsic_device_manager: device_manager_type = unsafe { { let mut __init: device_manager_type = core::mem::zeroed();
__init.user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init.notify_cb = Some(hsic_notify_function);
__init.release_function = Some(hsic_mgr_release_function);
__init.request_function = Some(hsic_mgr_request_function);
__init } };
    pub static rmnet_bridge_device_manager: device_manager_type = unsafe { { let mut __init: device_manager_type = core::mem::zeroed();
__init.user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init.notify_cb = Some(rmnet_bridge_mgr_notify_function);
__init.release_function = (Option::<unsafe extern "C" fn() -> i32>::None);
__init.request_function = (Option::<unsafe extern "C" fn() -> i32>::None);
__init } };
}
use __globals::ipa_rm_ut_cb;
use __globals::usb_device_manager;
use __globals::hsic_device_manager;
use __globals::rmnet_bridge_device_manager;

// source line 80
unsafe extern "C" fn usb_mgr_release_function() -> i32 {
    { {
}
_printk(((b"\x013USB Released\n\0".as_ptr()) as *const u8)) };
    { {
}
_printk(((b"\x013ASYNC CALL USB calling to IPA RM provided CB\n\0".as_ptr()) as *const u8)) };
    ipa_ut_wq_send_cmd((((1 as i32)) as u32), (((3 as i32)) as u32), (((1 as i32)) as u32));
    return ((115 as i32)).wrapping_neg();
}

// source line 91
unsafe extern "C" fn usb_mgr_request_function() -> i32 {
    { {
}
_printk(((b"\x013USB Requested\n\0".as_ptr()) as *const u8)) };
    { {
}
_printk(((b"\x013ASYNC CALL USB calling to IPA RM provided CB\n\0".as_ptr()) as *const u8)) };
    ipa_ut_wq_send_cmd((0 as u32), (((3 as i32)) as u32), (0 as u32));
    return ((115 as i32)).wrapping_neg();
}

// source line 102
unsafe extern "C" fn usb_mgr_notify_function(mut notify_cb_data: *mut core::ffi::c_void, mut event: u32, mut data: u64) {
    { {
}
_printk(((b"\x013USB got event [%d]\n\0".as_ptr()) as *const u8), event) };
}

// source line 110
unsafe extern "C" fn hsic_mgr_release_function() -> i32 {
    let mut result: i32 = (0 as i32);
    { {
}
_printk(((b"\x013HSIC Released\n\0".as_ptr()) as *const u8)) };
    { {
}
_printk(((b"\x013HSIC calling to IPA RM provided CB\n\0".as_ptr()) as *const u8)) };
    result = (((ipa_rm_ut_cb).consumer_cb).unwrap_unchecked())((((1 as i32)) as u32), (((7 as i32)) as u32));
    return ((115 as i32)).wrapping_neg();
}

// source line 121
unsafe extern "C" fn hsic_mgr_request_function() -> i32 {
    let mut result: i32 = (0 as i32);
    { {
}
_printk(((b"\x013HSIC Requested\n\0".as_ptr()) as *const u8)) };
    { {
}
_printk(((b"\x013HSIC calling to IPA RM provided CB\n\0".as_ptr()) as *const u8)) };
    result = (((ipa_rm_ut_cb).consumer_cb).unwrap_unchecked())((0 as u32), (((7 as i32)) as u32));
    return ((115 as i32)).wrapping_neg();
}

// source line 132
unsafe extern "C" fn hsic_notify_function(mut notify_cb_data: *mut core::ffi::c_void, mut event: u32, mut data: u64) {
    { {
}
_printk(((b"\x013HSIC got event [%d]\n\0".as_ptr()) as *const u8), event) };
}

// source line 146
unsafe extern "C" fn rmnet_bridge_mgr_notify_function(mut notify_cb_data: *mut core::ffi::c_void, mut event: u32, mut data: u64) {
    { {
}
_printk(((b"\x013RmNet got event [%d]\n\0".as_ptr()) as *const u8), event) };
}

// source line 162
unsafe extern "C" fn ipa_ut_wq_handler(mut work: *mut work_struct) {
    let mut ut_cmd: u32 = 0 as u32;
    let mut ipa_rm_work: *mut ipa_rm_ut_wq_work_type = ((work) as *mut ipa_rm_ut_wq_work_type);
    if (!(!(ipa_rm_work).is_null())) {
        return;
    }
    ut_cmd = (*(ipa_rm_work)).wq_cmd;
    { {
}
_printk(((b"\x013***UT CMD Q command [%d]\n\0".as_ptr()) as *const u8), ut_cmd) };
    match ((ut_cmd) as i128) {
        0 => '__kf_sw_1: {
            match (((*(ipa_rm_work)).resource_name) as i128) {
                3 => '__kf_sw_2: {
                    { {
}
_printk(((b"\x013***calling to USB consumer notify request CB\n\0".as_ptr()) as *const u8)) };
                    (((ipa_rm_ut_cb).consumer_cb).unwrap_unchecked())((0 as u32), (((3 as i32)) as u32));
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    return;
                },
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            match (((*(ipa_rm_work)).resource_name) as i128) {
                3 => '__kf_sw_3: {
                    { {
}
_printk(((b"\x013***calling to USB consumer notify release CB\n\0".as_ptr()) as *const u8)) };
                    (((ipa_rm_ut_cb).consumer_cb).unwrap_unchecked())((((1 as i32)) as u32), (((3 as i32)) as u32));
                    break '__kf_sw_3;
                },
                7 => '__kf_sw_3: {
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    return;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    kfree(((((work) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_ut_wq_send_cmd(mut wq_cmd: u32, mut resource_name: u32, mut event: u32) -> i32 {
    let mut result: i32 = (0 as i32);
    let mut work: *mut ipa_rm_ut_wq_work_type = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_rm_ut_wq_work_type);
    if !(work).is_null() {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work(((work) as *mut work_struct), (0 as i32));
                (*(((work) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*(((work) as *mut work_struct))).entry)) as *mut list_head));
                (*(((work) as *mut work_struct))).func = Some(ipa_ut_wq_handler);
            }
        }
        (*(work)).wq_cmd = wq_cmd;
        (*(work)).resource_name = resource_name;
        (*(work)).event = event;
        result = ((queue_work((ipa_rm_ut_cb).wq, ((work) as *mut work_struct))) as i32);
    } else {
        result = ((12 as i32)).wrapping_neg();
    }
    return result;
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn build_rmnet_bridge_use_case_graph(mut create_resource: Option<unsafe extern "C" fn(*mut ipa_rm_create_params) -> i32>, mut consumer_cb: Option<unsafe extern "C" fn(u32, u32) -> i32>) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut create_params: ipa_rm_create_params = core::mem::zeroed::<ipa_rm_create_params>();
    let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        result = (0 as i32);
        create_params = { let mut __init: ipa_rm_create_params = core::mem::zeroed();
__init.name = (0 as u32);
__init };
        { {
}
_printk(((b"\x013build_rmnet_bridge_use_case_graph ENTER\n\0".as_ptr()) as *const u8)) };
        (ipa_rm_ut_cb).consumer_cb = consumer_cb;
        (create_params).name = (((2 as i32)) as u32);
        ((create_params).reg_params).notify_cb = (usb_device_manager).notify_cb;
        ((create_params).reg_params).user_data = (usb_device_manager).user_data;
        result = ((create_resource).unwrap_unchecked())((((&raw mut (create_params))) as *mut ipa_rm_create_params));
        if (result) != 0 {
            break '__lbl_bail;
        }
        (create_params).name = (((3 as i32)) as u32);
        (create_params).release_resource = (usb_device_manager).release_function;
        (create_params).request_resource = (usb_device_manager).request_function;
        result = ((create_resource).unwrap_unchecked())((((&raw mut (create_params))) as *mut ipa_rm_create_params));
        if (result) != 0 {
            break '__lbl_bail;
        }
        (create_params).name = (((6 as i32)) as u32);
        ((create_params).reg_params).notify_cb = (hsic_device_manager).notify_cb;
        ((create_params).reg_params).user_data = (hsic_device_manager).user_data;
        result = ((create_resource).unwrap_unchecked())((((&raw mut (create_params))) as *mut ipa_rm_create_params));
        if (result) != 0 {
            break '__lbl_bail;
        }
        (create_params).name = (((7 as i32)) as u32);
        (create_params).release_resource = (hsic_device_manager).release_function;
        (create_params).request_resource = (hsic_device_manager).request_function;
        result = ((create_resource).unwrap_unchecked())((((&raw mut (create_params))) as *mut ipa_rm_create_params));
        if (result) != 0 {
            break '__lbl_bail;
        }
        (create_params).name = (((12 as i32)) as u32);
        ((create_params).reg_params).notify_cb = (rmnet_bridge_device_manager).notify_cb;
        ((create_params).reg_params).user_data = (rmnet_bridge_device_manager).user_data;
        result = ((create_resource).unwrap_unchecked())((((&raw mut (create_params))) as *mut ipa_rm_create_params));
        if (result) != 0 {
            break '__lbl_bail;
        }
        (ipa_rm_ut_cb).wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"ut_wq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"ut_wq\0".as_ptr()) as *mut u8));
}
_res } };
        if (!(!((ipa_rm_ut_cb).wq).is_null())) {
            result = ((12 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        { {
}
_printk(((b"\x013build_rmnet_bridge_use_case_graph EXIT SUCCESS\n\0".as_ptr()) as *const u8)) };
    } // label: bail
    return result;
    0 as i32
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn build_rmnet_bridge_use_case_dependencies(mut add_dependency: Option<unsafe extern "C" fn(u32, u32) -> i32>) -> i32 {
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        result = (0 as i32);
        { {
}
_printk(((b"\x013build_rmnet_bridge_use_case_dependencies ENTER\n\0".as_ptr()) as *const u8)) };
        (ipa_rm_ut_cb).add_dependency = add_dependency;
        result = ((add_dependency).unwrap_unchecked())((((2 as i32)) as u32), (((7 as i32)) as u32));
        if (result) != 0 {
            break '__lbl_bail;
        }
        result = ((add_dependency).unwrap_unchecked())((((6 as i32)) as u32), (((3 as i32)) as u32));
        if (result) != 0 {
            break '__lbl_bail;
        }
        result = ((add_dependency).unwrap_unchecked())((((12 as i32)) as u32), (((7 as i32)) as u32));
        if (result) != 0 {
            break '__lbl_bail;
        }
        result = ((add_dependency).unwrap_unchecked())((((12 as i32)) as u32), (((3 as i32)) as u32));
        if (result) != 0 {
            break '__lbl_bail;
        }
    } // label: bail
    { {
}
_printk(((b"\x013build_rmnet_bridge_use_case_dependencies EXIT result [%d]\n\0".as_ptr()) as *const u8), result) };
    return result;
    0 as i32
}

// source line 368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn request_release_resource_sequence(mut resource_request: Option<unsafe extern "C" fn(u32) -> i32>, mut resource_release: Option<unsafe extern "C" fn(u32) -> i32>) -> i32 {
    let mut result: i32 = (0 as i32);
    (ipa_rm_ut_cb).resource_request = resource_request;
    (ipa_rm_ut_cb).resource_release = resource_release;
    { {
}
_printk(((b"\x013request_release_resource_sequence ENTER\n\0".as_ptr()) as *const u8)) };
    result = ((resource_request).unwrap_unchecked())((((2 as i32)) as u32));
    { {
}
_printk(((b"\x013result [%d]\n\0".as_ptr()) as *const u8), result) };
    result = ((resource_request).unwrap_unchecked())((((6 as i32)) as u32));
    { {
}
_printk(((b"\x013result [%d]\n\0".as_ptr()) as *const u8), result) };
    result = ((resource_release).unwrap_unchecked())((((2 as i32)) as u32));
    { {
}
_printk(((b"\x013result [%d]\n\0".as_ptr()) as *const u8), result) };
    result = ((resource_release).unwrap_unchecked())((((6 as i32)) as u32));
    { {
}
_printk(((b"\x013result [%d]\n\0".as_ptr()) as *const u8), result) };
    { {
}
_printk(((b"\x013request_release_resource_sequence EXIT SUCCESS\n\0".as_ptr()) as *const u8)) };
    return result;
}

// source line 398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn clean_ut() {
    { {
}
_printk(((b"\x013clean_ut ENTER\n\0".as_ptr()) as *const u8)) };
    if !((ipa_rm_ut_cb).wq).is_null() {
        destroy_workqueue((ipa_rm_ut_cb).wq);
    }
    { {
}
_printk(((b"\x013clean_ut EXIT SUCCESS\n\0".as_ptr()) as *const u8)) };
}

