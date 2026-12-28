// ===========================================================================
// LAYER 1: Module Core Logic — hdcp_qseecom
// Source: qcom/opensource/securemsm-kernel/hdcp/hdcp_qseecom.c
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
    #[unsafe(no_mangle)]
    pub static mut hdcp_errors: [*const u8; 68] = unsafe { { let mut __init: [*const u8; 68] = core::mem::zeroed();
__init[0] = ((b"HDCP_SUCCESS\0".as_ptr()) as *const u8);
__init[1] = ((b"HDCP_FAIL\0".as_ptr()) as *const u8);
__init[2] = ((b"HDCP_BAD_PARAM\0".as_ptr()) as *const u8);
__init[3] = ((b"HDCP_DEVICE_TYPE_UNSUPPORTED\0".as_ptr()) as *const u8);
__init[4] = ((b"HDCP_INVALID_COMMAND\0".as_ptr()) as *const u8);
__init[5] = ((b"HDCP_INVALID_COMMAND_HANDLE\0".as_ptr()) as *const u8);
__init[6] = ((b"HDCP_ERROR_SIZE_IN\0".as_ptr()) as *const u8);
__init[7] = ((b"HDCP_ERROR_SIZE_OUT\0".as_ptr()) as *const u8);
__init[8] = ((b"HDCP_DATA_SIZE_INSUFFICIENT\0".as_ptr()) as *const u8);
__init[9] = ((b"HDCP_UNSUPPORTED_RX_VERSION\0".as_ptr()) as *const u8);
__init[10] = ((b"HDCP_WRONG_RX_CAPAB_MASK\0".as_ptr()) as *const u8);
__init[11] = ((b"HDCP_WRONG_RX_RSVD\0".as_ptr()) as *const u8);
__init[12] = ((b"HDCP_WRONG_RX_HDCP_CAPABLE\0".as_ptr()) as *const u8);
__init[13] = ((b"HDCP_RSA_SIGNATURE_VERIFY_FAILED\0".as_ptr()) as *const u8);
__init[14] = ((b"HDCP_VERIFY_H_PRIME_FAILED\0".as_ptr()) as *const u8);
__init[15] = ((b"HDCP_LC_FAILED\0".as_ptr()) as *const u8);
__init[16] = ((b"HDCP_MESSAGE_TIMEOUT\0".as_ptr()) as *const u8);
__init[17] = ((b"HDCP_COUNTER_ROLL_OVER\0".as_ptr()) as *const u8);
__init[18] = ((b"HDCP_WRONG_RXINFO_RSVD\0".as_ptr()) as *const u8);
__init[19] = ((b"HDCP_RXINFO_MAX_DEVS\0".as_ptr()) as *const u8);
__init[20] = ((b"HDCP_RXINFO_MAX_CASCADE\0".as_ptr()) as *const u8);
__init[21] = ((b"HDCP_WRONG_INITIAL_SEQ_NUM_V\0".as_ptr()) as *const u8);
__init[22] = ((b"HDCP_SEQ_NUM_V_ROLL_OVER\0".as_ptr()) as *const u8);
__init[23] = ((b"HDCP_WRONG_SEQ_NUM_V\0".as_ptr()) as *const u8);
__init[24] = ((b"HDCP_VERIFY_V_FAILED\0".as_ptr()) as *const u8);
__init[25] = ((b"HDCP_RPT_METHOD_INVOKED\0".as_ptr()) as *const u8);
__init[26] = ((b"HDCP_RPT_STRM_LEN_WRONG\0".as_ptr()) as *const u8);
__init[27] = ((b"HDCP_VERIFY_STRM_M_FAILED\0".as_ptr()) as *const u8);
__init[28] = ((b"HDCP_TRANSMITTER_NOT_FOUND\0".as_ptr()) as *const u8);
__init[29] = ((b"HDCP_SESSION_NOT_FOUND\0".as_ptr()) as *const u8);
__init[30] = ((b"HDCP_MAX_SESSION_EXCEEDED\0".as_ptr()) as *const u8);
__init[31] = ((b"HDCP_MAX_CONNECTION_EXCEEDED\0".as_ptr()) as *const u8);
__init[32] = ((b"HDCP_MAX_STREAMS_EXCEEDED\0".as_ptr()) as *const u8);
__init[33] = ((b"HDCP_MAX_DEVICES\0".as_ptr()) as *const u8);
__init[34] = ((b"HDCP_ALLOC_FAILED\0".as_ptr()) as *const u8);
__init[35] = ((b"HDCP_CONNECTION_NOT_FOUND\0".as_ptr()) as *const u8);
__init[36] = ((b"HDCP_HASH_FAILED\0".as_ptr()) as *const u8);
__init[37] = ((b"HDCP_BN_FAILED\0".as_ptr()) as *const u8);
__init[38] = ((b"HDCP_ENCRYPT_KM_FAILED\0".as_ptr()) as *const u8);
__init[39] = ((b"HDCP_DECRYPT_KM_FAILED\0".as_ptr()) as *const u8);
__init[40] = ((b"HDCP_HMAC_FAILED\0".as_ptr()) as *const u8);
__init[41] = ((b"HDCP_GET_RANDOM_FAILED\0".as_ptr()) as *const u8);
__init[42] = ((b"HDCP_INVALID_KEY_HEADER\0".as_ptr()) as *const u8);
__init[43] = ((b"HDCP_INVALID_KEY_LC_HASH\0".as_ptr()) as *const u8);
__init[44] = ((b"HDCP_INVALID_KEY_HASH\0".as_ptr()) as *const u8);
__init[45] = ((b"HDCP_KEY_WRITE_FAILED\0".as_ptr()) as *const u8);
__init[46] = ((b"HDCP_KEY_READ_FAILED\0".as_ptr()) as *const u8);
__init[47] = ((b"HDCP_KEY_DECRYPT_FAILED\0".as_ptr()) as *const u8);
__init[48] = ((b"HDCP_TEST_KEY_ON_SECURE_DEVICE\0".as_ptr()) as *const u8);
__init[49] = ((b"HDCP_KEY_VERSION_UNSUPPORTED\0".as_ptr()) as *const u8);
__init[50] = ((b"HDCP_RXID_NOT_FOUND\0".as_ptr()) as *const u8);
__init[51] = ((b"HDCP_STORAGE_INIT_FAILED\0".as_ptr()) as *const u8);
__init[52] = ((b"HDCP_STORAGE_FILE_OPEN_FAILED\0".as_ptr()) as *const u8);
__init[53] = ((b"HDCP_STORAGE_FILE_READ_FAILED\0".as_ptr()) as *const u8);
__init[54] = ((b"HDCP_STORAGE_FILE_WRITE_FAILED\0".as_ptr()) as *const u8);
__init[55] = ((b"HDCP_STORAGE_ID_UNSUPPORTED\0".as_ptr()) as *const u8);
__init[56] = ((b"HDCP_MUTUAL_EXCLUSIVE_DEVICE_PRESENT\0".as_ptr()) as *const u8);
__init[57] = ((b"HDCP_INVALID_STATE\0".as_ptr()) as *const u8);
__init[58] = ((b"HDCP_CONFIG_READ_FAILED\0".as_ptr()) as *const u8);
__init[59] = ((b"HDCP_OPEN_TZ_SERVICE_FAILED\0".as_ptr()) as *const u8);
__init[60] = ((b"HDCP_HW_CLOCK_OFF\0".as_ptr()) as *const u8);
__init[61] = ((b"HDCP_SET_HW_KEY_FAILED\0".as_ptr()) as *const u8);
__init[62] = ((b"HDCP_CLEAR_HW_KEY_FAILED\0".as_ptr()) as *const u8);
__init[63] = ((b"HDCP_GET_CONTENT_LEVEL_FAILED\0".as_ptr()) as *const u8);
__init[64] = ((b"HDCP_STREAMID_INUSE\0".as_ptr()) as *const u8);
__init[65] = ((b"HDCP_STREAM_NOT_FOUND\0".as_ptr()) as *const u8);
__init[66] = ((b"HDCP_FORCE_ENCRYPTION_FAILED\0".as_ptr()) as *const u8);
__init[67] = ((b"HDCP_STREAMNUMBER_INUSE\0".as_ptr()) as *const u8);
__init } };
    pub static mut qseecom_handle_g: *mut qseecom_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
    pub static mut hdcpsrm_qseecom_handle_g: *mut qseecom_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
    pub static mut hdcp2_app_started: i32 = 0 as i32;
    pub static mut hdcp1_qseecom_handle_g: *mut qseecom_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
    pub static mut hdcp1_app_started: i32 = 0 as i32;
    pub static mut qseecomd_down: bool = false;
}
pub use __globals::hdcp_errors;
use __globals::qseecom_handle_g;
use __globals::hdcpsrm_qseecom_handle_g;
use __globals::hdcp2_app_started;
use __globals::hdcp1_qseecom_handle_g;
use __globals::hdcp1_app_started;
use __globals::qseecomd_down;

