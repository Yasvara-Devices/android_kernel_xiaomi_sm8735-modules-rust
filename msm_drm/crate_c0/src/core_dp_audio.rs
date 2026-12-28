// ===========================================================================
// LAYER 1: Module Core Logic — dp_audio
// Source: qcom/opensource/display-drivers/msm/dp/dp_audio.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t20_init_completion"]
    fn init_completion(x: *mut completion);
}

// source line 49
unsafe extern "C" fn dp_audio_get_header(mut catalog: *mut dp_catalog_audio, mut sdp: u32, mut header: u32) -> u32 {
    (*(catalog)).sdp_type = sdp;
    (*(catalog)).sdp_header = header;
    (((*(catalog)).get_header).unwrap_unchecked())(catalog);
    return (*(catalog)).data;
}

// source line 60
unsafe extern "C" fn dp_audio_set_header(mut catalog: *mut dp_catalog_audio, mut data: u32, mut sdp: u32, mut header: u32) {
    (*(catalog)).sdp_type = sdp;
    (*(catalog)).sdp_header = header;
    (*(catalog)).data = data;
    (((*(catalog)).set_header).unwrap_unchecked())(catalog);
}

// source line 71
unsafe extern "C" fn dp_audio_stream_sdp(mut audio: *mut dp_audio_private) {
    let mut catalog: *mut dp_catalog_audio = (*(audio)).catalog;
    let mut value: u32 = 0 as u32;
    let mut new_value: u32 = 0 as u32;
    let mut parity_byte: u8 = 0 as u8;
    value = dp_audio_get_header(catalog, (0 as u32), (0 as u32));
    { let __old = value; let __nv = (__old & ((((65535 as i32)) as u32))); value = __nv; __nv };
    new_value = (((2 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((((new_value) << (((16 as i32)) as u32))) | (((((((parity_byte) as i32)) << (((24 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 1: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 1: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (0 as u32), (0 as u32));
    value = dp_audio_get_header(catalog, (0 as u32), (((1 as i32)) as u32));
    { let __old = value; let __nv = (__old & ((4294901760 as u32))); value = __nv; __nv };
    new_value = (0 as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((new_value) | (((((((parity_byte) as i32)) << (((8 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 2: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 2: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (0 as u32), (((1 as i32)) as u32));
    value = dp_audio_get_header(catalog, (0 as u32), (((2 as i32)) as u32));
    { let __old = value; let __nv = (__old & ((((65535 as i32)) as u32))); value = __nv; __nv };
    new_value = (((*(audio)).channels).wrapping_sub((((1 as i32)) as u32)));
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((((new_value) << (((16 as i32)) as u32))) | (((((((parity_byte) as i32)) << (((24 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 3: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 3: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (0 as u32), (((2 as i32)) as u32));
}

// source line 121
unsafe extern "C" fn dp_audio_timestamp_sdp(mut audio: *mut dp_audio_private) {
    let mut catalog: *mut dp_catalog_audio = (*(audio)).catalog;
    let mut value: u32 = 0 as u32;
    let mut new_value: u32 = 0 as u32;
    let mut parity_byte: u8 = 0 as u8;
    value = dp_audio_get_header(catalog, (((1 as i32)) as u32), (0 as u32));
    { let __old = value; let __nv = (__old & ((((65535 as i32)) as u32))); value = __nv; __nv };
    new_value = (((1 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((((new_value) << (((16 as i32)) as u32))) | (((((((parity_byte) as i32)) << (((24 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 1: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 1: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (((1 as i32)) as u32), (0 as u32));
    value = dp_audio_get_header(catalog, (((1 as i32)) as u32), (((1 as i32)) as u32));
    { let __old = value; let __nv = (__old & ((4294901760 as u32))); value = __nv; __nv };
    new_value = (((23 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((new_value) | (((((((parity_byte) as i32)) << (((8 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 2: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 2: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (((1 as i32)) as u32), (((1 as i32)) as u32));
    value = dp_audio_get_header(catalog, (((1 as i32)) as u32), (((2 as i32)) as u32));
    { let __old = value; let __nv = (__old & ((((65535 as i32)) as u32))); value = __nv; __nv };
    new_value = (((68 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((((new_value) << (((16 as i32)) as u32))) | (((((((parity_byte) as i32)) << (((24 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 3: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 3: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (((1 as i32)) as u32), (((2 as i32)) as u32));
}

// source line 170
unsafe extern "C" fn dp_audio_infoframe_sdp(mut audio: *mut dp_audio_private) {
    let mut catalog: *mut dp_catalog_audio = (*(audio)).catalog;
    let mut value: u32 = 0 as u32;
    let mut new_value: u32 = 0 as u32;
    let mut parity_byte: u8 = 0 as u8;
    value = dp_audio_get_header(catalog, (((2 as i32)) as u32), (0 as u32));
    { let __old = value; let __nv = (__old & ((((65535 as i32)) as u32))); value = __nv; __nv };
    new_value = (((132 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((((new_value) << (((16 as i32)) as u32))) | (((((((parity_byte) as i32)) << (((24 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 1: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 1: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (((2 as i32)) as u32), (0 as u32));
    value = dp_audio_get_header(catalog, (((2 as i32)) as u32), (((1 as i32)) as u32));
    { let __old = value; let __nv = (__old & ((4294901760 as u32))); value = __nv; __nv };
    new_value = (((27 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((new_value) | (((((((parity_byte) as i32)) << (((8 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 2: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 2: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (((2 as i32)) as u32), (((1 as i32)) as u32));
    value = dp_audio_get_header(catalog, (((2 as i32)) as u32), (((2 as i32)) as u32));
    { let __old = value; let __nv = (__old & ((((65535 as i32)) as u32))); value = __nv; __nv };
    new_value = (((68 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((((new_value) << (((16 as i32)) as u32))) | (((((((parity_byte) as i32)) << (((24 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 3: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, new_value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 3: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, new_value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (((2 as i32)) as u32), (((2 as i32)) as u32));
}

// source line 219
unsafe extern "C" fn dp_audio_copy_management_sdp(mut audio: *mut dp_audio_private) {
    let mut catalog: *mut dp_catalog_audio = (*(audio)).catalog;
    let mut value: u32 = 0 as u32;
    let mut new_value: u32 = 0 as u32;
    let mut parity_byte: u8 = 0 as u8;
    value = dp_audio_get_header(catalog, (((3 as i32)) as u32), (0 as u32));
    { let __old = value; let __nv = (__old & ((((65535 as i32)) as u32))); value = __nv; __nv };
    new_value = (((5 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((((new_value) << (((16 as i32)) as u32))) | (((((((parity_byte) as i32)) << (((24 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 1: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 1: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (((3 as i32)) as u32), (0 as u32));
    value = dp_audio_get_header(catalog, (((3 as i32)) as u32), (((1 as i32)) as u32));
    { let __old = value; let __nv = (__old & ((4294901760 as u32))); value = __nv; __nv };
    new_value = (((15 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((new_value) | (((((((parity_byte) as i32)) << (((8 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 2: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 2: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (((3 as i32)) as u32), (((1 as i32)) as u32));
    value = dp_audio_get_header(catalog, (((3 as i32)) as u32), (((2 as i32)) as u32));
    { let __old = value; let __nv = (__old & ((((65535 as i32)) as u32))); value = __nv; __nv };
    new_value = (0 as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((((new_value) << (((16 as i32)) as u32))) | (((((((parity_byte) as i32)) << (((24 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 3: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 3: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (((3 as i32)) as u32), (((2 as i32)) as u32));
}

// source line 268
unsafe extern "C" fn dp_audio_isrc_sdp(mut audio: *mut dp_audio_private) {
    let mut catalog: *mut dp_catalog_audio = (*(audio)).catalog;
    let mut value: u32 = 0 as u32;
    let mut new_value: u32 = 0 as u32;
    let mut parity_byte: u8 = 0 as u8;
    value = dp_audio_get_header(catalog, (((4 as i32)) as u32), (0 as u32));
    { let __old = value; let __nv = (__old & ((((65535 as i32)) as u32))); value = __nv; __nv };
    new_value = (((6 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((((new_value) << (((16 as i32)) as u32))) | (((((((parity_byte) as i32)) << (((24 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 1: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 1: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (((4 as i32)) as u32), (0 as u32));
    value = dp_audio_get_header(catalog, (((4 as i32)) as u32), (((1 as i32)) as u32));
    { let __old = value; let __nv = (__old & ((4294901760 as u32))); value = __nv; __nv };
    new_value = (((15 as i32)) as u32);
    parity_byte = dp_header_get_parity(new_value);
    { let __old = value; let __nv = (__old | (((new_value) | (((((((parity_byte) as i32)) << (((8 as i32)) as u32))) as u32))))); value = __nv; __nv };
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Header Byte 2: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Header Byte 2: value = 0x%x, parity_byte = 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, value, ((parity_byte) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    dp_audio_set_header(catalog, value, (((4 as i32)) as u32), (((1 as i32)) as u32));
}

// source line 303
unsafe extern "C" fn dp_audio_setup_sdp(mut audio: *mut dp_audio_private) {
    if (!((atomic_read((((((&raw mut (*(audio)).session_on)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]session inactive\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]session inactive\n\0".as_ptr()) as *const u8), ((b"dp_audio_setup_sdp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    (*((*(audio)).catalog)).stream_id = (0 as u32);
    (((*((*(audio)).catalog)).config_sdp).unwrap_unchecked())((*(audio)).catalog);
    if (((*((*(audio)).panel)).stream_id) == ((((1 as i32)) as u32))) {
        (*((*(audio)).catalog)).stream_id = (((1 as i32)) as u32);
        (((*((*(audio)).catalog)).config_sdp).unwrap_unchecked())((*(audio)).catalog);
    }
    dp_audio_stream_sdp(audio);
    dp_audio_timestamp_sdp(audio);
    dp_audio_infoframe_sdp(audio);
    dp_audio_copy_management_sdp(audio);
    dp_audio_isrc_sdp(audio);
}

// source line 326
unsafe extern "C" fn dp_audio_setup_acr(mut audio: *mut dp_audio_private) {
    let mut select: u32 = (0 as u32);
    let mut catalog: *mut dp_catalog_audio = (*(audio)).catalog;
    if (!((atomic_read((((((&raw mut (*(audio)).session_on)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]session inactive\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]session inactive\n\0".as_ptr()) as *const u8), ((b"dp_audio_setup_acr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    match ((((*(audio)).dp_audio).bw_code) as i128) {
        6 => '__kf_sw_1: {
            select = (0 as u32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            select = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            select = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            select = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Unknown link rate\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Unknown link rate\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            select = (0 as u32);
            break '__kf_sw_1;
        },
    }
    (*(catalog)).data = select;
    (((*(catalog)).config_acr).unwrap_unchecked())(catalog);
}

// source line 359
unsafe extern "C" fn dp_audio_enable(mut audio: *mut dp_audio_private, mut enable: bool) {
    let mut catalog: *mut dp_catalog_audio = (*(audio)).catalog;
    (*(audio)).engine_on = enable;
    if (!((atomic_read((((((&raw mut (*(audio)).session_on)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]session inactive. enable=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((enable) as i32));
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]session inactive. enable=%d\n\0".as_ptr()) as *const u8), ((b"dp_audio_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((enable) as i32)) };
        }
        return;
    }
    (*(catalog)).data = ((enable) as u32);
    if (((*((*(audio)).panel)).get_panel_on).unwrap_unchecked())((*(audio)).panel) {
        (((*(catalog)).enable).unwrap_unchecked())(catalog);
    }
}

// source line 375
unsafe extern "C" fn dp_audio_get_data(mut pdev: *mut platform_device) -> *mut dp_audio_private {
    let mut ext_data: *mut msm_ext_disp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_data);
    let mut dp_audio: *mut dp_audio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio);
    if (!(!(pdev).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_audio_get_data\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((__kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_audio_private);
    }
    ext_data = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_ext_disp_data);
    if (!(!(ext_data).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid ext disp data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid ext disp data\n\0".as_ptr()) as *const u8), ((b"dp_audio_get_data\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_audio_private);
    }
    dp_audio = (((*(ext_data)).intf_data) as *mut dp_audio);
    if (!(!(dp_audio).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid intf data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid intf data\n\0".as_ptr()) as *const u8), ((b"dp_audio_get_data\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dp_audio_private);
    }
    return { {
}
(((((((dp_audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((312 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_audio_private) };
}

// source line 400
unsafe extern "C" fn dp_audio_info_setup(mut pdev: *mut platform_device, mut params: *mut msm_ext_disp_audio_setup_params) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut audio: *mut dp_audio_private = dp_audio_get_data(pdev);
    if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((audio) as *const core::ffi::c_void))) as i32);
        return rc;
    }
    if (((!(!((*(audio)).panel).is_null()))) || ((!(((*((*(audio)).panel)).get_panel_on).is_some())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid panel data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid panel data\n\0".as_ptr()) as *const u8), ((b"dp_audio_info_setup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        rc = ((22 as i32)).wrapping_neg();
        return rc;
    }
    if ((*(audio)).dp_audio).tui_active {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TUI session active\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TUI session active\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(audio)).ops_lock)) as *mut mutex));
    (*(audio)).channels = (*(params)).num_of_channels;
    if (((*((*(audio)).panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream id: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*((*(audio)).panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream id: %d\n\0".as_ptr()) as *const u8), ((b"dp_audio_info_setup\0".as_ptr()) as *const u8), (*(get_current())).pid, (*((*(audio)).panel)).stream_id) };
        }
        rc = ((22 as i32)).wrapping_neg();
        mutex_unlock((((&raw mut (*(audio)).ops_lock)) as *mut mutex));
        return rc;
    }
    dp_audio_setup_sdp(audio);
    dp_audio_setup_acr(audio);
    dp_audio_enable(audio, ((1 as i32)) != 0);
    mutex_unlock((((&raw mut (*(audio)).ops_lock)) as *mut mutex));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]audio stream configured\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]audio stream configured\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
    return rc;
}

// source line 446
unsafe extern "C" fn dp_audio_get_edid_blk(mut pdev: *mut platform_device, mut blk: *mut msm_ext_disp_audio_edid_blk) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut dp_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio_private);
    let mut edid: *mut sde_edid_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_edid_ctrl);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(blk).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_audio_get_edid_blk\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        audio = dp_audio_get_data(pdev);
        if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((audio) as *const core::ffi::c_void))) as i32);
            break '__lbl_end;
        }
        if (((!(!((*(audio)).panel).is_null()))) || ((!(!((*((*(audio)).panel)).edid_ctrl).is_null())))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid panel data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid panel data\n\0".as_ptr()) as *const u8), ((b"dp_audio_get_edid_blk\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        edid = (*((*(audio)).panel)).edid_ctrl;
        (*(blk)).audio_data_blk = (((&raw mut (*(edid)).audio_data_block)) as *mut u8);
        (*(blk)).audio_data_blk_size = (((*(edid)).adb_size) as u32);
        (*(blk)).spk_alloc_data_blk = (((&raw mut (*(edid)).spkr_alloc_data_block)) as *mut u8);
        (*(blk)).spk_alloc_data_blk_size = (((*(edid)).sadb_size) as u32);
    } // label: end
    return rc;
    0 as i32
}

// source line 481
unsafe extern "C" fn dp_audio_get_cable_status(mut pdev: *mut platform_device, mut vote: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut dp_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio_private);
    '__lbl_end: {
        rc = (0 as i32);
        audio = dp_audio_get_data(pdev);
        if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((audio) as *const core::ffi::c_void))) as i32);
            break '__lbl_end;
        }
        return atomic_read((((((&raw mut (*(audio)).session_on)) as *mut atomic_t)) as *const atomic_t));
    } // label: end
    return rc;
    0 as i32
}

// source line 497
unsafe extern "C" fn dp_audio_get_intf_id(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut dp_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio_private);
    '__lbl_end: {
        rc = (0 as i32);
        audio = dp_audio_get_data(pdev);
        if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((audio) as *const core::ffi::c_void))) as i32);
            break '__lbl_end;
        }
        return (((44 as u32)) as i32);
    } // label: end
    return rc;
    0 as i32
}

// source line 513
unsafe extern "C" fn dp_audio_teardown_done(mut pdev: *mut platform_device) {
    let mut audio: *mut dp_audio_private = dp_audio_get_data(pdev);
    if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
        return;
    }
    if (((!(!((*(audio)).panel).is_null()))) || ((!(((*((*(audio)).panel)).get_panel_on).is_some())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid panel data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid panel data\n\0".as_ptr()) as *const u8), ((b"dp_audio_teardown_done\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if ((*(audio)).dp_audio).tui_active {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]TUI session active\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]TUI session active\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return;
    }
    if (((*((*(audio)).panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[w][%-4d]invalid stream id: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*((*(audio)).panel)).stream_id);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]invalid stream id: %d\n\0".as_ptr()) as *const u8), ((b"dp_audio_teardown_done\0".as_ptr()) as *const u8), (*(get_current())).pid, (*((*(audio)).panel)).stream_id) };
        }
        return;
    }
    mutex_lock((((&raw mut (*(audio)).ops_lock)) as *mut mutex));
    dp_audio_enable(audio, ((0 as i32)) != 0);
    mutex_unlock((((&raw mut (*(audio)).ops_lock)) as *mut mutex));
    atomic_set((((&raw mut (*(audio)).acked)) as *mut atomic_t), (1 as i32));
    complete_all((((&raw mut (*(audio)).hpd_comp)) as *mut completion));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]audio engine disabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]audio engine disabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
    }
}

// source line 547
unsafe extern "C" fn dp_audio_ack_done(mut pdev: *mut platform_device, mut ack: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ack_hpd: i32 = 0 as i32;
    let mut audio: *mut dp_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        audio = dp_audio_get_data(pdev);
        if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((audio) as *const core::ffi::c_void))) as i32);
            break '__lbl_end;
        }
        if (((((ack) as u64)) & ((32 as u64)))) != 0 {
            (*(audio)).ack_enabled = ((if (((((ack) as u64)) & ((16 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]audio ack feature %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if ((((*(audio)).ack_enabled) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]audio ack feature %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if ((((*(audio)).ack_enabled) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
                    } else {
                        (0 as i32);
                    }
                }
            }
            break '__lbl_end;
        }
        if (!((*(audio)).ack_enabled)) {
            break '__lbl_end;
        }
        ack_hpd = ((((((ack) as u64)) & ((1 as u64)))) as i32);
        {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]acknowledging audio (%d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ack_hpd);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]acknowledging audio (%d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ack_hpd);
                } else {
                    (0 as i32);
                }
            }
        }
        if (!((*(audio)).engine_on)) {
            atomic_set((((&raw mut (*(audio)).acked)) as *mut atomic_t), (1 as i32));
            complete_all((((&raw mut (*(audio)).hpd_comp)) as *mut completion));
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 582
unsafe extern "C" fn dp_audio_codec_ready(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut dp_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        audio = dp_audio_get_data(pdev);
        if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_audio_codec_ready\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((__kforge_ptr_err(((audio) as *const core::ffi::c_void))) as i32);
            break '__lbl_end;
        }
        queue_delayed_work((*(audio)).notify_workqueue, (((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work), (((75 as i32)) as u64));
    } // label: end
    return rc;
    0 as i32
}

// source line 600
unsafe extern "C" fn dp_audio_register_ext_disp(mut audio: *mut dp_audio_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pd: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut phandle: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ext: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    let mut ops: *mut msm_ext_disp_audio_codec_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_audio_codec_ops);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        pd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        phandle = ((b"qcom,ext-disp\0".as_ptr()) as *const u8);
        ext = (((&raw mut (*(audio)).ext_audio_data)) as *mut msm_ext_disp_init_data);
        ops = (((&raw mut (*(ext)).codec_ops)) as *mut msm_ext_disp_audio_codec_ops);
        ((*(ext)).codec).r#type = (44 as u32);
        ((*(ext)).codec).ctrl_id = (0 as i32);
        ((*(ext)).codec).stream_id = (((*((*(audio)).panel)).stream_id) as i32);
        (*(ext)).pdev = (*(audio)).pdev;
        (*(ext)).intf_data = (((((&raw mut (*(audio)).dp_audio)) as *mut dp_audio)) as *mut core::ffi::c_void);
        (*(ops)).audio_info_setup = Some(dp_audio_info_setup);
        (*(ops)).get_audio_edid_blk = Some(dp_audio_get_edid_blk);
        (*(ops)).cable_status = Some(dp_audio_get_cable_status);
        (*(ops)).get_intf_id = Some(dp_audio_get_intf_id);
        (*(ops)).teardown_done = Some(dp_audio_teardown_done);
        (*(ops)).acknowledge = Some(dp_audio_ack_done);
        (*(ops)).ready = Some(dp_audio_codec_ready);
        if (!(!(((*((*(audio)).pdev)).dev).of_node).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]cannot find audio dev.of_node\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]cannot find audio dev.of_node\n\0".as_ptr()) as *const u8), ((b"dp_audio_register_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        pd = of_parse_phandle(((((*((*(audio)).pdev)).dev).of_node) as *const device_node), phandle, (0 as i32));
        if (!(!(pd).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]cannot parse %s handle\n\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]cannot parse %s handle\n\0".as_ptr()) as *const u8), ((b"dp_audio_register_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle) };
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(audio)).ext_pdev = of_find_device_by_node(pd);
        if (!(!((*(audio)).ext_pdev).is_null())) {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]cannot find %s pdev\n\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]cannot find %s pdev\n\0".as_ptr()) as *const u8), ((b"dp_audio_register_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle) };
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = msm_ext_disp_register_intf((*(audio)).ext_pdev, ext);
        if (rc) != 0 {
            {
                ipc_logging_context__3 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed to register disp\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to register disp\n\0".as_ptr()) as *const u8), ((b"dp_audio_register_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
    } // label: end
    if !(pd).is_null() {
        of_node_put(pd);
    }
    return rc;
    0 as i32
}

// source line 656
unsafe extern "C" fn dp_audio_deregister_ext_disp(mut audio: *mut dp_audio_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pd: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut phandle: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ext: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        pd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        phandle = ((b"qcom,ext-disp\0".as_ptr()) as *const u8);
        ext = (((&raw mut (*(audio)).ext_audio_data)) as *mut msm_ext_disp_init_data);
        if (!(!(((*((*(audio)).pdev)).dev).of_node).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]cannot find audio dev.of_node\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]cannot find audio dev.of_node\n\0".as_ptr()) as *const u8), ((b"dp_audio_deregister_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        pd = of_parse_phandle(((((*((*(audio)).pdev)).dev).of_node) as *const device_node), phandle, (0 as i32));
        if (!(!(pd).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]cannot parse %s handle\n\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]cannot parse %s handle\n\0".as_ptr()) as *const u8), ((b"dp_audio_deregister_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle) };
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(audio)).ext_pdev = of_find_device_by_node(pd);
        if (!(!((*(audio)).ext_pdev).is_null())) {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]cannot find %s pdev\n\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]cannot find %s pdev\n\0".as_ptr()) as *const u8), ((b"dp_audio_deregister_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid, phandle) };
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = msm_ext_disp_deregister_intf((*(audio)).ext_pdev, ext);
        if (rc) != 0 {
            {
                ipc_logging_context__3 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed to deregister disp\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to deregister disp\n\0".as_ptr()) as *const u8), ((b"dp_audio_deregister_ext_disp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 695
unsafe extern "C" fn dp_audio_notify(mut audio: *mut dp_audio_private, mut state: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ext: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        ext = (((&raw mut (*(audio)).ext_audio_data)) as *mut msm_ext_disp_init_data);
        atomic_set((((&raw mut (*(audio)).acked)) as *mut atomic_t), (0 as i32));
        if (!((((*(ext)).intf_ops).audio_notify).is_some())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]audio notify not defined\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]audio notify not defined\n\0".as_ptr()) as *const u8), ((b"dp_audio_notify\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_end;
        }
        reinit_completion((((&raw mut (*(audio)).hpd_comp)) as *mut completion));
        rc = ((((*(ext)).intf_ops).audio_notify).unwrap_unchecked())((*(audio)).ext_pdev, (((&raw mut (*(ext)).codec)) as *mut msm_ext_disp_codec_id), state);
        if (rc) != 0 {
            break '__lbl_end;
        }
        if (atomic_read((((((&raw mut (*(audio)).acked)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            break '__lbl_end;
        }
        if ((((state) == ((0 as u32)))) && ((!((*(audio)).engine_on)))) {
            break '__lbl_end;
        }
        if ((state) == ((((1 as i32)) as u32))) {
            break '__lbl_end;
        }
        rc = ((wait_for_completion_timeout((((&raw mut (*(audio)).hpd_comp)) as *mut completion), (((1200 as i32)) as u64))) as i32);
        if (!((rc) != 0)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]timeout. state=%d err=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, state, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]timeout. state=%d err=%d\n\0".as_ptr()) as *const u8), ((b"dp_audio_notify\0".as_ptr()) as *const u8), (*(get_current())).pid, state, rc) };
            }
            rc = ((110 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 734
unsafe extern "C" fn dp_audio_config(mut audio: *mut dp_audio_private, mut state: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ext: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        ext = (((&raw mut (*(audio)).ext_audio_data)) as *mut msm_ext_disp_init_data);
        if (((!(!(ext).is_null()))) || ((!((((*(ext)).intf_ops).audio_config).is_some())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]audio_config not defined\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]audio_config not defined\n\0".as_ptr()) as *const u8), ((b"dp_audio_config\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_end;
        }
        if (((*((*(audio)).panel)).stream_id) == ((0 as u32))) {
            rc = ((((*(ext)).intf_ops).audio_config).unwrap_unchecked())((*(audio)).ext_pdev, (((&raw mut (*(ext)).codec)) as *mut msm_ext_disp_codec_id), state);
            if (rc) != 0 {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]failed to config audio, err=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to config audio, err=%d\n\0".as_ptr()) as *const u8), ((b"dp_audio_config\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 759
unsafe extern "C" fn dp_audio_on(mut dp_audio: *mut dp_audio) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut dp_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio_private);
    let mut ext: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(dp_audio).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_audio_on\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        audio = { {
}
(((((((dp_audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((312 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_audio_private) };
        if __kforge_is_err(((audio) as *const core::ffi::c_void)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_audio_on\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        dp_audio_register_ext_disp(audio);
        ext = (((&raw mut (*(audio)).ext_audio_data)) as *mut msm_ext_disp_init_data);
        atomic_set((((&raw mut (*(audio)).session_on)) as *mut atomic_t), (1 as i32));
        rc = dp_audio_config(audio, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = dp_audio_notify(audio, (((1 as i32)) as u32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 795
unsafe extern "C" fn dp_audio_off(mut dp_audio: *mut dp_audio, mut skip_wait: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut dp_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio_private);
    let mut ext: *mut msm_ext_disp_init_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_init_data);
    let mut work_pending: bool = false;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        work_pending = ((0 as i32)) != 0;
        if (!(!(dp_audio).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_audio_off\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        audio = { {
}
(((((((dp_audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((312 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_audio_private) };
        if (!((atomic_read((((((&raw mut (*(audio)).session_on)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]audio already off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]audio already off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            return rc;
        }
        ext = (((&raw mut (*(audio)).ext_audio_data)) as *mut msm_ext_disp_init_data);
        work_pending = cancel_delayed_work_sync((((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work));
        if work_pending {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]pending notification work completed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]pending notification work completed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        if (!(skip_wait)) {
            rc = dp_audio_notify(audio, (0 as u32));
            if (rc) != 0 {
                break '__lbl_end;
            }
        }
        {
            {
                ipc_logging_context__3 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]success\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: end
    dp_audio_config(audio, (0 as u32));
    atomic_set((((&raw mut (*(audio)).session_on)) as *mut atomic_t), (0 as i32));
    (*(audio)).engine_on = ((0 as i32)) != 0;
    dp_audio_deregister_ext_disp(audio);
    return rc;
    0 as i32
}

// source line 838
unsafe extern "C" fn dp_audio_notify_work_fn(mut work: *mut work_struct) {
    let mut audio: *mut dp_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio_private);
    let mut dw: *mut delayed_work = to_delayed_work(work);
    audio = { {
}
(((((((dw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((200 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_audio_private) };
    dp_audio_notify(audio, (((1 as i32)) as u32));
}

// source line 848
unsafe extern "C" fn dp_audio_create_notify_workqueue(mut audio: *mut dp_audio_private) -> i32 {
    (*(audio)).notify_workqueue = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((262408 as i32)) as u32), (1 as i32), ((b"sdm_dp_audio_notify\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((262408 as i32)) as u32), (1 as i32), ((b"sdm_dp_audio_notify\0".as_ptr()) as *mut u8));
}
_res } };
    if IS_ERR_OR_NULL((((*(audio)).notify_workqueue) as *const core::ffi::c_void)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Error creating notify_workqueue\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Error creating notify_workqueue\n\0".as_ptr()) as *const u8), ((b"dp_audio_create_notify_workqueue\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(dp_audio_notify_work_fn);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(audio)).notify_delayed_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 861
unsafe extern "C" fn dp_audio_destroy_notify_workqueue(mut audio: *mut dp_audio_private) {
    if !((*(audio)).notify_workqueue).is_null() {
        destroy_workqueue((*(audio)).notify_workqueue);
    }
}

// source line 867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_audio_get(mut pdev: *mut platform_device, mut panel: *mut dp_panel, mut catalog: *mut dp_catalog_audio) -> *mut dp_audio {
    let mut rc: i32 = 0 as i32;
    let mut audio: *mut dp_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio_private);
    let mut dp_audio: *mut dp_audio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        '__lbl_error_notify_workqueue: {
            rc = (0 as i32);
            if (((((!(!(pdev).is_null()))) || ((!(!(panel).is_null()))))) || ((!(!(catalog).is_null())))) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_audio_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            audio = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (352u64), (3264 as u32))) as *mut dp_audio_private);
            if (!(!(audio).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            rc = dp_audio_create_notify_workqueue(audio);
            if (rc) != 0 {
                break '__lbl_error_notify_workqueue;
            }
            init_completion((((&raw mut (*(audio)).hpd_comp)) as *mut completion));
            (*(audio)).pdev = pdev;
            (*(audio)).panel = panel;
            (*(audio)).catalog = catalog;
            atomic_set((((&raw mut (*(audio)).acked)) as *mut atomic_t), (0 as i32));
            dp_audio = (((&raw mut (*(audio)).dp_audio)) as *mut dp_audio);
            {
                __mutex_init((((&raw mut (*(audio)).ops_lock)) as *mut mutex), ((b"&audio->ops_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            (*(dp_audio)).on = Some(dp_audio_on);
            (*(dp_audio)).off = Some(dp_audio_off);
            (((*(catalog)).init).unwrap_unchecked())(catalog);
            return dp_audio;
        } // label: error_notify_workqueue
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((audio) as *const core::ffi::c_void));
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_audio);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio)
}

// source line 916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_audio_put(mut dp_audio: *mut dp_audio) {
    let mut audio: *mut dp_audio_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_audio_private);
    if (!(!(dp_audio).is_null())) {
        return;
    }
    audio = { {
}
(((((((dp_audio) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((312 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_audio_private) };
    mutex_destroy((((&raw mut (*(audio)).ops_lock)) as *mut mutex));
    dp_audio_destroy_notify_workqueue(audio);
    devm_kfree((((&raw mut (*((*(audio)).pdev)).dev)) as *mut device), ((audio) as *const core::ffi::c_void));
}

