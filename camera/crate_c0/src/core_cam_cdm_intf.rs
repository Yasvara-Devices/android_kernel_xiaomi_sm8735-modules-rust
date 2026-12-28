// ===========================================================================
// LAYER 1: Module Core Logic — cam_cdm_intf
// Source: qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_intf.c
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
    pub static mut cdm_mgr: cam_cdm_intf_mgr = unsafe { core::mem::zeroed() };
    pub static mut cam_cdm_mgr_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static msm_cam_cdm_intf_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 99u8;
__init[0].compatible[10] = 100u8;
__init[0].compatible[11] = 109u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 105u8;
__init[0].compatible[14] = 110u8;
__init[0].compatible[15] = 116u8;
__init[0].compatible[16] = 102u8;
__init } };
    pub static cam_cdm_irq_line_test: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_cdm_irq_line_test_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static cam_cdm_intf_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_cdm_intf_component_bind);
__init.unbind = Some(cam_cdm_intf_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_cdm_intf_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_cdm_intf_probe);
__init.remove = Some(cam_cdm_intf_remove);
__init.driver.name = ((b"msm_cam_cdm_intf\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (msm_cam_cdm_intf_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::cdm_mgr;
use __globals::cam_cdm_mgr_lock;
use __globals::msm_cam_cdm_intf_dt_match;
use __globals::cam_cdm_irq_line_test;
use __globals::cam_cdm_intf_component_ops;
pub use __globals::cam_cdm_intf_driver;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cdm_get_iommu_handle: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cdm_get_iommu_handle ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cdm_acquire: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cdm_acquire ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cdm_publish_ops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cdm_publish_ops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cdm_release: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cdm_release ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cdm_submit_bls: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cdm_submit_bls ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cdm_stream_on: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cdm_stream_on ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cdm_stream_off: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cdm_stream_off ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cdm_reset_hw: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cdm_reset_hw ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cdm_flush_hw: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cdm_flush_hw ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cdm_handle_error: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cdm_handle_error ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cdm_detect_hang_error: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cdm_detect_hang_error ; .previous");

// source line 30
unsafe extern "C" fn get_cdm_mgr_refcount() -> i32 {
    let mut rc: i32 = (0 as i32);
    mutex_lock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    if (((((cdm_mgr).probe_done) as i32)) == ((0 as i32))) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"get_cdm_mgr_refcount\0".as_ptr()) as *const u8), (36 as i32), ((b"CDM intf mgr not probed yet\0".as_ptr()) as *const u8));
 };
        rc = ((1 as i32)).wrapping_neg();
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"get_cdm_mgr_refcount\0".as_ptr()) as *const u8), (40 as i32), ((b"CDM intf mgr get refcount=%d\0".as_ptr()) as *const u8), (cdm_mgr).refcount);
 };
}
 };
        { let __lp = ((&raw mut (cdm_mgr).refcount)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    mutex_unlock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    return rc;
}

// source line 47
unsafe extern "C" fn put_cdm_mgr_refcount() {
    mutex_lock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    if (((((cdm_mgr).probe_done) as i32)) == ((0 as i32))) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"put_cdm_mgr_refcount\0".as_ptr()) as *const u8), (51 as i32), ((b"CDM intf mgr not probed yet\0".as_ptr()) as *const u8));
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"put_cdm_mgr_refcount\0".as_ptr()) as *const u8), (54 as i32), ((b"CDM intf mgr put refcount=%d\0".as_ptr()) as *const u8), (cdm_mgr).refcount);
 };
}
 };
        if (((cdm_mgr).refcount) > ((0 as i32))) {
            { let __lp = ((&raw mut (cdm_mgr).refcount)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        } else {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"put_cdm_mgr_refcount\0".as_ptr()) as *const u8), (58 as i32), ((b"Refcount put when zero\0".as_ptr()) as *const u8));
 };
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_camera_c0_cam_cdm_intf_4();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        }
    }
    mutex_unlock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
}