// source line 150
unsafe extern "C" fn hdcp_cmd_status_to_str(mut err: u32) -> *const u8 {
    let mut len: i32 = (((68 as u64)) as i32);
    if ((((err) >= ((0 as u32)))) && (((err) < (((len) as u32))))) {
        return (*((((&raw mut (hdcp_errors))) as *mut *const u8)).wrapping_offset((err) as isize));
    } else {
        return ((b"\0".as_ptr()) as *const u8);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 160
unsafe extern "C" fn hdcp1_app_load(mut handle: *mut hdcp1_qsee_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        if (!(!(hdcp1_qseecom_handle_g).is_null())) {
            rc = qseecom_start_app((((&raw mut (hdcp1_qseecom_handle_g))) as *mut *mut qseecom_handle), (*(handle)).app_name, (((4096 as i32)) as u32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013%s app load failed (%d)\n\0".as_ptr()) as *const u8), (*(handle)).app_name, rc) };
                break '__lbl_error;
            }
        }
        (*(handle)).qseecom_handle = hdcp1_qseecom_handle_g;
        { let __old = hdcp1_app_started; let __nv = (__old).wrapping_add(1); hdcp1_app_started = __nv; __old };
        rc = qseecom_start_app((((&raw mut (*(handle)).hdcpops_handle)) as *mut *mut qseecom_handle), ((b"ops\0".as_ptr()) as *mut u8), (((4096 as i32)) as u32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x014%s app load failed (%d)\n\0".as_ptr()) as *const u8), ((b"ops\0".as_ptr()) as *mut u8), rc) };
            (*(handle)).hdcpops_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
        }
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 194
unsafe extern "C" fn hdcp1_app_unload(mut handle: *mut hdcp1_qsee_handle) {
    let mut rc: i32 = (0 as i32);
    if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
        { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
        return;
    }
    if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x014%s app not loaded\n\0".as_ptr()) as *const u8), (*(handle)).app_name) };
        return;
    }
    if !((*(handle)).hdcpops_handle).is_null() {
        rc = qseecom_shutdown_app((((&raw mut (*(handle)).hdcpops_handle)) as *mut *mut qseecom_handle));
        if (rc) != 0 {
            { {
}
_printk(((b"\x014%s app unload failed (%d)\n\0".as_ptr()) as *const u8), ((b"ops\0".as_ptr()) as *mut u8), rc) };
        }
    }
    { let __old = hdcp1_app_started; let __nv = (__old).wrapping_sub(1); hdcp1_app_started = __nv; __old };
    if (!((hdcp1_app_started) != 0)) {
        rc = qseecom_shutdown_app((((&raw mut (hdcp1_qseecom_handle_g))) as *mut *mut qseecom_handle));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s app unload failed (%d)\n\0".as_ptr()) as *const u8), (*(handle)).app_name, rc) };
            return;
        }
        hdcp1_qseecom_handle_g = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
    }
    (*(handle)).qseecom_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
    { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
    (0 as i32);
}

// source line 231
unsafe extern "C" fn hdcp1_set_key(mut hdcp1_handle: *mut hdcp1_qsee_handle, mut aksv_msb: *mut u32, mut aksv_lsb: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut key_set_req: *mut hdcp1_key_set_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_key_set_req);
    let mut key_set_rsp: *mut hdcp1_key_set_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_key_set_rsp);
    let mut handle: *mut qseecom_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
    if ((((aksv_msb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))) || (((aksv_lsb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) {
        { {
}
_printk(((b"\x013invalid aksv\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(hdcp1_handle).is_null()))) || ((!(!((*(hdcp1_handle)).qseecom_handle).is_null())))) {
        { {
}
_printk(((b"\x013invalid HDCP 1.x handle\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(hdcp1_handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013%s app not loaded\n\0".as_ptr()) as *const u8), (*(hdcp1_handle)).app_name) };
        return ((22 as i32)).wrapping_neg();
    }
    handle = (*(hdcp1_handle)).qseecom_handle;
    key_set_req = (((*(handle)).sbuf) as *mut hdcp1_key_set_req);
    core::ptr::write_unaligned(((&raw mut (*(key_set_req)).commandid)) as *mut u32, (((202 as i32)) as u32));
    key_set_rsp = ((((*(handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp1_key_set_rsp);
    rc = qseecom_send_command(handle, ((key_set_req) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((key_set_rsp) as *mut core::ffi::c_void), (((64 as u64)) as u32));
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013qseecom cmd failed err=%d\n\0".as_ptr()) as *const u8), rc) };
        return ((126 as i32)).wrapping_neg();
    }
    rc = ((core::ptr::read_unaligned(((&raw mut (*(key_set_rsp)).ret)) as *const u32)) as i32);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013set key cmd failed, rsp=%d\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(key_set_rsp)).ret)) as *const u32)) };
        return ((126 as i32)).wrapping_neg();
    }
    (*(aksv_msb)) = (((((((((((((*((((&raw mut (*(key_set_rsp)).ksv)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*((((&raw mut (*(key_set_rsp)).ksv)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(key_set_rsp)).ksv)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*((((&raw mut (*(key_set_rsp)).ksv)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)))) as u32);
    (*(aksv_lsb)) = (((((((((((((*((((&raw mut (*(key_set_rsp)).ksv)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*((((&raw mut (*(key_set_rsp)).ksv)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (*(key_set_rsp)).ksv)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*((((&raw mut (*(key_set_rsp)).ksv)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)))) as u32);
    rc = hdcp1_validate_aksv((*(aksv_msb)), (*(aksv_lsb)));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013aksv validation failed (%d)\n\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    return (0 as i32);
}

// source line 291
unsafe extern "C" fn hdcp1_verify_key(mut hdcp1_handle: *mut hdcp1_qsee_handle) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut key_verify_req: *mut hdcp1_key_verify_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_key_verify_req);
    let mut key_verify_rsp: *mut hdcp1_key_verify_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_key_verify_rsp);
    let mut handle: *mut qseecom_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
    if (((!(!(hdcp1_handle).is_null()))) || ((!(!((*(hdcp1_handle)).qseecom_handle).is_null())))) {
        { {
}
_printk(((b"\x013invalid HDCP 1.x handle\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(hdcp1_handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013%s app not loaded\n\0".as_ptr()) as *const u8), (*(hdcp1_handle)).app_name) };
        return ((22 as i32)).wrapping_neg();
    }
    handle = (*(hdcp1_handle)).qseecom_handle;
    key_verify_req = (((*(handle)).sbuf) as *mut hdcp1_key_verify_req);
    core::ptr::write_unaligned(((&raw mut (*(key_verify_req)).commandid)) as *mut u32, (((204 as i32)) as u32));
    key_verify_rsp = ((((*(handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp1_key_verify_rsp);
    rc = qseecom_send_command(handle, ((key_verify_req) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((key_verify_rsp) as *mut core::ffi::c_void), (((64 as u64)) as u32));
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013command HDCP1_KEY_VERIFY failed (%d)\n\0".as_ptr()) as *const u8), rc) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = ((core::ptr::read_unaligned(((&raw mut (*(key_verify_rsp)).ret)) as *const u32)) as i32);
    if ((rc) == (((4103 as i32)).wrapping_neg())) {
        qseecomd_down = ((1 as i32)) != 0;
    } else {
        qseecomd_down = ((0 as i32)) != 0;
    }
    if (rc) != 0 {
        { {
}
_printk(((b"\x013key_verify failed, rsp=%d\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(key_verify_rsp)).ret)) as *const u32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    return (0 as i32);
}

// source line 342
unsafe extern "C" fn hdcp2_app_unload(mut handle: *mut hdcp2_qsee_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req_buf: *mut hdcp_deinit_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_deinit_req);
    let mut rsp_buf: *mut hdcp_deinit_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_deinit_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_deinit_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_deinit_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"deinit\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_deinit_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_deinit_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4108 as i32)) as u32));
        { let __old = hdcp2_app_started; let __nv = (__old).wrapping_sub(1); hdcp2_app_started = __nv; __old };
        if (!((hdcp2_app_started) != 0)) {
            { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"deinit\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
            rc = qseecom_shutdown_app((((&raw mut (*(handle)).hdcpsrm_qseecom_handle)) as *mut *mut qseecom_handle));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013qseecom_shutdown_app failed for HDCPSRM (%d)\n\0".as_ptr()) as *const u8), rc) };
            }
            hdcpsrm_qseecom_handle_g = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
            rc = qseecom_shutdown_app((((&raw mut (*(handle)).qseecom_handle)) as *mut *mut qseecom_handle));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013qseecom_shutdown_app failed for HDCP2P2 (%d)\n\0".as_ptr()) as *const u8), rc) };
                return rc;
            }
            qseecom_handle_g = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
        }
        (*(handle)).qseecom_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
        (*(handle)).hdcpsrm_qseecom_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
        (0 as i32);
        return rc;
    } // label: error
    if (!((hdcp2_app_started) != 0)) {
        qseecom_shutdown_app((((&raw mut (*(handle)).hdcpsrm_qseecom_handle)) as *mut *mut qseecom_handle));
    }
    return rc;
    0 as i32
}

// source line 379
unsafe extern "C" fn hdcp2_verify_key(mut handle: *mut hdcp2_qsee_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req_buf: *mut hdcp_verify_key_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_verify_key_req);
    let mut rsp_buf: *mut hdcp_verify_key_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_verify_key_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_verify_key_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_verify_key_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"verify_key\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_verify_key_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_verify_key_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4111 as i32)) as u32));
        if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013%s app not loaded\n\0".as_ptr()) as *const u8), (*(handle)).app_name) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"verify_key\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        (0 as i32);
        if ((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) == (((((4103 as i32)).wrapping_neg()) as u32))) {
            qseecomd_down = ((1 as i32)) != 0;
        } else {
            qseecomd_down = ((0 as i32)) != 0;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 403
unsafe extern "C" fn hdcp2_app_tx_deinit(mut handle: *mut hdcp2_qsee_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req_buf: *mut hdcp_tx_deinit_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_tx_deinit_req);
    let mut rsp_buf: *mut hdcp_tx_deinit_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_tx_deinit_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_tx_deinit_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_tx_deinit_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"tx_deinit\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_tx_deinit_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_tx_deinit_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4098 as i32)) as u32));
        if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013%s app not loaded\n\0".as_ptr()) as *const u8), (*(handle)).app_name) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013txmtr not initialized\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).ctxhandle)) as *mut u32, (*(handle)).tz_ctxhandle);
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"tx_deinit\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u32))); *__lp = __nv; __nv };
        (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 433
unsafe extern "C" fn hdcp2_app_session_deinit(mut handle: *mut hdcp2_qsee_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req_buf: *mut hdcp_session_deinit_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_deinit_req);
    let mut rsp_buf: *mut hdcp_session_deinit_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_deinit_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_deinit_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_deinit_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"session_deinit\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_session_deinit_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_session_deinit_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4113 as i32)) as u32));
        if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013%s app not loaded\n\0".as_ptr()) as *const u8), (*(handle)).app_name) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013session not initialized\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).sessionid)) as *mut u32, (*(handle)).session_id);
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"session_deinit\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
        (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_init_qseecom() -> *mut core::ffi::c_void {
    let mut handle: *mut hdcp1_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_qsee_handle);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        handle = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hdcp1_qsee_handle);
        if (!(!(handle).is_null())) {
            break '__lbl_error;
        }
        (*(handle)).app_name = ((b"hdcp1\0".as_ptr()) as *mut u8);
    } // label: error
    return ((handle) as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_feature_supported_qseecom(mut data: *mut core::ffi::c_void) -> bool {
    let mut supported: bool = false;
    let mut handle: *mut hdcp1_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_qsee_handle);
    let mut rc: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    '__lbl_error: {
        supported = ((0 as i32)) != 0;
        handle = ((data) as *mut hdcp1_qsee_handle);
        rc = (0 as i32);
        retry = (0 as i32);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        if (*(handle)).feature_supported {
            supported = ((1 as i32)) != 0;
            break '__lbl_error;
        }
        rc = hdcp1_app_load(handle);
        if (((!((rc) != 0))) && (((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
            '__kf_loop_1: loop {
                '__kf_dw_1: {
                    if (!((hdcp1_verify_key(handle)) != 0)) {
                        (0 as i32);
                        (0 as i32);
                        (*(handle)).feature_supported = ((1 as i32)) != 0;
                        supported = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    } else {
                        if qseecomd_down {
                            (0 as i32);
                            msleep((((100 as i32)) as u32));
                            { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                        } else {
                            break '__kf_loop_1;
                        }
                    }
                }
                if !((((*(handle)).max_hdcp_key_verify_retries) >= (((retry) as u32)))) { break '__kf_loop_1; }
            }
            if qseecomd_down {
                { {
}
_printk(((b"\x013hdcp1_verify_key failed after %d retries as Qseecomd is not up.\n\0".as_ptr()) as *const u8), (*(handle)).max_hdcp_key_verify_retries) };
            }
            hdcp1_app_unload(handle);
        }
    } // label: error
    return supported;
    false
}

// source line 527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_set_enc_qseecom(mut data: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut set_enc_req: *mut hdcp1_set_enc_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_set_enc_req);
    let mut set_enc_rsp: *mut hdcp1_set_enc_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_set_enc_rsp);
    let mut hdcp1_handle: *mut hdcp1_qsee_handle = ((data) as *mut hdcp1_qsee_handle);
    let mut handle: *mut qseecom_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
    if (((!(!(hdcp1_handle).is_null()))) || ((!(!((*(hdcp1_handle)).qseecom_handle).is_null())))) {
        { {
}
_printk(((b"\x013invalid HDCP 1.x handle\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(hdcp1_handle)).feature_supported)) {
        { {
}
_printk(((b"\x013HDCP 1.x not supported\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(hdcp1_handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013%s app not loaded\n\0".as_ptr()) as *const u8), (*(hdcp1_handle)).app_name) };
        return ((22 as i32)).wrapping_neg();
    }
    handle = (*(hdcp1_handle)).qseecom_handle;
    set_enc_req = (((*(handle)).sbuf) as *mut hdcp1_set_enc_req);
    core::ptr::write_unaligned(((&raw mut (*(set_enc_req)).commandid)) as *mut u32, (((205 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(set_enc_req)).enable)) as *mut u32, ((enable) as u32));
    set_enc_rsp = ((((*(handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp1_set_enc_rsp);
    rc = qseecom_send_command(handle, ((set_enc_req) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((set_enc_rsp) as *mut core::ffi::c_void), (((64 as u64)) as u32));
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013qseecom cmd failed err=%d\n\0".as_ptr()) as *const u8), rc) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = ((core::ptr::read_unaligned(((&raw mut (*(set_enc_rsp)).ret)) as *const u32)) as i32);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013enc cmd failed, rsp=%d\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(set_enc_rsp)).ret)) as *const u32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    return (0 as i32);
}

// source line 577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_ops_notify_qseecom(mut data: *mut core::ffi::c_void, mut topo: *mut core::ffi::c_void, mut is_authenticated: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ops_notify_req: *mut hdcp1_ops_notify_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_ops_notify_req);
    let mut ops_notify_rsp: *mut hdcp1_ops_notify_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_ops_notify_rsp);
    let mut hdcp1_handle: *mut hdcp1_qsee_handle = ((data) as *mut hdcp1_qsee_handle);
    let mut handle: *mut qseecom_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
    let mut topology: *mut hdcp1_topology = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_topology);
    if (((!(!(hdcp1_handle).is_null()))) || ((!(!((*(hdcp1_handle)).hdcpops_handle).is_null())))) {
        { {
}
_printk(((b"\x013invalid HDCP 1.x ops handle\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(hdcp1_handle)).feature_supported)) {
        { {
}
_printk(((b"\x013HDCP 1.x not supported\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(hdcp1_handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
        { {
}
_printk(((b"\x013%s app not loaded\n\0".as_ptr()) as *const u8), ((b"ops\0".as_ptr()) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    handle = (*(hdcp1_handle)).hdcpops_handle;
    topology = ((topo) as *mut hdcp1_topology);
    ops_notify_req = (((*(handle)).sbuf) as *mut hdcp1_ops_notify_req);
    core::ptr::write_unaligned(((&raw mut (*(ops_notify_req)).commandid)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(ops_notify_req)).device_type)) as *mut u32, (((32770 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(ops_notify_req)).is_authenticated)) as *mut bool, is_authenticated);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(ops_notify_req)).topology)) as *mut hdcp1_topology)).depth)) as *mut u32, (*(topology)).depth);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(ops_notify_req)).topology)) as *mut hdcp1_topology)).device_count)) as *mut u32, (*(topology)).device_count);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(ops_notify_req)).topology)) as *mut hdcp1_topology)).max_devices_exceeded)) as *mut u32, (*(topology)).max_devices_exceeded);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(ops_notify_req)).topology)) as *mut hdcp1_topology)).max_cascade_exceeded)) as *mut u32, (*(topology)).max_cascade_exceeded);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(ops_notify_req)).topology)) as *mut hdcp1_topology)).hdcp2LegacyDeviceDownstream)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(ops_notify_req)).topology)) as *mut hdcp1_topology)).hdcp1DeviceDownstream)) as *mut u32, (0 as u32));
    memset((((((&raw mut (*(ops_notify_req)).recv_id_list)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (160 as u64));
    ops_notify_rsp = ((((*(handle)).sbuf).wrapping_offset(((256 as u64)) as isize)) as *mut hdcp1_ops_notify_rsp);
    rc = qseecom_send_command(handle, ((ops_notify_req) as *mut core::ffi::c_void), (((256 as u64)) as u32), ((ops_notify_rsp) as *mut core::ffi::c_void), (((64 as u64)) as u32));
    rc = ((core::ptr::read_unaligned(((&raw mut (*(ops_notify_rsp)).ret)) as *const u32)) as i32);
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x014Ops notify cmd failed, rsp=%d\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(ops_notify_rsp)).ret)) as *const u32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    return (0 as i32);
}

// source line 646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_start_qseecom(mut data: *mut core::ffi::c_void, mut aksv_msb: *mut u32, mut aksv_lsb: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut handle: *mut hdcp1_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp1_qsee_handle);
    '__lbl_error: {
        '__lbl_key_error: {
            rc = (0 as i32);
            handle = ((data) as *mut hdcp1_qsee_handle);
            if (((!(!(aksv_msb).is_null()))) || ((!(!(aksv_lsb).is_null())))) {
                { {
}
_printk(((b"\x013invalid aksv output buffer\n\0".as_ptr()) as *const u8)) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if (!(!(handle).is_null())) {
                { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if (!((*(handle)).feature_supported)) {
                { {
}
_printk(((b"\x013feature not supported\n\0".as_ptr()) as *const u8)) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if ((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0 {
                (0 as i32);
                break '__lbl_error;
            }
            rc = hdcp1_app_load(handle);
            if (rc) != 0 {
                break '__lbl_error;
            }
            rc = hdcp1_set_key(handle, aksv_msb, aksv_lsb);
            if (rc) != 0 {
                break '__lbl_key_error;
            }
            (0 as i32);
            return rc;
        } // label: key_error
        hdcp1_app_unload(handle);
    } // label: error
    return rc;
    0 as i32
}

// source line 691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp1_stop_qseecom(mut data: *mut core::ffi::c_void) {
    let mut hdcp1_handle: *mut hdcp1_qsee_handle = ((data) as *mut hdcp1_qsee_handle);
    if (((((!(!(hdcp1_handle).is_null()))) || ((!(!((*(hdcp1_handle)).qseecom_handle).is_null()))))) || ((!(!((*(hdcp1_handle)).hdcpops_handle).is_null())))) {
        { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
        return;
    }
    if (!(((((*(hdcp1_handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
        (0 as i32);
        return;
    }
    hdcp1_app_unload(hdcp1_handle);
}

// source line 709
unsafe extern "C" fn hdcp2_app_init_legacy(mut handle: *mut hdcp2_qsee_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req_buf: *mut hdcp_init_v1_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_init_v1_req);
    let mut rsp_buf: *mut hdcp_init_v1_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_init_v1_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_init_v1_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_init_v1_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"init_v1\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_init_v1_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_init_v1_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4107 as i32)) as u32));
        if (!((*(handle)).legacy_app)) {
            { {
}
_printk(((b"\x013wrong init function\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x013library already loaded\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((192 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"init_v1\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 735
unsafe extern "C" fn hdcp2_app_tx_init_legacy(mut handle: *mut hdcp2_qsee_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req_buf: *mut hdcp_tx_init_v1_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_tx_init_v1_req);
    let mut rsp_buf: *mut hdcp_tx_init_v1_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_tx_init_v1_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_tx_init_v1_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_tx_init_v1_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"tx_init_v1\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_tx_init_v1_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_tx_init_v1_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4097 as i32)) as u32));
        if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013app not loaded\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((((*(handle)).hdcp_state) & ((((4 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x013txmtr already initialized\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((192 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"tx_init_v1\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        (((*(handle)).app_data).response).data = (((&raw mut (*(rsp_buf)).message)) as *mut u8);
        (((*(handle)).app_data).response).length = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).msglen)) as *const u32);
        ((*(handle)).app_data).timeout = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).timeout)) as *const u32);
        (*(handle)).tz_ctxhandle = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).ctxhandle)) as *const u32);
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
        (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 768
unsafe extern "C" fn hdcp2_app_init(mut handle: *mut hdcp2_qsee_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut app_minor_version: u32 = 0 as u32;
    let mut req_buf: *mut hdcp_init_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_init_req);
    let mut rsp_buf: *mut hdcp_init_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_init_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        app_minor_version = (0 as u32);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_init_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_init_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"init\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_init_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_init_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4107 as i32)) as u32));
        if (*(handle)).legacy_app {
            { {
}
_printk(((b"\x013wrong init function\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x013library already loaded\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).clientversion)) as *mut u32, (((131328 as i32)) as u32));
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"init\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        app_minor_version = ((((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).appversion)) as *const u32)) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)));
        if ((app_minor_version) != ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x013client-app minor version mismatch app(%d), client(%d)\n\0".as_ptr()) as *const u8), app_minor_version, (1 as i32)) };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (0 as i32);
        (0 as i32);
        (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 816
unsafe extern "C" fn hdcp2_app_tx_init(mut handle: *mut hdcp2_qsee_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req_buf: *mut hdcp_tx_init_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_tx_init_req);
    let mut rsp_buf: *mut hdcp_tx_init_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_tx_init_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_tx_init_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_tx_init_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"tx_init\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_tx_init_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_tx_init_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4097 as i32)) as u32));
        if (!(((((*(handle)).hdcp_state) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013session not initialized\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((((*(handle)).hdcp_state) & ((((4 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x013txmtr already initialized\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).sessionid)) as *mut u32, (*(handle)).session_id);
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"tx_init\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        (*(handle)).tz_ctxhandle = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).ctxhandle)) as *const u32);
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
        (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 847
unsafe extern "C" fn hdcp_get_version(mut handle: *mut hdcp2_qsee_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut app_major_version: u32 = 0 as u32;
    let mut req_buf: *mut hdcp_version_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_version_req);
    let mut rsp_buf: *mut hdcp_version_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_version_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        app_major_version = (0 as u32);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_version_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_version_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"version\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_version_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_version_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4110 as i32)) as u32));
        if ((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x013library already loaded\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"version\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        app_major_version = ((((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).appversion)) as *const u32)) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)));
        (0 as i32);
        if ((app_major_version) == ((((1 as i32)) as u32))) {
            (*(handle)).legacy_app = ((1 as i32)) != 0;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 875
unsafe extern "C" fn hdcp2_app_load(mut handle: *mut hdcp2_qsee_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        '__lbl_hdcpsrm_error: {
            '__lbl_get_version_error: {
                rc = (0 as i32);
                if (!(!(handle).is_null())) {
                    { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                if ((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x013%s app already loaded\n\0".as_ptr()) as *const u8), (*(handle)).app_name) };
                    break '__lbl_error;
                }
                if (!(!(qseecom_handle_g).is_null())) {
                    rc = qseecom_start_app((((&raw mut (qseecom_handle_g))) as *mut *mut qseecom_handle), (*(handle)).app_name, (((4096 as i32)) as u32));
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013qseecom_start_app failed for HDCP2P2 (%d)\n\0".as_ptr()) as *const u8), rc) };
                        break '__lbl_error;
                    }
                }
                (*(handle)).qseecom_handle = qseecom_handle_g;
                if (!(!(hdcpsrm_qseecom_handle_g).is_null())) {
                    rc = qseecom_start_app((((&raw mut (hdcpsrm_qseecom_handle_g))) as *mut *mut qseecom_handle), ((b"hdcpsrm\0".as_ptr()) as *mut u8), (((4096 as i32)) as u32));
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013qseecom_start_app failed for HDCPSRM (%d)\n\0".as_ptr()) as *const u8), rc) };
                        break '__lbl_hdcpsrm_error;
                    }
                }
                (*(handle)).hdcpsrm_qseecom_handle = hdcpsrm_qseecom_handle_g;
                (0 as i32);
                rc = hdcp_get_version(handle);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013library get version failed\n\0".as_ptr()) as *const u8)) };
                    break '__lbl_get_version_error;
                }
                if (*(handle)).legacy_app {
                    (*(handle)).app_init = Some(hdcp2_app_init_legacy);
                    (*(handle)).tx_init = Some(hdcp2_app_tx_init_legacy);
                } else {
                    (*(handle)).app_init = Some(hdcp2_app_init);
                    (*(handle)).tx_init = Some(hdcp2_app_tx_init);
                }
                if (!((hdcp2_app_started) != 0)) {
                    rc = (((*(handle)).app_init).unwrap_unchecked())(handle);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013app init failed\n\0".as_ptr()) as *const u8)) };
                        break '__lbl_get_version_error;
                    }
                }
                { let __old = hdcp2_app_started; let __nv = (__old).wrapping_add(1); hdcp2_app_started = __nv; __old };
                { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                return rc;
            } // label: get_version_error
            if (!((hdcp2_app_started) != 0)) {
                qseecom_shutdown_app((((&raw mut (hdcpsrm_qseecom_handle_g))) as *mut *mut qseecom_handle));
                hdcpsrm_qseecom_handle_g = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
            }
            (*(handle)).hdcpsrm_qseecom_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
        } // label: hdcpsrm_error
        if (!((hdcp2_app_started) != 0)) {
            qseecom_shutdown_app((((&raw mut (qseecom_handle_g))) as *mut *mut qseecom_handle));
            qseecom_handle_g = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
        }
        (*(handle)).qseecom_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
    } // label: error
    return rc;
    0 as i32
}

// source line 955
unsafe extern "C" fn hdcp2_app_session_init(mut handle: *mut hdcp2_qsee_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut req_buf: *mut hdcp_session_init_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_init_req);
    let mut rsp_buf: *mut hdcp_session_init_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_init_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_init_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_init_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"session_init\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_session_init_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_session_init_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4112 as i32)) as u32));
        if (((!(!((*(handle)).qseecom_handle).is_null()))) || ((!(!((*((*(handle)).qseecom_handle)).sbuf).is_null())))) {
            { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013%s app not loaded\n\0".as_ptr()) as *const u8), (*(handle)).app_name) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((((*(handle)).hdcp_state) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x013session already initialized\n\0".as_ptr()) as *const u8)) };
            break '__lbl_error;
        }
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).deviceid)) as *mut u32, (*(handle)).device_type);
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"session_init\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        (0 as i32);
        (*(handle)).session_id = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).sessionid)) as *const u32);
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
        (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_init_qseecom(mut device_type: u32) -> *mut core::ffi::c_void {
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        handle = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hdcp2_qsee_handle);
        if (!(!(handle).is_null())) {
            break '__lbl_error;
        }
        (*(handle)).device_type = device_type;
        (*(handle)).app_name = ((b"hdcp2p2\0".as_ptr()) as *mut u8);
        (*(handle)).res_buf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
        if (!(!((*(handle)).res_buf).is_null())) {
            kfree_sensitive(((handle) as *const core::ffi::c_void));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        (*(handle)).req_buf = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u8);
        if (!(!((*(handle)).req_buf).is_null())) {
            kfree_sensitive((((*(handle)).res_buf) as *const core::ffi::c_void));
            kfree_sensitive(((handle) as *const core::ffi::c_void));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        (((*(handle)).app_data).request).data = (*(handle)).req_buf;
        (((*(handle)).app_data).response).data = (*(handle)).res_buf;
    } // label: error
    return ((handle) as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 1024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_deinit_qseecom(mut ctx: *mut core::ffi::c_void) {
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
        rc = (0 as i32);
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        kfree_sensitive((((*(handle)).res_buf) as *const core::ffi::c_void));
        kfree_sensitive((((*(handle)).req_buf) as *const core::ffi::c_void));
    } // label: error
    kfree_sensitive(((ctx) as *const core::ffi::c_void));
}

// source line 1044
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_start_qseecom(mut ctx: *mut core::ffi::c_void, mut req_len: u32) -> i32 {
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
        rc = (0 as i32);
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).request).length = req_len;
        rc = hdcp2_app_load(handle);
        if (rc) != 0 {
            break '__lbl_error;
        }
        if (!((*(handle)).legacy_app)) {
            rc = hdcp2_app_session_init(handle);
            if (rc) != 0 {
                break '__lbl_error;
            }
        }
        if ((((match ((*(handle)).tx_init) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
            { {
}
_printk(((b"\x013invalid txmtr init function pointer\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = (((*(handle)).tx_init).unwrap_unchecked())(handle);
    } // label: error
    return rc;
    0 as i32
}

// source line 1081
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_start_auth_qseecom(mut ctx: *mut core::ffi::c_void, mut req_len: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    let mut req_buf: *mut hdcp_start_auth_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_start_auth_req);
    let mut rsp_buf: *mut hdcp_start_auth_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_start_auth_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_start_auth_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_start_auth_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"start_auth\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_start_auth_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_start_auth_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4114 as i32)) as u32));
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).request).length = req_len;
        if (!(((((*(handle)).hdcp_state) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013session not initialized\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013txmtr not initialized\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).ctxHandle)) as *mut u32, (*(handle)).tz_ctxhandle);
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((192 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"start_auth\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        memcpy((((*(handle)).res_buf) as *mut core::ffi::c_void), (((((&raw mut (*(rsp_buf)).message)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).msglen)) as *const u32)) as u64));
        (((*(handle)).app_data).response).length = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).msglen)) as *const u32);
        ((*(handle)).app_data).timeout = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).timeout)) as *const u32);
        ((*(handle)).app_data).repeater_flag = ((0 as i32)) != 0;
        (*(handle)).tz_ctxhandle = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).ctxhandle)) as *const u32);
        (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 1127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_process_msg_qseecom(mut ctx: *mut core::ffi::c_void, mut req_len: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    let mut req_buf: *mut hdcp_rcvd_msg_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_rcvd_msg_req);
    let mut rsp_buf: *mut hdcp_rcvd_msg_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_rcvd_msg_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_rcvd_msg_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_rcvd_msg_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"rcvd_msg\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_rcvd_msg_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((576 as u64)) as isize)) as *mut hdcp_rcvd_msg_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4099 as i32)) as u32));
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).request).length = req_len;
        if (!(!((((*(handle)).app_data).request).data).is_null())) {
            { {
}
_printk(((b"\x013invalid request buffer\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).msglen)) as *mut u32, (((*(handle)).app_data).request).length);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).ctxhandle)) as *mut u32, (*(handle)).tz_ctxhandle);
        memcpy((((((&raw mut (*(req_buf)).msg)) as *mut u8)) as *mut core::ffi::c_void), (((*(handle)).req_buf) as *const core::ffi::c_void), (((((*(handle)).app_data).request).length) as u64));
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((576 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((192 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"rcvd_msg\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        if ((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).flag)) as *const u32)) == ((((1 as i32)) as u32))) {
            ((*(handle)).app_data).repeater_flag = ((1 as i32)) != 0;
        }
        memcpy((((*(handle)).res_buf) as *mut core::ffi::c_void), (((((&raw mut (*(rsp_buf)).msg)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).msglen)) as *const u32)) as u64));
        (((*(handle)).app_data).response).length = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).msglen)) as *const u32);
        ((*(handle)).app_data).timeout = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).timeout)) as *const u32);
    } // label: error
    return rc;
    0 as i32
}

// source line 1170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_timeout_qseecom(mut ctx: *mut core::ffi::c_void, mut req_len: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    let mut req_buf: *mut hdcp_send_timeout_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_send_timeout_req);
    let mut rsp_buf: *mut hdcp_send_timeout_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_send_timeout_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_send_timeout_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_send_timeout_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"send_timeout\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_send_timeout_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_send_timeout_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4100 as i32)) as u32));
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid handle\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).request).length = req_len;
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((192 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"send_timeout\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        memcpy((((*(handle)).res_buf) as *mut core::ffi::c_void), (((((&raw mut (*(rsp_buf)).message)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).msglen)) as *const u32)) as u64));
        (((*(handle)).app_data).response).length = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).msglen)) as *const u32);
        ((*(handle)).app_data).timeout = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).timeout)) as *const u32);
    } // label: error
    return rc;
    0 as i32
}

// source line 1197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_enable_encryption_qseecom(mut ctx: *mut core::ffi::c_void, mut req_len: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    let mut req_buf: *mut hdcp_set_hw_key_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_set_hw_key_req);
    let mut rsp_buf: *mut hdcp_set_hw_key_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_set_hw_key_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_set_hw_key_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_set_hw_key_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"set_hw_key\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_set_hw_key_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_set_hw_key_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4101 as i32)) as u32));
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).request).length = req_len;
        msleep((((300 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).ctxhandle)) as *mut u32, (*(handle)).tz_ctxhandle);
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"set_hw_key\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        { let __lp = ((&raw mut (*(handle)).hdcp_state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    } // label: error
    return rc;
    0 as i32
}

// source line 1229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_query_stream_qseecom(mut ctx: *mut core::ffi::c_void, mut req_len: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    let mut req_buf: *mut hdcp_query_stream_type_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_query_stream_type_req);
    let mut rsp_buf: *mut hdcp_query_stream_type_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_query_stream_type_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_query_stream_type_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_query_stream_type_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"query_stream_type\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_query_stream_type_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_query_stream_type_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4102 as i32)) as u32));
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (((*(handle)).app_data).request).length = req_len;
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).ctxhandle)) as *mut u32, (*(handle)).tz_ctxhandle);
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((192 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"query_stream_type\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        memcpy((((*(handle)).res_buf) as *mut core::ffi::c_void), (((((&raw mut (*(rsp_buf)).msg)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).msglen)) as *const u32)) as u64));
        (((*(handle)).app_data).response).length = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).msglen)) as *const u32);
        ((*(handle)).app_data).timeout = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).timeout)) as *const u32);
    } // label: error
    return rc;
    0 as i32
}

