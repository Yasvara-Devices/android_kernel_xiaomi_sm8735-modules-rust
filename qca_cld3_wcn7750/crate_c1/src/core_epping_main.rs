// ===========================================================================
// LAYER 1: Module Core Logic — epping_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/utils/epping/src/epping_main.c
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
    pub static mut g_epping_ctx: *mut epping_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_context);
}
use __globals::g_epping_ctx;

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_open() -> i32 {
    qdf_trace_msg((((51 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Enter\0".as_ptr()) as *const u8), ((b"epping_open\0".as_ptr()) as *const u8));
    g_epping_ctx = ((__qdf_mem_malloc((440u64), ((b"epping_open\0".as_ptr()) as *const u8), (((83 as i32)) as u32))) as *mut epping_context);
    if (!(!(g_epping_ctx).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(g_epping_ctx)).con_mode = ((cds_get_conparam()) as i32);
    return (0 as i32);
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_disable() {
    let mut epping_ctx: *mut epping_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_context);
    let mut hif_ctx: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut htc_handle: *mut opaque_htc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_htc_handle);
    epping_ctx = g_epping_ctx;
    if (!(!(epping_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: error: epping_ctx  = NULL\0".as_ptr()) as *const u8), ((b"epping_disable\0".as_ptr()) as *const u8));
        return;
    }
    hif_ctx = ((__cds_get_context((((61 as i32)) as u32), ((b"epping_disable\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
    if (!(!(hif_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: error: hif_ctx = NULL\0".as_ptr()) as *const u8), ((b"epping_disable\0".as_ptr()) as *const u8));
        return;
    }
    hif_disable_isr(hif_ctx);
    hif_reset_soc(hif_ctx);
    htc_handle = ((__cds_get_context((((62 as i32)) as u32), ((b"epping_disable\0".as_ptr()) as *const u8))) as *mut opaque_htc_handle);
    if (!(!(htc_handle).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: error: htc_handle = NULL\0".as_ptr()) as *const u8), ((b"epping_disable\0".as_ptr()) as *const u8));
        return;
    }
    htc_stop(htc_handle);
    epping_cookie_cleanup(epping_ctx);
    htc_destroy(htc_handle);
    if !((*(epping_ctx)).epping_adapter).is_null() {
        epping_destroy_adapter((((*(epping_ctx)).epping_adapter) as *mut epping_adapter_s));
        (*(epping_ctx)).epping_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_close() {
    let mut to_free: *mut epping_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_context);
    if (!(!(g_epping_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: error: g_epping_ctx  = NULL\0".as_ptr()) as *const u8), ((b"epping_close\0".as_ptr()) as *const u8));
        return;
    }
    to_free = g_epping_ctx;
    g_epping_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_context);
    __qdf_mem_free(((to_free) as *mut core::ffi::c_void));
}

// source line 166
unsafe extern "C" fn epping_target_suspend_acknowledge(mut context: *mut core::ffi::c_void, mut wow_nack: bool, mut reson_code: u16) {
    if (!(!(g_epping_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: epping_ctx is NULL\0".as_ptr()) as *const u8), ((b"epping_target_suspend_acknowledge\0".as_ptr()) as *const u8));
        return;
    }
    (*(g_epping_ctx)).wow_nack = wow_nack;
}

// source line 220
unsafe extern "C" fn epping_bmi_download_fw(mut ol_ctx: *mut ol_context) -> u32 {
    return (0 as u32);
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_enable(mut parent_dev: *mut device, mut rtnl_held: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut epping_ctx: *mut epping_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_context);
    let mut p_cds_context: *mut cds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_context);
    let mut qdf_ctx: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut htc_info: htc_init_info = core::mem::zeroed::<htc_init_info>();
    let mut scn: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut adapter_macAddr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut ol_ctx: *mut ol_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_context);
    let mut tgt_info: *mut hif_target_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_target_info);
    '__lbl_error_end: {
        ret = (0 as i32);
        epping_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_context);
        p_cds_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_context);
        ol_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ol_context);
        qdf_trace_msg((((51 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Enter\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
        p_cds_context = ((cds_get_global_context()) as *mut cds_context);
        if (!(!(p_cds_context).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed cds_get_global_context\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
            ret = ((1 as i32)).wrapping_neg();
            return ret;
        }
        epping_ctx = g_epping_ctx;
        if (!(!(epping_ctx).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to get epping_ctx\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
            ret = ((1 as i32)).wrapping_neg();
            return ret;
        }
        (*(epping_ctx)).parent_dev = ((((parent_dev) as *mut core::ffi::c_void)) as *mut device);
        epping_get_dummy_mac_addr((((&raw mut (adapter_macAddr))) as *mut u8));
        qdf_timer_module_init();
        scn = ((__cds_get_context((((61 as i32)) as u32), ((b"epping_enable\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc);
        if (!(!(scn).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: scn is null!\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
            return ((-1i128) as i32);
        }
        tgt_info = hif_get_target_info_handle(scn);
        ol_ctx = ((__cds_get_context((((66 as i32)) as u32), ((b"epping_enable\0".as_ptr()) as *const u8))) as *mut ol_context);
        if ((epping_bmi_download_fw(ol_ctx)) != ((0 as u32))) {
            return ((-1i128) as i32);
        }
        (*(epping_ctx)).target_type = (*(tgt_info)).target_type;
        (htc_info).pContext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (htc_info).TargetFailure = Some(ol_target_failure);
        (htc_info).TargetSendSuspendComplete = Some(epping_target_suspend_acknowledge);
        qdf_ctx = ((__cds_get_context((((64 as i32)) as u32), ((b"epping_enable\0".as_ptr()) as *const u8))) as *mut __qdf_device);
        (*(p_cds_context)).htc_ctx = ((htc_create(((scn) as *mut core::ffi::c_void), (((&raw mut (htc_info))) as *mut htc_init_info), qdf_ctx, cds_get_conparam())) as *mut core::ffi::c_void);
        if (!(!((*(p_cds_context)).htc_ctx).is_null())) {
            qdf_trace_msg((((56 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to Create HTC\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
            bmi_cleanup(ol_ctx);
            return ((-1i128) as i32);
        }
        (*(epping_ctx)).HTCHandle = ((__cds_get_context((((62 as i32)) as u32), ((b"epping_enable\0".as_ptr()) as *const u8))) as *mut opaque_htc_handle);
        if (!(!((*(epping_ctx)).HTCHandle).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: HTCHandle is NULL\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
            return ((-1i128) as i32);
        }
        if (bmi_done(ol_ctx)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to complete BMI phase\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
            break '__lbl_error_end;
        }
        if ((htc_wait_target((*(epping_ctx)).HTCHandle)) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: htc_wait_target error\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
            break '__lbl_error_end;
        }
        qdf_trace_msg((((51 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: HTC ready\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
        ret = epping_connect_service(epping_ctx);
        if ((ret) != ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: htc_wait_targetdone\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
            break '__lbl_error_end;
        }
        if ((htc_start((*(epping_ctx)).HTCHandle)) != ((0 as u32))) {
            break '__lbl_error_end;
        }
        qdf_trace_msg((((51 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: HTC started\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
        ret = epping_cookie_init(epping_ctx);
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: cookie init failed\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
            htc_stop((*(epping_ctx)).HTCHandle);
            epping_cookie_cleanup(epping_ctx);
            break '__lbl_error_end;
        }
        qdf_trace_msg((((51 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Exit\0".as_ptr()) as *const u8), ((b"epping_enable\0".as_ptr()) as *const u8));
        return ret;
    } // label: error_end
    htc_destroy((((*(p_cds_context)).htc_ctx) as *mut opaque_htc_handle));
    (*(p_cds_context)).htc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    bmi_cleanup(ol_ctx);
    return ((-1i128) as i32);
    0 as i32
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_enable_adapter() {
    let mut epping_ctx: *mut epping_context = g_epping_ctx;
    let mut adapter_macaddr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    if (!(!(epping_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"epping context is NULL\0".as_ptr()) as *const u8));
        return;
    }
    epping_get_dummy_mac_addr((((&raw mut (adapter_macaddr))) as *mut u8));
    (*(epping_ctx)).epping_adapter = ((epping_add_adapter(epping_ctx, (((&raw mut (adapter_macaddr))) as *mut u8), (0 as u32), ((1 as i32)) != 0)) as *mut core::ffi::c_void);
    if (!(!((*(epping_ctx)).epping_adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"epping add adapter failed\0".as_ptr()) as *const u8));
    }
}