// source line 65
unsafe extern "C" fn get_cdm_iommu_handle(mut cdm_handles: *mut cam_iommu_handle, mut hw_idx: u32) -> i32 {
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    let mut hw: *mut cam_hw_intf = ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((hw_idx) as isize))).device;
    if (((*(hw)).hw_ops).get_hw_caps).is_some() {
        rc = ((((*(hw)).hw_ops).get_hw_caps).unwrap_unchecked())((*(hw)).hw_priv, ((cdm_handles) as *mut core::ffi::c_void), (((8u64)) as u32));
    }
    return rc;
}

// source line 79
unsafe extern "C" fn get_cdm_index_by_id(mut identifier: *mut u8, mut cell_index: u32, mut hw_index: *mut u32) -> i32 {
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut client_name: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut name_index: [u8; 160] = core::mem::zeroed::<[u8; 160]>();
    snprintf((((&raw mut (client_name))) as *mut u8), (128u64), ((b"%s\0".as_ptr()) as *const u8), identifier);
    snprintf((((&raw mut (name_index))) as *mut u8), (160u64), ((b"%s%d\0".as_ptr()) as *const u8), identifier, cell_index);
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"get_cdm_index_by_id\0".as_ptr()) as *const u8), (91 as i32), ((b"Looking for HW id of =%s or %s and index=%d cdm_count %d\0".as_ptr()) as *const u8), identifier, (((&raw mut (name_index))) as *mut u8), cell_index, (cdm_mgr).cdm_count);
 };
}
 };
    mutex_lock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((cdm_mgr).cdm_count))) { break '__kf_loop_1; }
            mutex_lock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).lock)) as *mut mutex));
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"get_cdm_index_by_id\0".as_ptr()) as *const u8), (96 as i32), ((b"dt_num_supported_clients=%d\0".as_ptr()) as *const u8), (*(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data)).dt_num_supported_clients);
 };
}
 };
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data)).dt_num_supported_clients))) { break '__kf_loop_2; }
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"get_cdm_index_by_id\0".as_ptr()) as *const u8), (102 as i32), ((b"client name:%s dev Index: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data)).dt_cdm_client_name)) as *mut *const u8)).wrapping_offset((j) as isize)), i);
 };
}
 };
                    if (((!((strcmp((*((((&raw mut (*(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data)).dt_cdm_client_name)) as *mut *const u8)).wrapping_offset((j) as isize)), (((((&raw mut (client_name))) as *mut u8)) as *const u8))) != 0))) || ((!((strcmp((*((((&raw mut (*(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data)).dt_cdm_client_name)) as *mut *const u8)).wrapping_offset((j) as isize)), (((((&raw mut (name_index))) as *mut u8)) as *const u8))) != 0)))) {
                        rc = (0 as i32);
                        (*(hw_index)) = ((i) as u32);
                        break '__kf_loop_2;
                    }
                }
            }
            mutex_unlock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).lock)) as *mut mutex));
            if ((rc) == ((0 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    return rc;
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_get_iommu_handle(mut identifier: *mut u8, mut cdm_handles: *mut cam_iommu_handle) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    if (((!(!(identifier).is_null()))) || ((!(!(cdm_handles).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_get_iommu_handle\0".as_ptr()) as *const u8), (131 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_get_iommu_handle\0".as_ptr()) as *const u8), (134 as i32), ((b"Looking for Iommu handle of %s\0".as_ptr()) as *const u8), identifier);
 };
}
 };
    mutex_lock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((cdm_mgr).cdm_count))) { break '__kf_loop_1; }
            mutex_lock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).lock)) as *mut mutex));
            if (!(!(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data).is_null())) {
                mutex_unlock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).lock)) as *mut mutex));
                continue '__kf_loop_1;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_get_iommu_handle\0".as_ptr()) as *const u8), (144 as i32), ((b"dt_num_supported_clients=%d\0".as_ptr()) as *const u8), (*(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data)).dt_num_supported_clients);
 };
}
 };
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data)).dt_num_supported_clients))) { break '__kf_loop_2; }
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_get_iommu_handle\0".as_ptr()) as *const u8), (150 as i32), ((b"client name:%s dev Index: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data)).dt_cdm_client_name)) as *mut *const u8)).wrapping_offset((j) as isize)), i);
 };
}
 };
                    if (!((strcmp((*((((&raw mut (*(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data)).dt_cdm_client_name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((identifier) as *const u8))) != 0)) {
                        rc = get_cdm_iommu_handle(cdm_handles, ((i) as u32));
                        break '__kf_loop_2;
                    }
                }
            }
            mutex_unlock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).lock)) as *mut mutex));
            if ((rc) == ((0 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    put_cdm_mgr_refcount();
    return rc;
}

// source line 169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_acquire(mut data: *mut cam_cdm_acquire_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hw: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut cdm_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut core: *mut cam_cdm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
    let mut hw_index: u32 = 0 as u32;
    '__lbl_end: {
        rc = ((1 as i32)).wrapping_neg();
        core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm);
        hw_index = (0 as u32);
        if (((!(!(data).is_null()))) || ((!(((*(data)).base_array_cnt) != 0)))) {
            return ((22 as i32)).wrapping_neg();
        }
        if (get_cdm_mgr_refcount()) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_acquire\0".as_ptr()) as *const u8), (181 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        if (((*(data)).id) > ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_acquire\0".as_ptr()) as *const u8), (187 as i32), ((b"only CAM_CDM_VIRTUAL/CAM_CDM_HW_ANY is supported\0".as_ptr()) as *const u8));
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = get_cdm_index_by_id((((&raw mut (*(data)).identifier)) as *mut u8), (*(data)).cell_index, (((&raw mut (hw_index))) as *mut u32));
        if ((((rc) < ((0 as i32)))) && (((hw_index) < ((((16 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_acquire\0".as_ptr()) as *const u8), (194 as i32), ((b"Failed to identify associated hw id\0".as_ptr()) as *const u8));
 };
            break '__lbl_end;
        } else {
            hw = ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((hw_index) as isize))).device;
            if ((!(hw).is_null()) && ((((*(hw)).hw_ops).process_cmd).is_some())) {
                cdm_hw = (((*(hw)).hw_priv) as *mut cam_hw_info);
                core = (((*(cdm_hw)).core_info) as *mut cam_cdm);
                (*(data)).id = (*(core)).id;
                (*(data)).hw_idx = (*(hw)).hw_idx;
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_acquire\0".as_ptr()) as *const u8), (205 as i32), ((b"Device = %s, hw_index = %d, CDM id = %d\0".as_ptr()) as *const u8), (((&raw mut (*(data)).identifier)) as *mut u8), hw_index, (*(data)).id);
 };
}
 };
                rc = ((((*(hw)).hw_ops).process_cmd).unwrap_unchecked())((*(hw)).hw_priv, (0 as u32), ((data) as *mut core::ffi::c_void), (((264u64)) as u32));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_acquire\0".as_ptr()) as *const u8), (210 as i32), ((b"CDM hw acquire failed\0".as_ptr()) as *const u8));
 };
                    break '__lbl_end;
                }
            } else {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_acquire\0".as_ptr()) as *const u8), (215 as i32), ((b"idx %d doesn't have acquire ops\0".as_ptr()) as *const u8), hw_index);
 };
                rc = ((1 as i32)).wrapping_neg();
            }
        }
    } // label: end
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_acquire\0".as_ptr()) as *const u8), (222 as i32), ((b"CDM acquire failed for id=%d name=%s, idx=%d\0".as_ptr()) as *const u8), (*(data)).id, (((&raw mut (*(data)).identifier)) as *mut u8), (*(data)).cell_index);
 };
        put_cdm_mgr_refcount();
    }
    return rc;
    0 as i32
}

