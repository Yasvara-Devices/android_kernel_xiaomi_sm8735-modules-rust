// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_hang_event
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hang_event.c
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
    pub static mut hdd_recovery_notifier: qdf_notif_block = unsafe { { let mut __init: qdf_notif_block = core::mem::zeroed();
__init.notif_block.notifier_call = Some(wlan_hdd_recovery_notifier_call);
__init } };
}
use __globals::hdd_recovery_notifier;

// source line 40
unsafe extern "C" fn wlan_hdd_recovery_notifier_call(mut block: *mut notifier_block, mut state: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut notif_block: *mut qdf_notif_block = { {
}
(((((((block) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_notif_block) };
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut hdd_hang_data: *mut qdf_notifer_data = ((data) as *mut qdf_notifer_data);
    let mut hdd_buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut total_len: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cmd: *mut hdd_hang_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_hang_event_fixed_param);
    let mut cmd_scan: *mut hdd_scan_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_scan_fixed_param);
    let mut dbgid: u32 = (((4 as i32)) as u32);
    if (!(!(data).is_null())) {
        return (32768 as i32);
    }
    hdd_ctx = (((*(notif_block)).priv_data) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return (32768 as i32);
    }
    if ((state) == ((((5 as i32)) as u64))) {
        total_len = (((16u64)) as u32);
        hdd_buf_ptr = ((*(hdd_hang_data)).hang_data).wrapping_offset(((*(hdd_hang_data)).offset) as isize);
        if (((((*(hdd_hang_data)).offset).wrapping_add(total_len))) > ((((195 as i32)) as u32))) {
            return (32768 as i32);
        }
        cmd_scan = ((hdd_buf_ptr) as *mut hdd_scan_fixed_param);
        (*((((&raw mut (*(cmd_scan)).tlv_header)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((526 as i32)) as u16);
        core::ptr::write_unaligned(((&raw mut (*(cmd_scan)).last_scan_reject_vdev_id)) as *mut u8, (*(hdd_ctx)).last_scan_reject_vdev_id);
        core::ptr::write_unaligned(((&raw mut (*(cmd_scan)).last_scan_reject_reason)) as *mut u32, (*(hdd_ctx)).last_scan_reject_reason);
        core::ptr::write_unaligned(((&raw mut (*(cmd_scan)).scan_reject_cnt)) as *mut u8, (*(hdd_ctx)).scan_reject_cnt);
        { let __lp = ((&raw mut (*(hdd_hang_data)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(total_len); *__lp = __nv; __nv };
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_recovery_notifier_call\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_recovery_notifier_call\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((6 as i32)) as u32), ((b"wlan_hdd_recovery_notifier_call\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                hdd_adapter_dev_put_debug(adapter, dbgid);
                continue '__kf_loop_1;
            }
            total_len = (((6u64)) as u32);
            hdd_buf_ptr = ((*(hdd_hang_data)).hang_data).wrapping_offset(((*(hdd_hang_data)).offset) as isize);
            if (((((*(hdd_hang_data)).offset).wrapping_add(total_len))) > ((((195 as i32)) as u32))) {
                __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"wlan_hdd_recovery_notifier_call\0".as_ptr()) as *const u8));
                hdd_adapter_dev_put_debug(adapter, dbgid);
                if !(next_adapter).is_null() {
                    hdd_adapter_dev_put_debug(next_adapter, dbgid);
                }
                return (32768 as i32);
            }
            cmd = ((hdd_buf_ptr) as *mut hdd_hang_event_fixed_param);
            (*((((&raw mut (*(cmd)).tlv_header)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((260 as i32)) as u16);
            core::ptr::write_unaligned(((&raw mut (*(cmd)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
            core::ptr::write_unaligned(((&raw mut (*(cmd)).vdev_opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
            core::ptr::write_unaligned(((&raw mut (*(cmd)).vdev_state)) as *mut u8, ((wlan_vdev_mlme_get_state(vdev)) as u8));
            core::ptr::write_unaligned(((&raw mut (*(cmd)).vdev_substate)) as *mut u8, ((wlan_vdev_mlme_get_substate(vdev)) as u8));
            { let __lp = ((&raw mut (*(hdd_hang_data)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(total_len); *__lp = __nv; __nv };
            __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"wlan_hdd_recovery_notifier_call\0".as_ptr()) as *const u8));
            hdd_adapter_dev_put_debug(adapter, dbgid);
        }
    }
    return (1 as i32);
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_hang_event_notifier_register(mut hdd_ctx: *mut hdd_context) -> u32 {
    (hdd_recovery_notifier).priv_data = ((hdd_ctx) as *mut core::ffi::c_void);
    return qdf_hang_event_register_notifier((((&raw mut (hdd_recovery_notifier))) as *mut qdf_notif_block));
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_hang_event_notifier_unregister() -> u32 {
    return qdf_hang_event_unregister_notifier((((&raw mut (hdd_recovery_notifier))) as *mut qdf_notif_block));
}

