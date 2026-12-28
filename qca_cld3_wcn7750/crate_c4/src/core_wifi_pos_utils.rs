// ===========================================================================
// LAYER 1: Module Core Logic — wifi_pos_utils
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/src/wifi_pos_utils.c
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
    pub static mut psoc_ptr_lock: qdf_spinlock = unsafe { core::mem::zeroed() };
    pub static mut wifi_pos_psoc_obj: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
}
use __globals::psoc_ptr_lock;
use __globals::wifi_pos_psoc_obj;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wifi_pos_get_psoc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wifi_pos_get_psoc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wifi_pos_get_psoc_priv_obj: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wifi_pos_get_psoc_priv_obj ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wifi_pos_get_vdev_priv_obj: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wifi_pos_get_vdev_priv_obj ; .previous");

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_lock_init() {
    qdf_spinlock_create((((&raw mut (psoc_ptr_lock))) as *mut qdf_spinlock), ((b"wifi_pos_lock_init\0".as_ptr()) as *const u8), (50 as i32));
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_lock_deinit() {
    qdf_spinlock_destroy((((&raw mut (psoc_ptr_lock))) as *mut qdf_spinlock));
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_get_psoc() -> *mut wlan_objmgr_psoc {
    let mut tmp: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    qdf_spin_lock_bh((((&raw mut (psoc_ptr_lock))) as *mut qdf_spinlock), ((b"wifi_pos_get_psoc\0".as_ptr()) as *const u8));
    tmp = wifi_pos_psoc_obj;
    qdf_spin_unlock_bh((((&raw mut (psoc_ptr_lock))) as *mut qdf_spinlock));
    return tmp;
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_set_psoc(mut psoc: *mut wlan_objmgr_psoc) {
    let mut tmp: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    qdf_spin_lock_bh((((&raw mut (psoc_ptr_lock))) as *mut qdf_spinlock), ((b"wifi_pos_set_psoc\0".as_ptr()) as *const u8));
    tmp = wifi_pos_psoc_obj;
    if (!(!(wifi_pos_psoc_obj).is_null())) {
        wifi_pos_psoc_obj = psoc;
    }
    qdf_spin_unlock_bh((((&raw mut (psoc_ptr_lock))) as *mut qdf_spinlock));
    if !(tmp).is_null() {
        qdf_trace_msg((((37 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: global psoc obj already set\0".as_ptr()) as *const u8), ((b"wifi_pos_set_psoc\0".as_ptr()) as *const u8));
    }
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_clear_psoc() {
    let mut tmp: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    qdf_spin_lock_bh((((&raw mut (psoc_ptr_lock))) as *mut qdf_spinlock), ((b"wifi_pos_clear_psoc\0".as_ptr()) as *const u8));
    tmp = wifi_pos_psoc_obj;
    if !(wifi_pos_psoc_obj).is_null() {
        wifi_pos_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    }
    qdf_spin_unlock_bh((((&raw mut (psoc_ptr_lock))) as *mut qdf_spinlock));
    if (!(!(tmp).is_null())) {
        qdf_trace_msg((((37 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: global psoc obj already cleared\0".as_ptr()) as *const u8), ((b"wifi_pos_clear_psoc\0".as_ptr()) as *const u8));
    }
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_get_psoc_priv_obj(mut psoc: *mut wlan_objmgr_psoc) -> *mut wifi_pos_psoc_priv_obj {
    let mut obj: *mut wifi_pos_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((9 as i32)) as u32))) as *mut wifi_pos_psoc_priv_obj);
    return obj;
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wifi_pos_get_vdev_priv_obj(mut vdev: *mut wlan_objmgr_vdev) -> *mut wifi_pos_vdev_priv_obj {
    let mut vdev_obj: *mut wifi_pos_vdev_priv_obj = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((9 as i32)) as u32))) as *mut wifi_pos_vdev_priv_obj);
    return vdev_obj;
}