// source line 229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_publish_ops() -> *mut cam_cdm_utils_ops {
    let mut cdm_version: cam_hw_version = core::mem::zeroed::<cam_hw_version>();
    (cdm_version).major = (((1 as i32)) as u32);
    (cdm_version).minor = (0 as u32);
    (cdm_version).incr = (0 as u32);
    (cdm_version).reserved = (0 as u32);
    return cam_cdm_get_ops((0 as u32), (((&raw mut (cdm_version))) as *mut cam_hw_version), ((1 as i32)) != 0);
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_release(mut handle: u32) -> i32 {
    let mut hw_index: u32 = 0 as u32;
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    let mut hw: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_release\0".as_ptr()) as *const u8), (249 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    hw_index = ((((handle) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)));
    if ((hw_index) < ((((16 as i32)) as u32))) {
        hw = ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((hw_index) as isize))).device;
        if ((!(hw).is_null()) && ((((*(hw)).hw_ops).process_cmd).is_some())) {
            rc = ((((*(hw)).hw_ops).process_cmd).unwrap_unchecked())((*(hw)).hw_priv, (((1 as i32)) as u32), (((((&raw mut (handle))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_release\0".as_ptr()) as *const u8), (263 as i32), ((b"hw release failed for handle=%x\0".as_ptr()) as *const u8), handle);
 };
            }
        } else {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_release\0".as_ptr()) as *const u8), (266 as i32), ((b"hw idx %d doesn't have release ops\0".as_ptr()) as *const u8), hw_index);
 };
        }
    }
    put_cdm_mgr_refcount();
    if ((rc) == ((0 as i32))) {
        put_cdm_mgr_refcount();
    }
    return rc;
}

