// ===========================================================================
// LAYER 1: Module Core Logic — mac_init_api
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/legacy/src/system/src/mac_init_api.c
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
    pub static mut global_mac_context: mac_context = unsafe { core::mem::zeroed() };
}
use __globals::global_mac_context;

// source line 62
#[inline(always)]
unsafe extern "C" fn mac_allocate_context_buffer() -> *mut mac_context {
    return (((&raw mut (global_mac_context))) as *mut mac_context);
}

// source line 67
#[inline(always)]
unsafe extern "C" fn mac_free_context_buffer() {
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_start(mut mac_handle: *mut opaque_mac_handle, mut params: *mut mac_start_params) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut mac: *mut mac_context = MAC_CONTEXT(mac_handle);
    if (((!(!(mac).is_null()))) || ((!(!(params).is_null())))) {
        {
            {
            }
        }
        status = (((16 as i32)) as u32);
        return status;
    }
    (*(mac)).gDriverType = (*(params)).driver_type;
    if (((*(mac)).gDriverType) != ((((1 as i32)) as u32))) {
        status = pe_start(mac);
    }
    return status;
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_stop(mut mac_handle: *mut opaque_mac_handle) -> u32 {
    let mut mac: *mut mac_context = MAC_CONTEXT(mac_handle);
    pe_stop(mac);
    return (0 as u32);
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_open(mut psoc: *mut wlan_objmgr_psoc, mut mac_handle: *mut *mut opaque_mac_handle, mut hdd_handle: *mut opaque_hdd_handle, mut cds_cfg: *mut cds_config_info) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut status: u32 = 0 as u32;
    let mut mlme_ext_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    '__lbl_free_mac_context: {
        '__lbl_release_psoc_ref: {
            {
                if (!(!(mac_handle).is_null())) {
                }
            }
            if (!(!(mac_handle).is_null())) {
                return (((16 as i32)) as u32);
            }
            mac = mac_allocate_context_buffer();
            if (!(!(mac).is_null())) {
                return (((2 as i32)) as u32);
            }
            (*(mac)).hdd_handle = hdd_handle;
            status = wlan_objmgr_psoc_try_get_ref(psoc, (((7 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC get ref failure\0".as_ptr()) as *const u8), ((b"mac_open\0".as_ptr()) as *const u8));
                break '__lbl_free_mac_context;
            }
            (*(mac)).psoc = psoc;
            mlme_ext_obj = wlan_psoc_mlme_get_ext_hdl(psoc);
            if (!(!(mlme_ext_obj).is_null())) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"mac_open\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_release_psoc_ref;
            }
            (*(mac)).mlme_cfg = (((&raw mut (*(mlme_ext_obj)).cfg)) as *mut wlan_mlme_cfg);
            (*(mac_handle)) = MAC_HANDLE(mac);
            if ((*(cds_cfg)).driver_type) != 0 {
                (*(mac)).gDriverType = (((1 as i32)) as u32);
            }
            sys_init_globals(mac);
            (*(mac)).mgmtSeqNum = (((2047 as i32)) as u16);
            (*(mac)).he_sgi_ltf_cfg_bit_mask = (((3847 as i32)) as u32);
            (*(mac)).is_usr_cfg_amsdu_enabled = ((1 as i32)) != 0;
            status = pe_open(mac, cds_cfg);
            if (((0 as u32)) != (status)) {
                {
                }
                break '__lbl_release_psoc_ref;
            }
            return (0 as u32);
        } // label: release_psoc_ref
        wlan_objmgr_psoc_release_ref(psoc, (((7 as i32)) as u32));
    } // label: free_mac_context
    mac_free_context_buffer();
    return status;
    0 as u32
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_close(mut mac_handle: *mut opaque_mac_handle) -> u32 {
    let mut mac: *mut mac_context = MAC_CONTEXT(mac_handle);
    if (!(!(mac).is_null())) {
        return (((16 as i32)) as u32);
    }
    pe_close(mac);
    if !((*(mac)).pdev).is_null() {
        wlan_objmgr_pdev_release_ref((*(mac)).pdev, (((7 as i32)) as u32));
        (*(mac)).pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    }
    wlan_objmgr_psoc_release_ref((*(mac)).psoc, (((7 as i32)) as u32));
    (*(mac)).mlme_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_cfg);
    (*(mac)).psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    qdf_mem_zero(((mac) as *mut core::ffi::c_void), (((21576u64)) as u32));
    mac_free_context_buffer();
    return (0 as u32);
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_register_session_open_close_cb(mut mac_handle: *mut opaque_mac_handle, mut close_session: Option<unsafe extern "C" fn(u8) -> u32>, mut callback: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, *mut csr_roam_info, u32, u32) -> u32>) {
    let mut mac: *mut mac_context = MAC_CONTEXT(mac_handle);
    (*(mac)).session_close_cb = close_session;
    (*(mac)).session_roam_complete_cb = callback;
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_register_bcn_report_send_cb(mut mac: *mut mac_context, mut cb: Option<unsafe extern "C" fn(*mut opaque_hdd_handle, *mut wlan_beacon_report) -> u32>) {
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC\0".as_ptr()) as *const u8), ((b"mac_register_bcn_report_send_cb\0".as_ptr()) as *const u8));
        return;
    }
    ((*(mac)).lim).sme_bcn_rcv_callback = cb;
}