// source line 1258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_app_stop_qseecom(mut ctx: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    '__lbl_error: {
        rc = (0 as i32);
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013Invalid handle\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = hdcp2_app_tx_deinit(handle);
        if (rc) != 0 {
            break '__lbl_error;
        }
        if (!((*(handle)).legacy_app)) {
            rc = hdcp2_app_session_deinit(handle);
            if (rc) != 0 {
                break '__lbl_error;
            }
        }
        rc = hdcp2_app_unload(handle);
    } // label: error
    return rc;
    0 as i32
}

// source line 1284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_feature_supported_qseecom(mut ctx: *mut core::ffi::c_void) -> bool {
    let mut rc: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut supported: bool = false;
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    '__lbl_error: {
        rc = (0 as i32);
        retry = (0 as i32);
        supported = ((0 as i32)) != 0;
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (*(handle)).feature_supported {
            supported = ((1 as i32)) != 0;
            break '__lbl_error;
        }
        rc = hdcp2_app_load(handle);
        if (!((rc) != 0)) {
            '__kf_loop_1: loop {
                '__kf_dw_1: {
                    if (!((hdcp2_verify_key(handle)) != 0)) {
                        (0 as i32);
                        (0 as i32);
                        (*(handle)).feature_supported = ((1 as i32)) != 0;
                        supported = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    } else {
                        if qseecomd_down {
                            (0 as i32);
                            msleep((((100 as i32)) as u32));
                            { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                        } else {
                            break '__kf_loop_1;
                        }
                    }
                }
                if !((((*(handle)).max_hdcp_key_verify_retries) >= (((retry) as u32)))) { break '__kf_loop_1; }
            }
            if qseecomd_down {
                { {
}
_printk(((b"\x013hdcp2_verify_key failed after %d retries as Qseecomd is not up.\n\0".as_ptr()) as *const u8), (*(handle)).max_hdcp_key_verify_retries) };
            }
            hdcp2_app_unload(handle);
        }
    } // label: error
    return supported;
    false
}