// source line 277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_submit_bls(mut handle: u32, mut data: *mut cam_cdm_bl_request) -> i32 {
    let mut hw_index: u32 = 0 as u32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    if (!(!(data).is_null())) {
        return rc;
    }
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_submit_bls\0".as_ptr()) as *const u8), (287 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        rc = ((1 as i32)).wrapping_neg();
        return rc;
    }
    hw_index = ((((handle) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)));
    if ((hw_index) < ((((16 as i32)) as u32))) {
        let mut req: cam_cdm_hw_intf_cmd_submit_bl = core::mem::zeroed::<cam_cdm_hw_intf_cmd_submit_bl>();
        hw = ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((hw_index) as isize))).device;
        if ((!(hw).is_null()) && ((((*(hw)).hw_ops).process_cmd).is_some())) {
            (req).data = data;
            (req).handle = handle;
            rc = ((((*(hw)).hw_ops).process_cmd).unwrap_unchecked())((*(hw)).hw_priv, (((2 as i32)) as u32), (((((&raw mut (req))) as *mut cam_cdm_hw_intf_cmd_submit_bl)) as *mut core::ffi::c_void), (((16u64)) as u32));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_submit_bls\0".as_ptr()) as *const u8), (306 as i32), ((b"hw submit bl failed for handle=%x\0".as_ptr()) as *const u8), handle);
 };
            }
        } else {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_submit_bls\0".as_ptr()) as *const u8), (309 as i32), ((b"hw idx %d doesn't have submit ops\0".as_ptr()) as *const u8), hw_index);
 };
        }
    }
    put_cdm_mgr_refcount();
    return rc;
}

// source line 318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_stream_on(mut handle: u32) -> i32 {
    let mut hw_index: u32 = 0 as u32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_on\0".as_ptr()) as *const u8), (325 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        rc = ((1 as i32)).wrapping_neg();
        return rc;
    }
    hw_index = ((((handle) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)));
    if ((hw_index) < ((((16 as i32)) as u32))) {
        hw = ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((hw_index) as isize))).device;
        if ((!(hw).is_null()) && ((((*(hw)).hw_ops).start).is_some())) {
            rc = ((((*(hw)).hw_ops).start).unwrap_unchecked())((*(hw)).hw_priv, (((((&raw mut (handle))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_on\0".as_ptr()) as *const u8), (339 as i32), ((b"hw start failed handle=%x\0".as_ptr()) as *const u8), handle);
 };
            }
        } else {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_on\0".as_ptr()) as *const u8), (343 as i32), ((b"hw idx %d doesn't have start ops\0".as_ptr()) as *const u8), hw_index);
 };
        }
    }
    put_cdm_mgr_refcount();
    return rc;
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_stream_off(mut handle: u32) -> i32 {
    let mut hw_index: u32 = 0 as u32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_off\0".as_ptr()) as *const u8), (359 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        rc = ((1 as i32)).wrapping_neg();
        return rc;
    }
    hw_index = ((((handle) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)));
    if ((hw_index) < ((((16 as i32)) as u32))) {
        hw = ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((hw_index) as isize))).device;
        if ((!(hw).is_null()) && ((((*(hw)).hw_ops).stop).is_some())) {
            rc = ((((*(hw)).hw_ops).stop).unwrap_unchecked())((*(hw)).hw_priv, (((((&raw mut (handle))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_off\0".as_ptr()) as *const u8), (372 as i32), ((b"hw stop failed handle=%x\0".as_ptr()) as *const u8), handle);
 };
            }
        } else {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_stream_off\0".as_ptr()) as *const u8), (375 as i32), ((b"hw idx %d doesn't have stop ops\0".as_ptr()) as *const u8), hw_index);
 };
        }
    }
    put_cdm_mgr_refcount();
    return rc;
}

