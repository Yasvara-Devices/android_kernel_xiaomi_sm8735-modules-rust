// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_mlme_tlv
// Source: qcom/opensource/wlan/qcacld-3.0/components/wmi/src/wmi_unified_mlme_tlv.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
unsafe extern "C" fn csa_event_status_ind_tlv(mut wmi_handle: *mut wmi_unified, mut params: csa_event_status_ind) -> u32 {
    let mut cmd: *mut wmi_csa_event_status_ind_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_csa_event_status_ind_fixed_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    buf = wmi_buf_alloc_fl(wmi_handle, (((12u64)) as u32), ((b"csa_event_status_ind_tlv\0".as_ptr()) as *const u8), (((34 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return (((16 as i32)) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_csa_event_status_ind_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (79036424 as u32);
    (*(cmd)).vdev_id = (((params).vdev_id) as u32);
    (*(cmd)).status = (((params).status) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"vdev_id: %d status: %d \0".as_ptr()) as *const u8), (*(cmd)).vdev_id, (*(cmd)).status);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, (((12u64)) as u32), (((20534 as i32)) as u32), ((b"csa_event_status_ind_tlv\0".as_ptr()) as *const u8), (((50 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 64
unsafe extern "C" fn wmi_mlme_attach_ll_lt_sap_tlv(mut ops: *mut wmi_ops) {
    (*(ops)).send_audio_transport_switch_resp = Some(audio_transport_switch_resp_tlv);
    (*(ops)).extract_audio_transport_switch_req_event = Some(extract_audio_transport_switch_req_event_tlv);
    (*(ops)).send_oob_connect_request = Some(oob_connect_request_tlv);
    (*(ops)).extract_oob_connect_response_event = Some(extract_oob_connect_response_event_tlv);
    (*(ops)).get_tsf_stats_for_csa = Some(get_tsf_stats_for_csa_tlv);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_mlme_attach_tlv(mut wmi_handle: *mut wmi_unified) {
    let mut ops: *mut wmi_ops = (*(wmi_handle)).ops;
    (*(ops)).send_csa_event_status_ind = Some(csa_event_status_ind_tlv);
    wmi_mlme_attach_ll_lt_sap_tlv(ops);
}