// source line 1329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_force_encryption_qseecom(mut ctx: *mut core::ffi::c_void, mut enable: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    let mut req_buf: *mut hdcp_force_encryption_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_force_encryption_req);
    let mut rsp_buf: *mut hdcp_force_encryption_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_force_encryption_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_force_encryption_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_force_encryption_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"force_encryption\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_force_encryption_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_force_encryption_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4118 as i32)) as u32));
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (((*(handle)).hdcp_state) == ((((8 as i32)) as u32))) {
            msleep((((200 as i32)) as u32));
        }
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).ctxhandle)) as *mut u32, (*(handle)).tz_ctxhandle);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).enable)) as *mut u32, enable);
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"force_encryption\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (((rc) != 0) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).commandid)) as *const u32)) != ((((4118 as i32)) as u32))))) {
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 1356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_open_stream_qseecom(mut ctx: *mut core::ffi::c_void, mut vc_payload_id: u8, mut stream_number: u8, mut stream_id: *mut u32) -> i32 {
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    let mut rc: i32 = 0 as i32;
    let mut req_buf: *mut hdcp_session_open_stream_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_open_stream_req);
    let mut rsp_buf: *mut hdcp_session_open_stream_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_open_stream_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        rc = (0 as i32);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_open_stream_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_open_stream_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"session_open_stream\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_session_open_stream_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_session_open_stream_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4116 as i32)) as u32));
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013session not initialized\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013txmtr not initialized\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).sessionid)) as *mut u32, (*(handle)).session_id);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).vcpayloadid)) as *mut u32, ((vc_payload_id) as u32));
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).stream_number)) as *mut u32, ((stream_number) as u32));
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).streamMediaType)) as *mut u32, (0 as u32));
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"session_open_stream\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        (*(stream_id)) = core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).streamid)) as *const u32);
        (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 1399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_close_stream_qseecom(mut ctx: *mut core::ffi::c_void, mut stream_id: u32) -> i32 {
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    let mut rc: i32 = 0 as i32;
    let mut req_buf: *mut hdcp_session_close_stream_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_close_stream_req);
    let mut rsp_buf: *mut hdcp_session_close_stream_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_close_stream_rsp);
    let mut rc__1: i32 = 0 as i32;
    '__lbl_error: {
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        rc = (0 as i32);
        req_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_close_stream_req);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_session_close_stream_rsp);
        if (((!(!(handle).is_null()))) || ((!(!((*(handle)).qseecom_handle).is_null())))) {
            { {
}
_printk(((b"\x013invalid qseecom_handle while processing %s\n\0".as_ptr()) as *const u8), ((b"session_close_stream\0".as_ptr()) as *mut u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        req_buf = (((*((*(handle)).qseecom_handle)).sbuf) as *mut hdcp_session_close_stream_req);
        rsp_buf = ((((*((*(handle)).qseecom_handle)).sbuf).wrapping_offset(((64 as u64)) as isize)) as *mut hdcp_session_close_stream_rsp);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).commandid)) as *mut u32, (((4117 as i32)) as u32));
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013session not initialized\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((*(handle)).hdcp_state) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013txmtr not initialized\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).sessionid)) as *mut u32, (*(handle)).session_id);
        core::ptr::write_unaligned(((&raw mut (*(req_buf)).streamid)) as *mut u32, stream_id);
        rc = { let mut rc__1: i32 = qseecom_send_command((*(handle)).qseecom_handle, ((req_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32), ((rsp_buf) as *mut core::ffi::c_void), (((64 as u64)) as u32));
if ((((rc__1) < ((0 as i32)))) || (((core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32)) != ((0 as u32))))) {
    { {
}
_printk(((b"\x013qseecom cmd %s failed with err = %d, status = %d:%s\n\0".as_ptr()) as *const u8), ((b"session_close_stream\0".as_ptr()) as *mut u8), rc__1, core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32), hdcp_cmd_status_to_str(core::ptr::read_unaligned(((&raw mut (*(rsp_buf)).status)) as *const u32))) };
    rc__1 = ((22 as i32)).wrapping_neg();
}
rc__1 };
        if (rc) != 0 {
            break '__lbl_error;
        }
        (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 1436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdcp2_update_app_data_qseecom(mut ctx: *mut core::ffi::c_void, mut app_data: *mut hdcp2_app_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut handle: *mut hdcp2_qsee_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp2_qsee_handle);
    '__lbl_error: {
        rc = (0 as i32);
        handle = ((ctx) as *mut hdcp2_qsee_handle);
        if (!(!(handle).is_null())) {
            { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ((*(app_data)).request).data = (((*(handle)).app_data).request).data;
        ((*(app_data)).request).length = (((*(handle)).app_data).request).length;
        ((*(app_data)).response).data = (((*(handle)).app_data).response).data;
        ((*(app_data)).response).length = (((*(handle)).app_data).response).length;
        (*(app_data)).timeout = ((*(handle)).app_data).timeout;
        (*(app_data)).repeater_flag = ((*(handle)).app_data).repeater_flag;
    } // label: error
    return rc;
    0 as i32
}