// source line 384
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_reset_hw(mut handle: u32) -> i32 {
    let mut hw_index: u32 = 0 as u32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_reset_hw\0".as_ptr()) as *const u8), (391 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        rc = ((1 as i32)).wrapping_neg();
        return rc;
    }
    hw_index = ((((handle) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)));
    if ((hw_index) < ((((16 as i32)) as u32))) {
        hw = ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((hw_index) as isize))).device;
        if ((!(hw).is_null()) && ((((*(hw)).hw_ops).process_cmd).is_some())) {
            rc = ((((*(hw)).hw_ops).process_cmd).unwrap_unchecked())((*(hw)).hw_priv, (((3 as i32)) as u32), (((((&raw mut (handle))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_reset_hw\0".as_ptr()) as *const u8), (406 as i32), ((b"CDM hw release failed for handle=%x\0".as_ptr()) as *const u8), handle);
 };
            }
        } else {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_reset_hw\0".as_ptr()) as *const u8), (409 as i32), ((b"hw idx %d doesn't have release ops\0".as_ptr()) as *const u8), hw_index);
 };
        }
    }
    put_cdm_mgr_refcount();
    return rc;
}

// source line 418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_flush_hw(mut handle: u32) -> i32 {
    let mut hw_index: u32 = 0 as u32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_flush_hw\0".as_ptr()) as *const u8), (425 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        rc = ((1 as i32)).wrapping_neg();
        return rc;
    }
    hw_index = ((((handle) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)));
    if ((hw_index) < ((((16 as i32)) as u32))) {
        hw = ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((hw_index) as isize))).device;
        if ((!(hw).is_null()) && ((((*(hw)).hw_ops).process_cmd).is_some())) {
            rc = ((((*(hw)).hw_ops).process_cmd).unwrap_unchecked())((*(hw)).hw_priv, (((4 as i32)) as u32), (((((&raw mut (handle))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_flush_hw\0".as_ptr()) as *const u8), (440 as i32), ((b"CDM hw release failed for handle=%x\0".as_ptr()) as *const u8), handle);
 };
            }
        } else {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_flush_hw\0".as_ptr()) as *const u8), (443 as i32), ((b"hw idx %d doesn't have release ops\0".as_ptr()) as *const u8), hw_index);
 };
        }
    }
    put_cdm_mgr_refcount();
    return rc;
}

