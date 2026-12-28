// ===========================================================================
// LAYER 1: Module Core Logic — spectral_offload
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/spectral/core/spectral_offload.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
unsafe extern "C" fn spectral_ctx_init_ol_dma_debug(mut sc: *mut spectral_context) {
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_ctx_init_ol(mut sc: *mut spectral_context) {
    if (!(!(sc).is_null())) {
        qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spectral context is null!\0".as_ptr()) as *const u8), ((b"spectral_ctx_init_ol\0".as_ptr()) as *const u8));
        return;
    }
    (*(sc)).sptrlc_spectral_control = Some(tgt_spectral_control);
    (*(sc)).sptrlc_pdev_spectral_init = Some(tgt_pdev_spectral_init);
    (*(sc)).sptrlc_pdev_spectral_deinit = Some(tgt_pdev_spectral_deinit);
    (*(sc)).sptrlc_psoc_spectral_init = Some(tgt_psoc_spectral_init);
    (*(sc)).sptrlc_psoc_spectral_deinit = Some(tgt_psoc_spectral_deinit);
    (*(sc)).sptrlc_set_spectral_config = Some(tgt_set_spectral_config);
    (*(sc)).sptrlc_get_spectral_config = Some(tgt_get_spectral_config);
    (*(sc)).sptrlc_start_spectral_scan = Some(tgt_start_spectral_scan);
    (*(sc)).sptrlc_stop_spectral_scan = Some(tgt_stop_spectral_scan);
    (*(sc)).sptrlc_is_spectral_active = Some(tgt_is_spectral_active);
    (*(sc)).sptrlc_is_spectral_enabled = Some(tgt_is_spectral_enabled);
    (*(sc)).sptrlc_set_debug_level = Some(tgt_set_debug_level);
    (*(sc)).sptrlc_get_debug_level = Some(tgt_get_debug_level);
    (*(sc)).sptrlc_get_spectral_capinfo = Some(tgt_get_spectral_capinfo);
    (*(sc)).sptrlc_get_spectral_diagstats = Some(tgt_get_spectral_diagstats);
    (*(sc)).sptrlc_register_spectral_wmi_ops = Some(tgt_register_spectral_wmi_ops);
    (*(sc)).sptrlc_register_spectral_tgt_ops = Some(tgt_register_spectral_tgt_ops);
    (*(sc)).sptrlc_register_buffer_cb = Some(tgt_spectral_register_buffer_cb);
    (*(sc)).sptrlc_use_broadcast = Some(tgt_spectral_use_broadcast);
    (*(sc)).sptrlc_deregister_buffer_cb = Some(tgt_spectral_deregister_buffer_cb);
    (*(sc)).sptrlc_process_spectral_report = Some(tgt_spectral_process_report);
    (*(sc)).sptrlc_scan_complete_event = Some(ucfg_spectral_scan_complete_event);
    spectral_ctx_init_ol_dma_debug(sc);
}