// source line 452
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_handle_error(mut handle: u32) -> i32 {
    let mut hw_index: u32 = 0 as u32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_handle_error\0".as_ptr()) as *const u8), (459 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        rc = ((1 as i32)).wrapping_neg();
        return rc;
    }
    hw_index = ((((handle) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)));
    if ((hw_index) < ((((16 as i32)) as u32))) {
        hw = ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((hw_index) as isize))).device;
        if ((!(hw).is_null()) && ((((*(hw)).hw_ops).process_cmd).is_some())) {
            rc = ((((*(hw)).hw_ops).process_cmd).unwrap_unchecked())((*(hw)).hw_priv, (((5 as i32)) as u32), (((((&raw mut (handle))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_handle_error\0".as_ptr()) as *const u8), (475 as i32), ((b"CDM hw release failed for handle=%x\0".as_ptr()) as *const u8), handle);
 };
            }
        } else {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_handle_error\0".as_ptr()) as *const u8), (478 as i32), ((b"hw idx %d doesn't have release ops\0".as_ptr()) as *const u8), hw_index);
 };
        }
    }
    put_cdm_mgr_refcount();
    return rc;
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_detect_hang_error(mut handle: u32) -> i32 {
    let mut hw_index: u32 = 0 as u32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_detect_hang_error\0".as_ptr()) as *const u8), (494 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        rc = ((1 as i32)).wrapping_neg();
        return rc;
    }
    hw_index = ((((handle) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)));
    if ((hw_index) < ((((16 as i32)) as u32))) {
        hw = ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((hw_index) as isize))).device;
        if ((!(hw).is_null()) && ((((*(hw)).hw_ops).process_cmd).is_some())) {
            rc = ((((*(hw)).hw_ops).process_cmd).unwrap_unchecked())((*(hw)).hw_priv, (((6 as i32)) as u32), (((((&raw mut (handle))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        }
    }
    put_cdm_mgr_refcount();
    return rc;
}

// source line 514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_dump_debug_registers(mut handle: u32) -> i32 {
    let mut hw_index: u32 = 0 as u32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_dump_debug_registers\0".as_ptr()) as *const u8), (521 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        rc = ((1 as i32)).wrapping_neg();
        return rc;
    }
    hw_index = ((((handle) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)));
    if ((hw_index) < ((((16 as i32)) as u32))) {
        hw = ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((hw_index) as isize))).device;
        if ((!(hw).is_null()) && ((((*(hw)).hw_ops).process_cmd).is_some())) {
            rc = ((((*(hw)).hw_ops).process_cmd).unwrap_unchecked())((*(hw)).hw_priv, (((7 as i32)) as u32), (((((&raw mut (handle))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
        }
    }
    put_cdm_mgr_refcount();
    return rc;
}

// source line 540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_intf_register_hw_cdm(mut hw: *mut cam_hw_intf, mut data: *mut cam_cdm_private_dt_data, mut r#type: u32, mut index: *mut u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((((!(!(hw).is_null()))) || ((!(!(data).is_null()))))) || ((!(!(index).is_null())))) {
        return rc;
    }
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_intf_register_hw_cdm\0".as_ptr()) as *const u8), (550 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    mutex_lock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    if ((((r#type) == ((0 as u32)))) && ((!(!(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((0 as i32)) as isize))).device).is_null())))) {
        mutex_lock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((0 as i32)) as isize))).lock)) as *mut mutex));
        ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((0 as i32)) as isize))).device = hw;
        ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((0 as i32)) as isize))).data = data;
        (*(index)) = (cdm_mgr).cdm_count;
        mutex_unlock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((0 as i32)) as isize))).lock)) as *mut mutex));
        { let __lp = ((&raw mut (cdm_mgr).cdm_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        rc = (0 as i32);
    } else {
        if ((((r#type) == ((((1 as i32)) as u32)))) && ((((cdm_mgr).cdm_count) > ((0 as u32))))) {
            mutex_lock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((cdm_mgr).cdm_count) as isize))).lock)) as *mut mutex));
            ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((cdm_mgr).cdm_count) as isize))).device = hw;
            ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((cdm_mgr).cdm_count) as isize))).data = data;
            (*(index)) = (cdm_mgr).cdm_count;
            mutex_unlock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((cdm_mgr).cdm_count) as isize))).lock)) as *mut mutex));
            { let __lp = ((&raw mut (cdm_mgr).cdm_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            rc = (0 as i32);
        } else {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_intf_register_hw_cdm\0".as_ptr()) as *const u8), (574 as i32), ((b"CDM registration failed type=%d count=%d\0".as_ptr()) as *const u8), r#type, (cdm_mgr).cdm_count);
 };
        }
    }
    mutex_unlock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    put_cdm_mgr_refcount();
    return rc;
}

// source line 582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_intf_deregister_hw_cdm(mut hw: *mut cam_hw_intf, mut data: *mut cam_cdm_private_dt_data, mut r#type: u32, mut index: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(hw).is_null()))) || ((!(!(data).is_null())))) {
        return rc;
    }
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_intf_deregister_hw_cdm\0".as_ptr()) as *const u8), (592 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        rc = ((1 as i32)).wrapping_neg();
        return rc;
    }
    mutex_lock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    if ((((((r#type) == ((0 as u32)))) && (((hw) == (((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((0 as i32)) as isize))).device))))) && (((index) == ((0 as u32))))) {
        mutex_lock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((cdm_mgr).cdm_count) as isize))).lock)) as *mut mutex));
        ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((0 as i32)) as isize))).device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
        ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((0 as i32)) as isize))).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_private_dt_data);
        mutex_unlock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset(((cdm_mgr).cdm_count) as isize))).lock)) as *mut mutex));
        rc = (0 as i32);
    } else {
        if ((((r#type) == ((((1 as i32)) as u32)))) && (((hw) == (((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((index) as isize))).device)))) {
            mutex_lock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((index) as isize))).lock)) as *mut mutex));
            ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((index) as isize))).device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
            ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((index) as isize))).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_private_dt_data);
            mutex_unlock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((index) as isize))).lock)) as *mut mutex));
            { let __lp = ((&raw mut (cdm_mgr).cdm_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            rc = (0 as i32);
        } else {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_intf_deregister_hw_cdm\0".as_ptr()) as *const u8), (616 as i32), ((b"CDM Deregistration failed type=%d index=%d\0".as_ptr()) as *const u8), r#type, index);
 };
        }
    }
    mutex_unlock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    put_cdm_mgr_refcount();
    return rc;
}

// source line 624
unsafe extern "C" fn cam_cdm_set_irq_line_test(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    if (get_cdm_mgr_refcount()) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_set_irq_line_test\0".as_ptr()) as *const u8), (630 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    mutex_lock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((cdm_mgr).cdm_count))) { break '__kf_loop_1; }
            if (((!(!(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).device).is_null()))) || ((!(!(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data).is_null())))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_set_irq_line_test\0".as_ptr()) as *const u8), (637 as i32), ((b"invalid node present in index=%d\0".as_ptr()) as *const u8), i);
 };
                continue '__kf_loop_1;
            }
            hw_intf = ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).device;
            if (((*(hw_intf)).hw_ops).test_irq_line).is_some() {
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_set_irq_line_test\0".as_ptr()) as *const u8), (644 as i32), ((b"Testing irq line for CDM at index %d\0".as_ptr()) as *const u8), i);
 };
}
 };
                rc = ((((*(hw_intf)).hw_ops).test_irq_line).unwrap_unchecked())((*(hw_intf)).hw_priv);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_set_irq_line_test\0".as_ptr()) as *const u8), (650 as i32), ((b"[%d] : CDM%d type %d - irq line test failed rc %d\0".as_ptr()) as *const u8), i, (*(hw_intf)).hw_idx, (*(hw_intf)).hw_type, rc);
 };
                } else {
                    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_set_irq_line_test\0".as_ptr()) as *const u8), (654 as i32), ((b"[%d] : CDM%d type %d - irq line test passed\0".as_ptr()) as *const u8), i, (*(hw_intf)).hw_idx, (*(hw_intf)).hw_type);
 };
                }
            } else {
                { cam_print_log((3 as i32), (0 as i32), (2 as i32), ((b"cam_cdm_set_irq_line_test\0".as_ptr()) as *const u8), (657 as i32), ((b"test irq line interface not present for cdm at index %d\0".as_ptr()) as *const u8), i);
 };
            }
        }
    }
    mutex_unlock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    put_cdm_mgr_refcount();
    return rc;
}

// source line 667
unsafe extern "C" fn cam_cdm_get_irq_line_test(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    return (0 as i32);
}

// source line 15
unsafe extern "C" fn cam_cdm_irq_line_test_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%16llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_cdm_get_irq_line_test), Some(cam_cdm_set_irq_line_test), ((b"%16llu\0".as_ptr()) as *const u8));
}

// source line 676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_debugfs_init(mut mgr: *mut cam_cdm_intf_mgr) -> i32 {
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut rc: i32 = 0 as i32;
    if (!(cam_debugfs_available())) {
        return (0 as i32);
    }
    rc = cam_debugfs_create_subdir(((b"cdm\0".as_ptr()) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_debugfs_init\0".as_ptr()) as *const u8), (686 as i32), ((b"DebugFS could not create directory!\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    (*(mgr)).dentry = dbgfileptr;
    debugfs_create_file_full(((b"test_irq_line\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(mgr)).dentry, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_cdm_irq_line_test))) as *const file_operations));
    return (0 as i32);
}

// source line 698
unsafe extern "C" fn cam_cdm_intf_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    rc = cam_cdm_intf_mgr_soc_get_dt_properties(pdev, (((&raw mut (cdm_mgr))) as *mut cam_cdm_intf_mgr));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_intf_component_bind\0".as_ptr()) as *const u8), (706 as i32), ((b"Failed to get dt properties\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    mutex_lock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __mutex_init((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).lock)) as *mut mutex), ((b"&cdm_mgr.nodes[i].lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
            ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_private_dt_data);
            ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).refcount = (0 as u32);
        }
    }
    (cdm_mgr).probe_done = ((1 as i32)) != 0;
    (cdm_mgr).refcount = (0 as i32);
    mutex_unlock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    rc = cam_virtual_cdm_probe(pdev);
    if (rc) != 0 {
        mutex_lock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
        (cdm_mgr).probe_done = ((0 as i32)) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_2; }
                if ((((!(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).device).is_null()) || (!(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data).is_null()))) || (((((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).refcount) != ((0 as u32))))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_intf_component_bind\0".as_ptr()) as *const u8), (727 as i32), ((b"Valid node present in index=%d\0".as_ptr()) as *const u8), i);
 };
                }
                mutex_destroy((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).lock)) as *mut mutex));
                ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_private_dt_data);
                ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).refcount = (0 as u32);
            }
        }
        mutex_unlock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
    }
    cam_cdm_debugfs_init((((&raw mut (cdm_mgr))) as *mut cam_cdm_intf_mgr));
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_intf_component_bind\0".as_ptr()) as *const u8), (738 as i32), ((b"CDM Intf component bound successfully\0".as_ptr()) as *const u8));
 };
}
 };
    return rc;
}

// source line 743
unsafe extern "C" fn cam_cdm_intf_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    '__lbl_end: {
        pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
        if (get_cdm_mgr_refcount()) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_intf_component_unbind\0".as_ptr()) as *const u8), (750 as i32), ((b"CDM intf mgr get refcount failed\0".as_ptr()) as *const u8));
 };
            return;
        }
        if (cam_virtual_cdm_remove(pdev)) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_intf_component_unbind\0".as_ptr()) as *const u8), (755 as i32), ((b"Virtual CDM remove failed\0".as_ptr()) as *const u8));
 };
            return;
        }
        put_cdm_mgr_refcount();
        mutex_lock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
        if (((cdm_mgr).refcount) != ((0 as i32))) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_intf_component_unbind\0".as_ptr()) as *const u8), (763 as i32), ((b"cdm manger refcount not zero %d\0".as_ptr()) as *const u8), (cdm_mgr).refcount);
 };
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
                if ((((!(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).device).is_null()) || (!(((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data).is_null()))) || (((((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).refcount) != ((0 as u32))))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_intf_component_unbind\0".as_ptr()) as *const u8), (770 as i32), ((b"Valid node present in index=%d\0".as_ptr()) as *const u8), i);
 };
                    break '__lbl_end;
                }
                mutex_lock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).lock)) as *mut mutex));
                ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_private_dt_data);
                ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).refcount = (0 as u32);
                mutex_unlock((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).lock)) as *mut mutex));
                mutex_destroy((((&raw mut ((*((((&raw mut (cdm_mgr).nodes)) as *mut cam_cdm_intf_devices)).wrapping_offset((i) as isize))).lock)) as *mut mutex));
            }
        }
        (cdm_mgr).probe_done = ((0 as i32)) != 0;
    } // label: end
    mutex_unlock((((&raw mut (cam_cdm_mgr_lock))) as *mut mutex));
}

// source line 792
unsafe extern "C" fn cam_cdm_intf_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_intf_probe\0".as_ptr()) as *const u8), (796 as i32), ((b"Adding CDM INTF component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_cdm_intf_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_intf_probe\0".as_ptr()) as *const u8), (799 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 804
unsafe extern "C" fn cam_cdm_intf_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_cdm_intf_component_ops))) as *const component_ops));
}

// source line 820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_intf_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (cam_cdm_intf_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_intf_exit_module() {
    platform_driver_unregister((((&raw mut (cam_cdm_intf_driver))) as *mut platform_driver));
}

